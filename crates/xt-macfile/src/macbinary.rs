//! MacBinary I, II, and III (MAF-4): a 128-byte header, then the data fork
//! and the resource fork, each padded to 128 bytes. Layout from CiderPress
//! II's MacBinary notes (Apache-2.0), which follow the three published
//! MacBinary standards.

use crate::{be16, be32, crc_xmodem, four, pstring, MacFile};

const HEADER: usize = 128;

fn padded(len: usize) -> usize {
    len.div_ceil(HEADER) * HEADER
}

/// MacBinary has no signature until version III, so the header is checked
/// field by field: version 0, the zero bytes the standard requires, a name
/// of 1 to 63 bytes, forks that fit in the file, and, when present, the
/// MacBinary II CRC or the III signature.
pub fn is_macbinary(b: &[u8]) -> bool {
    if b.len() < HEADER || b[0] != 0 || b[0x4a] != 0 || b[0x52] != 0 {
        return false;
    }
    let name_len = usize::from(b[1]);
    if !(1..=63).contains(&name_len) {
        return false;
    }
    let (Some(data), Some(rsrc)) = (be32(b, 0x53), be32(b, 0x57)) else {
        return false;
    };
    let (data, rsrc) = (data as usize, rsrc as usize);
    if data > 0x7fff_ffff || rsrc > 0x00ff_ffff {
        return false;
    }
    // The last fork may be unpadded.
    let end = if rsrc > 0 {
        HEADER + padded(data) + rsrc
    } else {
        HEADER + data
    };
    if end > b.len() {
        return false;
    }
    if &b[0x66..0x6a] == b"mBIN" {
        return true;
    }
    let crc_ok = be16(b, 0x7c) == Some(crc_xmodem(&b[..0x7c]));
    if crc_ok && b[0x7a] >= 0x81 {
        return true;
    }
    // MacBinary I: what II and III added must be zero, which gives enough
    // zero bytes that text or a picture won't pass.
    b[0x65..0x80].iter().all(|&x| x == 0)
        && b[2..2 + name_len].iter().all(|&c| c >= 0x20 && c != b':')
}

pub fn read(b: &[u8]) -> Result<MacFile, String> {
    let bad = || "the MacBinary header is damaged".to_string();
    let name = pstring(b, 1, 63).ok_or_else(bad)?;
    let data_len = be32(b, 0x53).ok_or_else(bad)? as usize;
    let rsrc_len = be32(b, 0x57).ok_or_else(bad)? as usize;
    // A secondary header (never used in practice) is skipped, rounded up.
    let extra = padded(usize::from(be16(b, 0x78).unwrap_or(0)));
    let data_at = HEADER + extra;
    let data = b
        .get(data_at..data_at + data_len)
        .ok_or("the data fork is cut short")?
        .to_vec();
    let rsrc_at = data_at + padded(data_len);
    let rsrc = b
        .get(rsrc_at..rsrc_at + rsrc_len)
        .ok_or("the resource fork is cut short")?
        .to_vec();
    Ok(MacFile {
        name,
        file_type: four(b, 0x41).ok_or_else(bad)?,
        creator: four(b, 0x45).ok_or_else(bad)?,
        data,
        rsrc,
    })
}

/// A MacBinary II file holding this one, for saving a file a Mac (or an
/// emulator) can open with its type and resource fork (MAF-4).
pub fn write(file: &MacFile) -> Vec<u8> {
    let mut h = vec![0u8; HEADER];
    let name = &file.name[..file.name.len().min(63)];
    h[1] = name.len() as u8;
    h[2..2 + name.len()].copy_from_slice(name);
    h[0x41..0x45].copy_from_slice(&file.file_type);
    h[0x45..0x49].copy_from_slice(&file.creator);
    h[0x53..0x57].copy_from_slice(&(file.data.len() as u32).to_be_bytes());
    h[0x57..0x5b].copy_from_slice(&(file.rsrc.len() as u32).to_be_bytes());
    h[0x7a] = 0x81;
    h[0x7b] = 0x81;
    let crc = crc_xmodem(&h[..0x7c]);
    h[0x7c..0x7e].copy_from_slice(&crc.to_be_bytes());
    let mut out = h;
    out.extend_from_slice(&file.data);
    out.resize(HEADER + padded(file.data.len()), 0);
    out.extend_from_slice(&file.rsrc);
    out.resize(out.len() + padded(file.rsrc.len()) - file.rsrc.len(), 0);
    out
}
