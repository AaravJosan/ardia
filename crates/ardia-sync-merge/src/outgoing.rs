use crate::Millis;
use crate::canon::utf16_len;
use crate::scope::{
    FileKind, FileMeta, LogFile, Op, RecoveryRead, ScopeOptions, ScopeState, SyncFile, Transport,
    TransportError, WriteDeadline, log_payload, mark_applied, mark_before_durable, parse_sync_file,
    settle_durable,
};
use indexmap::IndexSet;
use std::collections::{BTreeMap, HashMap, HashSet};

#[expect(
    clippy::cast_precision_loss,
    reason = "millisecond times are far below 2^53"
)]
#[must_use]
pub fn as_float(ms: Millis) -> f64 {
    ms as f64
}

fn append_outgoing(
    state: &mut ScopeState,
    device: &str,
    now: Millis,
    ops: Vec<Op>,
    update_origins: bool,
) {
    state.seq += 1;
    let seq = state.seq;
    if update_origins {
        for op in &ops {
            if let Some(mut record) = state
                .records
                .get(&op.k)
                .filter(|record| record.h == op.h)
                .cloned()
            {
                record.o = (device.to_owned(), seq);
                state.put_record(&op.k, record);
            }
        }
    }
    state.journal.get_or_insert_with(Vec::new).push(LogFile {
        v: 1,
        kind: "log".into(),
        device: device.to_owned(),
        seq,
        at: now,
        ops,
    });
}

fn discard_unsent(state: &mut ScopeState, ops: &[Op]) {
    for op in ops {
        if state
            .records
            .get(&op.k)
            .is_some_and(|record| record.h == op.h)
        {
            state.drop_record(&op.k);
            state.drop_base(&op.k);
        }
    }
}

fn queue_outgoing(
    state: &mut ScopeState,
    device: &str,
    now: Millis,
    limit: Option<usize>,
    write_deadline: Option<WriteDeadline<'_>>,
) -> Result<u64, TransportError> {
    if let Some(deadline_of) = write_deadline {
        let (expired, kept): (Vec<Op>, Vec<Op>) = std::mem::take(&mut state.outbox)
            .into_iter()
            .partition(|op| deadline_of(&op.k, &op.v).is_some_and(|at| at <= as_float(now)));
        discard_unsent(state, &expired);
        state.outbox = kept;
    }
    if state.outbox.is_empty() {
        return Ok(0);
    }
    let Some(limit) = limit else {
        let ops = std::mem::take(&mut state.outbox);
        append_outgoing(state, device, now, ops, false);
        return Ok(0);
    };
    let sizes: Vec<usize> = state
        .outbox
        .iter()
        .map(|op| serde_json::to_vec(op).map(|data| data.len() + 1))
        .collect::<Result<_, _>>()
        .map_err(|_| TransportError::Failed("Sync couldn’t encode a change.".into()))?;
    let budget = limit.saturating_sub(1024);
    let mut batch = Vec::new();
    let mut bytes = 0;
    let mut skipped = 0;
    for (op, size) in std::mem::take(&mut state.outbox).into_iter().zip(sizes) {
        if size > budget {
            if state
                .records
                .get(&op.k)
                .is_some_and(|record| record.h == op.h)
            {
                state.skipped_oversized.insert(op.k, op.h);
                skipped += 1;
            }
            continue;
        }
        if bytes + size > budget {
            append_outgoing(state, device, now, std::mem::take(&mut batch), true);
            bytes = 0;
        }
        bytes += size;
        batch.push(op);
    }
    if !batch.is_empty() {
        append_outgoing(state, device, now, batch, true);
    }
    Ok(skipped)
}

enum Found {
    Landed(Option<String>),
    Absent,
    Pending,
}

struct OutgoingLookup {
    removed: bool,
    logs: HashMap<(String, u64), String>,
    snapshots: HashMap<String, u64>,
    inspected: IndexSet<String>,
    known: IndexSet<String>,
    read: bool,
    pending: bool,
}

fn index_snapshot(snapshots: &mut HashMap<String, u64>, vv: &BTreeMap<String, u64>) {
    for (device, seq) in vv {
        if *seq > snapshots.get(device).copied().unwrap_or(0) {
            snapshots.insert(device.clone(), *seq);
        }
    }
}

impl OutgoingLookup {
    fn new(state: &ScopeState, removed: bool) -> Self {
        let inspected: IndexSet<String> =
            state.recovery_inspected.iter().flatten().cloned().collect();
        let mut lookup = OutgoingLookup {
            removed,
            logs: HashMap::new(),
            snapshots: HashMap::new(),
            known: inspected.clone(),
            inspected,
            read: false,
            pending: false,
        };
        for (id, entry) in &state.files {
            if entry.k == FileKind::Bad {
                continue;
            }
            lookup.known.insert(id.clone());
            if entry.k == FileKind::Log
                && let Some(seq) = entry.s
            {
                lookup.logs.insert((entry.d.clone(), seq), id.clone());
            }
            if entry.k == FileKind::Snapshot
                && let Some(vv) = &entry.vv
            {
                index_snapshot(&mut lookup.snapshots, vv);
            }
        }
        lookup
    }

    fn matching(&self, file: &LogFile) -> Option<Option<String>> {
        if let Some(id) = self.logs.get(&(file.device.clone(), file.seq)) {
            return Some(Some(id.clone()));
        }
        (self.snapshots.get(&file.device).copied().unwrap_or(0) >= file.seq).then_some(None)
    }

    fn find(
        &mut self,
        state: &mut ScopeState,
        transport: &dyn Transport,
        scope: &str,
        file: &LogFile,
    ) -> Result<Found, TransportError> {
        if let Some(landed) = self.matching(file) {
            return Ok(Found::Landed(landed));
        }
        if !self.read {
            self.read = true;
            self.inspect(state, transport, scope)?;
        }
        Ok(match self.matching(file) {
            Some(landed) => Found::Landed(landed),
            None if self.pending => Found::Pending,
            None => Found::Absent,
        })
    }

    fn inspect(
        &mut self,
        state: &mut ScopeState,
        transport: &dyn Transport,
        scope: &str,
    ) -> Result<(), TransportError> {
        let known: Vec<String> = self.known.iter().cloned().collect();
        let listing = match transport.read_for_recovery(scope, &known) {
            Ok(RecoveryRead::Listing(listing)) => listing,
            Ok(RecoveryRead::TimedOut) => {
                self.pending = true;
                return Ok(());
            }
            Err(TransportError::Cancelled) => return Err(TransportError::Cancelled),
            Err(_) if self.removed => {
                self.pending = true;
                return Ok(());
            }
            Err(error) => return Err(error),
        };
        let present: HashSet<&str> = listing.present.iter().map(String::as_str).collect();
        self.inspected.retain(|id| present.contains(id.as_str()));
        let unreadable: HashSet<&str> = listing
            .pending
            .iter()
            .map(String::as_str)
            .chain(listing.damaged.iter().map(|(id, _)| id.as_str()))
            .collect();
        self.pending = !unreadable.is_empty();
        let journal = state.journal.as_deref().unwrap_or_default();
        for (id, payload) in &listing.files {
            let Some(entry) = parse_sync_file(payload) else {
                self.pending = true;
                continue;
            };
            let carries_journal = match &entry {
                SyncFile::Log(log) => {
                    self.logs.insert((log.device.clone(), log.seq), id.clone());
                    journal
                        .iter()
                        .any(|batch| batch.device == log.device && batch.seq == log.seq)
                }
                SyncFile::Snapshot(snapshot) => {
                    index_snapshot(&mut self.snapshots, &snapshot.vv);
                    journal.iter().any(|batch| {
                        snapshot.vv.get(&batch.device).copied().unwrap_or(0) >= batch.seq
                    })
                }
            };
            if present.contains(id.as_str())
                && !unreadable.contains(id.as_str())
                && !carries_journal
            {
                self.inspected.insert(id.clone());
            }
        }
        state.recovery_inspected =
            (!self.inspected.is_empty()).then(|| self.inspected.iter().cloned().collect());
        Ok(())
    }
}

fn finish_outgoing(
    state: &mut ScopeState,
    file: &LogFile,
    landed: Option<String>,
    bytes: u64,
    now: Millis,
) {
    if let Some(id) = landed {
        state.files.insert(
            id,
            FileMeta {
                d: file.device.clone(),
                k: FileKind::Log,
                s: Some(file.seq),
                vv: None,
                at: file.at,
                b: Some(bytes),
            },
        );
    }
    mark_applied(state, &file.device, file.seq);
    state.see(&file.device, now);
}

pub fn recover_removed_outgoing(
    state: &mut ScopeState,
    transport: &dyn Transport,
    scope: &str,
    now: Millis,
    discard: &dyn Fn(&str) -> bool,
    discard_absent: bool,
    on_outgoing_recovery: &mut dyn FnMut(&LogFile),
) -> Result<bool, TransportError> {
    let journal = state.journal.clone().unwrap_or_default();
    let mut remaining = Vec::new();
    let mut absent = Vec::new();
    let mut landed = Vec::new();
    let mut lookup = OutgoingLookup::new(state, true);
    for file in journal {
        let dropped: Vec<Op> = file
            .ops
            .iter()
            .filter(|op| discard(&op.k))
            .cloned()
            .collect();
        if dropped.is_empty() {
            remaining.push(file);
            continue;
        }
        match lookup.find(state, transport, scope, &file)? {
            Found::Pending => remaining.push(file),
            Found::Absent if !discard_absent => remaining.push(file),
            Found::Absent => {
                absent.extend(dropped);
                let ops: Vec<Op> = file
                    .ops
                    .iter()
                    .filter(|op| !discard(&op.k))
                    .cloned()
                    .collect();
                if !ops.is_empty() {
                    remaining.push(LogFile { ops, ..file });
                }
            }
            Found::Landed(id) => landed.push((file, id)),
        }
    }
    if absent.is_empty() && landed.is_empty() {
        return Ok(false);
    }
    discard_unsent(state, &absent);
    for (file, id) in landed {
        let bytes = utf16_len(&log_payload(&file));
        finish_outgoing(state, &file, id, bytes, now);
        on_outgoing_recovery(&file);
    }
    if remaining.is_empty() {
        state.journal = None;
        state.recovery_inspected = None;
    } else {
        state.journal = Some(remaining);
    }
    Ok(true)
}

fn persist_journal(state: &ScopeState, options: &mut ScopeOptions) -> Result<(), TransportError> {
    match options.persist.as_mut() {
        Some(persist) => persist(state.journal.as_deref().unwrap_or_default()),
        None => Ok(()),
    }
}

pub fn flush(
    state: &mut ScopeState,
    transport: &dyn Transport,
    scope: &str,
    device: &str,
    now: &dyn Fn() -> Millis,
    options: &mut ScopeOptions,
) -> Result<(), TransportError> {
    let previous_seq = state.seq;
    let skipped = queue_outgoing(
        state,
        device,
        now(),
        transport.max_payload_bytes(),
        options.write_deadline,
    )?;
    if skipped > 0 {
        transport.count_oversized(skipped);
    }
    if state.journal.as_ref().is_none_or(Vec::is_empty) {
        state.journal = None;
        return Ok(());
    }
    if options.persist.is_some() {
        mark_before_durable(state, options.before_durable.as_mut())?;
        persist_journal(state, options)?;
        settle_durable(state);
    }
    let mut lookup: Option<OutgoingLookup> = None;
    let mut index = 0;
    while let Some(mut file) = state.journal.as_ref().and_then(|j| j.get(index)).cloned() {
        let mut payload = log_payload(&file);
        let mut landed: Option<Option<String>> = None;
        let mut checked_carrier = file.seq > previous_seq;
        let mut rejected_at = f64::NEG_INFINITY;
        while landed.is_none() {
            let at = as_float(now()).max(rejected_at);
            let mut expired = Vec::new();
            let mut not_after = f64::INFINITY;
            if let Some(deadline_of) = options.write_deadline {
                for (position, op) in file.ops.iter().enumerate() {
                    let Some(deadline) = deadline_of(&op.k, &op.v) else {
                        continue;
                    };
                    if deadline <= at {
                        expired.push(position);
                    } else if deadline < not_after {
                        not_after = deadline;
                    }
                }
            }
            if !expired.is_empty() {
                if !checked_carrier {
                    let finder = lookup.get_or_insert_with(|| OutgoingLookup::new(state, false));
                    match finder.find(state, transport, scope, &file)? {
                        Found::Pending => break,
                        Found::Landed(id) => {
                            if let Some(recovered) = options.on_outgoing_recovery.as_mut() {
                                recovered(&file);
                            }
                            landed = Some(id);
                        }
                        Found::Absent => {}
                    }
                    checked_carrier = true;
                    continue;
                }
                let mut dropped = Vec::new();
                let mut kept = Vec::new();
                for (position, op) in std::mem::take(&mut file.ops).into_iter().enumerate() {
                    if expired.contains(&position) {
                        dropped.push(op);
                    } else {
                        kept.push(op);
                    }
                }
                file.ops = kept;
                if let Some(slot) = state.journal.as_mut().and_then(|j| j.get_mut(index)) {
                    *slot = file.clone();
                }
                discard_unsent(state, &dropped);
                persist_journal(state, options)?;
                payload = log_payload(&file);
                continue;
            }
            let limit = not_after.is_finite().then_some(not_after);
            match transport.write_before(scope, &payload, limit)? {
                Some(id) => landed = Some(Some(id)),
                None if not_after.is_finite() => rejected_at = not_after,
                None => {
                    return Err(TransportError::Failed(
                        "the carrier write returned no file ID".into(),
                    ));
                }
            }
        }
        let Some(landed) = landed else {
            index += 1;
            continue;
        };
        finish_outgoing(state, &file, landed, utf16_len(&payload), now());
        if let Some(journal) = state.journal.as_mut() {
            journal.remove(index);
        }
        if state.journal.as_ref().is_some_and(|j| !j.is_empty())
            && let Some(checkpoint) = options.checkpoint_outgoing.as_mut()
        {
            checkpoint()?;
        }
    }
    if state.journal.as_ref().is_some_and(|j| !j.is_empty()) {
        return Ok(());
    }
    state.journal = None;
    state.recovery_inspected = None;
    settle_durable(state);
    Ok(())
}
