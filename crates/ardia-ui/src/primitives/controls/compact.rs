use crate::look::Palette;
use crate::primitives::a11y::Accessible;
use crate::scale::px;
use ardia_theme::tokens::{DISABLED_OPACITY, TypeSize, icon_button, radius};
use gpui::{App, ClickEvent, Div, Stateful, Window, div, prelude::*};

pub(crate) fn compact_action(
    id: &'static str,
    title: &'static str,
    label: &'static str,
    padding: f32,
    enabled: bool,
    p: &Palette,
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let hover = p.toolbar_hover;
    let pressed = p.toolbar_pressed;
    div()
        .id(id)
        .a11y_button(label)
        .aria_disabled(!enabled)
        .debug_selector(move || id.to_owned())
        .flex_none()
        .min_w(px(icon_button::L.box_size))
        .h(px(icon_button::M.box_size))
        .px(px(padding))
        .rounded(px(radius::control()))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(TypeSize::Body.points()))
        .text_color(p.text)
        .when(!enabled, |this| this.opacity(DISABLED_OPACITY))
        .when(enabled, |this| {
            this.hover(move |style| style.bg(hover))
                .active(move |style| style.bg(pressed))
                .on_click(press)
        })
        .child(crate::i18n::t(title))
}
