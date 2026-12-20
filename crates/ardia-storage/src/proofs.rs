use crate::layout::{GroupList, Layout, Moved, TabHome, WindowList};
use crate::mailbox::{Effect, Footprint, Mailbox, Sequenced, fresh};
use crate::recovery::{Artifact, DiskView, LegacySource, MigrationStep, Plan, plan};
use crate::tiers::{BootTarget, boot_window, merge_ordered};
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default)]
struct PlainHasher(u64);

impl Hasher for PlainHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = self.0.wrapping_mul(31).wrapping_add(u64::from(*byte));
        }
    }
}

type Plain = BuildHasherDefault<PlainHasher>;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Upsert(u8, u8),
    Remove(u8),
    Move(u8),
    Window(u8),
    Group,
    Full(u8),
}

impl Footprint for Op {
    type Resource = (u8, u8);

    fn class_of(resource: &Self::Resource) -> usize {
        usize::from(resource.0)
    }

    fn classes() -> usize {
        2
    }

    fn effect(&self) -> Effect<Self::Resource> {
        match *self {
            Op::Upsert(k, _) => Effect::upsert((0, k)),
            Op::Remove(k) => Effect::remove((0, k), &[1]),
            Op::Move(k) => Effect::edit(Some((0, k)), &[1]),
            Op::Window(_) => Effect::upsert((1, 0)),
            Op::Group => Effect::edit(None, &[0, 1]),
            Op::Full(_) => Effect::everything(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Model {
    rows: [Option<(u8, u64)>; 2],
    window: u64,
    applied: u64,
}

fn mix(a: u64, b: u64) -> u64 {
    a.wrapping_mul(31).wrapping_add(b)
}

fn any_op() -> Op {
    let key: u8 = kani::any_where(|k: &u8| *k < 2);
    let value: u8 = kani::any_where(|v: &u8| *v < 4);
    match kani::any_where(|tag: &u8| *tag < 6) {
        0 => Op::Upsert(key, value),
        1 => Op::Remove(key),
        2 => Op::Move(key),
        3 => Op::Window(value),
        4 => Op::Group,
        _ => Op::Full(value),
    }
}

impl Model {
    fn apply(&mut self, op: Op, origin: u64) {
        match op {
            Op::Upsert(k, v) => {
                let slot = &mut self.rows[usize::from(k)];
                let position = slot.map_or(origin, |(_, p)| p);
                *slot = Some((v, position));
            }
            Op::Remove(k) => {
                self.rows[usize::from(k)] = None;
                self.window = mix(self.window, 100 + u64::from(k));
            }
            Op::Move(k) => {
                let slot = &mut self.rows[usize::from(k)];
                let seen = slot.map_or(7, |(v, _)| u64::from(v));
                *slot = slot.map(|(v, p)| (v.wrapping_add(1), p));
                self.window = mix(self.window, seen);
            }
            Op::Window(v) => self.window = u64::from(v),
            Op::Group => {
                let a = self.rows[0].map_or(9, |(v, _)| u64::from(v));
                let b = self.rows[1].map_or(9, |(v, _)| u64::from(v));
                self.rows = self
                    .rows
                    .map(|row| row.map(|(v, p)| (v.wrapping_add(2), p)));
                self.window = mix(mix(self.window, a), b);
            }
            Op::Full(v) => {
                self.rows = [Some((v, 0)), None];
                self.window = u64::from(v);
            }
        }
    }

    fn apply_batch(&mut self, batch: &[Sequenced<Op>]) {
        for entry in batch {
            if fresh(entry.seq, self.applied) {
                self.apply(entry.delta, entry.origin);
                self.applied = entry.seq;
            }
        }
    }
}

const TABS: u8 = 2;

const START: Model = Model {
    rows: [Some((1, 0)), None],
    window: 5,
    applied: 0,
};

#[kani::proof]
#[kani::unwind(6)]
#[kani::solver(cadical)]
fn coalesced_batches_match_every_raw_prefix() {
    let mut raw = START;
    let mut batched = START;
    let mut mailbox: Mailbox<Op, Plain> = Mailbox::with_hasher(0, 2, Plain::default());
    let mut committed = 0u64;
    for step in 0..3u64 {
        let op = any_op();
        if let Ok(seq) = mailbox.push(op) {
            raw.apply(op, seq);
        }
        assert!(mailbox.held() <= 2 + 1);
        assert!(mailbox.slots() <= 2 * 2 + 2 + 1);
        if kani::any() || step == 2 {
            let batch = mailbox.drain();
            let mut last = committed;
            for entry in &batch {
                assert!(entry.seq > last);
                assert!(entry.origin <= entry.seq);
                last = entry.seq;
            }
            if step < 2 && kani::any() {
                mailbox.restore(batch);
                assert!(mailbox.held() <= 2 + 1);
                continue;
            }
            batched.apply_batch(&batch);
            mailbox.settle();
            committed = last;
            assert_eq!(batched.rows, raw.rows);
            assert_eq!(batched.window, raw.window);
            let replay = batched;
            batched.apply_batch(&batch);
            assert_eq!(batched, replay);
        }
    }
}

#[kani::proof]
#[kani::unwind(5)]
fn stale_sequences_never_overwrite() {
    let applied: u64 = kani::any();
    let seq: u64 = kani::any();
    let mut model = Model { applied, ..START };
    let before = model;
    model.apply_batch(&[Sequenced {
        seq,
        origin: seq,
        delta: Op::Window(3),
    }]);
    if seq <= applied {
        assert_eq!(model, before);
    } else {
        assert_eq!(model.applied, seq);
        assert_eq!(model.window, 3);
    }
}

fn any_list(tabs: u8) -> Vec<u8> {
    let mut list = Vec::new();
    for tab in 0..tabs {
        if kani::any() {
            list.push(tab);
        }
    }
    list
}

fn any_layout() -> Layout<u8> {
    let windows = vec![
        WindowList {
            id: 10,
            tabs: any_list(TABS),
            active: vec![(30, kani::any_where(|t: &u8| *t < TABS))],
        },
        WindowList {
            id: 11,
            tabs: any_list(TABS),
            active: vec![(30, kani::any_where(|t: &u8| *t < TABS))],
        },
    ];
    let groups = vec![
        GroupList {
            id: 20,
            window: Some(if kani::any() { 10 } else { 11 }),
            parent: if kani::any() { Some(21) } else { None },
            members: any_list(TABS),
        },
        GroupList {
            id: 21,
            window: Some(if kani::any() { 10 } else { 11 }),
            parent: if kani::any() { Some(20) } else { None },
            members: any_list(TABS),
        },
    ];
    let tabs = (0..TABS)
        .map(|id| TabHome {
            id,
            window: Some(if kani::any() { 10 } else { 11 }),
        })
        .collect();
    Layout {
        windows,
        groups,
        tabs,
    }
}

fn listed(layout: &Layout<u8>, tab: u8) -> usize {
    layout
        .windows
        .iter()
        .map(|w| w.tabs.iter().filter(|t| **t == tab).count())
        .sum()
}

#[kani::proof]
#[kani::unwind(5)]
#[kani::solver(cadical)]
fn moving_a_group_keeps_every_tab() {
    let mut layout = any_layout();
    let before = layout.clone();
    let group = if kani::any() { 20 } else { 21 };
    let dest = if kani::any() { 10 } else { 11 };
    let family = before.family(&group);
    assert_eq!(layout.move_group(&group, &dest), Moved::Applied);
    let home = before
        .groups
        .iter()
        .find(|g| g.id == group)
        .and_then(|g| g.window);
    if home == Some(dest) {
        assert_eq!(layout, before);
        return;
    }
    let members = before
        .groups
        .iter()
        .find(|g| g.id == group)
        .map(|g| g.members.clone())
        .unwrap_or_default();
    for (was, now) in before.groups.iter().zip(&layout.groups) {
        assert_eq!(was.id, now.id);
        if now.id == group {
            assert_eq!(now.members, members);
            assert_eq!(now.window, Some(dest));
            assert_eq!(now.parent, None);
        } else if family.contains(&now.id) {
            let kept: Vec<u8> = was
                .members
                .iter()
                .copied()
                .filter(|t| members.contains(t))
                .collect();
            assert_eq!(now.members, kept);
            assert_eq!(now.window, Some(dest));
            assert_eq!(now.parent, was.parent);
        } else {
            let kept: Vec<u8> = was
                .members
                .iter()
                .copied()
                .filter(|t| !members.contains(t))
                .collect();
            assert_eq!(now.members, kept);
            assert_eq!(now.window, was.window);
            assert_eq!(now.parent, was.parent);
        }
    }
    for tab in 0..TABS {
        let was_listed = listed(&before, tab) > 0;
        if members.contains(&tab) {
            assert_eq!(listed(&layout, tab), 1);
            assert!(
                layout
                    .windows
                    .iter()
                    .any(|w| w.id == dest && w.tabs.contains(&tab))
            );
            assert!(
                layout
                    .tabs
                    .iter()
                    .all(|h| h.id != tab || h.window == Some(dest))
            );
            assert!(
                layout
                    .groups
                    .iter()
                    .all(|g| !g.members.contains(&tab) || g.window == Some(dest))
            );
            assert!(
                layout
                    .windows
                    .iter()
                    .all(|w| w.id == dest || w.active.iter().all(|(_, a)| *a != tab))
            );
        } else {
            assert_eq!(listed(&layout, tab), listed(&before, tab));
            assert_eq!(was_listed, listed(&layout, tab) > 0);
        }
    }
    assert_eq!(layout.tabs.len(), before.tabs.len());
}

#[kani::proof]
#[kani::unwind(5)]
#[kani::solver(cadical)]
fn moving_a_tab_lists_it_once_and_keeps_the_rest() {
    let mut layout = any_layout();
    let before = layout.clone();
    let tab: u8 = kani::any_where(|t: &u8| *t < TABS);
    let dest = if kani::any() { 10 } else { 11 };
    let index: usize = kani::any_where(|i: &usize| *i < 5);
    assert_eq!(layout.move_tab(&tab, &dest, index), Moved::Applied);
    assert_eq!(listed(&layout, tab), 1);
    assert!(
        layout
            .windows
            .iter()
            .any(|w| w.id == dest && w.tabs.contains(&tab))
    );
    for other in 0..TABS {
        if other != tab {
            assert_eq!(listed(&layout, other), listed(&before, other));
        }
    }
    for group in &layout.groups {
        if group.members.contains(&tab) {
            assert_eq!(group.window, Some(dest));
        }
    }
    for window in &layout.windows {
        if window.id != dest {
            assert!(window.active.iter().all(|(_, active)| *active != tab));
        }
    }
    let settled = layout.clone();
    assert_eq!(layout.move_tab(&tab, &99, 0), Moved::MissingWindow);
    assert_eq!(layout.move_tab(&9, &dest, 0), Moved::MissingTab);
    assert_eq!(layout, settled);
}

#[kani::proof]
#[kani::unwind(5)]
#[kani::solver(cadical)]
fn removing_a_group_or_unknown_window_drops_nothing() {
    let mut layout = any_layout();
    let before = layout.clone();
    let mut removed = layout.clone();
    let tab: u8 = kani::any_where(|t: &u8| *t < TABS);
    removed.remove_tab(&tab);
    assert_eq!(listed(&removed, tab), 0);
    assert!(
        removed
            .windows
            .iter()
            .all(|w| w.active.iter().all(|(_, a)| *a != tab))
    );
    assert!(removed.groups.iter().all(|g| !g.members.contains(&tab)));
    let away = |g: &GroupList<u8>| g.window != Some(99);
    if layout.groups.iter().filter(|g| g.id == 20).all(away) {
        assert_eq!(layout.move_group(&20, &99), Moved::MissingWindow);
    }
    assert_eq!(layout.move_group(&99, &10), Moved::MissingGroup);
    assert_eq!(layout, before);
}

fn any_place() -> Option<u8> {
    match kani::any_where(|c: &u8| *c < 4) {
        0 => Some(10),
        1 => Some(11),
        2 => Some(12),
        _ => None,
    }
}

fn any_profile() -> Option<u8> {
    match kani::any_where(|c: &u8| *c < 3) {
        0 => Some(30),
        1 => Some(31),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ModelTab {
    key: u8,
    position: u8,
    window: Option<u8>,
    profile: Option<u8>,
}

#[kani::proof]
#[kani::unwind(6)]
#[kani::solver(cadical)]
fn tiered_hydration_equals_the_full_load() {
    let two_windows: bool = kani::any();
    let windows: Vec<u8> = if two_windows { vec![10, 11] } else { vec![10] };
    let order: Vec<u8> = if kani::any() {
        vec![11, 10]
    } else {
        vec![10, 11]
    };
    let focused = any_place();
    let picked = boot_window(focused.as_ref(), &order, &windows).copied();
    assert!(picked.is_some_and(|w| windows.contains(&w)));
    if let Some(f) = focused
        && windows.contains(&f)
    {
        assert_eq!(picked, Some(f));
    }
    let active: Option<u8> = if kani::any() {
        Some(kani::any_where(|k: &u8| *k < TABS))
    } else {
        None
    };
    let target = BootTarget {
        window: picked,
        profile: any_profile(),
        active_tab: active,
    };
    let full: Vec<ModelTab> = (0..TABS)
        .map(|key| ModelTab {
            key,
            position: kani::any(),
            window: any_place(),
            profile: any_profile(),
        })
        .collect();
    let eager_of = |t: &ModelTab| target.eager_tab(&t.key, t.window.as_ref(), t.profile.as_ref());
    let eager: Vec<ModelTab> = full.iter().copied().filter(|t| eager_of(t)).collect();
    let deferred: Vec<ModelTab> = full.iter().copied().filter(|t| !eager_of(t)).collect();
    let order_rows =
        |a: &ModelTab, b: &ModelTab| a.position.cmp(&b.position).then(a.key.cmp(&b.key));
    let merged = merge_ordered(eager, deferred, order_rows);
    let mut expected = full.clone();
    expected.sort_by(order_rows);
    assert_eq!(merged, expected);
    if let Some(a) = active {
        assert!(full.iter().filter(|t| t.key == a).all(|t| eager_of(t)));
    }
    for t in &full {
        if eager_of(t) && Some(t.key) != active {
            assert_eq!(t.window, target.window);
            assert_eq!(t.profile, target.profile);
        }
    }
}

fn any_artifact() -> Artifact {
    match kani::any_where(|c: &u8| *c < 3) {
        0 => Artifact::Absent,
        1 => Artifact::Corrupt,
        _ => Artifact::Valid,
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Disk {
    database: (Artifact, u8),
    legacy: (Artifact, u8),
    backup: (Artifact, u8),
}

impl Disk {
    fn view(&self) -> DiskView {
        DiskView {
            database: self.database.0,
            legacy: self.legacy.0,
            backup: self.backup.0,
            quarantined: false,
        }
    }

    fn recover(&self) -> Option<u8> {
        match plan(self.view()) {
            Plan::OpenDatabase => Some(self.database.1),
            Plan::Migrate {
                from: LegacySource::Primary,
                ..
            } => Some(self.legacy.1),
            Plan::Migrate {
                from: LegacySource::Backup,
                ..
            } => Some(self.backup.1),
            Plan::Fresh | Plan::Unrecoverable => None,
        }
    }
}

#[kani::proof]
#[kani::unwind(10)]
fn interrupted_migration_recovers_the_original_session() {
    let session: u8 = kani::any();
    let stale: u8 = kani::any();
    let mut disk = Disk {
        database: (Artifact::Absent, 0),
        legacy: (Artifact::Valid, session),
        backup: (any_artifact(), stale),
    };
    let crash_at: usize = kani::any_where(|k: &usize| *k <= MigrationStep::ALL.len());
    for (index, step) in MigrationStep::ALL.iter().enumerate() {
        if index == crash_at {
            break;
        }
        match step {
            MigrationStep::WriteBackup => disk.backup = (Artifact::Valid, session),
            MigrationStep::Publish => disk.database = (Artifact::Valid, session),
            _ => {}
        }
    }
    assert_eq!(disk.recover(), Some(session));
    let published = crash_at == MigrationStep::ALL.len();
    if published {
        assert_eq!(plan(disk.view()), Plan::OpenDatabase);
        let mut rotted = disk;
        rotted.database.0 = Artifact::Corrupt;
        if kani::any() {
            rotted.legacy.0 = Artifact::Corrupt;
        }
        assert_eq!(rotted.recover(), Some(session));
    }
}

#[kani::proof]
fn recovery_never_starts_empty_while_a_copy_is_readable() {
    let view = DiskView {
        database: any_artifact(),
        legacy: any_artifact(),
        backup: any_artifact(),
        quarantined: kani::any(),
    };
    let decided = plan(view);
    let readable = view.database == Artifact::Valid
        || view.legacy == Artifact::Valid
        || view.backup == Artifact::Valid;
    if readable {
        assert!(!matches!(decided, Plan::Fresh | Plan::Unrecoverable));
    }
    if decided == Plan::Fresh {
        assert!(view.database == Artifact::Absent);
        assert!(view.legacy == Artifact::Absent && view.backup == Artifact::Absent);
        assert!(!view.quarantined);
    }
    let quarantines = matches!(
        decided,
        Plan::Migrate {
            quarantine: true,
            ..
        }
    );
    if quarantines {
        assert!(view.database == Artifact::Corrupt);
        assert!(view.legacy == Artifact::Valid || view.backup == Artifact::Valid);
    }
    if view.database == Artifact::Corrupt && !readable {
        assert_eq!(decided, Plan::Unrecoverable);
    }
}
