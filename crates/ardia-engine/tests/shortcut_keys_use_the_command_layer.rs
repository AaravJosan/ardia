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
