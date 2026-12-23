//! MacRoman, the classic Mac OS character set HyperCard stacks are written
//! in, turned into Rust's UTF-8 text (MHC-3).
//!
//! The table itself is in xt-core (`charsets.rs`), ported from HC's
//! `hc_origine_utf8` (Patricia Benedetto and Claude, MIT; see LICENSE-HC);
//! this file adds HyperCard's line endings.

/// One MacRoman byte as a character. The table is xt-core's
/// (`xt_core::charsets`, UNI-3), the one the engine's `textDecode` uses.
pub fn char_of(byte: u8) -> char {
    xt_core::charsets::mac_roman_char(byte)
}

/// MacRoman bytes as text. Classic Mac lines end in a return alone; a file
/// that went through a modern tool may hold return and line feed, which
/// would otherwise give two line breaks and split a handler in two, so both
/// become one line feed.
pub fn to_text(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte == b'\r' {
            if bytes.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
            text.push('\n');
        } else {
            text.push(char_of(byte));
        }
        i += 1;
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mhc_3_macroman_to_text() {
        // é l è v e, as HyperCard wrote them, and HC's own sample.
        assert_eq!(to_text(b"\x8El\x8Fve"), "élève");
        assert_eq!(to_text(b"a\rb\r\nc"), "a\nb\nc");
        // The ends of the table, the apple, and the euro choice (0xDB).
        assert_eq!(char_of(0x80), 'Ä');
        assert_eq!(char_of(0xFF), 'ˇ');
        assert_eq!(char_of(0xF0), '\u{F8FF}');
        assert_eq!(char_of(0xDB), '€');
        // ≤ and ¬ (HyperTalk's line continuation) are what scripts use most.
        assert_eq!(char_of(0xB2), '≤');
        assert_eq!(char_of(0xC2), '¬');
    }
}
