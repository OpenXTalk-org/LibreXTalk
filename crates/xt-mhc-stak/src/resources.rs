//! A HyperCard stack's resource fork (MHC-16, MHC-17): what scripts find
//! there becomes part of the imported stack, and every resource that
//! isn't imported is named in the notes, never dropped without a word.
//!
//! Sounds (`snd `) become the stack's audioClips, as WAV files, named as
//! the resources are, so `play "Boing"` finds them (MHC-18).
//!
//! Pictures (`PICT`) become images in a substack named "Pictures", a card
//! each, with their numbers as ids (MHC-19).
//!
//! Icons (`ICON`, and `cicn` and `ICN#`) become images in a substack named
//! "Icons", each with its resource's number as its id and its name, so a
//! button whose `icon` is 9831 finds its picture: the engine looks for an
//! icon's image in the button's own stack, then in the other open stacks,
//! substacks too (ICN-1). An image in a substack has ids of its own, so an
//! icon's number never meets a card's.
//!
//! HyperCard looked resources up in the stack, then the Home stack, then
//! HyperCard itself, then the System file. The last three are Apple's and
//! never imported (CLAUDE.md 4, rule 3): a button that names an icon the
//! stack doesn't hold is listed in the notes.
//!
//! The layouts are from Apple's *Inside Macintosh* (`ICON` and `ICN#`:
//! Macintosh Toolbox Essentials, 1992, "Icon Utilities"; `cicn`: Imaging
//! With QuickDraw, 1994, "Color QuickDraw", the color icon resource); docs
//! only, see CLEANROOM.md.

use crate::build::{set, sort_props};
use crate::macroman;
use std::collections::{BTreeSet, HashSet};
use xt_core::{PartNode, Pixels, Value};
use xt_macfile::resource::Resource;

/// What a resource's type is called in the notes.
fn type_name(kind: &[u8; 4]) -> String {
    macroman::to_text(kind).trim_end().to_string()
}

/// Add the stack's resources to its tree, with notes (MHC-16, MHC-17).
pub fn attach(stack: &mut PartNode, rsrc: &[Resource]) {
    let mut notes = Vec::new();
    let mut icons: Vec<(PartNode, Pixels)> = Vec::new();
    let mut taken: HashSet<i64> = HashSet::new();
    let mut moved: BTreeSet<String> = BTreeSet::new();
    // MHC-32: icons numbered below 1, as the system's were, and which of
    // `icons` each is: their buttons are given the new number.
    let mut below: Vec<(i64, usize)> = Vec::new();
    let mut left: Vec<(String, usize)> = Vec::new();
    let mut externals: Vec<String> = Vec::new();
    let mut clips: Vec<PartNode> = Vec::new();
    let mut pictures: Vec<(i16, String, Pixels)> = Vec::new();

    // MHC-33 (maintainer, 2027-01-01): of two icons with one number, the
    // color one (cicn) keeps it, so buttons show it. One that can't be read
    // takes no number, and the next keeps it.
    let order = |r: &&Resource| match &r.kind {
        b"cicn" => 0,
        b"ICON" => 1,
        b"ICN#" => 2,
        _ => 3,
    };
    let mut sorted: Vec<&Resource> = rsrc.iter().collect();
    sorted.sort_by_key(order);
    for r in sorted {
        let kind = type_name(&r.kind);
        // MHC-18: a sound becomes an audioClip of the stack, by its name.
        if &r.kind == b"snd " {
            match crate::sound::to_wav(&r.data) {
                Ok(wav) => {
                    let mut node = PartNode {
                        kind: "audioClip".to_string(),
                        ..PartNode::default()
                    };
                    let name = match macroman::to_text(&r.name) {
                        n if n.is_empty() => format!("snd {}", r.id),
                        n => n,
                    };
                    set(&mut node, "name", name);
                    node.props.push(("text".to_string(), Value::from(wav)));
                    clips.push(node);
                }
                Err(why) => notes.push(format!("snd {} wasn't kept: {why}", r.id)),
            }
            continue;
        }
        // MHC-20: a palette is named, not built. HyperCard's palettes are
        // a PLTE and a PICT of the same name and number (HyperCard Script
        // Language Guide, 1993, "palette"); the PICT is kept below, but
        // the PLTE's layout (its buttons' rectangles and messages) isn't
        // published, and no stack at hand has one to check it against.
        if &r.kind == b"PLTE" {
            let name = macroman::to_text(&r.name);
            let has_picture = rsrc.iter().any(|p| &p.kind == b"PICT" && p.id == r.id);
            let picture = if has_picture {
                format!("; its picture is PICT {} in the Pictures substack", r.id)
            } else {
                String::new()
            };
            notes.push(format!(
                "Palette \"{name}\" (PLTE {}) isn't imported yet: the layout of its buttons isn't documented{picture}",
                r.id
            ));
            continue;
        }
        // MHC-22: AddColor's colors are read after the loop.
        if matches!(&r.kind, b"HCcd" | b"HCbg") {
            continue;
        }
        // MHC-19: a picture becomes an image on a card of its own in the
        // Pictures substack, with its number as its id.
        if &r.kind == b"PICT" {
            match xt_image::decode_pict(&r.data) {
                Ok((pixels, drawn)) => {
                    let name = match macroman::to_text(&r.name) {
                        n if n.is_empty() => format!("PICT {}", r.id),
                        n => n,
                    };
                    for note in drawn {
                        notes.push(format!("In PICT {}, {note}", r.id));
                    }
                    pictures.push((r.id, name, pixels));
                }
                Err(why) => notes.push(format!("PICT {} wasn't kept: {why}", r.id)),
            }
            continue;
        }
        let decoded = match &r.kind {
            b"ICON" => Some(icon(&r.data)),
            b"ICN#" => Some(icon_with_mask(&r.data)),
            b"cicn" => Some(color_icon(&r.data)),
            _ => None,
        };
        match decoded {
            Some(Ok(pixels)) => {
                let mut id = i64::from(r.id);
                if id < 1 || !taken.insert(id) {
                    moved.insert(format!("{kind} {}", r.id));
                    let old = i64::from(r.id);
                    if old < 1 && !below.iter().any(|(n, _)| *n == old) {
                        below.push((old, icons.len()));
                    }
                    id = 0; // numbered below, after every icon is known
                }
                let name = match macroman::to_text(&r.name) {
                    n if n.is_empty() => format!("{kind} {}", r.id),
                    n => n,
                };
                let mut node = PartNode {
                    kind: "image".to_string(),
                    id,
                    ..PartNode::default()
                };
                set(&mut node, "name", name);
                // TWO-3: ink and paper, as the Mac drew them. Color icons
                // (cicn) keep their colors.
                if kind != "cicn" {
                    set(&mut node, "followcolors", "true");
                }
                icons.push((node, pixels));
            }
            Some(Err(why)) => notes.push(format!("{kind} {} wasn't kept: {why}", r.id)),
            None => {
                if matches!(&r.kind, b"XCMD" | b"XFCN" | b"xcmd" | b"xfcn") {
                    let name = macroman::to_text(&r.name);
                    externals.push(format!(
                        "{kind} {}",
                        if name.is_empty() {
                            r.id.to_string()
                        } else {
                            name
                        }
                    ));
                }
                match left.iter_mut().find(|(k, _)| *k == kind) {
                    Some((_, n)) => *n += 1,
                    None => left.push((kind, 1)),
                }
            }
        }
    }

    if !icons.is_empty() {
        let mut next = taken.iter().max().copied().unwrap_or(0) + 1;
        if !moved.is_empty() {
            notes.push(format!(
                "Some icons share a number, or have one below 1, and were given new ones in the Icons substack: {}",
                moved.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        let icons = icon_stack(icons, &mut next);
        for (old, n) in below {
            renumber_icon(stack, old, icons.children[0].children[n].id);
        }
        stack.children.push(icons);
    }
    // The buttons' icons the stack doesn't hold: HyperCard's own, or the
    // Home stack's, which are Apple's and aren't imported. The engine puts
    // ours in their place where it has them (HCI-2).
    notes.extend(xt_core::pictures::missing_icons_note(stack));
    // MHC-22: AddColor's colors, with the pictures they name.
    let by_name: std::collections::HashMap<String, Pixels> = pictures
        .iter()
        .map(|(_, name, px)| (name.to_lowercase(), px.clone()))
        .collect();
    crate::addcolor::apply(stack, rsrc, &by_name, &mut notes);
    if !pictures.is_empty() {
        stack.children.push(picture_stack(pictures, &mut notes));
    }
    // The clips get fresh ids in the stack: HyperCard finds a sound by its
    // name, and a resource's number could be a card's.
    let first = max_id(stack) + 1;
    for (id, mut clip) in (first..).zip(clips) {
        clip.id = id;
        sort_props(&mut clip);
        stack.children.push(clip);
    }
    if !externals.is_empty() {
        notes.push(format!(
            "The stack carries external commands and functions, which libreXTalk doesn't run: {}",
            externals.join(", ")
        ));
    }
    if !left.is_empty() {
        let listed: Vec<String> = left.iter().map(|(k, n)| format!("{n} {k}")).collect();
        notes.push(format!(
            "The stack's resources aren't imported yet: {}",
            listed.join(", ")
        ));
    }
    stack.notes.extend(notes);
}

/// The highest id in a stack's own tree, not its substacks'.
fn max_id(node: &PartNode) -> i64 {
    node.children
        .iter()
        .filter(|c| c.kind != "stack")
        .map(|c| c.id.max(max_id(c)))
        .max()
        .unwrap_or(0)
}

/// The Pictures substack (MHC-19): a card for each picture, named as it
/// is, with the picture as an image at its top left whose id is the
/// resource's number; the stack is as big as the biggest picture.
fn picture_stack(pictures: Vec<(i16, String, Pixels)>, notes: &mut Vec<String>) -> PartNode {
    let mut stack = PartNode {
        kind: "stack".to_string(),
        id: 2,
        ..PartNode::default()
    };
    set(&mut stack, "name", "Pictures");
    let mut taken = HashSet::new();
    let mut next = pictures
        .iter()
        .map(|p| i64::from(p.0))
        .max()
        .unwrap_or(0)
        .max(0)
        + 1;
    let (mut w, mut h) = (64, 64);
    let mut renumbered = Vec::new();
    for (number, name, pixels) in pictures {
        let mut id = i64::from(number);
        if id < 1 || !taken.insert(id) {
            renumbered.push(format!("PICT {number}"));
            id = next;
            next += 1;
        }
        w = w.max(pixels.width);
        h = h.max(pixels.height);
        let mut image = PartNode {
            kind: "image".to_string(),
            id,
            ..PartNode::default()
        };
        set(&mut image, "name", name.clone());
        set(
            &mut image,
            "rect",
            format!("0,0,{},{}", pixels.width, pixels.height),
        );
        image.props.push((
            "text".to_string(),
            Value::from(xt_image::encode_png(&pixels)),
        ));
        let mut card = PartNode {
            kind: "card".to_string(),
            ..PartNode::default()
        };
        set(&mut card, "name", name);
        card.children.push(image);
        stack.children.push(card);
    }
    for card in &mut stack.children {
        card.id = next;
        next += 1;
    }
    if !renumbered.is_empty() {
        notes.push(format!(
            "Some pictures share a number, or have one below 1, and were given new ones in the Pictures substack: {}",
            renumbered.join(", ")
        ));
    }
    set(&mut stack, "rect", format!("0,0,{w},{h}"));
    sort_props(&mut stack);
    stack
}

/// The Icons substack: one card with the icons in rows, so opening it
/// shows them all.
/// Every button that has the icon `old` has the icon `new`.
fn renumber_icon(node: &mut PartNode, old: i64, new: i64) {
    if node.kind == "button" {
        for (_, value) in node.props.iter_mut().filter(|(k, _)| k == "icon") {
            if value.text().trim().parse() == Ok(old) {
                *value = Value::from(new.to_string());
            }
        }
    }
    for child in &mut node.children {
        renumber_icon(child, old, new);
    }
}

fn icon_stack(icons: Vec<(PartNode, Pixels)>, next: &mut i64) -> PartNode {
    const COLUMNS: usize = 8;
    const CELL: usize = 48;
    let rows = icons.len().div_ceil(COLUMNS);
    let mut card = PartNode {
        kind: "card".to_string(),
        ..PartNode::default()
    };
    for (i, (mut node, pixels)) in icons.into_iter().enumerate() {
        if node.id == 0 {
            node.id = *next;
            *next += 1;
        }
        let (left, top) = (8 + (i % COLUMNS) * CELL, 8 + (i / COLUMNS) * CELL);
        set(
            &mut node,
            "rect",
            format!(
                "{left},{top},{},{}",
                left + pixels.width,
                top + pixels.height
            ),
        );
        set(&mut node, "resizequality", "normal");
        node.props.push((
            "text".to_string(),
            Value::from(xt_image::encode_png(&pixels)),
        ));
        card.children.push(node);
    }
    card.id = *next;
    *next += 1;
    let mut stack = PartNode {
        kind: "stack".to_string(),
        id: 1,
        ..PartNode::default()
    };
    set(&mut stack, "name", "Icons");
    let (w, h) = (16 + COLUMNS * CELL, 16 + rows.max(1) * CELL);
    set(&mut stack, "rect", format!("0,0,{w},{h}"));
    stack.children.push(card);
    sort_props(&mut stack);
    stack
}

const BLACK: [u8; 4] = [0, 0, 0, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];
const CLEAR: [u8; 4] = [255, 255, 255, 0];

/// Bit `x` of row `y` of a bitmap with `row_bytes` bytes a row.
fn bit(data: &[u8], row_bytes: usize, x: usize, y: usize) -> bool {
    data.get(y * row_bytes + x / 8)
        .is_some_and(|b| b & (0x80 >> (x % 8)) != 0)
}

fn pixels_from(width: usize, height: usize, at: impl Fn(usize, usize) -> [u8; 4]) -> Pixels {
    let mut p = Pixels::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) * 4;
            p.rgba[i..i + 4].copy_from_slice(&at(x, y));
        }
    }
    p
}

/// `ICON`: 32 by 32 pixels, one bit each, 128 bytes. HyperCard draws its
/// black pixels and the white ones inside the drawing, and lets what is
/// under the button show through the white ones that reach the edge: the
/// white connected to the border is clear (HyperCardPreview's
/// `Icon Mask.swift`, MIT, read for design: "This is what HyperCard does
/// to the icons").
fn icon(data: &[u8]) -> Result<Pixels, String> {
    if data.len() != 128 {
        return Err(format!("its data is {} bytes, not 128", data.len()));
    }
    // Fill from every white pixel on the border, through white pixels,
    // left, right, up, and down.
    let mut outside = [[false; 32]; 32];
    let mut todo: Vec<(usize, usize)> = (0..32)
        .flat_map(|i| [(i, 0), (i, 31), (0, i), (31, i)])
        .collect();
    while let Some((x, y)) = todo.pop() {
        if outside[y][x] || bit(data, 4, x, y) {
            continue;
        }
        outside[y][x] = true;
        if x > 0 {
            todo.push((x - 1, y));
        }
        if x < 31 {
            todo.push((x + 1, y));
        }
        if y > 0 {
            todo.push((x, y - 1));
        }
        if y < 31 {
            todo.push((x, y + 1));
        }
    }
    Ok(pixels_from(32, 32, |x, y| {
        if bit(data, 4, x, y) {
            BLACK
        } else if outside[y][x] {
            CLEAR
        } else {
            WHITE
        }
    }))
}

/// `ICN#`: an `ICON` and then its mask, 256 bytes: white where only the
/// mask is set, clear where neither is.
fn icon_with_mask(data: &[u8]) -> Result<Pixels, String> {
    if data.len() < 256 {
        return Err(format!("its data is {} bytes, not 256", data.len()));
    }
    let (image, mask) = data.split_at(128);
    Ok(pixels_from(32, 32, |x, y| {
        if bit(image, 4, x, y) {
            BLACK
        } else if bit(mask, 4, x, y) {
            WHITE
        } else {
            CLEAR
        }
    }))
}

/// `cicn`: a color icon. A pixel map's header (50 bytes), the mask's and
/// the black-and-white icon's bitmap headers (14 bytes each), a handle (4),
/// then the mask's bits, the black-and-white icon's bits, a color table,
/// and the pixels as indexes into it, 1, 2, 4, or 8 bits each.
fn color_icon(data: &[u8]) -> Result<Pixels, String> {
    let short = || "its data ends early".to_string();
    let u16_at = |at: usize| -> Result<usize, String> {
        let s = data.get(at..at + 2).ok_or_else(short)?;
        Ok(usize::from(u16::from_be_bytes([s[0], s[1]])))
    };
    let i16_at = |at: usize| -> Result<i32, String> { Ok(i32::from(u16_at(at)? as u16 as i16)) };
    // The pixel map: row bytes (the top bits are flags), bounds, and at
    // 32 the bits a pixel.
    let row_bytes = u16_at(4)? & 0x3FFF;
    let (top, left, bottom, right) = (i16_at(6)?, i16_at(8)?, i16_at(10)?, i16_at(12)?);
    let pixel_size = u16_at(32)?;
    let (width, height) = (
        (right - left).max(0) as usize,
        (bottom - top).max(0) as usize,
    );
    if width == 0 || height == 0 || width > 256 || height > 256 {
        return Err(format!("its size, {width} by {height}, is impossible"));
    }
    if !matches!(pixel_size, 1 | 2 | 4 | 8) {
        return Err(format!(
            "it has {pixel_size} bits a pixel, which isn't read yet"
        ));
    }
    if row_bytes * 8 < width * pixel_size {
        return Err("its rows are too short for its width".to_string());
    }
    let mask_row_bytes = u16_at(50 + 4)?;
    let icon_row_bytes = u16_at(64 + 4)?;
    let mask_at = 82;
    let icon_at = mask_at + mask_row_bytes * height;
    let table_at = icon_at + icon_row_bytes * height;
    // The color table: a seed (4), flags (2), the number of entries less
    // one (2), then each entry's value and red, green, and blue (16 bits
    // each; the high byte is kept).
    let count = u16_at(table_at + 6)? + 1;
    let mut colors = vec![[0u8, 0, 0]; 256];
    for i in 0..count.min(256) {
        let at = table_at + 8 + i * 8;
        let value = u16_at(at)? & 0xFF;
        let channel = |k: usize| -> Result<u8, String> { Ok((u16_at(at + 2 + k * 2)? >> 8) as u8) };
        colors[value] = [channel(0)?, channel(1)?, channel(2)?];
    }
    let pixels_at = table_at + 8 + count * 8;
    let mask = data.get(mask_at..icon_at).ok_or_else(short)?;
    let pixels = data
        .get(pixels_at..pixels_at + row_bytes * height)
        .ok_or_else(short)?;
    let per_byte = 8 / pixel_size;
    let index = |x: usize, y: usize| -> usize {
        let byte = pixels[y * row_bytes + x / per_byte];
        let shift = 8 - pixel_size * (x % per_byte + 1);
        usize::from((byte >> shift) & ((1u16 << pixel_size) - 1) as u8)
    };
    Ok(pixels_from(width, height, |x, y| {
        if mask_row_bytes > 0 && !bit(mask, mask_row_bytes, x, y) {
            return CLEAR;
        }
        let [r, g, b] = colors[index(x, y)];
        [r, g, b, 255]
    }))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn res(kind: &[u8; 4], id: i16, name: &[u8], data: Vec<u8>) -> Resource {
        Resource {
            kind: *kind,
            id,
            name: name.to_vec(),
            data,
        }
    }

    /// An ICON whose first row is black and the rest white.
    pub fn icon_data() -> Vec<u8> {
        let mut d = vec![0u8; 128];
        d[..4].fill(0xFF);
        d
    }

    /// A 2 by 2 cicn at 2 bits a pixel: colors 0 red, 1 green, 2 blue; the
    /// mask leaves the last pixel clear.
    pub fn cicn_data() -> Vec<u8> {
        let mut d = vec![0u8; 82];
        d[4..6].copy_from_slice(&0x8001u16.to_be_bytes()); // pixmap, 1 byte rows
        d[10..12].copy_from_slice(&2u16.to_be_bytes()); // bottom
        d[12..14].copy_from_slice(&2u16.to_be_bytes()); // right
        d[32..34].copy_from_slice(&2u16.to_be_bytes()); // 2 bits a pixel
        d[54..56].copy_from_slice(&1u16.to_be_bytes()); // mask row bytes
        d[68..70].copy_from_slice(&1u16.to_be_bytes()); // icon row bytes
        d.extend([0xC0, 0x80]); // mask: row 0 both, row 1 the first
        d.extend([0, 0]); // black-and-white icon
        d.extend([0, 0, 0, 0, 0, 0, 0, 2]); // table: 3 entries
        for (value, rgb) in [
            (0u16, [0xFFFFu16, 0, 0]),
            (1, [0, 0xFFFF, 0]),
            (2, [0, 0, 0xFFFF]),
        ] {
            d.extend(value.to_be_bytes());
            for c in rgb {
                d.extend(c.to_be_bytes());
            }
        }
        d.extend([0b0001_0000, 0b1000_0000]); // pixels: 0 1 / 2 0
        d
    }

    fn px(p: &Pixels, x: usize, y: usize) -> [u8; 4] {
        let at = (y * p.width + x) * 4;
        p.rgba[at..at + 4].try_into().unwrap()
    }

    #[test]
    fn mhc_16_icons_decode() {
        let p = icon(&icon_data()).unwrap();
        assert_eq!(
            (px(&p, 0, 0), px(&p, 31, 0), px(&p, 0, 1)),
            (BLACK, BLACK, CLEAR)
        );
        assert!(icon(&[0; 10]).unwrap_err().contains("not 128"));
        // A black square outline: white inside it stays white, outside is
        // clear.
        let mut square = vec![0u8; 128];
        for y in 4..12 {
            square[y * 4] = if y == 4 || y == 11 { 0xFF } else { 0x81 };
        }
        let p = icon(&square).unwrap();
        assert_eq!(
            (px(&p, 0, 4), px(&p, 3, 7), px(&p, 20, 7)),
            (BLACK, WHITE, CLEAR)
        );

        let mut both = icon_data();
        both.extend([0xFF; 128]);
        let p = icon_with_mask(&both).unwrap();
        assert_eq!((px(&p, 0, 0), px(&p, 0, 1)), (BLACK, WHITE));

        let p = color_icon(&cicn_data()).unwrap();
        assert_eq!((p.width, p.height), (2, 2));
        assert_eq!(px(&p, 0, 0), [255, 0, 0, 255]);
        assert_eq!(px(&p, 1, 0), [0, 255, 0, 255]);
        assert_eq!(px(&p, 0, 1), [0, 0, 255, 255]);
        assert_eq!(px(&p, 1, 1), CLEAR);
        assert!(color_icon(&cicn_data()[..90]).is_err());
    }

    #[test]
    fn mhc_16_icons_go_in_a_substack_with_their_numbers() {
        let mut stack = PartNode {
            kind: "stack".to_string(),
            ..PartNode::default()
        };
        let mut button = PartNode {
            kind: "button".to_string(),
            ..PartNode::default()
        };
        button.props.push(("icon".to_string(), Value::from("2002")));
        let mut card = PartNode {
            kind: "card".to_string(),
            ..PartNode::default()
        };
        card.children.push(button);
        stack.children.push(card);
        let rsrc = [
            res(b"ICON", 128, b"Star", icon_data()),
            res(b"cicn", 128, b"", cicn_data()),
            res(b"ICON", 129, b"", vec![0; 5]),
            res(b"XCMD", 5, b"Beep", vec![1, 2]),
            res(b"vers", 1, b"", vec![]),
        ];
        attach(&mut stack, &rsrc);
        let icons = stack.children.iter().find(|c| c.kind == "stack").unwrap();
        let card = &icons.children[0];
        let names: Vec<(i64, &str)> = card
            .children
            .iter()
            .map(|c| {
                (
                    c.id,
                    c.props.iter().find(|(k, _)| k == "name").unwrap().1.text(),
                )
            })
            .collect();
        assert_eq!(names, [(128, "cicn 128"), (129, "Star")]);
        assert!(card.id > 129);
        // TWO-3: a color icon keeps its colors.
        let follows = |i: usize| {
            card.children[i]
                .props
                .iter()
                .any(|(k, _)| k == "followcolors")
        };
        assert_eq!((follows(0), follows(1)), (false, true));
        let notes = stack.notes.join("\n");
        assert!(
            notes.contains("ICON 129 wasn't kept: its data is 5 bytes"),
            "{notes}"
        );
        assert!(
            notes.contains("given new ones in the Icons substack: ICON 128"),
            "{notes}"
        );
        assert!(
            notes.contains(
                "doesn't hold (HyperCard's own or the Home stack's, which aren't imported): 2002"
            ),
            "{notes}"
        );
        assert!(notes.contains("doesn't run: XCMD Beep"), "{notes}");
        assert!(
            notes.contains("aren't imported yet: 1 XCMD, 1 vers"),
            "{notes}"
        );
    }

    #[test]
    fn mhc_32_a_button_keeps_an_icon_with_a_number_below_1() {
        let button = |icon: &str| PartNode {
            kind: "button".to_string(),
            props: vec![("icon".to_string(), Value::from(icon))],
            ..PartNode::default()
        };
        let mut stack = PartNode {
            kind: "stack".to_string(),
            children: vec![button("-16491"), button("0"), button("128")],
            ..PartNode::default()
        };
        let rsrc = [
            res(b"ICON", -16491, b"Sound", icon_data()),
            res(b"ICON", 128, b"Star", icon_data()),
            res(b"ICN#", -16491, b"", [icon_data(), icon_data()].concat()),
        ];
        attach(&mut stack, &rsrc);
        let sound = (stack.children[3].children[0].children.iter())
            .find(|i| i.props.iter().any(|(_, v)| v.text() == "Sound"))
            .unwrap();
        let icon = |n: usize| stack.children[n].props[0].1.text().to_string();
        assert_eq!(icon(0), sound.id.to_string());
        assert_eq!((icon(1), icon(2)), ("0".to_string(), "128".to_string()));
        let notes = stack.notes.join("\n");
        assert!(!notes.contains("doesn't hold"), "{notes}");
        // TWO-3: black and white icons follow the colors.
        let follows = |i: &PartNode| i.props.iter().any(|(k, _)| k == "followcolors");
        let icons = &stack.children[3].children[0].children;
        assert_eq!(icons.iter().filter(|i| follows(i)).count(), 3);
    }

    #[test]
    fn mhc_19_pictures_go_in_a_substack_a_card_each() {
        // A version 1 picture, 10 by 10: a painted rectangle and text.
        let mut pict = vec![0, 0, 0, 0, 0, 0, 0, 10, 0, 10, 0x11, 0x01, 0x31];
        pict.extend([0, 0, 0, 0, 0, 5, 0, 5]);
        pict.extend([0x28, 0, 8, 0, 2, 2, b'H', b'i', 0xFF]);
        let mut stack = PartNode {
            kind: "stack".to_string(),
            ..PartNode::default()
        };
        let rsrc = [
            res(b"PICT", 200, b"Map", pict),
            res(b"PICT", 201, b"", vec![0; 4]),
        ];
        attach(&mut stack, &rsrc);
        let pictures = stack.children.iter().find(|c| c.kind == "stack").unwrap();
        let name = |n: &PartNode| {
            n.props
                .iter()
                .find(|(k, _)| k == "name")
                .unwrap()
                .1
                .text()
                .to_string()
        };
        assert_eq!(name(pictures), "Pictures");
        assert_eq!(pictures.children.len(), 1);
        let card = &pictures.children[0];
        assert_eq!(
            (name(card), card.children[0].id, name(&card.children[0])),
            ("Map".to_string(), 200, "Map".to_string())
        );
        assert!(card.id > 200);
        let notes = stack.notes.join("\n");
        assert!(
            notes.contains("In PICT 200, its text isn't drawn: \"Hi\""),
            "{notes}"
        );
        assert!(notes.contains("PICT 201 wasn't kept"), "{notes}");
    }

    #[test]
    fn mhc_20_a_palette_is_named_with_its_picture() {
        let mut stack = PartNode {
            kind: "stack".to_string(),
            ..PartNode::default()
        };
        let pict = vec![0, 0, 0, 0, 0, 0, 0, 4, 0, 4, 0x11, 0x01, 0xFF];
        let rsrc = [
            res(b"PLTE", 300, b"Tools", vec![1, 2, 3]),
            res(b"PICT", 300, b"Tools", pict),
        ];
        attach(&mut stack, &rsrc);
        let notes = stack.notes.join("\n");
        assert!(
            notes.contains("Palette \"Tools\" (PLTE 300) isn't imported yet: the layout of its buttons isn't documented; its picture is PICT 300 in the Pictures substack"),
            "{notes}"
        );
        assert!(
            !notes.contains("PLTE,") && !notes.contains("1 PLTE"),
            "{notes}"
        );
    }
}
