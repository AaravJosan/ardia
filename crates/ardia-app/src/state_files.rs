use std::collections::HashSet;
use std::path::{Path, PathBuf};

use ardia_fs::durable::{self, Recovered, Source, Validate};
use parking_lot::Mutex;

pub const RESTORED_FROM_BACKUP: &str = "state_file_restored_from_backup";

static COUNTED: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

pub fn string_map(bytes: &[u8]) -> bool {
    serde_json::from_slice::<std::collections::BTreeMap<String, String>>(bytes).is_ok()
}

pub fn json_object(bytes: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(bytes).is_ok_and(|doc| doc.is_object())
}

fn note_restored(path: &Path) -> bool {
    COUNTED
        .lock()
        .get_or_insert_with(HashSet::new)
        .insert(path.to_path_buf())
}

pub fn read_recovering(path: &Path, max_bytes: u64, valid: Validate) -> std::io::Result<Recovered> {
    let recovered = durable::read_recovering(path, max_bytes, valid)?;
    if recovered.from == Source::Backup {
        log::warn!(
            "[state] {} was unreadable; restored the last good copy",
            path.file_name()
                .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
        );
        if note_restored(path) {
            ardia_telemetry::counts::count(RESTORED_FROM_BACKUP);
        }
    }
    Ok(recovered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_truncated_file_restores_its_last_good_copy_and_counts_it_once() {
        let dir = tempfile::tempdir().expect("dir");
        let path = dir.path().join("doc.json");
        let options = durable::Options::keeping_backup(json_object);
        durable::replace(&path, br#"{"a": 1}"#, options).expect("first");
        durable::replace(&path, br#"{"a": 2}"#, options).expect("second");
        std::fs::write(&path, br#"{"a": "#).expect("truncate");
        let _telemetry = ardia_telemetry::test_client::start_isolated(true);
        let first = read_recovering(&path, 1024, json_object).expect("read");
        let second = read_recovering(&path, 1024, json_object).expect("read");
        assert_eq!(first.bytes.as_deref(), Some(&br#"{"a": 1}"#[..]));
        assert_eq!(first.from, Source::Backup);
        assert_eq!(second.from, Source::Backup);
        let counts = ardia_telemetry::counts::take(crate::counted::current_period().as_ref());
        assert_eq!(
            counts
                .get(RESTORED_FROM_BACKUP)
                .and_then(serde_json::Value::as_u64),
            Some(1)
        );
    }
}
