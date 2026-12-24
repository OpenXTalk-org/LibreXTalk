//! ProDOS disks (MAF-21): the Apple II's file system, on which HyperCard
//! IIGS stacks travel. A `.po` image is the disk's 512-byte blocks in
//! order; a `.2mg` image puts a 64-byte header before them.
//!
//! Layout from Apple's published ProDOS 8 Technical Reference Manual
//! (appendix B, "File Organization") and the GS/OS Reference, docs only:
//! block 2 starts the volume directory, a chain of blocks each holding
//! thirteen 39-byte entries, the first of the first block being the
//! directory's own header. A file's entry gives its storage type (how its
//! blocks are indexed), its key block, its length, its ProDOS file type,
//! and its auxiliary type. GS/OS adds files with two forks (storage type
//! 5, an "extended" file, whose key block holds a small entry for each
//! fork), and keeps names' lower-case letters in a mask in the two bytes
//! ProDOS 8 calls the version fields; the mask's order was checked on
//! Apple's HyperTalk Help disk for HyperCard IIGS. Every number is
//! little-endian.
//!
//! Each file comes back as a `MacFile`, typed as the Mac's AppleShare and
//! HFS ProDOS conventions write a ProDOS file: type `p`, the ProDOS type
//! byte, and the two bytes of the auxiliary type; creator `pdos`.

use std::collections::HashSet;

use crate::MacFile;

const BLOCK: usize = 512;
const ENTRY: usize = 39;
const PER_BLOCK: usize = 13;

fn le16(b: &[u8], at: usize) -> Option<usize> {
    Some(usize::from(*b.get(at)?) | usize::from(*b.get(at + 1)?) << 8)
}

fn le24(b: &[u8], at: usize) -> Option<usize> {
    Some(le16(b, at)? | usize::from(*b.get(at + 2)?) << 16)
}

fn le32(b: &[u8], at: usize) -> Option<usize> {
    Some(le16(b, at)? | le16(b, at + 2)? << 16)
}

/// A 2IMG image (`.2mg`): "2IMG" first, its blocks in ProDOS order when
/// the format at 0xC is 1, from the offset at 0x18 for the length at 0x1C.
fn two_img(b: &[u8]) -> Option<&[u8]> {
    if b.get(0..4) != Some(b"2IMG") || le32(b, 0x0C)? != 1 {
        return None;
    }
    let (at, len) = (le32(b, 0x18)?, le32(b, 0x1C)?);
    b.get(at..at.checked_add(len)?)
}

/// The volume's blocks: the image itself, or what a 2IMG header holds.
fn blocks(b: &[u8]) -> &[u8] {
    two_img(b).unwrap_or(b)
}

/// Is this a ProDOS disk? Block 2 must be the first block of the volume
/// directory: no block before it, a volume header (storage type 0xF), and
/// entries of 39 bytes, 13 to a block. Three independent facts, so a file
/// that only happens to look like one is very unlikely.
pub fn is_prodos(b: &[u8]) -> bool {
    let v = blocks(b);
    let Some(head) = v.get(2 * BLOCK..3 * BLOCK) else {
        return false;
    };
    le16(head, 0) == Some(0)
        && head[4] >> 4 == 0xF
        && head[4] & 0x0F != 0
        && usize::from(head[0x23]) == ENTRY
        && usize::from(head[0x24]) == PER_BLOCK
}

/// Every file on the disk, with the volume's name and its folders before
/// its name, joined with `:` as for a Mac disk.
pub fn read(b: &[u8]) -> Result<Vec<MacFile>, String> {
    let mut disk = Disk {
        v: blocks(b),
        seen: HashSet::new(),
        files: Vec::new(),
    };
    // The volume header's case mask is at 0x16 of its entry, where a
    // file's version fields would be (checked on the HyperTalk Help disk).
    let volume = name(&disk.block(2)?[4..4 + ENTRY], 0x16);
    disk.directory(2, &volume)?;
    Ok(disk.files)
}

struct Disk<'a> {
    v: &'a [u8],
    /// Directory blocks already walked: a damaged chain that loops back
    /// ends instead of running for ever.
    seen: HashSet<usize>,
    files: Vec<MacFile>,
}

impl Disk<'_> {
    fn block(&self, n: usize) -> Result<&[u8], String> {
        self.v
            .get(n * BLOCK..(n + 1) * BLOCK)
            .ok_or_else(|| format!("block {n} is past the end of the disk"))
    }

    /// One directory: its chain of blocks from `key`.
    fn directory(&mut self, key: usize, path: &[u8]) -> Result<(), String> {
        let mut next = key;
        let mut first = true;
        while next != 0 {
            if !self.seen.insert(next) {
                return Err("a directory's blocks loop back on themselves".into());
            }
            let b = self.block(next)?.to_vec();
            for i in 0..PER_BLOCK {
                // The directory's own header, not a file.
                if first && i == 0 {
                    continue;
                }
                let e = &b[4 + i * ENTRY..4 + (i + 1) * ENTRY];
                self.entry(e, path)?;
            }
            first = false;
            next = le16(&b, 2).unwrap_or(0);
        }
        Ok(())
    }

    fn entry(&mut self, e: &[u8], path: &[u8]) -> Result<(), String> {
        let storage = e[0] >> 4;
        if storage == 0 {
            return Ok(()); // an empty or deleted entry
        }
        let name = name(e, 0x1C);
        let mut full = path.to_vec();
        if !full.is_empty() {
            full.push(b':');
        }
        full.extend_from_slice(&name);
        let key = le16(e, 0x11).unwrap_or(0);
        if storage == 0xD {
            return self.directory(key, &full);
        }
        let (data, rsrc) = match storage {
            1..=3 => (
                self.fork(storage, key, le24(e, 0x15).unwrap_or(0))?,
                Vec::new(),
            ),
            // MAF-21: a file with two forks; its key block holds an entry
            // for the data fork at 0 and one for the resource fork at 256,
            // each its storage type, key block, and length (at 5).
            5 => {
                let k = self.block(key)?.to_vec();
                let fork = |at: usize| {
                    (
                        k[at],
                        le16(&k, at + 1).unwrap_or(0),
                        le24(&k, at + 5).unwrap_or(0),
                    )
                };
                let (ds, dk, dl) = fork(0);
                let (rs, rk, rl) = fork(256);
                (self.fork(ds, dk, dl)?, self.fork(rs, rk, rl)?)
            }
            // Storage type 4 is a Pascal area, which holds no ProDOS file.
            _ => return Ok(()),
        };
        let aux = le16(e, 0x1F).unwrap_or(0);
        self.files.push(MacFile {
            name: full,
            file_type: [b'p', e[0x10], (aux >> 8) as u8, aux as u8],
            creator: *b"pdos",
            data,
            rsrc,
        });
        Ok(())
    }

    /// A fork's bytes: a seedling is one block, a sapling an index block of
    /// up to 256 blocks, a tree a master index of up to 128 index blocks.
    /// An index's block numbers are split, low bytes in its first half,
    /// high bytes in its second. A block number of 0 is a hole of zeros.
    fn fork(&self, storage: u8, key: usize, len: usize) -> Result<Vec<u8>, String> {
        // A ProDOS file is at most 16 MB long.
        if len > 0xFF_FFFF {
            return Err("a file's length is impossible".into());
        }
        let mut list = Vec::new();
        match storage {
            0 => return Ok(Vec::new()),
            1 => list.push(key),
            2 => self.index(key, &mut list)?,
            3 => {
                let master = self.block(key)?;
                for i in 0..128 {
                    let n = usize::from(master[i]) | usize::from(master[256 + i]) << 8;
                    if n == 0 {
                        list.extend([0; 256]);
                    } else {
                        self.index(n, &mut list)?;
                    }
                    if list.len() * BLOCK >= len {
                        break;
                    }
                }
            }
            _ => return Err(format!("a fork has an unknown storage type ({storage})")),
        }
        let mut out = Vec::with_capacity(len);
        for n in list {
            if out.len() >= len {
                break;
            }
            if n == 0 {
                out.extend([0; BLOCK]);
            } else {
                out.extend_from_slice(self.block(n)?);
            }
        }
        if out.len() < len {
            return Err("a file is longer than its blocks".into());
        }
        out.truncate(len);
        Ok(out)
    }

    fn index(&self, key: usize, list: &mut Vec<usize>) -> Result<(), String> {
        let b = self.block(key)?;
        list.extend((0..256).map(|i| usize::from(b[i]) | usize::from(b[256 + i]) << 8));
        Ok(())
    }
}

/// An entry's name. ProDOS keeps names in capitals; GS/OS keeps the case
/// in a 16-bit number, at `mask_at` (0x1C for a file): when its top bit is set, bit 14 says the
/// first letter is lower case, bit 13 the second, and so on (checked on
/// Apple's HyperTalk Help disk, whose stack reads "HyperTalkHelp").
fn name(e: &[u8], mask_at: usize) -> Vec<u8> {
    let len = usize::from(e[0] & 0x0F);
    let mut name = e[1..1 + len].to_vec();
    let mask = le16(e, mask_at).unwrap_or(0);
    if mask & 0x8000 != 0 {
        for (i, c) in name.iter_mut().enumerate() {
            if mask & (0x4000 >> i) != 0 {
                c.make_ascii_lowercase();
            }
        }
    }
    name
}
