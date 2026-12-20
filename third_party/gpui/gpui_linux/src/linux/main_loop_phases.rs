use calloop::{EventIterator, EventSource, Poll, PostAction, Readiness, Token, TokenFactory};

pub(crate) struct MainLoopPhases;

impl EventSource for MainLoopPhases {
    type Event = ();
    type Metadata = ();
    type Ret = ();
    type Error = std::io::Error;

    const NEEDS_EXTRA_LIFECYCLE_EVENTS: bool = true;

    fn process_events<F>(&mut self, _: Readiness, _: Token, _: F) -> Result<PostAction, Self::Error>
    where
        F: FnMut((), &mut ()),
    {
        Ok(PostAction::Continue)
    }

    fn register(&mut self, _: &mut Poll, _: &mut TokenFactory) -> calloop::Result<()> {
        Ok(())
    }

    fn reregister(&mut self, _: &mut Poll, _: &mut TokenFactory) -> calloop::Result<()> {
        Ok(())
    }

    fn unregister(&mut self, _: &mut Poll) -> calloop::Result<()> {
        Ok(())
    }

    fn before_sleep(&mut self) -> calloop::Result<Option<(Readiness, Token)>> {
        gpui::main_loop::main_loop_waiting();
        Ok(None)
    }

    fn before_handle_events(&mut self, _: EventIterator<'_>) {
        gpui::main_loop::main_loop_woke();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Duration;

    use calloop::EventLoop;
    use gpui::main_loop::{MainLoopObserver, observe_main_loop};

    use super::*;

    static WOKE: AtomicU32 = AtomicU32::new(0);
    static WAITING: AtomicU32 = AtomicU32::new(0);

    #[test]
    fn each_dispatch_reports_waiting_before_the_poll_and_woke_after_it() {
        observe_main_loop(MainLoopObserver {
            woke: || {
                assert_eq!(
                    WAITING.load(Ordering::SeqCst),
                    WOKE.load(Ordering::SeqCst) + 1
                );
                WOKE.fetch_add(1, Ordering::SeqCst);
            },
            waiting: || {
                assert_eq!(WAITING.load(Ordering::SeqCst), WOKE.load(Ordering::SeqCst));
                WAITING.fetch_add(1, Ordering::SeqCst);
            },
        });
        let mut event_loop = EventLoop::<()>::try_new().expect("event loop");
        event_loop
            .handle()
            .insert_source(MainLoopPhases, |_, _, _| {})
            .expect("main loop phases");
        for _ in 0..3 {
            event_loop
                .dispatch(Some(Duration::ZERO), &mut ())
                .expect("dispatch");
        }
        assert_eq!(WAITING.load(Ordering::SeqCst), 3);
        assert_eq!(WOKE.load(Ordering::SeqCst), 3);
    }
}
