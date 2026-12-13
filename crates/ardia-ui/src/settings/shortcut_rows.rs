use ardia_state::commands::{COMMANDS, Command, Variant};
use ardia_state::ctrl_tab_keys::{SWITCHER_BACKWARD, SWITCHER_FORWARD};
use gpui::SharedString;

use crate::settings::panes::{menu_position, profile_shortcut_rows};

pub(crate) fn listed_per_variant(command: &str) -> bool {
    command == Command::TabSwitcher.id() || command == Command::SelectTab.id()
}

pub(crate) fn listed_variant(id: &str) -> Option<&'static Variant> {
    let (command, arg) = Command::parse_id(id)?;
    if !listed_per_variant(command.id()) {
        return None;
    }
    command.spec().variant(arg)
}

pub(crate) fn command_rows() -> impl Iterator<Item = ((usize, usize), SharedString, SharedString)> {
    COMMANDS
        .iter()
        .filter(|spec| !listed_per_variant(spec.command.id()))
        .map(|spec| {
            (
                (menu_position(spec.command.id()), 1),
                SharedString::new_static(spec.command.id()),
                SharedString::new_static(spec.title),
            )
        })
}

pub(crate) fn expanded_rows(
    state: &ardia_state::BrowserState,
) -> impl Iterator<Item = ((usize, usize), SharedString, SharedString)> {
    let profiles_at = menu_position(Command::NextProfile.id());
    [
        (
            (menu_position(SWITCHER_FORWARD), 1),
            SharedString::new_static(SWITCHER_FORWARD),
            SharedString::new_static("Tab Switcher (forward)"),
        ),
        (
            (menu_position(SWITCHER_BACKWARD), 1),
            SharedString::new_static(SWITCHER_BACKWARD),
            SharedString::new_static("Tab Switcher (backward)"),
        ),
    ]
    .into_iter()
    .chain(Command::SelectTab.spec().variants.iter().map(|variant| {
        let id = format!("{}:{}", Command::SelectTab.id(), variant.arg);
        (
            (menu_position(&id), 1),
            SharedString::from(id),
            SharedString::new_static(variant.title),
        )
    }))
    .chain(
        profile_shortcut_rows(state)
            .into_iter()
            .map(move |(id, title)| ((profiles_at, 0), id, title)),
    )
}
