//! The recording bar's pieces on the desktop: the bar, the panel over it and the countdown's
//! number, all drawn with one device.

use std::time::Instant;

use snaprkaps_annotate::Image;
use snaprkaps_capture::Gpu;
use snaprkaps_core::glass::{MENU_GAP, MENU_SOLID};
use snaprkaps_core::Rect;
use snaprkaps_overlay::glass::Tween;
use snaprkaps_overlay::live::Stage;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};
use windows_core::Result;

use super::bar_cmd::{dock_bar, BarCmd, BarViewState, Menu};
use super::bar_win::MOVE_TIMER;
use super::countdown_win::Digit;
use super::paint::{Extras, LEVELS};
use super::plate::{even, Plate, Spot};
use super::sheet::Sheet;
use super::win_util::{monitor_work_and_dpi, work_area_for_hwnd};
use super::{panels, steps};

/// Space between the recorded area and the bar.
const DOCK_GAP: f32 = 14.0;
/// The meter runs for a whole recording, so at half the pace of the rest.
const METER_FRAME_MS: u32 = 33;
/// How long the sound meter takes from one reading to the next.
const METER_MS: u64 = 120;

pub(super) struct Bar {
    pub owner: HWND,
    pub cmd_msg: u32,
    stage: Stage,
    /// Drawing failed: make the device and everything on it anew at the next tick.
    lost: bool,
    view: BarViewState,
    pub bar: Plate,
    pub panel: Option<Plate>,
    extras: Extras,
    levels: ([f32; LEVELS], [f32; LEVELS]),
    meter: Tween,
    digit: Option<Digit>,
    /// While the bar is dragged: from the pointer to the bar's middle and top.
    pub drag: Option<(i32, i32)>,
    solid: f32,
    animate: bool,
}

fn sheets(stage: &Stage, view: &BarViewState) -> (Sheet, Option<Sheet>) {
    let measure = |s: &str, face| stage.kit().measure(s, face);
    (steps::bar(view, &measure), panels::panel(view, &measure))
}

impl Bar {
    pub fn new(
        to: (HWND, u32),
        target: Rect,
        view: BarViewState,
        gpu: Option<Gpu>,
    ) -> Result<Self> {
        // A device of its own costs the bar about 20 MB, so it shares the app's while that works.
        let shared = gpu.and_then(|gpu| Stage::new(&gpu).ok());
        let stage = shared.map_or_else(|| Stage::new(&Gpu::new()?), Ok)?;
        let (work, dpi) = monitor_work_and_dpi(target);
        let scale = dpi as f32 / 96.0;
        let (sheet, _) = sheets(&stage, &view);
        let (w, h) = (even(sheet.w * scale), (sheet.h * scale).round() as i32);
        let (x, top) = dock_bar(target, work, w, h, (DOCK_GAP * scale) as i32);
        let spot = Spot {
            scale,
            middle: x + w / 2,
            top,
            work,
            panel: false,
            above: false,
        };
        let solid = if crate::host::system_transparency() {
            0.0
        } else {
            1.0
        };
        let animate = crate::host::system_animations();
        let bar = Plate::new(&stage, sheet, &spot, solid, animate)?;
        Ok(Self {
            owner: to.0,
            cmd_msg: to.1,
            stage,
            lost: false,
            view,
            bar,
            panel: None,
            extras: Extras::default(),
            levels: Default::default(),
            meter: Tween::ease(1.0, METER_MS),
            digit: None,
            drag: None,
            solid,
            animate,
        })
    }

    /// Shows `view`.
    pub fn show(&mut self, view: BarViewState) {
        let now = Instant::now();
        let step = view.phase != self.view.phase;
        let (sheet, panel) = sheets(&self.stage, &view);
        let mut order = step;
        if sheet != self.bar.sheet {
            let done = self.bar.change(&self.stage, sheet, step, now);
            self.lost |= done.is_err();
        }
        let same = panels::same(&self.view, &view);
        self.view = view;
        match (panel, &mut self.panel) {
            (None, None) => {}
            (None, open) => *open = None,
            (Some(sheet), Some(open)) if same => {
                if sheet != open.sheet {
                    self.lost |= open.change(&self.stage, sheet, false, now).is_err();
                }
            }
            (Some(sheet), open) => {
                *open = None;
                match self.open_panel(sheet) {
                    Ok(p) => self.panel = Some(p),
                    Err(_) => self.lost = true,
                }
                order = true;
            }
        }
        self.name_side();
        if order {
            // The drawing layer may have come to the front meanwhile.
            self.bar.raise();
            if let Some(p) = &self.panel {
                p.raise();
            }
        }
        self.step();
    }

    /// Names go to the side of the bar that has no panel and lies on the screen.
    fn name_side(&mut self) {
        let work = work_area_for_hwnd(self.bar.win.0);
        let room = (42.0 * self.bar.scale) as i32;
        let up = self.panel.as_ref().is_some_and(|p| p.above);
        let below = up || self.bar.top - room < work.top;
        self.bar.name_below(below);
    }

    fn open_panel(&self, sheet: Sheet) -> Result<Plate> {
        let bar = self.bar.rect();
        let scale = self.bar.scale;
        let work = work_area_for_hwnd(self.bar.win.0);
        let asked = match &self.view.menu {
            Some(Menu::Video) => Some(BarCmd::OpenVideoMenu),
            Some(Menu::Devices(m)) if m.loopback => Some(BarCmd::OpenSystemDevices),
            Some(Menu::Devices(_)) => Some(BarCmd::OpenMicDevices),
            None => None,
        };
        let parts = &self.bar.sheet.parts;
        let from = parts
            .iter()
            .find(|p| asked.is_some() && (p.cmd == asked || p.more == asked));
        let middle = from.map_or(bar.left + bar.width() / 2, |p| {
            bar.left + (p.area.centre().0 * scale).round() as i32
        });
        let (gap, h) = (
            (MENU_GAP * scale).round() as i32,
            (sheet.h * scale).round() as i32,
        );
        let above = bar.top - gap - h >= work.top;
        let spot = Spot {
            scale,
            middle,
            top: if above {
                bar.top - gap - h
            } else {
                bar.bottom + gap
            },
            work,
            panel: true,
            above,
        };
        let solid = self.solid.max(MENU_SOLID);
        let mut panel = Plate::new(&self.stage, sheet, &spot, solid, self.animate)?;
        panel.name_below(!above);
        if above {
            self.bar.raise(); // The panel's shadow falls behind the bar.
        }
        Ok(panel)
    }

    /// The sound meter moves on by one bar, to `level` (0 to 1).
    pub fn hear(&mut self, level: f32) {
        self.levels.0 = self.extras.levels;
        self.levels.1.rotate_left(1);
        self.levels.1[LEVELS - 1] = level;
        if self.levels.0 != self.levels.1 {
            self.meter.jump(0.0);
            self.meter.go(1.0, Instant::now(), self.animate);
        }
        self.step();
    }

    pub fn set_picture(&mut self, image: &Image) {
        let picture = self.stage.picture(image.width, image.height, &image.data);
        self.extras.picture = picture;
        self.bar.touch();
        self.step();
    }

    pub fn count(&mut self, target: Rect, n: Option<u32>) {
        let Some(n) = n else {
            self.digit = None;
            return;
        };
        if self.digit.is_none() {
            let dpi = monitor_work_and_dpi(target).1 as f32;
            self.digit = Digit::new(&self.stage, target, dpi / 96.0).ok();
        }
        if let Some(digit) = &mut self.digit {
            self.lost |= digit.set(&self.stage, n).is_err();
        }
    }

    /// Draws what is due and sets the timer for the next frame, or stops it.
    pub fn step(&mut self) {
        let now = Instant::now();
        let t = self.meter.value(now);
        let (from, to) = &self.levels;
        let levels = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t);
        if levels != self.extras.levels {
            self.extras.levels = levels;
            self.bar.touch();
        }
        let mut next = self.meter.running(now).then_some(METER_FRAME_MS);
        for plate in std::iter::once(&mut self.bar).chain(self.panel.as_mut()) {
            self.lost |= plate.step(&self.stage, &self.extras, now).is_err();
            next = [next, plate.motion.next(now)].into_iter().flatten().min();
        }
        // SAFETY: a timer on our own window.
        unsafe {
            match next {
                Some(ms) => {
                    SetTimer(Some(self.bar.win.0), MOVE_TIMER, ms, None);
                }
                None => {
                    let _ = KillTimer(Some(self.bar.win.0), MOVE_TIMER);
                }
            }
        }
    }

    /// Follows the bar to a screen with another scaling, and comes back from a lost device.
    pub fn mend(&mut self) {
        // SAFETY: plain query on our own window.
        let scale = unsafe { GetDpiForWindow(self.bar.win.0) }.max(96) as f32 / 96.0;
        let moved = scale != self.bar.scale;
        if !self.lost && !moved {
            return;
        }
        if self.lost {
            self.bar.undress();
            if let Some(p) = &mut self.panel {
                p.undress();
            }
            (self.digit, self.extras.picture) = (None, None);
            match Gpu::new().and_then(|gpu| Stage::new(&gpu)) {
                Ok(stage) => self.stage = stage,
                Err(_) => return,
            }
        }
        self.lost = self.bar.rescale(&self.stage, scale).is_err();
        self.panel = None; // It stood relative to the bar as it was.
        self.show(self.view.clone());
    }

    /// Moves the bar, and the panel with it.
    pub fn move_to(&mut self, middle: i32, top: i32) {
        let by = (middle - self.bar.middle, top - self.bar.top);
        let work = work_area_for_hwnd(self.bar.win.0);
        self.bar.move_to(middle, top, work);
        if let Some(p) = &mut self.panel {
            p.move_to(p.middle + by.0, p.top + by.1, work);
        }
        self.name_side();
        self.step();
    }

    pub fn plate(&mut self, hwnd: HWND) -> Option<&mut Plate> {
        if hwnd == self.bar.win.0 {
            return Some(&mut self.bar);
        }
        self.panel.as_mut().filter(|p| p.win.0 == hwnd)
    }
}
