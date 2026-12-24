//! xt-macfile: classic Mac files (MAF-1).
//!
//! A Mac file has two forks, the data fork and the resource fork, and a
//! Finder type and creator (`STAK` and `WILD` for a HyperCard stack). Other
//! systems lose the resource fork and the type unless the file is wrapped,
//! so old stacks travel wrapped: in MacBinary (`.bin`), BinHex (`.hqx`),
//! AppleSingle or AppleDouble, on a disk image (`.img`, `.dsk`, `.image`),
//! or in a StuffIt archive (`.sit`), often one inside another
//! (`.sit.hqx`), or for the Apple IIGS on a ProDOS disk (`.po`, `.2mg`). This crate takes the bytes of such a file and gives back the
//! Mac files inside, each with its name, type, creator, and both forks.
//! Nothing here touches files or depends on another crate.
//!
//! Sources (docs only or ported with notice; see CLEANROOM.md and
//! `docs/design/mac-archives.md`): CiderPress II's format notes and code
//! (Apache-2.0, by faddenSoft), RFC 1741 for BinHex 4.0, and Apple's
//! published documentation (Inside Macintosh: Files; the AppleSingle and
//! AppleDouble developer's note).

mod applesingle;
mod binhex;
mod disk;
mod macbinary;
mod prodos;
pub mod resource;
pub mod sit;

pub use macbinary::write as to_macbinary;

/// One Mac file, unwrapped.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MacFile {
    /// Its name as the Mac stored it: MacRoman bytes, at most 31 for HFS.
    /// Inside a disk image or an archive, the folders it is in come first,
    /// joined with `:` as the Mac joined them.
    pub name: Vec<u8>,
    /// The Finder's file type, as `*b"STAK"`; zeros when the wrapper had
    /// none.
    pub file_type: [u8; 4],
    pub creator: [u8; 4],
    pub data: Vec<u8>,
    pub rsrc: Vec<u8>,
}

/// What a wrapper held: its files, and notes on what couldn't be read, so
/// an import never drops anything without saying so (MAF-2).
#[derive(Clone, Debug, Default)]
pub struct Unwrapped {
    /// What the outermost wrapper was, as people name it: "MacBinary",
    /// "BinHex", "AppleSingle", "AppleDouble".
    pub format: &'static str,
    pub files: Vec<MacFile>,
    pub notes: Vec<String>,
    /// MAF-18: a StuffIt archive in it, at any depth, needs a tool of the
    /// user's own to open whole (see `sit::needs_outside_tool`).
    pub outside_tool: bool,
}

/// The Mac files in a wrapper's bytes, or `None` when the bytes are no
/// wrapper this crate knows (MAF-1). A file inside that is itself a wrapper
/// (a StuffIt archive in BinHex) is unwrapped in turn, so the result holds
/// only plain files (MAF-3).
pub fn unwrap(bytes: &[u8]) -> Option<Unwrapped> {
    let (format, first) = unwrap_one(bytes)?;
    let mut out = Unwrapped {
        format,
        outside_tool: sit::is_sit(bytes) && sit::needs_outside_tool(bytes),
        ..Unwrapped::default()
    };
    match first {
        Ok((files, notes)) => {
            out.notes.extend(notes);
            expand(files, &mut out, 0);
        }
        Err(note) => out.notes.push(note),
    }
    Some(out)
}

/// The one file in a wrapper that holds a single file (MacBinary,
/// AppleSingle, BinHex), or `None`: no archive or disk image is opened, so
/// it is quick enough to try on any picture (IMG-22).
pub fn unwrap_file(bytes: &[u8]) -> Option<MacFile> {
    let single = applesingle::is_applesingle(bytes)
        || binhex::is_binhex(bytes)
        || macbinary::is_macbinary(bytes);
    if !single {
        return None;
    }
    match unwrap_one(bytes)? {
        (_, Ok((mut files, _))) if files.len() == 1 => files.pop(),
        _ => None,
    }
}

/// One layer of wrapping.
/// What one layer gave: its files and its notes, or why it couldn't be read.
type Layer = Result<(Vec<MacFile>, Vec<String>), String>;

fn unwrap_one(bytes: &[u8]) -> Option<(&'static str, Layer)> {
    if applesingle::is_applesingle(bytes) {
        return Some((
            "AppleSingle",
            applesingle::read(bytes).map(|f| (vec![f], Vec::new())),
        ));
    }
    if applesingle::is_appledouble(bytes) {
        return Some((
            "AppleDouble",
            applesingle::read(bytes).map(|f| (vec![f], Vec::new())),
        ));
    }
    if binhex::is_binhex(bytes) {
        return Some(("BinHex", binhex::read(bytes).map(|f| (vec![f], Vec::new()))));
    }
    // MAF-14: StuffIt; notes on forks it couldn't open go with the files.
    if sit::is_sit(bytes) {
        return Some(("StuffIt", sit::read(bytes)));
    }
    // MAF-10: a DiskCopy image's header is checked before a bare volume's
    // signature, which it would hide.
    if disk::is_diskcopy(bytes) {
        return Some((
            "DiskCopy",
            disk::read_diskcopy(bytes).map(|f| (f, Vec::new())),
        ));
    }
    if disk::is_volume(bytes) {
        return Some((
            "disk image",
            disk::read_volume(bytes).map(|f| (f, Vec::new())),
        ));
    }
    // MAF-21: a ProDOS disk (`.po`, `.2mg`), as HyperCard IIGS stacks
    // come; its volume directory is in block 2, where no HFS disk has one.
    if prodos::is_prodos(bytes) {
        return Some(("ProDOS disk", prodos::read(bytes).map(|f| (f, Vec::new()))));
    }
    if macbinary::is_macbinary(bytes) {
        return Some((
            "MacBinary",
            macbinary::read(bytes).map(|f| (vec![f], Vec::new())),
        ));
    }
    None
}

/// An AppleDouble header file's resource fork, type, and creator, for a
/// data fork kept elsewhere: the `.rsrc` or `._` file an extractor writes
/// beside each file (MAF-18).
pub fn appledouble(header: &[u8]) -> Result<MacFile, String> {
    if !applesingle::is_appledouble(header) {
        return Err("this isn't an AppleDouble file".into());
    }
    applesingle::read(header)
}

/// One Mac file as AppleSingle bytes (MAF-18).
pub fn applesingle(file: &MacFile) -> Vec<u8> {
    applesingle::write(file)
}

/// Wrappers nest only so deep in real files; a limit keeps a crafted file
/// from recursing forever.
const MAX_DEPTH: usize = 8;

fn expand(files: Vec<MacFile>, out: &mut Unwrapped, depth: usize) {
    for file in files {
        // A wrapper inside: its data fork holds more files. Their names
        // keep the outer file's folders.
        let inner = if depth < MAX_DEPTH {
            unwrap_one(&file.data)
        } else {
            None
        };
        if inner.is_some() && sit::is_sit(&file.data) && sit::needs_outside_tool(&file.data) {
            out.outside_tool = true;
        }
        match inner {
            Some((_, Ok((inside, notes)))) => {
                out.notes.extend(notes);
                let prefix = folder_of(&file.name);
                let inside = inside
                    .into_iter()
                    .map(|mut f| {
                        if !prefix.is_empty() {
                            let mut name = prefix.clone();
                            name.extend_from_slice(&f.name);
                            f.name = name;
                        }
                        f
                    })
                    .collect();
                expand(inside, out, depth + 1);
            }
            Some((format, Err(note))) => {
                out.notes
                    .push(format!("{}: {format}: {note}", show(&file.name)));
                out.files.push(file);
            }
            None => out.files.push(file),
        }
    }
}

/// A name's folders, through the last `:`.
fn folder_of(name: &[u8]) -> Vec<u8> {
    match name.iter().rposition(|&b| b == b':') {
        Some(i) => name[..=i].to_vec(),
        None => Vec::new(),
    }
}

/// A MacRoman name for a note, its ASCII kept and the rest as `?`: the
/// caller turns names into text properly; a note only has to be readable.
pub(crate) fn show(name: &[u8]) -> String {
    name.iter()
        .map(|&b| {
            if (0x20..0x7f).contains(&b) {
                char::from(b)
            } else {
                '?'
            }
        })
        .collect()
}

/// Big-endian numbers at an offset; `None` past the end, so a short or
/// damaged file gives a note instead of a panic.
pub(crate) fn be16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?))
}
pub(crate) fn be32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
pub(crate) fn four(b: &[u8], at: usize) -> Option<[u8; 4]> {
    b.get(at..at + 4)?.try_into().ok()
}
/// A Pascal string: a length byte, then the bytes, capped at `max`.
pub(crate) fn pstring(b: &[u8], at: usize, max: usize) -> Option<Vec<u8>> {
    let len = usize::from(*b.get(at)?).min(max);
    Some(b.get(at + 1..at + 1 + len)?.to_vec())
}

/// CRC-16/XMODEM (polynomial 0x1021, starting at zero), which MacBinary II
/// and BinHex use.
pub(crate) fn crc_xmodem(bytes: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &byte in bytes {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    crc
}

#[cfg(test)]
mod tests;
