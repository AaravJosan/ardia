use super::*;
use crate::chrome_slots::{SlotId, compose, shown_for, shown_in};

pub fn sidebar_body(c: &Chrome) -> AnyElement {
    compose(SlotId::SidebarRoot, c.window.id.as_str(), None, || {
        native_sidebar_body(c)
    })
}

pub(super) fn header(c: &Chrome) -> AnyElement {
    compose(SlotId::SidebarHeader, c.window.id.as_str(), None, || {
        super::header::header(c)
    })
}

pub(super) fn page_is_custom(c: &Chrome) -> bool {
    [
        SlotId::SidebarTabRow,
        SlotId::SidebarGroupRow,
        SlotId::SidebarTabs,
        SlotId::SidebarPinned,
    ]
    .into_iter()
    .any(|slot| shown_in(slot, c.window.id.as_str()))
}

pub(super) fn has_pinned(c: &Chrome, profile: &ProfileId) -> bool {
    shown_for(
        SlotId::SidebarPinned,
        c.window.id.as_str(),
        Some(profile.as_str()),
    )
}

pub(super) fn tile_grid(
    c: &Chrome,
    profile: &ProfileId,
    inner: f32,
    place: drag::GridPlace,
) -> AnyElement {
    compose(
        SlotId::SidebarPinned,
        c.window.id.as_str(),
        Some(profile.as_str()),
        || {
            if c.sections.tiles.is_empty() {
                div().into_any_element()
            } else {
                pinned_grid::pinned_grid(c, profile, &c.sections.tiles, inner, place)
            }
        },
    )
}

pub(super) fn rows(
    c: &Chrome,
    sections: &model::Sections,
    profile: &ProfileId,
    inline_new_tab: bool,
    tiles_above: Option<bool>,
    list: (&str, &gpui::ScrollHandle),
    viewport_hint: f32,
) -> AnyElement {
    compose(
        SlotId::SidebarTabs,
        c.window.id.as_str(),
        Some(profile.as_str()),
        || {
            native_rows(
                c,
                sections,
                profile,
                inline_new_tab,
                tiles_above,
                list,
                viewport_hint,
            )
        },
    )
}
