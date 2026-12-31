//! xt-mhc-stak: reading Mac HyperCard stacks into libreXTalk (MHC-1).
//!
//! A HyperCard stack (Mac file type `STAK`) is a chain of big-endian blocks:
//! STAK (the stack), LIST and PAGE (the card order), BKGD and CARD (with
//! their buttons, fields, and text), BMAP (pictures), FTBL and STBL (fonts
//! and text styles). This crate reads HyperCard 2.x stacks from the bytes of
//! their data fork and builds the same [`PartNode`] tree the other imports
//! make, so the engine opens it like any stack. Nothing here touches files.
//!
//! The reader is ported from HC by Patricia Benedetto and Claude (MIT; its
//! notice is in LICENSE-HC), which took the format from Pierre Lorenzi's
//! HyperCardPreview description (MIT) and checked it against Andrew
//! Plotkin's reader. See `docs/design/mhc-import.md` and CLEANROOM.md.
//!
//! The name: `mhc` for Mac HyperCard, since Apple IIGS HyperCard stacks are
//! a different format, and `stak` for the file type. "HyperCard" is Apple's
//! trademark; libreXTalk is not affiliated with Apple.

mod addcolor;
mod build;
mod format;
mod iigs_paint;
mod macroman;
mod resources;
mod sound;
mod woba;

pub use format::{is_iigs, is_stak};
/// MacRoman bytes as text, for names read from Mac files (MAF-8).
pub use macroman::to_text as mac_roman_text;
use xt_core::{PartNode, XtError};
pub use xt_macfile::resource::Resource;

/// Read a Mac HyperCard stack's data fork into a stack tree, with notes
/// for what wasn't kept (MHC-1).
pub fn read(bytes: &[u8]) -> Result<PartNode, XtError> {
    read_with_resources(bytes, &[])
}

/// Read a stack's data fork with the resources of its resource fork
/// (MHC-16, MHC-17): icons become images, and every resource that isn't
/// imported is named in the notes.
pub fn read_with_resources(bytes: &[u8], rsrc: &[Resource]) -> Result<PartNode, XtError> {
    // Above every number an icon can have, as the stack may get HyperCard's
    // built-in ones too (HCI-2).
    let mut node = build::stack(format::read(bytes)?, i64::from(i16::MAX));
    resources::attach(&mut node, rsrc);
    Ok(node)
}

/// MHC-26: the note for a HyperCard IIGS stack that has a resource fork,
/// which holds its icons, sounds, fonts, and cursors in the IIGS's own
/// resource format (not the Mac's), not imported yet.
pub const IIGS_FORK_NOTE: &str =
    "This HyperCard IIGS stack's resources (its icons, sounds, and fonts) aren't imported yet";

#[cfg(test)]
mod tests;
