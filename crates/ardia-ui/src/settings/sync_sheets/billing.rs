use super::*;
use crate::sync_api::{BillingState, BillingView};

#[derive(Default)]
pub(super) struct BillingUi {
    pub(super) status: Option<BillingView>,
    pub(super) busy: bool,
    pub(super) error: Option<String>,
}

pub(super) fn check(view: &mut SettingsWindowView, cx: &mut Context<SettingsWindowView>) {
    let uses_relay = view.sync_status.enabled
        && view
            .sync_status
            .folder
            .as_deref()
            .and_then(crate::sync_api::relay_url)
            .is_some();
    if !uses_relay {
        view.sync.billing = BillingUi::default();
        return;
    }
    ask(view, SyncAction::CheckBilling, cx, |view, answer, _| {
        if let SyncAnswer::Billing(status) = answer {
            view.sync.billing.status = Some(status);
            view.sync.billing.error = None;
        }
    });
}

pub(super) fn handle(
    view: &mut SettingsWindowView,
    command: &str,
    cx: &mut Context<SettingsWindowView>,
) -> bool {
    match command {
        "billingCheckout" => {
            if !view.sync.billing.busy {
                view.sync.billing.busy = true;
                view.sync.billing.error = None;
                ask(
                    view,
                    SyncAction::OpenBillingCheckout,
                    cx,
                    |view, answer, _| {
                        view.sync.billing.busy = false;
                        if let SyncAnswer::Failed(problem) = answer {
                            view.sync.billing.error = Some(problem);
                        }
                    },
                );
            }
            true
        }
        "billingPortal" => {
            if !view.sync.billing.busy {
                view.sync.billing.busy = true;
                view.sync.billing.error = None;
                ask(
                    view,
                    SyncAction::OpenBillingPortal,
                    cx,
                    |view, answer, _| {
                        view.sync.billing.busy = false;
                        if let SyncAnswer::Failed(problem) = answer {
                            view.sync.billing.error = Some(problem);
                        }
                    },
                );
            }
            true
        }
        "billingRefresh" => {
            view.sync.billing.error = None;
            ask(
                view,
                SyncAction::CheckBilling,
                cx,
                |view, answer, cx| match answer {
                    SyncAnswer::Billing(status) => {
                        let active = matches!(
                            status.state,
                            BillingState::Active | BillingState::Grace | BillingState::Free
                        );
                        view.sync.billing.status = Some(status);
                        if active {
                            ask(view, SyncAction::SyncNow, cx, |_, _, _| {});
                        }
                    }
                    SyncAnswer::Failed(problem) => view.sync.billing.error = Some(problem),
                    _ => {}
                },
            );
            true
        }
        _ => false,
    }
}

pub(super) fn subscription_row(
    view: &SettingsWindowView,
    p: &Palette,
    uses_relay: bool,
) -> Option<AnyElement> {
    if !uses_relay {
        return None;
    }
    let payment_error = view
        .sync_status
        .engine
        .error
        .as_deref()
        .is_some_and(|e| e.contains("subscription"));
    let billing = view.sync.billing.status.as_ref();
    let state = billing.map(|b| b.state).unwrap_or(if payment_error {
        BillingState::Expired
    } else {
        BillingState::Free
    });
    let busy = view.sync.billing.busy;
    let (detail, buttons) = match state {
        BillingState::Free => return None,
        BillingState::Active => {
            let detail = if billing.is_some_and(|b| b.cancel_at_period_end) {
                "Active — cancels at the end of the current billing period."
            } else {
                "Active — instant encrypted sync across all paired devices."
            };
            (
                detail,
                vec![button(
                    view,
                    "sync-billing-portal",
                    if busy {
                        "Opening…"
                    } else {
                        "Manage Billing…"
                    },
                    ButtonKind::Plain,
                    busy,
                    cmd("billingPortal"),
                )],
            )
        }
        BillingState::Grace => (
            "Payment needed — sync stays active during your 7-day grace window.",
            vec![button(
                view,
                "sync-billing-portal",
                if busy {
                    "Opening…"
                } else {
                    "Update Billing…"
                },
                ButtonKind::Primary,
                busy,
                cmd("billingPortal"),
            )],
        ),
        BillingState::Expired | BillingState::Required => {
            let label = if state == BillingState::Required {
                "Subscribe…"
            } else {
                "Renew Subscription…"
            };
            (
                "Read-only mode — your synced data is safe to read. Subscribe to resume uploading changes.",
                vec![
                    button(
                        view,
                        "sync-billing-checkout",
                        if busy { "Opening…" } else { label },
                        ButtonKind::Primary,
                        busy,
                        cmd("billingCheckout"),
                    ),
                    button(
                        view,
                        "sync-billing-refresh",
                        "Refresh",
                        ButtonKind::Plain,
                        busy,
                        cmd("billingRefresh"),
                    ),
                ],
            )
        }
    };
    Some(row(
        p,
        None,
        Some("Subscription".into()),
        Some(detail.to_owned()),
        buttons,
    ))
}
