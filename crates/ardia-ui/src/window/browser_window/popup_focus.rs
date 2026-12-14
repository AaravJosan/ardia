use std::sync::Arc;

use ardia_state::TabId;
use gpui::{App, Context, FocusHandle, Window};

use super::BrowserWindowView;
use crate::host::ExtensionCommand;
use crate::host_data::ExtensionPopupView;

pub(crate) const EXTENSION_POPUP_SLOT: &str = "extension-popup";

impl BrowserWindowView {
    pub(super) fn hand_keys_to_extension_popup(
        &mut self,
        popup: Option<&ExtensionPopupView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let slot = TabId::new(EXTENSION_POPUP_SLOT);
        let shown = popup
            .filter(|popup| popup.sized)
            .and_then(|popup| popup.view)
            .filter(|view| self.popup_natives.shows_page(&slot, Some(*view)));
        if let Some(view) = shown {
            let keyed = self
                .keyed_popup
                .as_ref()
                .is_some_and(|(keyed, _)| *keyed == view);
            if !keyed && let Some(keys) = self.popup_natives.focus_handle(&slot, cx) {
                self.keyed_popup = Some((view, keys.clone()));
                if self.chrome_free_for_page(window, cx) {
                    window.focus(&keys, cx);
                    ardia_telemetry::counts::count("extension_popups_focused");
                    self.focus_engine_popup(keys, window);
                } else {
                    ardia_telemetry::counts::count("extension_popup_focus_left_with_chrome");
                }
            }
            return;
        }
        if popup.is_none()
            && let Some((_, keys)) = self.keyed_popup.take()
            && self.keys_left_with_closed_popup(&keys, window, cx)
        {
            self.refocus_page(window, cx);
        }
    }

    fn keys_left_with_closed_popup(&self, popup: &FocusHandle, window: &Window, cx: &App) -> bool {
        popup.is_focused(window)
            || window
                .focused(cx)
                .is_none_or(|focused| focused == self.focus)
    }

    fn focus_engine_popup(&self, keys: FocusHandle, window: &mut Window) {
        let host = Arc::clone(&self.host);
        let owner = self.window_id.clone();
        window.on_next_frame(move |window, _| {
            window.on_next_frame(move |window, _| {
                if keys.is_focused(window) {
                    host.extension_command(ExtensionCommand::FocusPopup(owner));
                } else {
                    ardia_telemetry::counts::count("extension_popup_focus_dropped_for_chrome");
                }
            });
            window.refresh();
        });
        window.refresh();
    }
}
