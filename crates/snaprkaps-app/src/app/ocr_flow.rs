//! Quick OCR mode from the Capture Bar and clean per-window HWND still-image capture.

use std::time::Duration;

use snaprkaps_annotate::Image;
use snaprkaps_capture::readback::{self, Mapped};
use snaprkaps_capture::{window_capture, Canvas, CaptureJob, Gpu};
use snaprkaps_core::{Desktop, Rect};
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::bar_flow::rebuild_and_draw;
use super::deliver::Copied;
use super::{trim_memory, App, CAPTURE_TIMEOUT};
use crate::host;
use crate::pixels::to_image;

pub(super) struct PickedCopy {
    pub copied: Copied,
    pub repeat_region: Option<Rect>,
    pub width: i32,
    pub height: i32,
}

pub(super) fn capture_clean_window_mapped(gpu: &Gpu, hwnd: isize) -> Option<Mapped> {
    let canvas = window_capture::capture_window(gpu, hwnd, Duration::from_secs(1)).ok()?;
    let whole = Rect::from_size(0, 0, canvas.width as i32, canvas.height as i32);
    readback::read_region(gpu, &canvas, whole).ok()
}

fn finish_canvas(canvas: Option<Canvas>, job: Option<CaptureJob>) -> windows_core::Result<Canvas> {
    match (canvas, job) {
        (Some(c), _) => Ok(c),
        (None, Some(j)) => j.finish(CAPTURE_TIMEOUT),
        (None, None) => Err(windows_core::Error::empty()),
    }
}

impl App {
    pub(super) fn toggle_ocr_mode(&mut self) {
        if let Some(s) = self.session.as_mut() {
            s.ocr_mode = !s.ocr_mode;
            if s.ocr_mode {
                s.record_mode = false;
            }
            s.bar_popup = None;
        }
        rebuild_and_draw(self);
    }

    pub(super) fn copy_still_selection(
        &mut self,
        gpu: &Gpu,
        picked_hwnd: Option<isize>,
        canvas_or_job: (Option<Canvas>, Option<CaptureJob>),
        desktop: &Desktop,
        r: Rect,
    ) -> windows_core::Result<Option<PickedCopy>> {
        if let Some(hwnd) = picked_hwnd {
            if let Some(mapped) = capture_clean_window_mapped(gpu, hwnd) {
                let (w, h) = (mapped.view().width as i32, mapped.view().height as i32);
                let copied = self.put_on_clipboard(mapped)?;
                return Ok(Some(PickedCopy {
                    copied,
                    repeat_region: None,
                    width: w,
                    height: h,
                }));
            }
        }
        let canvas = finish_canvas(canvas_or_job.0, canvas_or_job.1)?;
        let Some(copied) = self.copy(gpu, &canvas, desktop, r)? else {
            return Ok(None);
        };
        Ok(Some(PickedCopy {
            copied,
            repeat_region: Some(r),
            width: r.width(),
            height: r.height(),
        }))
    }

    pub(super) fn finish_ocr(
        &mut self,
        region: Option<Rect>,
        picked_hwnd: Option<isize>,
        canvas_or_job: (Option<Canvas>, Option<CaptureJob>),
        desktop: &Desktop,
    ) {
        let Some(r) = region else { return };
        let gpu = match self.gpu.take() {
            Some(g) if !g.is_lost() => g,
            _ => match Gpu::new() {
                Ok(g) => g,
                Err(e) => {
                    self.show_ocr_notice(host::pick("OCR ล้มเหลว", "OCR failed"), &e.message());
                    return;
                }
            },
        };
        let mapped = picked_hwnd
            .and_then(|hwnd| capture_clean_window_mapped(&gpu, hwnd))
            .map(Ok)
            .unwrap_or_else(|| {
                let c = finish_canvas(canvas_or_job.0, canvas_or_job.1)?;
                let on_canvas = desktop
                    .to_canvas(r)
                    .ok_or_else(windows_core::Error::empty)?;
                readback::read_region(&gpu, &c, on_canvas)
            });
        self.gpu = Some(gpu);
        match mapped.ok().and_then(|m| to_image(&m)) {
            Some(img) => self.run_ocr_and_notify(&img),
            None => self.show_ocr_notice(
                host::pick("OCR ล้มเหลว", "OCR failed"),
                host::pick("อ่านภาพจากพื้นที่ที่เลือกไม่ได้", "Could not read selected pixels."),
            ),
        }
    }

    pub(super) fn ocr_app_window(&mut self, hwnd: isize) {
        host::stop_watchdog(self.owner);
        self.overlay.hide();
        let _ = self.session.take();
        self.overlay.reset();
        let gpu = match self.gpu.take() {
            Some(g) if !g.is_lost() => g,
            _ => match Gpu::new() {
                Ok(g) => g,
                Err(e) => {
                    self.show_ocr_notice(host::pick("OCR ล้มเหลว", "OCR failed"), &e.message());
                    return;
                }
            },
        };
        let res = window_capture::capture_window(&gpu, hwnd, Duration::from_secs(1));
        match res {
            Ok(canvas) => {
                let whole = Rect::from_size(0, 0, canvas.width as i32, canvas.height as i32);
                match readback::read_region(&gpu, &canvas, whole)
                    .ok()
                    .and_then(|m| to_image(&m))
                {
                    Some(img) => self.run_ocr_and_notify(&img),
                    None => self.show_ocr_notice(
                        host::pick("OCR ล้มเหลว", "OCR failed"),
                        host::pick("อ่านภาพหน้าต่างไม่ได้", "Could not read window pixels."),
                    ),
                }
            }
            Err(err) => {
                let thai = host::thai_ui();
                self.show_ocr_notice(err.title(thai), &err.message(thai));
            }
        }
        self.gpu = Some(gpu);
        trim_memory();
    }

    fn run_ocr_and_notify(&self, img: &Image) {
        match snaprkaps_editor::recognize_bgra(img.width, img.height, &img.data) {
            Ok(text) if !text.trim().is_empty() => {
                if let Err(e) = snaprkaps_clipboard::copy_text(self.owner, &text) {
                    self.show_ocr_notice(
                        host::pick("คัดลอกข้อความไม่ได้", "Could not copy text"),
                        &e.message(),
                    );
                    return;
                }
                let preview = truncate_preview(&text, 80);
                self.show_ocr_notice(host::pick("คัดลอกข้อความแล้ว", "Copied text"), &preview);
            }
            Ok(_) => self.show_ocr_notice(
                host::pick("ไม่พบข้อความ", "No text found"),
                host::pick(
                    "ไม่พบข้อความในพื้นที่ที่เลือก",
                    "No text was recognized in that area.",
                ),
            ),
            Err(e) => self.show_ocr_notice(host::pick("OCR ล้มเหลว", "OCR failed"), &e),
        }
    }

    fn show_ocr_notice(&self, title: &str, body: &str) {
        let mut at = POINT::default();
        // SAFETY: plain cursor query.
        let _ = unsafe { GetCursorPos(&mut at) };
        self.toast.show_notice(title, body, at);
    }
}

pub(super) fn truncate_preview(text: &str, max_chars: usize) -> String {
    let collapsed: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    for (idx, ch) in collapsed.chars().enumerate() {
        if idx == max_chars {
            out.push('…');
            return out;
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::truncate_preview;

    #[test]
    fn truncate_preview_collapses_whitespace_and_respects_unicode_limit() {
        assert_eq!(
            truncate_preview("hello \n  world\t2026", 40),
            "hello world 2026"
        );
        assert_eq!(truncate_preview("สวัสดีครับ\nภาษาไทยทดสอบ", 6), "สวัสดี…");
        assert_eq!(truncate_preview("   ", 10), "");
    }
}
