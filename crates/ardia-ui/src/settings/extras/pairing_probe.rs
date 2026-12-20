use std::cell::RefCell;
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;

use crate::sidebar::motion_clock;

const PAIRING_CACHE_WINDOW: Duration = Duration::from_secs(30);

struct PairingProbe {
    value: Option<bool>,
    checked_at: Option<Instant>,
    pending: Option<Arc<Mutex<Option<bool>>>>,
}

thread_local! {
    static PAIRING_PROBE: RefCell<PairingProbe> = const {
        RefCell::new(PairingProbe {
            value: None,
            checked_at: None,
            pending: None,
        })
    };
}

pub(super) fn cached_password_app_needs_pairing(probe_fn: fn() -> bool) -> bool {
    let now = motion_clock::now();
    PAIRING_PROBE.with(|cell| {
        let mut probe = cell.borrow_mut();
        let settled = probe.pending.as_ref().and_then(|pending| *pending.lock());
        if let Some(result) = settled {
            probe.value = Some(result);
            probe.checked_at = Some(now);
            probe.pending = None;
        }
        let fresh = probe
            .checked_at
            .is_some_and(|at| now.saturating_duration_since(at) < PAIRING_CACHE_WINDOW);
        if !fresh && probe.pending.is_none() {
            let slot = Arc::new(Mutex::new(None));
            let writer = Arc::clone(&slot);
            if std::thread::Builder::new()
                .name("ardia-pairing-probe".into())
                .spawn(move || {
                    *writer.lock() = Some(probe_fn());
                })
                .is_ok()
            {
                probe.pending = Some(slot);
            }
        }
        probe.value.unwrap_or(false)
    })
}
