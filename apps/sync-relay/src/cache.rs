use ed25519_dalek::VerifyingKey;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::time::{Duration, Instant};

const DEFAULT_MAX_ENTRIES: usize = 50_000;
const DEFAULT_TTL: Duration = Duration::from_secs(300);

struct CachedKey {
    key: VerifyingKey,
    expires_at: Instant,
}

pub struct PubKeyCache {
    entries: RwLock<HashMap<(String, String), CachedKey>>,
    max_entries: usize,
    ttl: Duration,
}

impl Default for PubKeyCache {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_ENTRIES, DEFAULT_TTL)
    }
}

impl PubKeyCache {
    pub fn new(max_entries: usize, ttl: Duration) -> Self {
        PubKeyCache {
            entries: RwLock::new(HashMap::new()),
            max_entries: max_entries.max(16),
            ttl,
        }
    }

    pub fn get(&self, chain_tag: &str, device_id: &str) -> Option<VerifyingKey> {
        let now = Instant::now();
        let guard = self.entries.read();
        let entry = guard.get(&(chain_tag.to_owned(), device_id.to_owned()))?;
        if entry.expires_at > now {
            Some(entry.key)
        } else {
            None
        }
    }

    pub fn insert(&self, chain_tag: &str, device_id: &str, key: VerifyingKey) {
        let now = Instant::now();
        let mut guard = self.entries.write();
        if guard.len() >= self.max_entries {
            guard.retain(|_, v| v.expires_at > now);
            if guard.len() >= self.max_entries {
                guard.clear();
            }
        }
        guard.insert(
            (chain_tag.to_owned(), device_id.to_owned()),
            CachedKey {
                key,
                expires_at: now + self.ttl,
            },
        );
    }

    pub fn evict(&self, chain_tag: &str, device_id: &str) {
        self.entries
            .write()
            .remove(&(chain_tag.to_owned(), device_id.to_owned()));
    }

    pub fn evict_chain(&self, chain_tag: &str) {
        self.entries.write().retain(|(c, _), _| c != chain_tag);
    }

    pub fn len(&self) -> usize {
        self.entries.read().len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.read().is_empty()
    }
}
