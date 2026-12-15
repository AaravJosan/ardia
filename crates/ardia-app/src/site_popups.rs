//! Blocked pop-ups belong to the document that blocked them. Chromium's blocker forgets its list
//! when a tab commits another document and WebKit keeps its list per history item, so the rows
//! `PromptBook` mirrors for the tab have to go at the same moment. Left behind, they name the
//! old site in the prompt, make the next blocked pop-up look like a later one (the prompt then
//! never opens) and send "Always Deny" to the old site.

use ardia_engine::Services;
use ardia_state::windows::Popover;
use ardia_state::{Action, TabId};
use ardia_ui::host_data::HostTopics;
use serde_json::Value;

use crate::coordinator::AppCoordinator;

impl AppCoordinator {
    pub(crate) fn popup_was_blocked(&self, tab: &TabId, origin: &str, first: bool) {
        self.signal.emit(HostTopics::SITE);
        if !first {
            return;
        }
        let Some(window) = self.window_of(tab) else {
            return;
        };
        let (Some(engine), Some(dir)) = (
            self.engine(),
            self.store
                .snapshot()
                .tab(tab.as_str())
                .and_then(|t| self.service_profile_dir(&t.profile_id)),
        ) else {
            return;
        };
        let reply = Services::new(engine.as_ref(), &dir)
            .sites()
            .settings(origin);
        let me = self.weak();
        let tab = tab.clone();
        let origin = origin.to_owned();
        self.spawn(async move {
            let ask = reply.await.map_or(true, |value| {
                value
                    .get("popups")
                    .and_then(|popups| popups.get("isDefault"))
                    .and_then(Value::as_bool)
                    .unwrap_or(true)
            });
            let Some(me) = me.upgrade() else {
                return;
            };
            // The reply can land after the tab moved on: its rows are gone by then, and a list
            // opened for them would sit empty and keep the next page's first pop-up from opening
            // it. Rows of another site belong to a block that asks for itself.
            let still_listed = me
                .bridge
                .lock()
                .prompts
                .blocked_popups(&tab)
                .first()
                .is_some_and(|popup| popup.origin == origin);
            let state = me.store.snapshot();
            let active = state
                .window(window.as_str())
                .is_some_and(|w| w.active_tab() == Some(&tab) && w.chrome.popover.is_none());
            if ask && active && still_listed {
                me.dispatch_quietly(Action::SetPopover {
                    window,
                    popover: Some(Popover::BlockedPopups),
                });
            }
        });
    }

    /// The tab committed another document: the pop-ups its last one blocked are no longer
    /// listed, and a list that shows them closes.
    pub(crate) fn drop_blocked_popups_of_left_document(&self, tab: &TabId) {
        if !self.bridge.lock().prompts.forget_popups(tab) {
            return;
        }
        if let Some(window) = self.window_of(tab) {
            let listed_open = self
                .store
                .snapshot()
                .window(window.as_str())
                .is_some_and(|w| {
                    w.active_tab() == Some(tab) && w.chrome.popover == Some(Popover::BlockedPopups)
                });
            if listed_open {
                self.dispatch_quietly(Action::SetPopover {
                    window,
                    popover: None,
                });
            }
        }
        self.signal.emit(HostTopics::SITE);
    }
}
