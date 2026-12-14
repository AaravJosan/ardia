use ardia_app::CoordinatorConfig;
use ardia_app::close_warnings::leaves_empty_window;
use ardia_engine::MockBrowserEngine;
use ardia_state::actions::Action;
use ardia_state::settings::SettingsPatch;
use ardia_state::windows::CommandBarState;
use ardia_state::{TabId, WindowId};
use serde_json::json;

use crate::common::{Harness, fresh_store};

fn harness(closes_window: Option<bool>) -> Harness {
    let engine = MockBrowserEngine::started();
    if let Some(closes_window) = closes_window {
        engine.set_service_handler("ac_tabs_last_tab_policy", move |_, _| {
            Ok(json!({ "closesWindow": closes_window }))
        });
    }
    let h = Harness::started(fresh_store("lasttab"), engine, CoordinatorConfig::default());
    h.settings(SettingsPatch::new().set("newTabOpens", "page"));
    h
}

fn lone_page(h: &Harness) -> (WindowId, TabId) {
    let window = h.window();
    let page = h.open(&window, "https://page.example/");
    let others: Vec<TabId> = h
        .state()
        .view_tabs(window.as_str(), None)
        .iter()
        .map(|t| t.id.clone())
        .filter(|t| *t != page)
        .collect();
    h.act(Action::CloseTabs {
        tabs: others,
        last_closes_window: false,
    });
    h.act(Action::ActivateTab { tab: page.clone() });
    h.act(Action::SetCommandBar {
        window: window.clone(),
        state: CommandBarState::default(),
    });
    (window, page)
}

#[test]
fn an_engine_set_to_never_keeps_the_window_when_cmd_w_closes_the_last_tab() {
    let h = harness(Some(false));
    assert!(h.state().last_tab_keeps_window);
    let (window, page) = lone_page(&h);
    assert!(leaves_empty_window(&h.state(), &page));
    h.app.run_menu_command("closeTab", None).unwrap();
    h.pump();
    let state = h.state();
    assert!(state.tab(page.as_str()).is_none());
    assert!(state.window(window.as_str()).is_some());
    assert!(
        state
            .active_tab(window.as_str())
            .is_some_and(|t| state.is_empty_card_tab(t))
    );
}

#[test]
fn an_engine_that_closes_windows_with_the_last_tab_keeps_the_default() {
    for policy in [Some(true), None] {
        let h = harness(policy);
        assert!(!h.state().last_tab_keeps_window, "{policy:?}");
        let (_, page) = lone_page(&h);
        assert!(!leaves_empty_window(&h.state(), &page), "{policy:?}");
    }
}
