//! Spike for SNAPR-002 assumption 2: can an egui (Direct3D 11) window show its first frame
//! within 150 ms in a cold process? Prints the time of every stage in milliseconds.
//!
//! cargo run --release -p snapr-editor --example cold_frame

#![allow(clippy::undocumented_unsafe_blocks)]

use std::time::Instant;

use windows::core::{w, Interface};
use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::*;

const W: u32 = 1600;
const H: u32 = 900;

extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

fn main() -> windows::core::Result<()> {
    let t0 = Instant::now();
    let mut marks: Vec<(&str, f64)> = Vec::new();
    let mark = |name, marks: &mut Vec<_>| marks.push((name, t0.elapsed().as_secs_f64() * 1e3));

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    // Stand-in for the capture the editor receives: a 1920x1080 gradient.
    let (iw, ih) = (1920usize, 1080usize);
    let rgba: Vec<u8> = (0..iw * ih)
        .flat_map(|i| {
            [
                (i % iw * 255 / iw) as u8,
                (i / iw * 255 / ih) as u8,
                128,
                255,
            ]
        })
        .collect();
    mark("start", &mut marks);

    let (device, ctx) = unsafe {
        let mut device = None;
        let mut ctx = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut ctx),
        )?;
        (
            device.expect("D3D11CreateDevice succeeded, so it set the device"),
            ctx.expect("D3D11CreateDevice succeeded, so it set the context"),
        )
    };
    mark("d3d11 device (warm in snapr)", &mut marks);

    let prewarm = std::env::args().any(|a| a == "--prewarm");
    if prewarm {
        // snapr's overlay already owns a swap chain on this device; emulate that.
        let mut ignore = Vec::new();
        open(&device, &ctx, &rgba, (iw, ih), false, t0, &mut ignore)?;
    }
    mark("prewarm (hidden swap chain like the overlay)", &mut marks);
    open(&device, &ctx, &rgba, (iw, ih), true, t0, &mut marks)?;
    let first_done = marks.len();
    open(&device, &ctx, &rgba, (iw, ih), true, t0, &mut marks)?;
    let mut prev = 0.0;
    for (name, t) in &marks {
        println!("{t:8.1} ms  (+{:6.1})  {name}", t - prev);
        prev = *t;
    }
    let first = marks[first_done - 1].1 - marks[2].1;
    let second = marks[marks.len() - 1].1 - marks[first_done - 1].1;
    println!("prewarm={prewarm} first editor {first:.1} ms, second editor {second:.1} ms (device excluded)");
    Ok(())
}

#[allow(clippy::too_many_lines)]
fn open(
    device: &ID3D11Device,
    ctx: &ID3D11DeviceContext,
    rgba: &[u8],
    (iw, ih): (usize, usize),
    show: bool,
    t0: Instant,
    marks: &mut Vec<(&'static str, f64)>,
) -> windows::core::Result<HWND> {
    let mark = |name, marks: &mut Vec<_>| marks.push((name, t0.elapsed().as_secs_f64() * 1e3));
    let hwnd = unsafe {
        let hinst = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            lpszClassName: w!("snapr-editor-spike"),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        RegisterClassW(&class); // fails harmlessly the second time
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("snapr-editor-spike"),
            w!("snapr editor (spike)"),
            WS_OVERLAPPEDWINDOW,
            100,
            100,
            W as i32,
            H as i32,
            None,
            None,
            Some(hinst.into()),
            None,
        )?
    };
    mark("window created", marks);

    let swap: IDXGISwapChain1 = unsafe {
        let dxgi: IDXGIDevice = device.cast()?;
        let factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: W,
            Height: H,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            ..Default::default()
        };
        factory.CreateSwapChainForHwnd(device, hwnd, &desc, None, None)?
    };
    let rtv = unsafe {
        let back: ID3D11Texture2D = swap.GetBuffer(0)?;
        let mut rtv = None;
        device.CreateRenderTargetView(&back, None, Some(&mut rtv))?;
        rtv.expect("CreateRenderTargetView succeeded, so it set the view")
    };
    mark("swap chain", marks);

    let egui_ctx = egui::Context::default();
    phantom_kit::theme::apply_theme(&egui_ctx);
    if let Ok(thai) = std::fs::read(r"C:\Windows\Fonts\LeelawUI.ttf") {
        let mut fonts = egui::FontDefinitions::default();
        fonts
            .font_data
            .insert("thai".into(), egui::FontData::from_owned(thai).into());
        for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(fam).or_default().push("thai".into());
        }
        egui_ctx.set_fonts(fonts);
    }
    let mut renderer = egui_directx11::Renderer::new(device)?;
    mark("egui context + theme + renderer", marks);

    let image = egui::ColorImage::from_rgba_unmultiplied([iw, ih], rgba);
    let tex = egui_ctx.load_texture("capture", image, egui::TextureOptions::LINEAR);
    mark("capture texture queued", marks);

    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(W as f32, H as f32),
        )),
        ..Default::default()
    };
    let out = egui_ctx.run(input, |ctx| {
        egui::TopBottomPanel::top("tools").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for t in [
                    "Arrow",
                    "Rect",
                    "Pen",
                    "Highlight",
                    "Text",
                    "Step",
                    "Blur",
                    "Pixelate",
                    "Crop",
                    "ข้อความไทย",
                ] {
                    let _ = ui.button(t);
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(egui::Image::new(&tex).fit_to_exact_size(ui.available_size()));
        });
    });
    mark("egui frame laid out", marks);

    let (rout, _, _) = egui_directx11::split_output(out);
    unsafe {
        ctx.ClearRenderTargetView(&rtv, &[0.1, 0.1, 0.12, 1.0]);
    }
    renderer.render(ctx, &rtv, &egui_ctx, rout, 1.0)?;
    unsafe {
        swap.Present(1, DXGI_PRESENT(0)).ok()?;
        if show {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
        let _ = DwmFlush();
    }
    mark("first frame presented + shown", marks);

    Ok(hwnd)
}
