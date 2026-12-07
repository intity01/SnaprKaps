//! Mode Bar layout updates and pointer/keyboard event routing inside the active overlay.

use snaprkaps_capture::{apps, toplevel, Canvas, CaptureJob};
use snaprkaps_core::apps_list;
use snaprkaps_core::bar::{self, BarAction, PopupKind};
use snaprkaps_core::{Desktop, Monitor, Point, Selection, SelectionEvent, SelectionOutcome};
use snaprkaps_overlay::OverlayEvent;

use super::app_capture::{capture_app_window, spawn_icons};
use super::bar_keys::handle_key;
use super::bar_view::{
    app_buttons, bar_view, build_layout, first_app_button, on_bar, selection_view,
};
use super::{App, Session};

#[allow(clippy::too_many_arguments)]
pub fn finish_bar_setup(
    app: &mut App,
    mut selection: Selection,
    desktop: Desktop,
    job: Option<CaptureJob>,
    canvas: Option<Canvas>,
    t_overlay: std::time::Instant,
    t_ready: std::time::Instant,
    t0: std::time::Instant,
    bar_monitor: Monitor,
    bar_hover: Option<Point>,
) -> Session {
    let pid = std::process::id();
    selection.set_mode(app.mode);
    let visible_windows = toplevel::visible_windows_with_hwnd(pid);
    selection.set_windows(visible_windows.iter().map(|w| w.rect).collect());
    if let Some(p) = bar_hover {
        selection.handle(SelectionEvent::Move(p));
    }
    let (open_apps, core_wins) = apps::open_app_windows(pid);
    let groups = apps_list::group_and_order(core_wins, &app.settings.pinned_apps);
    let record_mode = std::mem::take(&mut app.pending_record_mode);
    let bar_layout = build_layout(
        bar_monitor,
        desktop.monitors().len(),
        app.mode,
        &groups,
        None,
        &app.settings,
        record_mode,
        false,
    );
    let bar_animate = app.settings.bar.animation && crate::host::system_animations();
    let app_x_and_y = first_app_button(&bar_layout);
    let first_frame_apps = app
        .initial_bar
        .as_ref()
        .map_or(0, |(.., layout)| app_buttons(layout));
    if app.known_apps != groups {
        app.known_apps.clone_from(&groups);
        // Rebuilt at the next hotkey; the overlay already holds this bar's picture.
        app.initial_bar = None;
    }

    let session = Session {
        selection,
        desktop,
        job,
        canvas,
        t_overlay,
        timings: crate::trace::Timings {
            hotkey_to_overlay_ms: crate::trace::ms(t_overlay - t0),
            prepare_ms: crate::trace::ms(t_ready - t0),
            bar_in_first_frame: app.overlay.stats().bar_in_first_frame,
            app_x: app_x_and_y.0,
            app_y: app_x_and_y.1,
            first_frame_apps,
            ..Default::default()
        },
        bar_monitor,
        groups,
        bar_layout,
        bar_hover,
        bar_popup: None,
        bar_click: false,
        bar_hidden: false,
        bar_animate,
        record_mode,
        ocr_mode: false,
        visible_windows,
    };
    let _ = app.overlay.draw_styled(
        selection_view(&session),
        bar_view(&session, &app.settings),
        session.bar_animate,
    );
    if app.settings.bar.max_apps > 0 {
        spawn_icons(app.owner, &open_apps, &session.groups, &app.overlay);
    }
    session
}

pub fn rebuild_and_draw(app: &mut App) {
    if let Some(s) = app.session.as_mut() {
        s.bar_layout = build_layout(
            s.bar_monitor,
            s.desktop.monitors().len(),
            app.mode,
            &s.groups,
            s.bar_popup.as_ref(),
            &app.settings,
            s.record_mode,
            s.ocr_mode,
        );
    }
    redraw_active(app);
}

pub fn redraw_active(app: &mut App) {
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let view = bar_view(s, &app.settings);
    let _ = app
        .overlay
        .draw_styled(selection_view(s), view, s.bar_animate);
}

pub fn pump(app: &mut App) {
    for event in app.overlay.take_events() {
        if app.session.is_none() {
            if matches!(event, OverlayEvent::Tick) && app.overlay.step_fade_out() {
                app.overlay.hide();
                app.overlay.reset();
            }
            continue;
        }
        match event {
            OverlayEvent::DisplayChanged => app.abort(),
            OverlayEvent::Tick => redraw_active(app),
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
            SelectionEvent::Down(p) if on_bar(s, p) => {
                s.bar_click = true;
                need_redraw = true;
            }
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
                    .set_over_bar(!s.selection.is_dragging() && on_bar(s, p));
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
        let hit = bar::hit_item(&s.bar_layout, p).filter(|_| !s.bar_hidden);
        if let Some((item, rect)) = hit {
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

pub(super) fn exec_action(app: &mut App, action: BarAction) {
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
            let rect = app.session.as_ref().map(|s| {
                if s.record_mode {
                    s.bar_monitor.rect
                } else {
                    s.desktop.bounds()
                }
            });
            app.finish(rect);
        }
        BarAction::CaptureApp { hwnd, .. } => {
            if app.session.as_ref().is_some_and(|s| s.record_mode) {
                app.open_record_window(hwnd);
            } else if app.session.as_ref().is_some_and(|s| s.ocr_mode) {
                app.ocr_app_window(hwnd);
            } else {
                capture_app_window(app, hwnd);
            }
        }
        BarAction::OpenOverflow => toggle_popup(app, PopupKind::Overflow, &action),
        BarAction::OpenMonitors => toggle_popup(app, PopupKind::Monitors, &action),
        BarAction::Close => app.finish(None),
        BarAction::Custom(id) if id == super::bar_view::RECORD_BTN_ID => app.toggle_record_mode(),
        BarAction::Custom(id) if id == super::bar_view::OCR_BTN_ID => app.toggle_ocr_mode(),
        BarAction::Custom(_) => {}
    }
}

/// Opens the popup under the button that does `action`, or closes it if it is already open.
fn toggle_popup(app: &mut App, kind: PopupKind, action: &BarAction) {
    if let Some(s) = app.session.as_mut() {
        let button = s
            .bar_layout
            .items
            .iter()
            .find(|(it, _)| it.action == *action);
        if let Some((_, r)) = button {
            let next = Some((kind, *r));
            s.bar_popup = if s.bar_popup == next { None } else { next };
        }
    }
    rebuild_and_draw(app);
}
