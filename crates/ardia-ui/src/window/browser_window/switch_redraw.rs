use std::time::{Duration, Instant};

use gpui::{Context, Task, Window};

use super::{BrowserWindowView, MOTION_END_SLACK};
use crate::sidebar::active_indicator::{GLIDE_MS, glide_deadline};
use crate::sidebar::motion_clock;
use crate::window::switch_hold::{SWITCH_ACTIVATE_AFTER, SWITCH_HOLD_MAX};

#[derive(Default)]
pub(super) struct SwitchRedraw {
    task: Option<Task<()>>,
    glide_watch: Option<Instant>,
}

fn glide_limit(hold_limit: Instant) -> Instant {
    hold_limit + Duration::from_millis(GLIDE_MS) + MOTION_END_SLACK
}

impl BrowserWindowView {
    pub(super) fn schedule_switch_redraw(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let start = motion_clock::now();
        self.run_switch_redraw(
            start + SWITCH_ACTIVATE_AFTER,
            start + SWITCH_HOLD_MAX,
            window,
            cx,
        );
    }

    pub(super) fn resume_switch_redraw_for_late_glide(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.switch_redraw.glide_watch.is_some() {
            cx.defer_in(window, |view, window, cx| {
                view.follow_glide_started_this_frame(window, cx)
            });
        }
    }

    fn follow_glide_started_this_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(hold_limit) = self.switch_redraw.glide_watch else {
            return;
        };
        let now = motion_clock::now();
        let limit = glide_limit(hold_limit);
        if now >= limit {
            self.switch_redraw.glide_watch = None;
            return;
        }
        let Some(end) = glide_deadline(self.window_id.as_str()).map(|end| end + MOTION_END_SLACK)
        else {
            return;
        };
        if end > now && end <= limit {
            self.run_switch_redraw(end, hold_limit, window, cx);
        }
    }

    fn run_switch_redraw(
        &mut self,
        first_wake: Instant,
        hold_limit: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.switch_redraw.glide_watch = None;
        let glide_limit = glide_limit(hold_limit);
        self.switch_redraw.task = Some(cx.spawn_in(window, async move |view, cx| {
            let mut deadline = first_wake;
            loop {
                motion_clock::sleep_until(cx.background_executor().clone(), deadline).await;
                let Ok(Some(next)) = view.update_in(cx, |this, window, _| {
                    if this.removed {
                        return None;
                    }
                    let now = motion_clock::now();
                    let held = this.switch_hold.is_some();
                    let glide =
                        glide_deadline(this.window_id.as_str()).map(|end| end + MOTION_END_SLACK);
                    if held || glide.is_some_and(|end| end <= now) {
                        window.draw_this_turn();
                    }
                    let hold_wake = (held && now < hold_limit).then_some(hold_limit);
                    let glide_wake = glide.filter(|end| *end > now && *end <= glide_limit);
                    let next = hold_wake.into_iter().chain(glide_wake).min();
                    if next.is_none() {
                        this.switch_redraw.glide_watch = Some(hold_limit);
                    }
                    next
                }) else {
                    break;
                };
                deadline = next;
            }
        }));
    }
}
