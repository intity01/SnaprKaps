//! Mode Bar layout updates and pointer/keyboard event routing inside the active overlay.

use snapr_capture::{apps, toplevel, CaptureJob};
use snapr_core::apps_list::{self, AppGroup};
use snapr_core::bar::{self, BarAction, BarInput, BarLayout, PopupKind};
use snapr_core::{
    CaptureMode, Desktop, Monitor, Point, Rect, Selection, SelectionEvent, SelectionOutcome,
};
use snapr_overlay::OverlayEvent;
use snapr_settings::Hotkey;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;

use super::app_capture::{capture_app_window, spawn_icons};
use super::{App, Session};

pub fn build_layout(
    monitor: Monitor,
    monitor_count: usize,
    mode: CaptureMode,
    groups: &[AppGroup],
    popup: Option<&(PopupKind, Rect)>,
) -> BarLayout {
    let popup_ref = popup.map(|(k, r)| (k, *r));
    bar::build_bar(
        &BarInput {
            monitor,
            monitor_count,
            mode,
            apps: groups,
            thai: crate::host::thai_ui(),
            extra_items: &[],
        },
        popup_ref,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn finish_bar_setup(
    app: &mut App,
    mut selection: Selection,
    desktop: Desktop,
    job: CaptureJob,
    t_overlay: std::time::Instant,
    t_ready: std::time::Instant,
    t0: std::time::Instant,
    bar_monitor: Monitor,
    bar_hover: Option<Point>,
) -> Session {
    let pid = std::process::id();
    selection.set_mode(app.mode);
    selection.set_windows(toplevel::visible_windows(pid));
    if let Some(p) = bar_hover {
        selection.handle(SelectionEvent::Move(p));
    }
    let (open_apps, core_wins) = apps::open_app_windows(pid);
    let groups = apps_list::group_and_order(core_wins, &app.settings.pinned_apps);
    let bar_layout = build_layout(
        bar_monitor,
        desktop.monitors().len(),
        app.mode,
        &groups,
        None,
    );
    let _ = app.overlay.draw(
        selection.highlight(),
        Some((&bar_layout, bar_monitor.dpi, bar_hover)),
    );
    spawn_icons(app.owner, &open_apps, &groups, &app.overlay);

    Session {
        selection,
        desktop,
        job: Some(job),
        canvas: None,
        t_overlay,
        timings: crate::trace::Timings {
            hotkey_to_overlay_ms: crate::trace::ms(t_overlay - t0),
            prepare_ms: crate::trace::ms(t_ready - t0),
            bar_in_first_frame: app.overlay.stats().bar_in_first_frame,
            ..Default::default()
        },
        bar_monitor,
        groups,
        bar_layout,
        bar_hover,
        bar_popup: None,
        bar_click: false,
    }
}

pub fn rebuild_and_draw(app: &mut App) {
    if let Some(s) = app.session.as_mut() {
        s.bar_layout = build_layout(
            s.bar_monitor,
            s.desktop.monitors().len(),
            app.mode,
            &s.groups,
            s.bar_popup.as_ref(),
        );
    }
    redraw_active(app);
}

pub fn redraw_active(app: &mut App) {
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let rect = s.selection.highlight();
    let bar_arg =
        (!s.selection.is_dragging()).then_some((&s.bar_layout, s.bar_monitor.dpi, s.bar_hover));
    let _ = app.overlay.draw(rect, bar_arg);
}

pub fn pump(app: &mut App) {
    for event in app.overlay.take_events() {
        if app.session.is_none() {
            continue;
        }
        match event {
            OverlayEvent::DisplayChanged => app.finish(None),
            OverlayEvent::RightClick(p) => handle_right_click(app, p),
            OverlayEvent::Key {
                vk,
                ctrl,
                alt,
                shift,
                win,
            } => {
                handle_key(app, vk, ctrl, alt, shift, win);
            }
            OverlayEvent::Selection(sel_ev) => handle_selection(app, sel_ev),
        }
    }
}

fn handle_selection(app: &mut App, sel_ev: SelectionEvent) {
    let (mut act, mut finish_with) = (None, None);
    let (mut need_rebuild, mut need_redraw) = (false, false);

    if let Some(s) = app.session.as_mut() {
        match sel_ev {
            SelectionEvent::Down(p) if bar::contains(&s.bar_layout, p) => s.bar_click = true,
            SelectionEvent::Down(_) if s.bar_popup.take().is_some() => {
                s.bar_click = true;
                need_rebuild = true;
            }
            SelectionEvent::Up(p) if s.bar_click => {
                s.bar_click = false;
                act = bar::hit_test(&s.bar_layout, p);
                if act.is_none() && s.bar_popup.take().is_some() {
                    need_rebuild = true;
                }
            }
            SelectionEvent::Move(p) => {
                s.bar_hover = Some(p);
                if !s.bar_click {
                    let _ = s.selection.handle(SelectionEvent::Move(p));
                }
                app.overlay
                    .set_over_bar(!s.selection.is_dragging() && bar::contains(&s.bar_layout, p));
                need_redraw = true;
            }
            other => match s.selection.handle(other) {
                SelectionOutcome::Pending => need_redraw = true,
                SelectionOutcome::Region(r) => finish_with = Some(Some(r)),
                SelectionOutcome::Cancelled => finish_with = Some(None),
            },
        }
    }

    if let Some(region) = finish_with {
        app.finish(region);
    } else if let Some(a) = act {
        exec_action(app, a);
    } else if need_rebuild {
        rebuild_and_draw(app);
    } else if need_redraw {
        redraw_active(app);
    }
}

fn handle_right_click(app: &mut App, p: Point) {
    let mut toggle = None;
    let mut had_popup = false;
    if let Some(s) = app.session.as_mut() {
        if let Some((item, rect)) = bar::hit_item(&s.bar_layout, p) {
            if let Some(exe) = &item.exe_name {
                if item.window_count > 1 {
                    toggle = Some((
                        PopupKind::AppWindows {
                            exe_name: exe.clone(),
                        },
                        rect,
                    ));
                }
            }
        }
        if toggle.is_some() {
            s.bar_popup = if s.bar_popup == toggle { None } else { toggle };
            rebuild_and_draw(app);
            return;
        }
        had_popup = s.bar_popup.take().is_some();
    }
    if had_popup {
        rebuild_and_draw(app);
    } else {
        app.finish(None);
    }
}

fn key_matches(hk: Hotkey, vk: u32, ctrl: bool, alt: bool, shift: bool, win: bool) -> bool {
    hk.vk == vk && hk.ctrl == ctrl && hk.alt == alt && hk.shift == shift && hk.win == win
}

fn handle_key(app: &mut App, vk: u32, ctrl: bool, alt: bool, shift: bool, win: bool) {
    let bk = app.settings.bar_keys.clone();
    if key_matches(bk.cancel, vk, ctrl, alt, shift, win)
        || (vk == VK_ESCAPE.0 as u32 && !ctrl && !alt && !shift && !win)
    {
        if app
            .session
            .as_mut()
            .and_then(|s| s.bar_popup.take())
            .is_some()
        {
            rebuild_and_draw(app);
        } else {
            app.finish(None);
        }
        return;
    }
    if key_matches(bk.region, vk, ctrl, alt, shift, win) {
        exec_action(app, BarAction::SetMode(CaptureMode::Region));
    } else if key_matches(bk.window, vk, ctrl, alt, shift, win) {
        exec_action(app, BarAction::SetMode(CaptureMode::Window));
    } else if key_matches(bk.fullscreen, vk, ctrl, alt, shift, win) {
        exec_action(app, BarAction::SetMode(CaptureMode::Fullscreen));
    } else {
        for (idx, key) in bk.apps.iter().enumerate() {
            if key_matches(*key, vk, ctrl, alt, shift, win) {
                let target = app.session.as_ref().and_then(|s| {
                    s.bar_layout
                        .items
                        .iter()
                        .filter(|(it, _)| matches!(it.action, BarAction::CaptureApp { .. }))
                        .nth(idx)
                        .map(|(it, _)| it.action.clone())
                });
                if let Some(a) = target {
                    exec_action(app, a);
                }
                break;
            }
        }
    }
}

fn exec_action(app: &mut App, action: BarAction) {
    match action {
        BarAction::SetMode(m) => {
            app.mode = m;
            if let Some(s) = app.session.as_mut() {
                s.selection.set_mode(m);
                s.bar_popup = None;
            }
            rebuild_and_draw(app);
        }
        BarAction::CaptureMonitor(idx) => {
            let rect = app
                .session
                .as_ref()
                .and_then(|s| s.desktop.monitors().get(idx).map(|m| m.rect));
            app.finish(rect);
        }
        BarAction::CaptureAllMonitors => {
            let rect = app.session.as_ref().map(|s| s.desktop.bounds());
            app.finish(rect);
        }
        BarAction::CaptureApp { hwnd, .. } => capture_app_window(app, hwnd),
        BarAction::OpenOverflow => {
            if let Some(s) = app.session.as_mut() {
                if let Some((_, r)) = s
                    .bar_layout
                    .items
                    .iter()
                    .find(|(it, _)| it.action == BarAction::OpenOverflow)
                {
                    let next = Some((PopupKind::Overflow, *r));
                    s.bar_popup = if s.bar_popup == next { None } else { next };
                }
            }
            rebuild_and_draw(app);
        }
        BarAction::Close => app.finish(None),
        BarAction::Custom(_) => {}
    }
}
