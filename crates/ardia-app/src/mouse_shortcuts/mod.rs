use std::sync::{Mutex, OnceLock, Weak};

use ardia_state::{TabId, WindowId};

use crate::coordinator::{AppCoordinator, ShellEffect};
pub use crate::platform::mouse_shortcuts::{install, window_number_of};
pub use crate::pointer::PageDirection;
use crate::pointer::{ClaimVerdict, PointerButton, PointerClaims, PointerKeys, PointerPhase};

fn claims() -> &'static Mutex<PointerClaims<TabId>> {
    static CLAIMS: OnceLock<Mutex<PointerClaims<TabId>>> = OnceLock::new();
    CLAIMS.get_or_init(|| Mutex::new(PointerClaims::default()))
}

pub fn focus_lost() {
    if let Ok(mut claims) = claims().lock() {
        claims.focus_lost();
    }
}

pub(crate) fn coordinator() -> &'static OnceLock<Weak<AppCoordinator>> {
    static COORDINATOR: OnceLock<Weak<AppCoordinator>> = OnceLock::new();
    &COORDINATOR
}

pub fn target_window(state: &ardia_state::BrowserState) -> Option<WindowId> {
    crate::menu_bridge::focused_window(state)
}

pub fn pick_window(
    under_pointer: Option<WindowId>,
    front: Option<WindowId>,
    is_browser: impl Fn(&WindowId) -> bool,
) -> Option<WindowId> {
    under_pointer.filter(|window| is_browser(window)).or(front)
}

pub fn handle(
    phase: PointerPhase,
    button: PointerButton,
    keys: PointerKeys,
    in_settings: bool,
    window_number: Option<isize>,
    lands_on: impl FnOnce() -> Option<TabId>,
) -> bool {
    let Some(me) = coordinator().get().and_then(Weak::upgrade) else {
        return false;
    };
    let flags = keys.shortcut_flags();
    let Ok(mut claims) = claims().lock() else {
        return false;
    };
    let verdict = claims.feed(
        phase,
        button,
        || {
            if in_settings {
                return None;
            }
            let state = me.store.snapshot();
            let table = ardia_ui::keybindings::MouseShortcutTable::of(&state);
            table.command(button.number(), flags).map(str::to_owned)
        },
        lands_on,
        crate::webkit::page::shown_in_window,
    );
    drop(claims);
    match verdict {
        ClaimVerdict::Pass => false,
        ClaimVerdict::Swallow => true,
        ClaimVerdict::Navigate(tab, direction) => {
            me.navigate_from_page(tab, direction);
            true
        }
        ClaimVerdict::Run(command) => {
            let state = me.store.snapshot();
            if let Some(window) = target_window(&state) {
                match button {
                    PointerButton::Middle => {
                        ardia_telemetry::counts::count("mouse_shortcut_runs_middle")
                    }
                    PointerButton::Back => {
                        ardia_telemetry::counts::count("mouse_shortcut_runs_button4")
                    }
                    PointerButton::Forward => {
                        ardia_telemetry::counts::count("mouse_shortcut_runs_button5")
                    }
                    PointerButton::Left | PointerButton::Right => {}
                }
                me.effect(ShellEffect::RunCommand {
                    window,
                    window_number,
                    command,
                    mouse_flags: Some(flags),
                });
            }
            true
        }
    }
}

impl AppCoordinator {
    pub(crate) fn navigate_from_page(&self, tab: TabId, direction: PageDirection) {
        use ardia_ui::{HostCommand, UiHost};
        let state = self.store.snapshot();
        let Some(listed) = state.tab(tab.as_str()) else {
            return;
        };
        let can_go = match direction {
            PageDirection::Back => listed.live.can_go_back || self.back_to_new_tab(&tab),
            PageDirection::Forward => listed.live.can_go_forward,
        };
        if !can_go {
            return;
        }
        let webkit = crate::webkit::page::has(&tab);
        match direction {
            PageDirection::Back => self.send(HostCommand::GoBack(tab)),
            PageDirection::Forward => self.send(HostCommand::GoForward(tab)),
        }
        if webkit {
            crate::webkit::telemetry::note_webkit_count("mouseNavigation");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{WindowId, pick_window};

    #[test]
    fn the_window_under_the_pointer_wins_when_it_is_a_browser_window() {
        let front = Some(WindowId::new("front"));
        let under = Some(WindowId::new("under"));
        assert_eq!(pick_window(under.clone(), front.clone(), |_| true), under);
        assert_eq!(pick_window(under, front.clone(), |_| false), front);
        assert_eq!(pick_window(None, front.clone(), |_| true), front);
    }
}
