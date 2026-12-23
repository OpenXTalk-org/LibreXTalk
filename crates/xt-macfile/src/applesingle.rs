//! AppleSingle and AppleDouble (MAF-5): a header and a list of entries,
//! each an id, an offset, and a length. Layout from Apple's AppleSingle and
//! AppleDouble developer's note (RFC 1740) as CiderPress II's notes
//! (Apache-2.0) summarize it.

use crate::{be16, be32, MacFile};

const SINGLE: [u8; 4] = [0x00, 0x05, 0x16, 0x00];
const DOUBLE: [u8; 4] = [0x00, 0x05, 0x16, 0x07];

fn versioned(b: &[u8], magic: [u8; 4]) -> bool {
    b.len() >= 26 && b[..4] == magic && matches!(be32(b, 4), Some(0x0001_0000 | 0x0002_0000))
}

pub fn is_applesingle(b: &[u8]) -> bool {
    versioned(b, SINGLE)
}

/// An AppleDouble header file (the `._` file beside a file copied off a
/// Mac): its resource fork and type, without the data fork.
pub fn is_appledouble(b: &[u8]) -> bool {
    versioned(b, DOUBLE)
}

pub fn read(b: &[u8]) -> Result<MacFile, String> {
    let count = usize::from(be16(b, 24).ok_or("the header is cut short")?);
    let mut file = MacFile::default();
    for i in 0..count {
        let at = 26 + i * 12;
        let (Some(id), Some(off), Some(len)) = (be32(b, at), be32(b, at + 4), be32(b, at + 8))
        else {
            return Err("the list of entries is cut short".into());
        };
        let (off, len) = (off as usize, len as usize);
        let body = b
            .get(off..off + len)
            .ok_or_else(|| format!("entry {id} is cut short"))?;
        match id {
            1 => file.data = body.to_vec(),
            2 => file.rsrc = body.to_vec(),
            3 => file.name = body.to_vec(),
            // Finder info: type and creator come first.
            9 if body.len() >= 8 => {
                file.file_type.copy_from_slice(&body[..4]);
                file.creator.copy_from_slice(&body[4..8]);
            }
            _ => {}
        }
    }
    Ok(file)
}

/// One Mac file as AppleSingle bytes (MAF-18): its name (the last part of
/// it), type and creator, resource fork, and data fork, so a host can hand
/// a file it unpacked to a reader that takes wrapped files.
pub fn write(file: &MacFile) -> Vec<u8> {
    let name = file
        .name
        .rsplit(|&b| b == b':')
        .next()
        .unwrap_or(&file.name);
    let mut finder = [0u8; 32];
    finder[..4].copy_from_slice(&file.file_type);
    finder[4..8].copy_from_slice(&file.creator);
    let entries: [(u32, &[u8]); 4] = [(3, name), (9, &finder), (2, &file.rsrc), (1, &file.data)];
    let mut out = SINGLE.to_vec();
    out.extend(0x0002_0000u32.to_be_bytes());
    out.extend([0u8; 16]);
    out.extend((entries.len() as u16).to_be_bytes());
    let mut at = 26 + entries.len() * 12;
    for (id, body) in &entries {
        out.extend(id.to_be_bytes());
        out.extend((at as u32).to_be_bytes());
        out.extend((body.len() as u32).to_be_bytes());
        at += body.len();
    }
    for (_, body) in &entries {
        out.extend_from_slice(body);
    }
    out
}
