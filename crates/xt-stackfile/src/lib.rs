//! xt-stackfile: reading and writing libreXTalk stack files.
//!
//! The engine hands a stack over as a [`PartNode`] tree of plain data, and
//! this crate turns trees into file bytes and back. Two formats share that
//! one tree (CLAUDE.md 5.17):
//!
//! - `.xtstack.html`, the text form: a valid HTML5 page that version control
//!   can diff and a browser can open. See [`html`].
//! - `.xtstack`, the binary form: planned, not built yet.
//!
//! It also reads other xTalks' stacks: OpenXTalk and LiveCode stacks (see
//! [`oxt`]), and Mac HyperCard 2.x stacks through the `xt-mhc-stak` crate.
//!
//! The crate does no file access itself. A host reads or writes the bytes
//! and calls [`encode`] or [`decode`].

pub mod html;
pub mod oxt;
mod oxt_play;
pub mod oxt_write;

pub use xt_core::{PartNode, XtError};

/// MAF-18: StuffIt archives opened with the user's own unar.
#[cfg(feature = "outside-tool")]
pub mod outside;

/// The stack file formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// `.xtstack.html`: the text form.
    Html,
    /// `.xtstack`: the compact binary form (not built yet).
    Binary,
    /// `.livecode`, `.oxtstack`, `.rev`: OpenXTalk's binary format 8100
    /// (OXT-20).
    Oxt,
}

/// The format a file name asks for, from its extension, ignoring case.
pub fn format_for_path(path: &str) -> Option<Format> {
    let lower = path.to_lowercase();
    if lower.ends_with(".xtstack.html") {
        Some(Format::Html)
    } else if lower.ends_with(".xtstack") {
        Some(Format::Binary)
    } else if xt_core::is_oxt_name(&lower) {
        Some(Format::Oxt)
    } else {
        None
    }
}

/// Turn a stack into the bytes of a file named `path`. The extension picks
/// the format.
pub fn encode(path: &str, stack: &PartNode) -> Result<Vec<u8>, XtError> {
    match format_for_path(path) {
        Some(Format::Html) => Ok(html::write(stack).into_bytes()),
        Some(Format::Binary) => Err(binary_not_built()),
        // The engine sends what OXT can't hold as warnings (OXT-20).
        Some(Format::Oxt) => Ok(oxt_write::write_stack(stack, oxt::NEWEST_VERSION)?.0),
        None => Err(XtError::new(format!(
            "Stack files end in .xtstack.html (libreXTalk's), .xtstack (binary), or .livecode, .oxtstack, or .rev (OpenXTalk's), so \"{path}\" can't be saved. Try \"{path}.xtstack.html\""
        ))),
    }
}

/// Objects copied in OpenXTalk or LiveCode, as on the system's clipboard
/// (CPY-9).
pub fn decode_objects(bytes: &[u8]) -> Result<Vec<PartNode>, XtError> {
    oxt::read_objects(bytes)
}

/// Objects as OpenXTalk and LiveCode read them from the system's clipboard
/// (CPY-11).
pub fn encode_objects(objects: &[PartNode]) -> Result<Vec<u8>, XtError> {
    oxt_write::write_objects(objects)
}

/// Read the stack in a file's bytes. The contents decide the format, not the
/// name, so a renamed file still opens.
pub fn decode(bytes: &[u8]) -> Result<PartNode, XtError> {
    // OpenXTalk and LiveCode stacks (OXT-1, OXT-2).
    if oxt::is_binary(bytes) {
        return oxt::read_binary(bytes);
    }
    if oxt::is_script_only(bytes) {
        return oxt::read_script_only(bytes);
    }
    // Mac HyperCard stacks (MHC-1).
    if xt_mhc_stak::is_stak(bytes) {
        return xt_mhc_stak::read(bytes);
    }
    // A Mac file wrapped for other systems: MacBinary, BinHex, AppleSingle
    // (MAF-8). An AppleDouble `._` file holds no data fork, so it is told
    // apart below.
    if !bytes.starts_with(b"\x00\x05\x16\x07") {
        if let Some(wrapped) = xt_macfile::unwrap(bytes) {
            return open_wrapped(wrapped);
        }
    }
    // Files people try that hold no stack libreXTalk reads, named for what
    // they are.
    if bytes.starts_with(b"\x00\x05\x16\x07") {
        return Err(XtError::new(
            "This file holds a Mac file's extra information (its name usually starts with \"._\"), not a stack: open the file it belongs to",
        ));
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|_| XtError::new("This is not a libreXTalk stack file (it is not UTF-8 text)"))?;
    let start = text.trim_start_matches('\u{feff}').trim_start();
    if start.starts_with('<') {
        html::read(text)
    } else {
        Err(XtError::new(
            "This is not a libreXTalk stack file (expected an .xtstack.html page)",
        ))
    }
}

/// MAF-18: whether these bytes hold a StuffIt archive, at any depth of
/// wrapping, that only a tool of the user's own can open whole (StuffIt 5,
/// or methods 13 and 15). A host that may run programs hands the file to
/// one and opens what it writes with `decode_mac_files`.
pub fn needs_outside_tool(bytes: &[u8]) -> bool {
    xt_macfile::unwrap(bytes).is_some_and(|u| u.outside_tool)
}

/// MAF-20: a HyperCard stack's data fork opened from a disk, with its
/// resource fork kept beside it (as `resource_fork_beside` finds it), so
/// its icons, sounds, pictures, and AddColor colors come with it.
pub fn decode_with_resource_fork(bytes: &[u8], fork: &[u8]) -> Result<PartNode, XtError> {
    if !xt_mhc_stak::is_stak(bytes) || fork.is_empty() {
        return decode(bytes);
    }
    if xt_mhc_stak::is_iigs(bytes) {
        let mut node = xt_mhc_stak::read(bytes)?;
        node.notes.push(xt_mhc_stak::IIGS_FORK_NOTE.to_string());
        return Ok(node);
    }
    match xt_macfile::resource::read(fork) {
        Ok(rsrc) => xt_mhc_stak::read_with_resources(bytes, &rsrc),
        Err(e) => {
            let mut node = xt_mhc_stak::read(bytes)?;
            node.notes
                .push(format!("The stack's resource fork couldn't be read: {e}"));
            Ok(node)
        }
    }
}

/// MAF-20: where a Mac file's resource fork is kept on today's disks: in
/// the file itself on macOS (`name/..namedfork/rsrc`), or in an AppleDouble
/// file an extractor or a copy to another disk wrote beside it (`._name`,
/// or `name.rsrc`). Empty when there is none.
pub fn resource_fork_beside(path: &str) -> Vec<u8> {
    let file = std::path::Path::new(path);
    if cfg!(target_os = "macos") {
        if let Ok(fork) = std::fs::read(file.join("..namedfork/rsrc")) {
            if !fork.is_empty() {
                return fork;
            }
        }
    }
    let (Some(dir), Some(name)) = (file.parent(), file.file_name()) else {
        return Vec::new();
    };
    let name = name.to_string_lossy();
    for beside in [
        dir.join(format!("._{name}")),
        dir.join(format!("{name}.rsrc")),
    ] {
        if let Ok(header) = std::fs::read(&beside) {
            if let Ok(mac) = xt_macfile::appledouble(&header) {
                if !mac.rsrc.is_empty() {
                    return mac.rsrc;
                }
            }
        }
    }
    Vec::new()
}

/// Open the first stack among Mac files a host gathered itself, such as
/// what an outside extractor wrote (MAF-18), with notes saying how; the
/// rest is as for a wrapped file (MAF-2).
pub fn decode_mac_files(
    format: &'static str,
    files: Vec<xt_macfile::MacFile>,
    notes: Vec<String>,
) -> Result<PartNode, XtError> {
    open_wrapped(xt_macfile::Unwrapped {
        format,
        files,
        notes,
        outside_tool: false,
    })
}

/// The HyperCard stacks among a wrapper's Mac files (MAF-8): a file of type
/// `STAK`, or one whose data fork reads as a stack, whatever its type said.
fn stacks_of(files: &[xt_macfile::MacFile]) -> Vec<&xt_macfile::MacFile> {
    files
        .iter()
        .filter(|f| f.file_type == *b"STAK" || xt_mhc_stak::is_stak(&f.data))
        .collect()
}

/// The last part of a Mac name, as text: a stack inside a folder on a disk
/// is named for itself, as on the Mac.
fn mac_name(name: &[u8]) -> String {
    let last = name.rsplit(|&b| b == b':').next().unwrap_or(name);
    xt_mhc_stak::mac_roman_text(last)
}

/// Open the first stack a wrapper holds, named for its Mac file (SFM-8 as
/// the Mac had it), with notes for what the wrapper said and for the other
/// files it held, so nothing is left behind without a word (MAF-2).
fn open_wrapped(wrapped: xt_macfile::Unwrapped) -> Result<PartNode, XtError> {
    let stacks = stacks_of(&wrapped.files);
    let Some(first) = stacks.first() else {
        let mut what: Vec<String> = wrapped
            .files
            .iter()
            .map(|f| {
                format!(
                    "{} ({})",
                    mac_name(&f.name),
                    String::from_utf8_lossy(&f.file_type)
                )
            })
            .collect();
        what.extend(wrapped.notes.iter().cloned());
        let inside = if what.is_empty() {
            "nothing readable".to_string()
        } else {
            what.join(", ")
        };
        return Err(XtError::new(format!(
            "This {} file holds no HyperCard stack: {inside}",
            wrapped.format
        )));
    };
    // MHC-16, MHC-17: the resource fork's icons are imported, and every
    // other resource is named in the notes.
    let mut notes = wrapped.notes.clone();
    let rsrc = match xt_macfile::resource::read(&first.rsrc) {
        _ if xt_mhc_stak::is_iigs(&first.data) => {
            if !first.rsrc.is_empty() {
                notes.push(xt_mhc_stak::IIGS_FORK_NOTE.to_string());
            }
            Vec::new()
        }
        Ok(list) => list,
        Err(e) => {
            notes.push(format!("The stack's resource fork couldn't be read: {e}"));
            Vec::new()
        }
    };
    let mut node = xt_mhc_stak::read_with_resources(&first.data, &rsrc)?;
    if !node.props.iter().any(|(k, _)| k == "name") {
        node.props.push((
            "name".to_string(),
            xt_core::Value::from(mac_name(&first.name)),
        ));
        node.props.sort_by(|a, b| a.0.cmp(&b.0));
    }
    let others: Vec<String> = stacks[1..].iter().map(|f| mac_name(&f.name)).collect();
    if !others.is_empty() {
        notes.push(format!(
            "This {} file also holds the stacks {}",
            wrapped.format,
            others.join(", ")
        ));
    }
    let rest = wrapped.files.len() - stacks.len();
    if rest > 0 {
        notes.push(format!(
            "This {} file also holds {rest} other files, not stacks",
            wrapped.format
        ));
    }
    node.notes.extend(notes);
    Ok(node)
}

/// Whether a file's bytes hold a stack rather than a script, by their
/// contents as `decode` reads them: what `xt run` opens as a stack (STU-1).
/// A script never starts with `<`, nor with `script "name"`, which is how a
/// script-only stack starts.
pub fn is_stack(bytes: &[u8]) -> bool {
    if oxt::is_binary(bytes) || oxt::is_script_only(bytes) || xt_mhc_stak::is_stak(bytes) {
        return true;
    }
    // A wrapped Mac file holding a stack (MAF-8).
    if !bytes.starts_with(b"\x00\x05\x16\x07") {
        if let Some(wrapped) = xt_macfile::unwrap(bytes) {
            return !stacks_of(&wrapped.files).is_empty();
        }
    }
    std::str::from_utf8(bytes).is_ok_and(|t| {
        t.trim_start_matches('\u{feff}')
            .trim_start()
            .starts_with('<')
    })
}

fn binary_not_built() -> XtError {
    XtError::new("The binary .xtstack format is not built yet. Save as .xtstack.html instead")
}

#[cfg(test)]
mod tests;
