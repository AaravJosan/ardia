use gpui::{Context, Window};

use super::{BrowserWindowView, MOTION_END_SLACK};
use crate::sidebar::motion_clock;
use crate::window::switch_hold::{SWITCH_ACTIVATE_AFTER, SWITCH_HOLD_MAX};

impl BrowserWindowView {
    pub(super) fn schedule_switch_redraw(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let start = motion_clock::now();
        let limit = start + SWITCH_HOLD_MAX;
        self.switch_redraw = Some(cx.spawn_in(window, async move |view, cx| {
            let mut deadline = start + SWITCH_ACTIVATE_AFTER;
            loop {
                motion_clock::sleep_until(cx.background_executor().clone(), deadline).await;
                let Ok(Some(next)) = view.update_in(cx, |this, window, _| {
                    if this.removed {
                        return None;
                    }
                    let now = motion_clock::now();
                    let held = this.switch_hold.is_some();
                    let glide =
                        crate::sidebar::active_indicator::glide_deadline(this.window_id.as_str())
                            .map(|end| end + MOTION_END_SLACK);
                    if held || glide.is_some_and(|end| end <= now) {
                        window.draw_this_turn();
                    }
                    glide
                        .filter(|end| *end > now && *end < limit)
                        .or_else(|| (held && now < limit).then_some(limit))
                }) else {
                    break;
                };
                deadline = next;
            }
        }));
    }
}
