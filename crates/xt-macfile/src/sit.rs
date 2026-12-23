//! StuffIt 1.5 archives (MAF-14 to MAF-17): a 22-byte header, then for
//! each file a 112-byte header followed by its compressed resource fork and
//! data fork; folders are entries 32 (start) and 33 (end) around their
//! files. Layout from the StuffIt 1.5 User's Guide as CiderPress II's
//! StuffIt notes (Apache-2.0) give it.
//!
//! Methods read: 0 (stored), 1 (RLE90), 2 (LZC: Unix `compress` 4.0's LZW,
//! 14-bit codes, without its 3-byte header), and 3 (PackIt's Huffman), from
//! CiderPress II's notes and its PackIt Huffman decoder. Method 13
//! (LZ+Huffman, StuffIt 3 and later) and 15 (Arsenic, StuffIt 5) are only
//! described by readers we may not read (The Unarchiver, LGPL, whose
//! tables CiderPress II copies), so a fork in them is noted, not opened
//! (MAF-2, MAF-17).

use crate::{be16, be32, four, pstring, MacFile};

const START_FOLDER: u8 = 32;
const END_FOLDER: u8 = 33;
const ENCRYPTED: u8 = 16;

/// A StuffIt 1.5 archive: "SIT!" and, at byte 10, "rLau". StuffIt 5's
/// archives start with a line of text instead and are noted.
pub fn is_sit(b: &[u8]) -> bool {
    (b.len() >= 22 && &b[..4] == b"SIT!" && &b[10..14] == b"rLau") || is_sit5(b)
}

/// MAF-18 (maintainer, 2026-12-22): whether an archive needs a tool of
/// the user's own to open: StuffIt 5, or an entry packed with a method this
/// crate doesn't read (13, LZ+Huffman, and 15, Arsenic, among them). No
/// permissive description of those exists, so the host may hand the file
/// to an extractor the user installed (as HyperZebra runs StuffIt
/// Expander); the engine itself never does.
pub fn needs_outside_tool(b: &[u8]) -> bool {
    if is_sit5(b) {
        return true;
    }
    let end = (be32(b, 6).unwrap_or(0) as usize).clamp(22, b.len());
    let mut pos = 22;
    while pos + 112 <= end {
        let h = &b[pos..pos + 112];
        let (rsrc_method, data_method) = (h[0], h[1]);
        if data_method == START_FOLDER || data_method == END_FOLDER {
            pos += 112;
            continue;
        }
        if [rsrc_method, data_method]
            .iter()
            .any(|m| (m & !ENCRYPTED) > 3)
        {
            return true;
        }
        let (Some(rsrc_packed), Some(data_packed)) = (be32(h, 0x5c), be32(h, 0x60)) else {
            return false;
        };
        pos += 112 + rsrc_packed as usize + data_packed as usize;
    }
    false
}

fn is_sit5(b: &[u8]) -> bool {
    b.starts_with(b"StuffIt (c)1997-")
}

/// The files an archive holds, with notes on forks it couldn't open.
pub fn read(b: &[u8]) -> Result<(Vec<MacFile>, Vec<String>), String> {
    if is_sit5(b) {
        return Err("StuffIt 5 archives aren't read yet".into());
    }
    let end = (be32(b, 6).unwrap_or(0) as usize).clamp(22, b.len());
    let mut pos = 22;
    let mut folders: Vec<Vec<u8>> = Vec::new();
    let mut files = Vec::new();
    let mut notes = Vec::new();
    while pos + 112 <= end {
        let h = &b[pos..pos + 112];
        let (rsrc_method, data_method) = (h[0], h[1]);
        let name = pstring(h, 2, 63).unwrap_or_default();
        let short = || "an entry's header is cut short".to_string();
        if data_method == START_FOLDER {
            folders.push(name);
            pos += 112;
            continue;
        }
        if data_method == END_FOLDER {
            folders.pop();
            pos += 112;
            continue;
        }
        let rsrc_len = be32(h, 0x54).ok_or_else(short)? as usize;
        let data_len = be32(h, 0x58).ok_or_else(short)? as usize;
        let rsrc_packed = be32(h, 0x5c).ok_or_else(short)? as usize;
        let data_packed = be32(h, 0x60).ok_or_else(short)? as usize;
        let rsrc_at = pos + 112;
        let data_at = rsrc_at + rsrc_packed;
        let next = data_at + data_packed;
        if next > b.len() {
            return Err("the archive is cut short".into());
        }
        let mut path: Vec<u8> = folders
            .iter()
            .flat_map(|f| f.iter().copied().chain(*b":"))
            .collect();
        path.extend_from_slice(&name);
        let shown = crate::show(&path);
        let mut fork = |method: u8, packed: &[u8], len: usize, crc: u16, what: &str| -> Vec<u8> {
            match expand(method, packed, len) {
                Ok(out) if crc16_arc(&out) == crc => out,
                Ok(_) => {
                    notes.push(format!("{shown}: its {what} doesn't match its check"));
                    Vec::new()
                }
                Err(e) => {
                    notes.push(format!("{shown}: its {what} isn't read: {e}"));
                    Vec::new()
                }
            }
        };
        let rsrc = fork(
            rsrc_method,
            &b[rsrc_at..data_at],
            rsrc_len,
            be16(h, 0x64).ok_or_else(short)?,
            "resource fork",
        );
        let data = fork(
            data_method,
            &b[data_at..next],
            data_len,
            be16(h, 0x66).ok_or_else(short)?,
            "data fork",
        );
        files.push(MacFile {
            name: path,
            file_type: four(h, 0x42).ok_or_else(short)?,
            creator: four(h, 0x46).ok_or_else(short)?,
            data,
            rsrc,
        });
        pos = next;
    }
    Ok((files, notes))
}

/// One fork's bytes, by its method (MAF-15).
fn expand(method: u8, packed: &[u8], len: usize) -> Result<Vec<u8>, String> {
    if len == 0 {
        return Ok(Vec::new());
    }
    if method & ENCRYPTED != 0 {
        return Err("it is encrypted".into());
    }
    let out = match method {
        0 => packed.to_vec(),
        1 => rle90(packed),
        2 => lzc(packed, 14),
        3 => huffman(packed, len)?,
        13 => return Err("method 13 (LZ+Huffman) isn't supported yet".into()),
        15 => return Err("method 15 (Arsenic) isn't supported yet".into()),
        n => return Err(format!("method {n} isn't supported yet")),
    };
    if out.len() < len {
        return Err("its data is cut short".into());
    }
    Ok(out[..len].to_vec())
}

/// RLE90: 0x90 then a count repeats the byte before it, the count
/// including that byte; 0x90 then 0 is a 0x90. The same code as BinHex's.
fn rle90(b: &[u8]) -> Vec<u8> {
    crate::binhex::unrun(b)
}

/// LZC (MAF-16): Unix `compress` 4.0's LZW, in block mode, as StuffIt
/// writes it: codes from 9 bits up to `max_bits`, least significant bit
/// first, read in groups of eight codes; a group is cut short when the code
/// width grows or the table is cleared (code 256), so the next code starts
/// a new group.
pub(crate) fn lzc(b: &[u8], max_bits: u32) -> Vec<u8> {
    const CLEAR: usize = 256;
    let max_max = 1usize << max_bits;
    let mut prefix = vec![0usize; max_max];
    let suffix_init: Vec<u8> = (0..max_max).map(|i| i as u8).collect();
    let mut suffix = suffix_init;
    let mut codes = Codes {
        b,
        max_bits,
        max_max,
        bits: 9,
        max_code: 511,
        clear: false,
        next: 0,
        start: 0,
        size: 0,
        offset: 0,
    };
    let mut out = Vec::with_capacity(b.len() * 3);
    let mut stack = Vec::new();
    let mut free = CLEAR + 1;
    let Some(first) = codes.next(free) else {
        return out;
    };
    let (mut old, mut fin) = (first, first as u8);
    out.push(fin);
    while let Some(mut code) = codes.next(free) {
        if code == CLEAR {
            codes.clear = true;
            free = CLEAR;
            match codes.next(free) {
                Some(c) => code = c,
                None => break,
            }
        }
        let incode = code;
        if code >= free {
            // The code being defined now (KwKwK).
            stack.push(fin);
            code = old;
        }
        while code >= CLEAR {
            if code >= max_max || stack.len() > max_max {
                return out; // damaged: stop with what was read
            }
            stack.push(suffix[code]);
            code = prefix[code];
        }
        fin = suffix[code];
        stack.push(fin);
        out.extend(stack.drain(..).rev());
        if free < max_max {
            prefix[free] = old;
            suffix[free] = fin;
            free += 1;
        }
        old = incode;
    }
    out
}

/// LZC's codes, read as `compress` 4.0 reads them: a buffer of `bits`
/// bytes holds eight codes; it is refilled when used up, when the table
/// grows past the width (one bit more), or after a clear (back to 9).
struct Codes<'a> {
    b: &'a [u8],
    max_bits: u32,
    max_max: usize,
    bits: u32,
    max_code: usize,
    clear: bool,
    /// The next unread byte, and the buffer's first byte, usable bits, and
    /// the bits used.
    next: usize,
    start: usize,
    size: usize,
    offset: usize,
}

impl Codes<'_> {
    fn next(&mut self, free: usize) -> Option<usize> {
        if self.clear || self.offset >= self.size || free > self.max_code {
            if free > self.max_code {
                self.bits += 1;
                self.max_code = if self.bits == self.max_bits {
                    self.max_max
                } else {
                    (1 << self.bits) - 1
                };
            }
            if self.clear {
                self.bits = 9;
                self.max_code = 511;
                self.clear = false;
            }
            let bits = self.bits as usize;
            let take = bits.min(self.b.len().saturating_sub(self.next));
            if take * 8 < bits {
                return None;
            }
            self.start = self.next;
            self.next += take;
            self.offset = 0;
            // As compress counts it: the last code must fit whole.
            self.size = take * 8 - (bits - 1);
        }
        let mut code = 0usize;
        for i in 0..self.bits as usize {
            let bit = self.offset + i;
            let byte = self.b[self.start + bit / 8];
            code |= usize::from((byte >> (bit % 8)) & 1) << i;
        }
        self.offset += self.bits as usize;
        Some(code)
    }
}

/// PackIt's Huffman code (method 3): the tree, depth first (1 then a byte
/// for a leaf, 0 then the left and right trees), then the codes, high bit
/// first, 0 to the left; no end mark, so `len` bytes are read.
fn huffman(b: &[u8], len: usize) -> Result<Vec<u8>, String> {
    struct Bits<'a> {
        b: &'a [u8],
        at: usize,
    }
    impl Bits<'_> {
        fn bit(&mut self) -> Result<usize, String> {
            let byte = self.b.get(self.at / 8).ok_or("its data is cut short")?;
            let bit = (byte >> (7 - self.at % 8)) & 1;
            self.at += 1;
            Ok(usize::from(bit))
        }
    }
    // Nodes: a leaf's byte, or its two children's places.
    enum Node {
        Leaf(u8),
        Pair(usize, usize),
    }
    fn tree(bits: &mut Bits, nodes: &mut Vec<Node>, depth: usize) -> Result<usize, String> {
        if depth > 256 || nodes.len() > 511 {
            return Err("its code tree is damaged".into());
        }
        if bits.bit()? == 1 {
            let mut v = 0u8;
            for _ in 0..8 {
                v = (v << 1) | bits.bit()? as u8;
            }
            nodes.push(Node::Leaf(v));
            return Ok(nodes.len() - 1);
        }
        let place = nodes.len();
        nodes.push(Node::Pair(0, 0));
        let left = tree(bits, nodes, depth + 1)?;
        let right = tree(bits, nodes, depth + 1)?;
        nodes[place] = Node::Pair(left, right);
        Ok(place)
    }
    let mut bits = Bits { b, at: 0 };
    let mut nodes = Vec::new();
    let top = tree(&mut bits, &mut nodes, 0)?;
    let mut out = Vec::with_capacity(len);
    while out.len() < len {
        let mut n = top;
        loop {
            match nodes[n] {
                Node::Leaf(v) => {
                    out.push(v);
                    break;
                }
                Node::Pair(l, r) => n = if bits.bit()? == 0 { l } else { r },
            }
        }
    }
    Ok(out)
}

/// CRC-16/ARC (polynomial 0xA001 reflected, starting at zero), StuffIt's
/// check on each fork.
pub(crate) fn crc16_arc(bytes: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &byte in bytes {
        crc ^= u16::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xA001
            } else {
                crc >> 1
            };
        }
    }
    crc
}
