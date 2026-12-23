//! The single-byte character sets older xTalk text is written in, turned
//! into Unicode and back (UNI-3 to UNI-6).
//!
//! - **MacRoman**, the classic Mac OS set HyperCard stacks, MetaCard and
//!   LiveCode stacks saved on a Mac, and old Mac text files use. The one
//!   table here is used by the engine's `textDecode`, `textEncode`,
//!   `macToISO`, `isoToMac`, and the native-character functions, and by the
//!   HyperCard and OXT stack readers (xt-mhc-stak, xt-stackfile).
//! - **CP1252** (Windows Latin 1), the native set of Windows.
//! - **ISO-8859-1** (Latin 1) needs no table: its 256 bytes are the first 256
//!   Unicode code points.
//!
//! The MacRoman table was ported from HC's `hc_origine_utf8` (Patricia
//! Benedetto and Claude, MIT; see LICENSE-HC). HC made it with Python's
//! `mac_roman` codec, byte by byte, and checked all 256 against it.
//! The CP1252 table follows the Unicode Consortium's published mapping of
//! the Windows code page (CP1252.TXT), with the five bytes it leaves
//! unassigned (0x81, 0x8D, 0x8F, 0x90, 0x9D) taken as the C1 control of the
//! same number, as the WHATWG Encoding Standard does, so every byte reads
//! and writes back the same.

/// The upper 128 MacRoman characters, 0x80 to 0xFF, as Unicode.
///
/// Two entries are choices, not facts:
/// - 0xDB was the currency sign `¤` until Mac OS 8.5 made it the euro
///   sign. The codec gives the euro, and so does OXT-Beyond
///   (`textEncode("€", "MacRoman")` is 0xDB, observed 2026-12-23); so do we.
/// - 0xF0 is Apple's logo, which Unicode has no character for. It is the
///   private-use U+F8FF, as Apple's own mapping and the codec give it.
const MAC_ROMAN_HIGH: [char; 128] = [
    'Ä', 'Å', 'Ç', 'É', 'Ñ', 'Ö', 'Ü', 'á', 'à', 'â', 'ä', 'ã', 'å', 'ç', 'é', 'è', //
    'ê', 'ë', 'í', 'ì', 'î', 'ï', 'ñ', 'ó', 'ò', 'ô', 'ö', 'õ', 'ú', 'ù', 'û', 'ü', //
    '†', '°', '¢', '£', '§', '•', '¶', 'ß', '®', '©', '™', '´', '¨', '≠', 'Æ', 'Ø', //
    '∞', '±', '≤', '≥', '¥', 'µ', '∂', '∑', '∏', 'π', '∫', 'ª', 'º', 'Ω', 'æ', 'ø', //
    '¿', '¡', '¬', '√', 'ƒ', '≈', '∆', '«', '»', '…', '\u{A0}', 'À', 'Ã', 'Õ', 'Œ', 'œ', //
    '–', '—', '“', '”', '‘', '’', '÷', '◊', 'ÿ', 'Ÿ', '⁄', '€', '‹', '›', 'ﬁ', 'ﬂ', //
    '‡', '·', '‚', '„', '‰', 'Â', 'Ê', 'Á', 'Ë', 'È', 'Í', 'Î', 'Ï', 'Ì', 'Ó', 'Ô', //
    '\u{F8FF}', 'Ò', 'Ú', 'Û', 'Ù', 'ı', 'ˆ', '˜', '¯', '˘', '˙', '˚', '¸', '˝', '˛', 'ˇ',
];

/// CP1252's 0x80 to 0x9F, the only bytes where it differs from ISO-8859-1.
const CP1252_C1: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8D}', 'Ž',
    '\u{8F}', //
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9D}', 'ž', 'Ÿ',
];

/// A single-byte character set (UNI-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charset {
    MacRoman,
    Cp1252,
    Latin1,
}

impl Charset {
    /// The character one byte stands for.
    pub fn char_of(self, byte: u8) -> char {
        match self {
            Charset::MacRoman if byte >= 0x80 => MAC_ROMAN_HIGH[usize::from(byte - 0x80)],
            Charset::Cp1252 if (0x80..0xA0).contains(&byte) => CP1252_C1[usize::from(byte - 0x80)],
            _ => char::from(byte),
        }
    }

    /// The byte that stands for a character, if the set has it.
    pub fn byte_of(self, c: char) -> Option<u8> {
        let code = c as u32;
        if code < 0x80 {
            return Some(code as u8);
        }
        match self {
            Charset::Latin1 => u8::try_from(code).ok(),
            Charset::MacRoman => MAC_ROMAN_HIGH
                .iter()
                .position(|&m| m == c)
                .map(|i| 0x80 + i as u8),
            Charset::Cp1252 => {
                if let Some(i) = CP1252_C1.iter().position(|&m| m == c) {
                    Some(0x80 + i as u8)
                } else if (0xA0..=0xFF).contains(&code) {
                    Some(code as u8)
                } else {
                    None
                }
            }
        }
    }

    /// Bytes in this set as text, byte for byte (line endings untouched).
    pub fn decode(self, bytes: &[u8]) -> String {
        bytes.iter().map(|&b| self.char_of(b)).collect()
    }

    /// Text as bytes in this set. A character the set lacks becomes `?`, as
    /// OXT-Beyond writes it (UNI-4, observed 2026-12-23: `textEncode("€✓",
    /// "MacRoman")` is 0xDB 0x3F).
    pub fn encode(self, text: &str) -> Vec<u8> {
        text.chars()
            .map(|c| self.byte_of(c).unwrap_or(b'?'))
            .collect()
    }
}

/// The character set `Native` means (UNI-5), from `the platform`: MacRoman
/// on macOS and iOS, as OXT-Beyond on a Mac gives it (observed 2026-12-23);
/// CP1252 on Windows and ISO-8859-1 elsewhere, as its dictionary describes
/// the "platform-dependent encoding" for those systems.
pub fn native_for(platform: &str) -> Charset {
    match platform {
        "macOS" | "iOS" => Charset::MacRoman,
        "Windows" => Charset::Cp1252,
        _ => Charset::Latin1,
    }
}

/// One MacRoman byte as a character (for the stack readers).
pub fn mac_roman_char(byte: u8) -> char {
    Charset::MacRoman.char_of(byte)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uni_3_mac_roman_table() {
        // é l è v e, as HyperCard wrote them, and HC's own sample.
        assert_eq!(Charset::MacRoman.decode(b"\x8El\x8Fve"), "élève");
        // The ends of the table, the apple, and the euro choice (0xDB).
        assert_eq!(mac_roman_char(0x80), 'Ä');
        assert_eq!(mac_roman_char(0xFF), 'ˇ');
        assert_eq!(mac_roman_char(0xF0), '\u{F8FF}');
        assert_eq!(mac_roman_char(0xDB), '€');
        // ≤ and ¬ (HyperTalk's line continuation) are what scripts use most.
        assert_eq!(mac_roman_char(0xB2), '≤');
        assert_eq!(mac_roman_char(0xC2), '¬');
        // OXT-Beyond's own reading of these bytes (2026-12-23).
        assert_eq!(
            Charset::MacRoman.decode(&[138, 165, 201, 240]),
            "ä•…\u{F8FF}"
        );
    }

    #[test]
    fn uni_3_every_byte_round_trips_in_every_set() {
        for set in [Charset::MacRoman, Charset::Cp1252, Charset::Latin1] {
            let all: Vec<u8> = (0..=255).collect();
            let text = set.decode(&all);
            assert_eq!(text.chars().count(), 256, "{set:?}");
            assert_eq!(set.encode(&text), all, "{set:?}");
        }
        // MacRoman's upper half is 128 different characters.
        let mut seen: Vec<char> = MAC_ROMAN_HIGH.to_vec();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), 128);
    }

    #[test]
    fn uni_4_what_a_set_lacks_becomes_a_question_mark() {
        assert_eq!(Charset::MacRoman.encode("é•"), vec![142, 165]);
        assert_eq!(Charset::MacRoman.encode("€✓"), vec![0xDB, b'?']);
        assert_eq!(Charset::Cp1252.encode("€é≠"), vec![0x80, 0xE9, b'?']);
        assert_eq!(Charset::Latin1.encode("é€"), vec![0xE9, b'?']);
    }

    #[test]
    fn uni_5_native_follows_the_platform() {
        assert_eq!(native_for("macOS"), Charset::MacRoman);
        assert_eq!(native_for("Windows"), Charset::Cp1252);
        assert_eq!(native_for("Linux"), Charset::Latin1);
        assert_eq!(native_for("HTML5"), Charset::Latin1);
    }
}
