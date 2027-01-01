//! Picture packs (PIC-1): icons, patterns, cursors, and brushes that stacks ask for
//! by number and that no stack holds. None are in the engine: the host gives
//! it a pack, such as MetaCard's (`web/pictures/metacard.tsv`), and an app
//! carries only the ones its stack uses, or none.
//!
//! A pack is text, one picture a line, its parts apart by tabs: `icon`,
//! `pattern`, `cursor`, or `brush`, its number, the hot spot of the last two,
//! and the file in base64. Lines that start with `#`, such as its license, say more about it.
//!
//! A line may also be `hypercard`, a number, a name, and an SVG file as it
//! is (HCI-1): an icon drawn for a number of HyperCard's built-in icons,
//! which aren't ours to ship. Buttons don't find those by number: the ones
//! a HyperCard stack needs are put in it as it opens (HCI-2).

use crate::error::XtError;
use crate::objects::PartNode;
use crate::value::Value;
use std::collections::{BTreeSet, HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PictureKind {
    Icon,
    Pattern,
    Cursor,
    /// A shape the paint tools use (PNT-23).
    Brush,
    /// In place of one of HyperCard's built-in icons (HCI-1).
    HyperCard,
}

#[derive(Debug)]
pub(crate) struct Picture {
    pub bytes: Vec<u8>,
    /// Where a cursor points and a brush has its middle, as `x,y` from 1,1;
    /// the name of a `HyperCard` icon.
    pub spot: String,
}

/// HCI-4 (maintainer, 2027-01-01): icons of the Mac's own system file that
/// HyperCard buttons use, and MetaCard's pictures (ICN-2) that stand in for
/// them: the note and the caution alert.
const SYSTEM_ICONS: [(i64, i64); 2] = [(1, 997), (2, 995)];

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
                "hypercard" => PictureKind::HyperCard,
                _ => return Err(wrong("isn't an icon, a pattern, a cursor, or a brush")),
            };
            let number = number.parse().map_err(|_| wrong("has no number"))?;
            let bytes = match kind {
                PictureKind::HyperCard => file.as_bytes().to_vec(),
                _ => crate::base64::decode(file)?,
            };
            if crate::base64::image_type(&bytes).is_none() {
                return Err(wrong("has no picture"));
            }
            let spot = match (kind, spot) {
                (PictureKind::HyperCard, name) => name,
                (_, "") => "1,1",
                (_, spot) => spot,
            }
            .to_string();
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

    /// The picture for one of HyperCard's icon numbers: the one drawn for it,
    /// or else the one that stands in (HCI-4).
    fn hypercard_icon(&self, number: i64) -> Option<&Picture> {
        self.get(PictureKind::HyperCard, number).or_else(|| {
            let (_, other) = SYSTEM_ICONS.iter().find(|(n, _)| *n == number)?;
            self.get(PictureKind::Icon, *other)
        })
    }

    /// HCI-2: the icons a stack read from a HyperCard file uses and doesn't
    /// hold, from the pack, as images in a "Resources" substack with their
    /// numbers as ids, where its buttons find them. A stack's own icon
    /// always wins. The note that names what is missing (`missing_icons`)
    /// says only what still is.
    pub fn add_hypercard_icons(&self, stack: &mut PartNode, notes: &mut Vec<String>) {
        let hypercards = stack.props.iter().any(|(k, _)| k == "hcaddressing");
        if !stack.imported || !hypercards || self.numbers(PictureKind::HyperCard).is_empty() {
            return;
        }
        let (mut on_buttons, mut wanted, mut held) = Default::default();
        icons_used(stack, &mut on_buttons);
        self.icons_in_scripts(stack, &mut wanted);
        wanted.extend(&on_buttons);
        images_held(stack, &mut held);
        let found: Vec<(i64, &Picture)> = wanted
            .iter()
            .filter(|n| !held.contains(n))
            .filter_map(|&n| Some((n, self.hypercard_icon(n)?)))
            .collect();
        let Some(last) = found.last().map(|f| f.0) else {
            return;
        };
        if let Some(note) = missing_icons(&on_buttons, &held) {
            notes.retain(|n| *n != note);
        }
        held.extend(found.iter().map(|f| f.0));
        notes.extend(missing_icons(&on_buttons, &held));

        // A card with the icons in rows, so opening the substack shows them.
        const COLUMNS: usize = 8;
        const CELL: usize = 48;
        let node =
            |kind: &str, id: i64, props: &[(&str, String)], children: Vec<PartNode>| PartNode {
                kind: kind.to_string(),
                id,
                props: props
                    .iter()
                    .map(|(k, v)| (k.to_string(), Value::from(v.as_str())))
                    .collect(),
                children,
                ..PartNode::default()
            };
        let rows = found.len().div_ceil(COLUMNS);
        let images = found.iter().enumerate().map(|(i, (number, picture))| {
            let (x, y) = (8 + i % COLUMNS * CELL, 8 + i / COLUMNS * CELL);
            let rect = format!("{x},{y},{},{}", x + 32, y + 32);
            if self.get(PictureKind::HyperCard, *number).is_none() {
                // One of MetaCard's: a color picture, and no name.
                let mut image = node("image", *number, &[("rect", rect)], Vec::new());
                let bytes = Value::from(picture.bytes.clone());
                image.props.push(("text".to_string(), bytes));
                return image;
            }
            // Properties are sorted by name.
            let props = [
                ("followcolors", "true".to_string()), // TWO-3
                ("name", picture.spot.clone()),
                ("rect", rect),
                ("svgxml", String::from_utf8_lossy(&picture.bytes).into()),
            ];
            // One without a name has none, rather than an empty one.
            let props: Vec<_> = props.into_iter().filter(|p| !p.1.is_empty()).collect();
            node("image", *number, &props, Vec::new())
        });
        let card = node("card", last + 1, &[], images.collect());
        let (w, h) = (16 + COLUMNS * CELL, 16 + rows * CELL);
        let props = [
            ("name", "Resources".to_string()),
            ("rect", format!("0,0,{w},{h}")),
        ];
        stack.children.push(node("stack", 3, &props, vec![card]));
    }

    /// The pack's icons that scripts name, by number or in quotes, in a line
    /// that says `icon`: an animation sets each of its frames so. Not the
    /// system's 1 and 2 (HCI-4), which are mostly `button 1` and the like.
    fn icons_in_scripts(&self, node: &PartNode, out: &mut BTreeSet<i64>) {
        for line in node.script.lines() {
            if !line.to_lowercase().contains("icon") {
                continue;
            }
            for word in line.split(|c: char| !c.is_ascii_alphanumeric()) {
                if let Ok(n) = word.parse() {
                    if self.get(PictureKind::HyperCard, n).is_some() {
                        out.insert(n);
                    }
                }
            }
            for name in line.split('"').skip(1).step_by(2).filter(|n| !n.is_empty()) {
                let named = self.0.iter().filter(|((kind, _), p)| {
                    *kind == PictureKind::HyperCard && p.spot.eq_ignore_ascii_case(name)
                });
                out.extend(named.map(|((_, n), _)| *n));
            }
        }
        for child in &node.children {
            self.icons_in_scripts(child, out);
        }
    }
}

/// Every icon number the buttons in a tree have.
fn icons_used(node: &PartNode, out: &mut BTreeSet<i64>) {
    if node.kind == "button" {
        let icon = node.props.iter().find(|(k, _)| k == "icon");
        let number = icon.and_then(|(_, v)| v.text().trim().parse().ok());
        // 0 is no icon.
        if let Some(n) = number.filter(|n| *n != 0) {
            out.insert(n);
        }
    }
    for child in &node.children {
        icons_used(child, out);
    }
}

fn images_held(node: &PartNode, out: &mut HashSet<i64>) {
    if node.kind == "image" {
        out.insert(node.id);
    }
    for child in &node.children {
        images_held(child, out);
    }
}

/// The note on a HyperCard stack whose buttons use icons it doesn't hold.
fn missing_icons(used: &BTreeSet<i64>, held: &HashSet<i64>) -> Option<String> {
    let missing: Vec<String> = used
        .iter()
        .filter(|n| !held.contains(n))
        .map(i64::to_string)
        .collect();
    (!missing.is_empty()).then(|| {
        format!(
            "Buttons use icons this stack doesn't hold (HyperCard's own or the Home stack's, which aren't imported): {}",
            missing.join(", ")
        )
    })
}

/// That note for a stack just read (MHC-17), which holds the images it has.
pub fn missing_icons_note(stack: &PartNode) -> Option<String> {
    let (mut used, mut held) = Default::default();
    icons_used(stack, &mut used);
    images_held(stack, &mut held);
    missing_icons(&used, &held)
}

/// Is this a number of MetaCard's own pictures (ICN-2, PAT-5)? So an import
/// needn't say that a stack lacks it.
pub fn is_metacards(kind: PictureKind, number: i64) -> bool {
    match kind {
        PictureKind::Icon => matches!(number, 301..=608 | 801..=999),
        PictureKind::Pattern => matches!(number, 1..=104),
        PictureKind::Brush => matches!(number, 1..=36),
        PictureKind::Cursor => matches!(number, 1 | 5 | 8 | 11 | 12 | 16..=28),
        PictureKind::HyperCard => false,
    }
}

/// How far a numbered pattern is from its image's id in stack files.
pub const PATTERN_IDS: i64 = 136;
