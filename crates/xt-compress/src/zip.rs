//! Zip archives (ZIP-4 to ZIP-7): reading the list of entries and one
//! entry's bytes, in memory, for zipped packages (`.xtpkg`, and an
//! installed OpenXTalk or LiveCode extension's `.lce`, PKG-18).
//!
//! Written from PKWARE's published format description, APPNOTE.TXT (6.3.x):
//! the end of central directory record (section 4.3.16), the ZIP64 end
//! record and its locator (4.3.14, 4.3.15), the central directory headers
//! (4.3.12), the local file headers (4.3.7), the general purpose flags
//! (4.4.4), and the ZIP64 extra field (4.5.3). Only "stored" (method 0)
//! and "deflated" (method 8) entries are read; the deflate itself is
//! `miniz_oxide`'s, as gzip's is (ZIP-1).
//!
//! Nothing here writes to disk: an entry is read by name into memory. Even
//! so, names that would leave the archive's folder are refused (ZIP-6), so
//! code that later unpacks an archive can't be led outside it, and sizes
//! are capped so a small archive can't expand into gigabytes (ZIP-7).

use xt_core::XtError;

/// The largest entry read, uncompressed (ZIP-7): far beyond any package's
/// file, and small enough for a web page's memory.
pub const MAX_ENTRY_SIZE: u64 = 256 * 1024 * 1024;

/// Deflate can't shrink data more than about 1032 to 1 (each 258-byte match
/// costs at least two bits), so a larger claimed ratio is a lie or a bomb.
const MAX_RATIO: u64 = 1100;

/// One file or folder in an archive, from its central directory header.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The path inside the archive, with `/` between folders; a folder's
    /// ends with `/`.
    pub name: String,
    /// 0 stored, 8 deflated; other methods are refused when read.
    pub method: u16,
    pub crc32: u32,
    pub compressed_size: u64,
    pub size: u64,
    /// The general purpose bit flags (APPNOTE 4.4.4).
    pub flags: u16,
    /// Where its local file header starts.
    local_header: u64,
}

impl Entry {
    /// A folder's entry: its name ends with a slash.
    pub fn is_folder(&self) -> bool {
        self.name.ends_with('/')
    }

    /// Bit 0 (traditional encryption) or bit 6 (strong encryption), or the
    /// AES method 99, which WinZip and 7-Zip write.
    pub fn is_encrypted(&self) -> bool {
        self.flags & 0x0001 != 0 || self.flags & 0x0040 != 0 || self.method == 99
    }
}

fn bad(why: impl std::fmt::Display) -> XtError {
    XtError::new(format!("zip: {why}"))
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

fn u64_at(data: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(data.get(at..at + 8)?.try_into().ok()?))
}

/// Is this data a zip archive? Its first bytes are a local file header,
/// or (an empty archive) the end record.
pub fn is_zip(data: &[u8]) -> bool {
    data.starts_with(b"PK\x03\x04") || data.starts_with(b"PK\x05\x06")
}

/// The entries of an archive, in its central directory's order (ZIP-4).
/// Errors say why: not a zip, cut short, split over several disks (ZIP-5),
/// or an entry whose name leaves the archive's folder (ZIP-6).
pub fn entries(data: &[u8]) -> Result<Vec<Entry>, XtError> {
    let short = || bad("the archive is cut short");
    // The end record is 22 bytes plus a comment of up to 65535: search
    // backwards for its signature (APPNOTE 4.3.16).
    if data.len() < 22 {
        return Err(bad("this is not a zip archive"));
    }
    let lowest = data.len().saturating_sub(22 + 0xFFFF);
    let end = (lowest..=data.len() - 22)
        .rev()
        .find(|&at| data[at..at + 4] == *b"PK\x05\x06")
        .ok_or_else(|| bad("this is not a zip archive"))?;
    let disk = u16_at(data, end + 4).ok_or_else(short)?;
    let cd_disk = u16_at(data, end + 6).ok_or_else(short)?;
    let mut count = u64::from(u16_at(data, end + 10).ok_or_else(short)?);
    let mut cd_size = u64::from(u32_at(data, end + 12).ok_or_else(short)?);
    let mut cd_offset = u64::from(u32_at(data, end + 16).ok_or_else(short)?);
    // ZIP64 (APPNOTE 4.3.14, 4.3.15): the locator sits just before the end
    // record and points at the ZIP64 end record with 8-byte fields.
    if end >= 20 && data[end - 20..end - 16] == *b"PK\x06\x07" {
        let at = usize::try_from(u64_at(data, end - 12).ok_or_else(short)?).map_err(|_| short())?;
        if data.get(at..at + 4) != Some(b"PK\x06\x06") {
            return Err(bad("its ZIP64 end record is missing"));
        }
        if u32_at(data, at + 16).ok_or_else(short)? != 0
            || u32_at(data, at + 20).ok_or_else(short)? != 0
        {
            return Err(bad("an archive split over several disks can't be read"));
        }
        count = u64_at(data, at + 32).ok_or_else(short)?;
        cd_size = u64_at(data, at + 40).ok_or_else(short)?;
        cd_offset = u64_at(data, at + 48).ok_or_else(short)?;
    } else if disk != 0 || cd_disk != 0 {
        // ZIP-5: a spanned or split archive needs its other parts.
        return Err(bad("an archive split over several disks can't be read"));
    }
    let start = usize::try_from(cd_offset).map_err(|_| short())?;
    let stop = start
        .checked_add(usize::try_from(cd_size).map_err(|_| short())?)
        .ok_or_else(short)?;
    if stop > data.len() {
        return Err(short());
    }
    let mut out = Vec::new();
    let mut at = start;
    // Each header is at least 46 bytes, so a claimed count beyond that is
    // damage, not a reason to loop.
    let count = count.min((cd_size / 46) + 1);
    for _ in 0..count {
        if data.get(at..at + 4) != Some(b"PK\x01\x02") {
            return Err(bad("its central directory is damaged"));
        }
        let flags = u16_at(data, at + 8).ok_or_else(short)?;
        let method = u16_at(data, at + 10).ok_or_else(short)?;
        let crc32 = u32_at(data, at + 16).ok_or_else(short)?;
        let mut compressed_size = u64::from(u32_at(data, at + 20).ok_or_else(short)?);
        let mut size = u64::from(u32_at(data, at + 24).ok_or_else(short)?);
        let name_len = usize::from(u16_at(data, at + 28).ok_or_else(short)?);
        let extra_len = usize::from(u16_at(data, at + 30).ok_or_else(short)?);
        let comment_len = usize::from(u16_at(data, at + 32).ok_or_else(short)?);
        let start_disk = u16_at(data, at + 34).ok_or_else(short)?;
        let mut local_header = u64::from(u32_at(data, at + 42).ok_or_else(short)?);
        let name_bytes = data.get(at + 46..at + 46 + name_len).ok_or_else(short)?;
        let extra = data
            .get(at + 46 + name_len..at + 46 + name_len + extra_len)
            .ok_or_else(short)?;
        // The ZIP64 extra field (id 1, APPNOTE 4.5.3) holds, in order, the
        // values whose 4-byte fields are all ones.
        let mut e = 0;
        while e + 4 <= extra.len() {
            let id = u16_at(extra, e).ok_or_else(short)?;
            let len = usize::from(u16_at(extra, e + 2).ok_or_else(short)?);
            if id == 1 {
                let mut f = e + 4;
                for field in [&mut size, &mut compressed_size, &mut local_header] {
                    if *field == 0xFFFF_FFFF {
                        *field = u64_at(extra, f).ok_or_else(short)?;
                        f += 8;
                    }
                }
            }
            e += 4 + len;
        }
        if start_disk != 0 && start_disk != 0xFFFF {
            return Err(bad("an archive split over several disks can't be read"));
        }
        let name = entry_name(name_bytes, flags)?;
        out.push(Entry {
            name,
            method,
            crc32,
            compressed_size,
            size,
            flags,
            local_header,
        });
        at += 46 + name_len + extra_len + comment_len;
    }
    Ok(out)
}

/// An entry's name as text (APPNOTE 4.4.4 bit 11 and appendix D): UTF-8
/// when its flag says so, else IBM code page 437. A name that is valid
/// UTF-8 with no flag is read as UTF-8 too, since macOS's Archive Utility
/// writes names that way and code page 437 text is rarely valid UTF-8.
/// ZIP-6: a name that would leave the archive's folder is refused.
fn entry_name(bytes: &[u8], flags: u16) -> Result<String, XtError> {
    let name = if flags & 0x0800 != 0 {
        String::from_utf8_lossy(bytes).into_owned()
    } else {
        match std::str::from_utf8(bytes) {
            Ok(text) => text.to_string(),
            Err(_) => bytes.iter().map(|&b| cp437(b)).collect(),
        }
    };
    let unsafe_name = name.is_empty()
        || name.starts_with('/')
        || name.starts_with('\\')
        || name.contains('\0')
        || name.contains('\\')
        || name.as_bytes().get(1) == Some(&b':')
        || name.split('/').any(|part| part == "..");
    if unsafe_name {
        return Err(bad(format!(
            "an entry's name would leave the archive's folder: {name}"
        )));
    }
    Ok(name)
}

/// One byte of IBM code page 437 as a character: ASCII below 128, then the
/// accented letters, box drawing, and Greek of the original IBM PC.
fn cp437(byte: u8) -> char {
    const HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";
    if byte < 128 {
        char::from(byte)
    } else {
        HIGH.chars().nth(usize::from(byte - 128)).unwrap_or('?')
    }
}

/// One entry's bytes (ZIP-4), checked against its CRC-32. Refused with the
/// reason: encrypted (ZIP-5), a method other than stored or deflated, or
/// larger than `MAX_ENTRY_SIZE` or more compressed than deflate can be
/// (ZIP-7).
pub fn read(data: &[u8], entry: &Entry) -> Result<Vec<u8>, XtError> {
    let short = || bad(format!("{} is cut short", entry.name));
    if entry.is_encrypted() {
        return Err(bad(format!(
            "{} is encrypted and can't be read",
            entry.name
        )));
    }
    if entry.method != 0 && entry.method != 8 {
        return Err(bad(format!(
            "{} uses compression method {}; only stored and deflated entries can be read",
            entry.name, entry.method
        )));
    }
    if entry.size > MAX_ENTRY_SIZE {
        return Err(bad(format!("{} is too large to read", entry.name)));
    }
    if entry.method == 8 && entry.size > entry.compressed_size.max(1) * MAX_RATIO {
        return Err(bad(format!(
            "{} claims more than deflate can compress; it may be a zip bomb",
            entry.name
        )));
    }
    // The local header's own name and extra field can differ in length from
    // the central directory's, so its lengths are read here (APPNOTE 4.3.7).
    let at = usize::try_from(entry.local_header).map_err(|_| short())?;
    if data.get(at..at + 4) != Some(b"PK\x03\x04") {
        return Err(bad(format!("{}'s local header is missing", entry.name)));
    }
    let name_len = usize::from(u16_at(data, at + 26).ok_or_else(short)?);
    let extra_len = usize::from(u16_at(data, at + 28).ok_or_else(short)?);
    let body_start = at + 30 + name_len + extra_len;
    let body_len = usize::try_from(entry.compressed_size).map_err(|_| short())?;
    let body = data
        .get(body_start..body_start.checked_add(body_len).ok_or_else(short)?)
        .ok_or_else(short)?;
    let size = usize::try_from(entry.size).map_err(|_| short())?;
    let out = if entry.method == 0 {
        body.to_vec()
    } else {
        // The limit stops inflating at the claimed size, so a header that
        // lies about the size can't make it run on.
        miniz_oxide::inflate::decompress_to_vec_with_limit(body, size)
            .map_err(|_| bad(format!("{} is damaged", entry.name)))?
    };
    if out.len() != size || crate::crc32(&out) != entry.crc32 {
        return Err(bad(format!("{} does not match its checksum", entry.name)));
    }
    Ok(out)
}

/// The bytes of the entry with this name (a file, not a folder), or an
/// error naming it. Names match exactly, as in the archive.
pub fn read_named(data: &[u8], name: &str) -> Result<Vec<u8>, XtError> {
    let all = entries(data)?;
    let entry = all
        .iter()
        .find(|e| e.name == name && !e.is_folder())
        .ok_or_else(|| bad(format!("there is no {name} in the archive")))?;
    read(data, entry)
}

/// A zip archive of these files, by name and bytes: each deflated when that
/// makes it smaller, else stored. No times (the date fields are 1980's
/// first day), so the same files always give the same archive; names are
/// marked UTF-8. Small archives only: no ZIP64. For tests now, and later for
/// `xt package` (PKG-14).
pub fn write(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, bytes) in files {
        let packed = miniz_oxide::deflate::compress_to_vec(bytes, 6);
        let (method, body): (u16, &[u8]) = if packed.len() < bytes.len() {
            (8, &packed)
        } else {
            (0, bytes)
        };
        let crc = crate::crc32(bytes);
        let offset = out.len() as u32;
        let common = |v: &mut Vec<u8>| {
            v.extend(20u16.to_le_bytes()); // version needed: 2.0, deflate
            v.extend(0x0800u16.to_le_bytes()); // UTF-8 names
            v.extend(method.to_le_bytes());
            v.extend(0u16.to_le_bytes()); // time
            v.extend(0x0021u16.to_le_bytes()); // date: 1 January 1980
            v.extend(crc.to_le_bytes());
            v.extend((body.len() as u32).to_le_bytes());
            v.extend((bytes.len() as u32).to_le_bytes());
            v.extend((name.len() as u16).to_le_bytes());
            v.extend(0u16.to_le_bytes()); // extra field
        };
        out.extend(b"PK\x03\x04");
        common(&mut out);
        out.extend(name.as_bytes());
        out.extend(body);
        central.extend(b"PK\x01\x02");
        central.extend(20u16.to_le_bytes()); // version made by
        common(&mut central);
        central.extend(0u16.to_le_bytes()); // comment
        central.extend(0u16.to_le_bytes()); // disk
        central.extend(0u16.to_le_bytes()); // internal attributes
        central.extend(0u32.to_le_bytes()); // external attributes
        central.extend(offset.to_le_bytes());
        central.extend(name.as_bytes());
    }
    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    out.extend(central);
    out.extend(b"PK\x05\x06");
    out.extend(0u16.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out.extend((files.len() as u16).to_le_bytes());
    out.extend((files.len() as u16).to_le_bytes());
    out.extend(cd_size.to_le_bytes());
    out.extend(cd_offset.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(data: &[u8]) -> Vec<String> {
        entries(data).unwrap().into_iter().map(|e| e.name).collect()
    }

    #[test]
    fn written_archives_list_and_read_back() {
        // ZIP-4: stored and deflated entries, folders, and an empty file.
        let text = "manifest ".repeat(100);
        let data = write(&[
            ("manifest.xml", text.as_bytes()),
            ("support/", b""),
            ("support/icon.png", &[0x89, b'P', b'N', b'G']),
            ("empty.txt", b""),
        ]);
        assert!(is_zip(&data));
        assert_eq!(
            names(&data),
            ["manifest.xml", "support/", "support/icon.png", "empty.txt"]
        );
        let all = entries(&data).unwrap();
        assert_eq!(all[0].method, 8, "repetitive text is deflated");
        assert_eq!(all[2].method, 0, "four bytes are stored");
        assert!(all[1].is_folder());
        assert_eq!(read_named(&data, "manifest.xml").unwrap(), text.as_bytes());
        assert_eq!(read_named(&data, "support/icon.png").unwrap(), b"\x89PNG");
        assert_eq!(read_named(&data, "empty.txt").unwrap(), b"");
        assert!(read_named(&data, "nothing")
            .unwrap_err()
            .message
            .contains("there is no nothing"));
        assert_eq!(entries(&write(&[])).unwrap(), Vec::new());
    }

    #[test]
    fn a_comment_after_the_end_record_is_skipped() {
        // APPNOTE 4.3.16: the end record's comment is searched past.
        let mut data = write(&[("a.txt", b"hi")]);
        let n = data.len();
        data[n - 2..].copy_from_slice(&5u16.to_le_bytes());
        data.extend(b"hello");
        assert_eq!(read_named(&data, "a.txt").unwrap(), b"hi");
    }

    #[test]
    fn a_file_from_another_writer_opens() {
        // Written by Python 3's zipfile (an independent implementation),
        // 2026-12-23: "a.txt" deflated, "dir/b.bin" stored, no UTF-8 flag.
        let zip: [u8; 217] = [
            0x50, 0x4b, 0x03, 0x04, 0x14, 0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x21, 0x00,
            0x3b, 0x7c, 0x8a, 0xdf, 0x0b, 0x00, 0x00, 0x00, 0x12, 0x00, 0x00, 0x00, 0x05, 0x00,
            0x00, 0x00, 0x61, 0x2e, 0x74, 0x78, 0x74, 0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x57, 0xc8,
            0x40, 0x90, 0x5c, 0x00, 0x50, 0x4b, 0x03, 0x04, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x21, 0x00, 0x24, 0x38, 0xb2, 0x3f, 0x04, 0x00, 0x00, 0x00, 0x04, 0x00,
            0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x64, 0x69, 0x72, 0x2f, 0x62, 0x2e, 0x62, 0x69,
            0x6e, 0x00, 0x01, 0x02, 0xff, 0x50, 0x4b, 0x01, 0x02, 0x14, 0x03, 0x14, 0x00, 0x00,
            0x00, 0x08, 0x00, 0x00, 0x00, 0x21, 0x00, 0x3b, 0x7c, 0x8a, 0xdf, 0x0b, 0x00, 0x00,
            0x00, 0x12, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x80, 0x01, 0x00, 0x00, 0x00, 0x00, 0x61, 0x2e, 0x74, 0x78, 0x74,
            0x50, 0x4b, 0x01, 0x02, 0x14, 0x03, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x21, 0x00, 0x24, 0x38, 0xb2, 0x3f, 0x04, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00,
            0x09, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x01,
            0x2e, 0x00, 0x00, 0x00, 0x64, 0x69, 0x72, 0x2f, 0x62, 0x2e, 0x62, 0x69, 0x6e, 0x50,
            0x4b, 0x05, 0x06, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x02, 0x00, 0x6a, 0x00, 0x00,
            0x00, 0x59, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        assert_eq!(names(&zip), ["a.txt", "dir/b.bin"]);
        assert_eq!(read_named(&zip, "a.txt").unwrap(), b"hello hello hello\n");
        assert_eq!(read_named(&zip, "dir/b.bin").unwrap(), [0, 1, 2, 255]);
    }

    #[test]
    fn code_page_437_names_without_the_utf8_flag() {
        // APPNOTE appendix D: 0x81 is ü, 0xE1 is ß in code page 437.
        assert_eq!(entry_name(b"gr\x81\xe1e", 0).unwrap(), "grüße");
        assert_eq!(entry_name("grüße".as_bytes(), 0x0800).unwrap(), "grüße");
        // Valid UTF-8 with no flag, as macOS writes it, stays UTF-8.
        assert_eq!(entry_name("grüße".as_bytes(), 0).unwrap(), "grüße");
        assert_eq!(cp437(0xC9), '╔');
        assert_eq!(cp437(0xFF), '\u{a0}');
        assert_eq!(cp437(0x80), 'Ç');
    }

    #[test]
    fn names_that_leave_the_folder_are_refused() {
        // ZIP-6.
        for name in ["../evil", "a/../../b", "/etc/passwd", "\\x", "C:/x", "a\\b"] {
            let data = write(&[(name, b"x")]);
            let err = entries(&data).unwrap_err().message;
            assert!(
                err.contains("would leave the archive's folder"),
                "{name}: {err}"
            );
        }
        // Two dots inside a name are fine.
        assert_eq!(names(&write(&[("a..b/c..txt", b"x")])), ["a..b/c..txt"]);
    }

    /// Change a field in both headers of a one-entry archive from `write`.
    fn patch(data: &mut [u8], local_at: usize, central_at: usize, bytes: &[u8]) {
        let cd = u32_at(data, data.len() - 6).unwrap() as usize;
        data[local_at..local_at + bytes.len()].copy_from_slice(bytes);
        data[cd + central_at..cd + central_at + bytes.len()].copy_from_slice(bytes);
    }

    #[test]
    fn encrypted_and_other_methods_are_refused_with_the_reason() {
        // ZIP-5.
        let mut data = write(&[("secret.txt", b"x")]);
        patch(&mut data, 6, 8, &0x0801u16.to_le_bytes());
        assert!(read_named(&data, "secret.txt")
            .unwrap_err()
            .message
            .contains("encrypted"));
        let mut data = write(&[("b.txt", b"x")]);
        patch(&mut data, 8, 10, &12u16.to_le_bytes()); // bzip2
        assert!(read_named(&data, "b.txt")
            .unwrap_err()
            .message
            .contains("method 12"));
        let mut data = write(&[("aes.txt", b"x")]);
        patch(&mut data, 8, 10, &99u16.to_le_bytes());
        assert!(read_named(&data, "aes.txt")
            .unwrap_err()
            .message
            .contains("encrypted"));
    }

    #[test]
    fn split_archives_are_refused() {
        // ZIP-5: the end record says the directory is on disk 1.
        let mut data = write(&[("a.txt", b"x")]);
        let n = data.len();
        data[n - 16..n - 14].copy_from_slice(&1u16.to_le_bytes());
        assert!(entries(&data)
            .unwrap_err()
            .message
            .contains("several disks"));
    }

    #[test]
    fn sizes_are_capped_and_lies_caught() {
        // ZIP-7: a claimed size past the cap or past deflate's best ratio
        // is refused before inflating; a size that doesn't match the data,
        // or a changed byte, fails the check.
        let text = "bomb".repeat(1000);
        let data = write(&[("big.txt", text.as_bytes())]);
        let compressed = entries(&data).unwrap()[0].compressed_size;
        let mut lie = data.clone();
        patch(
            &mut lie,
            22,
            24,
            &((compressed * 2000) as u32).to_le_bytes(),
        );
        assert!(read_named(&lie, "big.txt")
            .unwrap_err()
            .message
            .contains("zip bomb"));
        let mut huge = data.clone();
        patch(&mut huge, 22, 24, &0xFFFF_FFF0u32.to_le_bytes());
        assert!(read_named(&huge, "big.txt")
            .unwrap_err()
            .message
            .contains("too large"));
        let mut short = data.clone();
        patch(&mut short, 22, 24, &100u32.to_le_bytes());
        let err = read_named(&short, "big.txt").unwrap_err().message;
        assert!(err.contains("damaged") || err.contains("checksum"), "{err}");
        let mut damaged = write(&[("s.txt", b"abcdef")]);
        damaged[30 + 5] ^= 0xFF; // the first stored byte
        assert!(read_named(&damaged, "s.txt")
            .unwrap_err()
            .message
            .contains("checksum"));
    }

    #[test]
    fn not_a_zip_and_cut_short_say_so() {
        assert!(entries(b"hello").unwrap_err().message.contains("not a zip"));
        assert!(!is_zip(b"hello"));
        let data = write(&[("a.txt", b"hello hello")]);
        let cut = &data[..data.len() - 30];
        assert!(entries(cut).is_err());
    }

    #[test]
    fn zip64_end_records_are_followed() {
        // APPNOTE 4.3.14, 4.3.15: a ZIP64 end record and locator before
        // the plain end record, its counts all ones, give the directory.
        let mut data = write(&[("a.txt", b"hi")]);
        let n = data.len();
        let cd_size = u32_at(&data, n - 10).unwrap();
        let cd_offset = u32_at(&data, n - 6).unwrap();
        let mut end = data.split_off(n - 22);
        let z64 = data.len() as u64;
        data.extend(b"PK\x06\x06");
        data.extend(44u64.to_le_bytes());
        data.extend([45, 0, 45, 0]);
        data.extend(0u32.to_le_bytes());
        data.extend(0u32.to_le_bytes());
        data.extend(1u64.to_le_bytes());
        data.extend(1u64.to_le_bytes());
        data.extend(u64::from(cd_size).to_le_bytes());
        data.extend(u64::from(cd_offset).to_le_bytes());
        data.extend(b"PK\x06\x07");
        data.extend(0u32.to_le_bytes());
        data.extend(z64.to_le_bytes());
        data.extend(1u32.to_le_bytes());
        end[8..12].copy_from_slice(&[0xFF; 4]);
        end[12..20].copy_from_slice(&[0xFF; 8]);
        data.extend(end);
        assert_eq!(read_named(&data, "a.txt").unwrap(), b"hi");
    }
}
