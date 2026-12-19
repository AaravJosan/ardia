use std::sync::Arc;
use std::time::Instant;

use ardia_state::{TabId, WindowId};
use ardia_theme::motion::duration;
use futures::future::{Either, select};
use gpui::{App, Context, Global, Window};

use super::{LittleArdiaWindowView, LittlePinch};
use crate::host::UiHost;
use crate::onboarding::intro_window::{HANDOFF, handoff_curve};
use crate::scale::{logical_point, logical_size};
use crate::sidebar::motion_clock;
use crate::window::layout::{ChromeLayout, Rect, little_ardia_layout};

struct Landing {
    target: WindowId,
    tab: TabId,
    source: Rect,
    display: Option<gpui::DisplayId>,
    started: Instant,
    cover: Option<u64>,
    host: Arc<dyn UiHost>,
}

impl Global for Landing {}

impl Drop for Landing {
    fn drop(&mut self) {
        if let Some(cover) = self.cover.take() {
            self.host.uncover_page(self.tab.clone(), cover, false);
        }
    }
}

fn zoomed_page(width: f32, height: f32, inset: f32, zoom: f32) -> Rect {
    let (page, _) = little_ardia_layout(width, height, inset);
    let x = (width - page.w * zoom) / 2.0;
    let y = height / 2.0 + (page.y - height / 2.0) * zoom;
    Rect::new(x, y, page.w * zoom, page.h * zoom)
}

impl LittleArdiaWindowView {
    pub(super) fn on_pinch(
        &mut self,
        event: &gpui::PinchEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !window.is_fullscreen() {
            cx.stop_propagation();
        }
        let mut motion = LittlePinch {
            host: Arc::clone(&self.host),
            window: self.window_id.clone(),
            full_screen: window.is_fullscreen(),
            reduce: cx.reduce_motion(),
            leaving: &mut self.leaving,
            zoom: &mut self.zoom,
            promote: false,
            now: motion_clock::now(),
        };
        self.pinch.step(event, &mut motion);
        if motion.promote {
            self.promote_by_pinch(window, cx);
        }
        cx.notify();
    }

    fn promote_by_pinch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.state.active_tab(self.window_id.as_str()) else {
            return;
        };
        if cx.reduce_motion() {
            self.host.open_little_ardia_in_main(self.window_id.clone());
            return;
        }

        self.leaving = true;
        let tab = tab.id.clone();
        let host = Arc::clone(&self.host);
        let capture = host.cover_page(tab.clone(), false);
        cx.spawn_in(window, async move |view, cx| {
            let deadline = cx.background_executor().timer(duration::INSTANT);
            let (cover, late) = match select(capture, Box::pin(deadline)).await {
                Either::Left((reply, _)) => (reply.ok().flatten(), None),
                Either::Right((_, pending)) => (None, Some(pending)),
            };
            let mut cover = cover;
            let _ = view.update_in(cx, |view, window, cx| {
                let state = host.store().snapshot();
                if state
                    .active_tab(view.window_id.as_str())
                    .is_none_or(|active| active.id != tab)
                {
                    view.leaving = false;
                    view.zoom.settle(motion_clock::now());
                    cx.notify();
                    return;
                }
                let (width, height) = logical_size(window.viewport_size());
                let inset = state.settings.page_frame_inset(false, false);
                let zoom = view.zoom.value(motion_clock::now());
                let mut source = zoomed_page(width, height, inset, zoom);
                let (x, y) = logical_point(window.bounds().origin);
                source.x += x;
                source.y += y;
                let display = window.display(cx).map(|d| d.id());
                host.open_little_ardia_in_main(view.window_id.clone());
                let moved = host.store().snapshot();
                if let Some(page) = moved.tab(tab.as_str())
                    && page.window_id != view.window_id
                {
                    cx.set_global(Landing {
                        target: page.window_id.clone(),
                        tab: tab.clone(),
                        source,
                        display,
                        started: motion_clock::now(),
                        cover: cover.take(),
                        host: Arc::clone(&host),
                    });
                } else {
                    view.leaving = false;
                    view.zoom.settle(motion_clock::now());
                    cx.notify();
                }
            });
            if let Some(pending) = late {
                cover = pending.await.ok().flatten();
            }
            if let Some(cover) = cover {
                host.uncover_page(tab, cover, false);
            }
        })
        .detach();
    }
}

pub(crate) fn cancel(target: &WindowId, cx: &mut App) {
    if cx
        .try_global::<Landing>()
        .is_some_and(|landing| &landing.target == target)
    {
        cx.remove_global::<Landing>();
    }
}

pub(crate) fn animate(
    target: &WindowId,
    active: Option<&TabId>,
    layout: &mut ChromeLayout,
    window: &Window,
    cx: &mut App,
    now: Instant,
) {
    let Some(landing) = cx
        .try_global::<Landing>()
        .filter(|landing| &landing.target == target)
    else {
        return;
    };
    let t = now.saturating_duration_since(landing.started).as_secs_f32() / HANDOFF;
    if active != Some(&landing.tab)
        || cx.reduce_motion()
        || landing.display != window.display(cx).map(|d| d.id())
    {
        cancel(target, cx);
        return;
    }
    if t >= 1.0 {
        let mut landing = cx.remove_global::<Landing>();
        if let Some(cover) = landing.cover.take() {
            landing.host.uncover_page(landing.tab.clone(), cover, true);
        }
        return;
    }
    let (x, y) = logical_point(window.bounds().origin);
    let from = landing.source;
    let to = layout.page();
    let p = handoff_curve(t);
    let mix = |a: f32, b: f32| a + (b - a) * p;
    layout.card = Rect::new(
        mix(from.x - x, to.x),
        mix(from.y - y, to.y) - layout.toolbar,
        mix(from.w, to.w),
        mix(from.h, to.h) + layout.toolbar,
    );
    window.request_animation_frame();
}
