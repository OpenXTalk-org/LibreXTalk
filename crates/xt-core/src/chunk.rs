//! Chunk expressions: pick pieces out of a string, or put text into a piece.
//!
//! A chunk is a character, word, item, or line of a string (spec section 7).
//! Everything here works on byte ranges inside the string, so reading and
//! writing share one definition of where each piece starts and ends.
//!
//! Choices made here (see the spec's open questions):
//! - A character is a Unicode scalar value, not a grapheme cluster (CHK-11).
//! - Lines are separated by the lineDelimiter, items by the itemDelimiter,
//!   a table's rows by the rowDelimiter and its cells by the
//!   columnDelimiter (DLM-1), and words by runs of whitespace, a quoted
//!   string being one word (CHK-21). Paragraphs are split by returns
//!   whatever the lineDelimiter is (CHK-25); trueWords and sentences follow
//!   the Unicode rules (`segment.rs`, CHK-22, CHK-24).
//! - The empty string has no pieces at all.
//! - Reading a chunk that does not exist gives empty, with a warning for
//!   the host (CHK-15). Writing past the end of items or lines pads with
//!   delimiters; past the end of words or characters, the text goes at the
//!   end (CHK-16). Deleting a chunk that does not exist does nothing.

use crate::ast::{ChunkKind, Ordinal, Placement};
use crate::error::XtError;

/// The delimiters chunks are split by (DLM-1): `the itemDelimiter`, `the
/// lineDelimiter`, `the columnDelimiter`, and `the rowDelimiter`, as in
/// OpenXTalk; columns and rows are the table's cells and rows.
#[derive(Debug, Clone, PartialEq)]
pub struct Delims {
    pub item: String,
    pub line: String,
    pub column: String,
    pub row: String,
}

impl Default for Delims {
    fn default() -> Self {
        Delims {
            item: ",".to_string(),
            line: "\n".to_string(),
            column: "\t".to_string(),
            row: "\n".to_string(),
        }
    }
}

impl Delims {
    /// The delimiter between pieces of this kind; none for characters,
    /// words, bytes and tokens.
    pub fn of(&self, kind: ChunkKind) -> Option<&str> {
        match kind {
            ChunkKind::Item => Some(&self.item),
            ChunkKind::Line => Some(&self.line),
            ChunkKind::Row => Some(&self.row),
            ChunkKind::Cell | ChunkKind::Column => Some(&self.column),
            _ => None,
        }
    }
}

/// Which piece or pieces to pick, with any index already evaluated.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Selector {
    Ordinal(Ordinal),
    /// A 1-based index.
    Index(i64),
    /// A 1-based inclusive range.
    Range(i64, i64),
}

/// The byte range of each piece of `text`.
pub fn spans(text: &str, kind: ChunkKind, delim: &Delims) -> Vec<(usize, usize)> {
    if text.is_empty() {
        return Vec::new();
    }
    match kind {
        // A byte is a character where every character is one byte (BIN-4),
        // and a codeunit where every character is one unit (CHK-28).
        ChunkKind::Char | ChunkKind::Byte | ChunkKind::CodeUnit => text
            .char_indices()
            .map(|(i, c)| (i, i + c.len_utf8()))
            .collect(),
        ChunkKind::Line => split_spans(text, &delim.line),
        ChunkKind::Row => split_spans(text, &delim.row),
        ChunkKind::Item => split_spans(text, &delim.item),
        ChunkKind::Word | ChunkKind::Segment => word_spans(text),
        ChunkKind::Token => token_spans(text),
        ChunkKind::TrueWord => crate::segment::true_word_spans(text),
        ChunkKind::Sentence => crate::segment::sentence_spans(text),
        // A paragraph ends at a return; one at the very end ends the last
        // paragraph, as for lines (CHK-18, CHK-25).
        ChunkKind::Paragraph => split_spans(text, "\n"),
        // Cells are split by the columnDelimiter, a tab unless set (TBL-7,
        // DLM-1). A column has no one span; the functions here that take
        // one go row by row instead, and other callers see the cells of
        // the whole text.
        ChunkKind::Cell | ChunkKind::Column => split_spans(text, &delim.column),
    }
}

/// The rows of `text` as a table has them (TBL-6), split by the
/// rowDelimiter (DLM-1): one at the very end ends the last row rather than
/// starting an empty one.
fn table_lines<'t>(text: &'t str, delim: &Delims) -> Vec<&'t str> {
    if text.is_empty() {
        return Vec::new();
    }
    text.strip_suffix(delim.row.as_str())
        .unwrap_or(text)
        .split(delim.row.as_str())
        .collect()
}

/// The tokens of a line of script (CHK-17), as observed in OpenXTalk: words,
/// symbols, and quoted text without its quotes. Comments are left out.
fn token_spans(text: &str) -> Vec<(usize, usize)> {
    const ALONE: &str = "+-=*/[](){}<>,&";
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = text[i..].chars().next() {
        let rest = &text[i..];
        let end = |found: Option<usize>, after: usize| found.map_or(text.len(), |n| i + n + after);
        if c.is_whitespace() || c == ';' {
            i += c.len_utf8();
        } else if rest.starts_with("--") {
            i = end(rest.find('\n'), 0);
        } else if rest.starts_with("/*") {
            i = end(rest.find("*/"), 2);
        } else if c == '"' {
            match rest[1..].find(['"', '\n']) {
                Some(n) if rest[1 + n..].starts_with('"') => {
                    out.push((i + 1, i + 1 + n));
                    i += n + 2;
                }
                // No closing quote: nothing more on this line.
                found => i = end(found, 1),
            }
        } else if ALONE.contains(c) {
            let two = ["<=", ">=", "<>", "&&"].iter().any(|t| rest.starts_with(t));
            let n = if two { 2 } else { 1 };
            out.push((i, i + n));
            i += n;
        } else {
            let ends = |c: char| c.is_whitespace() || c == ';' || c == '"' || ALONE.contains(c);
            let n = rest.find(ends).unwrap_or(rest.len());
            out.push((i, i + n));
            i += n;
        }
    }
    out
}

/// The pieces between delimiters. One delimiter at the very end ends the
/// last piece rather than starting an empty one (CHK-18), as in HyperCard
/// and OpenXTalk: "a,b," has two items, "a" & return one line, "," one
/// empty item, and "a,b,," three, the last empty.
fn split_spans(text: &str, sep: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    for (idx, _) in text.match_indices(sep) {
        out.push((start, idx));
        start = idx + sep.len();
    }
    if start < text.len() || out.is_empty() {
        out.push((start, text.len()));
    }
    out
}

/// Whether `text` ends with the delimiter of this kind, which ends its last
/// piece (CHK-18).
fn ends_with_delimiter(text: &str, kind: ChunkKind, delim: &Delims) -> bool {
    delim
        .of(kind)
        .is_some_and(|sep| !sep.is_empty() && text.ends_with(sep))
}

/// The words of `text`: runs of characters between spaces, tabs, and
/// returns. A word that starts with a quotation mark runs to the next one,
/// spaces and all, and ends there, quotes included (CHK-21, as OpenXTalk
/// does, observed in OXT-Beyond 2026-12-23): `a "b c" d` has three words.
/// With no closing quote, the word runs to the end of the text. A quote
/// inside a word (`a"b`) is an ordinary character.
fn word_spans(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = text[i..].chars().next() {
        if c.is_whitespace() {
            i += c.len_utf8();
        } else if c == '"' {
            let end = text[i + 1..]
                .find('"')
                .map_or(text.len(), |n| i + 1 + n + 1);
            out.push((i, end));
            i = end;
        } else {
            let n = text[i..]
                .find(char::is_whitespace)
                .unwrap_or(text.len() - i);
            out.push((i, i + n));
            i += n;
        }
    }
    out
}

/// How many pieces of this kind `text` has.
pub fn count(text: &str, kind: ChunkKind, delim: &Delims) -> usize {
    if kind == ChunkKind::Byte {
        return crate::value::text_bytes(text).len();
    }
    if kind == ChunkKind::CodeUnit {
        return text.encode_utf16().count();
    }
    // The widest line's cells (TBL-6).
    if kind == ChunkKind::Column {
        return table_lines(text, delim)
            .iter()
            .map(|l| spans(l, ChunkKind::Cell, delim).len())
            .max()
            .unwrap_or(0);
    }
    spans(text, kind, delim).len()
}

/// Every piece of `text` of this kind, in order: for a column (TBL-6), each
/// column's text, one cell a line.
pub fn pieces(text: &str, kind: ChunkKind, delim: &Delims) -> Vec<String> {
    if kind == ChunkKind::Column {
        return (1..=count(text, kind, delim) as i64)
            .map(|i| read(text, kind, delim, &Selector::Index(i), 0).0)
            .collect();
    }
    if kind == ChunkKind::CodeUnit && has_pairs(text) {
        return text
            .encode_utf16()
            .map(|u| String::from_utf16_lossy(&[u]))
            .collect();
    }
    spans(text, kind, delim)
        .into_iter()
        .map(|(a, b)| text[a..b].to_string())
        .collect()
}

/// A column's selector as numbers (TBL-6): `last column`, `any column` and
/// -1 count the table's columns (its widest line), not each line's cells.
fn column_selector(text: &str, sel: &Selector, delim: &Delims, rand: u64) -> Selector {
    let (a, b) = resolve(sel, count(text, ChunkKind::Column, delim), rand);
    Selector::Range(a.max(1), b.max(1))
}

/// Is every character of `text` one byte (0 to 255), as in binary data?
fn one_byte_each(text: &str) -> bool {
    text.chars().all(|c| (c as u32) <= 0xFF)
}

/// Does `text` have a character of two codeunits (CHK-28)? One past U+FFFF,
/// such as an emoji, is a surrogate pair in UTF-16. Without any, a codeunit
/// is a character.
///
/// Text here can't hold half a pair, so a half that is read, or left behind
/// by a change, becomes the replacement character U+FFFD, which is one
/// codeunit too: counts and places stay right, and a range that has both
/// halves gives the whole character.
fn has_pairs(text: &str) -> bool {
    text.chars().any(|c| c.len_utf16() == 2)
}

/// Turn a selector into an inclusive 1-based range. `n` is how many pieces
/// there are, and `rand` supplies the choice for `any`.
/// A negative number counts from the end, as in LiveCode: -1 is the last
/// piece, -2 the one before it (CHK-12).
fn resolve(sel: &Selector, n: usize, rand: u64) -> (i64, i64) {
    let from_end = |i: i64| if i < 0 { n as i64 + i + 1 } else { i };
    match sel {
        Selector::Index(i) => (from_end(*i), from_end(*i)),
        Selector::Range(a, b) => (from_end(*a), from_end(*b)),
        Selector::Ordinal(o) => {
            let n = n as i64;
            let i = match o {
                Ordinal::Nth(k) => *k as i64,
                Ordinal::Last => n,
                // The middle of n pieces is piece n/2 + 1 (spec CHK-4).
                Ordinal::Middle => {
                    if n == 0 {
                        0
                    } else {
                        n / 2 + 1
                    }
                }
                Ordinal::Any => {
                    if n == 0 {
                        0
                    } else {
                        (rand % (n as u64)) as i64 + 1
                    }
                }
            };
            (i, i)
        }
    }
}

/// Read a chunk (CHK-15). An index or range that names no existing chunk
/// reads as empty, as in HyperCard, LiveCode, and OpenXTalk, and comes back
/// with a warning the engine hands to `Host::warn`. It is not an error, and
/// `the result` is left alone, because a chunk read is part of an expression,
/// not a command.
pub fn read(
    text: &str,
    kind: ChunkKind,
    delim: &Delims,
    sel: &Selector,
    rand: u64,
) -> (String, Option<String>) {
    // Bytes of text with wider characters: its UTF-8 bytes, shown one
    // character per byte (BIN-4).
    if kind == ChunkKind::Byte && !one_byte_each(text) {
        let bytes = crate::value::text_bytes(text);
        let n = bytes.len();
        let (a, b) = resolve(sel, n, rand);
        let Some((a, b)) = clip(a, b, n as i64) else {
            return (String::new(), Some(out_of_range("byte", a, b)));
        };
        let piece = crate::value::latin1_text(&bytes[(a - 1) as usize..b as usize]);
        return (piece, None);
    }
    if kind == ChunkKind::CodeUnit && has_pairs(text) {
        let units: Vec<u16> = text.encode_utf16().collect();
        let n = units.len();
        let (a, b) = resolve(sel, n, rand);
        let Some((a, b)) = clip(a, b, n as i64) else {
            return (String::new(), Some(out_of_range("codeunit", a, b)));
        };
        let piece = String::from_utf16_lossy(&units[(a - 1) as usize..b as usize]);
        return (piece, None);
    }
    // A column (TBL-6): that cell of each line, one a line; it exists if
    // any line has it.
    if kind == ChunkKind::Column {
        let sel = &column_selector(text, sel, delim, rand);
        let lines = table_lines(text, delim);
        let mut missing = None;
        let mut found = false;
        let cells: Vec<String> = lines
            .iter()
            .map(|l| {
                let (cell, warning) = read(l, ChunkKind::Cell, delim, sel, rand);
                found |= warning.is_none();
                missing = missing.take().or(warning);
                cell
            })
            .collect();
        let warning = if found || lines.is_empty() && missing.is_none() {
            None
        } else {
            missing.map(|w| w.replace("cell", "column"))
        };
        return (cells.join(&delim.row), warning);
    }
    let sp = spans(text, kind, delim);
    let n = sp.len() as i64;
    let (a, b) = resolve(sel, sp.len(), rand);
    let Some((a, b)) = clip(a, b, n) else {
        return (String::new(), Some(out_of_range(kind_name(kind), a, b)));
    };
    let piece = text[sp[(a - 1) as usize].0..sp[(b - 1) as usize].1].to_string();
    (piece, None)
}

/// The part of the range `a to b` that exists among `n` pieces, or `None`
/// when none of it does (CHK-15): `word 3 to 9` of four words is words 3
/// to 4.
fn clip(a: i64, b: i64, n: i64) -> Option<(i64, i64)> {
    let (a, b) = (a.max(1), b.min(n));
    (a <= b).then_some((a, b))
}

/// The warning for a chunk that names nothing (CHK-15).
fn out_of_range(kind: &str, a: i64, b: i64) -> String {
    let which = if a == b {
        a.to_string()
    } else {
        format!("{a} to {b}")
    };
    format!("Chunk expression out of range: {kind} {which} of this text does not exist, so it reads as empty")
}

fn kind_name(kind: ChunkKind) -> &'static str {
    match kind {
        ChunkKind::Char => "character",
        ChunkKind::Byte => "byte",
        ChunkKind::CodeUnit => "codeunit",
        ChunkKind::Word => "word",
        ChunkKind::Token => "token",
        ChunkKind::TrueWord => "trueWord",
        ChunkKind::Segment => "segment",
        ChunkKind::Sentence => "sentence",
        ChunkKind::Paragraph => "paragraph",
        ChunkKind::Item => "item",
        ChunkKind::Line => "line",
        ChunkKind::Row => "row",
        ChunkKind::Cell => "cell",
        ChunkKind::Column => "column",
    }
}

/// Find the byte range to write to. Returns the text to edit, which may have
/// been padded, with the range inside it.
fn locate(
    base: &str,
    kind: ChunkKind,
    delim: &Delims,
    sel: &Selector,
    rand: u64,
) -> Result<(String, usize, usize), XtError> {
    if kind == ChunkKind::Byte && !one_byte_each(base) {
        return Err(XtError::new(
            "Can't change a byte of text with characters wider than a byte; use char",
        ));
    }
    let sp = spans(base, kind, delim);
    let n = sp.len();
    let (mut a, mut b) = resolve(sel, n, rand);
    // `first`, `last`, `middle`, and `any` of nothing mean the first piece.
    if n == 0 && matches!(sel, Selector::Ordinal(_)) {
        a = 1;
        b = 1;
    }

    if a >= 1 && b >= a && (b as usize) <= n {
        return Ok((
            base.to_string(),
            sp[(a - 1) as usize].0,
            sp[(b - 1) as usize].1,
        ));
    }

    // Out of range (CHK-16): never an error, as in HyperCard and LiveCode
    // (as remembered; check against OpenXTalk).
    if n == 0 || a > n as i64 {
        // Beyond the end. Items and lines grow by adding delimiters, so the
        // new text becomes piece `a`; characters, words, and bytes have no
        // empty pieces to add, so the text goes at the very end.
        let pad_with = delim.of(kind);
        let mut padded = base.to_string();
        if let Some(pad) = pad_with {
            let mut missing = if n == 0 { a - 1 } else { a - n as i64 };
            // A delimiter already at the end starts the next piece (CHK-18).
            if n > 0 && ends_with_delimiter(base, kind, delim) {
                missing -= 1;
            }
            padded.push_str(&pad.repeat(missing.max(0) as usize));
        }
        let end = padded.len();
        return Ok((padded, end, end));
    }
    // Partly before the start or past the end: what exists of the range.
    // A range that ends before it starts (`char 3 to 2`) is the empty spot
    // just before piece `a`, so the text is inserted there.
    let a = a.max(1);
    if b < a {
        let at = sp[(a - 1) as usize].0;
        return Ok((base.to_string(), at, at));
    }
    let b = b.min(n as i64);
    Ok((
        base.to_string(),
        sp[(a - 1) as usize].0,
        sp[(b - 1) as usize].1,
    ))
}

/// Where to write codeunits (CHK-28), out of `n`, as `locate` places
/// characters (CHK-16): past the end is the very end, and a range that ends
/// before it starts is the spot before it.
fn unit_range(sel: &Selector, n: usize, rand: u64) -> (usize, usize) {
    let (a, b) = resolve(sel, n, rand);
    let start = (a.max(1) - 1).min(n as i64);
    let end = b.clamp(start, n as i64);
    (start as usize, end as usize)
}

/// The character range (start, end) of the chunk named by `path` inside
/// `base`, for properties of chunks of fields (STY-3). Parts past the end
/// are left out; a chunk that doesn't exist at all is None.
pub fn char_range(
    base: &str,
    path: &[(ChunkKind, Selector)],
    delim: &Delims,
    rand: u64,
) -> Option<(usize, usize)> {
    let (mut start, mut end) = (0usize, base.len());
    for (kind, sel) in path {
        let piece = &base[start..end];
        if *kind == ChunkKind::CodeUnit && has_pairs(piece) {
            // The characters the units are in: half of one can't be styled
            // or selected (CHK-28).
            let n = piece.encode_utf16().count();
            let (a, b) = resolve(sel, n, rand);
            let (a, b) = clip(a, b, n as i64)?;
            let mut unit = 0;
            let mut within = None;
            for (at, c) in piece.char_indices() {
                let (first, last) = (unit + 1, unit + c.len_utf16() as i64);
                if last >= a && first <= b {
                    let from = within.map_or(at, |(from, _)| from);
                    within = Some((from, at + c.len_utf8()));
                }
                unit = last;
            }
            let (s, e) = within?;
            end = start + e;
            start += s;
            continue;
        }
        let sp = spans(piece, *kind, delim);
        let n = sp.len();
        let (a, b) = resolve(sel, n, rand);
        let (a, b) = (a.max(1), b.min(n as i64));
        if n == 0 || a > b {
            return None;
        }
        let (s, e) = (sp[(a - 1) as usize].0, sp[(b - 1) as usize].1);
        end = start + e;
        start += s;
    }
    let chars = |byte: usize| base[..byte].chars().count();
    Some((chars(start), chars(end)))
}

/// Put `value` into the chunk named by `path` inside `base`. The path starts
/// with the chunk nearest the variable, so `word 2 of line 3 of x` is
/// [line 3, word 2].
pub fn put(
    base: &str,
    path: &[(ChunkKind, Selector)],
    placement: Placement,
    value: &str,
    delim: &Delims,
    rand: u64,
) -> Result<String, XtError> {
    let Some((first, rest)) = path.split_first() else {
        return Ok(match placement {
            Placement::Into => value.to_string(),
            Placement::Before => format!("{value}{base}"),
            Placement::After => format!("{base}{value}"),
        });
    };
    let (kind, sel) = first;
    // A column (TBL-6): line k of the value goes in that cell of line k;
    // lines are added for a longer value, and the cells of lines past the
    // value's get empty.
    if *kind == ChunkKind::Column {
        let sel = &column_selector(base, sel, delim, rand);
        let mut lines: Vec<String> = table_lines(base, delim)
            .into_iter()
            .map(String::from)
            .collect();
        let values = table_lines(value, delim);
        if values.len() > lines.len() {
            lines.resize(values.len(), String::new());
        }
        let mut path = vec![(ChunkKind::Cell, *sel)];
        path.extend_from_slice(rest);
        for (k, line) in lines.iter_mut().enumerate() {
            let v = values.get(k).copied().unwrap_or("");
            *line = put(line, &path, placement, v, delim, rand)?;
        }
        let ends = if base.ends_with(delim.row.as_str()) {
            delim.row.as_str()
        } else {
            ""
        };
        return Ok(format!("{}{ends}", lines.join(&delim.row)));
    }
    if *kind == ChunkKind::CodeUnit && has_pairs(base) {
        let units: Vec<u16> = base.encode_utf16().collect();
        let (start, end) = unit_range(sel, units.len(), rand);
        let middle = &units[start..end];
        let middle: Vec<u16> = match placement {
            // Text beside a half leaves the pair's halves as they are, so
            // putting nothing there changes nothing.
            Placement::Before if rest.is_empty() => {
                value.encode_utf16().chain(middle.iter().copied()).collect()
            }
            Placement::After if rest.is_empty() => {
                middle.iter().copied().chain(value.encode_utf16()).collect()
            }
            _ => {
                let inner = String::from_utf16_lossy(middle);
                let inner = put(&inner, rest, placement, value, delim, rand)?;
                inner.encode_utf16().collect()
            }
        };
        return Ok(String::from_utf16_lossy(
            &[&units[..start], &middle, &units[end..]].concat(),
        ));
    }
    let (text, start, end) = locate(base, *kind, delim, sel, rand)?;
    let updated = put(&text[start..end], rest, placement, value, delim, rand)?;
    Ok(format!("{}{}{}", &text[..start], updated, &text[end..]))
}

/// The byte range that deleting this chunk removes: the chunk itself plus
/// one delimiter. That is the delimiter after it, or the one before it when
/// it is the last chunk. Characters have no delimiter, and a token or a
/// trueWord goes alone, leaving the spaces and punctuation around it
/// (CHK-22, CHK-17, observed in OXT-Beyond 2026-12-23).
fn removal_range(
    text: &str,
    kind: ChunkKind,
    delim: &Delims,
    sel: &Selector,
    rand: u64,
) -> Option<(usize, usize)> {
    let sp = spans(text, kind, delim);
    let n = sp.len() as i64;
    let (a, b) = resolve(sel, sp.len(), rand);
    let a = a.max(1);
    let b = b.min(n);
    if a > b {
        return None;
    }
    let (a, b) = (a as usize, b as usize); // 1-based and inclusive
    let (start, end) = (sp[a - 1].0, sp[b - 1].1);
    if matches!(
        kind,
        ChunkKind::Char
            | ChunkKind::Byte
            | ChunkKind::CodeUnit
            | ChunkKind::Token
            | ChunkKind::TrueWord
    ) {
        Some((start, end))
    } else if b < sp.len() {
        Some((start, sp[b].0))
    } else if let Some(sep) = trailing_delimiter(text, kind, delim, end) {
        // The last piece with one delimiter after it, which ends it
        // (CHK-18): the two go together, so deleting the only line of
        // "a" & return leaves empty, and the one before it stays (CHK-27).
        Some((start, end + sep))
    } else if a > 1 {
        Some((sp[a - 2].1, end))
    } else {
        Some((start, end))
    }
}

/// The length of the delimiter right after byte `end` when it is the very
/// end of the text (CHK-18): a return for lines and paragraphs, the
/// itemDelimiter for items, and so on.
fn trailing_delimiter(text: &str, kind: ChunkKind, delim: &Delims, end: usize) -> Option<usize> {
    let sep = match kind {
        ChunkKind::Paragraph => "\n",
        _ => delim.of(kind)?,
    };
    (!sep.is_empty() && text.len() == end + sep.len() && text[end..] == *sep).then_some(sep.len())
}

/// Delete the chunk named by `path` from `base`. A chunk that does not exist
/// is ignored. The path starts with the chunk nearest the variable.
pub fn delete(base: &str, path: &[(ChunkKind, Selector)], delim: &Delims, rand: u64) -> String {
    let Some((first, rest)) = path.split_first() else {
        return base.to_string();
    };
    let (kind, sel) = first;
    // A column (TBL-6): that cell, and its tab, from every line.
    if *kind == ChunkKind::Column {
        let mut path = vec![(ChunkKind::Cell, column_selector(base, sel, delim, rand))];
        path.extend_from_slice(rest);
        let lines: Vec<String> = table_lines(base, delim)
            .into_iter()
            .map(|l| delete(l, &path, delim, rand))
            .collect();
        let ends = if base.ends_with(delim.row.as_str()) {
            delim.row.as_str()
        } else {
            ""
        };
        return format!("{}{ends}", lines.join(&delim.row));
    }
    if *kind == ChunkKind::CodeUnit && has_pairs(base) {
        let units: Vec<u16> = base.encode_utf16().collect();
        let (a, b) = resolve(sel, units.len(), rand);
        let Some((a, b)) = clip(a, b, units.len() as i64) else {
            return base.to_string();
        };
        let (start, end) = ((a - 1) as usize, b as usize);
        let inner = if rest.is_empty() {
            Vec::new()
        } else {
            let inner = String::from_utf16_lossy(&units[start..end]);
            let inner = delete(&inner, rest, delim, rand);
            inner.encode_utf16().collect()
        };
        return String::from_utf16_lossy(&[&units[..start], &inner, &units[end..]].concat());
    }
    if rest.is_empty() {
        return match removal_range(base, *kind, delim, sel, rand) {
            Some((s, e)) => format!("{}{}", &base[..s], &base[e..]),
            None => base.to_string(),
        };
    }
    // A chunk of a chunk: find the outer piece, delete inside it, put it back.
    let sp = spans(base, *kind, delim);
    let (a, b) = resolve(sel, sp.len(), rand);
    if a >= 1 && b >= a && (b as usize) <= sp.len() {
        let start = sp[(a - 1) as usize].0;
        let end = sp[(b - 1) as usize].1;
        let inner = delete(&base[start..end], rest, delim, rand);
        return format!("{}{}{}", &base[..start], inner, &base[end..]);
    }
    base.to_string()
}
