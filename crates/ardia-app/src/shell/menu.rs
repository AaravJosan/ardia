use super::{App, AppCoordinator, Shell};
use futures::FutureExt as _;

pub(super) struct PendingMenu {
    tab: Option<ardia_state::TabId>,
    wake: gpui::Task<()>,
}

impl Shell {
    pub(super) fn menu_idle(&mut self, tab: Option<&ardia_state::TabId>, cx: &mut App) -> bool {
        if let Some(pending) = &mut self.pending_menu
            && pending.tab.as_ref() == tab
        {
            return (&mut pending.wake).now_or_never().is_some();
        }
        let timer = cx
            .background_executor()
            .timer(std::time::Duration::from_millis(50));
        let coordinator = self.coordinator.weak();
        self.pending_menu = Some(PendingMenu {
            tab: tab.cloned(),
            wake: cx.spawn(async move |_| {
                timer.await;
                if let Some(coordinator) = coordinator.upgrade() {
                    coordinator.wake();
                }
            }),
        });
        false
    }
}

pub(super) fn install_hosted(
    bar: &ardia_engine::macos::menu::MenuBar,
    dock: &ardia_engine::macos::menu::Menu,
    shortcuts_changed: bool,
    coordinator: &AppCoordinator,
) -> bool {
    if let Err(problem) = bar.install() {
        log::warn!("the menu bar didn't install: {problem}");
        return false;
    }
    if shortcuts_changed && let Some(engine) = coordinator.engine() {
        engine.set_policy(std::sync::Arc::new(crate::policy::AppPolicy::new(
            coordinator.weak(),
            crate::policy::reserved_chords(bar),
        )));
    }
    if let Err(problem) = ardia_engine::macos::dock_menu::install_dock_menu(dock) {
        log::warn!("the Dock menu didn't install: {problem}");
    }
    true
}
