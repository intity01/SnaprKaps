use super::*;

fn mon(x: i32, y: i32, w: i32, h: i32, dpi: u32, primary: bool) -> Monitor {
    Monitor {
        rect: Rect::from_size(x, y, w, h),
        dpi,
        primary,
    }
}

/// 1920x1080 at 100 % (primary) with a 3840x2160 at 150 % to its right.
fn mixed_dpi() -> Desktop {
    Desktop::new(vec![
        mon(0, 0, 1920, 1080, 96, true),
        mon(1920, 0, 3840, 2160, 144, false),
    ])
}

/// A portrait 1440x2560 at 125 % left of the primary, so x is negative and there is a hole.
fn portrait_left() -> Desktop {
    Desktop::new(vec![
        mon(0, 0, 2560, 1440, 96, true),
        mon(-1440, -560, 1440, 2560, 120, false),
    ])
}

#[test]
fn bounds_cover_every_monitor() {
    assert_eq!(mixed_dpi().bounds(), Rect::new(0, 0, 5760, 2160));
    assert_eq!(portrait_left().bounds(), Rect::new(-1440, -560, 2560, 2000));
}

#[test]
fn monitor_lookup_across_dpi() {
    let d = mixed_dpi();
    assert_eq!(d.monitor_at(Point::new(1919, 500)).unwrap().dpi, 96);
    assert_eq!(d.monitor_at(Point::new(1920, 500)).unwrap().dpi, 144);
    // Below the 1080-high primary there is no monitor: a hole in the virtual screen.
    assert!(d.monitor_at(Point::new(100, 1500)).is_none());
    assert_eq!(d.nearest_monitor(Point::new(100, 1500)).unwrap().dpi, 96);
}

#[test]
fn ui_sizes_follow_each_monitor_scale() {
    let d = mixed_dpi();
    assert_eq!(d.monitors()[0].px(2.0), 2);
    assert_eq!(d.monitors()[1].px(2.0), 3);
    assert_eq!(d.monitors()[1].px(0.1), 1, "never thinner than one pixel");
}

#[test]
fn negative_coordinates_map_to_canvas_from_zero() {
    let d = portrait_left();
    assert_eq!(d.origin(), Point::new(-1440, -560));
    let placements = d.canvas_placements();
    assert_eq!(
        placements[0].1,
        Point::new(1440, 560),
        "primary sits right of the portrait"
    );
    assert_eq!(placements[1].1, Point::new(0, 0));
    let sel = Rect::new(-1440, -560, -1430, -550);
    assert_eq!(d.to_canvas(sel), Some(Rect::new(0, 0, 10, 10)));
}

#[test]
fn selection_across_monitors_splits_per_monitor() {
    let d = mixed_dpi();
    let sel = Rect::new(1800, 100, 2100, 300);
    let parts = d.split(sel);
    assert_eq!(
        parts,
        vec![
            (0, Rect::new(1800, 100, 1920, 300)),
            (1, Rect::new(1920, 100, 2100, 300))
        ]
    );
    let total: i32 = parts.iter().map(|(_, r)| r.width() * r.height()).sum();
    assert_eq!(
        total,
        sel.width() * sel.height(),
        "no pixel lost or doubled at the seam"
    );
}

#[test]
fn selection_over_a_hole_keeps_only_real_pixels() {
    let d = mixed_dpi();
    let sel = Rect::new(1000, 1000, 2000, 1200);
    let parts = d.split(sel);
    assert_eq!(
        parts,
        vec![
            (0, Rect::new(1000, 1000, 1920, 1080)),
            (1, Rect::new(1920, 1000, 2000, 1200))
        ]
    );
    assert_eq!(
        d.to_canvas(sel),
        Some(sel),
        "canvas keeps the full box; the hole is filled black"
    );
}

#[test]
fn selection_off_screen_is_none() {
    assert_eq!(mixed_dpi().to_canvas(Rect::new(-50, -50, -1, -1)), None);
}
