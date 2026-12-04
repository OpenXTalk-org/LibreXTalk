//! SVG pictures for images (DRW-1, BIN-9).
//!
//! LiveCode scripts turn SVG into a drawing for an image to hold:
//! `set the text of image 1 to drawingSvgCompile(tSVG)`. Our images hold SVG
//! itself, so here that only makes it ready: binary data, with the namespace
//! a browser needs before it draws SVG as a picture.

use crate::error::XtError;
use crate::value::Value;

/// Where `what` starts in `bytes`, at `from` or later.
fn find(bytes: &[u8], what: &[u8], from: usize) -> Option<usize> {
    let rest = bytes.get(from..)?;
    let at = rest.windows(what.len()).position(|w| w == what)?;
    Some(from + at)
}

/// Where the `<svg` tag starts, if these bytes are an SVG picture. What may
/// come before it is skipped, however long it is: drawing programs write
/// comments and a document type there.
pub fn root(bytes: &[u8]) -> Option<usize> {
    // A byte order mark, which some editors put first.
    let mut at = if bytes.starts_with(b"\xEF\xBB\xBF") {
        3
    } else {
        0
    };
    loop {
        while bytes.get(at)?.is_ascii_whitespace() {
            at += 1;
        }
        let rest = &bytes[at..];
        if rest.starts_with(b"<svg") {
            let next = rest.get(4)?;
            return (next.is_ascii_whitespace() || matches!(next, b'>' | b'/')).then_some(at);
        } else if rest.starts_with(b"<!--") {
            at = find(bytes, b"-->", at + 4)? + 3;
        } else if rest.starts_with(b"<?") {
            at = find(bytes, b"?>", at)? + 2;
        } else if rest.starts_with(b"<!") {
            // A document type may hold declarations of its own in [ ].
            let end = find(bytes, b">", at)?;
            at = match find(&bytes[..end], b"[", at) {
                Some(open) => find(bytes, b">", find(bytes, b"]", open)?)? + 1,
                None => end + 1,
            };
        } else {
            return None;
        }
    }
}

/// `drawingSvgCompile(svg)` (DRW-1): the SVG as binary data for an image.
pub fn compile(svg: &Value) -> Result<Value, XtError> {
    // Text becomes UTF-8, which is what SVG is unless it says otherwise.
    // Data, such as a file's bytes, is in its own encoding already.
    let mut bytes = if svg.is_data() {
        svg.bytes().to_vec()
    } else {
        // An encoding it names was for the file it came from.
        let text = svg.text().trim_start_matches('\u{feff}').trim_start();
        let declared = text.strip_prefix("<?xml ").and_then(|t| t.split_once("?>"));
        declared.map_or(text, |(_, rest)| rest).as_bytes().to_vec()
    };
    let start = root(&bytes).ok_or_else(|| XtError::new("drawingSvgCompile: that is not SVG"))?;
    let end = find(&bytes, b">", start).unwrap_or(bytes.len());
    if find(&bytes[..end], b"xmlns=", start).is_none() {
        let name_end = start + b"<svg".len();
        bytes.splice(
            name_end..name_end,
            *b" xmlns=\"http://www.w3.org/2000/svg\"",
        );
    }
    Ok(Value::from(bytes))
}
