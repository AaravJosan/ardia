use super::{ChromeLayout, LayoutInput};
use crate::chrome_slots::SlotId;
use crate::window::browser_window::BrowserWindowView;
use crate::window::caption_buttons::platform;
use ardia_state::model::EffectiveLayout;
use ardia_state::shortcuts::Platform;
use ardia_theme::layout::sidebar;

fn toolbar_owns_lights(trailing: bool, layout: EffectiveLayout) -> bool {
    trailing && layout == EffectiveLayout::Sidebar && platform() == Platform::Mac
}

pub(super) fn placement(
    input: LayoutInput,
    center: [f32; 2],
    sidebar_spot: Option<[f32; 2]>,
) -> Option<[f32; 2]> {
    if input.full_screen {
        None
    } else if toolbar_owns_lights(input.trailing, input.layout) {
        Some(center)
    } else {
        sidebar_spot
    }
}

impl ChromeLayout {
    pub fn lights_in_toolbar(&self) -> bool {
        self.lights.is_some() && toolbar_owns_lights(self.trailing, self.layout)
    }

    pub fn toolbar_lights_inset(&self) -> f32 {
        if self.lights_in_toolbar() {
            (crate::sidebar::header::mac_lights_end() - self.card.x).max(0.0)
        } else {
            0.0
        }
    }

    pub(crate) fn collapse_empty_header(&mut self, view: &BrowserWindowView, private: bool) {
        let hide_buttons = self.layout == EffectiveLayout::ArcSidebar
            && !view.state.settings.minimalism_window_buttons
            && platform() == Platform::Mac
            && view.state.minimalism_in(view.window_id.as_str());
        let empty = hide_buttons
            || (self.lights_in_toolbar()
                && view.state.profile_order.len() < 2
                && view.host.pending_update().is_none()
                && crate::pages::downloads::shown_downloads(&view.state, &view.window_id)
                    .items
                    .is_empty());
        if empty
            && !private
            && !crate::chrome_slots::shown_in(SlotId::SidebarHeader, view.window_id.as_str())
        {
            let lift = self.header - sidebar::INSET;
            self.first_row_top -= lift;
            self.header = sidebar::INSET;
            if hide_buttons {
                self.lights = None;
                if let Some(resize) = &mut self.resize {
                    resize.y -= lift;
                    resize.h += lift;
                }
            }
        }
    }

    pub(crate) fn align_toolbar_lights(&mut self, full_height: f32) {
        if self.lights_in_toolbar()
            && self.toolbar != full_height
            && let Some(center) = self.lights.as_mut()
        {
            center[1] = self.card.y + self.toolbar / 2.0;
        }
    }
}
