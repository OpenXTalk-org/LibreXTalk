//! BinHex 4.0 (MAF-6), from RFC 1741's appendix: text of 64 characters a
//! line between two colons, six bits a character; under that a run-length
//! code with 0x90 as its marker; under that a header, the data fork, and
//! the resource fork, each followed by a CRC.

use crate::{be16, be32, crc_xmodem, four, MacFile};

const MARK: &[u8] = b"(This file must be converted with BinHex";

/// The 64 characters, in the order of their values. RFC 1741 prints a space
/// after `-`; it isn't one of them (the count is 64 without it).
const CHARS: &[u8; 64] = b"!\"#$%&'()*+,-012345689@ABCDEFGHIJKLMNPQRSTUVXYZ[`abcdefhijklmpqr";

/// A BinHex file says so in a line of its own before the encoded part;
/// mail and news headers may come first, so the first few kilobytes are
/// searched.
pub fn is_binhex(b: &[u8]) -> bool {
    start(b).is_some()
}

/// Where the encoded characters begin: just after the colon that starts a
/// line, after the comment line.
fn start(b: &[u8]) -> Option<usize> {
    let head = &b[..b.len().min(8192)];
    let mark = head.windows(MARK.len()).position(|w| w == MARK)?;
    let mut i = mark + MARK.len();
    while i < b.len() {
        if b[i] == b':' && (b[i - 1] == b'\n' || b[i - 1] == b'\r') {
            return Some(i + 1);
        }
        i += 1;
    }
    None
}

pub fn read(b: &[u8]) -> Result<MacFile, String> {
    let from = start(b).ok_or("no encoded part after the BinHex line")?;
    let mut value = [0xffu8; 256];
    for (i, &c) in CHARS.iter().enumerate() {
        value[usize::from(c)] = i as u8;
    }
    // Six bits a character into bytes.
    let mut packed = Vec::with_capacity(b.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    let mut ended = false;
    for &c in &b[from..] {
        if c == b':' {
            ended = true;
            break;
        }
        if c.is_ascii_whitespace() {
            continue;
        }
        let v = value[usize::from(c)];
        if v == 0xff {
            return Err(format!(
                "a character BinHex doesn't use: {:?}",
                char::from(c)
            ));
        }
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            packed.push((acc >> bits) as u8);
        }
    }
    if !ended {
        return Err("the encoded part has no closing colon: the file is cut short".into());
    }
    let raw = unrun(&packed);
    // The header: name, version, type, creator, flags, the two lengths.
    let name_len = usize::from(*raw.first().ok_or("nothing encoded")?);
    let h = 1 + name_len;
    let short = || "the header is cut short".to_string();
    let name = raw.get(1..h).ok_or_else(short)?.to_vec();
    let file_type = four(&raw, h + 1).ok_or_else(short)?;
    let creator = four(&raw, h + 5).ok_or_else(short)?;
    let data_len = be32(&raw, h + 11).ok_or_else(short)? as usize;
    let rsrc_len = be32(&raw, h + 15).ok_or_else(short)? as usize;
    let header_end = h + 19;
    check(&raw, 0, header_end, "header")?;
    let data_at = header_end + 2;
    let data = raw
        .get(data_at..data_at + data_len)
        .ok_or("the data fork is cut short")?
        .to_vec();
    check(&raw, data_at, data_at + data_len, "data fork")?;
    let rsrc_at = data_at + data_len + 2;
    let rsrc = raw
        .get(rsrc_at..rsrc_at + rsrc_len)
        .ok_or("the resource fork is cut short")?
        .to_vec();
    check(&raw, rsrc_at, rsrc_at + rsrc_len, "resource fork")?;
    Ok(MacFile {
        name,
        file_type,
        creator,
        data,
        rsrc,
    })
}

/// Each part's CRC follows it. A wrong one means the text was changed on
/// the way (a mailer rewrapping lines, say): the file is refused rather than
/// opened damaged.
fn check(raw: &[u8], from: usize, to: usize, what: &str) -> Result<(), String> {
    let stored = be16(raw, to).ok_or_else(|| format!("the {what}'s check is cut short"))?;
    if crc_xmodem(&raw[from..to]) != stored {
        return Err(format!(
            "the {what} doesn't match its check: the file was damaged on the way"
        ));
    }
    Ok(())
}

/// The run-length code: 0x90 then a count repeats the byte before it, the
/// count including that byte; 0x90 then 0 is a 0x90.
pub(crate) fn unrun(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == 0x90 && i + 1 < b.len() {
            let n = b[i + 1];
            i += 2;
            if n == 0 {
                out.push(0x90);
            } else if let Some(&last) = out.last() {
                for _ in 1..n {
                    out.push(last);
                }
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// A BinHex 4.0 file, for tests. No run-length coding is needed to be
/// valid, except that a 0x90 byte is written as 0x90 0.
#[cfg(test)]
pub fn write(file: &MacFile) -> Vec<u8> {
    let mut raw = vec![file.name.len() as u8];
    raw.extend_from_slice(&file.name);
    raw.push(0);
    raw.extend_from_slice(&file.file_type);
    raw.extend_from_slice(&file.creator);
    raw.extend_from_slice(&[0, 0]);
    raw.extend_from_slice(&(file.data.len() as u32).to_be_bytes());
    raw.extend_from_slice(&(file.rsrc.len() as u32).to_be_bytes());
    for part in [None, Some(&file.data), Some(&file.rsrc)] {
        if let Some(p) = part {
            raw.extend_from_slice(p);
        }
        let from = match part {
            None => 0,
            Some(p) => raw.len() - p.len(),
        };
        let crc = crc_xmodem(&raw[from..]);
        raw.extend_from_slice(&crc.to_be_bytes());
    }
    let mut coded = Vec::new();
    for &c in &raw {
        coded.push(c);
        if c == 0x90 {
            coded.push(0);
        }
    }
    let mut text =
        b"Some mail header\r\n(This file must be converted with BinHex 4.0)\r\n:".to_vec();
    let (mut acc, mut bits, mut col) = (0u32, 0u32, 1);
    let emit = |v: u32, text: &mut Vec<u8>, col: &mut usize| {
        text.push(CHARS[v as usize]);
        *col += 1;
        if *col == 64 {
            text.extend_from_slice(b"\r\n");
            *col = 0;
        }
    };
    for &c in &coded {
        acc = (acc << 8) | u32::from(c);
        bits += 8;
        while bits >= 6 {
            bits -= 6;
            emit((acc >> bits) & 63, &mut text, &mut col);
        }
    }
    if bits > 0 {
        emit((acc << (6 - bits)) & 63, &mut text, &mut col);
    }
    text.extend_from_slice(b":\r\n");
    text
}
