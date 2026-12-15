use ardia_state::shortcuts::Platform;

use super::{PAGE_ESCAPE_COMMAND, SAFE_MODE_COMMAND};

const RESERVED: &[&str] = &[
    SAFE_MODE_COMMAND,
    PAGE_ESCAPE_COMMAND,
    "newTab",
    "closeTab",
    "newWindow",
    "newIncognitoWindow",
    "newLittleArdia",
    "reopenClosedTab",
    "focusCommandBar",
    "nextTab",
    "previousTab",
    "selectTab",
    "selectLastTab",
    "switchProfile",
    "nextProfile",
    "previousProfile",
    "openSettings",
    "std:closeWindow:",
];

pub const MENU_RESERVED: &[&str] = &[
    "newTab",
    "newWindow",
    "newIncognitoWindow",
    "newLittleArdia",
    "closeTab",
    "closeWindow",
    "reopenClosedTab",
    "quit",
    "focusCommandBar",
    "nextTab",
    "previousTab",
    "selectTab",
    "selectLastTab",
    "toggleSidebar",
    "tabSwitcher",
    "nextProfile",
    "previousProfile",
    "searchTabs",
    "copyUrl",
    "devTools",
    "toggleDevTools",
];

const WINDOWS_PAGE_COMMANDS: &[&str] = &[
    "showHistory",
    "viewSource",
    "clearBrowsingData",
    "manageBookmarks",
    "findNext",
    "findPrevious",
];

pub fn is_reserved(id: &str) -> bool {
    is_reserved_on(Platform::current(), id)
}

pub fn is_reserved_on(platform: Platform, id: &str) -> bool {
    let base = id.split_once(':').map_or(id, |(base, _)| base);
    if RESERVED.contains(&id) || RESERVED.contains(&base) {
        return true;
    }
    if platform == Platform::Windows && WINDOWS_PAGE_COMMANDS.contains(&id) {
        return true;
    }
    let menu_name = id
        .strip_prefix("std:")
        .and_then(|rest| rest.strip_suffix(':'))
        .unwrap_or(base);
    !platform.is_mac() && MENU_RESERVED.contains(&menu_name)
}
