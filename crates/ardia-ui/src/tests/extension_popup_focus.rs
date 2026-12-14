use ardia_state::TabId;
use gpui::{Focusable as _, TestAppContext};

use super::support::{
    Browser, activate, advance_frames as frames, handle_of, outlast_page_focus_wait,
    page_holds_focus,
};
use crate::host_data::ExtensionPopupView;
use crate::mock::HostCall;

const POPUP_VIEW: usize = 0x5100;

fn popup(sized: bool) -> ExtensionPopupView {
    ExtensionPopupView {
        extension_id: "icloud-passwords".into(),
        name: "iCloud Passwords".into(),
        view: Some(handle_of(POPUP_VIEW)),
        size: (320.0, 180.0),
        sized,
    }
}

fn shown_page(cx: &mut TestAppContext) -> (Browser, TabId) {
    let browser = Browser::open(cx);
    activate(cx, browser.handle.into());
    let tab = browser.new_tab(cx, "https://first.example/");
    browser
        .host
        .set_native_views(tab.clone(), Some(handle_of(0x4100)), None);
    browser.redraw(cx);
    browser.settle_rows(cx);
    outlast_page_focus_wait(cx);
    frames(&browser, cx, 12);
    assert!(
        page_holds_focus(&browser, cx, &tab),
        "the shown page starts with keyboard focus"
    );
    (browser, tab)
}

fn show_popup(browser: &Browser, cx: &mut TestAppContext, popup: Option<ExtensionPopupView>) {
    browser
        .host
        .set_extension_popup(browser.window.clone(), popup);
    cx.run_until_parked();
    browser.redraw(cx);
    frames(browser, cx, 4);
}

fn popup_holds_focus(browser: &Browser, cx: &mut TestAppContext) -> bool {
    browser
        .handle
        .update(cx, |view, window, cx| {
            view.popup_natives
                .focused_slot(window, cx)
                .is_some_and(|(slot, _)| slot.as_str() == "extension-popup")
        })
        .expect("the window is open")
}

fn engine_focus_asks(browser: &Browser) -> usize {
    browser
        .host
        .calls()
        .iter()
        .filter(|call| matches!(call, HostCall::FocusPopup(window) if *window == browser.window))
        .count()
}

#[gpui::test]
fn an_opened_extension_popup_takes_the_keyboard_from_the_page(cx: &mut TestAppContext) {
    let (browser, tab) = shown_page(cx);

    show_popup(&browser, cx, Some(popup(true)));

    assert!(
        popup_holds_focus(&browser, cx),
        "the popup's hosted view becomes the focused native view, so its autofocus field gets keys"
    );
    assert!(
        !page_holds_focus(&browser, cx, &tab),
        "the page underneath gives up the keyboard"
    );
    assert_eq!(
        engine_focus_asks(&browser),
        1,
        "the engine is asked to focus the popup's web contents once"
    );
}

#[gpui::test]
fn a_popup_takes_the_keyboard_once_it_has_measured_itself(cx: &mut TestAppContext) {
    let (browser, tab) = shown_page(cx);

    show_popup(&browser, cx, Some(popup(false)));
    assert!(
        !popup_holds_focus(&browser, cx) && page_holds_focus(&browser, cx, &tab),
        "an invisible popup still measuring itself leaves the keyboard on the page"
    );
    assert_eq!(engine_focus_asks(&browser), 0);

    show_popup(&browser, cx, Some(popup(true)));
    frames(&browser, cx, 8);
    assert!(popup_holds_focus(&browser, cx));
    assert_eq!(
        engine_focus_asks(&browser),
        1,
        "later frames of the same popup don't ask again"
    );
}

#[gpui::test]
fn closing_a_focused_popup_hands_the_keyboard_back_to_the_page(cx: &mut TestAppContext) {
    let (browser, tab) = shown_page(cx);
    show_popup(&browser, cx, Some(popup(true)));
    assert!(popup_holds_focus(&browser, cx));

    show_popup(&browser, cx, None);
    frames(&browser, cx, 4);

    assert!(
        page_holds_focus(&browser, cx, &tab),
        "the page gets the keyboard back when the popup closes"
    );
}

#[gpui::test]
fn a_popup_measuring_itself_leaves_the_command_bar_the_user_opened_meanwhile(
    cx: &mut TestAppContext,
) {
    let (browser, _) = shown_page(cx);
    show_popup(&browser, cx, Some(popup(false)));
    browser.keys(cx, "cmd-l");
    assert!(browser.view(cx, |view| view.panel().is_open()));

    show_popup(&browser, cx, Some(popup(true)));

    let bar_focused = browser
        .handle
        .update(cx, |view, window, cx| {
            view.panel.input.focus_handle(cx).is_focused(window)
        })
        .expect("the window is open");
    assert!(bar_focused, "typing keeps reaching the command bar");
    assert!(!popup_holds_focus(&browser, cx));
    assert_eq!(engine_focus_asks(&browser), 0);

    browser.keys(cx, "escape");
    frames(&browser, cx, 6);
    assert!(
        !popup_holds_focus(&browser, cx) && engine_focus_asks(&browser) == 0,
        "the popup doesn't grab the keyboard later, once the bar closes"
    );
}
