//! What a font file says of itself (FNT-8): the names and styles of the
//! fonts in it. Only as much of TrueType and OpenType is read as that needs;
//! drawing with the font is the backend's work.
//!
//! Every number in the file may be wrong, so each read is checked: a file
//! that isn't a font, or is cut short, gives no fonts.

/// One font of a file. A collection (`.ttc`) has several.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    /// The family, by which scripts and menus know it: "Inter".
    pub family: String,
    /// The family's name in programs that know four styles a family, when
    /// it is another: "Inter Light".
    pub also: Option<String>,
    /// The lightest and boldest it has: the same, but in a variable font.
    pub weight: (u16, u16),
    pub italic: bool,
}

fn be16(b: &[u8], at: usize) -> Option<u16> {
    let two = b.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes(two.try_into().ok()?))
}

fn be32(b: &[u8], at: usize) -> Option<usize> {
    let four = b.get(at..at.checked_add(4)?)?;
    usize::try_from(u32::from_be_bytes(four.try_into().ok()?)).ok()
}

/// Where each font in the file starts.
fn starts(file: &[u8]) -> Vec<usize> {
    match file.get(..4) {
        Some(b"ttcf") => {
            let count = be32(file, 8).unwrap_or(0).min(256);
            (0..count).filter_map(|n| be32(file, 12 + 4 * n)).collect()
        }
        Some([0, 1, 0, 0] | b"OTTO" | b"true") => vec![0],
        _ => Vec::new(),
    }
}

/// The tables of the font that starts at `start`: tag, and its bytes.
fn tables(file: &[u8], start: usize) -> Option<Vec<(&[u8], &[u8])>> {
    let count = usize::from(be16(file, start.checked_add(4)?)?);
    (0..count)
        .map(|n| {
            let entry = start + 12 + 16 * n;
            let (at, len) = (be32(file, entry + 8)?, be32(file, entry + 12)?);
            let data = file.get(at..at.checked_add(len)?)?;
            Some((file.get(entry..entry + 4)?, data))
        })
        .collect()
}

fn table<'a>(tables: &[(&[u8], &'a [u8])], tag: &[u8; 4]) -> Option<&'a [u8]> {
    let found = tables.iter().find(|(t, _)| *t == tag)?;
    Some(found.1)
}

/// The fonts in a file, in its order; none if it isn't a font file.
pub fn faces(file: &[u8]) -> Vec<Face> {
    let each = starts(file).into_iter();
    each.filter_map(|start| face(&tables(file, start)?))
        .collect()
}

fn face(tables: &[(&[u8], &[u8])]) -> Option<Face> {
    let names = table(tables, b"name")?;
    let plain = name(names, 1);
    let family = name(names, 16).or_else(|| plain.clone())?;
    let style = table(tables, b"OS/2");
    let weight = style.and_then(|t| be16(t, 4)).unwrap_or(400);
    let weight = weight.clamp(1, 1000);
    let italic = style.and_then(|t| be16(t, 62)).unwrap_or(0) & 0x201 != 0;
    Some(Face {
        also: plain.filter(|p| *p != family),
        weight: table(tables, b"fvar")
            .and_then(weights)
            .unwrap_or((weight, weight)),
        family,
        italic,
    })
}

/// Does a font in the file ask not to be embedded in documents without its
/// maker's permission? (OS/2's fsType: only its strictest setting does.)
pub fn is_restricted(file: &[u8]) -> bool {
    starts(file).into_iter().any(|start| {
        let style = tables(file, start).and_then(|t| table(&t, b"OS/2"));
        style.and_then(|t| be16(t, 8)).unwrap_or(0) & 0xF == 2
    })
}

/// A variable font's range of weights, if it has one.
fn weights(fvar: &[u8]) -> Option<(u16, u16)> {
    let first = usize::from(be16(fvar, 4)?);
    let (count, size) = (be16(fvar, 8)?, be16(fvar, 10)?);
    let axis = (0..usize::from(count))
        .map(|n| first + n * usize::from(size))
        .find(|at| fvar.get(*at..*at + 4) == Some(b"wght"))?;
    // Numbers with 16 bits after the point.
    let (low, high) = (be16(fvar, axis + 4)?, be16(fvar, axis + 12)?);
    (1 <= low && low <= high && high <= 1000).then_some((low, high))
}

/// A name by its number, in English where the font has it: systems list a
/// font by that, whatever language they are in.
fn name(table: &[u8], number: u16) -> Option<String> {
    let count = usize::from(be16(table, 2)?);
    let texts = usize::from(be16(table, 4)?);
    let mut best: Option<(u8, String)> = None;
    for n in 0..count {
        let at = 6 + 12 * n;
        if be16(table, at + 6)? != number {
            continue;
        }
        let (platform, language) = (be16(table, at)?, be16(table, at + 4)?);
        let rank = match (platform, language) {
            (3, 0x409) => 0,
            (0, _) => 1,
            (1, 0) => 2,
            (3, _) => 3,
            _ => continue,
        };
        let (len, from) = (be16(table, at + 8)?, be16(table, at + 10)?);
        let from = texts + usize::from(from);
        let Some(bytes) = table.get(from..from + usize::from(len)) else {
            continue;
        };
        let text = if platform == 1 {
            bytes
                .iter()
                .map(|b| if b.is_ascii() { char::from(*b) } else { '?' })
                .collect()
        } else {
            let units: Vec<u16> = bytes
                .as_chunks()
                .0
                .iter()
                .map(|two| u16::from_be_bytes(*two))
                .collect();
            String::from_utf16_lossy(&units)
        };
        // One line, as the fontNames has one font on each.
        let text: String = text.chars().filter(|c| !c.is_control()).collect();
        let text = text.trim().to_string();
        if !text.is_empty() && best.as_ref().is_none_or(|(r, _)| rank < *r) {
            best = Some((rank, text));
        }
    }
    best.map(|(_, text)| text)
}

/// The font at `index` in `faces` as a file of its own, for a backend that
/// takes one font a file, as browsers do; `None` if the file is that
/// already.
pub fn alone(file: &[u8], index: usize) -> Option<Vec<u8>> {
    if file.get(..4) != Some(b"ttcf") {
        return None;
    }
    // Counted as `faces` does, which leaves out those it can't read.
    let (start, tables) = starts(file)
        .into_iter()
        .filter_map(|start| Some((start, tables(file, start)?)))
        .filter(|(_, tables)| face(tables).is_some())
        .nth(index)?;
    let head = 12 + 16 * tables.len();
    let mut out = file.get(start..start + head)?.to_vec();
    for (n, (_, data)) in tables.iter().enumerate() {
        let at = u32::try_from(out.len()).ok()?;
        out[12 + 16 * n + 8..][..4].copy_from_slice(&at.to_be_bytes());
        out.extend_from_slice(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    Some(out)
}
