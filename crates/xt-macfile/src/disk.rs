//! Disk images (MAF-10 to MAF-13): DiskCopy 4.2 images of floppies, disks
//! with an Apple partition map (hard disks and CD-ROMs), and the HFS volumes
//! inside them. Layouts from CiderPress II's DiskCopy, APM, and HFS notes
//! (Apache-2.0), which follow Inside Macintosh: Files (chapter 2) and
//! Devices (chapter 3).
//!
//! Only reading is needed: every file on the volume, with its path, type,
//! creator, and both forks. The catalog's leaf nodes are walked in their
//! chain, which visits every record once without the index nodes; a file
//! with more than three extents finds the rest in the extents overflow
//! file.

use std::collections::{HashMap, HashSet};

use crate::{be16, be32, four, pstring, MacFile};

const BLOCK: usize = 512;
const HFS: u16 = 0x4244; // "BD"
const MFS: u16 = 0xD2D7;
const HFS_PLUS: u16 = 0x482B; // "H+"

/// A DiskCopy 4.2 image: a 84-byte header whose private word is 0x0100,
/// then the disk's blocks, then their tags.
pub fn is_diskcopy(b: &[u8]) -> bool {
    let (Some(data), Some(tags)) = (be32(b, 0x40), be32(b, 0x44)) else {
        return false;
    };
    be16(b, 0x52) == Some(0x0100)
        && b[0] <= 63
        && data > 0
        && (data as usize).is_multiple_of(BLOCK)
        && tags.is_multiple_of(12)
        && 0x54 + data as usize <= b.len()
}

/// A bare volume (`.dsk`, `.hfs`, an `.img` without a header): the master
/// directory block's signature at byte 1024. A disk with a partition map
/// starts with "ER", its partitions' entries with "PM".
pub fn is_volume(b: &[u8]) -> bool {
    matches!(be16(b, 2 * BLOCK), Some(HFS | MFS | HFS_PLUS))
        || (be16(b, 0) == Some(0x4552) && be16(b, BLOCK) == Some(0x504D))
}

/// The files on a DiskCopy image's disk.
pub fn read_diskcopy(b: &[u8]) -> Result<Vec<MacFile>, String> {
    let size = be32(b, 0x40).ok_or("the DiskCopy header is cut short")? as usize;
    read_volume(&b[0x54..0x54 + size])
}

/// The files on a disk: its HFS volume, or each HFS partition of its map.
pub fn read_volume(b: &[u8]) -> Result<Vec<MacFile>, String> {
    if be16(b, 0) == Some(0x4552) && be16(b, BLOCK) == Some(0x504D) {
        return read_partitions(b);
    }
    match be16(b, 2 * BLOCK) {
        Some(HFS) => Hfs::open(b)?.files(),
        Some(MFS) => {
            Err("this disk uses the first Mac file system (MFS), which isn't read yet".into())
        }
        Some(HFS_PLUS) => Err("this disk uses Mac OS Extended (HFS+), which isn't read yet".into()),
        _ => Err("this disk image holds no Mac volume".into()),
    }
}

/// MAF-11: each partition whose type is Apple_HFS, in map order. The map's
/// blocks are 512 bytes whatever the device's were.
fn read_partitions(b: &[u8]) -> Result<Vec<MacFile>, String> {
    let count = be32(b, BLOCK + 4).unwrap_or(0).min(256) as usize;
    let mut files = Vec::new();
    let mut found = false;
    for i in 0..count {
        let at = BLOCK * (1 + i);
        if be16(b, at) != Some(0x504D) {
            break;
        }
        let kind = b.get(at + 0x30..at + 0x50).unwrap_or(&[]);
        let kind: Vec<u8> = kind.iter().copied().take_while(|&c| c != 0).collect();
        if !kind.eq_ignore_ascii_case(b"Apple_HFS") {
            continue;
        }
        let start = be32(b, at + 8).unwrap_or(0) as usize * BLOCK;
        let len = be32(b, at + 12).unwrap_or(0) as usize * BLOCK;
        let end = (start + len).min(b.len());
        if start >= end {
            continue;
        }
        found = true;
        files.extend(read_volume(&b[start..end])?);
    }
    if !found {
        return Err("this disk's partition map has no Mac (HFS) volume".into());
    }
    Ok(files)
}

/// An extent: a first allocation block and how many.
type Extents = [(u16, u16); 3];

fn extents(b: &[u8], at: usize) -> Option<Extents> {
    let mut e = [(0, 0); 3];
    for (i, slot) in e.iter_mut().enumerate() {
        *slot = (be16(b, at + i * 4)?, be16(b, at + i * 4 + 2)?);
    }
    Some(e)
}

/// An HFS volume being read.
struct Hfs<'a> {
    vol: &'a [u8],
    block_size: usize,
    first_block: usize,
    /// The extents overflow file's records: (fork, file id, first
    /// allocation block index) to three more extents (MAF-12).
    overflow: HashMap<(u8, u32, u16), Extents>,
}

const DATA: u8 = 0x00;
const RSRC: u8 = 0xFF;

impl<'a> Hfs<'a> {
    fn open(vol: &'a [u8]) -> Result<Self, String> {
        let mdb = 2 * BLOCK;
        let bad = || "the volume's directory block is damaged".to_string();
        let block_size = be32(vol, mdb + 0x14).ok_or_else(bad)? as usize;
        let first_block = usize::from(be16(vol, mdb + 0x1c).ok_or_else(bad)?) * BLOCK;
        if block_size == 0 || !block_size.is_multiple_of(BLOCK) {
            return Err(bad());
        }
        let mut hfs = Hfs {
            vol,
            block_size,
            first_block,
            overflow: HashMap::new(),
        };
        // The extents overflow file is read with its own three extents: it
        // may not overflow itself.
        let ext_size = be32(vol, mdb + 0x82).ok_or_else(bad)? as usize;
        let ext = hfs.fork_of(
            &extents(vol, mdb + 0x86).ok_or_else(bad)?,
            ext_size,
            3,
            DATA,
        )?;
        for rec in leaf_records(&ext)? {
            let (Some(&key_len), Some(&fork)) = (rec.first(), rec.get(1)) else {
                continue;
            };
            if key_len < 7 {
                continue;
            }
            let (Some(id), Some(start)) = (be32(rec, 2), be16(rec, 6)) else {
                continue;
            };
            if let Some(e) = extents(rec, 1 + usize::from(key_len)) {
                hfs.overflow.insert((fork, id, start), e);
            }
        }
        Ok(hfs)
    }

    /// The bytes of a fork: its three extents, then any from the overflow
    /// file, cut to its length (MAF-12).
    fn fork_of(&self, first: &Extents, len: usize, id: u32, fork: u8) -> Result<Vec<u8>, String> {
        let mut out = Vec::with_capacity(len);
        let mut list = *first;
        let mut index: u16 = 0;
        let mut seen = HashSet::new();
        while out.len() < len {
            let mut any = false;
            for &(start, count) in &list {
                if count == 0 {
                    continue;
                }
                any = true;
                let from = self.first_block + usize::from(start) * self.block_size;
                let to = from + usize::from(count) * self.block_size;
                let bytes = self
                    .vol
                    .get(from..to.min(self.vol.len()))
                    .ok_or("a file reaches past the end of the disk")?;
                out.extend_from_slice(bytes);
                index = index.wrapping_add(count);
            }
            if out.len() >= len {
                break;
            }
            // More extents: the overflow record for the next block index.
            match self.overflow.get(&(fork, id, index)) {
                Some(next) if any && seen.insert(index) => list = *next,
                _ => return Err("a file's blocks are missing from the disk".into()),
            }
        }
        out.truncate(len);
        Ok(out)
    }

    /// Every file on the volume, with its path from the volume's name.
    fn files(&self) -> Result<Vec<MacFile>, String> {
        let mdb = 2 * BLOCK;
        let bad = || "the volume's directory block is damaged".to_string();
        let cat_size = be32(self.vol, mdb + 0x92).ok_or_else(bad)? as usize;
        let cat = self.fork_of(
            &extents(self.vol, mdb + 0x96).ok_or_else(bad)?,
            cat_size,
            4,
            DATA,
        )?;
        // Folders: id -> (parent id, name); files kept with their parent.
        let mut folders: HashMap<u32, (u32, Vec<u8>)> = HashMap::new();
        let mut found = Vec::new();
        for rec in leaf_records(&cat)? {
            let Some(&key_len) = rec.first() else {
                continue;
            };
            let (Some(parent), Some(name)) = (be32(rec, 2), pstring(rec, 6, 31)) else {
                continue;
            };
            // The record's data starts after the key, on an even byte.
            let at = (1 + usize::from(key_len) + 1) & !1;
            match rec.get(at) {
                Some(1) => {
                    if let Some(id) = be32(rec, at + 6) {
                        folders.insert(id, (parent, name));
                    }
                }
                Some(2) => found.push((parent, name, rec, at)),
                _ => {}
            }
        }
        let path = |mut id: u32, name: &[u8]| -> Vec<u8> {
            let mut parts = vec![name.to_vec()];
            let mut steps = 0;
            while let Some((parent, folder)) = folders.get(&id) {
                parts.push(folder.clone());
                if *parent == 1 || steps > 100 {
                    break;
                }
                id = *parent;
                steps += 1;
            }
            parts.reverse();
            parts.join(&b':')
        };
        let mut files = Vec::new();
        for (parent, name, rec, at) in found {
            let file_type = four(rec, at + 4).ok_or_else(bad)?;
            let creator = four(rec, at + 8).ok_or_else(bad)?;
            let id = be32(rec, at + 0x14).ok_or_else(bad)?;
            let data_len = be32(rec, at + 0x1a).ok_or_else(bad)? as usize;
            let rsrc_len = be32(rec, at + 0x24).ok_or_else(bad)? as usize;
            let data_ext = extents(rec, at + 0x4a).ok_or_else(bad)?;
            let rsrc_ext = extents(rec, at + 0x56).ok_or_else(bad)?;
            files.push(MacFile {
                name: path(parent, &name),
                file_type,
                creator,
                data: self.fork_of(&data_ext, data_len, id, DATA)?,
                rsrc: self.fork_of(&rsrc_ext, rsrc_len, id, RSRC)?,
            });
        }
        Ok(files)
    }
}

/// The records of a B*-tree's leaf nodes, in their chain from the first
/// leaf. Each node is 512 bytes as the header node says; a record's place
/// is in the list of offsets at the node's end, last first. A chain that
/// loops or leaves the file ends the walk.
fn leaf_records(tree: &[u8]) -> Result<Vec<&[u8]>, String> {
    if tree.is_empty() {
        return Ok(Vec::new());
    }
    let bad = || "a directory of the disk is damaged".to_string();
    let node_size = usize::from(be16(tree, 0x20).ok_or_else(bad)?);
    if !(BLOCK / 2..=8 * BLOCK).contains(&node_size) {
        return Err(bad());
    }
    let mut next = be32(tree, 0x18).ok_or_else(bad)?;
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    while next != 0 && seen.insert(next) {
        let at = next as usize * node_size;
        let node = tree.get(at..at + node_size).ok_or_else(bad)?;
        let count = usize::from(be16(node, 0x0a).ok_or_else(bad)?);
        let offset = |i: usize| be16(node, node_size - 2 * (i + 1)).map(usize::from);
        for i in 0..count {
            let (Some(from), Some(to)) = (offset(i), offset(i + 1)) else {
                return Err(bad());
            };
            out.push(node.get(from..to).ok_or_else(bad)?);
        }
        next = be32(node, 0).ok_or_else(bad)?;
    }
    Ok(out)
}
