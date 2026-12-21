//! Draws every Settings tab to a PNG without opening a window, to compare with the design:
//! `SNAPR_SHOT_DIR=... cargo test -p snaprkaps-editor -- --ignored settings_pictures`

use std::sync::Arc;

use snaprkaps_annotate::frame::{FrameBg, FrameSettings};
use snaprkaps_annotate::Image;
use snaprkaps_settings::{KeyScope, StartupState};
use windows::Win32::Foundation::HWND;
use windows61::Win32::Graphics::Direct3D11::*;
use windows61::Win32::Graphics::Dxgi::Common::*;

use super::{show, toolbar::TABS, SettingsState};
use crate::gfx::Gpu;
use crate::prefs_bridge::{AppCandidate, AppPicture};
use crate::prefs_keys::KeyManagerState;
use crate::prefs_slots::KeySlot;
use crate::{fields, tokens};

/// The window's content at 100%; `SNAPR_SHOT_HEIGHT` shows more of the long tabs.
const SIZE: (u32, u32) = (740, 671);

/// Dark Mica over a grey wallpaper, or with transparency effects off.
const MICA: u8 = 0x20;

fn size() -> (u32, u32) {
    let tall = std::env::var("SNAPR_SHOT_HEIGHT").ok();
    (SIZE.0, tall.and_then(|h| h.parse().ok()).unwrap_or(SIZE.1))
}

/// The mock-up's frame, with a background of our own; `SNAPR_SHOT_FRAME=off` leaves it out.
fn sample_frame() -> FrameSettings {
    FrameSettings {
        enabled: std::env::var("SNAPR_SHOT_FRAME").as_deref() != Ok("off"),
        background: FrameBg::Gradient("midnight_steel".into()),
        padding: 38,
        ..Default::default()
    }
}

/// The mock-up's apps, each with a plain tile for an icon.
fn sample_apps() -> Vec<AppCandidate> {
    let tile = |[r, g, b]: [u8; 3]| AppPicture {
        width: 32,
        height: 32,
        rgba: [r, g, b, 255].repeat(32 * 32),
    };
    [
        ("Chrome", [0x5B, 0xA3, 0xF5]),
        ("Figma", [0xF2, 0xA1, 0x4E]),
        ("Notepad", [0x7F, 0xD1, 0x8B]),
        ("Word", [0x8F, 0xA6, 0xFF]),
        ("Slack", [0xE5, 0x8B, 0xB5]),
        ("Excel", [0x5C, 0xC7, 0xB2]),
    ]
    .map(|(name, color)| AppCandidate {
        exe_name: format!("{}.exe", name.to_lowercase()),
        display_name: name.into(),
        icon: Some(tile(color)),
    })
    .into()
}

#[test]
#[ignore = "writes pictures to SNAPR_SHOT_DIR"]
fn settings_pictures() {
    let Ok(dir) = std::env::var("SNAPR_SHOT_DIR") else {
        return;
    };
    let gpu = Gpu::new().expect("a Direct3D device");
    let (width, height) = size();
    for (tab, name) in TABS {
        let mut host = fields::tests::host();
        host.open_apps = Arc::new(sample_apps);
        host.settings.pinned_apps = vec!["chrome.exe".into(), "figma.exe".into()];
        host.settings.bar.bottom = true;
        host.settings.replace_windows_keys = true;
        host.startup_state = StartupState::Enabled;
        host.settings.bar.hint = true;
        host.settings.bar.max_apps = 4;
        host.settings.frame = sample_frame();
        let (mut settings, mut fp) = (host.settings.clone(), None);
        let mut st = SettingsState::new(&host);
        st.tab = tab;
        st.own_title = true;
        let mut km = KeyManagerState::default();
        if std::env::var("SNAPR_SHOT_KEYS").is_ok() {
            // A conflict, a changed key being recorded and an open fold.
            settings.hotkey_repeat = None;
            settings.bar_keys.window = settings.bar_keys.region;
            settings.editor_keys.zoom_fit = settings.editor_keys.zoom_actual;
            km.open = Some(KeyScope::CaptureBar);
            km.recording = Some(KeySlot::HotkeyFullscreen);
        }
        let ctx = egui::Context::default();
        tokens::apply_a2(&ctx);
        super::fonts::apply(&ctx);
        let mut renderer = egui_directx11::Renderer::new(&gpu.device).expect("renderer");
        let mut picture = None;
        // Two frames: the first one measures.
        for _ in 0..2 {
            let size = egui::vec2(width as f32, height as f32);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                ..Default::default()
            };
            let out = ctx.run(input, |ctx| {
                let frame = egui::Frame::new();
                egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
                    show(
                        ui,
                        HWND::default(),
                        &mut settings,
                        &mut fp,
                        &mut st,
                        &mut km,
                        &host,
                    );
                });
            });
            picture = Some(render(&gpu, &mut renderer, &ctx, out, (width, height)));
        }
        let img = picture.expect("two frames were drawn");
        let png = snaprkaps_annotate::png::encode(&img).expect("png");
        std::fs::write(format!("{dir}/settings-{name}.png"), png).expect("write the picture");
    }
}

/// Draws one egui frame into a picture.
pub(crate) fn render(
    gpu: &Gpu,
    renderer: &mut egui_directx11::Renderer,
    ctx: &egui::Context,
    out: egui::FullOutput,
    (width, height): (u32, u32),
) -> Image {
    let mut desc = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
        ..Default::default()
    };
    let (mut target, mut staging, mut rtv) = (None, None, None);
    // SAFETY: plain creation calls on a live device; the out pointers are valid.
    unsafe {
        gpu.device
            .CreateTexture2D(&desc, None, Some(&mut target))
            .expect("target");
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        gpu.device
            .CreateTexture2D(&desc, None, Some(&mut staging))
            .expect("staging");
    }
    let (target, staging) = (target.expect("set"), staging.expect("set"));
    // SAFETY: the texture is live and can be a render target.
    unsafe {
        gpu.device
            .CreateRenderTargetView(&target, None, Some(&mut rtv))
            .expect("view");
    }
    let rtv = rtv.expect("set");
    let (rout, _, _) = egui_directx11::split_output(out);
    // SAFETY: clearing a live render target, as the window does before each frame.
    unsafe {
        gpu.context
            .ClearRenderTargetView(&rtv, &super::clear_color(true));
    }
    renderer
        .render(&gpu.context, &rtv, ctx, rout, 1.0)
        .expect("draw");
    let mut bgra = Vec::with_capacity((width * height * 4) as usize);
    // SAFETY: `staging` is a readable copy of `target`; each row read is within RowPitch.
    unsafe {
        gpu.context.CopyResource(&staging, &target);
        let mut map = D3D11_MAPPED_SUBRESOURCE::default();
        gpu.context
            .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut map))
            .expect("map");
        for y in 0..height {
            let row = map.pData.cast::<u8>().add((y * map.RowPitch) as usize);
            for px in std::slice::from_raw_parts(row, width as usize * 4).chunks_exact(4) {
                // Windows lays the premultiplied picture over its glass, in gamma.
                let over = |c: u8| {
                    c.saturating_add((u32::from(MICA) * (255 - u32::from(px[3])) / 255) as u8)
                };
                bgra.extend_from_slice(&[over(px[2]), over(px[1]), over(px[0]), 0xFF]);
            }
        }
        gpu.context.Unmap(&staging, 0);
    }
    Image::from_bgra(width, height, bgra).expect("sized to match")
}
