use std::path::Path;

use ardia_fs::durable::{self, Options, Recovered, Source, Validate};

pub const RESTORED_FROM_BACKUP: &str = "state_file_restored_from_backup";

pub fn string_map(bytes: &[u8]) -> bool {
    serde_json::from_slice::<std::collections::BTreeMap<String, String>>(bytes).is_ok()
}

pub fn json_object(bytes: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(bytes).is_ok_and(|doc| doc.is_object())
}

pub fn read_recovering(path: &Path, max_bytes: u64, valid: Validate) -> std::io::Result<Recovered> {
    let recovered = durable::read_recovering(path, max_bytes, valid)?;
    if recovered.from == Source::Backup
        && let Some(bytes) = recovered.bytes.as_deref()
    {
        let name = path
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        log::warn!("[state] {name} was unreadable; restored the last good copy");
        ardia_telemetry::counts::count(RESTORED_FROM_BACKUP);
        if durable::is_pending(path) {
            return Ok(recovered);
        }
        if let Err(problem) = durable::replace(path, bytes, Options::PLAIN.private()) {
            log::warn!("[state] couldn't put the last good copy of {name} back: {problem}");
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
        assert_eq!(second.from, Source::Primary, "the good copy was put back");
        assert_eq!(second.bytes, first.bytes);
        let counts = ardia_telemetry::counts::take(crate::counted::current_period().as_ref());
        assert_eq!(
            counts
                .get(RESTORED_FROM_BACKUP)
                .and_then(serde_json::Value::as_u64),
            Some(1)
        );
    }
}
