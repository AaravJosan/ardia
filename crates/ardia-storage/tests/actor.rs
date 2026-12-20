mod common;

use ardia_storage::migrate::DATABASE;
use ardia_storage::{Delta, Priority, Record, SendError, Snapshot, StorageActor, Store, Table};
use common::{Shape, session, store_with};
use serde_json::json;
use std::time::Duration;

const WAIT: Duration = Duration::from_secs(30);

#[test]
fn deltas_reach_disk_off_thread_and_flush_on_shutdown() {
    let doc = session(&Shape {
        windows: 2,
        profiles: 2,
        tabs: 50,
        groups: 5,
    });
    let dir = tempfile::tempdir().expect("tempdir");
    let store = store_with(dir.path(), &doc);
    let actor = StorageActor::spawn(store).expect("spawn");
    for n in 0..2_000 {
        actor
            .send(Delta::UpsertTab(Record::new(
                format!("tab-{}", n % 50),
                json!({"id": format!("tab-{}", n % 50), "windowId": "w-0", "profileId": "p-0", "n": n}),
            )))
            .expect("send");
    }
    actor
        .send(Delta::MoveGroupToWindow {
            group: "g-1".into(),
            window: "w-0".into(),
        })
        .expect("send");
    for n in 0..10 {
        actor
            .send(Delta::RemoveTab {
                id: format!("tab-{n}"),
            })
            .expect("send");
    }
    let stats = actor.stats();
    assert_eq!(stats.last_seq, 2_011);
    let report = actor.shutdown().expect("clean shutdown");
    assert_eq!(report.applied_seq, 2_011);
    assert!(report.batches <= 2_011);
    let store = Store::open(&dir.path().join(DATABASE)).expect("reopen");
    let full = store.load_full().expect("full");
    assert_eq!(full.tab_count(), 40);
    let last = full
        .table(Table::Tabs)
        .iter()
        .find(|t| t.key == "tab-49")
        .expect("tab-49");
    assert_eq!(last.body["n"], json!(1_999));
    let wal = dir.path().join(format!("{DATABASE}-wal"));
    assert!(
        std::fs::metadata(&wal).map(|m| m.len()).unwrap_or(0) == 0,
        "shutdown checkpoints the WAL"
    );
}

#[test]
fn flush_waits_for_every_sent_delta() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut store = Store::open(&dir.path().join(DATABASE)).expect("open");
    store.import(&Snapshot::empty()).expect("import");
    let actor = StorageActor::spawn(store).expect("spawn");
    let mut last = 0;
    for n in 0..300 {
        last = actor
            .send(Delta::UpsertTab(Record::new(
                format!("t{n}"),
                json!({"id": n}),
            )))
            .expect("send");
    }
    assert_eq!(actor.flush(WAIT).expect("flush"), last);
    let stats = actor.stats();
    assert_eq!(stats.pending, 0);
    assert_eq!(stats.applied_seq, last);
    if cfg!(any(target_vendor = "apple", target_os = "linux", windows)) {
        assert_eq!(stats.priority, Some(Priority::Utility));
    }
    drop(actor);
    let reader = Store::open(&dir.path().join(DATABASE)).expect("reopen");
    assert_eq!(reader.load_full().expect("full").tab_count(), 300);
}

#[test]
fn dropping_the_actor_flushes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut store = Store::open(&dir.path().join(DATABASE)).expect("open");
    store.import(&Snapshot::empty()).expect("import");
    let actor = StorageActor::spawn(store).expect("spawn");
    for n in 0..100 {
        actor
            .send(Delta::UpsertTab(Record::new(
                format!("t{n}"),
                json!({"id": n}),
            )))
            .expect("send");
    }
    drop(actor);
    let reader = Store::open(&dir.path().join(DATABASE)).expect("reopen");
    assert_eq!(reader.load_full().expect("full").tab_count(), 100);
    assert_eq!(reader.applied_seq().expect("seq"), 100);
}

#[test]
fn full_mailbox_reports_backpressure_until_a_checkpoint() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut store = Store::open(&dir.path().join(DATABASE)).expect("open");
    store.import(&Snapshot::empty()).expect("import");
    let actor = StorageActor::spawn_with_capacity(store, 1).expect("spawn");
    let mut saw_full = false;
    for n in 0..10_000 {
        match actor.send(Delta::RemoveTab {
            id: format!("t{n}"),
        }) {
            Ok(_) => {}
            Err(SendError::Full { .. }) => {
                saw_full = true;
                break;
            }
            Err(other) => panic!("{other:?}"),
        }
    }
    if saw_full {
        assert!(actor.stats().needs_checkpoint);
        let mut snapshot = Snapshot::empty();
        snapshot
            .table_mut(Table::Tabs)
            .push(ardia_storage::Row::new("kept", json!({"id": "kept"})));
        actor
            .send(Delta::FullCheckpoint(Box::new(snapshot)))
            .expect("checkpoint fits");
        assert!(!actor.stats().needs_checkpoint);
    }
    actor.flush(WAIT).expect("flush");
    drop(actor);
    let reader = Store::open(&dir.path().join(DATABASE)).expect("reopen");
    if saw_full {
        assert_eq!(reader.load_full().expect("full").tab_count(), 1);
    }
}
