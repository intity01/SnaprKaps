use super::*;
use snaprkaps_annotate::frame::FrameAspect;
use snaprkaps_annotate::shape::RectF;

#[test]
fn output_dimensions_reflect_crop_and_frame_settings() {
    let mut doc = Doc::new(800, 600);
    let mut style = FrameSettings::default();
    assert_eq!(output_dimensions(&doc, &style), (800, 600));

    doc.crop = Some(RectF::from_points(
        Pt::new(10.0, 20.0),
        Pt::new(310.0, 220.0),
    ));
    assert_eq!(output_dimensions(&doc, &style), (300, 200));

    style.enabled = true;
    style.padding = 40;
    style.window_bar = true;
    style.aspect = FrameAspect::Auto;
    assert_eq!(output_dimensions(&doc, &style), (380, 308));

    style.aspect = FrameAspect::Ratio16x9;
    let laid = frame::layout(300, 200, &style);
    let (w, h) = output_dimensions(&doc, &style);
    assert_eq!((w, h), (laid.width, laid.height));
    assert!(w >= 380 && h >= 308);
    assert!((w as f32 / h as f32 - 16.0 / 9.0).abs() < 0.01);
}

#[test]
fn output_preview_lifecycle_toggles_and_clears_state() {
    let mut preview = OutputPreview::new();
    assert!(!preview.inspecting);
    assert!(preview.tiles().is_none());

    preview.enter();
    assert!(preview.inspecting);

    preview.pan = Some(PointerButton::Primary);
    preview.exit();
    assert!(!preview.inspecting);
    assert_eq!(preview.pan, None);
    assert!(preview.tiles().is_none());
}

#[test]
fn sync_zoom_resets_only_when_dimensions_change() {
    let mut preview = OutputPreview::new();
    let ctx = egui::Context::default();
    let img = Image::filled(800, 600, [10, 20, 30, 255]);
    preview.update(&ctx, 1, &FrameSettings::default(), &img);
    preview.show_next();
    preview.zoom.scale = 1.5;
    preview.zoom.fit = false;
    preview.pan = Some(PointerButton::Middle);

    let style2 = FrameSettings {
        corner_radius: 12,
        ..Default::default()
    };
    preview.update(&ctx, 2, &style2, &img);
    preview.show_next();
    assert_eq!(preview.zoom.scale, 1.5);
    assert!(!preview.zoom.fit);
    assert_eq!(preview.pan, Some(PointerButton::Middle));

    let img2 = Image::filled(400, 300, [10, 20, 30, 255]);
    preview.update(&ctx, 3, &style2, &img2);
    preview.show_next();
    assert!(preview.zoom.fit);
    assert_eq!(preview.zoom.scale, 1.0);
    assert_eq!(preview.pan, None);
}

/// A slider of the Frame panel changes the result after the big picture was painted in the same
/// frame: what is painted has to keep its textures until the next one.
#[test]
fn output_preview_keeps_painted_tiles_until_the_next_frame() {
    let ctx = egui::Context::default();
    let img = Image::filled(800, 600, [10, 20, 30, 255]);
    let mut preview = OutputPreview::new();
    preview.update(&ctx, 1, &FrameSettings::default(), &img);
    preview.show_next();
    let _ = ctx.run(egui::RawInput::default(), |_| {});

    let style = FrameSettings {
        padding: 99,
        ..Default::default()
    };
    let freed = ctx.run(egui::RawInput::default(), |ctx| {
        preview.show_next();
        assert!(preview.tiles().is_some(), "painted here");
        preview.update(ctx, 1, &style, &img);
        assert!(!preview.is_stale(1, &style), "rendered once, not again");
    });
    assert!(freed.textures_delta.free.is_empty(), "still being drawn");
    let freed = ctx.run(egui::RawInput::default(), |_| preview.show_next());
    assert_eq!(freed.textures_delta.free.len(), 4, "the old 2 x 2 tiles");
}
