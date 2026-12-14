use ardia_state::shortcuts::Shortcut;

fn modifier_glyph(word: &str) -> Option<&'static str> {
    Some(match word {
        "cmd" | "command" => "⌘",
        "opt" | "option" | "alt" => "⌥",
        "ctrl" | "control" => "⌃",
        "shift" => "⇧",
        "fn" => "🌐",
        _ => return None,
    })
}

fn key_glyph(word: &str) -> Option<String> {
    let lower = word.to_lowercase();
    let named = match lower.as_str() {
        "space" => "Space",
        "tab" => "⇥",
        "return" => "↩",
        "escape" => "⎋",
        "delete" => "⌫",
        "up" => "↑",
        "down" => "↓",
        "left" => "←",
        "right" => "→",
        "home" => "↖",
        "end" => "↘",
        "pageup" => "⇞",
        "pagedown" => "⇟",
        _ => {
            let digits = lower.strip_prefix('f')?;
            let function = !digits.is_empty()
                && digits.len() <= 2
                && digits.chars().all(|c| c.is_ascii_digit());
            return function.then(|| lower.to_uppercase());
        }
    };
    Some(named.to_owned())
}

fn word_glyphs(text: &str) -> Option<String> {
    let (words, key) = text.rsplit_once('+')?;
    if key.is_empty() {
        return None;
    }
    let mut glyphs = String::new();
    for word in words.split('+') {
        glyphs.push_str(modifier_glyph(&word.to_lowercase())?);
    }
    glyphs.push_str(&key_glyph(key).unwrap_or_else(|| key.to_owned()));
    Some(glyphs)
}

pub fn parse_config_shortcut(text: &str) -> Option<Shortcut> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let glyphs = word_glyphs(trimmed)
        .or_else(|| key_glyph(trimmed))
        .unwrap_or_else(|| trimmed.to_owned());
    let chars: Vec<char> = glyphs.chars().collect();
    let modifiers = ['⌘', '⌥', '⌃', '⇧', '🌐'];
    let mut at = 0;
    while at + 1 < chars.len() && modifiers.contains(&chars[at]) {
        at += 1;
    }
    let name: String = chars[at..].iter().collect();
    if let Some(digits) = name.strip_prefix('F')
        && !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit())
        && !digits.parse::<u8>().is_ok_and(|n| (1..=20).contains(&n))
    {
        return None;
    }
    if name.chars().count() == 1 && modifiers.contains(&name.chars().next()?) {
        return None;
    }
    Shortcut::parse_glyphs(&glyphs)
}
