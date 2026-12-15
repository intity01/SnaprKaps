use std::path::PathBuf;

use snaprkaps_annotate::{png, Image};
use snaprkaps_record::{AudioConfig, InkBoard, InkTool, RecordFormat, RecordSize, INK_COLORS};
use windows::Win32::Graphics::Gdi::*;

use super::super::bar_layout::{layout_bar, BarCmd, BarIcon, BarPhase, BarViewState, BtnKind};
use super::paint_bar;

fn render_bar_image(state: &BarViewState, dpi: u32) -> Image {
    let layout = layout_bar(state, dpi);
    let (w, h) = (layout.width, layout.height);
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bgra = vec![0u8; w as usize * h as usize * 4];
    // SAFETY: offscreen DIB rendering for UI preview verification.
    unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        if let Ok(dib) = CreateDIBSection(Some(screen), &bmi, DIB_RGB_COLORS, &mut bits, None, 0) {
            if !bits.is_null() {
                let old = SelectObject(dc, dib.into());
                paint_bar(dc, dpi, state, &layout);
                let _ = GdiFlush();
                let len = bgra.len();
                bgra.copy_from_slice(std::slice::from_raw_parts(bits.cast::<u8>(), len));
                for px in bgra.chunks_exact_mut(4) {
                    px[3] = 255;
                }
                SelectObject(dc, old);
            }
            let _ = DeleteObject(dib.into());
        }
        let _ = DeleteDC(dc);
        let _ = ReleaseDC(None, screen);
    }
    Image::from_bgra(w as u32, h as u32, bgra).expect("preview bitmap size is non-zero")
}

#[test]
fn renders_setup_and_live_recording_bar_previews() {
    let setup_mp4 = BarViewState {
        phase: BarPhase::Setup,
        target_label: "1280×720".into(),
        format: RecordFormat::Mp4,
        fps: 60,
        size: RecordSize::Auto,
        audio: AudioConfig {
            system: true,
            mic: false,
        },
        system_device: None,
        mic_device: None,
        mic_muted: false,
        mic_level_milli: 0,
        elapsed_ms: 0,
        paused: false,
        draw_on: false,
        tool: InkTool::Pen,
        color_idx: 0,
        thai: false,
        hover_idx: None,
        device_menu: None,
        countdown: 0,
        system_level_milli: 0,
        low_disk: false,
        trash_armed: false,
    };
    let setup_gif = BarViewState {
        target_label: "Window · Chrome".into(),
        format: RecordFormat::Gif,
        fps: 15,
        ..setup_mp4.clone()
    };
    let live = BarViewState {
        phase: BarPhase::Recording,
        target_label: "1280×720".into(),
        format: RecordFormat::Mp4,
        fps: 60,
        size: RecordSize::Auto,
        audio: AudioConfig {
            system: true,
            mic: true,
        },
        system_device: None,
        mic_device: None,
        mic_muted: false,
        mic_level_milli: 420,
        elapsed_ms: 12_400,
        paused: false,
        draw_on: true,
        tool: InkTool::Laser,
        color_idx: 1,
        thai: false,
        hover_idx: None,
        device_menu: None,
        countdown: 0,
        system_level_milli: 0,
        low_disk: false,
        trash_armed: false,
    };

    let setup_img = render_bar_image(&setup_mp4, 144);
    let gif_img = render_bar_image(&setup_gif, 144);
    let live_img = render_bar_image(&live, 144);
    assert!(setup_img.width > 300 && setup_img.height >= 56);
    assert!(live_img.height > setup_img.height);

    let (fw, fh) = (640u32, 360u32);
    let mut bgra = vec![0u8; fw as usize * fh as usize * 4];
    for y in 0..fh {
        for x in 0..fw {
            let i = ((y * fw + x) * 4) as usize;
            let grid = if x % 32 == 0 || y % 32 == 0 { 10 } else { 0 };
            bgra[i] = 36 + grid;
            bgra[i + 1] = 31 + grid;
            bgra[i + 2] = 30 + grid;
            bgra[i + 3] = 255;
        }
    }
    for y in 60..280 {
        for x in 80..540 {
            let i = ((y * fw + x) * 4) as usize;
            let border = !(82..538).contains(&x) || !(62..278).contains(&y);
            bgra[i] = if border { 85 } else { 44 };
            bgra[i + 1] = if border { 80 } else { 39 };
            bgra[i + 2] = if border { 76 } else { 39 };
        }
    }

    let mut board = InkBoard::new();
    board.begin_stroke(InkTool::Rect, INK_COLORS[1], 110.0, 90.0, 0);
    board.move_stroke(310.0, 210.0, 10);
    board.end_stroke();
    board.begin_stroke(InkTool::Arrow, INK_COLORS[2], 500.0, 100.0, 20);
    board.move_stroke(330.0, 150.0, 30);
    board.end_stroke();
    board.begin_stroke(InkTool::Pen, INK_COLORS[3], 130.0, 240.0, 40);
    board.move_stroke(210.0, 220.0, 50);
    board.move_stroke(280.0, 250.0, 60);
    board.end_stroke();
    board.begin_stroke(InkTool::Laser, INK_COLORS[0], 360.0, 240.0, 100);
    for step in 1..15u64 {
        board.move_stroke(
            360.0 + step as f32 * 14.0,
            240.0 - (step as f32 * 0.4).sin() * 26.0,
            100 + step * 35,
        );
    }
    board.end_stroke();
    board.composite_onto_bgra(&mut bgra, fw, fh, 700);
    let frame_img = Image::from_bgra(fw, fh, bgra).expect("valid frame image");

    if let Some(dir) = std::env::var_os("SNAPRKAPS_PREVIEW_DIR") {
        let dir = PathBuf::from(dir);
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(
            dir.join("preview-rec-setup.png"),
            png::encode(&setup_img).expect("png"),
        )
        .expect("write preview-rec-setup.png");
        std::fs::write(
            dir.join("preview-rec-setup-gif.png"),
            png::encode(&gif_img).expect("png"),
        )
        .expect("write preview-rec-setup-gif.png");
        std::fs::write(
            dir.join("preview-rec-live.png"),
            png::encode(&live_img).expect("png"),
        )
        .expect("write preview-rec-live.png");
        std::fs::write(
            dir.join("preview-rec-frame.png"),
            png::encode(&frame_img).expect("png"),
        )
        .expect("write preview-rec-frame.png");
    }
}

#[test]
fn setup_device_tag_and_live_mic_mute_button_layout() {
    let base = BarViewState {
        phase: BarPhase::Setup,
        target_label: "1280×720".into(),
        format: RecordFormat::Mp4,
        fps: 30,
        size: RecordSize::Auto,
        audio: AudioConfig {
            system: true,
            mic: true,
        },
        system_device: None,
        mic_device: None,
        mic_muted: false,
        mic_level_milli: 0,
        elapsed_ms: 0,
        paused: false,
        draw_on: false,
        tool: InkTool::Pen,
        color_idx: 0,
        thai: false,
        hover_idx: None,
        device_menu: None,
        countdown: 0,
        system_level_milli: 0,
        low_disk: false,
        trash_armed: false,
    };
    let plain_setup = layout_bar(&base, 96);
    let with_dev = layout_bar(
        &BarViewState {
            mic_device: Some("Microphone (USB)".into()),
            ..base.clone()
        },
        96,
    );
    let mic_btn = with_dev
        .buttons
        .iter()
        .find(|b| b.cmd == BarCmd::ToggleMicAudio)
        .expect("mic toggle button");
    assert_eq!(mic_btn.icon, Some(BarIcon::Mic));
    assert_eq!(mic_btn.label, "USB");
    assert!(!mic_btn.tooltip.is_empty());
    assert!(with_dev.width > plain_setup.width);

    let live_unmuted = BarViewState {
        phase: BarPhase::Recording,
        mic_level_milli: 450,
        ..base.clone()
    };
    let live_layout = layout_bar(&live_unmuted, 96);
    assert!(live_layout.buttons.iter().any(|b| {
        b.cmd == BarCmd::ToggleMicMute
            && b.icon == Some(BarIcon::Mic)
            && b.label.is_empty()
            && !b.tooltip.is_empty()
            && matches!(
                b.kind,
                BtnKind::MicMute {
                    muted: false,
                    level_milli: 450
                }
            )
    }));
    let live_img = render_bar_image(&live_unmuted, 96);
    assert!(live_img.width > 200);

    let live_muted = layout_bar(
        &BarViewState {
            mic_muted: true,
            ..live_unmuted
        },
        96,
    );
    assert!(live_muted
        .buttons
        .iter()
        .any(|b| b.cmd == BarCmd::ToggleMicMute && b.icon == Some(BarIcon::MicOff)));

    let gif_live = layout_bar(
        &BarViewState {
            phase: BarPhase::Recording,
            format: RecordFormat::Gif,
            ..base
        },
        96,
    );
    assert!(!gif_live
        .buttons
        .iter()
        .any(|b| b.cmd == BarCmd::ToggleMicMute));
}
