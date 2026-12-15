use std::time::Duration;

use ardia_state::TabId;
use gpui::TestAppContext;

use super::support::{
    Browser, SteppedClock, activate, advance_frames, handle_of, outlast_page_focus_wait,
    page_holds_focus,
};
use crate::host_data::SidePanelView;
use crate::mock::HostCall;
use crate::sidebar::motion_clock;

fn show(browser: &Browser, cx: &mut TestAppContext, panel: Option<(&str, usize)>) {
    browser.host.set_side_panel(
        browser.window.clone(),
        panel.map(|(id, raw)| SidePanelView {
            extension_id: id.into(),
            title: id.into(),
            icon: None,
            view: Some(handle_of(raw)),
        }),
    );
    browser.redraw(cx);
    motion_clock::advance(Duration::from_millis(200));
    browser.redraw(cx);
    advance_frames(browser, cx, 4);
}

fn assert_one_request(browser: &Browser) {
    let calls = browser.host.calls();
    let mut requests = calls.iter().filter_map(|call| match call {
        HostCall::FocusSidePanel(window, token) if *window == browser.window => Some(*token),
        _ => None,
    });
    assert_eq!(requests.next(), Some(handle_of(0x5100).token()));
    assert_eq!(requests.next(), None);
}

fn open_panel(cx: &mut TestAppContext) -> (Browser, TabId) {
    let browser = Browser::open(cx);
    activate(cx, browser.handle.into());
    let tab = browser.new_tab(cx, "https://first.example/");
    browser
        .host
        .set_native_views(tab.clone(), Some(handle_of(0x4100)), None);
    browser.redraw(cx);
    browser.settle_rows(cx);
    outlast_page_focus_wait(cx);
    advance_frames(&browser, cx, 12);
    assert!(page_holds_focus(&browser, cx, &tab));

    show(&browser, cx, Some(("first", 0x5100)));
    let slot = browser
        .handle
        .update(cx, |view, window, cx| {
            view.popup_natives.focused_slot(window, cx)
        })
        .expect("the window is open");
    assert_eq!(slot, Some((TabId::new("extension-side-panel"), false)));
    assert_one_request(&browser);
    (browser, tab)
}

#[gpui::test]
fn a_side_panel_takes_focus_once_and_returns_it_on_close(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, tab) = open_panel(cx);
    show(&browser, cx, None);
    assert!(page_holds_focus(&browser, cx, &tab));
    assert_one_request(&browser);
}

#[gpui::test]
fn switching_side_panels_leaves_focus_on_the_page(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, tab) = open_panel(cx);
    browser
        .handle
        .update(cx, |view, window, cx| view.refocus_page(window, cx))
        .expect("the window is open");
    advance_frames(&browser, cx, 4);
    assert!(page_holds_focus(&browser, cx, &tab));

    show(&browser, cx, Some(("second", 0x5200)));
    assert!(page_holds_focus(&browser, cx, &tab));
    assert_one_request(&browser);
}
