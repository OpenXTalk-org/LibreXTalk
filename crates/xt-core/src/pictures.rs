//! Picture packs (PIC-1): icons, patterns, cursors, and brushes that stacks ask for
//! by number and that no stack holds. None are in the engine: the host gives
//! it a pack, such as MetaCard's (`web/pictures/metacard.tsv`), and an app
//! carries only the ones its stack uses, or none.
//!
//! A pack is text, one picture a line, its parts apart by tabs: `icon`,
//! `pattern`, `cursor`, or `brush`, its number, the hot spot of the last two,
//! and the file in base64. Lines that start with `#`, such as its license, say more about it.

use crate::error::XtError;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PictureKind {
    Icon,
    Pattern,
    Cursor,
    /// A shape the paint tools use (PNT-23).
    Brush,
}

#[derive(Debug)]
pub(crate) struct Picture {
    pub bytes: Vec<u8>,
    /// Where a cursor points and a brush has its middle, as `x,y` from 1,1.
    pub spot: String,
}

#[derive(Debug, Default)]
pub(crate) struct Pictures(HashMap<(PictureKind, i64), Picture>);

impl Pictures {
    /// Add a pack. One with a number there is already takes its place.
    pub fn add(&mut self, pack: &str) -> Result<(), XtError> {
        for (n, line) in pack.lines().enumerate() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let wrong = |why: &str| XtError::new(format!("Line {} of the pictures {why}", n + 1));
            let parts: Vec<&str> = line.split('\t').collect();
            let [kind, number, spot, file] = parts[..] else {
                return Err(wrong("isn't a kind, a number, a hot spot, and a file"));
            };
            let kind = match kind {
                "icon" => PictureKind::Icon,
                "pattern" => PictureKind::Pattern,
                "cursor" => PictureKind::Cursor,
                "brush" => PictureKind::Brush,
                _ => return Err(wrong("isn't an icon, a pattern, a cursor, or a brush")),
            };
            let number = number.parse().map_err(|_| wrong("has no number"))?;
            let bytes = crate::base64::decode(file)?;
            if crate::base64::image_type(&bytes).is_none() {
                return Err(wrong("has no picture"));
            }
            let spot = if spot.is_empty() { "1,1" } else { spot }.to_string();
            self.0.insert((kind, number), Picture { bytes, spot });
        }
        Ok(())
    }

    /// The numbers of the pictures of a kind, in order (PIC-3).
    pub fn numbers(&self, kind: PictureKind) -> Vec<i64> {
        let mut out: Vec<i64> = self.0.keys().filter(|k| k.0 == kind).map(|k| k.1).collect();
        out.sort_unstable();
        out
    }

    pub fn get(&self, kind: PictureKind, number: i64) -> Option<&Picture> {
        self.0.get(&(kind, number))
    }
}

/// Is this a number of MetaCard's own pictures (ICN-2, PAT-5)? So an import
/// needn't say that a stack lacks it.
pub fn is_metacards(kind: PictureKind, number: i64) -> bool {
    match kind {
        PictureKind::Icon => matches!(number, 301..=608 | 801..=999),
        PictureKind::Pattern => matches!(number, 1..=104),
        PictureKind::Brush => matches!(number, 1..=36),
        PictureKind::Cursor => matches!(number, 1 | 5 | 8 | 11 | 12 | 16..=28),
    }
}

/// How far a numbered pattern is from its image's id in stack files.
pub const PATTERN_IDS: i64 = 136;
