use ardia_state::windows::Toast;
use ardia_theme::layout::panel;

use super::{has_two_buttons, opened_tab, toast_layout, toast_motion};
use crate::window::caption_buttons::{page_corner_plate, top_below_corner_plate};
use crate::window::layout::{ChromeLayout, Rect};

pub(crate) struct Placement {
    pub top: f32,
    pub lean_left: f32,
    pub lean_right: f32,
    window_offset: f32,
}

impl Placement {
    pub fn offset(&self, toast: &Toast) -> f32 {
        if opened_tab(toast).is_some() {
            self.window_offset
        } else {
            0.0
        }
    }
}

pub(crate) fn stack(layout: &ChromeLayout, page: Rect, shown: &[&Toast]) -> Placement {
    let width = |toast: &Toast| {
        crate::primitives::toasts::toast_width(Some(page.w), has_two_buttons(toast))
    };
    let widest = shown.iter().map(|toast| width(toast)).fold(0.0, f32::max);
    let (lean_left, lean_right) = crate::window::overlay_stage::centring_insets(
        layout,
        page.x,
        page.right(),
        widest + 2.0 * toast_layout::EDGE,
    );
    let centre = page.x + (page.w + lean_left - lean_right) / 2.0;
    let mut placement = Placement {
        top: page.y,
        lean_left,
        lean_right,
        window_offset: layout.width / 2.0 - centre,
    };
    let mut edge = page.y;
    if let Some(plate) = page_corner_plate(layout) {
        for toast in shown {
            let width = width(toast);
            let left = centre + placement.offset(toast) - width / 2.0;
            edge = top_below_corner_plate(Some(plate), left, width, edge);
        }
    }
    let gap = if edge > page.y {
        panel::POPOVER_MARGIN
            .max(toast_motion::ARRIVE_DROP)
            .max(toast_motion::LEAVE_RISE)
    } else {
        panel::POPOVER_MARGIN
    };
    placement.top = edge + gap;
    placement
}
