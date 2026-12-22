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
