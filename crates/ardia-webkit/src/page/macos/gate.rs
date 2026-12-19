use super::*;

pub(super) fn queue_step(tab: TabId, web: &Retained<WKWebView>, ticket: u64, step: Step) {
    let target = Weak::from_retained(web);
    begin_step(
        ticket,
        step,
        move || target.load().map(|web| OpeningPage { tab, web }),
        |run| crate::content_rules::when_ready(1.0, run),
        note_step,
    );
}

fn delegate_ticket(delegate: &PageDelegate) -> Option<(TabId, Retained<WKWebView>, u64)> {
    let tab = delegate.ivars().tab.borrow().clone();
    let armed = tab
        .zip(delegate.web())
        .map(|(tab, web)| (tab, web, delegate.ivars().first_load.arm()));
    if armed.is_none() {
        ardia_telemetry::counts::count("webkit_navigations_dropped_after_close");
    }
    armed
}

pub(super) fn queue_delegate_load(delegate: &PageDelegate, url: String) {
    if let Some((tab, web, ticket)) = delegate_ticket(delegate) {
        queue_navigation(tab, &web, ticket, url);
    }
}

pub(super) fn queue_delegate_step(delegate: &PageDelegate, step: Step) {
    if let Some((tab, web, ticket)) = delegate_ticket(delegate) {
        queue_step(tab, &web, ticket, step);
    }
}

impl StepTarget for OpeningPage {
    fn step(&self, step: Step) {
        let Some(delegate) = with_page(&self.tab, |page| page.delegate.clone()) else {
            return;
        };
        unsafe {
            match step {
                Step::Back => {
                    self.web.goBack();
                }
                Step::Forward => {
                    self.web.goForward();
                }
                Step::Reload { from_origin } => match take_error_reload(&delegate) {
                    Some(url) => start_loading(&self.web, &url),
                    None if from_origin => {
                        self.web.reloadFromOrigin();
                    }
                    None => {
                        self.web.reload();
                    }
                },
                Step::LeaveError if self.web.canGoBack() => {
                    self.web.goBack();
                }
                Step::LeaveError => {
                    leave_error(&delegate);
                    start_loading(&self.web, "about:blank");
                }
                Step::ProceedThroughError => {
                    if let Some(url) = take_proceed(&delegate) {
                        start_loading(&self.web, &url);
                    }
                }
            }
        }
    }
}

fn note_step(outcome: FirstLoadOutcome) {
    match outcome {
        FirstLoadOutcome::Closed => {
            ardia_telemetry::counts::count("webkit_history_steps_dropped_after_close");
        }
        FirstLoadOutcome::Superseded => {
            ardia_telemetry::counts::count("webkit_history_steps_superseded_while_waiting");
        }
        FirstLoadOutcome::Restored
        | FirstLoadOutcome::RestoreFellBack
        | FirstLoadOutcome::HistoryCleared
        | FirstLoadOutcome::Loaded => {}
    }
}
