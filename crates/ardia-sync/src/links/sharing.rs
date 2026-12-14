use std::collections::BTreeSet;

use ardia_state::BrowserState;
use ardia_state::sync::SyncDoc;
use ardia_state::sync_api::DeviceKind;
use ardia_state::sync_engine::scope::pull_settled;
use serde_json::{Map, Value};

use super::{
    being_removed, device_being_removed, linked_profile_id, remote_profile_record, retiring_link,
};
use crate::adapters::SHARE;
use crate::{APP_SCOPE, Scopes, summary};

fn active_sharer(
    doc: &SyncDoc,
    scopes: &Scopes,
    state: &BrowserState,
    owner: &str,
    sharer: &str,
) -> bool {
    if let Some(here) = linked_profile_id(doc, state, sharer)
        && let Some(data) = state.profiles[&here].data_id.as_ref()
        && doc
            .profiles
            .get(data)
            .is_some_and(|link| link.sync_id == owner)
        && !retiring_link(doc, state, owner)
    {
        return true;
    }
    let app = &scopes[APP_SCOPE];
    if !app.joined || !pull_settled(app) {
        return true;
    }
    summary::device_records(scopes).iter().any(|(id, device)| {
        Some(id) != doc.device_id.as_ref()
            && summary::device_kind_of(Some(device)) == DeviceKind::Mac
            && !device_being_removed(doc, scopes, id)
            && device
                .get("o")
                .and_then(Value::as_array)
                .is_none_or(|order| order.iter().any(|p| p == sharer))
    })
}

fn sharer_of<'a>(key: &'a str, value: &Value, owner: &str) -> Option<&'a str> {
    let sharer = key.strip_prefix(SHARE)?;
    (sharer != owner && value.get("o").and_then(Value::as_str) == Some(owner)).then_some(sharer)
}

fn blocks_removal(
    doc: &SyncDoc,
    scopes: &Scopes,
    state: &BrowserState,
    sync_id: &str,
    sharer: &str,
) -> bool {
    remote_profile_record(scopes, sharer).is_some()
        && !being_removed(doc, scopes, state, sharer)
        && active_sharer(doc, scopes, state, sync_id, sharer)
}

pub(super) fn removable_shares(
    doc: &SyncDoc,
    scopes: &Scopes,
    state: &BrowserState,
    sync_id: &str,
) -> Option<Map<String, Value>> {
    let mut stale = Map::new();
    let Some(app) = scopes.get(APP_SCOPE) else {
        return Some(stale);
    };
    for (key, record) in &app.records {
        let Some(sharer) = sharer_of(key, &record.v, sync_id) else {
            continue;
        };
        if blocks_removal(doc, scopes, state, sync_id, sharer) {
            return None;
        }
        stale.insert(key.clone(), Value::String(record.h.clone()));
    }
    Some(stale)
}

static REFUSAL_WARNED: parking_lot::Mutex<BTreeSet<String>> =
    parking_lot::Mutex::new(BTreeSet::new());

pub(super) fn note_removal_refused(
    doc: &SyncDoc,
    scopes: &Scopes,
    state: &BrowserState,
    sync_id: &str,
) {
    ardia_telemetry::counts::count("synced_profile_removals_refused_by_share");
    if !REFUSAL_WARNED.lock().insert(sync_id.to_owned()) {
        return;
    }
    let blocking = scopes.get(APP_SCOPE).map_or(0, |app| {
        app.records
            .iter()
            .filter_map(|(key, record)| sharer_of(key, &record.v, sync_id))
            .filter(|sharer| blocks_removal(doc, scopes, state, sync_id, sharer))
            .count()
    });
    log::warn!(
        "[sync] removing synced profile {sync_id} was refused, share records still using its data: {blocking}"
    );
}

pub(super) fn forget_refusal(sync_id: &str) {
    REFUSAL_WARNED.lock().remove(sync_id);
}

pub fn shares_its_data(
    doc: &SyncDoc,
    scopes: &Scopes,
    state: &BrowserState,
    sync_id: &str,
) -> bool {
    removable_shares(doc, scopes, state, sync_id).is_none()
}
