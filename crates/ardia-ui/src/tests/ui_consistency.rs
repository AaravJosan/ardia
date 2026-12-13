use std::path::{Path, PathBuf};

fn walk_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "tests") {
                continue;
            }
            walk_rs(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn literal_rounded_violations(source: &str) -> Vec<(usize, String)> {
    let mut hits = Vec::new();
    for (idx, line) in source.lines().enumerate() {
        let mut rest = line;
        while let Some(pos) = rest.find(".rounded(px(") {
            let after = &rest[pos + ".rounded(px(".len()..];
            if let Some(end) = after.find(')') {
                let arg = after[..end].trim();
                let numeric = arg.trim_end_matches("f32").trim_end_matches('.');
                if !numeric.is_empty()
                    && numeric.chars().all(|c| c.is_ascii_digit() || c == '.')
                    && let Ok(val) = numeric.parse::<f32>()
                    && val >= 4.0
                {
                    hits.push((idx + 1, line.trim().to_owned()));
                    break;
                }
            }
            rest = after;
        }
    }
    hits
}

fn uk_colour_copy_violations(rel: &str, source: &str) -> Vec<(usize, String)> {
    if rel == "settings/keyword_phrases.rs" {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for (idx, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed == "#[cfg(test)]" {
            break;
        }
        if trimmed.starts_with(".keys(") {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        let has_uk = lower.contains("\"colour")
            || lower.contains(" colour\"")
            || lower.contains(" colours\"")
            || lower.contains(" colour ")
            || lower.contains(" colours ");
        if has_uk && trimmed.contains('"') {
            hits.push((idx + 1, trimmed.to_owned()));
        }
    }
    hits
}

#[test]
fn ardia_ui_source_keeps_tokenized_radii_and_us_copy() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    walk_rs(&root, &mut files);
    assert!(!files.is_empty());

    let mut violations = Vec::new();
    for path in &files {
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let source = std::fs::read_to_string(path).expect("read rs");
        let skip_mock_illustration = rel == "onboarding/mock.rs";
        if !skip_mock_illustration {
            for (line, text) in literal_rounded_violations(&source) {
                violations.push(format!("{rel}:{line}: literal rounded(px(>=4)): {text}"));
            }
        }
        for (line, text) in uk_colour_copy_violations(&rel, &source) {
            violations.push(format!("{rel}:{line}: UK 'colour' spelling drift: {text}"));
        }
        if rel == "ntp/personalize.rs"
            && (source.contains("0x007AFF")
                || source.contains("0x3478F6")
                || source.contains("black().opacity(0.3)"))
        {
            violations.push(format!(
                "{rel}: hardcoded raw blue or dark-only shadow literal"
            ));
        }
    }
    assert!(
        violations.is_empty(),
        "UI consistency violations:\n{}",
        violations.join("\n")
    );
}
