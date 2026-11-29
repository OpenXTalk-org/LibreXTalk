//! Reading OpenXTalk and LiveCode stack files (CLAUDE.md 5.12, rules OXT-1
//! to OXT-4).
//!
//! Written from "The OXT stack file formats" (Seth Morrow, 2026-11-19, in
//! the repository root), docs only: no engine source was read (CLEANROOM.md).
//! Two kinds of file:
//!
//! - **Script-only stacks** (`.livecodescript`, `.oxtscript`): a line
//!   `script "Name"` (perhaps `with behavior "Other"`), then the stack's
//!   script. Read completely ([`read_script_only`], OXT-1).
//! - **Binary stacks** (`.livecode`, `.oxtstack`, `.rev`, `.mc`): `REVO` and a
//!   version, or the older MetaCard header, then big-endian tagged records.
//!   The header is read ([`read_header`], OXT-2) and typed values can be
//!   decoded ([`read_typed_value`], OXT-3); reading the objects waits on the
//!   per-kind flag bits, which the document names but doesn't number.
//!
//! What an import can't keep goes in [`PartNode::notes`], which the engine
//! shows in `the result` after `open stack` (OXT-4): never dropped silently.

use xt_core::{format_number, Array, PartNode, Value, XtError};

/// The newest binary format this reader knows (the document's 8100).
pub const NEWEST_VERSION: u32 = 8100;

/// Is this a script-only stack? After an optional byte-order mark, the
/// text begins with `script "`, ignoring case.
pub fn is_script_only(bytes: &[u8]) -> bool {
    let text = decode_text(bytes);
    let start = text.trim_start();
    start.len() >= 8 && start[..8].eq_ignore_ascii_case("script \"")
}

/// Is this a binary OXT or LiveCode stack? `REVO` and a version, or the
/// MetaCard shell header.
pub fn is_binary(bytes: &[u8]) -> bool {
    bytes.starts_with(b"REVO")
        || (bytes.starts_with(b"#!") && find(bytes, b"# MetaCard ").is_some())
}

/// Text of a script-only stack: a UTF-8 or UTF-16 byte-order mark says
/// which; with none, UTF-8 if it is valid, else Latin-1 (the document's
/// "native" text). Line breaks become LF.
fn decode_text(bytes: &[u8]) -> String {
    let text = if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        String::from_utf8_lossy(rest).into_owned()
    } else if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        utf16(rest, u16::from_le_bytes)
    } else if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        utf16(rest, u16::from_be_bytes)
    } else {
        match std::str::from_utf8(bytes) {
            Ok(t) => t.to_string(),
            Err(_) => bytes.iter().map(|&b| b as char).collect(),
        }
    };
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn utf16(bytes: &[u8], word: fn([u8; 2]) -> u16) -> String {
    let words: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|p| word(*p)).collect();
    String::from_utf16_lossy(&words)
}

/// A script-only stack (OXT-1): its name and its script, on a stack with
/// one background and one card, as libreXTalk stacks have. A behavior it
/// names is listed in the notes, because libreXTalk has no behaviors yet.
pub fn read_script_only(bytes: &[u8]) -> Result<PartNode, XtError> {
    let text = decode_text(bytes);
    let text = text.trim_start();
    let (first, script) = text.split_once('\n').unwrap_or((text, ""));
    let bad =
        || XtError::new("A script-only stack must start with a line such as: script \"Name\"");
    let after = first.get(8..).ok_or_else(bad)?;
    let end = after.find('"').ok_or_else(bad)?;
    let name = &after[..end];
    let rest = after[end + 1..].trim();
    let mut stack = PartNode {
        kind: "stack".to_string(),
        id: 1,
        script: script.to_string(),
        ..PartNode::default()
    };
    stack.props.push(("name".to_string(), Value::from(name)));
    if !rest.is_empty() {
        let behavior = rest
            .strip_prefix("with behavior")
            .or_else(|| rest.strip_prefix("with behaviour"))
            .map(|b| b.trim().trim_matches('"').to_string());
        match behavior {
            Some(other) => stack.notes.push(format!(
                "The stack's behavior (stack \"{other}\") isn't kept: libreXTalk has no behaviors yet"
            )),
            None => return Err(bad()),
        }
    }
    stack.children.push(PartNode {
        kind: "background".to_string(),
        id: 1,
        ..PartNode::default()
    });
    stack.children.push(PartNode {
        kind: "card".to_string(),
        id: 2,
        background: Some(1),
        ..PartNode::default()
    });
    Ok(stack)
}

/// What the fixed start of a binary stack says (OXT-2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// 2700, 5500, 7000, 8000, 8100; below 2700 for a MetaCard header.
    pub version: u32,
    /// True when 8-bit text is MacRoman (written on macOS), else Latin-1.
    pub mac_roman: bool,
    /// Where the mainstack's record starts.
    pub stack_at: usize,
}

/// Read a binary stack's header (OXT-2): the version, the character set,
/// and where the stack record begins. Refuses what the document says the
/// engine refuses: newer versions, encrypted stacks, damaged headers.
pub fn read_header(bytes: &[u8]) -> Result<Header, XtError> {
    let (version, at) = if bytes.starts_with(b"REVO") {
        let digits = bytes.get(4..8).ok_or_else(corrupted)?;
        let mut version = 0u32;
        for (&c, weight) in digits.iter().zip([1000, 100, 10, 1]) {
            let value = match c {
                b'0'..=b'9' => c - b'0',
                b'A'..=b'Z' => c - b'A' + 10,
                b'a'..=b'z' => c - b'a' + 36,
                _ => return Err(corrupted()),
            };
            version += u32::from(value) * weight;
        }
        (version, 8)
    } else {
        // The MetaCard header: a 255-byte shell script naming the version.
        let mark = find(bytes, b"# MetaCard ").ok_or_else(corrupted)?;
        if mark == 0 || bytes[mark - 1] != b'\n' || (mark >= 2 && bytes[mark - 2] == b'\r') {
            return Err(XtError::new(
                "This stack was damaged by a file transfer that wasn't binary",
            ));
        }
        let rest = &bytes[mark + 11..];
        let end = rest
            .iter()
            .position(|c| !(c.is_ascii_digit() || *c == b'.'))
            .unwrap_or(rest.len());
        let text = std::str::from_utf8(&rest[..end]).map_err(|_| corrupted())?;
        let (major, minor) = text.split_once('.').unwrap_or((text, "0"));
        let n = |s: &str| s.chars().next().and_then(|c| c.to_digit(10)).unwrap_or(0);
        (n(major) * 1000 + n(minor) * 100, 255)
    };
    if version > NEWEST_VERSION {
        return Err(XtError::new(format!(
            "This stack was made by a newer version (file format {version}) than libreXTalk can read ({NEWEST_VERSION})"
        )));
    }
    let charset = *bytes.get(at).ok_or_else(corrupted)?;
    let home = *bytes.get(at + 1).ok_or_else(corrupted)?;
    // A legacy empty string (u16 0), and two more for an old Home stack.
    let mut stack_at = at + 4;
    if home == 1 {
        stack_at += 4;
    }
    match bytes.get(stack_at) {
        Some(3) => {}
        Some(22) => return Err(XtError::new(
            "This stack is encrypted (password-protected), and encrypted stacks can't be opened",
        )),
        _ => return Err(corrupted()),
    }
    Ok(Header {
        version,
        mac_roman: charset == 1,
        stack_at,
    })
}

/// A binary stack (OXT-2): the header is read, so the version is known;
/// reading its objects is not built yet.
pub fn read_binary(bytes: &[u8]) -> Result<PartNode, XtError> {
    let header = read_header(bytes)?;
    Err(XtError::new(format!(
        "This is an OpenXTalk or LiveCode stack (file format {}). Reading the objects of binary stacks isn't built yet; script-only stacks (.livecodescript, .oxtscript) open now",
        header.version
    )))
}

fn corrupted() -> XtError {
    XtError::new("This stack file is damaged (its header is not one OpenXTalk or LiveCode writes)")
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Reads big-endian numbers and the document's strings from bytes.
pub struct Reader<'a> {
    bytes: &'a [u8],
    pub pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Reader { bytes, pos: 0 }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], XtError> {
        let end = self.pos.checked_add(n).filter(|e| *e <= self.bytes.len());
        let end = end.ok_or_else(|| XtError::new("The stack file ends too soon"))?;
        let slice = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    pub fn u8(&mut self) -> Result<u8, XtError> {
        Ok(self.take(1)?[0])
    }

    pub fn u16(&mut self) -> Result<u16, XtError> {
        let b = self.take(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]))
    }

    pub fn u32(&mut self) -> Result<u32, XtError> {
        let b = self.take(4)?;
        Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    /// One u16, or two when bit 15 of the first is set.
    pub fn u16or32(&mut self) -> Result<u32, XtError> {
        let w1 = u32::from(self.u16()?);
        if w1 & 0x8000 == 0 {
            return Ok(w1);
        }
        let w2 = u32::from(self.u16()?);
        Ok((w1 & 0x7FFF) | (w2 << 15))
    }

    /// A modern string (format 7000 and later): a u16or32 byte count, then
    /// UTF-8.
    pub fn string(&mut self) -> Result<String, XtError> {
        let n = self.u16or32()? as usize;
        Ok(String::from_utf8_lossy(self.take(n)?).into_owned())
    }
}

/// Deepest nesting of arrays accepted in a typed value.
const MAX_DEPTH: usize = 100;

/// One typed value (OXT-3), as custom properties store them in format 7000
/// and later: a type code and its payload. Null is empty, booleans and
/// numbers are text, names and strings are text, data stays binary, and
/// sequences, lists, and maps become arrays (a sequence's keys 1 to n).
/// The real (code 4) is the document's one little-endian number.
pub fn read_typed_value(r: &mut Reader) -> Result<Value, XtError> {
    typed(r, 0)
}

fn typed(r: &mut Reader, depth: usize) -> Result<Value, XtError> {
    if depth > MAX_DEPTH {
        return Err(XtError::new(
            "A value in the stack file is nested too deeply",
        ));
    }
    Ok(match r.u8()? {
        0 | 5 | 7 | 9 => Value::default(),
        1 => Value::from("false"),
        2 => Value::from("true"),
        3 => Value::from((r.u32()? as i32).to_string()),
        4 => {
            let b = r.take(8)?;
            let n = f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
            Value::from(format_number(n))
        }
        6 | 8 => Value::from(r.string()?),
        10 => {
            let n = r.u32()? as usize;
            Value::from(r.take(n)?.to_vec())
        }
        11 | 14 => Value::from(Array::new()),
        12 | 15 => {
            let n = r.u32()?;
            let mut array = Array::new();
            for i in 1..=n {
                array.set(&i.to_string(), typed(r, depth + 1)?);
            }
            Value::from(array)
        }
        13 => {
            let n = r.u32()?;
            let mut array = Array::new();
            for _ in 0..n {
                let key = r.string()?;
                array.set(&key, typed(r, depth + 1)?);
            }
            Value::from(array)
        }
        other => {
            return Err(XtError::new(format!(
                "The stack file has a value of unknown type {other}"
            )))
        }
    })
}
