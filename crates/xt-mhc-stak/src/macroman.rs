//! MacRoman, the classic Mac OS character set HyperCard stacks are written
//! in, turned into Rust's UTF-8 text (MHC-3).
//!
//! Ported from HC's `hc_origine_utf8` (Patricia Benedetto and Claude, MIT;
//! see LICENSE-HC). HC made its table with Python's `mac_roman` codec, byte
//! by byte, and checked all 256 against it; the test below checks a sample.

/// The upper 128 MacRoman characters, as Unicode code points.
///
/// One entry is a choice, not a fact: 0xDB was the currency sign `¤` until
/// Mac OS 8.5 made it the euro sign. The codec gives the euro, and HC follows
/// it so its output matches other readers byte for byte; so do we.
const HIGH: [char; 128] = [
    'Ä', 'Å', 'Ç', 'É', 'Ñ', 'Ö', 'Ü', 'á', 'à', 'â', 'ä', 'ã', 'å', 'ç', 'é', 'è', //
    'ê', 'ë', 'í', 'ì', 'î', 'ï', 'ñ', 'ó', 'ò', 'ô', 'ö', 'õ', 'ú', 'ù', 'û', 'ü', //
    '†', '°', '¢', '£', '§', '•', '¶', 'ß', '®', '©', '™', '´', '¨', '≠', 'Æ', 'Ø', //
    '∞', '±', '≤', '≥', '¥', 'µ', '∂', '∑', '∏', 'π', '∫', 'ª', 'º', 'Ω', 'æ', 'ø', //
    '¿', '¡', '¬', '√', 'ƒ', '≈', '∆', '«', '»', '…', '\u{A0}', 'À', 'Ã', 'Õ', 'Œ', 'œ', //
    '–', '—', '“', '”', '‘', '’', '÷', '◊', 'ÿ', 'Ÿ', '⁄', '€', '‹', '›', 'ﬁ', 'ﬂ', //
    '‡', '·', '‚', '„', '‰', 'Â', 'Ê', 'Á', 'Ë', 'È', 'Í', 'Î', 'Ï', 'Ì', 'Ó', 'Ô', //
    '\u{F8FF}', 'Ò', 'Ú', 'Û', 'Ù', 'ı', 'ˆ', '˜', '¯', '˘', '˙', '˚', '¸', '˝', '˛', 'ˇ',
];

/// One MacRoman byte as a character.
pub fn char_of(byte: u8) -> char {
    if byte < 0x80 {
        char::from(byte)
    } else {
        HIGH[usize::from(byte - 0x80)]
    }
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
