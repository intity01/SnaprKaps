//! Draws every Settings tab to a PNG without opening a window, to compare with the design:
//! `SNAPR_SHOT_DIR=... cargo test -p snaprkaps-editor -- --ignored settings_pictures`

use snaprkaps_annotate::Image;
use windows::Win32::Foundation::HWND;
use windows61::Win32::Graphics::Direct3D11::*;
use windows61::Win32::Graphics::Dxgi::Common::*;

use super::{show, toolbar::TABS, SettingsState};
use crate::gfx::Gpu;
use crate::prefs_keys::KeyManagerState;
use crate::{fields, tokens, ui};

const SIZE: (u32, u32) = (780, 640);

#[test]
#[ignore = "writes pictures to SNAPR_SHOT_DIR"]
fn settings_pictures() {
    let Ok(dir) = std::env::var("SNAPR_SHOT_DIR") else {
        return;
    };
    let gpu = Gpu::new().expect("a Direct3D device");
    for (tab, name) in TABS {
        let host = fields::tests::host();
        let (mut settings, mut fp) = (host.settings.clone(), None);
        let mut st = SettingsState::new(&host);
        st.tab = tab;
        let mut km = KeyManagerState::default();
        let ctx = egui::Context::default();
        tokens::apply_a2(&ctx);
        ui::install_fonts(&ctx);
        let mut renderer = egui_directx11::Renderer::new(&gpu.device).expect("renderer");
        let mut picture = None;
        // Two frames: the first one measures.
        for _ in 0..2 {
            let size = egui::vec2(SIZE.0 as f32, SIZE.1 as f32);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                ..Default::default()
            };
            let out = ctx.run(input, |ctx| {
                let frame = egui::Frame::new().inner_margin(egui::Margin::same(16));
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
            picture = Some(render(&gpu, &mut renderer, &ctx, out));
        }
        let img = picture.expect("two frames were drawn");
        let png = snaprkaps_annotate::png::encode(&img).expect("png");
        std::fs::write(format!("{dir}/settings-{name}.png"), png).expect("write the picture");
    }
}

fn render(
    gpu: &Gpu,
    renderer: &mut egui_directx11::Renderer,
    ctx: &egui::Context,
    out: egui::FullOutput,
) -> Image {
    let mut desc = D3D11_TEXTURE2D_DESC {
        Width: SIZE.0,
        Height: SIZE.1,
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
            .ClearRenderTargetView(&rtv, &super::clear_color(false));
    }
    renderer
        .render(&gpu.context, &rtv, ctx, rout, 1.0)
        .expect("draw");
    let mut bgra = Vec::with_capacity((SIZE.0 * SIZE.1 * 4) as usize);
    // SAFETY: `staging` is a readable copy of `target`; each row read is within RowPitch.
    unsafe {
        gpu.context.CopyResource(&staging, &target);
        let mut map = D3D11_MAPPED_SUBRESOURCE::default();
        gpu.context
            .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut map))
            .expect("map");
        for y in 0..SIZE.1 {
            let row = map.pData.cast::<u8>().add((y * map.RowPitch) as usize);
            for px in std::slice::from_raw_parts(row, SIZE.0 as usize * 4).chunks_exact(4) {
                bgra.extend_from_slice(&[px[2], px[1], px[0], 0xFF]);
            }
        }
        gpu.context.Unmap(&staging, 0);
    }
    Image::from_bgra(SIZE.0, SIZE.1, bgra).expect("sized to match")
}
