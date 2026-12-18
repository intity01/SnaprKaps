//! Recording flow: entry hotkeys, region/window handoff, control bar commands, and delivery.

use std::sync::Mutex;

use snaprkaps_capture::monitors;
use snaprkaps_core::{Desktop, Point, Rect};
use snaprkaps_record::{even_dimensions, RecordOutput, RecordTarget};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, IsIconic, IsWindow, PostMessageW};

use super::bar_flow::rebuild_and_draw;
use super::record_devices::{load_audio_devices, save_audio_devices};
use super::{trim_memory, App};
use crate::rec::picks::{load_bar_picks, save_bar_picks, BarPicks};
use crate::rec::{window_rect, Action, RecordController, SetupParams};
use crate::{config, host};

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
    pub fn is_recording(&self) -> bool {
        self.record
            .as_ref()
            .is_some_and(RecordController::is_recording)
    }

    pub fn on_record_hotkey(&mut self) {
        if self.is_recording() {
            self.stop_recording();
        } else if self.record.is_some() {
            self.cancel_recording();
        } else if self.session.is_some() {
            self.toggle_record_mode();
        } else {
            self.begin_record();
        }
    }

    pub fn begin_record(&mut self) {
        if self.session.is_some() || self.record.is_some() {
            return;
        }
        self.pending_record_mode = true;
        self.begin();
    }

    pub(super) fn toggle_record_mode(&mut self) {
        if let Some(s) = self.session.as_mut() {
            s.record_mode = !s.record_mode;
            if s.record_mode {
                s.ocr_mode = false;
            }
            s.bar_popup = None;
        }
        rebuild_and_draw(self);
    }

    pub(super) fn open_record_region(&mut self, rect: Rect, _desktop: &Desktop) {
        let (live_desktop, handles) = monitors::current();
        let center = Point::new((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2);
        let Some(mon) = live_desktop
            .monitor_at(center)
            .or_else(|| live_desktop.monitors().first())
        else {
            return;
        };
        let Some(handle) = handles
            .iter()
            .find(|h| h.info.rect == mon.rect)
            .or_else(|| handles.first())
        else {
            return;
        };
        let clipped = Rect::new(
            rect.left.max(mon.rect.left),
            rect.top.max(mon.rect.top),
            rect.right.min(mon.rect.right),
            rect.bottom.min(mon.rect.bottom),
        );
        let Some((ew, eh)) = even_dimensions(
            clipped.width().max(0) as u32,
            clipped.height().max(0) as u32,
        ) else {
            self.show_record_notice(
                host::pick("พื้นที่อัดวิดีโอเล็กเกินไป", "Recording region too small"),
                host::pick(
                    "กรุณาลากเลือกพื้นที่อย่างน้อย 16 × 16 พิกเซล",
                    "Select at least 16 × 16 pixels to record.",
                ),
            );
            return;
        };
        let final_rect = Rect::from_size(clipped.left, clipped.top, ew as i32, eh as i32);
        let monitor_idx = live_desktop
            .monitors()
            .iter()
            .position(|m| m.rect == mon.rect)
            .map_or(1, |i| i + 1);
        let monitor_count = live_desktop.monitors().len();
        let target = RecordTarget::Region {
            rect: final_rect,
            monitor_rect: mon.rect,
            hmonitor: handle.handle.0 as isize,
        };
        self.launch_record_setup(target, final_rect, monitor_idx, monitor_count);
    }

    pub(super) fn open_record_window(&mut self, hwnd_raw: isize) {
        host::stop_watchdog(self.owner);
        self.overlay.hide();
        let _ = self.session.take();
        self.overlay.reset();
        self.pending_record_mode = false;

        let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
        // SAFETY: validating target HWND before setup.
        let valid = unsafe { IsWindow(Some(hwnd)).as_bool() && !IsIconic(hwnd).as_bool() };
        if !valid {
            self.show_record_notice(
                host::pick("บันทึกหน้าต่างไม่ได้", "Cannot record window"),
                host::pick("หน้าต่างถูกปิดหรือย่ออยู่", "That window is closed or minimized."),
            );
            return;
        }
        let Some(rect) = window_rect(hwnd_raw) else {
            self.show_record_notice(
                host::pick("บันทึกหน้าต่างไม่ได้", "Cannot record window"),
                host::pick("อ่านขนาดหน้าต่างไม่สำเร็จ", "Could not read window bounds."),
            );
            return;
        };
        if even_dimensions(rect.width().max(0) as u32, rect.height().max(0) as u32).is_none() {
            self.show_record_notice(
                host::pick("หน้าต่างเล็กเกินไป", "Recording window too small"),
                host::pick(
                    "กรุณาเลือกหน้าต่างขนาดอย่างน้อย 16 × 16 พิกเซล",
                    "Select a window at least 16 × 16 pixels to record.",
                ),
            );
            return;
        }
        self.launch_record_setup(RecordTarget::Window { hwnd: hwnd_raw }, rect, 1, 1);
    }

    fn launch_record_setup(
        &mut self,
        target: RecordTarget,
        rect: Rect,
        monitor_idx: usize,
        monitor_count: usize,
    ) {
        self.cancel_recording();
        let dir = config::clips_folder(&self.settings);
        let thai = host::thai_ui();
        let picks = load_bar_picks();
        match RecordController::open_setup(SetupParams {
            owner: self.owner,
            cmd_msg: host::WM_RECORD_CMD,
            target,
            rect,
            output_dir: dir,
            format: picks.format,
            fps: picks.fps(picks.format),
            other_fps: picks.other_fps(),
            size: picks.size,
            audio: self.last_rec_audio,
            audio_devices: load_audio_devices(),
            thai,
            monitor_idx,
            monitor_count,
        }) {
            Ok(ctrl) => self.record = Some(ctrl),
            Err(e) => self.show_record_notice(
                host::pick("เริ่มบันทึกหน้าจอไม่ได้", "Could not open recorder"),
                &crate::toast::with_next_step(&e.to_string()),
            ),
        }
    }

    /// Keep the bar's picks for the next recording (audio toggles only for this run of the app).
    pub(super) fn remember_bar_picks(&mut self, ctrl: &RecordController) {
        self.last_rec_audio = ctrl.current_audio();
        save_audio_devices(ctrl.current_audio_devices());
        let (mp4_fps, gif_fps) = ctrl.current_fps_pair();
        save_bar_picks(BarPicks {
            format: ctrl.current_format(),
            mp4_fps,
            gif_fps,
            size: ctrl.current_size(),
        });
    }

    pub fn on_record_cmd(&mut self, raw: usize) {
        let Some(ctrl) = self.record.as_mut() else {
            return;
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

    pub fn stop_recording(&mut self) {
        if let Some(ctrl) = self.record.as_mut() {
            ctrl.stop();
        }
    }

    fn cancel_recording(&mut self) {
        if let Some(mut ctrl) = self.record.take() {
            self.remember_bar_picks(&ctrl);
            ctrl.cancel();
            trim_memory();
        }
    }

    pub fn on_record_done(&mut self) {
        let res = RECORD_DONE.lock().ok().and_then(|mut g| g.take());
        if let Some(ctrl) = self.record.take() {
            self.remember_bar_picks(&ctrl);
        }
        trim_memory();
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
                let mut at = POINT::default();
                // SAFETY: plain query with live pointer.
                let _ = unsafe { GetCursorPos(&mut at) };
                let click = self.settings.record.notice_click;
                self.toast.show_saved(out.thumbnail, out.path, at, click);
            }
            Err(msg) if msg == "Recording cancelled" => {}
            Err(msg) => self.show_record_notice(
                host::pick("บันทึกหน้าจอไม่สำเร็จ", "Screen recording failed"),
                &crate::toast::with_next_step(&msg),
            ),
        }
    }

    fn show_record_notice(&self, title: &str, body: &str) {
        let mut at = POINT::default();
        // SAFETY: plain cursor query.
        let _ = unsafe { GetCursorPos(&mut at) };
        self.toast.show_notice(title, body, at);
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
