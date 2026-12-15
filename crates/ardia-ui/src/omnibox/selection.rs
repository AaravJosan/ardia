use ardia_state::{BrowserState, WindowId};

use super::CommandPanel;
use crate::host::UiHost;
use crate::primitives::list::wrapped_step;

impl CommandPanel {
    pub(super) fn set_selection(&mut self, selected: Option<usize>) {
        self.selected = selected;
        if let Some(index) = selected {
            self.scroll.scroll_to_item(index);
        }
    }

    pub fn step(&mut self, delta: i32) {
        self.set_selection(wrapped_step(self.selected, self.result.items.len(), delta));
    }

    pub fn select(&mut self, index: usize, cx: &mut gpui::App) {
        if self.result.items.is_empty() {
            return;
        }
        self.set_selection(Some(index.min(self.result.items.len() - 1)));
        self.apply_field(cx);
    }

    pub fn refresh_media_actions(
        &mut self,
        state: &BrowserState,
        window: &WindowId,
        host: &dyn UiHost,
        cx: &mut gpui::App,
    ) {
        if self.open && crate::media::speed::note_command_media(state, window, host) {
            self.actions.clear();
            if self.queries_index() {
                self.rebuild_for_remote(state, window, ardia_state::store::now_ms(), cx);
            }
        }
    }
}
