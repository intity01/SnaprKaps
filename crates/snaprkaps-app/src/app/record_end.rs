//! Recording flow: the bar's commands, and what happens when the clip is there.

use std::sync::Mutex;

use snaprkaps_record::RecordOutput;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, PostMessageW};

use super::{trim_memory, App};
use crate::host;
use crate::rec::{Action, After, RecordController, SavedBar};

static RECORD_DONE: Mutex<Option<Result<RecordOutput, String>>> = Mutex::new(None);
fn record_done_hook(owner: HWND) -> impl FnOnce(Result<RecordOutput, String>) + Send + 'static {
    let raw = owner.0 as isize;
    move |res| {
        if let Ok(mut g) = RECORD_DONE.lock() {
            *g = Some(res);
        }
        let hwnd = HWND(raw as *mut core::ffi::c_void);
        // SAFETY: PostMessageW is thread-safe; wakes UI thread when encoding finishes.
        let _ = unsafe { PostMessageW(Some(hwnd), host::WM_RECORD_DONE, WPARAM(0), LPARAM(0)) };
    }
}

impl App {
    pub fn on_record_cmd(&mut self, raw: usize) {
        let Some(ctrl) = self.record.as_mut() else {
            return self.on_saved_cmd(raw);
        };
        let done_hook = record_done_hook(self.owner);
        match ctrl.handle_raw_cmd(raw, done_hook) {
            Action::None => {}
            Action::Cancelled => {
                if let Some(ctrl) = self.record.take() {
                    self.remember_bar_picks(&ctrl);
                }
                trim_memory();
            }
            Action::Reselect => {
                if let Some(ctrl) = self.record.take() {
                    self.remember_bar_picks(&ctrl);
                }
                trim_memory();
                self.begin_record();
            }
        }
    }

    /// A tick or a click of the bar that tells how the recording ended.
    fn on_saved_cmd(&mut self, raw: usize) {
        let Some(bar) = self.saved.as_mut() else {
            return;
        };
        let after = bar.handle_raw_cmd(raw);
        if after == After::Stay {
            return;
        }
        let clip = self.saved.take().and_then(|b| b.clip.clone());
        match (after, clip) {
            (After::OpenFolder, Some(path)) => crate::reveal::in_explorer(&path),
            (After::OpenClip, Some(path)) => crate::reveal::open_path(&path),
            _ => {}
        }
        trim_memory();
    }

    pub fn stop_recording(&mut self) {
        if let Some(ctrl) = self.record.as_mut() {
            ctrl.stop();
        }
    }

    pub(super) fn cancel_recording(&mut self) {
        if let Some(mut ctrl) = self.record.take() {
            self.remember_bar_picks(&ctrl);
            ctrl.cancel();
            trim_memory();
        }
    }

    pub fn on_record_done(&mut self) {
        let res = RECORD_DONE.lock().ok().and_then(|mut g| g.take());
        let ctrl = self.record.take();
        if let Some(ctrl) = &ctrl {
            self.remember_bar_picks(ctrl);
        }
        self.tell_done(res, ctrl);
        trim_memory();
    }

    /// Says how the recording ended, on its own bar. Without a bar a notice says it.
    fn tell_done(
        &mut self,
        res: Option<Result<RecordOutput, String>>,
        ctrl: Option<RecordController>,
    ) {
        let Some(res) = res else { return };
        match res {
            Ok(out) => {
                log_recording(&out);
                if let Err(e) = snaprkaps_clipboard::copy_file(self.owner, &out.path) {
                    host::warn_async(format!(
                        "{}: {e}",
                        host::pick(
                            "คัดลอกไฟล์วิดีโอลงคลิปบอร์ดไม่ได้",
                            "Could not copy video file to clipboard"
                        )
                    ));
                }
                let click = self.settings.record.notice_click;
                if let Some(ctrl) = ctrl {
                    let opens = crate::toast::notice_opens_file(click);
                    self.saved = Some(SavedBar::saved(ctrl, &out, opens));
                    return;
                }
                let mut at = POINT::default();
                // SAFETY: plain query with live pointer.
                let _ = unsafe { GetCursorPos(&mut at) };
                self.toast.show_saved(out.thumbnail, out.path, at, click);
            }
            Err(msg) if msg == "Recording cancelled" => {}
            Err(msg) => {
                crate::applog::error(&format!("recording not saved: {msg}"));
                let said = crate::toast::with_next_step(&msg);
                match (ctrl, said.split_once('\n')) {
                    (Some(ctrl), Some((step, error))) => {
                        self.saved = Some(SavedBar::failed(ctrl, step, error));
                    }
                    _ => self.show_record_notice(
                        host::pick("บันทึกหน้าจอไม่สำเร็จ", "Screen recording failed"),
                        &said,
                    ),
                }
            }
        }
    }
}

/// One log line per finished recording: what was actually written (no file or window names).
fn log_recording(out: &RecordOutput) {
    let encoder = match out.hardware_encoder {
        Some(true) => "hardware H.264",
        Some(false) => "software H.264",
        None => "gif",
    };
    crate::applog::info(&format!(
        "recorded {:?} {}x{} {} fps, {encoder}, {} frames, {} dropped, {} ms",
        out.format,
        out.size.0,
        out.size.1,
        out.fps,
        out.frames,
        out.dropped_frames,
        out.duration_ms
    ));
}
