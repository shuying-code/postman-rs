//! Helpers for printing untrusted network/collection data to a terminal.
use std::borrow::Cow;

/// Escape terminal control characters while keeping ordinary line breaks.
///
/// Server-controlled strings (response bodies, headers, SSE/WebSocket/MQTT
/// messages) must never be able to emit ANSI/OSC escape sequences directly.
pub fn terminal_safe(input: &str) -> Cow<'_, str> {
    let needs_escape = input.chars().any(is_unsafe_terminal_char);
    if !needs_escape {
        return Cow::Borrowed(input);
    }

    let mut out = String::with_capacity(input.len() + 16);
    for ch in input.chars() {
        if ch == '\n' {
            out.push(ch);
        } else if is_unsafe_terminal_char(ch) {
            out.push_str(&format!("\\u{{{:x}}}", ch as u32));
        } else {
            out.push(ch);
        }
    }
    Cow::Owned(out)
}

fn is_unsafe_terminal_char(ch: char) -> bool {
    ch.is_control()
        || matches!(
            ch,
            '\u{061c}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2066}'..='\u{2069}'
        )
}

#[cfg(test)]
mod tests {
    use super::terminal_safe;

    #[test]
    fn keeps_text_and_newlines() {
        assert_eq!(terminal_safe("hello\nworld"), "hello\nworld");
    }

    #[test]
    fn escapes_ansi_and_carriage_returns() {
        assert_eq!(
            terminal_safe("\x1b]52;c;ZGF0YQ==\x07\r\nnext"),
            "\\u{1b}]52;c;ZGF0YQ==\\u{7}\\u{d}\nnext"
        );
    }

    #[test]
    fn escapes_bidi_overrides() {
        assert_eq!(terminal_safe("a\u{202e}b"), "a\\u{202e}b");
    }
}
