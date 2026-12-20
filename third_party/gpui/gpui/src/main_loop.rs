#![allow(missing_docs)]

use std::cell::Cell;
use std::marker::PhantomData;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug)]
pub struct MainLoopObserver {
    pub woke: fn(),
    pub waiting: fn(),
}

static OBSERVER: OnceLock<MainLoopObserver> = OnceLock::new();

pub fn observe_main_loop(observer: MainLoopObserver) -> bool {
    OBSERVER.set(observer).is_ok()
}

pub fn main_loop_observed() -> bool {
    OBSERVER.get().is_some()
}

#[inline]
pub fn main_loop_woke() {
    if let Some(observer) = OBSERVER.get() {
        (observer.woke)();
    }
}

#[inline]
pub fn main_loop_waiting() {
    if let Some(observer) = OBSERVER.get() {
        (observer.waiting)();
    }
}

thread_local! {
    static HOSTED_DEPTH: Cell<u32> = const { Cell::new(0) };
}

#[must_use = "a hosted turn lasts until it is dropped"]
pub struct HostedTurn {
    on_this_thread: PhantomData<*const ()>,
}

pub fn hosted_turn() -> HostedTurn {
    let depth = HOSTED_DEPTH.get();
    HOSTED_DEPTH.set(depth.saturating_add(1));
    if depth == 0 {
        main_loop_woke();
    }
    HostedTurn {
        on_this_thread: PhantomData,
    }
}

impl Drop for HostedTurn {
    fn drop(&mut self) {
        let depth = HOSTED_DEPTH.get().saturating_sub(1);
        HOSTED_DEPTH.set(depth);
        if depth == 0 {
            main_loop_waiting();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    static WOKE: AtomicU32 = AtomicU32::new(0);
    static WAITING: AtomicU32 = AtomicU32::new(0);

    #[test]
    fn the_first_observer_hears_every_turn_and_a_nested_hosted_turn_counts_once() {
        main_loop_woke();
        main_loop_waiting();
        assert!(observe_main_loop(MainLoopObserver {
            woke: || {
                WOKE.fetch_add(1, Ordering::SeqCst);
            },
            waiting: || {
                WAITING.fetch_add(1, Ordering::SeqCst);
            },
        }));
        assert!(main_loop_observed());
        assert!(!observe_main_loop(MainLoopObserver {
            woke: || {},
            waiting: || {},
        }));
        main_loop_woke();
        main_loop_waiting();
        assert_eq!(WOKE.load(Ordering::SeqCst), 1);
        assert_eq!(WAITING.load(Ordering::SeqCst), 1);
        {
            let _outer = hosted_turn();
            assert_eq!(WOKE.load(Ordering::SeqCst), 2);
            {
                let _nested = hosted_turn();
            }
            assert_eq!(WAITING.load(Ordering::SeqCst), 1);
        }
        assert_eq!(WOKE.load(Ordering::SeqCst), 2);
        assert_eq!(WAITING.load(Ordering::SeqCst), 2);
    }
}
