use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use ardia_state::windows::WindowKind;
use ardia_ui::chrome_slots::{self, Composition, Contribution, SlotId};
use common::Opened;
use gpui::{TestAppContext, div, prelude::*};

mod common;

fn open(cx: &mut TestAppContext) -> Opened {
    Opened::launch(cx, WindowKind::Main, "https://example.com/", |_| {})
}

#[gpui::test]
fn toolbar_slots_follow_their_tab_and_restore_native_layout(cx: &mut TestAppContext) {
    let browser = open(cx);
    browser.settle(cx);
    let original = browser.bounds(cx, "url-field").expect("native address");
    let calls = Rc::new(RefCell::new(Vec::new()));
    let slots = [
        SlotId::ToolbarRoot,
        SlotId::ToolbarLeading,
        SlotId::ToolbarOmnibox,
        SlotId::ToolbarExtensions,
        SlotId::ToolbarTrailing,
    ];
    let key = browser.active().to_string();
    let handles = cx.update(|cx| {
        slots.map(|slot| {
            let calls = Rc::clone(&calls);
            chrome_slots::register(
                Contribution::new(
                    "toolbar-test",
                    slot,
                    Composition::Wrap,
                    move |context, stock| {
                        calls
                            .borrow_mut()
                            .push((context.slot, context.key.map(str::to_owned)));
                        stock.expect("native content")
                    },
                )
                .for_key(key.clone()),
                cx,
            )
        })
    });
    browser.settle(cx);
    for slot in slots {
        assert!(
            calls.borrow().contains(&(slot, Some(key.clone()))),
            "{slot:?}"
        );
    }
    let custom = browser.bounds(cx, "url-field").expect("wrapped address");
    assert!(custom.size.width < original.size.width);
    cx.update(|cx| {
        for handle in handles {
            assert!(handle.dispose(cx));
        }
    });
    browser.settle(cx);
    assert_eq!(browser.bounds(cx, "url-field"), Some(original));
}

#[gpui::test]
fn plugin_result_replacement_keeps_the_native_popup_and_input(cx: &mut TestAppContext) {
    let browser = open(cx);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let handles = cx.update(|cx| {
        [SlotId::OmniboxPopup, SlotId::OmniboxInput].map(|slot| {
            let seen = Rc::clone(&seen);
            chrome_slots::register(
                Contribution::new("search", slot, Composition::Wrap, move |context, stock| {
                    seen.borrow_mut()
                        .push((context.slot, context.key.map(str::to_owned)));
                    stock.expect("native element")
                }),
                cx,
            )
        })
    });
    let row = cx.update(|cx| {
        chrome_slots::register(
            Contribution::new(
                "search",
                SlotId::OmniboxResultRow,
                Composition::Replace,
                |_, _| {
                    div()
                        .debug_selector(|| "custom-result".to_owned())
                        .size_full()
                        .into_any_element()
                },
            )
            .for_key("0"),
            cx,
        )
    });
    browser.settle(cx);
    let keys = if cfg!(target_os = "macos") {
        "cmd-l"
    } else {
        "ctrl-l"
    };
    browser.visual(cx).simulate_keystrokes(keys);
    cx.run_until_parked();
    browser.visual(cx).simulate_input("ardia");
    for _ in 0..20 {
        cx.executor().advance_clock(Duration::from_millis(17));
        browser.redraw(cx);
    }
    assert!(seen.borrow().contains(&(SlotId::OmniboxInput, None)));
    assert!(seen.borrow().contains(&(SlotId::OmniboxPopup, None)));
    assert!(browser.bounds(cx, "custom-result").is_some());
    assert!(browser.bounds(cx, "suggestion-0").is_none());
    cx.update(|cx| {
        assert!(row.dispose(cx));
        for handle in handles {
            assert!(handle.dispose(cx));
        }
    });
    browser.settle(cx);
    assert!(browser.bounds(cx, "suggestion-0").is_some());
    assert!(browser.bounds(cx, "custom-result").is_none());
}

#[gpui::test]
fn inline_leading_button_reserves_space_only_for_the_selected_tab(cx: &mut TestAppContext) {
    let browser = open(cx);
    browser.settle(cx);
    let original = browser.bounds(cx, "url-field").expect("native address");
    let register = |key: String, cx: &mut TestAppContext| {
        cx.update(|cx| {
            chrome_slots::register(
                Contribution::new(
                    "leading-action",
                    SlotId::ToolbarLeading,
                    Composition::Append,
                    |_, _| {
                        div()
                            .debug_selector(|| "extra-action".to_owned())
                            .size(gpui::px(20.))
                            .into_any_element()
                    },
                )
                .for_key(key),
                cx,
            )
        })
    };
    let other = register("other-tab".to_owned(), cx);
    browser.settle(cx);
    assert_eq!(browser.bounds(cx, "url-field"), Some(original));
    assert!(browser.bounds(cx, "extra-action").is_none());
    let own = register(browser.active().to_string(), cx);
    browser.settle(cx);
    let action = browser.bounds(cx, "extra-action").expect("plugin button");
    let address = browser.bounds(cx, "url-field").expect("native address");
    assert!(address.origin.x > original.origin.x);
    assert!(action.right() <= address.origin.x);
    assert_eq!(address.right(), original.right());
    cx.update(|cx| {
        assert!(own.dispose(cx));
        assert!(other.dispose(cx));
    });
}
