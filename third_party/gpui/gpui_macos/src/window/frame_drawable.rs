//! Drawables for frames drawn outside a display link's update.
//!
//! `nextDrawable` blocks while every drawable is in flight, so it runs with
//! the window's lock released: AppKit hit testing and other callbacks only try
//! the lock and would otherwise fail for as long as it blocks.

use super::{MacWindowState, renderer::Renderer};
use dispatch2::{DispatchQoS, DispatchQueue, GlobalQueueIdentifier};
use gpui_apple::display_link::is_bound_to_retiring_link;
use objc2::{Message, rc::Retained};
use objc2_quartz_core::CAMetalLayer;
use parking_lot::{Condvar, Mutex};
use std::{cell::Cell, panic::AssertUnwindSafe, sync::Arc, time::Instant};

pub(super) use gpui_apple::drawable::Drawable;

/// What a frame drawn outside a display link's update draws into.
pub(super) enum FrameDrawable {
    /// A display link supplies the drawable, or the renderer has no layer.
    Supplied,
    /// A drawable taken from the layer with the lock released.
    Acquired(Drawable),
    /// The layer had no drawable to give.
    Unavailable,
}

/// Runs `prepare` with `state` locked and then `acquire` with it unlocked.
/// Returns `None` when `prepare` does.
fn with_unlocked<S, L, R>(
    state: &Mutex<S>,
    prepare: impl FnOnce(&mut S) -> Option<L>,
    acquire: impl FnOnce(L) -> Option<R>,
) -> Option<R> {
    let prepared = prepare(&mut state.lock())?;
    acquire(prepared)
}

use super::drawable_budget::{Slot, frame_drawable_wait, main_drawable_wait};
#[cfg(test)]
use std::time::Duration;

struct LayerRequest(Retained<CAMetalLayer>);
pub(super) struct Acquired(Option<Drawable>);

unsafe impl Send for LayerRequest {}
unsafe impl Send for Acquired {}

impl LayerRequest {
    fn acquire(self) -> Acquired {
        objc2::rc::autoreleasepool(|_| Acquired(gpui_apple::drawable::next_drawable(&self.0)))
    }
}

type Mailbox<T> = Arc<(Mutex<Slot<Option<T>>>, Condvar)>;

pub(super) struct Acquisition<T = Acquired> {
    mailbox: Mailbox<T>,
    started: Cell<bool>,
    prefetched: Cell<Option<(Retained<CAMetalLayer>, Request<T>)>>,
}

impl<T> Default for Acquisition<T> {
    fn default() -> Self {
        Self {
            mailbox: Default::default(),
            started: Cell::new(false),
            prefetched: Cell::new(None),
        }
    }
}

pub(super) struct Request<T = Acquired>(Option<Mailbox<T>>);

impl<T> Drop for Request<T> {
    fn drop(&mut self) {
        if let Some(mailbox) = self.0.take() {
            let unused = mailbox.0.lock().finish();
            drop(unused);
        }
    }
}

impl<T> Request<T> {
    fn receive(mut self, deadline: Instant) -> Option<T> {
        let mailbox = self.0.take().unwrap();
        let mut slot = mailbox.0.lock();
        while matches!(*slot, Slot::Pending) && Instant::now() < deadline {
            mailbox.1.wait_until(&mut slot, deadline);
        }
        slot.finish().flatten()
    }
}

impl Request {
    pub(super) fn drawable(self, deadline: Instant) -> Option<Drawable> {
        self.receive(deadline)?.0
    }
}

impl<T: Send + 'static> Acquisition<T> {
    pub(super) fn is_pending(&self) -> bool {
        matches!(*self.mailbox.0.lock(), Slot::Pending | Slot::Abandoned)
    }

    fn start(&self, acquire: impl FnOnce() -> T + Send + 'static) -> Option<Request<T>> {
        if !self.mailbox.0.lock().start() {
            return None;
        }
        let mailbox = self.mailbox.clone();
        let request = Request(Some(mailbox.clone()));
        let queue = DispatchQueue::global_queue(GlobalQueueIdentifier::QualityOfService(
            DispatchQoS::UserInteractive,
        ));
        queue.exec_async(move || {
            let result = std::panic::catch_unwind(AssertUnwindSafe(acquire)).ok();
            let unused = mailbox.0.lock().complete(result);
            mailbox.1.notify_one();
            drop(unused);
        });
        Some(request)
    }

    #[cfg(test)]
    fn run(&self, wait: Duration, acquire: impl FnOnce() -> T + Send + 'static) -> Option<T> {
        self.start(acquire)?.receive(Instant::now() + wait)
    }
}

impl Acquisition {
    pub(super) fn cancel_prefetch(&self) {
        self.prefetched.take();
    }

    pub(super) fn prefetch(&self, layer: &CAMetalLayer) {
        if let Some(request) = self.request(layer) {
            self.prefetched.set(Some((layer.retain(), request)));
        }
    }

    pub(super) fn frame_request(&self, layer: &CAMetalLayer, poll: bool) -> Option<Request> {
        let request = self.request(layer)?;
        if poll && self.is_pending() {
            self.prefetched.set(Some((layer.retain(), request)));
            return None;
        }
        Some(request)
    }

    pub(super) fn request(&self, layer: &CAMetalLayer) -> Option<Request> {
        if let Some((source, request)) = self.prefetched.take()
            && std::ptr::eq(&*source, layer)
        {
            return Some(request);
        }
        let layer = LayerRequest(layer.retain());
        self.start(move || layer.acquire())
    }

    #[cfg(test)]
    pub(super) fn acquire(
        &self,
        layer: Retained<CAMetalLayer>,
        wait: Duration,
    ) -> Option<Drawable> {
        self.request(&layer)?.drawable(Instant::now() + wait)
    }
}

pub(super) fn prefetch(state: &MacWindowState, groups: &[gpui::CompositedGroup]) {
    if state.drawable_parking.is_parked() {
        state.drawable_acquisition.cancel_prefetch();
        state.composited_groups.cancel_prefetch();
        return;
    }
    if state.native_window().inLiveResize()
        && !state.renderer.is_display_link_attached()
        && state.deferred_presents.len() < MAX_DEFERRED_DRAWABLES
        && let Some(layer) = state.renderer.layer()
        && !is_bound_to_retiring_link(layer)
    {
        state.drawable_acquisition.prefetch(layer);
    } else {
        state.drawable_acquisition.cancel_prefetch();
    }
    if !groups.is_empty()
        && !state.renderer.records_frames()
        && let Some(main) = state.renderer.layer()
    {
        state.composited_groups.prefetch(groups, main);
    } else {
        state.composited_groups.cancel_prefetch();
    }
}

pub(super) fn immediate(
    window_state: &Mutex<MacWindowState>,
    prepare: impl FnOnce(&mut MacWindowState) -> bool,
) -> Option<Drawable> {
    let (drawable, resize) = with_unlocked(
        window_state,
        |state| {
            state.request_frame_callback.as_ref()?;
            if !prepare(state) || state.deferred_presents.len() >= MAX_DEFERRED_DRAWABLES {
                return None;
            }
            let layer = state.renderer.layer()?;
            if is_bound_to_retiring_link(layer) {
                return None;
            }
            let acquisition = &state.drawable_acquisition;
            let live = state.native_window().inLiveResize();
            if !live {
                acquisition.cancel_prefetch();
            }
            let now = Instant::now();
            acquisition.started.set(true);
            let deadline =
                now + main_drawable_wait(live, true, false, state.zoom_drawable_size.is_some());
            let request = acquisition.frame_request(layer, live);
            let resize =
                !live && state.pending_drawable_size.is_some() && state.commit_request.requested();
            state.composited_groups.set_deadline(
                now + frame_drawable_wait(live, true),
                false,
                live,
            );
            Some((request, deadline, resize))
        },
        |(request, deadline, resize)| Some((request.and_then(|r| r.drawable(deadline)), resize)),
    )?;
    if resize && drawable.is_none() {
        notify_deferred_resize(window_state);
    }
    drawable
}

fn notify_deferred_resize(window_state: &Mutex<MacWindowState>) {
    let mut state = window_state.lock();
    if state.in_frame_callback || state.in_commit_frame {
        return;
    }
    let Some(mut callback) = state.request_frame_callback.take() else {
        return;
    };
    state.in_frame_callback = true;
    drop(state);
    callback(gpui::RequestFrameOptions {
        signal_source: gpui::FrameRequestSource::NativeCallback,
        require_presentation: true,
        ..Default::default()
    });
    let mut state = window_state.lock();
    state.in_frame_callback = false;
    state.request_frame_callback = Some(callback);
}

const MAX_DEFERRED_DRAWABLES: usize = 3;

pub(super) fn next_drawable(window_state: &Mutex<MacWindowState>) -> FrameDrawable {
    let (request, deadline) = {
        let state = window_state.lock();
        let live = state.native_window().inLiveResize();
        let driver = state.request_frame_callback.is_some()
            || state.in_frame_callback
            || state.in_commit_frame;
        let now = Instant::now();
        let startup = !state.drawable_acquisition.started.replace(true);
        let wait = frame_drawable_wait(live, driver);
        let deadline =
            now + main_drawable_wait(live, driver, startup, state.zoom_drawable_size.is_some());
        let continuing_gesture = state.in_frame_callback
            && matches!(&state.frame_source, super::FrameSource::Metal(frames) if !frames.is_attached());
        state
            .composited_groups
            .set_deadline(now + wait, continuing_gesture, wait.is_zero());
        if state.renderer.is_display_link_attached() {
            state.drawable_acquisition.cancel_prefetch();
            return FrameDrawable::Supplied;
        }
        if continuing_gesture {
            return FrameDrawable::Unavailable;
        }
        if state.deferred_presents.len() >= MAX_DEFERRED_DRAWABLES
            || (state.in_frame_callback && !state.deferred_presents.is_empty())
        {
            state.drawable_acquisition.cancel_prefetch();
            return FrameDrawable::Unavailable;
        }
        let Some(layer) = state.renderer.layer() else {
            state.drawable_acquisition.cancel_prefetch();
            return FrameDrawable::Supplied;
        };
        if is_bound_to_retiring_link(layer) {
            state.drawable_acquisition.cancel_prefetch();
            return FrameDrawable::Unavailable;
        }
        (
            state
                .drawable_acquisition
                .frame_request(layer, wait.is_zero()),
            deadline,
        )
    };
    match request.and_then(|request| request.drawable(deadline)) {
        Some(drawable) => FrameDrawable::Acquired(drawable),
        None => FrameDrawable::Unavailable,
    }
}

/// Draws `scene` into `drawable` the way a display link's frame would, then
/// leaves the renderer detached again.
pub(super) fn draw_into(renderer: &mut Renderer, drawable: Drawable, scene: &gpui::Scene) -> bool {
    renderer.set_display_link_attached(true);
    renderer.set_frame_drawable(Some(drawable));
    let drew = renderer.draw(scene).is_some();
    renderer.set_frame_drawable(None);
    renderer.set_display_link_attached(false);
    drew
}

#[cfg(test)]
mod tests {
    use super::super::drawable_budget::FRAME_DRAWABLE_WAIT;
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn a_stalled_layer_returns_unavailable_while_the_worker_is_still_waiting() {
        use objc2::{
            class, msg_send,
            runtime::{AnyObject, ClassBuilder, Sel},
            sel,
        };

        static STALL: Mutex<()> = Mutex::new(());

        extern "C" fn stalled(_: &AnyObject, _: Sel) -> *mut AnyObject {
            let _release = STALL.try_lock_for(Duration::from_secs(2));
            std::ptr::null_mut()
        }

        let layer: Retained<CAMetalLayer> = unsafe {
            let mut class =
                ClassBuilder::new(c"GPUIStalledMetalLayer", class!(CAMetalLayer)).unwrap();
            class.add_method(
                sel!(nextDrawable),
                stalled as extern "C" fn(_, Sel) -> *mut AnyObject,
            );
            msg_send![class.register(), new]
        };
        let held = STALL.lock();
        let acquisition = Acquisition::default();
        let started = std::time::Instant::now();
        let frame = acquisition.acquire(layer, FRAME_DRAWABLE_WAIT);
        let elapsed = started.elapsed();
        assert!(frame.is_none());
        assert!(
            acquisition.is_pending(),
            "waited for the layer: {elapsed:?}"
        );
        assert!(elapsed >= FRAME_DRAWABLE_WAIT);
        eprintln!("stalled drawable returned in {elapsed:?}");
        drop(held);
    }

    #[test]
    fn live_resize_only_polls_and_all_other_waits_fit_the_frame_budget() {
        assert_eq!(frame_drawable_wait(true, true), Duration::ZERO);
        for resize in [false, true] {
            for driver in [false, true] {
                assert!(frame_drawable_wait(resize, driver) <= Duration::from_micros(1500));
            }
        }
    }

    #[test]
    fn live_resize_polls_one_ticket_until_the_worker_returns() {
        let layer = CAMetalLayer::new();
        let acquisition = Acquisition::default();
        let mailbox = &acquisition.mailbox;
        assert!(mailbox.0.lock().start());
        acquisition
            .prefetched
            .set(Some((layer.clone(), Request(Some(mailbox.clone())))));
        for _ in 0..8 {
            acquisition.prefetch(&layer);
            assert!(acquisition.frame_request(&layer, true).is_none());
            assert!(matches!(*mailbox.0.lock(), Slot::Pending));
        }
        assert!(mailbox.0.lock().complete(Some(Acquired(None))).is_none());
        let request = acquisition.frame_request(&layer, true).unwrap();
        assert!(request.receive(Instant::now()).is_some());
        assert!(matches!(*mailbox.0.lock(), Slot::Idle));
    }

    #[test]
    fn motion_prefetch_survives_replanning_only_for_the_same_layer() {
        let layer = CAMetalLayer::new();
        let replacement = CAMetalLayer::new();
        for same in [true, false] {
            let acquisition = Acquisition::default();
            let mailbox = &acquisition.mailbox;
            assert!(mailbox.0.lock().start());
            acquisition
                .prefetched
                .set(Some((layer.clone(), Request(Some(mailbox.clone())))));
            acquisition.prefetch(if same { &layer } else { &replacement });
            let discarded = mailbox.0.lock().complete(Some(Acquired(None)));
            assert_eq!(discarded.is_none(), same);
            let prefetched = acquisition.prefetched.take();
            assert_eq!(prefetched.is_some(), same);
            if let Some((_, request)) = prefetched {
                assert!(request.receive(Instant::now()).is_some());
            }
            assert!(matches!(*mailbox.0.lock(), Slot::Idle));
        }
    }

    #[test]
    fn a_stalled_first_request_cannot_prevent_a_sibling_from_finishing() {
        let first = Acquisition::default();
        let sibling = Acquisition::default();
        let (release, gate) = mpsc::channel();
        let waiting = first
            .start(move || {
                gate.recv().unwrap();
                1
            })
            .unwrap();
        let ready = sibling.start(|| 2).unwrap();
        assert_eq!(
            ready.receive(Instant::now() + Duration::from_secs(5)),
            Some(2)
        );
        assert_eq!(waiting.receive(Instant::now()), None);
        release_worker(&first, release);
        assert_eq!(first.run(Duration::from_secs(5), || 3), Some(3));
    }

    #[test]
    fn acquisition_never_runs_on_the_calling_thread() {
        let caller = std::thread::current().id();
        let (sender, receiver) = mpsc::channel();
        Acquisition::default().run(Duration::ZERO, move || {
            sender.send(std::thread::current().id()).unwrap();
        });
        assert_ne!(receiver.recv().unwrap(), caller);
    }

    fn pending_acquisition(acquisition: &Acquisition<i32>) -> mpsc::Sender<()> {
        let (release, wait) = mpsc::channel();
        let result = acquisition.run(Duration::ZERO, move || {
            wait.recv().unwrap();
            1
        });
        assert!(result.is_none());
        release
    }

    fn release_worker(acquisition: &Acquisition<i32>, release: mpsc::Sender<()>) {
        release.send(()).unwrap();
        let mut slot = acquisition.mailbox.0.lock();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !matches!(*slot, Slot::Idle) {
            assert!(
                !acquisition
                    .mailbox
                    .1
                    .wait_until(&mut slot, deadline)
                    .timed_out()
            );
        }
    }

    #[test]
    fn a_missed_deadline_does_not_queue_more_acquisitions_or_reuse_a_late_drawable() {
        let acquisition = Acquisition::default();
        let release = pending_acquisition(&acquisition);
        assert!(acquisition.run(Duration::from_secs(5), || 1).is_none());
        release_worker(&acquisition, release);
        assert_eq!(acquisition.run(Duration::from_secs(5), || 2), Some(2));
    }

    #[test]
    fn a_sixth_draw_blocked_past_the_retry_budget_presents_once_when_free() {
        use super::super::{PRESENT_RETRIES, commit_request::CommitRequest};

        let mut commit = CommitRequest::default();
        let acquisition = Acquisition::default();
        let draw = |frame| acquisition.run(Duration::from_secs(5), move || frame);
        for frame in 1..=5 {
            assert!(commit.request());
            assert!(commit.take_for_layer(acquisition.is_pending()));
            assert_eq!(draw(frame), Some(frame));
        }
        assert!(commit.request());
        assert!(commit.take_for_layer(acquisition.is_pending()));
        let release = pending_acquisition(&acquisition);
        commit.retry_after_acquisition(acquisition.is_pending(), 0);
        for _ in 0..PRESENT_RETRIES + 3 {
            assert!(!commit.take_for_layer(acquisition.is_pending()));
        }
        release_worker(&acquisition, release);
        assert!(commit.take_for_layer(acquisition.is_pending()));
        assert_eq!(draw(6), Some(6));
        assert!(!commit.take_for_layer(false));
        commit.retry_after_acquisition(true, PRESENT_RETRIES);
        commit.retry_after_acquisition(false, 0);
        assert!(!commit.requested());
    }

    #[test]
    fn an_idle_display_link_presents_after_a_restore_outlasts_all_retries() {
        use super::super::{PRESENT_RETRIES, commit_request::CommitRequest};

        let acquisition = Acquisition::default();
        let release = pending_acquisition(&acquisition);

        let mut commit = CommitRequest::default();
        commit.require_next_frame();
        let mut needs_present = false;
        let mut failures = 0;
        let mut tick = || {
            let pending = acquisition.is_pending();
            if !commit.take_for_layer(pending) && !needs_present {
                return false;
            }
            if pending {
                failures += 1;
            }
            needs_present = pending && failures <= PRESENT_RETRIES;
            !pending
        };
        for _ in 0..PRESENT_RETRIES + 3 {
            assert!(!tick());
        }
        release_worker(&acquisition, release);
        assert!(tick(), "the first free tick must present without new input");
        assert!(!tick(), "the restore is satisfied once");
        assert_eq!(failures, 0);
    }

    #[test]
    fn a_layer_that_raises_in_next_drawable_leaves_the_acquisition_free() {
        use objc2::AnyThread;
        use objc2_quartz_core::CAMetalDisplayLink;

        if !gpui_apple::display_link::MetalFrameSource::is_available() {
            return;
        }
        let Some(device) = objc2_metal::MTLCreateSystemDefaultDevice() else {
            return;
        };
        let layer = CAMetalLayer::new();
        layer.setDevice(Some(&device));
        layer.setDrawableSize(objc2_core_foundation::CGSize::new(16.0, 16.0));
        let link = CAMetalDisplayLink::initWithMetalLayer(CAMetalDisplayLink::alloc(), &layer);
        let acquisition = Acquisition::default();
        let request = LayerRequest(layer.retain());
        let raised = acquisition.run(Duration::from_secs(5), move || request.acquire());
        assert!(
            matches!(raised, Some(Acquired(None))),
            "the worker must finish and return no drawable instead of timing out"
        );
        assert!(!acquisition.is_pending());
        link.invalidate();
        assert!(
            acquisition
                .acquire(layer.retain(), Duration::from_secs(5))
                .is_some()
        );
    }

    #[test]
    fn a_panicking_acquisition_returns_nothing_and_frees_the_next_one() {
        let acquisition = Acquisition::default();
        let panicked = acquisition.run(Duration::from_secs(5), || -> i32 {
            panic!("the acquisition failed");
        });
        assert_eq!(panicked, None);
        assert!(!acquisition.is_pending());
        assert_eq!(acquisition.run(Duration::from_secs(5), || 2), Some(2));
    }

    #[test]
    fn the_drawable_is_acquired_with_the_lock_released() {
        let state = Mutex::new(1);
        let acquired = with_unlocked(
            &state,
            |value| {
                *value += 1;
                Some(*value)
            },
            |prepared| {
                assert!(
                    state.try_lock().is_some(),
                    "acquiring must not hold the lock"
                );
                Some(prepared * 10)
            },
        );
        assert_eq!(acquired, Some(20));
    }

    #[test]
    fn nothing_is_acquired_when_preparation_declines() {
        let state = Mutex::new(());
        let acquired: Option<()> = with_unlocked(&state, |_| None::<()>, |_| unreachable!());
        assert_eq!(acquired, None);
    }
}
