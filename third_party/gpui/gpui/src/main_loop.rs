#![allow(missing_docs)]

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

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    static WOKE: AtomicU32 = AtomicU32::new(0);
    static WAITING: AtomicU32 = AtomicU32::new(0);

    #[test]
    fn the_first_observer_hears_every_turn_and_a_second_is_refused() {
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
        main_loop_woke();
        assert_eq!(WOKE.load(Ordering::SeqCst), 2);
        assert_eq!(WAITING.load(Ordering::SeqCst), 1);
    }
}
