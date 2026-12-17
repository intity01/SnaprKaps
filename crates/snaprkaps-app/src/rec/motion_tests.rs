use std::time::Duration;

use snaprkaps_core::Rect;

use super::super::plate::{clamp_middle, even};
use super::super::steps::{bar, tests::ready_view};
use super::*;

const WORK: Rect = Rect::new(0, 0, 1920, 1040);

fn sheet() -> Sheet {
    bar(&ready_view(), &|s, _| s.chars().count() as f32 * 7.0)
}

fn after(t0: Instant, ms: u64) -> Instant {
    t0 + Duration::from_millis(ms)
}

#[test]
fn bar_keeps_its_centre_when_it_resizes() {
    let t0 = Instant::now();
    let s = sheet();
    let mut m = Motion::new(&s, 300.0, 960, false, true, t0);
    for (i, w) in [251.0, 300.0].into_iter().enumerate() {
        let from = after(t0, 1000 * (i as u64 + 1));
        m.change(&s, w, clamp_middle(960, even(w), WORK), true, from);
        for ms in (0..=600).step_by(20) {
            let f = m.frame(after(from, ms));
            assert_eq!(f.middle, 960.0, "the middle never moves");
        }
        assert_eq!(m.frame(after(from, 600)).width, w);
    }
}

#[test]
fn bar_stays_inside_the_work_area_when_it_grows() {
    assert_eq!(clamp_middle(1800, 400, WORK), 1720);
    assert_eq!(clamp_middle(100, 400, WORK), 200);
    // Wider than the screen: its left end stays in reach.
    assert_eq!(clamp_middle(500, 2400, WORK), 1200);
}

#[test]
fn glass_motion_bar_changes_width_with_a_spring_and_then_rests() {
    let t0 = Instant::now();
    let s = sheet();
    let mut m = Motion::new(&s, 300.0, 960, false, true, t0);
    let t1 = after(t0, 1000);
    assert!(m.next(t1).is_none(), "at rest it asks for no frames");
    m.change(&s, 500.0, 960, true, t1);
    let widest = (0..520)
        .map(|ms| m.frame(after(t1, ms)).width)
        .fold(0.0, f32::max);
    assert!((510.0..540.0).contains(&widest), "{widest}");
    assert_eq!(m.frame(t1).words, 0.0, "new controls fade in");
    assert!(m.next(after(t1, 500)).is_some());
    let end = after(t1, 521);
    assert!(m.next(end).is_none());
    assert_eq!((m.frame(end).width, m.frame(end).words), (500.0, 1.0));
}

#[test]
fn glass_motion_bar_is_there_at_once_when_animations_are_off() {
    let t0 = Instant::now();
    let s = sheet();
    let mut m = Motion::new(&s, 300.0, 960, true, false, t0);
    assert_eq!(m.frame(t0).open, (1.0, 1.0));
    m.change(&s, 500.0, 700, true, t0);
    let f = m.frame(t0);
    assert_eq!((f.width, f.middle, f.words), (500.0, 700.0, 1.0));
    assert!(m.next(t0).is_none());
}

#[test]
fn glass_motion_name_waits_a_second_and_a_click_hides_it() {
    let t0 = Instant::now();
    let s = sheet();
    let mut m = Motion::new(&s, 300.0, 960, false, true, t0);
    let t1 = after(t0, 1000);
    let at = s.parts[1].area.centre();
    m.point(Some(at), &s, t1);
    assert_eq!(m.frame(after(t1, 990)).tip, 0.0);
    assert_eq!(m.frame(after(t1, 1400)).tip, 1.0);
    assert!(m.next(after(t1, 1400)).is_none(), "then it rests again");
    m.press(1, after(t1, 1500));
    assert_eq!(m.frame(after(t1, 1500)).tip, 0.0);
    assert_eq!(m.release(after(t1, 1600)), Some(1));
    assert_eq!(m.release(after(t1, 1700)), None);
}
