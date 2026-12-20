pub use ardia_flight_recorder::{ActionKind, EventKind, FlightEvent};
use ardia_flight_recorder::{FlightRecorder, TAIL};
use serde_json::{Value, json};

pub static RECORDER: FlightRecorder = FlightRecorder::new();

#[inline]
pub fn note(kind: EventKind, arg0: u16, arg1: u16) {
    if crate::ENABLED {
        RECORDER.record(FlightEvent {
            timestamp_ns: crate::now_ns(),
            kind,
            arg0,
            arg1,
        });
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Tail {
    pub(crate) until_ns: u64,
    events: [FlightEvent; TAIL],
    len: usize,
}

impl Tail {
    pub(crate) fn capture(until_ns: u64) -> Self {
        let mut events = [FlightEvent::default(); TAIL];
        let len = RECORDER.recent_before(until_ns, &mut events).len();
        Self {
            until_ns,
            events,
            len,
        }
    }

    fn json(&self) -> Value {
        Value::Array(
            self.events[..self.len]
                .iter()
                .map(|event| {
                    json!({
                        "timestamp_ns": event.timestamp_ns,
                        "kind": format!("{:?}", event.kind),
                        "arg0": event.arg0,
                        "arg1": event.arg1,
                    })
                })
                .collect(),
        )
    }
}

pub fn profile() -> Value {
    let mut snapshot = crate::snapshot_json();
    snapshot["flight"] = Tail::capture(crate::now_ns()).json();
    if let Some(hang) = crate::recent_hangs().first() {
        snapshot["before_stall"] = crate::expect::before_stall(hang.at_ns).json();
    }
    snapshot
}

#[cfg(all(test, feature = "enabled"))]
#[test]
fn the_reporter_preserves_the_before_stall_tail_across_later_laps() {
    let _guard = crate::tests::GLOBALS
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    crate::record::reset_for_tests();
    crate::expect::reset_for_tests();
    let clock = crate::record::freeze_clock(10_000_000_000);
    note(EventKind::Action, ActionKind::Select as u16, 0);
    let stall = crate::now_ns();
    clock.advance(std::time::Duration::from_secs(1));
    crate::record::note_stall(stall, 1_000_000, "unattributed");
    crate::expect::drain(crate::now_ns(), crate::expect::Delivery::Off);
    for _ in 0..ardia_flight_recorder::CAPACITY {
        note(EventKind::FrameEnd, 0, 0);
    }
    let snapshot = profile();
    assert_eq!(snapshot["flight"][0]["kind"], "FrameEnd");
    assert!(
        snapshot["before_stall"]
            .as_array()
            .is_some_and(|events| events.iter().any(|event| event["kind"] == "Action"
                && event["timestamp_ns"] == stall
                && event["arg0"] == ActionKind::Select as u16))
    );
}
