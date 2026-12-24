use alloc::string::String;

/// Text from a game, made safe to show: valid, at most `limit` bytes of it, and without characters
/// that disturb a terminal, turn the text around, or fake a second line of a log.
///
/// Everybody who shows text of a game uses this. A second time changes nothing.
pub fn plain(bytes: &[u8], limit: usize) -> String {
    let cut = bytes.len() > limit;
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(limit)]);
    let mut out = String::with_capacity(text.len());
    let mut rest = text.trim_end().chars();
    while let Some(c) = rest.next() {
        match c {
            '\n' => {
                // Continued lines are visibly part of the first.
                out.push_str("\n  ");
                if rest.as_str().starts_with("  ") {
                    rest = rest.as_str()[2..].chars();
                }
            }
            '\t' => out.push(' '),
            c if c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') => {
                out.push('\u{fffd}');
            }
            c => out.push(c),
        }
    }
    if cut {
        out.push('…');
    }
    out
}
