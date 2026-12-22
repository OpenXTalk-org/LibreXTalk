//! A Mac resource fork (MAF-7): a header, the resources' data, and a map
//! listing each type, and under it each resource's id, name, and where its
//! data is. Layout from Inside Macintosh (Volume I, I-128; More Macintosh
//! Toolbox, 1-121) as CiderPress II's resource fork notes (Apache-2.0)
//! summarize it, with their correction: the type count is the first word of
//! the type list, not part of the map header.
//!
//! A HyperCard stack keeps its icons (`ICON`), sounds (`snd `), cursors
//! (`CURS`), and palettes (`PLTE`) here.

use crate::{be16, be32, four};

/// One resource.
#[derive(Clone, Debug, PartialEq)]
pub struct Resource {
    pub kind: [u8; 4],
    pub id: i16,
    /// MacRoman bytes; empty when it has no name.
    pub name: Vec<u8>,
    pub data: Vec<u8>,
}

/// Every resource in a fork, by type and then as the map lists them.
/// An empty fork has none; a damaged one is an error that says so.
pub fn read(fork: &[u8]) -> Result<Vec<Resource>, String> {
    if fork.is_empty() {
        return Ok(Vec::new());
    }
    let short = || "the resource fork is damaged".to_string();
    let data_at = be32(fork, 0).ok_or_else(short)? as usize;
    let map_at = be32(fork, 4).ok_or_else(short)? as usize;
    let types_at = map_at + usize::from(be16(fork, map_at + 0x18).ok_or_else(short)?);
    let names_at = map_at + usize::from(be16(fork, map_at + 0x1a).ok_or_else(short)?);
    let type_count = usize::from(be16(fork, types_at).ok_or_else(short)?.wrapping_add(1));
    // An empty map stores 0xFFFF, which wraps to zero types.
    let mut out = Vec::new();
    for t in 0..type_count {
        let at = types_at + 2 + t * 8;
        let kind = four(fork, at).ok_or_else(short)?;
        let count = usize::from(be16(fork, at + 4).ok_or_else(short)?) + 1;
        let refs = types_at + usize::from(be16(fork, at + 6).ok_or_else(short)?);
        for r in 0..count {
            let at = refs + r * 12;
            let id = be16(fork, at).ok_or_else(short)? as i16;
            let name_off = be16(fork, at + 2).ok_or_else(short)?;
            let off = (be32(fork, at + 4).ok_or_else(short)? & 0x00ff_ffff) as usize;
            let body = data_at + off;
            let len = be32(fork, body).ok_or_else(short)? as usize;
            let data = fork
                .get(body + 4..body + 4 + len)
                .ok_or_else(short)?
                .to_vec();
            let name = if name_off == 0xffff {
                Vec::new()
            } else {
                crate::pstring(fork, names_at + usize::from(name_off), 255).ok_or_else(short)?
            };
            out.push(Resource {
                kind,
                id,
                name,
                data,
            });
        }
    }
    Ok(out)
}

/// A resource fork holding these resources, for tests and for writing a
/// file back.
pub fn write(resources: &[Resource]) -> Vec<u8> {
    let mut kinds: Vec<[u8; 4]> = Vec::new();
    for r in resources {
        if !kinds.contains(&r.kind) {
            kinds.push(r.kind);
        }
    }
    let mut data = Vec::new();
    let mut names = Vec::new();
    let mut offsets = Vec::new();
    for r in resources {
        offsets.push((
            data.len() as u32,
            if r.name.is_empty() {
                0xffff
            } else {
                names.len() as u16
            },
        ));
        data.extend_from_slice(&(r.data.len() as u32).to_be_bytes());
        data.extend_from_slice(&r.data);
        if !r.name.is_empty() {
            names.push(r.name.len() as u8);
            names.extend_from_slice(&r.name);
        }
    }
    let mut types = ((kinds.len() as u16).wrapping_sub(1))
        .to_be_bytes()
        .to_vec();
    let mut refs = Vec::new();
    let ref_base = 2 + kinds.len() * 8;
    for kind in &kinds {
        let of: Vec<usize> = (0..resources.len())
            .filter(|&i| resources[i].kind == *kind)
            .collect();
        types.extend_from_slice(kind);
        types.extend_from_slice(&((of.len() - 1) as u16).to_be_bytes());
        types.extend_from_slice(&((ref_base + refs.len()) as u16).to_be_bytes());
        for i in of {
            let (off, name) = offsets[i];
            refs.extend_from_slice(&resources[i].id.to_be_bytes());
            refs.extend_from_slice(&name.to_be_bytes());
            refs.push(0);
            refs.extend_from_slice(&off.to_be_bytes()[1..]);
            refs.extend_from_slice(&[0; 4]);
        }
    }
    let data_at = 256u32;
    let map_at = data_at + data.len() as u32;
    let mut map = vec![0u8; 28];
    map[0x18..0x1a].copy_from_slice(&28u16.to_be_bytes());
    let names_off = 28 + types.len() + refs.len();
    map[0x1a..0x1c].copy_from_slice(&(names_off as u16).to_be_bytes());
    map.extend_from_slice(&types);
    map.extend_from_slice(&refs);
    map.extend_from_slice(&names);
    let mut fork = vec![0u8; 256];
    fork[0..4].copy_from_slice(&data_at.to_be_bytes());
    fork[4..8].copy_from_slice(&map_at.to_be_bytes());
    fork[8..12].copy_from_slice(&(data.len() as u32).to_be_bytes());
    fork[12..16].copy_from_slice(&(map.len() as u32).to_be_bytes());
    fork.extend_from_slice(&data);
    fork.extend_from_slice(&map);
    fork
}
