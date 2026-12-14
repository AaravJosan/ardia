use std::sync::Arc;

use ardia_state::WindowId;

use super::{PEEKS, PeekState, over_peek, with_peek};
use crate::host::UiHost;
use crate::sidebar::strip_layout::TRAFFIC_LIGHTS_WIDTH;

pub const PEEK_REACH: f32 = crate::sidebar::edge_peek::EDGE_REACH;
pub const PEEK_REACH_POLL: std::time::Duration = std::time::Duration::from_millis(50);

pub fn above_peek_edge(x: f32, y: f32, window_width: f32, reach: f32) -> bool {
    (TRAFFIC_LIGHTS_WIDTH..window_width).contains(&x) && (-reach..=0.0).contains(&y)
}

fn menu_bar_reach(host: &dyn UiHost, window: &gpui::Window) -> f32 {
    PEEK_REACH.max(crate::scale::points(host.menu_bar_height(window)))
}

fn above_peek(position: gpui::Point<gpui::Pixels>, window_width: f32, reach: f32) -> bool {
    let x = crate::scale::points(position.x);
    let y = crate::scale::points(position.y);
    above_peek_edge(x, y, window_width, reach)
}

fn with_known_peek<R>(window: &WindowId, f: impl FnOnce(&mut PeekState) -> R) -> Option<R> {
    PEEKS.with(|p| p.borrow_mut().get_mut(window).map(f))
}

fn drag_close_pending(p: &PeekState) -> bool {
    p.leave_at.is_some() && p.leave_by_drag
}

pub(super) fn leave_window(
    window: &mut gpui::Window,
    cx: &mut gpui::App,
    window_id: &WindowId,
    host: &Arc<dyn UiHost>,
    window_width: f32,
) {
    let dragging = cx.has_active_drag();
    let pointer = host.pointer_in_window(window);
    let reach = menu_bar_reach(host.as_ref(), window);
    let watched = !dragging && pointer.is_some();
    let held = watched && pointer.is_some_and(|at| above_peek(at, window_width, reach));
    with_peek(window_id, |p| {
        let now = crate::sidebar::motion_clock::now();
        if held && !drag_close_pending(p) {
            p.pointer_moved(true, false, now);
        } else {
            p.leave_from(now, dragging);
        }
    });
    if watched {
        watch_reach(window, cx, window_id.clone(), Arc::clone(host));
    }
    window.refresh();
}

fn watch_reach_step(
    window_id: &WindowId,
    host: &dyn UiHost,
    window: &mut gpui::Window,
    dragging: bool,
) -> bool {
    let Some((out, rest)) = with_known_peek(window_id, |p| (p.out, p.rest)) else {
        return false;
    };
    if !out {
        return false;
    }
    let window_width = crate::scale::points(window.viewport_size().width);
    let pointer = host.pointer_in_window(window);
    let reach = menu_bar_reach(host, window);
    let above = !dragging && pointer.is_some_and(|at| above_peek(at, window_width, reach));
    let on_strip = pointer.is_some_and(|at| over_peek(at, rest, window_width));
    let (changed, closing) = with_known_peek(window_id, |p| {
        let now = crate::sidebar::motion_clock::now();
        let was_out = p.out;
        let inside = on_strip || (above && !drag_close_pending(p));
        let moved = p.pointer_moved(inside, dragging, now);
        p.tick(now);
        (moved || p.out != was_out, p.out && p.leave_at.is_some())
    })
    .unwrap_or((false, false));
    if changed {
        window.refresh();
    }
    above || closing
}

fn watch_reach(
    window: &mut gpui::Window,
    cx: &mut gpui::App,
    window_id: WindowId,
    host: Arc<dyn UiHost>,
) {
    let starts = with_known_peek(&window_id, |p| {
        p.out && !std::mem::replace(&mut p.reach_watch, true)
    })
    .unwrap_or(false);
    if !starts {
        return;
    }
    window
        .spawn(cx, async move |cx| {
            loop {
                cx.background_executor().timer(PEEK_REACH_POLL).await;
                let keeps = cx.update(|window, cx| {
                    watch_reach_step(&window_id, host.as_ref(), window, cx.has_active_drag())
                });
                if !keeps.unwrap_or(false) {
                    break;
                }
            }
            with_known_peek(&window_id, |p| p.reach_watch = false);
        })
        .detach();
}
