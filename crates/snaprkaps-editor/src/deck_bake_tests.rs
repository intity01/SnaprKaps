use super::*;

fn plate(
    size: [usize; 2],
    ppp: f32,
    radius: f32,
    behind: Option<&Blurred>,
    marks: &[Mark],
) -> ColorImage {
    Sheet::new(size, ppp, radius, behind.is_none(), marks).over(behind)
}

fn sample(behind: Behind<'_>, marks: &[Mark]) -> ColorImage {
    let area = Rect::from_min_size(Pos2::new(100.0, 50.0), egui::vec2(200.0, 56.0));
    let blurred = Blurred::new(area, 1.0, behind);
    plate([200, 56], 1.0, 28.0, Some(&blurred), marks)
}

fn part(c: Color32) -> [f32; 3] {
    [c.r(), c.g(), c.b()].map(|v| f32::from(v) / 255.0)
}

#[test]
fn text_on_the_plate_is_readable_over_black_and_white() {
    for shade in [0.0, 1.0] {
        let image = sample(&|_, _| [shade; 3], &[]);
        for y in 12..44 {
            let under = part(image[(100, y)]);
            let text = glass::TEXT.map(|v| f32::from(v) / 255.0);
            assert!(glass::contrast(text, under) >= 4.5, "{shade} {y} {under:?}");
        }
    }
}

#[test]
fn the_picture_shows_through_softly() {
    // Black left of the plate's middle, white right of it.
    let image = sample(&|x, _| [f32::from(u8::from(x > 200.0)); 3], &[]);
    let at = |x| i32::from(image[(x, 28)].r());
    assert!(at(180) - at(20) > 40, "{} {}", at(20), at(180));
    let steepest = (20..180).map(|x| at(x + 1) - at(x)).max().unwrap_or(99);
    assert!(steepest <= 4, "a blur has no hard edge: {steepest}");
}

#[test]
fn corners_are_clear_and_the_solid_plate_needs_no_picture() {
    let image = plate([200, 56], 1.0, 28.0, None, &[]);
    assert_eq!(image[(0, 0)].a(), 0);
    assert_eq!(image[(199, 55)].a(), 0);
    let middle = image[(100, 28)];
    let solid = |v: u8| (0x23..=0x38).contains(&v);
    assert!(middle.a() == 255 && solid(middle.r()) && solid(middle.b()));
}

#[test]
fn marks_stay_where_they_are_put() {
    let r = Rect::from_min_size(Pos2::new(40.0, 8.0), egui::vec2(40.0, 40.0));
    let plain = plate([200, 56], 1.0, 28.0, None, &[]);
    let chosen = plate([200, 56], 1.0, 28.0, None, &[Mark::Thumb(r)]);
    assert!(chosen[(60, 28)].r() > plain[(60, 28)].r() + 30);
    assert_eq!(chosen[(120, 28)], plain[(120, 28)]);
    let key = plate([200, 56], 1.0, 28.0, None, &[Mark::Key(r, false)]);
    assert!(key[(60, 28)].r() == 255 && key[(60, 28)].b() < 100);
    let line = plate(
        [200, 56],
        1.0,
        28.0,
        None,
        &[Mark::Line(Pos2::new(100.5, 28.0))],
    );
    assert!(line[(100, 28)].r() > line[(99, 28)].r() + 30);
    assert_eq!(line[(101, 28)], plain[(101, 28)]);
}
