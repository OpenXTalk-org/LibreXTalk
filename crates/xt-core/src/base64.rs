//! base64, and text encodings (BIN-5 to BIN-7). Hand-written: the core
//! takes no dependencies (CLAUDE.md section 12).

use crate::error::XtError;

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Bytes as base64 (BIN-5), with a line break every 76 characters, as
/// MIME does and as LiveCode does (as remembered).
pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4 + bytes.len() / 57);
    for (i, chunk) in bytes.chunks(3).enumerate() {
        if i > 0 && i % 19 == 0 {
            out.push('\n');
        }
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for k in 0..4 {
            if k <= chunk.len() {
                out.push(ALPHABET[((n >> (18 - 6 * k)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// base64 back to bytes (BIN-5). Line breaks and other white space are
/// skipped; any other character that is not base64 is an error.
pub fn decode(text: &str) -> Result<Vec<u8>, XtError> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let mut acc: u32 = 0;
    let mut bits = 0;
    let mut padding = false;
    for c in text.chars() {
        if c.is_whitespace() {
            continue;
        }
        if c == '=' {
            padding = true;
            continue;
        }
        let v = match c {
            'A'..='Z' => c as u32 - 'A' as u32,
            'a'..='z' => c as u32 - 'a' as u32 + 26,
            '0'..='9' => c as u32 - '0' as u32 + 52,
            '+' | '-' => 62,
            '/' | '_' => 63,
            _ => return Err(XtError::new(format!("base64Decode: \"{c}\" is not base64"))),
        };
        if padding {
            return Err(XtError::new("base64Decode: text after the = padding"));
        }
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Ok(out)
}

/// The kind of picture some bytes are, by their first bytes (BIN-9): PNG,
/// JPEG, GIF, WebP, or SVG, as a media type; `None` for anything else.
pub fn image_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        crate::svg::root(bytes).map(|_| "image/svg+xml")
    }
}

/// Text as bytes in an encoding (BIN-6): UTF-8 (the default), UTF-16 (as
/// little-endian; also UTF-16LE and UTF-16BE), UTF-32 (little-endian, as
/// OXT-Beyond writes it on a Mac; also UTF-32LE and UTF-32BE, UNI-1), or
/// ISO-8859-1 (Latin-1; also `native`, where a character above 255 is an
/// error).
pub fn text_encode(text: &str, encoding: &str) -> Result<Vec<u8>, XtError> {
    Ok(match encoding_of(encoding)? {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf16(little) => text
            .encode_utf16()
            .flat_map(|u| {
                if little {
                    u.to_le_bytes()
                } else {
                    u.to_be_bytes()
                }
            })
            .collect(),
        Encoding::Utf32(little) => text
            .chars()
            .flat_map(|c| {
                let n = c as u32;
                if little {
                    n.to_le_bytes()
                } else {
                    n.to_be_bytes()
                }
            })
            .collect(),
        Encoding::Latin1 => text
            .chars()
            .map(|c| {
                u8::try_from(c as u32)
                    .map_err(|_| XtError::new(format!("textEncode: \"{c}\" is not in ISO-8859-1")))
            })
            .collect::<Result<_, _>>()?,
        Encoding::Single(set) => set.encode(text),
        Encoding::Ascii => text
            .chars()
            .map(|c| if c.is_ascii() { c as u8 } else { b'?' })
            .collect(),
    })
}

/// Bytes in an encoding back to text (BIN-6). Bytes that are not valid
/// UTF-8, UTF-16, or UTF-32 become the replacement character. A byte order
/// mark is kept, as U+FEFF, as in OXT-Beyond (UNI-1).
pub fn text_decode(bytes: &[u8], encoding: &str) -> Result<String, XtError> {
    Ok(match encoding_of(encoding)? {
        Encoding::Utf8 => String::from_utf8_lossy(bytes).into_owned(),
        Encoding::Utf16(little) => {
            // Pairs of bytes; an odd last byte is dropped.
            let units: Vec<u16> = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&pair| {
                    if little {
                        u16::from_le_bytes(pair)
                    } else {
                        u16::from_be_bytes(pair)
                    }
                })
                .collect();
            String::from_utf16_lossy(&units)
        }
        Encoding::Utf32(little) => {
            // Groups of four bytes; a number that isn't a character (a
            // surrogate, or past U+10FFFF) is the replacement character,
            // and a short last group is dropped.
            bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|&four| {
                    let n = if little {
                        u32::from_le_bytes(four)
                    } else {
                        u32::from_be_bytes(four)
                    };
                    char::from_u32(n).unwrap_or(char::REPLACEMENT_CHARACTER)
                })
                .collect()
        }
        Encoding::Latin1 => crate::value::latin1_text(bytes),
        Encoding::Single(set) => set.decode(bytes),
        Encoding::Ascii => crate::charsets::native_for(&crate::interp::platform()).decode(bytes),
    })
}

/// The encoding a byte order mark at the start of a file names, and the
/// mark's length (UNI-2): UTF-32 is tried before UTF-16, whose little-endian
/// mark begins the same way.
pub fn byte_order_mark(bytes: &[u8]) -> Option<(&'static str, usize)> {
    const MARKS: [(&[u8], &str); 5] = [
        (&[0xFF, 0xFE, 0, 0], "UTF-32LE"),
        (&[0, 0, 0xFE, 0xFF], "UTF-32BE"),
        (&[0xEF, 0xBB, 0xBF], "UTF-8"),
        (&[0xFF, 0xFE], "UTF-16LE"),
        (&[0xFE, 0xFF], "UTF-16BE"),
    ];
    MARKS
        .iter()
        .find(|(mark, _)| bytes.starts_with(mark))
        .map(|(mark, name)| (*name, mark.len()))
}

/// A file's text (UNI-2): in the encoding its byte order mark names, the
/// mark left out, as OXT-Beyond's `url "file:"` reads it; UTF-8 without one.
pub fn file_text(bytes: &[u8]) -> String {
    match byte_order_mark(bytes) {
        Some((name, len)) => text_decode(&bytes[len..], name)
            .unwrap_or_else(|_| String::from_utf8_lossy(bytes).into_owned()),
        None => String::from_utf8_lossy(bytes).into_owned(),
    }
}

enum Encoding {
    Utf8,
    /// True for little-endian.
    Utf16(bool),
    /// True for little-endian.
    Utf32(bool),
    Latin1,
    /// MacRoman, CP1252, or the platform's native set (UNI-3, UNI-5).
    Single(crate::charsets::Charset),
    /// ASCII as OXT-Beyond has it (UNI-6): read like the native set,
    /// written with `?` for every character past 127.
    Ascii,
}

fn encoding_of(name: &str) -> Result<Encoding, XtError> {
    let key: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    Ok(match key.as_str() {
        "utf8" => Encoding::Utf8,
        "utf16" | "utf16le" => Encoding::Utf16(true),
        "utf16be" => Encoding::Utf16(false),
        "utf32" | "utf32le" => Encoding::Utf32(true),
        "utf32be" => Encoding::Utf32(false),
        "iso88591" | "latin1" => Encoding::Latin1,
        // UNI-3: OXT-Beyond's name for it; "macintosh", "Mac", and
        // "x-mac-roman" are errors there, so they are here too.
        "macroman" => Encoding::Single(crate::charsets::Charset::MacRoman),
        "cp1252" => Encoding::Single(crate::charsets::Charset::Cp1252),
        // UNI-5: MacRoman on a Mac, as in OXT-Beyond; CP1252 on Windows,
        // ISO-8859-1 elsewhere.
        "native" => Encoding::Single(crate::charsets::native_for(&crate::interp::platform())),
        "ascii" => Encoding::Ascii,
        _ => {
            return Err(XtError::new(format!(
                "Unknown text encoding \"{name}\". Use UTF-8, UTF-16, UTF-16BE, UTF-16LE, UTF-32, UTF-32BE, UTF-32LE, MacRoman, CP1252, ISO-8859-1, ASCII, or Native"
            )))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_standard_examples_round_trip() {
        // RFC 4648 test vectors.
        for (raw, coded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(encode(raw.as_bytes()), coded);
            assert_eq!(decode(coded).unwrap(), raw.as_bytes());
        }
    }

    #[test]
    fn every_byte_survives_and_long_lines_wrap() {
        let all: Vec<u8> = (0..=255).collect();
        let coded = encode(&all);
        assert!(coded.lines().all(|l| l.len() <= 76));
        assert!(coded.lines().count() > 1);
        assert_eq!(decode(&coded).unwrap(), all);
    }

    #[test]
    fn bad_base64_is_an_error() {
        assert!(decode("ab$d").is_err());
        assert!(decode("Zg==Zg").is_err());
    }

    #[test]
    fn encodings_round_trip() {
        for enc in ["UTF-8", "utf-16", "UTF-16BE"] {
            let bytes = text_encode("héllo €", enc).unwrap();
            assert_eq!(text_decode(&bytes, enc).unwrap(), "héllo €", "{enc}");
        }
        assert_eq!(text_encode("é", "ISO-8859-1").unwrap(), vec![0xE9]);
        assert!(text_encode("€", "ISO-8859-1").is_err());
        assert!(text_encode("x", "EBCDIC").is_err());
    }
}
