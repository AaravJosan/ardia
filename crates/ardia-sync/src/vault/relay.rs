use std::path::PathBuf;
use std::sync::Arc;

use ardia_state::sync_engine::sync_core::SyncKeys;
use ardia_state::sync_engine::{Listing, TransportError};

use super::{PlainFolders, Vault};
use crate::relay::{HelloReply, RELAY_MAX_BLOB_BYTES, Relay, RelayError};
use crate::vault_parallel::hide_legacy_passwords;

pub(crate) const RELAY_PAYLOAD_BYTES: usize = RELAY_MAX_BLOB_BYTES - 4096;
pub(super) const RELAY_KEEPS_CHAINS: &str = "The sync relay has no way to delete a sync chain.";
pub(super) const RELAY_NAMES_ITS_FILES: &str = "Sync relay uploads choose their own file ids.";

pub(super) enum RelayLink {
    Ready(Arc<Relay>),
    KeyUnreadable,
}

impl Vault {
    pub(crate) fn relay(keys: Arc<SyncKeys>, relay: Option<Arc<Relay>>) -> Self {
        Self {
            folder: PathBuf::new(),
            keys,
            ubiquity: Arc::new(PlainFolders),
            sealed_limit: RELAY_MAX_BLOB_BYTES,
            drive: None,
            relay: Some(relay.map_or(RelayLink::KeyUnreadable, RelayLink::Ready)),
        }
    }

    pub(crate) fn is_relay(&self) -> bool {
        self.relay.is_some()
    }

    pub(super) fn relay_link(&self) -> Result<Option<&Arc<Relay>>, RelayError> {
        match &self.relay {
            None => Ok(None),
            Some(RelayLink::Ready(relay)) => Ok(Some(relay)),
            Some(RelayLink::KeyUnreadable) => Err(RelayError::Credentials),
        }
    }

    pub(crate) fn relay_hello(&self) -> Option<Result<HelloReply, RelayError>> {
        match self.relay_link() {
            Ok(None) => None,
            Ok(Some(relay)) => Some(relay.hello()),
            Err(problem) => Some(Err(problem)),
        }
    }

    pub(super) fn relay_chain_exists(&self) -> Option<Result<bool, RelayError>> {
        self.relay_hello().map(|hello| match hello {
            Ok(_) => Ok(true),
            Err(RelayError::ChainMissing) => Ok(false),
            Err(other) => Err(other),
        })
    }

    pub(super) fn read_relay_with<F>(
        &self,
        relay: &Relay,
        scope: &str,
        is_known: &F,
    ) -> Result<Listing, TransportError>
    where
        F: Fn(&str) -> bool,
    {
        let scope_tag = self.keys.scope_tag(scope);
        let crate::relay::PullResult { fetched, present } = relay
            .pull_scope_with(&scope_tag, is_known)
            .map_err(TransportError::from)?;
        let mut listing = Listing {
            present,
            ..Listing::default()
        };
        for (id, sealed) in fetched {
            if let Ok(payload) = self.keys.open(&sealed, &scope_tag, &id)
                && let Some(payload) = hide_legacy_passwords(&payload, &self.keys)
            {
                listing.files.push((id, payload));
            } else {
                listing.damaged.push((id, 0));
            }
        }
        Ok(listing)
    }
}
