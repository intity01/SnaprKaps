//! Renders the Mode Bar offscreen with the real drawing code, so its look can be checked
//! without opening the overlay (which is excluded from screen capture). Run with:
//! `SNAPR_PREVIEW=<file.bmp> cargo test -p snaprkaps-overlay -- --ignored preview`

use std::time::Instant;

use snaprkaps_capture::Gpu;
use snaprkaps_core::apps_list::{AppGroup, AppWindow};
use snaprkaps_core::bar::{self, BarInput, BarKeyText, BarLayout, BarStyle, PopupKind};
use snaprkaps_core::{CaptureMode, Monitor, Point, Rect};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows_core::Result;

use crate::bar_cache::BarCache;
use crate::bar_layer::{BarLayer, BarView};
use crate::bar_res::BarResources;

const WIDTH: u32 = 900;
const ROW: i32 = 250;
const ROWS: i32 = 4;

fn apps() -> Vec<AppGroup> {
    [
        "Brave", "Discord", "Code", "Explorer", "Spotify", "Notepad", "Steam", "Paint",
    ]
    .iter()
    .enumerate()
    .map(|(i, name)| AppGroup {
        exe_name: format!("{name}.exe"),
        display_name: (*name).into(),
        windows: (0..1 + usize::from(i % 3 == 0))
            .map(|w| AppWindow {
                hwnd: (i * 10 + w) as isize,
                exe_name: format!("{name}.exe"),
                display_name: (*name).into(),
                title: format!("{name} window {w}"),
                z_order: w,
            })
            .collect(),
    })
    .collect()
}

struct Scene {
    thai: bool,
    dpi: u32,
    mode: CaptureMode,
    style: BarStyle,
    /// Item under the pointer.
    hover: Option<usize>,
    popup: bool,
    dim: bool,
}

fn layout(scene: &Scene, row: i32) -> (BarLayout, Option<Point>) {
    let keys = BarKeyText {
        region: "1".into(),
        window: "2".into(),
        fullscreen: "3".into(),
        apps: ["4", "5", "6", "7", "8", "9"].map(String::from),
        cancel: "Esc".into(),
        hide: "Tab".into(),
        ..Default::default()
    };
    let apps = apps();
    let input = BarInput {
        monitor: Monitor {
            rect: Rect::from_size(0, row * ROW, WIDTH as i32, ROW),
            dpi: scene.dpi,
            primary: true,
        },
        monitor_count: 2,
        mode: scene.mode,
        apps: &apps,
        thai: scene.thai,
        style: scene.style,
        keys: &keys,
        extra_items: &[],
    };
    let mut built = bar::build_bar(&input, None);
    if scene.popup {
        if let Some((_, anchor)) = built
            .items
            .iter()
            .find(|(it, _)| it.action == bar::BarAction::OpenMonitors)
        {
            let anchor = *anchor;
            built = bar::build_bar(&input, Some((&PopupKind::Monitors, anchor)));
        }
    }
    let hover = scene
        .hover
        .and_then(|i| built.items.get(i))
        .map(|(_, r)| Point::new((r.left + r.right) / 2, (r.top + r.bottom) / 2));
    (built, hover)
}

fn bitmap(dc: &ID2D1DeviceContext, options: D2D1_BITMAP_OPTIONS) -> Result<ID2D1Bitmap1> {
    let props = D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: options,
        colorContext: std::mem::ManuallyDrop::new(None),
    };
    let size = D2D_SIZE_U {
        width: WIDTH,
        height: (ROW * ROWS) as u32,
    };
    // SAFETY: valid device context and descriptor; no initial pixel data.
    unsafe { dc.CreateBitmap(size, None, 0, &props) }
}

/// A 32-bit top-down BMP.
fn bmp_file(pixels: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(54 + pixels.len());
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(54 + pixels.len() as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(-(height as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    out.extend_from_slice(pixels);
    out
}

#[test]
#[ignore = "needs a Direct3D device; writes a picture to SNAPR_PREVIEW"]
fn preview() -> Result<()> {
    let Some(path) = std::env::var_os("SNAPR_PREVIEW") else {
        return Ok(());
    };
    let base = BarStyle::default();
    let scenes = [
        Scene {
            thai: true,
            dpi: 96,
            mode: CaptureMode::Region,
            style: base,
            hover: None,
            popup: false,
            dim: false,
        },
        Scene {
            thai: false,
            dpi: 96,
            mode: CaptureMode::Window,
            style: base,
            hover: Some(6),
            popup: false,
            dim: false,
        },
        Scene {
            thai: true,
            dpi: 144,
            mode: CaptureMode::Fullscreen,
            style: BarStyle {
                bottom: true,
                merge_monitors: true,
                max_apps: 4,
                ..base
            },
            hover: Some(1),
            popup: false,
            dim: false,
        },
        Scene {
            thai: false,
            dpi: 96,
            mode: CaptureMode::Region,
            style: BarStyle {
                bottom: true,
                merge_monitors: true,
                max_apps: 4,
                ..base
            },
            hover: None,
            popup: true,
            dim: true,
        },
    ];

    let gpu = Gpu::new()?;
    // SAFETY: standard Direct2D setup on our own device; every object outlives its use, and the
    // mapped memory is read only between Map and Unmap.
    unsafe {
        let factory: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let dc = factory
            .CreateDevice(&gpu.dxgi)?
            .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
        dc.SetDpi(96.0, 96.0);
        let target = bitmap(&dc, D2D1_BITMAP_OPTIONS_TARGET)?;
        let read = bitmap(
            &dc,
            D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
        )?;
        dc.SetTarget(&target);
        let mut res = BarResources::new(&dc)?;
        let mut cache = BarCache::default();
        let now = Instant::now();
        let built: Vec<_> = (0..)
            .zip(&scenes)
            .map(|(row, s)| (s, layout(s, row)))
            .collect();
        let mut layers = Vec::new();
        for (scene, (layout, hover)) in &built {
            let (bmp, surface) =
                cache.ensure_cached(&dc, &target, &mut res, scene.dpi, layout, *hover)?;
            let view = BarView {
                layout,
                dpi: scene.dpi,
                hover: *hover,
                dim_idle: scene.dim,
                animate: false,
                pressed: false,
            };
            let mut layer = None;
            BarLayer::advance(&mut layer, &view, &bmp, surface, now);
            layers.push((view, layer));
        }
        dc.BeginDraw();
        dc.Clear(Some(&D2D1_COLOR_F {
            r: 0.45,
            g: 0.5,
            b: 0.56,
            a: 1.0,
        }));
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
        for (view, layer) in &layers {
            if let Some(layer) = layer {
                let screen = Rect::from_size(0, 0, i32::MAX / 2, i32::MAX / 2);
                layer.draw(&dc, &mut res, view, Point::new(0, 0), now, screen);
            }
        }
        dc.EndDraw(None, None)?;
        read.CopyFromBitmap(None, &target, None)?;
        let map = read.Map(D2D1_MAP_OPTIONS_READ)?;
        let height = (ROW * ROWS) as u32;
        let mut pixels = Vec::new();
        for y in 0..height {
            let row = std::slice::from_raw_parts(
                map.bits.add((y * map.pitch) as usize),
                (WIDTH * 4) as usize,
            );
            pixels.extend_from_slice(row);
        }
        read.Unmap()?;
        std::fs::write(path, bmp_file(&pixels, WIDTH, height)).expect("write preview");
    }
    Ok(())
}
