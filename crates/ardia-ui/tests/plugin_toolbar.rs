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

#[gpui::test]
fn picking_the_stock_address_reports_its_tab_without_opening_the_panel(cx: &mut TestAppContext) {
    use chrome_slots::inspection::{self, Inspection};
    let browser = open(cx);
    browser.settle(cx);
    let original = browser.bounds(cx, "url-field").unwrap();
    cx.update(|cx| {
        inspection::change(
            Inspection {
                picking: true,
                ..Default::default()
            },
            cx,
        )
    });
    browser.settle(cx);
    assert_eq!(browser.bounds(cx, "url-field"), Some(original));
    browser
        .visual(cx)
        .simulate_click(original.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    let selection = inspection::state().selected.unwrap();
    assert_eq!(selection.slot, SlotId::ToolbarOmnibox);
    assert_eq!(selection.key, Some(browser.active().to_string()));
    assert!(
        !browser
            .handle
            .read_with(cx, |view, _| view.panel().is_open())
            .unwrap()
    );
    cx.update(inspection::reset);
}

#[gpui::test]
fn a_custom_field_without_a_native_slot_still_accepts_typing_and_escape(cx: &mut TestAppContext) {
    let browser = open(cx);
    let _replacement = cx.update(|cx| {
        chrome_slots::register(
            Contribution::new(
                "search",
                SlotId::OmniboxInput,
                Composition::Replace,
                |_, _| {
                    div()
                        .debug_selector(|| "custom-input".to_owned())
                        .child("Search")
                        .into_any_element()
                },
            ),
            cx,
        )
    });
    browser.settle(cx);
    browser
        .visual(cx)
        .simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-l"
        } else {
            "ctrl-l"
        });
    browser.settle(cx);
    assert!(browser.bounds(cx, "custom-input").is_some());
    browser.visual(cx).simulate_input("ardia");
    browser.settle(cx);
    assert_eq!(
        browser
            .handle
            .read_with(cx, |view, _| view.panel().typed().to_owned())
            .unwrap(),
        "ardia"
    );
    browser.visual(cx).simulate_keystrokes("escape");
    browser.settle(cx);
    assert!(
        !browser
            .handle
            .read_with(cx, |view, _| view.panel().is_open())
            .unwrap()
    );
}

#[gpui::test]
fn plugin_only_trailing_actions_share_a_bounded_scroll_area(cx: &mut TestAppContext) {
    let browser = open(cx);
    let _actions = cx.update(|cx| {
        (0..28)
            .map(|index| {
                chrome_slots::register(
                    Contribution::new(
                        "tools",
                        SlotId::ToolbarTrailing,
                        Composition::Append,
                        move |_, _| {
                            div()
                                .debug_selector(move || format!("tool-{index}"))
                                .size(gpui::px(28.))
                                .flex_none()
                                .into_any_element()
                        },
                    ),
                    cx,
                )
            })
            .collect::<Vec<_>>()
    });
    cx.simulate_window_resize(
        browser.handle.into(),
        gpui::size(gpui::px(500.), gpui::px(600.)),
    );
    browser.settle(cx);
    let scroll = browser.bounds(cx, "plugin-toolbar-scroll").unwrap();
    let field = browser.bounds(cx, "url-field").unwrap();
    let first = browser.bounds(cx, "tool-0").unwrap();
    assert!(field.right() <= scroll.origin.x);
    assert!(scroll.size.width >= first.size.width);
    assert!(first.right() <= scroll.right());
    assert!(scroll.size.width < 28. * first.size.width);
}

#[gpui::test]
fn a_closing_panel_draws_plugin_results_without_accepting_clicks(cx: &mut TestAppContext) {
    use ardia_ui::sidebar::motion_clock;
    let browser = open(cx);
    motion_clock::step_by_hand();
    let clicks = Rc::new(std::cell::Cell::new(0usize));
    let hit = clicks.clone();
    let _row = cx.update(|cx| {
        chrome_slots::register(
            Contribution::new(
                "search",
                SlotId::OmniboxResultRow,
                Composition::Replace,
                move |_, _| {
                    let hit = hit.clone();
                    div()
                        .id("result-action")
                        .debug_selector(|| "result-action".to_owned())
                        .size_full()
                        .on_click(move |_, _, _| hit.set(hit.get() + 1))
                        .into_any_element()
                },
            )
            .for_key("0"),
            cx,
        )
    });
    browser.settle(cx);
    browser
        .visual(cx)
        .simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-l"
        } else {
            "ctrl-l"
        });
    browser.visual(cx).simulate_input("ardia");
    let frame = |cx: &mut TestAppContext| {
        let step = Duration::from_millis(16);
        motion_clock::advance(step);
        cx.executor().advance_clock(step);
        browser.redraw(cx);
    };
    for _ in 0..20 {
        frame(cx);
    }
    let click = |cx: &mut TestAppContext| {
        let action = browser.bounds(cx, "result-action").expect("visible result");
        browser
            .visual(cx)
            .simulate_click(action.center(), gpui::Modifiers::none());
        cx.run_until_parked();
    };
    click(cx);
    assert_eq!(clicks.get(), 1);
    browser.visual(cx).simulate_keystrokes("escape");
    frame(cx);
    click(cx);
    motion_clock::run_freely();
    assert_eq!(clicks.get(), 1);
}
