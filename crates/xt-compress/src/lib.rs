//! Compression for libreXTalk (CLAUDE.md 5.20, rules ZIP-1 to ZIP-3): the
//! standard library's `compress` and `decompress`, registered as native
//! functions (LIB-6) by `register`. They write and read gzip data, as
//! LiveCode's do (as remembered): the deflate method, a 10-byte header, and
//! a CRC-32 and length at the end, so the result opens with `gunzip` and
//! the like.
//!
//! The deflate itself comes from `miniz_oxide`; the gzip wrapper and the
//! CRC-32 are written here. A program that leaves this crate out simply has
//! no `compress` (reducibility, CLAUDE.md 5.2).
//!
//! `zip` reads zip archives in memory (ZIP-4 to ZIP-7), for zipped
//! packages (PKG-18); the standard library reaches it through two helper
//! functions, `xtZipEntries` and `xtZipEntry`.

use xt_core::{Interpreter, Value, XtError};

pub mod zip;

/// Add `compress` and `decompress` to an engine's standard library.
pub fn register(interp: &mut Interpreter) {
    interp.register_native("compress", |args| {
        let data = one_arg("compress", args)?;
        Ok(Value::from(compress(&data)))
    });
    interp.register_native("decompress", |args| {
        let data = one_arg("decompress", args)?;
        Ok(Value::from(decompress(&data)?))
    });
    // PKG-18: helpers for packages.xt, not words for scripts (their entry
    // is `load extension`'s). xtZipEntries(data): the archive's files, one
    // per line, folders left out. xtZipEntry(data, name [, "text"]): one
    // file's bytes, or with "text" its text as a `file:` url reads it
    // (UTF-8, return-linefeed as return).
    interp.register_native("xtZipEntries", |args| {
        let data = match args {
            [one] => one.bytes().into_owned(),
            _ => return Err(XtError::new("xtZipEntries expects 1 argument")),
        };
        let names: Vec<String> = zip::entries(&data)?
            .into_iter()
            .filter(|e| !e.is_folder())
            .map(|e| e.name)
            .collect();
        Ok(Value::from(names.join("\n")))
    });
    interp.register_native("xtZipEntry", |args| {
        let (data, name, text) = match args {
            [d, n] => (d, n, false),
            [d, n, how] => (d, n, how.text().eq_ignore_ascii_case("text")),
            _ => return Err(XtError::new("xtZipEntry expects 2 or 3 arguments")),
        };
        let bytes = zip::read_named(&data.bytes(), name.text())?;
        Ok(if text {
            Value::from(String::from_utf8_lossy(&bytes).replace("\r\n", "\n"))
        } else {
            Value::from(bytes)
        })
    });
}

fn one_arg(name: &str, args: &[Value]) -> Result<Vec<u8>, XtError> {
    match args {
        [one] => Ok(one.bytes().into_owned()),
        _ => Err(XtError::new(format!(
            "{name} expects 1 argument(s) but got {}",
            args.len()
        ))),
    }
}

/// Bytes as gzip data (ZIP-1). No file name and no time in the header, so
/// the same input always gives the same output.
pub fn compress(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff];
    out.extend(miniz_oxide::deflate::compress_to_vec(data, 6));
    out.extend(crc32(data).to_le_bytes());
    out.extend((data.len() as u32).to_le_bytes());
    out
}

/// gzip data back to bytes (ZIP-2). Anything that is not whole, valid gzip
/// data is an error that says why.
pub fn decompress(data: &[u8]) -> Result<Vec<u8>, XtError> {
    let bad = |why: &str| XtError::new(format!("decompress: {why}"));
    if data.len() < 18 || data[0] != 0x1f || data[1] != 0x8b {
        return Err(bad("this is not gzip data"));
    }
    if data[2] != 8 {
        return Err(bad("only the deflate method is supported"));
    }
    let flags = data[3];
    let mut at = 10;
    // Optional header fields: extra data, a file name, a comment, a CRC.
    if flags & 0x04 != 0 {
        let len = usize::from(u16::from_le_bytes([
            *data.get(at).ok_or_else(|| bad("the header is cut short"))?,
            *data
                .get(at + 1)
                .ok_or_else(|| bad("the header is cut short"))?,
        ]));
        at += 2 + len;
    }
    for flag in [0x08, 0x10] {
        if flags & flag != 0 {
            let end = data[at.min(data.len())..]
                .iter()
                .position(|&b| b == 0)
                .ok_or_else(|| bad("the header is cut short"))?;
            at += end + 1;
        }
    }
    if flags & 0x02 != 0 {
        at += 2;
    }
    if at + 8 > data.len() {
        return Err(bad("the data is cut short"));
    }
    let body = &data[at..data.len() - 8];
    let out = miniz_oxide::inflate::decompress_to_vec(body)
        .map_err(|_| bad("the compressed data is damaged"))?;
    let tail = &data[data.len() - 8..];
    let crc = u32::from_le_bytes([tail[0], tail[1], tail[2], tail[3]]);
    let len = u32::from_le_bytes([tail[4], tail[5], tail[6], tail[7]]);
    if crc != crc32(&out) || len != out.len() as u32 {
        return Err(bad("the data does not match its checksum"));
    }
    Ok(out)
}

/// The CRC-32 of gzip (ISO 3309), bit by bit with the reversed polynomial.
/// Small and clear rather than table-driven; fast enough for scripts.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crc_of_the_standard_check_string() {
        // The CRC-32 check value for "123456789".
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn compress_round_trips_and_shrinks_repetition() {
        let text = "the quick brown fox ".repeat(200);
        let packed = compress(text.as_bytes());
        assert!(packed.len() < text.len() / 10, "{}", packed.len());
        assert_eq!(decompress(&packed).unwrap(), text.as_bytes());
        let all: Vec<u8> = (0..=255).cycle().take(3000).collect();
        assert_eq!(decompress(&compress(&all)).unwrap(), all);
        assert_eq!(decompress(&compress(b"")).unwrap(), b"");
    }

    #[test]
    fn a_known_gzip_file_opens() {
        // `printf hello | gzip -n`, with its file name left out.
        let gz = [
            0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0xcb, 0x48, 0xcd, 0xc9,
            0xc9, 0x07, 0x00, 0x86, 0xa6, 0x10, 0x36, 0x05, 0x00, 0x00, 0x00,
        ];
        assert_eq!(decompress(&gz).unwrap(), b"hello");
    }

    #[test]
    fn damaged_or_foreign_data_is_an_error() {
        assert!(decompress(b"not gzip at all, not at all").is_err());
        let mut packed = compress(b"hello hello hello");
        let last = packed.len() - 5;
        packed[last] ^= 0xFF;
        assert!(decompress(&packed)
            .unwrap_err()
            .message
            .contains("checksum"));
    }

    #[test]
    fn scripts_call_them_as_library_functions() {
        let mut interp = Interpreter::new();
        register(&mut interp);
        struct Out(Vec<String>);
        impl xt_core::Host for Out {
            fn message(&mut self, text: &str) {
                self.0.push(text.to_string());
            }
        }
        let mut host = Out(Vec::new());
        interp
            .run_source(
                "put decompress(compress(\"hello world\"))\nput byteToNum(byte 1 of compress(\"x\"))",
                &mut host,
            )
            .unwrap();
        assert_eq!(host.0, vec!["hello world", "31"]);
    }
}
