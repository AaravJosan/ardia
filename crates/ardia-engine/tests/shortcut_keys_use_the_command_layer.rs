const BRIDGE: &str = include_str!("../src/macos/bridge.mm");
const MENU: &str =
    include_str!("../../../engine/ardiacore/src/ardia/core/ac_browser_window_keyboard.mm");
const BUILD: &str = include_str!("../build.rs");

fn code(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while at < chars.len() {
        let rest = &chars[at..];
        if rest.starts_with(&['/', '/']) {
            while at < chars.len() && chars[at] != '\n' {
                at += 1;
            }
        } else if rest.starts_with(&['/', '*']) {
            at += 2;
            while at < chars.len() && !chars[at..].starts_with(&['*', '/']) {
                if chars[at] == '\n' {
                    out.push('\n');
                }
                at += 1;
            }
            at = (at + 2).min(chars.len());
        } else if chars[at] == '"' {
            out.push('"');
            at += 1;
            while at < chars.len() && chars[at] != '"' {
                if chars[at] == '\\' && at + 1 < chars.len() {
                    out.push('\\');
                    at += 1;
                }
                out.push(chars[at]);
                at += 1;
            }
            if at < chars.len() {
                out.push('"');
                at += 1;
            }
        } else if chars[at] == '\'' && chars.get(at + 2) == Some(&'\'') {
            out.extend(&chars[at..at + 3]);
            at += 3;
        } else if chars[at] == '\''
            && chars.get(at + 1) == Some(&'\\')
            && chars.get(at + 3) == Some(&'\'')
        {
            out.extend(&chars[at..at + 4]);
            at += 4;
        } else {
            out.push(chars[at]);
            at += 1;
        }
    }
    out
}

fn block<'a>(code: &'a str, start: &str) -> &'a str {
    let from = code
        .find(start)
        .unwrap_or_else(|| panic!("{start} is missing"));
    let length = code[from..].find("\n}\n").expect("the block ends");
    &code[from..from + length]
}

#[test]
fn comments_do_not_count_as_shortcut_wiring() {
    let stripped = code(
        "// ardia_shortcut::Characters(event)\nkeep(\"a // b\"); /* ShortcutCharacters(ns_event)\n*/ keep('\"');\nend",
    );
    assert!(!stripped.contains("Characters"));
    assert!(stripped.contains("keep(\"a // b\");"));
    assert!(stripped.contains("keep('\"');"));
    assert_eq!(stripped.lines().count(), 4);
}

#[test]
fn the_bridge_and_the_menu_match_shortcuts_through_the_command_layer() {
    let bridge = code(BRIDGE);
    assert!(
        block(&bridge, "NSDictionary *KeyEventDict(NSEvent *event) {")
            .contains("ardia_shortcut::Characters(event)")
    );
    assert!(bridge.contains("[ardia_shortcut::Characters(event) isEqualToString:@\"w\"]"));
    let menu = code(MENU);
    assert!(menu.contains("ShortcutCharacters(ns_event).lowercaseString"));
    assert!(
        menu.contains("LayoutCharacters(ns_event).lowercaseString"),
        "the menu preflight also matches the character the layout types, the one a hidden Shift alias holds"
    );
}

#[test]
fn the_bridge_builds_and_links_what_reads_the_command_layer() {
    let build = code(BUILD);
    assert!(build.contains(".file(bridge_dir.join(\"shortcut_characters.mm\"))"));
    assert!(build.contains("\"Carbon\","));
}

#[cfg(target_os = "macos")]
mod native_sources {
    use super::code;
    use std::fs;
    use std::path::{Path, PathBuf};

    const FOLDERS: [&str; 3] = [
        "crates/ardia-engine/src/macos",
        "engine/ardiacore/src/ardia/core",
        "engine/chromium/src/chrome/browser/ardia",
    ];

    const COMMAND_LAYER_HELPERS: [&str; 2] =
        ["shortcut_characters.mm", "ac_extension_shortcuts.mm"];

    const EXTENSIONS: [&str; 4] = ["m", "mm", "cc", "h"];

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
        let entries =
            fs::read_dir(dir).unwrap_or_else(|error| panic!("{}: {error}", dir.display()));
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                sources(&path, found);
            } else if path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| EXTENSIONS.contains(&ext))
            {
                found.push(path);
            }
        }
    }

    fn reads_the_layouts_own_letters(line: &str) -> bool {
        line.contains(".charactersIgnoringModifiers")
            || line.contains(" charactersIgnoringModifiers]")
    }

    #[test]
    fn no_mac_shortcut_matcher_reads_the_layouts_own_letters() {
        let repo = repo();
        let mut offenders = Vec::new();
        for folder in FOLDERS {
            let mut files = Vec::new();
            sources(&repo.join(folder), &mut files);
            assert!(
                !files.is_empty(),
                "{folder} holds no native sources to scan"
            );
            files.sort();
            for file in files {
                let helper = file
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| COMMAND_LAYER_HELPERS.contains(&name));
                if helper {
                    continue;
                }
                let text = fs::read_to_string(&file)
                    .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
                let relative = file
                    .strip_prefix(&repo)
                    .unwrap_or(&file)
                    .to_string_lossy()
                    .replace('\\', "/");
                for (index, line) in code(&text).lines().enumerate() {
                    if reads_the_layouts_own_letters(line) {
                        offenders.push(format!("{relative}:{}: {}", index + 1, line.trim()));
                    }
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "NSEvent.charactersIgnoringModifiers is Cyrillic on the Russian layout, so it never matches a Latin shortcut. Read keys through ardia_shortcut::Characters (the bridge) or ardiacore::ShortcutCharacters (ArdiaCore):\n{}",
            offenders.join("\n")
        );
    }
}
