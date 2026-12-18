use super::{Shell, UnboundedReceiver};

pub(super) const PLATFORM_TURN: std::time::Duration = std::time::Duration::from_millis(1);

pub(super) async fn keep_pumping(
    mut shell: Shell,
    mut wakes: UnboundedReceiver<()>,
    cx: &mut gpui::AsyncApp,
) {
    loop {
        if cx.update(|cx| shell.run_pump(cx)) || shell.coordinator.has_pending_work() {
            cx.background_executor().timer(PLATFORM_TURN).await;
            while wakes.try_recv().is_ok() {}
            continue;
        }
        let awake = shell
            .wait_for_pump(&mut wakes, |shell| cx.update(|cx| shell.sync_menu(cx)))
            .await;
        if !awake {
            break;
        }
        while wakes.try_recv().is_ok() {}
    }
}
