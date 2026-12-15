use ardia_engine::NativeViewHandle;
use ardia_state::TabId;
use ardia_telemetry::counts::count;
use gpui::{Context, FocusHandle, Window};

use super::BrowserWindowView;
use crate::host::ExtensionCommand;
use crate::popovers::side_panel::Shown;

pub(super) const SLOT: &str = "extension-side-panel";

#[derive(Default)]
pub(super) struct SidePanelKeys {
    previous: Option<(Option<TabId>, bool)>,
    pending: Option<String>,
    keyed: Option<(NativeViewHandle, FocusHandle)>,
}

impl BrowserWindowView {
    pub(super) fn hand_keys_to_side_panel(
        &mut self,
        motion: &Shown,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let page = self.page_focus_target().map(|tab| tab.id.clone());
        let panel = motion.panel.as_ref().filter(|_| motion.current);
        let state = &mut self.side_panel_keys;
        let same_page = state
            .previous
            .as_ref()
            .is_some_and(|(last, _)| *last == page);
        let previous = state.previous.replace((page, panel.is_some()));
        let Some(panel) = panel else {
            state.pending = None;
            if let Some((_, keys)) = state.keyed.take()
                && (keys.is_focused(window)
                    || window
                        .focused(cx)
                        .is_none_or(|focused| focused == self.focus))
            {
                self.refocus_page(window, cx);
            }
            return;
        };
        if state
            .keyed
            .as_ref()
            .is_some_and(|(view, _)| Some(*view) != panel.view)
        {
            state.keyed = None;
        }
        if same_page && matches!(previous, Some((_, false))) {
            state.pending = Some(panel.extension_id.clone());
        }
        if !same_page || state.pending.as_ref() != Some(&panel.extension_id) {
            state.pending = None;
            return;
        }
        let slot = TabId::new(SLOT);
        if motion.moving || !self.popup_natives.shows_page(&slot, panel.view) {
            return;
        }
        let (Some(view), Some(keys)) = (panel.view, self.popup_natives.focus_handle(&slot, cx))
        else {
            return;
        };
        state.pending = None;
        if !window.is_window_active() {
            count("extension_side_panel_focus_left_inactive");
        } else if self.chrome_free_for_page(window, cx) {
            window.focus(&keys, cx);
            count("extension_side_panels_focused");
            self.side_panel_keys.keyed = Some((view, keys.clone()));
            self.focus_engine_side_panel(view, keys, window);
        } else {
            count("extension_side_panel_focus_left_with_chrome");
        }
    }

    fn focus_engine_side_panel(
        &self,
        view: NativeViewHandle,
        keys: FocusHandle,
        window: &mut Window,
    ) {
        let host = self.host.clone();
        let owner = self.window_id.clone();
        window.on_next_frame(move |window, _| {
            window.on_next_frame(move |window, _| {
                if host.side_panel(&owner).and_then(|panel| panel.view) != Some(view) {
                    count("extension_side_panel_focus_dropped_for_replaced");
                } else if !window.is_window_active() {
                    count("extension_side_panel_focus_left_inactive");
                } else if keys.is_focused(window) {
                    host.extension_command(ExtensionCommand::FocusSidePanel(owner, view.token()));
                } else {
                    count("extension_side_panel_focus_left_with_chrome");
                }
            });
            window.refresh();
        });
        window.refresh();
    }
}
