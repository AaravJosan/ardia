use super::*;
use chrome_slots::inspection::{self, Inspection};

#[gpui::test]
fn picking_a_group_captures_its_key_without_collapsing_it(cx: &mut TestAppContext) {
    let opened = Opened::open(cx, |_| {});
    let first = opened.active();
    let second = opened.new_tab(cx, "https://example.com/b");
    opened.act(
        cx,
        Action::CreateGroup {
            tabs: vec![first.clone(), second],
            name: "Reading".into(),
        },
    );
    opened.settle(cx);
    let group = opened.state().group_of(first.as_str()).unwrap().id.clone();
    cx.update(|cx| {
        inspection::change(
            Inspection {
                picking: true,
                ..Default::default()
            },
            cx,
        )
    });
    opened.settle(cx);
    click(&opened, cx, "group-header");
    let selection = inspection::state().selected.unwrap();
    assert_eq!(selection.slot, SlotId::SidebarGroupRow);
    assert_eq!(selection.key.as_deref(), Some(group.as_str()));
    assert!(!opened.state().groups[&group].collapsed);
    cx.update(inspection::reset);
    opened.settle(cx);
    click(&opened, cx, "group-header");
    assert!(opened.state().groups[&group].collapsed);
}

#[gpui::test]
fn sidebar_layout_can_move_native_pages_and_expose_button_keys(cx: &mut TestAppContext) {
    let opened = Opened::open(cx, |_| {});
    let tab = opened.active();
    let (seen, _handles) = sidebar_slots::trace(cx, &[SlotId::ComponentButton]);
    let _layout = cx.update(|cx| {
        chrome_slots::register(
            Contribution::new(
                "layout",
                SlotId::SidebarLayout,
                Composition::Replace,
                |_, _| {
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .debug_selector(|| "reordered".into())
                        .child(native_slot(Some("sidebar.pages".into())))
                        .child(native_slot(Some("sidebar.header".into())))
                        .into_any_element()
                },
            ),
            cx,
        )
    });
    opened.settle(cx);
    assert!(opened.bounds(cx, "reordered").is_some());
    assert!(opened.bounds(cx, &format!("tab-icon:{tab}")).is_some());
    assert!(
        seen.borrow()
            .iter()
            .any(|(_, key)| key.as_deref().is_some_and(|key| key.starts_with("icon/")))
    );
}
