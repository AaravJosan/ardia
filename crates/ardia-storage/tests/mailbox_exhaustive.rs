use ardia_storage::mailbox::{Effect, Footprint, Mailbox, Sequenced, fresh};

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

const START: Model = Model {
    rows: [Some((1, 0)), None],
    window: 5,
    applied: 0,
};

const CAPACITY: usize = 2;
const STEPS: usize = 4;

fn alphabet() -> Vec<Op> {
    let mut ops = Vec::new();
    for k in 0..2 {
        for v in 0..2 {
            ops.push(Op::Upsert(k, v));
        }
        ops.push(Op::Remove(k));
        ops.push(Op::Move(k));
    }
    for v in 0..2 {
        ops.push(Op::Window(v));
        ops.push(Op::Full(v));
    }
    ops.push(Op::Group);
    ops
}

#[derive(Clone, Copy, PartialEq)]
enum After {
    Keep,
    Commit,
    Fail,
}

fn run(ops: &[Op], schedule: &[After]) {
    let mut raw = START;
    let mut batched = START;
    let mut mailbox: Mailbox<Op> = Mailbox::new(0, CAPACITY);
    let mut committed = 0u64;
    for (step, (op, after)) in ops.iter().zip(schedule).enumerate() {
        if let Ok(seq) = mailbox.push(*op) {
            raw.apply(*op, seq);
        }
        assert!(mailbox.held() <= CAPACITY + 1, "{ops:?} {step}");
        assert!(mailbox.slots() <= 2 * CAPACITY + 17);
        if *after == After::Keep {
            continue;
        }
        let batch = mailbox.drain();
        let mut last = committed;
        for entry in &batch {
            assert!(entry.seq > last);
            assert!(entry.origin <= entry.seq);
            last = entry.seq;
        }
        if *after == After::Fail {
            mailbox.restore(batch);
            assert!(mailbox.held() <= CAPACITY + 1);
            continue;
        }
        batched.apply_batch(&batch);
        mailbox.settle();
        committed = last;
        assert_eq!(
            (batched.rows, batched.window),
            (raw.rows, raw.window),
            "{ops:?}"
        );
        let replay = batched;
        batched.apply_batch(&batch);
        assert_eq!(batched, replay);
    }
}

#[test]
fn every_schedule_of_four_deltas_matches_the_raw_prefix() {
    let alphabet = alphabet();
    let n = alphabet.len();
    let choices = [After::Keep, After::Commit, After::Fail];
    let mut cases = 0usize;
    let mut ops = [Op::Group; STEPS];
    let mut schedule = [After::Commit; STEPS];
    for code in 0..n.pow(STEPS as u32) {
        for (i, slot) in ops.iter_mut().enumerate() {
            *slot = alphabet[(code / n.pow(i as u32)) % n];
        }
        for plan in 0..3usize.pow(STEPS as u32 - 1) {
            for (i, slot) in schedule.iter_mut().take(STEPS - 1).enumerate() {
                *slot = choices[(plan / 3usize.pow(i as u32)) % 3];
            }
            schedule[STEPS - 1] = After::Commit;
            run(&ops, &schedule);
            cases += 1;
        }
    }
    assert_eq!(cases, n.pow(STEPS as u32) * 27);
}
