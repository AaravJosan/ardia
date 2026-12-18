use std::sync::{Arc, Weak, mpsc};
use std::time::Duration;

use serde_json::{Map, Value};

use super::{CaptureOptions, Client, Consent, Msg};

#[derive(Default)]
pub(super) struct History {
    generation: u64,
    last_identity_reset: u64,
    clearing: usize,
}

struct Reset<'a>(&'a Client);

impl Drop for Reset<'_> {
    fn drop(&mut self) {
        self.0.history.write().clearing -= 1;
    }
}

impl Client {
    pub fn clear_local(&self) {
        drop(self.clearing_local(false));
    }

    pub(crate) fn clearing_local(&self, reset_identity: bool) -> impl Drop + '_ {
        {
            let mut history = self.history.write();
            history.generation += 1;
            if reset_identity {
                history.last_identity_reset = history.generation;
            }
            history.clearing += 1;
        }
        let reset = Reset(self);
        let (ack, done) = mpsc::sync_channel(1);
        if self.tx.send(Msg::ClearLocal(ack)).is_ok() {
            let _ = done.recv_timeout(Duration::from_secs(2));
        }
        reset
    }
}

pub struct DeferredCapture {
    client: Weak<Client>,
    generation: u64,
    consent: Option<Consent>,
}

impl DeferredCapture {
    pub fn try_current() -> Option<Self> {
        crate::scope::here(|scope| {
            let current = scope.client.try_read()?;
            let client = current.as_ref()?;
            let history = client.history.try_read()?;
            if history.clearing != 0 {
                return None;
            }
            Some(Self {
                client: Arc::downgrade(client),
                generation: history.generation,
                consent: crate::consent::try_consent_now(),
            })
        })
    }

    pub fn capture(self, event: &'static str, props: &Map<String, Value>, at: i64) {
        let Some(client) = self.client.upgrade() else {
            return;
        };
        let history = client.history.read();
        if self.generation < history.last_identity_reset {
            return;
        }
        client.scope.run(|| {
            client.capture_event(
                event,
                props,
                self.consent.as_ref(),
                CaptureOptions {
                    at: Some(at),
                    ..Default::default()
                },
                self.generation == history.generation,
            );
        });
    }
}
