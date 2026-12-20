use futures::channel::oneshot;

pub(crate) struct ReleaseLookup<T> {
    pending: Option<oneshot::Sender<Option<T>>>,
    left: bool,
}

impl<T> Default for ReleaseLookup<T> {
    fn default() -> Self {
        Self {
            pending: None,
            left: false,
        }
    }
}

impl<T> ReleaseLookup<T> {
    pub(crate) fn arm(&mut self) -> oneshot::Receiver<Option<T>> {
        let (send, receive) = oneshot::channel();
        self.pending = Some(send);
        self.left = false;
        receive
    }

    pub(crate) fn waiting(&self) -> bool {
        self.pending.is_some()
    }

    pub(crate) fn entered(&mut self, target: Option<T>) {
        self.settle(target);
    }

    pub(crate) fn left(&mut self) {
        if self.pending.is_some() {
            self.left = true;
        }
    }

    pub(crate) fn pointer_frame(&mut self) {
        if self.left {
            self.settle(None);
        }
    }

    pub(crate) fn stayed_on_source(&mut self) {
        if !self.left {
            self.pending = None;
        }
    }

    fn settle(&mut self, target: Option<T>) {
        self.left = false;
        if let Some(send) = self.pending.take() {
            let _ = send.send(target);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ReleaseLookup;
    use futures::channel::oneshot;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Event {
        Arm,
        Enter(Option<u8>),
        Leave,
        Frame,
        Stayed,
    }

    const ALPHABET: [Event; 7] = [
        Event::Arm,
        Event::Enter(Some(1)),
        Event::Enter(Some(2)),
        Event::Enter(None),
        Event::Leave,
        Event::Frame,
        Event::Stayed,
    ];

    #[derive(Debug, PartialEq, Eq)]
    enum Outcome {
        Pending,
        Dropped,
        Landed(Option<u8>),
    }

    fn apply(lookup: &mut ReleaseLookup<u8>, event: Event) {
        match event {
            Event::Arm => unreachable!(),
            Event::Enter(target) => {
                if lookup.waiting() {
                    lookup.entered(target);
                }
            }
            Event::Leave => lookup.left(),
            Event::Frame => lookup.pointer_frame(),
            Event::Stayed => lookup.stayed_on_source(),
        }
    }

    fn outcome(receiver: &mut oneshot::Receiver<Option<u8>>) -> Outcome {
        match receiver.try_recv() {
            Ok(None) => Outcome::Pending,
            Ok(Some(target)) => Outcome::Landed(target),
            Err(oneshot::Canceled) => Outcome::Dropped,
        }
    }

    fn expected(after_arm: &[Event], rearmed: bool) -> Outcome {
        let mut left = false;
        for event in after_arm {
            match *event {
                Event::Arm => return Outcome::Dropped,
                Event::Enter(target) => return Outcome::Landed(target),
                Event::Leave => left = true,
                Event::Frame if left => return Outcome::Landed(None),
                Event::Stayed if !left => return Outcome::Dropped,
                _ => {}
            }
        }
        if rearmed {
            Outcome::Dropped
        } else {
            Outcome::Pending
        }
    }

    fn run(events: &[Event]) {
        let mut lookup = ReleaseLookup::default();
        let mut armed = Vec::new();
        for (at, event) in events.iter().enumerate() {
            if *event == Event::Arm {
                armed.push((at, lookup.arm()));
            } else {
                apply(&mut lookup, *event);
            }
        }
        let last_arm = armed.last().map(|(at, _)| *at);
        for (at, receiver) in &mut armed {
            let rearmed = Some(*at) != last_arm;
            let tail = &events[*at + 1..];
            let want = expected(tail, rearmed);
            assert_eq!(
                outcome(receiver),
                want,
                "events {events:?}, lookup armed at {at}"
            );
        }
    }

    fn every_sequence(length: usize, prefix: &mut Vec<Event>, check: &mut impl FnMut(&[Event])) {
        check(prefix);
        if prefix.len() == length {
            return;
        }
        for event in ALPHABET {
            prefix.push(event);
            every_sequence(length, prefix, check);
            prefix.pop();
        }
    }

    #[test]
    fn every_pointer_order_after_a_release_lands_once_on_the_first_focus_evidence() {
        let mut walked = 0usize;
        every_sequence(7, &mut Vec::new(), &mut |events| {
            walked += 1;
            run(events);
        });
        assert_eq!(walked, (0..=7).map(|n| 7usize.pow(n)).sum::<usize>());
    }

    #[test]
    fn a_release_whose_destination_enter_follows_the_batch_lands_in_that_window() {
        let mut lookup = ReleaseLookup::default();
        let mut receiver = lookup.arm();
        lookup.pointer_frame();
        lookup.pointer_frame();
        assert_eq!(outcome(&mut receiver), Outcome::Pending);
        lookup.left();
        lookup.entered(Some(2));
        lookup.pointer_frame();
        assert_eq!(outcome(&mut receiver), Outcome::Landed(Some(2)));
    }

    #[test]
    fn a_desktop_release_lands_nowhere_before_a_later_hover_can_redirect_it() {
        let mut lookup = ReleaseLookup::default();
        let mut receiver = lookup.arm();
        lookup.pointer_frame();
        lookup.left();
        lookup.pointer_frame();
        assert_eq!(outcome(&mut receiver), Outcome::Landed(None));
        assert!(!lookup.waiting());
    }

    #[test]
    fn a_new_drag_or_input_on_the_source_abandons_a_pending_release_without_tearing_off() {
        let mut lookup = ReleaseLookup::<u8>::default();
        let mut first = lookup.arm();
        let mut second = lookup.arm();
        assert_eq!(outcome(&mut first), Outcome::Dropped);
        lookup.stayed_on_source();
        assert_eq!(outcome(&mut second), Outcome::Dropped);
        assert!(!lookup.waiting());
    }
}
