use crate::look::Palette;
use crate::primitives::a11y::Accessible;
use crate::scale::px;
use ardia_theme::tokens::{DISABLED_OPACITY, TypeSize, icon_button, radius};
use gpui::{App, ClickEvent, Div, Stateful, Window, div, prelude::*};

pub(crate) fn inline_action(
    id: impl Into<gpui::ElementId>,
    label: impl Into<gpui::SharedString>,
    ink: gpui::Hsla,
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    super::PushButton::surface(id, label, press)
        .flex()
        .items_center()
        .gap(px(ardia_theme::tokens::space::XS))
        .text_size(px(TypeSize::Body.points()))
        .text_color(ink)
        .cursor_pointer()
        .hover(|s| s.underline())
}

pub(crate) fn action_chip(
    id: impl Into<gpui::ElementId>,
    label: impl Into<gpui::SharedString>,
    height: f32,
    corner: f32,
    primary: bool,
    p: &Palette,
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (hover, pressed) = (p.toolbar_hover, p.toolbar_pressed);
    div()
        .id(id)
        .a11y_button(label)
        .on_click(press)
        .h(px(height))
        .px(px(ardia_theme::tokens::space::M))
        .rounded(px(corner))
        .bg(if primary { p.text } else { p.url_pill })
        .text_color(if primary { p.on_go } else { p.text })
        .when(primary, |d| {
            d.hover(|s| s.opacity(0.85)).active(|s| s.opacity(0.85))
        })
        .when(!primary, |d| {
            d.hover(move |s| s.bg(hover)).active(move |s| s.bg(pressed))
        })
        .flex()
        .items_center()
        .justify_center()
        .gap(px(ardia_theme::tokens::space::XS))
        .text_size(px(TypeSize::Small.points()))
        .line_height(px(TypeSize::Small.line_height()))
        .font_weight(gpui::FontWeight::MEDIUM)
}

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

pub(crate) fn media_action(
    id: &'static str,
    label: &'static str,
    height: f32,
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    use crate::primitives::theme_bridge::hsla;
    use ardia_theme::tokens::{media, space};
    let fill = hsla(media::HUD_CONTROL);
    super::PushButton::surface(id, label, press)
        .h(px(height))
        .px(px(space::ML))
        .flex()
        .items_center()
        .gap(px(space::XS))
        .rounded_full()
        .bg(fill)
        .text_color(hsla(media::FOREGROUND))
        .cursor_pointer()
        .hover(move |s| s.bg(hsla(media::FOREGROUND).opacity(0.24)))
        .active(move |s| s.bg(hsla(media::FOREGROUND).opacity(0.3)))
}

impl crate::primitives::list::ListRow {
    pub fn option(
        id: impl Into<gpui::ElementId>,
        label: impl Into<gpui::SharedString>,
        selected: bool,
        fill: gpui::Hsla,
        hover: gpui::Hsla,
    ) -> gpui::Stateful<gpui::Div> {
        let label = label.into();
        div()
            .id(id)
            .a11y_raw(crate::primitives::a11y::Role::ListBoxOption, label.clone())
            .aria_selected(selected)
            .flex()
            .items_center()
            .when(selected, |row| row.bg(fill))
            .hover(move |style| style.bg(hover))
            .child(label)
    }
}

impl crate::primitives::sheets::Dialog {
    pub fn layer(id: impl Into<gpui::ElementId>) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
    }
}
