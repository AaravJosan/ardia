use crate::chrome_slots::{SlotId, shown_for};
use crate::msg::{MenuTarget, Msg};
use crate::window::browser_window::BrowserWindowView;
use ardia_state::TabId;
use gpui::{Context, Window};

pub(super) fn menu_slot(target: &MenuTarget) -> Option<(SlotId, Option<&str>)> {
    Some(match target {
        MenuTarget::App => (SlotId::MenusApp, None),
        MenuTarget::Profile | MenuTarget::LittleProfile => (SlotId::ProfileSwitcher, None),
        MenuTarget::Tab(id) => (SlotId::MenusTab, Some(id.as_str())),
        MenuTarget::Group(id) | MenuTarget::StripFolder(id) => {
            (SlotId::MenusGroup, Some(id.as_str()))
        }
        MenuTarget::Page(id) => (SlotId::MenusPage, Some(id.as_str())),
        MenuTarget::Reload(_)
        | MenuTarget::UrlBar(..)
        | MenuTarget::PaneToolbar(_)
        | MenuTarget::DownloadsButton
        | MenuTarget::Extensions
        | MenuTarget::SplitPane(_) => (SlotId::MenusToolbar, None),
        _ => return None,
    })
}

pub(crate) fn customized(window: &str, target: &MenuTarget) -> bool {
    menu_slot(target).is_some_and(|(slot, key)| shown_for(slot, window, key))
}

impl BrowserWindowView {
    pub fn show_plugin_page_menu(
        &mut self,
        tab: TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_tab().is_none_or(|active| active.id != tab) {
            return;
        }
        let target = MenuTarget::Page(tab);
        if customized(self.window_id().as_str(), &target) {
            self.handle(
                Msg::Menu(Some((target, window.mouse_position()))),
                window,
                cx,
            );
        }
    }
}

use super::{Chrome, MENU_MARGIN, MenuEntry, MenuList};
use crate::scale::px;
use gpui::{
    AnyElement, IntoElement, ParentElement, Pixels, Point, SharedString, anchored, deferred,
};

pub(super) fn placed_menu(
    c: &Chrome,
    id: SharedString,
    entries: std::rc::Rc<Vec<MenuEntry>>,
    at: Point<Pixels>,
    takes_focus: bool,
    target: Option<&MenuTarget>,
) -> AnyElement {
    let stock = || {
        MenuList {
            at,
            id,
            entries,
            p: *c.p,
            emit: c.emit.clone(),
            takes_focus,
        }
        .into_any_element()
    };
    let body = if let Some((slot, key)) = target.and_then(menu_slot) {
        crate::chrome_slots::compose(slot, c.window.id.as_str(), key, stock)
    } else {
        stock()
    };
    deferred(
        anchored()
            .position(at)
            .snap_to_window_with_margin(px(MENU_MARGIN))
            .child(body),
    )
    .with_priority(3)
    .into_any_element()
}
