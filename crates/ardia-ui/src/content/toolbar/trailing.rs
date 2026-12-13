use super::{
    Bar, EXTENSION_GLYPH, PaneBadges, ToolbarAction, ToolbarPlan, Trailing, TrailingItems,
    action_button, note_press, pane_owns_incognito, trailing_layout,
};
use crate::chrome_slots::{self, SlotId};
use crate::msg::Msg;
use crate::primitives::controls::IconButton;
use crate::primitives::icons::Icon;
use crate::scale::px;
use crate::window::chrome::Chrome;
use ardia_state::tabs::Tab;
use ardia_state::windows::Popover;
use ardia_theme::layout::toolbar;
use gpui::{AnyElement, MouseButton, div, prelude::*};

impl ToolbarPlan {
    pub(crate) fn reserve_plugins(&mut self, c: &Chrome, tab: Option<&Tab>) -> f32 {
        if !chrome_slots::any() {
            return 0.;
        }
        let window = c.window.id.as_str();
        let key = tab.map(|t| t.id.as_str());
        let row = toolbar::row(c.state.settings.compact_toolbar);
        let minimum = tab
            .map(|tab| PaneBadges::new(tab, pane_owns_incognito(c, Some(tab), true)))
            .unwrap_or_default()
            .field_min(row)
            + row.field_button;
        let inline = |slot| chrome_slots::inline_count(slot, window, key);
        let leading = inline(SlotId::ToolbarLeading) as f32 * (row.button + toolbar::ITEM_GAP);
        let reserved = if self.navigation_left.is_none() && self.field_width >= minimum + leading {
            self.field_left += leading;
            self.field_width -= leading;
            leading
        } else {
            0.
        };
        if tab.is_some() {
            let mut extra = inline(SlotId::ToolbarExtensions) + inline(SlotId::ToolbarTrailing);
            if extra == 0
                && self.items.count() == 0
                && [SlotId::ToolbarTrailing, SlotId::ToolbarExtensions]
                    .into_iter()
                    .any(|slot| chrome_slots::shown_for(slot, window, key))
            {
                extra = 1;
            }
            if extra > 0 {
                let next = trailing_layout(row, self.items.count() + extra, c.layout.frame.radius);
                let delta = next.field_right - self.trailing.field_right;
                if self.field_width >= minimum + delta {
                    self.field_width -= delta;
                    self.trailing = next;
                }
            }
        }
        reserved
    }
}

pub(super) fn trailing(
    bar: &Bar,
    tab: &Tab,
    actions: &[ToolbarAction],
    items: TrailingItems,
    layout: Trailing,
) -> AnyElement {
    let row = bar.row;
    let controls = trailing_row(bar, tab, actions, items, "toolbar-trailing");
    let window = bar.c.window.id.as_str();
    let top = px(row.center - row.extension_button / 2.0);
    if !chrome_slots::shown_for(SlotId::ToolbarTrailing, window, Some(tab.id.as_str())) {
        return controls
            .absolute()
            .right(px(layout.items_right))
            .top(top)
            .into_any_element();
    }
    div()
        .absolute()
        .right(px(layout.items_right))
        .top(top)
        .h(px(row.extension_button))
        .child(chrome_slots::compose(
            SlotId::ToolbarTrailing,
            window,
            Some(tab.id.as_str()),
            || controls.into_any_element(),
        ))
        .into_any_element()
}

pub(super) fn trailing_row(
    bar: &Bar,
    tab: &Tab,
    actions: &[ToolbarAction],
    items: TrailingItems,
    id: &'static str,
) -> gpui::Stateful<gpui::Div> {
    let c = bar.c;
    let row = bar.row;
    let ink = bar.ink;
    div()
        .id(id)
        .debug_selector(move || id.into())
        .h(px(row.extension_button))
        .flex()
        .items_center()
        .gap(px(toolbar::ITEM_GAP))
        .when(items.cast, |this| {
            this.child(
                div()
                    .id("toolbar-cast-area")
                    .on_mouse_down(MouseButton::Right, {
                        let emit = c.emit.clone();
                        move |event, window, cx| {
                            cx.stop_propagation();
                            emit.send(
                                Msg::Menu(Some((
                                    crate::msg::MenuTarget::CastRoutes,
                                    event.position,
                                ))),
                                window,
                                cx,
                            );
                        }
                    })
                    .child(
                        IconButton::new("toolbar-cast", Icon::TvMedia, c.p)
                            .selector("toolbar-cast")
                            .square(row.extension_button, row.button_radius)
                            .glyph(EXTENSION_GLYPH)
                            .color(c.p.accent)
                            .fills(ink.hover, ink.pressed)
                            .toggled(
                                matches!(&c.window.chrome.popover, Some(Popover::Cast(owner, _)) if *owner == tab.id)
                                    .then_some(ink.pressed),
                            )
                            .tooltip(
                                crate::host_data::cast_routes_tooltip(
                                    &c.host.cast_routes(&c.window.id),
                                ),
                                c.p,
                            )
                            .on_click(
                                c.emit
                                    .click(Msg::Cast(crate::host::CastCommand::Show(tab.id.clone()))),
                            ),
                    ),
            )
        })
        .map(|target| {
            let append = |el| extension_actions(el, bar, tab, actions, items);
            let window = c.window.id.as_str();
            let key = Some(tab.id.as_str());
            if id == "toolbar-trailing" && chrome_slots::shown_for(SlotId::ToolbarExtensions, window, key) {
                target.child(chrome_slots::compose(SlotId::ToolbarExtensions, window, key, || {
                    let inner = div()
                        .id("toolbar-extension-actions")
                        .h(px(row.extension_button))
                        .flex()
                        .items_center()
                        .gap(px(toolbar::ITEM_GAP));
                    append(inner).into_any_element()
                }))
            } else {
                append(target)
            }
        })
}

fn extension_actions(
    target: gpui::Stateful<gpui::Div>,
    bar: &Bar,
    tab: &Tab,
    actions: &[ToolbarAction],
    items: TrailingItems,
) -> gpui::Stateful<gpui::Div> {
    let c = bar.c;
    let row = bar.row;
    let ink = bar.ink;
    target
        .children({
            let shown = items.actions.min(actions.len());
            let reorderable = !c.window.profile_id.is_incognito() && shown > 1;
            actions
                .iter()
                .take(items.actions)
                .enumerate()
                .map(move |(index, action)| {
                    action_button(bar, &tab.id, action, (index, shown), reorderable)
                })
        })
        .on_drop({
            let emit = c.emit.clone();
            let pitch = row.extension_button + toolbar::ITEM_GAP;
            let shown = items.actions.min(actions.len());
            move |_: &crate::content::toolbar_extensions::ExtensionDrag, window, cx| {
                if let Some((id, from, dx)) = crate::content::toolbar_extensions::drag_ended()
                    && let Some(to) =
                        crate::content::toolbar_extensions::drop_target(from, dx, pitch, shown)
                {
                    ardia_telemetry::counts::count("toolbar_extension_moves");
                    emit.send(Msg::MoveExtension { extension: id, to }, window, cx);
                }
                window.refresh();
            }
        })
        .on_mouse_up_out(MouseButton::Left, |_, window, _| {
            if crate::content::toolbar_extensions::drag_ended().is_some() {
                window.refresh();
            }
        })
        .when(items.overflow, |this| {
            this.child(
                IconButton::new("toolbar-extensions", Icon::PuzzleExtension, c.p)
                    .selector("toolbar-extensions")
                    .square(row.extension_button, row.button_radius)
                    .glyph(EXTENSION_GLYPH)
                    .color(ink.icon)
                    .fills(ink.hover, ink.pressed)
                    .tooltip("Extensions", c.p)
                    .on_click({
                        let emit = c.emit.clone();
                        let pressed = bar.pressed;
                        move |event, window, cx| {
                            note_press(pressed);
                            emit.send(
                                Msg::Menu(Some((
                                    crate::msg::MenuTarget::Extensions,
                                    event.position(),
                                ))),
                                window,
                                cx,
                            )
                        }
                    }),
            )
        })
}
