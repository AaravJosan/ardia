use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use super::Options;
use super::plan::{Finished, Ledger};

pub(crate) const RETRY_AFTER: Duration = Duration::from_secs(1);

pub(crate) type WriteFn = fn(&Path, &[u8], Options) -> io::Result<()>;

struct Entry {
    ledger: Ledger,
    bytes: Arc<[u8]>,
    options: Options,
    retry_at: Option<Instant>,
}

#[derive(Default)]
struct Queue {
    entries: HashMap<PathBuf, Entry>,
    worker: bool,
    closed: bool,
}

struct Inner {
    queue: Mutex<Queue>,
    wake: Condvar,
    settled: Condvar,
    write: WriteFn,
}

pub(crate) struct Writer {
    inner: Arc<Inner>,
}

struct Job {
    path: PathBuf,
    ticket: u64,
    bytes: Arc<[u8]>,
    options: Options,
}

fn lock(inner: &Inner) -> MutexGuard<'_, Queue> {
    inner.queue.lock().unwrap_or_else(PoisonError::into_inner)
}

fn next_job(queue: &mut Queue, now: Instant) -> Option<Job> {
    queue.entries.iter_mut().find_map(|(path, entry)| {
        if entry.retry_at.is_some_and(|at| at > now) {
            return None;
        }
        let ticket = entry.ledger.take()?;
        Some(Job {
            path: path.clone(),
            ticket,
            bytes: Arc::clone(&entry.bytes),
            options: entry.options,
        })
    })
}

fn finish(queue: &mut Queue, job: &Job, ok: bool) {
    let Some(entry) = queue.entries.get_mut(&job.path) else {
        return;
    };
    if entry.ledger.finish(job.ticket, ok) == Finished::Retry {
        entry.retry_at = Some(Instant::now() + RETRY_AFTER);
    }
    if entry.ledger.settled() {
        queue.entries.remove(&job.path);
    }
}

fn run_job(inner: &Inner, job: &Job) -> bool {
    (inner.write)(&job.path, &job.bytes, job.options).is_ok()
}

fn work(inner: &Inner) {
    let mut queue = lock(inner);
    loop {
        if let Some(job) = next_job(&mut queue, Instant::now()) {
            drop(queue);
            let ok = run_job(inner, &job);
            queue = lock(inner);
            finish(&mut queue, &job, ok);
            inner.settled.notify_all();
            continue;
        }
        if queue.closed && queue.entries.is_empty() {
            queue.worker = false;
            return;
        }
        let earliest = queue
            .entries
            .values()
            .filter_map(|entry| entry.retry_at)
            .min();
        queue = match earliest {
            Some(at) => {
                let wait = at.saturating_duration_since(Instant::now());
                inner
                    .wake
                    .wait_timeout(queue, wait)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0
            }
            None => inner
                .wake
                .wait(queue)
                .unwrap_or_else(PoisonError::into_inner),
        };
    }
}

fn run_inline(inner: &Inner) {
    let mut queue = lock(inner);
    while let Some(job) = next_job(&mut queue, Instant::now()) {
        drop(queue);
        let ok = run_job(inner, &job);
        queue = lock(inner);
        finish(&mut queue, &job, ok);
    }
    inner.settled.notify_all();
}

impl Writer {
    pub(crate) fn new(write: WriteFn) -> Writer {
        Writer {
            inner: Arc::new(Inner {
                queue: Mutex::new(Queue::default()),
                wake: Condvar::new(),
                settled: Condvar::new(),
                write,
            }),
        }
    }

    pub(crate) fn submit(&self, path: PathBuf, bytes: Arc<[u8]>, options: Options) -> u64 {
        let mut queue = lock(&self.inner);
        let entry = queue.entries.entry(path).or_insert_with(|| Entry {
            ledger: Ledger::default(),
            bytes: Arc::clone(&bytes),
            options,
            retry_at: None,
        });
        let ticket = entry.ledger.submit();
        entry.bytes = bytes;
        entry.options = options;
        entry.retry_at = None;
        let spawned = queue.worker || {
            let worker = Arc::clone(&self.inner);
            let started = std::thread::Builder::new()
                .name("ardia-durable-save".into())
                .spawn(move || work(&worker))
                .is_ok();
            queue.worker = started;
            started
        };
        drop(queue);
        if spawned {
            self.inner.wake.notify_all();
        } else {
            run_inline(&self.inner);
        }
        ticket
    }

    pub(crate) fn is_pending(&self, path: &Path) -> bool {
        lock(&self.inner).entries.contains_key(path)
    }

    pub(crate) fn flush(&self, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        let mut queue = lock(&self.inner);
        for entry in queue.entries.values_mut() {
            entry.retry_at = None;
        }
        self.inner.wake.notify_all();
        while !queue.entries.is_empty() {
            let now = Instant::now();
            if now >= deadline {
                return false;
            }
            queue = self
                .inner
                .settled
                .wait_timeout(queue, deadline - now)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        true
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        lock(&self.inner).closed = true;
        self.inner.wake.notify_all();
    }
}

fn global() -> &'static Writer {
    static GLOBAL: OnceLock<Writer> = OnceLock::new();
    GLOBAL.get_or_init(|| Writer::new(super::replace))
}

pub fn save_later(path: PathBuf, bytes: Vec<u8>, options: Options) {
    global().submit(path, bytes.into(), options);
}

pub fn is_pending(path: &Path) -> bool {
    global().is_pending(path)
}

pub fn flush(timeout: Duration) -> bool {
    global().flush(timeout)
}
