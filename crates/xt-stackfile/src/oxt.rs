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

use xt_core::pictures::{is_metacards, PictureKind, PATTERN_IDS};
use xt_core::styles::{self, Runs, Style};
use xt_core::{format_number, Array, PartNode, Value, ValueKind as Kind, XtError};

/// The newest binary format this reader knows (the document's 8100).
pub const NEWEST_VERSION: u32 = 8100;

/// Is this a script-only stack? After an optional byte-order mark, the
/// text begins with `script "`, ignoring case.
pub fn is_script_only(bytes: &[u8]) -> bool {
    let text = decode_text(bytes);
    let start = text.trim_start();
    // `get` rather than `[..8]`: the eighth byte may fall inside a
    // character (a script starting `put 1 ≠ 2`), which slicing would
    // stop the program for; such text simply isn't a script-only stack.
    start
        .get(..8)
        .is_some_and(|head| head.eq_ignore_ascii_case("script \""))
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
/// names is kept as the stack's behavior (BHV-5), found when a message
/// comes, so it works once that stack is open too.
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
        imported: true,
        ..PartNode::default()
    };
    stack.props.push(("name".to_string(), Value::from(name)));
    if !rest.is_empty() {
        let behavior = rest
            .strip_prefix("with behavior")
            .or_else(|| rest.strip_prefix("with behaviour"))
            .map(|b| b.trim().trim_matches('"').to_string());
        match behavior {
            Some(other) => stack.props.push((
                "behavior".to_string(),
                Value::from(format!("stack \"{other}\"")),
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
    // A legacy string (once the stackFiles list: empty in new files, but
    // observed holding it in MetaCard 2.0 files), and two more for an old
    // Home stack. Each is a u16 length and that many bytes.
    let mut stack_at = at + 2;
    for _ in 0..if home == 1 { 3 } else { 1 } {
        let n = bytes.get(stack_at..stack_at + 2).ok_or_else(corrupted)?;
        stack_at += 2 + usize::from(u16::from_be_bytes([n[0], n[1]]));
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

/// A binary stack (OXT-5): its stack, cards, backgrounds, and controls,
/// mapped onto libreXTalk's parts, with notes for what isn't kept. Format
/// 7000 and later (UTF-8 strings); older formats are refused for now.
/// Bits the document doesn't number come from observation
/// (`docs/design/oxt-import.md` 3a).
pub fn read_binary(bytes: &[u8]) -> Result<PartNode, XtError> {
    read_stacks(bytes).map_err(|e| {
        // Bytes that aren't text, turned into text's "unknown character",
        // can't be brought back.
        if bytes.windows(6).any(|w| w == b"\xEF\xBF\xBD\xEF\xBF\xBD") {
            XtError::new(
                "This stack file is damaged: something saved it as text, which loses its data",
            )
        } else {
            e
        }
    })
}

/// Objects copied in OpenXTalk or LiveCode (CPY-9), as they are on the
/// system's clipboard (observed, `docs/design/oxt-import.md` 3i): a block
/// for each, `REVO2700`, the length of the rest, and the object three
/// times over, for older and newer engines. Each time it is a character
/// set, a font table, the records of a stack file, and an end byte. The
/// newest, the last, is the one that keeps the most. An object only newer
/// engines have is there once, after the number of its format.
pub fn read_objects(bytes: &[u8]) -> Result<Vec<PartNode>, XtError> {
    let mut blocks = Reader::new(bytes);
    let mut objects = Vec::new();
    while blocks.peek().is_some() {
        if blocks.take(4)? != b"REVO" {
            return Err(corrupted());
        }
        // 2700 is written before the object in three formats, and a newer one
        // before the object in that format alone (a widget, or an object
        // copied in libreXTalk).
        let format = std::str::from_utf8(blocks.take(4)?).ok();
        let format: u32 = format.and_then(|f| f.parse().ok()).ok_or_else(corrupted)?;
        let versions = match format {
            7000.. => vec![format],
            _ => vec![2700, 5500, 7000],
        };
        let length = blocks.u32()? as usize;
        let mut r = Reader::new(blocks.take(length)?);
        let mut newest = None;
        for version in versions {
            newest = Some(read_copied(&mut r, version)?);
        }
        if r.peek().is_some() {
            return Err(corrupted());
        }
        objects.extend(newest);
    }
    Ok(objects)
}

/// One copied object, in one version of the format.
fn read_copied(r: &mut Reader, version: u32) -> Result<PartNode, XtError> {
    let mut cx = Cx {
        version,
        mac_roman: r.u8()? == 1,
        notes: Vec::new(),
        fonts: Vec::new(),
        own: Vec::new(),
        stopped_early: false,
    };
    read_fonts(r, &mut cx)?;
    let mut object = if r.peek() == Some(4) {
        // A card's controls follow it, in its order: their ids are gone.
        read_card(r, &mut cx)?.0
    } else {
        let mut object = read_control(r, &mut cx)?.0;
        object.kind = object.kind.replace("background", "group");
        object
    };
    let mut controls = Vec::new();
    while r.peek().is_some_and(is_control_tag) {
        controls.push(read_control(r, &mut cx)?);
    }
    if r.u8()? != 0 {
        return Err(corrupted());
    }
    if object.kind == "card" {
        own_scrollbars(&[], &mut controls);
        object.children.extend(controls.into_iter().map(|(c, _)| c));
    } else if !controls.is_empty() {
        // A field's own scrollbars.
        controls.insert(0, (object, false));
        own_scrollbars(&[], &mut controls);
        object = controls.swap_remove(0).0;
    }
    number(&mut object, &mut 0);
    dedup(&mut cx.notes);
    object.notes = cx.notes;
    Ok(object)
}

/// Ids that differ within one copied object, which all come as 0. Pasting
/// gives them new ones.
fn number(node: &mut PartNode, last: &mut i64) {
    *last += 1;
    node.id = *last;
    // Not a shared field of a background any more.
    node.props.retain(|(k, _)| k != "sharedtext");
    for child in &mut node.children {
        number(child, last);
    }
}

/// The version an imported stack's scripts see as `the version` (VER-4):
/// the newest engine that saved this file format. A file records only its
/// format, and each format was written by a range of versions (OpenXTalk's
/// Dictionary, "stack version": 2.4 before 2.6.1, 2.7 to 5.5, 5.5 to 7.0,
/// 7.0 to 8.0, 8.0 to 8.1, 8.1 from then on). The newest of each range is
/// the last version before the next format; for 8.1, what OpenXTalk Beyond
/// reports (observed 2026-12-10). Scripts checking for a version then take
/// the paths written for the engine they were saved with.
fn compatible_version(format: u32) -> &'static str {
    match format {
        0..=2699 => "2.6",
        2700..=5499 => "5.0",
        5500..=6999 => "6.7",
        7000..=7999 => "7.1",
        8000..=8099 => "8.0",
        _ => "9.7.1",
    }
}

fn read_stacks(bytes: &[u8]) -> Result<PartNode, XtError> {
    let header = read_header(bytes)?;
    let mut r = Reader::new(bytes);
    r.pos = header.stack_at;
    let mut cx = Cx {
        version: header.version,
        mac_roman: header.mac_roman,
        notes: Vec::new(),
        fonts: Vec::new(),
        own: Vec::new(),
        stopped_early: false,
    };
    let mut stack = read_stack(&mut r, &mut cx)?;
    // VER-4: its scripts see the version of the engine that saved it.
    set(
        &mut stack,
        "compatibleversion",
        compatible_version(header.version),
    );
    // VER-6: HyperCard's five items, as far as the file tells: only the
    // engine that last saved it, as the fourth; not which made or compacted
    // it, nor when.
    let saved = xt_core::long_version(compatible_version(header.version));
    set(&mut stack, "version", format!(",,,{saved},"));
    // Substacks follow the mainstack, each a whole stack record (SUB-3).
    // They have no substacks of their own. Not when reading stopped early
    // (at clips), since the stack record wasn't read to its end.
    // A substack that can't be read is left out with a note, with any
    // after it (records have no length, so there is no skipping past it),
    // rather than refuse the mainstack.
    while !cx.stopped_early && r.peek() == Some(3) {
        let notes_before = cx.notes.len();
        match read_stack(&mut r, &mut cx) {
            Ok(sub) => stack.children.push(sub),
            Err(e) => {
                cx.notes.truncate(notes_before);
                let read = stack.children.iter().filter(|c| c.kind == "stack").count();
                cx.notes.push(format!(
                    "Substack {} and any after it weren't kept: {}",
                    read + 1,
                    e.message
                ));
                cx.stopped_early = true;
            }
        }
    }
    // Password-protected substacks can't be read, nor skipped past, so the
    // rest is left out, with a note.
    if !cx.stopped_early && r.peek() == Some(22) {
        cx.notes.push(
            "Substacks from the first password-protected one on weren't kept: encrypted stacks can't be opened"
                .to_string(),
        );
        cx.stopped_early = true;
    }
    // What follows must be a substack or the end byte, last in the file:
    // anything else means a record was misread, and the import stops
    // rather than drop the rest silently.
    // The end byte may be followed by other data (observed: stacks from
    // one download site carry a web page after it). OpenXTalk stops at the
    // end byte, so this does too, and says how much it ignored.
    let at_end = r.peek() == Some(0);
    if at_end && r.pos + 1 < bytes.len() {
        cx.notes.push(format!(
            "{} bytes after the end of the stack were ignored",
            bytes.len() - r.pos - 1
        ));
    }
    if !at_end && r.peek() != Some(3) && !cx.stopped_early {
        return Err(XtError::new(format!(
            "libreXTalk couldn't read this whole stack (stopped at byte {} of {}, record {:?}); nothing was opened rather than open part of it",
            r.pos,
            bytes.len(),
            r.peek()
        )));
    }
    if r.peek() == Some(3) {
        cx.notes
            .push("The stack's substacks weren't read, because reading stopped early".to_string());
    }
    fix_ids(&mut stack, &mut cx.notes);
    live_grids(&mut stack, &mut cx.notes);
    data_grids(&mut stack, &mut cx.notes);
    missing_icons(&stack, &mut cx.notes);
    dedup(&mut cx.notes);
    stack.notes = cx.notes;
    stack.imported = true;
    sort_props(&mut stack);
    Ok(stack)
}

/// Give an object a new id when another of its stack has the same one, or
/// it has none: some stacks hold such (observed), and libreXTalk's ids are
/// unique. Cards and backgrounds keep theirs first, since cards name their
/// background by id.
fn fix_ids(stack: &mut PartNode, notes: &mut Vec<String>) {
    type Ids = std::collections::HashSet<i64>;
    fn walk(node: &mut PartNode, seen: &mut Ids, next: &mut i64, changed: &mut usize) {
        // It names a shared group by that group's id (OBJ-33).
        if node.kind == xt_core::PLACED {
            return;
        }
        if node.id < 1 || !seen.insert(node.id) {
            node.id = *next;
            *next += 1;
            *changed += 1;
        }
        for child in &mut node.children {
            walk(child, seen, next, changed);
        }
    }
    fn largest(node: &PartNode) -> i64 {
        let inner = node.children.iter().map(largest).max().unwrap_or(0);
        node.id.max(inner)
    }
    let mut seen = Ids::new();
    let mut next = largest(stack) + 1;
    let mut changed = 0;
    let (subs, mut own): (Vec<_>, Vec<_>) =
        stack.children.iter_mut().partition(|c| c.kind == "stack");
    for node in &mut own {
        if node.id < 1 || !seen.insert(node.id) {
            node.id = next;
            next += 1;
            changed += 1;
        }
    }
    for child in own.iter_mut().flat_map(|node| &mut node.children) {
        walk(child, &mut seen, &mut next, &mut changed);
    }
    if changed > 0 {
        notes.push(format!(
            "{changed} object(s) had an id another object had, and got a new one"
        ));
    }
    for sub in subs {
        fix_ids(sub, notes);
    }
}

/// The property that says which of libreXTalk's parts a control is (OXT-33).
const PART_KIND: &str = "xtpartkind";

/// Data grids that libreXTalk runs itself (DGR-1): forms with their row
/// template in the file, whose rows may differ in height (DGR-16), and
/// tables. They become the standard library's `dataGrid`, with everything
/// they had. A form whose template isn't in the file can't be one, and a note
/// names the stack it was in (DGR-24).
fn live_grids(stack: &mut PartNode, notes: &mut Vec<String>) {
    fn stacks(stack: &PartNode, names: &mut Vec<String>) {
        let name = stack.props.iter().find(|(k, _)| k == "name");
        names.extend(name.map(|(_, v)| v.text().to_lowercase()));
        for sub in stack.children.iter().filter(|c| c.kind == "stack") {
            stacks(sub, names);
        }
    }
    fn is_live(group: &PartNode, stacks: &[String]) -> bool {
        let props = group.props.iter().find(|(k, _)| k == "dgprops");
        let Some(props) = props.and_then(|(_, v)| v.as_array()) else {
            return false;
        };
        let text = |key: &str| {
            let value = props.get(key);
            value.map(|v| v.text().to_lowercase()).unwrap_or_default()
        };
        let holds = |parent: &PartNode, name: &str| {
            let found = parent.children.iter().find(|c| {
                let own = c.props.iter().find(|(k, _)| k == "name");
                c.kind == "group" && own.is_some_and(|(_, v)| v.text() == name)
            });
            found.cloned()
        };
        let template = text("row template");
        // `... of stack "Data Grid Templates 123"`
        let home = template.rsplit('"').nth(1).unwrap_or_default();
        // A table needs no template: its cells are plain fields otherwise.
        // One saved with no columns gets them from a script (DGR-24).
        let runs = match text("style").as_str() {
            "form" => stacks.iter().any(|s| s == home),
            "table" => true,
            _ => !text("columns").is_empty(),
        };
        text("control type") == "data grid"
            && runs
            && holds(group, "dgListMask").is_some_and(|mask| holds(&mask, "dgList").is_some())
    }
    /// The stack a form's row template is in, when it isn't in the file.
    fn missing_home(group: &PartNode, stacks: &[String]) -> Option<String> {
        let props = group.props.iter().find(|(k, _)| k == "dgprops")?;
        let props = props.1.as_array()?;
        let is = |key: &str, wanted: &str| {
            let value = props.get(key);
            value.is_some_and(|v| v.text().eq_ignore_ascii_case(wanted))
        };
        let template = props.get("row template")?.text();
        let home = template.rsplit('"').nth(1)?;
        let missing = !stacks.contains(&home.to_lowercase());
        (is("control type", "data grid") && is("style", "form") && missing)
            .then(|| home.to_string())
    }
    fn walk(
        node: &mut PartNode,
        stacks: &[String],
        count: &mut usize,
        missing: &mut Vec<(String, String)>,
    ) {
        if node.kind == "group" {
            if let Some(home) = missing_home(node, stacks) {
                let name = node.props.iter().find(|(k, _)| k == "name");
                let name = name.map(|(_, v)| v.text().to_string());
                missing.push((name.unwrap_or_default(), home));
            }
        }
        if node.kind == "group" && is_live(node, stacks) {
            node.props
                .push((PART_KIND.to_string(), Value::from("dataGrid")));
            *count += 1;
            return;
        }
        for child in &mut node.children {
            walk(child, stacks, count, missing);
        }
    }
    let mut names = Vec::new();
    stacks(stack, &mut names);
    let (mut count, mut missing) = (0, Vec::new());
    walk(stack, &names, &mut count, &mut missing);
    if count > 0 {
        notes.push(format!(
            "{count} data grid(s) are run by libreXTalk's own dataGrid, with their templates and data"
        ));
    }
    for (grid, home) in missing {
        notes.push(format!(
            "The rows of the data grid form \"{grid}\" are made from a template in the stack \"{home}\", which isn't in this file, so the form can't be shown as it was"
        ));
    }
}

/// Data grids keep their data as a table field (GRD-1, maintainer
/// 2026-12-10): LiveCode's data grid is a group run by the IDE's library,
/// which libreXTalk doesn't recreate. Its settings and rows are custom
/// property sets of the group (observed in a grid saved by OXT-Beyond
/// 0.2.7, 2026-12-10): `dgProps["columns"]` names the columns a line each,
/// `dgProps["column properties"][column]` has its `label`, `width`,
/// `alignment` and `visible`, `dgProps["row height"]` the rows' height,
/// `dgCache["data"][row][column]` the cells, in the order of
/// `dgCache["sequencing"]` (a comma list of row keys). The group keeps
/// everything it had, its parts hidden, and gets a locked table field
/// named "Data Grid Table" on top, the size of the group.
fn data_grids(stack: &mut PartNode, notes: &mut Vec<String>) {
    fn largest(node: &PartNode) -> i64 {
        let inner = node.children.iter().map(largest).max().unwrap_or(0);
        node.id.max(inner)
    }
    fn walk(node: &mut PartNode, next: &mut i64, count: &mut usize, forms: &mut usize) {
        // A substack has its own ids.
        for child in node.children.iter_mut().filter(|c| c.kind != "stack") {
            walk(child, next, count, forms);
        }
        if node.kind != "group" || node.props.iter().any(|(k, _)| k == PART_KIND) {
            return;
        }
        let Some(table) = grid_table(node, forms) else {
            return;
        };
        for child in &mut node.children {
            child.props.retain(|(k, _)| k != "visible");
            child
                .props
                .push(("visible".to_string(), Value::from("false")));
        }
        let mut field = table;
        field.id = *next;
        *next += 1;
        node.children.push(field);
        *count += 1;
    }
    let mut next = largest(stack) + 1;
    let (mut count, mut forms) = (0, 0);
    walk(stack, &mut next, &mut count, &mut forms);
    if count > 0 {
        notes.push(format!(
            "{count} data grid(s) became a table field with their data, named \"Data Grid Table\" in the grid's group: the data grid itself isn't recreated, and its own parts are hidden"
        ));
    }
    if forms > 0 {
        notes.push(format!(
            "{forms} data grid form(s) had no columns, so their table has a column a key, in sorted order"
        ));
    }
    for sub in stack.children.iter_mut().filter(|c| c.kind == "stack") {
        data_grids(sub, notes);
    }
}

/// The table field for a data grid group, or `None` when the group isn't
/// one (GRD-1).
fn grid_table(group: &PartNode, forms: &mut usize) -> Option<PartNode> {
    let get = |name: &str| group.props.iter().find(|(k, _)| k == name).map(|(_, v)| v);
    let props = get("dgprops")?.as_array()?;
    let text_of =
        |a: &Array, key: &str| a.get(key).map(|v| v.text().to_string()).unwrap_or_default();
    if !text_of(props, "control type").eq_ignore_ascii_case("data grid") {
        return None;
    }
    let empty = Array::new();
    let cache = get("dgcache").and_then(Value::as_array).unwrap_or(&empty);
    let data = cache
        .get("data")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    // Rows in the grid's order; any it doesn't list come after, by number.
    let mut rows: Vec<String> = text_of(cache, "sequencing")
        .split(',')
        .map(|k| k.trim().to_string())
        .filter(|k| data.get(k).is_some())
        .collect();
    let mut rest: Vec<&str> = data
        .keys()
        .filter(|k| !rows.iter().any(|r| r == k))
        .collect();
    rest.sort_by(|a, b| match (a.parse::<f64>(), b.parse::<f64>()) {
        (Ok(x), Ok(y)) => x.total_cmp(&y),
        _ => a.cmp(b),
    });
    rows.extend(rest.into_iter().map(str::to_string));
    let columns_prop = props.get("column properties").and_then(Value::as_array);
    let column = |name: &str| {
        columns_prop
            .and_then(|c| c.get(name))
            .and_then(Value::as_array)
    };
    let mut columns: Vec<String> = text_of(props, "columns")
        .lines()
        .filter(|c| !c.is_empty())
        .filter(|c| column(c).map(|p| text_of(p, "visible")) != Some("false".to_string()))
        .map(str::to_string)
        .collect();
    // A form grid names no columns: every key of its rows is one.
    if columns.is_empty() && !rows.is_empty() {
        let mut keys: Vec<String> = Vec::new();
        for row in rows
            .iter()
            .filter_map(|r| data.get(r).and_then(Value::as_array))
        {
            for key in row.keys() {
                if !keys.iter().any(|k| k.eq_ignore_ascii_case(key)) {
                    keys.push(key.to_string());
                }
            }
        }
        keys.sort_by_key(|k| k.to_lowercase());
        columns = keys;
        *forms += 1;
    }
    // A cell's tab would start another column and its return another
    // row: they become a space and a soft return (TBL-10).
    let cell = |v: &Value| v.text().replace('\t', " ").replace(['\r', '\n'], "\u{0B}");
    let text = rows
        .iter()
        .map(|r| {
            let row = data.get(r).and_then(Value::as_array);
            columns
                .iter()
                .map(|c| row.and_then(|row| row.get(c)).map(cell).unwrap_or_default())
                .collect::<Vec<_>>()
                .join("\t")
        })
        .collect::<Vec<_>>()
        .join("\n");
    let labels: Vec<String> = columns
        .iter()
        .map(|c| match column(c).map(|p| text_of(p, "label")) {
            Some(label) if !label.is_empty() => label,
            _ => c.clone(),
        })
        .collect();
    let mut stop = 0;
    let stops: Vec<String> = columns
        .iter()
        .map(|c| {
            let width = column(c)
                .and_then(|p| text_of(p, "width").trim().parse::<i64>().ok())
                .filter(|w| *w > 0)
                .unwrap_or(100);
            stop += width;
            stop.to_string()
        })
        .collect();
    let aligns: Vec<String> = columns
        .iter()
        .map(
            |c| match column(c).map(|p| text_of(p, "alignment").to_lowercase()) {
                Some(a) if a == "center" || a == "right" => a,
                _ => "left".to_string(),
            },
        )
        .collect();
    let mut field = PartNode {
        kind: "field".to_string(),
        ..PartNode::default()
    };
    set(&mut field, "name", "Data Grid Table");
    if let Some((_, rect)) = group.props.iter().find(|(k, _)| k == "rect") {
        field.props.push(("rect".to_string(), rect.clone()));
    }
    for (prop, value) in [
        ("locktext", "true"),
        ("dontwrap", "true"),
        ("hgrid", "true"),
        ("vgrid", "true"),
    ] {
        set(&mut field, prop, value);
    }
    set(&mut field, "tabstops", stops.join(","));
    if aligns.iter().any(|a| a != "left") {
        set(&mut field, "tabalign", aligns.join(","));
    }
    set(&mut field, "colnames", labels.join("\n"));
    if let Ok(height) = text_of(props, "row height").trim().parse::<i64>() {
        if height > 0 {
            set(&mut field, "textheight", height.to_string());
            set(&mut field, "fixedlineheight", "true");
        }
    }
    // The grid's own scrollbars, as it showed them.
    for (shown, prop) in [
        ("show vscrollbar", "vscrollbar"),
        ("show hscrollbar", "hscrollbar"),
    ] {
        if text_of(props, shown) == "true" {
            set(&mut field, prop, "true");
        }
    }
    set(&mut field, "text", text);
    Some(field)
}

/// Icons whose image isn't in the stack (ICN-1): usually LiveCode's own
/// icon set, which belongs to its IDE, not the stack. They are kept, so
/// they show once such an image is in an open stack, and noted.
fn missing_icons(stack: &PartNode, notes: &mut Vec<String>) {
    fn walk(node: &PartNode, images: &mut std::collections::HashSet<i64>, wanted: &mut Vec<i64>) {
        if node.kind == "image" {
            images.insert(node.id);
        }
        for (key, value) in &node.props {
            if key.ends_with("icon") {
                if let Value::Text(t) = value {
                    if let Ok(n) = t.parse::<i64>() {
                        wanted.push(n);
                    }
                }
            }
        }
        for child in &node.children {
            walk(child, images, wanted);
        }
    }
    let (mut images, mut wanted) = (std::collections::HashSet::new(), Vec::new());
    walk(stack, &mut images, &mut wanted);
    // Some are MetaCard's (ICN-2).
    let mut missing: Vec<i64> = wanted
        .into_iter()
        .filter(|n| !images.contains(n) && !is_metacards(PictureKind::Icon, *n))
        .collect();
    missing.sort_unstable();
    missing.dedup();
    if !missing.is_empty() {
        let ids: Vec<String> = missing.iter().map(i64::to_string).collect();
        notes.push(format!(
            "Button icons use images this stack doesn't have (ids {}); they show only if an open stack has them",
            ids.join(", ")
        ));
    }
}

/// Properties in name order, as every PartNode keeps them.
fn sort_props(node: &mut PartNode) {
    node.props.sort_by(|a, b| a.0.cmp(&b.0));
    for child in &mut node.children {
        sort_props(child);
    }
}

/// What reading one file needs to remember.
struct Cx {
    version: u32,
    /// 8-bit text is MacRoman, else Latin-1 (formats below 7000).
    mac_roman: bool,
    notes: Vec<String>,
    /// The stack's font table: (font, size, style, tagged unicode).
    fonts: Vec<(String, u16, u16, bool)>,
    /// Field texts of one card: the card's id, then as in `PartNode::own`.
    own: Vec<(u32, (i64, String, Value))>,
    /// Reading stopped on purpose (at clips, which aren't read yet).
    stopped_early: bool,
}

fn dedup(notes: &mut Vec<String>) {
    let mut seen = std::collections::HashSet::new();
    notes.retain(|n| seen.insert(n.clone()));
}

/// The common header every object record starts with (after its tag).
struct Common {
    id: u32,
    name: String,
    flags: u32,
    font: Option<u16>,
    script: String,
    /// The eight colors by property name, as `#RRGGBB` or a color name.
    colors: Vec<(&'static str, String)>,
    rect: [i32; 4],
    /// Below 7000: the unnamed custom property set, from the header.
    custom: Vec<(String, Value)>,
    /// The header colors in order (an image's palette).
    palette: Vec<[u8; 3]>,
    /// The tooltip (TIP-1), empty when there is none.
    tooltip: String,
    /// Graphic effects from the extended block (FX-5), as property arrays.
    effects: Vec<(String, Value)>,
    /// The ink, unless it is the usual one, and the blendLevel (PRT-19).
    ink: Option<&'static str>,
    blend: u8,
    /// OXT-23: the borderWidth, when it isn't the usual 2.
    border_width: Option<u8>,
}

const COLOR_NAMES: [&str; 8] = [
    "forecolor",
    "backcolor",
    "hilitecolor",
    "bordercolor",
    "topcolor",
    "bottomcolor",
    "shadowcolor",
    "focuscolor",
];

fn bit(flags: u32, n: u32) -> bool {
    flags & (1 << n) != 0
}

/// A button's or field's look from its flags (OXT-15, observed in
/// OXT-Beyond 9.7.1, 2026-12-10, one property a sample): bit 5 is
/// showBorder, 6 opaque, 8 threeD, and bits 9-10 the textAlign (0 left, 1
/// center, 2 right). Each is written only when it isn't the default: all
/// three true, and center for a button, left for a field.
fn look(node: &mut PartNode, flags: u32, kind: &str) {
    for (b, prop) in [(5, "showborder"), (6, "opaque"), (8, "threed")] {
        if !bit(flags, b) {
            set(node, prop, "false");
        }
    }
    let align = match (flags >> 9) & 3 {
        1 => "center",
        2 => "right",
        _ => "left",
    };
    let default = if kind == "button" { "center" } else { "left" };
    if align != default {
        set(node, "textalign", align);
    }
}

/// A field's flags that are properties of their own, false in a new field
/// (OXT-16, observed in OXT-Beyond 9.7.1, 2026-12-16, one property a
/// sample).
const FIELD_FLAGS: [(u32, &str); 12] = [
    (0, "vgrid"),
    (1, "hgrid"),
    (14, "autotab"),
    (15, "dontsearch"),
    (16, "dontwrap"),
    (18, "locktext"),
    (19, "showlines"),
    (21, "listbehavior"),
    (24, "multiplehilites"),
    (25, "noncontiguoushilites"),
    (29, "togglehilites"),
    (7, "shadow"),
];

/// The margins, as the file keeps them (observed, OXT-15): left, right,
/// top, bottom, each a `u16` (never negative); written when they aren't the kind's default
/// (4 for a button, 8 for a field).
fn margins(r: &mut Reader, node: &mut PartNode, default: u16) -> Result<(), XtError> {
    let m = [r.u16()?, r.u16()?, r.u16()?, r.u16()?];
    for (value, prop) in m
        .iter()
        .zip(["leftmargin", "rightmargin", "topmargin", "bottommargin"])
    {
        if *value != default {
            set(node, prop, value.to_string());
        }
    }
    Ok(())
}

fn read_common(r: &mut Reader, cx: &mut Cx, tag: u8) -> Result<Common, XtError> {
    let id = r.u32()?;
    let name = text(r, cx)?;
    let flags = r.u32()?;
    let font = if bit(flags, 3) {
        let index = r.u16()?;
        r.u16()?; // textHeight
        Some(index)
    } else {
        None
    };
    let script = if bit(flags, 4) {
        text(r, cx)?
    } else {
        String::new()
    };
    let dflags = r.u16()?;
    let count = r.u16()?;
    let mut colors = Vec::new();
    let mut palette = Vec::new();
    let which: Vec<usize> = (0..8).filter(|b| dflags & (1 << b) != 0).collect();
    for k in 0..count as usize {
        let (red, green, blue) = (r.u16()?, r.u16()?, r.u16()?);
        palette.push([red, green, blue].map(|v| (v >> 8) as u8));
        let named = text(r, cx)?;
        let value = if named.is_empty() {
            // OXT-21: as OpenXTalk gives an RGB color back, 0 to 255 each.
            format!("{},{},{}", red >> 8, green >> 8, blue >> 8)
        } else {
            named
        };
        if let Some(&b) = which.get(k) {
            colors.push((COLOR_NAMES[b], value));
        }
    }
    let word = r.u16()?;
    let af = u32::from(word >> 4) << 4;
    // PAT-4: the patterns of the slots the high byte names. The built-in
    // ones, 1 to 164, are kept as 137 to 300.
    let which: Vec<usize> = (0..8).filter(|b| dflags & (0x100 << b) != 0).collect();
    for k in 0..usize::from(word & 15) {
        let id = r.u32()?;
        let built_in = (137..=300).contains(&id);
        let number = i64::from(id) - PATTERN_IDS;
        if built_in && !is_metacards(PictureKind::Pattern, number) {
            cx.notes.push(format!(
                "Built-in pattern {number} is kept, but not drawn: only 1 to 104 have pictures"
            ));
        }
        if let (Some(&b), 1..) = (which.get(k), id) {
            let id = if built_in { id - 136 } else { id };
            colors.push((xt_core::PATTERN_PROPS[b], id.to_string()));
        }
    }
    let left = r.u16()? as i16 as i32;
    let top = r.u16()? as i16 as i32;
    let width = i32::from(r.u16()?);
    let height = i32::from(r.u16()?);
    // Below 7000, the unnamed custom property set sits here (field 11).
    let mut custom = Vec::new();
    if cx.version < 7000 && bit(af, 15) {
        custom = read_legacy_array(r, cx)?;
    }
    // OXT-23: the borderWidth, saved only when it isn't 2 (observed in
    // OXT-Beyond 9.7.1, 2026-12-24: a button saved at 2, 7, and 0).
    let mut border_width = None;
    if bit(af, 14) {
        border_width = Some(r.u8()?);
    }
    if bit(af, 13) {
        r.u8()?;
    }
    let mut tooltip = String::new();
    if bit(af, 12) {
        tooltip = if (5500..7000).contains(&cx.version) {
            legacy_utf8(r)?
        } else {
            text(r, cx)?
        };
    }
    if bit(af, 11) {
        r.u16()?;
    }
    // PRT-19: the ink, by its number.
    let mut ink = None;
    if bit(af, 10) {
        ink = xt_core::inks::INKS.get(usize::from(r.u8()?)).copied();
    }
    let mut blend = 0;
    let mut script = script;
    let mut effects = Vec::new();
    if bit(af, 4) {
        let n = r.u32()? as usize;
        let mut block = r.take(n)?;
        if cx.version < 7000 {
            // Below 7000 the block starts with the script, NUL-terminated,
            // and ends with one more NUL.
            let end = block.iter().position(|&b| b == 0).unwrap_or(block.len());
            let moved = native(&block[..end], cx.mac_roman);
            if !moved.is_empty() {
                script = moved;
            }
            block = block
                .get(end + 1..block.len().saturating_sub(1))
                .unwrap_or(&[]);
        }
        // The block's length is known, so a block this reader can't make
        // sense of never derails the rest of the file: it is noted instead.
        match read_extended(block, cx, tag) {
            Ok(found) => effects = found,
            Err(_) => cx.notes.push(
                "Some objects' extra settings couldn't be checked for behaviors or effects"
                    .to_string(),
            ),
        }
    } else if cx.version < 7000 && bit(af, 8) {
        // A long script, moved out of field 5 (AF_LONG_SCRIPT).
        let n = r.u32()? as usize;
        let bytes = r.take(n)?;
        script = native(bytes.strip_suffix(&[0]).unwrap_or(bytes), cx.mac_roman);
    }
    if cx.version >= 2700 {
        // PRT-19: how solid it is, so 100 less its blendLevel.
        if bit(af, 5) {
            blend = 100 - r.u8()?.min(100);
        }
        r.u8()?; // the restrictions byte, ignored as the document says
    }
    Ok(Common {
        id,
        name,
        flags,
        font,
        script,
        colors,
        rect: [left, top, left + width, top + height],
        custom,
        palette,
        tooltip,
        effects,
        ink,
        blend,
        border_width,
    })
}

/// With `XT_OXT_TRACE` set, print each record as it is read (for working
/// out a stack that doesn't read; off otherwise).
fn trace(line: impl FnOnce() -> String) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ON.get_or_init(|| std::env::var_os("XT_OXT_TRACE").is_some()) {
        eprintln!("oxt: {}", line());
    }
}

/// A string in the file's own form: modern (7000 and later) or legacy.
fn text(r: &mut Reader, cx: &Cx) -> Result<String, XtError> {
    if cx.version >= 7000 {
        return r.string();
    }
    let n = r.u16()? as usize;
    let bytes = r.take(n)?;
    Ok(native(
        bytes.strip_suffix(&[0]).unwrap_or(bytes),
        cx.mac_roman,
    ))
}

/// A legacy string holding UTF-8 (format 5500's stack titles and
/// tooltips).
fn legacy_utf8(r: &mut Reader) -> Result<String, XtError> {
    let n = r.u16()? as usize;
    let bytes = r.take(n)?;
    Ok(String::from_utf8_lossy(bytes.strip_suffix(&[0]).unwrap_or(bytes)).into_owned())
}

/// Is an object's font tagged `unicode` in the font table? Below 7000 its
/// labels and menu text are then UTF-16.
fn unicode_font(c: &Common, cx: &Cx) -> bool {
    cx.version < 7000
        && c.font
            .and_then(|i| cx.fonts.get(i as usize))
            .is_some_and(|f| f.3)
}

/// A label or menu text: UTF-16 (a legacy Unicode string: UTF-16BE bytes
/// and one NUL) when the object's font is tagged unicode, else as usual.
fn label_text(r: &mut Reader, cx: &Cx, wide: bool) -> Result<String, XtError> {
    if !wide {
        return text(r, cx);
    }
    let n = r.u16()? as usize;
    let bytes = r.take(n)?;
    let bytes = bytes.strip_suffix(&[0]).unwrap_or(bytes);
    let units: Vec<u16> = bytes
        .chunks(2)
        .filter(|p| p.len() == 2)
        .map(|p| u16::from_be_bytes([p[0], p[1]]))
        .collect();
    Ok(String::from_utf16_lossy(&units))
}

/// 8-bit text: MacRoman (written on macOS) or Latin-1.
fn native(bytes: &[u8], mac_roman: bool) -> String {
    bytes
        .iter()
        .map(|&b| {
            // The engine's one MacRoman table (UNI-3).
            if mac_roman {
                xt_core::charsets::mac_roman_char(b)
            } else {
                b as char
            }
        })
        .collect()
}

/// A legacy custom property array (below 7000): a count, then each key
/// (`u8` length counting its NUL) and value (`u16`, or `u32` when any value
/// is large, without a NUL). Values are 8-bit text.
fn read_legacy_array(r: &mut Reader, cx: &Cx) -> Result<Vec<(String, Value)>, XtError> {
    let word = r.u32()?;
    if word & 0x8000_0000 != 0 {
        return Err(XtError::new(
            "This stack has encrypted custom properties, which can't be opened",
        ));
    }
    let large = word & 0x4000_0000 != 0;
    let count = word & 0x3FFF_FFFF;
    let mut out = Vec::new();
    for _ in 0..count {
        let n = usize::from(r.u8()?);
        let key = r.take(n)?;
        let key = native(key.strip_suffix(&[0]).unwrap_or(key), cx.mac_roman);
        let n = if large {
            r.u32()? as usize
        } else {
            usize::from(r.u16()?)
        };
        let value = native(r.take(n)?, cx.mac_roman);
        out.push((key.to_lowercase(), Value::from(value)));
    }
    Ok(out)
}

/// A section tag inside an extended block: (flags, length).
fn read_tag(r: &mut Reader) -> Result<(u32, usize), XtError> {
    let w1 = r.u32()?;
    if w1 & 0x8000_0000 == 0 {
        return Ok((w1 & 0xFF, ((w1 >> 8) & 0x7F_FFFF) as usize));
    }
    let w2 = r.u32()?;
    let flags = (w1 & 0xFF) | ((w2 & 0xFF_FFFF) << 8);
    let length = ((w1 >> 8) & 0x7F_FFFF) | ((w2 & 0xFF00_0000) >> 1);
    Ok((flags, length as usize))
}

/// The extended block: the type section is skipped; the object section
/// gives the graphic effects (FX-5) and is checked for what libreXTalk
/// can't keep (a behavior, themes).
fn read_extended(block: &[u8], cx: &mut Cx, tag: u8) -> Result<Vec<(String, Value)>, XtError> {
    let mut r = Reader::new(block);
    // Some type sections start with data before their tag (the document's
    // type-section table): a button's hover icon id, an image's resize
    // quality.
    match tag {
        8 => {
            r.take(4)?;
        }
        14 => {
            r.take(1)?;
        }
        28 => {
            // A widget has no type section.
            return read_object_section(&mut r, cx);
        }
        _ => {}
    }
    if block.len() < r.pos + 4 {
        return Ok(Vec::new());
    }
    let (flags, length) = read_tag(&mut r)?;
    let section = r.take(length)?;
    let mut found = if tag == 18 {
        read_gradients(flags, section)
    } else if tag == 5 && flags & 1 != 0 {
        // OXT-32, observed: a group's clipsToRect, a flag with no data.
        vec![("clipstorect".to_string(), Value::from("true"))]
    } else {
        Vec::new()
    };
    found.extend(read_object_section(&mut r, cx)?);
    Ok(found)
}

/// A graphic's gradients from its type section (GRD-6), as OXT-Beyond saves
/// them (format 8.1, observed 2026-12-17 by saving stacks with one setting
/// changed at a time): flag 2 the fillGradient, flag 4 the strokeGradient,
/// in that order. Each is a byte with the type in its high half (linear 3,
/// radial 4, conical 5, diamond 6, spiral 7, xy 8, sqrtxy 9) and wrap (1),
/// mirror (2) and quality good (4) in its low half; the repeat; the number
/// of stops; from, to, and via as 2-byte numbers; then each stop, a 2-byte
/// position (65535 is 1) and its alpha, red, green, and blue bytes.
fn read_gradients(flags: u32, section: &[u8]) -> Vec<(String, Value)> {
    let mut found = Vec::new();
    let mut at = 0;
    // GRC-31: before them, with flag 1, the miterLimit as a 4-byte float.
    if flags & 1 != 0 {
        if let Some(bytes) = section.first_chunk::<4>() {
            let limit = f64::from(f32::from_be_bytes(*bytes));
            found.push(("miterLimit".to_string(), format_number(limit).into()));
        }
        at = 4;
    }
    for (flag, name) in [(2, "fillGradient"), (4, "strokeGradient")] {
        if flags & flag == 0 {
            continue;
        }
        let Some((gradient, used)) = gradient_array(section.get(at..).unwrap_or(&[])) else {
            break;
        };
        at += used;
        found.push((name.to_string(), Value::from(gradient)));
    }
    found
}

/// One gradient and the bytes it took, or `None` if the bytes run out.
fn gradient_array(bytes: &[u8]) -> Option<(Array, usize)> {
    let head = bytes.get(..15)?;
    let count = usize::from(head[2]);
    let stops = bytes.get(15..15 + count * 6)?;
    let number = |i: usize| i16::from_be_bytes([head[3 + i * 2], head[4 + i * 2]]);
    let point = |i: usize| format!("{},{}", number(i), number(i + 1));
    let types = [
        "linear", "radial", "conical", "diamond", "spiral", "xy", "sqrtxy",
    ];
    let kind = types
        .get(usize::from(head[0] >> 4).wrapping_sub(3))
        .unwrap_or(&"linear");
    let flag = |bit: u8| (head[0] & bit != 0).to_string();
    let ramp: Vec<String> = stops
        .chunks(6)
        .map(|s| {
            let position = f64::from(u16::from_be_bytes([s[0], s[1]])) / 65535.0;
            let alpha = if s[2] == 255 {
                String::new()
            } else {
                format!(",{}", s[2])
            };
            format!("{position:.5},{},{},{}{alpha}", s[3], s[4], s[5])
        })
        .collect();
    let mut a = Array::new();
    a.set(
        "quality",
        Value::from(if head[0] & 4 != 0 { "good" } else { "normal" }),
    );
    a.set("ramp", Value::from(ramp.join("\n")));
    a.set("via", Value::from(point(4)));
    a.set("mirror", Value::from(flag(2)));
    a.set("wrap", Value::from(flag(1)));
    a.set("from", Value::from(point(0)));
    a.set("to", Value::from(point(2)));
    a.set("repeat", Value::from(head[1].max(1).to_string()));
    a.set("type", Value::from(*kind));
    Some((a, 15 + count * 6))
}

/// The object section of an extended block: the object's behavior
/// (OXT-25), its graphic effects (FX-5), its layerMode (PRT-20), and which
/// parts of its font are its own, in that order, each with a flag.
fn read_object_section(r: &mut Reader, cx: &mut Cx) -> Result<Vec<(String, Value)>, XtError> {
    if r.peek().is_none() || r.pos + 4 > r.bytes.len() {
        return Ok(Vec::new());
    }
    let (flags, length) = read_tag(r)?;
    let section = r.bytes.get(r.pos..r.pos + length).unwrap_or(&[]);
    let mut found = Vec::new();
    if flags & (1 << 1) != 0 {
        match read_behavior(section, cx.version) {
            Some(behavior) => found.push(("behavior".to_string(), Value::from(behavior))),
            None => cx.notes.push(
                "A behavior couldn't be read: set it again with the behavior property".to_string(),
            ),
        }
    }
    // PRT-20: a byte after the behavior and effects, whose lengths differ,
    // so it is counted from the end, past the font's byte. With a flag
    // nobody knows, only one that comes first is sure.
    let font = usize::from(flags & (1 << 4) != 0);
    let layered = usize::from(flags & (1 << 3) != 0);
    if layered == 1 {
        let at = match flags {
            _ if flags & 0b110 == 0 => Some(0),
            0..=0x1F => section.len().checked_sub(1 + font),
            _ => None,
        };
        let mode = match at.and_then(|at| section.get(at)) {
            Some(1) => "dynamic",
            Some(2) => "scrolling",
            Some(3) => "container",
            _ => "",
        };
        if !mode.is_empty() {
            found.push(("layermode".to_string(), Value::from(mode)));
        }
    }
    if flags & (1 << 2) == 0 {
        return Ok(found);
    }
    match read_effects(section) {
        Some((effects, extra)) => {
            found.extend(effects);
            if extra > layered + font {
                cx.notes.push(
                    "Some objects' settings after their graphic effects couldn't be read"
                        .to_string(),
                );
            }
        }
        None => {
            cx.notes
                .push("Some graphic effects (shadows, glows) couldn't be read".to_string());
        }
    }
    Ok(found)
}

/// OXT-25: an object's behavior, at the start of its object section, as a
/// reference the engine looks up when a message comes (BHV-2). Observed in
/// stacks OXT-Beyond and older engines saved (the maintainer's sprite
/// stack, 2026-12-24, eight buttons sharing one behavior button; and the
/// maintainer's other stacks the same day): two bytes (1, then 0x80), the
/// behavior's id in four bytes, then the name of the stack it is in and the
/// name of its file (empty when it is the same file). From format 7.0 on
/// each name follows a four-byte length; before it, each ends with a zero
/// byte. An id of 0 means the behavior is that stack itself; otherwise the
/// id is a button's (the kind isn't stored), and it is read as one.
fn read_behavior(section: &[u8], version: u32) -> Option<String> {
    let u32_at = |at: usize| {
        section
            .get(at..at + 4)
            .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize)
    };
    let id = u32_at(2)?;
    // The two names, and that the file's is there too: a behavior in
    // another stack file is found by its stack's name, once that file is
    // open.
    let stack = if version >= 7000 {
        let length = u32_at(6)?;
        let stack = section.get(10..10 + length)?;
        let file_length = u32_at(10 + length)?;
        section.get(14 + length..14 + length + file_length)?;
        String::from_utf8_lossy(stack).into_owned()
    } else {
        let rest = section.get(6..)?;
        let end = rest.iter().position(|&b| b == 0)?;
        rest.get(end + 1..)?.iter().position(|&b| b == 0)?;
        // Older files are in the Mac's own encoding; names are plain ASCII
        // in every one seen.
        String::from_utf8_lossy(&rest[..end]).into_owned()
    };
    let stack = stack.replace('"', "");
    match (id, stack.is_empty()) {
        (0, true) => None,
        (0, false) => Some(format!("stack \"{stack}\"")),
        (_, true) => Some(format!("button id {id}")),
        (_, false) => Some(format!("button id {id} of stack \"{stack}\"")),
    }
}

#[cfg(test)]
mod behavior_tests {
    use super::read_behavior;

    /// OXT-25: the bytes as the sprite stack has them, then a section too
    /// short to hold its names.
    #[test]
    fn oxt_25_a_behavior_is_read_from_its_object_section() {
        let mut section = vec![1, 0x80, 0, 0, 0x0D, 0xE4, 0, 0, 0, 6];
        section.extend(b"Sprite");
        section.extend([0, 0, 0, 0, 1]);
        assert_eq!(
            read_behavior(&section, 7000).as_deref(),
            Some("button id 3556 of stack \"Sprite\"")
        );
        assert_eq!(read_behavior(&section[..12], 7000), None);
        // A stack as the behavior: id 0 (as Master Chess Album has it).
        let mut stack = vec![1, 0x80, 0, 0, 0, 0, 0, 0, 0, 5];
        stack.extend(b"Menus");
        stack.extend([0, 0, 0, 0]);
        assert_eq!(
            read_behavior(&stack, 7000).as_deref(),
            Some("stack \"Menus\"")
        );
        // Before format 7.0, each name ends with a zero byte (as
        // Air-Traffic-Control.rev has it).
        let mut old = vec![1, 0x80, 0, 0, 0x36, 0x61];
        old.extend(b"AirTrafficControl");
        old.extend([0, 0]);
        assert_eq!(
            read_behavior(&old, 2700).as_deref(),
            Some("button id 13921 of stack \"AirTrafficControl\"")
        );
    }
}

#[cfg(test)]
mod effects_tests {
    use super::*;

    #[test]
    fn effects_are_read_with_a_few_bytes_after_them() {
        // FX-6: a color overlay (mask 16, 9 bytes): opacity, red, green,
        // blue, then its blend mode.
        let overlay = [0, 9, 0, 16, 200, 1, 2, 3, 0];
        let (effects, more) = read_effects(&overlay).expect("reads");
        assert_eq!(effects.len(), 1);
        assert_eq!(effects[0].0, "colorOverlay");
        assert_eq!(more, 0);
        for extra in 1..=3 {
            let mut section = overlay.to_vec();
            section.extend(vec![0; extra]);
            let (after, more) = read_effects(&section).expect("reads");
            assert_eq!(after[0].1.text(), effects[0].1.text());
            assert!(more > 0, "the bytes after them are told");
        }
        let mut section = overlay.to_vec();
        section.extend([0; 4]);
        assert!(read_effects(&section).is_none());
    }
}

/// The graphic effects at the end of an object section (FX-5), as OXT-Beyond
/// saves them (format 8.1, observed 2026-12-17 by saving stacks with one
/// setting changed at a time): a 2-byte length that counts itself, a 2-byte
/// mask (1 dropShadow, 2 innerShadow, 4 outerGlow, 8 innerGlow, 16
/// colorOverlay), then each effect present, in the order drop shadow, outer
/// glow, inner shadow, inner glow, color overlay: its opacity, red, green
/// and blue bytes, then its other settings packed in bits, high bit first.
/// What comes before the effects (a behavior) has no fixed size, so the
/// effects are found as the end of the section whose length and mask agree.
fn read_effects(section: &[u8]) -> Option<(Vec<(String, Value)>, usize)> {
    const ORDER: [(u16, &str); 5] = [
        (1, "dropShadow"),
        (4, "outerGlow"),
        (2, "innerShadow"),
        (8, "innerGlow"),
        (16, "colorOverlay"),
    ];
    let size = |mask: u16| -> usize {
        4 + ORDER
            .iter()
            .filter(|(bit, _)| mask & bit != 0)
            .map(|(bit, _)| match bit {
                1 | 2 => 10,
                4 | 8 => 8,
                _ => 5,
            })
            .sum::<usize>()
    };
    // FX-6: in some files (the maintainer's, 2026-12-24, formats 7.0 to
    // 8.1) one to three bytes of another setting follow the effects; one
    // that ends the section exactly is taken first.
    let fits = |at: usize, extra: usize| {
        let length = usize::from(u16::from_be_bytes([section[at], section[at + 1]]));
        let mask = u16::from_be_bytes([section[at + 2], section[at + 3]]);
        mask != 0 && mask < 32 && at + length + extra == section.len() && size(mask) == length
    };
    let (start, extra) = (0..=3).find_map(|extra| {
        (0..section.len().saturating_sub(3))
            .find(|&at| fits(at, extra))
            .map(|at| (at, extra))
    })?;
    let mask = u16::from_be_bytes([section[start + 2], section[start + 3]]);
    let mut at = start + 4;
    let mut found = Vec::new();
    for (bit, name) in ORDER {
        if mask & bit == 0 {
            continue;
        }
        let record = section.get(at..at + size(bit) - 4)?;
        at += record.len();
        found.push((name.to_string(), Value::from(effect_array(bit, record))));
    }
    Some((found, extra))
}

/// One effect's settings from its saved record (FX-5).
fn effect_array(bit: u16, record: &[u8]) -> Array {
    // The settings' widths in bits, in the order they are packed.
    let fields: &[(&str, u32)] = match bit {
        1 | 2 => &[
            ("blendMode", 4),
            ("filter", 3),
            ("size", 8),
            ("spread", 8),
            ("angle", 9),
            ("distance", 15),
            ("knockout", 1),
        ],
        4 => &[
            ("blendMode", 4),
            ("filter", 3),
            ("size", 8),
            ("spread", 8),
            ("range", 8),
        ],
        8 => &[
            ("blendMode", 4),
            ("filter", 3),
            ("size", 8),
            ("spread", 8),
            ("range", 8),
            ("source", 1),
        ],
        _ => &[("blendMode", 4)],
    };
    let mut a = Array::new();
    a.set("opacity", Value::from(record[0].to_string()));
    a.set(
        "color",
        Value::from(format!("{},{},{}", record[1], record[2], record[3])),
    );
    let mut bits = record[4..]
        .iter()
        .flat_map(|b| (0..8).rev().map(move |i| (b >> i) & 1));
    for (key, width) in fields {
        let n = (0..*width).fold(0u32, |n, _| (n << 1) | u32::from(bits.next().unwrap_or(0)));
        let value = match *key {
            // Only the inner shadow has no knockout setting.
            "knockout" if bit == 2 => continue,
            "knockout" => (n == 1).to_string(),
            "source" => if n == 1 { "center" } else { "edge" }.to_string(),
            "filter" => ["gaussian", "box1pass", "box2pass", "box3pass"]
                .get(n as usize)
                .unwrap_or(&"box3pass")
                .to_string(),
            // OXT's Dictionary names three blend modes; the numbers of the
            // others weren't observed, so they read as normal.
            "blendMode" => match n {
                1 => "multiply",
                6 => "colorDodge",
                _ => "normal",
            }
            .to_string(),
            _ => n.to_string(),
        };
        a.set(key, Value::from(value));
    }
    a
}

/// A string property, set when it isn't empty.
fn set(node: &mut PartNode, name: &str, value: impl Into<String>) {
    let value = value.into();
    if !value.is_empty() {
        node.props.push((name.to_string(), Value::from(value)));
    }
}

/// A new node of a kind from an object's common header.
fn node_of(kind: &str, c: &Common, cx: &Cx) -> PartNode {
    let mut node = PartNode {
        kind: kind.to_string(),
        id: i64::from(c.id),
        script: c.script.clone(),
        ..PartNode::default()
    };
    set(&mut node, "name", c.name.clone());
    if kind != "card" && kind != "background" {
        set(
            &mut node,
            "rect",
            format!("{},{},{},{}", c.rect[0], c.rect[1], c.rect[2], c.rect[3]),
        );
    }
    if !bit(c.flags, 11) && kind != "stack" && kind != "card" {
        set(&mut node, "visible", "false");
    }
    if bit(c.flags, 12) {
        set(&mut node, "enabled", "false");
    }
    // OXT-32: a control that keeps its place and size.
    if bit(c.flags, 27) && !matches!(kind, "stack" | "card") {
        set(&mut node, "locklocation", "true");
    }
    if !c.tooltip.is_empty() && kind != "stack" && kind != "card" && kind != "background" {
        set(&mut node, "tooltip", c.tooltip.clone());
    }
    for (prop, value) in &c.colors {
        set(&mut node, prop, value.clone());
    }
    // OXT-23: a control's; a stack's and a card's do nothing.
    if let Some(w) = c
        .border_width
        .filter(|_| !matches!(kind, "stack" | "card" | "background"))
    {
        set(&mut node, "borderwidth", w.to_string());
    }
    // PRT-19. A card has neither here.
    if kind != "card" && c.blend != 0 {
        set(&mut node, "blendlevel", c.blend.to_string());
    }
    if let Some(ink) = c.ink.filter(|_| !matches!(kind, "card" | "stack")) {
        set(&mut node, "ink", ink);
    }
    for (key, value) in &c.custom {
        node.props.push((key.clone(), value.clone()));
    }
    for (key, value) in &c.effects {
        node.props.push((key.clone(), value.clone()));
    }
    if let Some((font, size, style, _)) = c.font.and_then(|i| cx.fonts.get(i as usize)) {
        if matches!(kind, "button" | "field") {
            set(&mut node, "textfont", font.clone());
            if *size != 0 {
                set(&mut node, "textsize", size.to_string());
            }
        }
        // The field's own textStyle (buttons have none yet).
        let names = font_style(*style);
        if kind == "field" && !names.is_empty() {
            set(&mut node, "textstyle", names);
        }
    }
    node
}

/// The custom property sets after an object's tail (OT_CUSTOM records). The
/// unnamed set's keys become custom properties; a named set is kept as one
/// array property named after it, and listed in the customPropertySets
/// (PRP-16).
fn read_props(r: &mut Reader, node: &mut PartNode, cx: &mut Cx) -> Result<(), XtError> {
    let mut sets: Vec<String> = Vec::new();
    while r.peek() == Some(24) {
        r.u8()?;
        let set_name = text(r, cx)?;
        let value = if cx.version < 7000 {
            let mut array = Array::new();
            for (k, v) in read_legacy_array(r, cx)? {
                array.set(&k, v);
            }
            Value::from(array)
        } else {
            read_typed_value(r)?
        };
        if set_name.is_empty() {
            if let Value::Array(a) = &value {
                for key in a.keys() {
                    let v = a.get(key).cloned().unwrap_or_default();
                    node.props.push((key.to_lowercase(), v));
                }
            }
        } else if !matches!(&value, Value::Array(a) if a.is_empty()) {
            node.props.push((set_name.to_lowercase(), value));
            sets.push(set_name);
        }
    }
    if !sets.is_empty() {
        set(node, "custompropertysets", sets.join("\n"));
    }
    // OXT-37: the drawing saved for OpenXTalk was made from the SVG saved
    // beside it, which says more: the image's pixels are drawn from that.
    if node.kind == "image" && node.props.iter().any(|(k, _)| k == "svgxml") {
        node.props
            .retain(|(k, v)| k != "text" || !xt_core::drawing::is_drawing(&v.bytes()));
    }
    Ok(())
}

fn read_fonts(r: &mut Reader, cx: &mut Cx) -> Result<(), XtError> {
    let fonts = r.u16()?;
    for _ in 0..fonts {
        let raw = r.u16()?;
        let style = r.u16()?;
        let mut font = text(r, cx)?;
        let mut unicode = raw & 0x8000 != 0;
        if let Some(stripped) = font.strip_suffix(",unicode") {
            font = stripped.to_string();
            unicode = true;
        }
        cx.fonts.push((font, raw & 0x7FFF, style, unicode));
    }
    Ok(())
}

/// A card, and the ids of the controls on it.
fn read_card(r: &mut Reader, cx: &mut Cx) -> Result<(PartNode, Vec<u32>), XtError> {
    r.u8()?;
    let cc = read_common(r, cx, 4)?;
    if cc.blend != 0 || cc.ink.is_some_and(|i| i != "srcCopy") {
        cx.notes
            .push("A card's own ink and blendLevel aren't kept yet".to_string());
    }
    let mut card = node_of("card", &cc, cx);
    read_props(r, &mut card, cx)?;
    let mut on = Vec::new();
    while r.peek() == Some(7) {
        r.u8()?;
        on.push(r.u32()?);
    }
    Ok((card, on))
}

fn read_stack(r: &mut Reader, cx: &mut Cx) -> Result<PartNode, XtError> {
    if r.u8()? != 3 {
        return Err(corrupted());
    }
    let c = read_common(r, cx, 3)?;
    // Two legacy strings: empty in new files, but MetaCard 2.1 and earlier
    // wrote text in the first (observed), as `LTRLYTBT`.
    for _ in 0..2 {
        let n = r.u16()? as usize;
        r.take(n)?;
    }
    r.u32()?; // icon id
    let title = if !bit(c.flags, 25) {
        String::new()
    } else if (5500..7000).contains(&cx.version) {
        // Format 5500 keeps stack titles as UTF-8 in a legacy string.
        legacy_utf8(r)?
    } else {
        text(r, cx)?
    };
    if bit(c.flags, 21) {
        let decorations = r.u16()?;
        // A custom window shape (bit 5, observed) adds its image's id.
        if decorations & 0x20 != 0 {
            r.u32()?;
            cx.notes
                .push("A window's custom shape isn't kept".to_string());
        }
    }
    if bit(c.flags, 24) {
        r.take(8)?; // minimum and maximum width and height
    }
    let externals = text(r, cx)?;
    if !externals.is_empty() {
        cx.notes
            .push("Externals aren't kept: libreXTalk loads extensions its own way".to_string());
    }
    read_fonts(r, cx)?;
    let stack_files = if bit(c.flags, 31) {
        text(r, cx)? // STF-1
    } else {
        String::new()
    };
    let menubar = if bit(c.flags, 17) {
        text(r, cx)?
    } else {
        String::new()
    };
    // The three link colors came after MetaCard 2.1: before it, this bit is
    // set in every stack and nothing follows (observed).
    if cx.version > 2100 && bit(c.flags, 5) {
        for _ in 0..3 {
            r.take(6)?;
            text(r, cx)?;
        }
        r.u8()?;
    }
    let mut stack = node_of("stack", &c, cx);
    set(&mut stack, "label", title);
    set(&mut stack, "menubar", menubar);
    if !stack_files.is_empty() {
        set(&mut stack, "stackfiles", stack_files);
    }
    if !bit(c.flags, 24) {
        set(&mut stack, "resizable", "false");
    }
    // Observed: the only difference between a stack saved with it and without.
    if bit(c.flags, 22) {
        set(&mut stack, "hcaddressing", "true");
    }
    // OXT-26: the destroyStack (observed: the only byte that differs).
    if bit(c.flags, 29) {
        set(&mut stack, "destroystack", "true");
    }
    read_props(r, &mut stack, cx)?;

    // Cards (with the ids of what sits on them), then the stack's controls.
    let mut cards: Vec<(PartNode, Vec<u32>)> = Vec::new();
    let mut controls: Vec<(PartNode, bool)> = Vec::new();
    let mut clips: Vec<PartNode> = Vec::new();
    loop {
        match r.peek() {
            Some(4) => cards.push(read_card(r, cx)?),
            Some(tag) if is_control_tag(tag) => {
                controls.push(read_control(r, cx)?);
            }
            Some(20) | Some(21) => clips.push(read_clip(r, cx)?),
            _ => break,
        }
    }
    let mut stack = assemble(stack, cards, controls, cx);
    stack.children.extend(clips);
    Ok(stack)
}

/// A mu-law byte as a 16-bit sample (the G.711 rule).
fn mulaw(byte: u8) -> i16 {
    let b = !byte;
    let exponent = (b >> 4) & 7;
    let mantissa = i32::from(b & 0x0F);
    let magnitude = (((mantissa << 3) + 0x84) << exponent) - 0x84;
    let value = if b & 0x80 != 0 { -magnitude } else { magnitude };
    value as i16
}

/// 16-bit samples as a WAV file.
fn wav16(samples: &[i16], channels: u16, rate: u16) -> Vec<u8> {
    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    wav(&bytes, channels, rate, 16)
}

/// Samples, already in WAV's order, with a WAV file's header.
fn wav(data: &[u8], channels: u16, rate: u16, bits: u16) -> Vec<u8> {
    let rate = u32::from(rate);
    let block = channels * (bits / 8);
    let len = data.len() as u32;
    let mut out = Vec::with_capacity(data.len() + 44);
    out.extend(b"RIFF");
    out.extend((36 + len).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes()); // linear PCM
    out.extend(channels.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * u32::from(block)).to_le_bytes());
    out.extend(block.to_le_bytes());
    out.extend(bits.to_le_bytes());
    out.extend(b"data");
    out.extend(len.to_le_bytes());
    out.extend(data);
    out
}

/// An audio or video clip (OXT-17): the common header, then (as the format
/// document gives it) an audio clip's samples with their format, channels,
/// sample width and rate, or a video clip's whole movie file.
fn read_clip(r: &mut Reader, cx: &mut Cx) -> Result<PartNode, XtError> {
    let at = r.pos;
    let tag = r.u8()?;
    let c = read_common(r, cx, tag)?;
    let f = c.flags;
    let size = r.u32()? as usize;
    let data = r.take(size)?;
    let mut node;
    if tag == 20 {
        let format = r.u16()?;
        let channels = r.u16()?;
        let width = r.u16()?;
        let rate = r.u16()?;
        trace(|| {
            let bits: Vec<u32> = (0..32).filter(|k| f >> k & 1 == 1).collect();
            format!(
                "{at:#x} audio clip {:?}, {size} bytes, format {format}, {channels} channel(s), width {width}, rate {rate}, flags {bits:?}, next {:#x}",
                c.name, r.pos
            )
        });
        node = node_of("audioClip", &c, cx);
        // The engine plays an audioClip's text as a sound file (SND-2), so
        // the samples become a WAV file that every system plays.
        let channels = channels.max(1);
        let wav = if format == 1 && width == 1 {
            // Format 1 is mu-law (observed: the samples of MetaCard's
            // "glissant.au" rest at 0xFF, mu-law's silence).
            let samples: Vec<i16> = data.iter().map(|b| mulaw(*b)).collect();
            Some(wav16(&samples, channels, rate))
        } else if width == 1 {
            // Unsigned 8-bit, as WAV has it (OXT-24, observed in
            // OXT-Beyond 9.7.1, 2026-12-24).
            Some(wav(data, channels, rate, 8))
        } else if width == 2 {
            // Signed 16-bit. Format 2 is low byte first, as WAV has it
            // (OXT-24, observed in OXT-Beyond 9.7.1 on Apple Silicon,
            // 2026-12-24). Format 0 is high byte first, as AIFF has it
            // (OXT-28, found in the maintainer's Piano Widget demo: its
            // samples run smoothly only that way). The wrong one is noise.
            let order = if format == 0 {
                i16::from_be_bytes
            } else {
                i16::from_le_bytes
            };
            let samples: Vec<i16> = data.as_chunks::<2>().0.iter().map(|b| order(*b)).collect();
            Some(wav16(&samples, channels, rate))
        } else {
            None
        };
        match wav {
            Some(bytes) => node.props.push(("text".to_string(), Value::from(bytes))),
            None => cx.notes.push(format!(
                "The sound of audioClip \"{}\" ({width}-byte samples) wasn't kept",
                c.name
            )),
        }
        // Format 0 and 2 are plain samples, 1 is mu-law (OXT-24, OXT-28).
        if format > 2 {
            cx.notes.push(format!(
                "The sound of audioClip \"{}\" is in a format not checked yet ({format}); it may not sound right",
                c.name
            ));
        }
    } else {
        trace(|| {
            let bits: Vec<u32> = (0..32).filter(|k| f >> k & 1 == 1).collect();
            format!(
                "{at:#x} video clip {:?}, {size} bytes, flags {bits:?}, next {:#x}",
                c.name, r.pos
            )
        });
        node = node_of("videoClip", &c, cx);
        // The whole movie file, kept as it is.
        node.props
            .push(("text".to_string(), Value::from(data.to_vec())));
    }
    read_props(r, &mut node, cx)?;
    Ok(node)
}

fn is_control_tag(tag: u8) -> bool {
    matches!(tag, 5 | 8 | 10 | 14 | 15 | 16 | 17 | 18 | 19 | 23 | 28)
}

/// The fields of a background, whose text is then each card's, not their own,
/// unless every card shares it.
fn texts_to_cards(node: &mut PartNode, fields: &mut std::collections::HashSet<i64>) {
    if node.kind == "field" {
        fields.insert(node.id);
        if !node.props.iter().any(|(k, _)| k == "sharedtext") {
            node.props.retain(|(k, _)| k != "text" && k != "htmltext");
        }
    }
    for child in &mut node.children {
        texts_to_cards(child, fields);
    }
}

/// A field's own scrollbars come right after it, and no card shows them
/// (observed). They become the field's properties (SCL-1).
fn own_scrollbars(cards: &[(PartNode, Vec<u32>)], controls: &mut Vec<(PartNode, bool)>) {
    let shown: std::collections::HashSet<i64> = cards
        .iter()
        .flat_map(|(_, on)| on.iter().map(|id| i64::from(*id)))
        .collect();
    let mut kept: Vec<(PartNode, bool)> = Vec::new();
    let mut by_shape = std::collections::HashSet::new();
    for (node, background) in controls.drain(..) {
        let field = kept.last_mut().filter(|(f, _)| f.kind == "field");
        if let Some((field, _)) =
            field.filter(|_| node.kind == "scrollbar" && !shown.contains(&node.id))
        {
            let sides: Vec<f64> = node
                .props
                .iter()
                .find(|(k, _)| k == "rect")
                .map(|(_, v)| v.text().split(',').filter_map(|n| n.parse().ok()).collect())
                .unwrap_or_default();
            // The field's own flags said which it has. Only when they said
            // nothing is it told by its shape: in a field less tall than
            // its scrollbar is wide, a vertical one looks horizontal.
            let told = (field.props.iter()).any(|(k, _)| k == "vscrollbar" || k == "hscrollbar");
            if !told || by_shape.contains(&field.id) {
                by_shape.insert(field.id);
                let across = matches!(sides[..], [l, t, r, b] if r - l > b - t);
                let name = if across { "hscrollbar" } else { "vscrollbar" };
                set(field, name, "true");
            }
        } else {
            kept.push((node, background));
        }
    }
    *controls = kept;
}

/// Put cards and controls together the libreXTalk way: a group that is a
/// background, or that several cards show, is the stack's, and each card
/// names the ones it shows (OBJ-33). Every other control goes on its card.
fn assemble(
    mut stack: PartNode,
    cards: Vec<(PartNode, Vec<u32>)>,
    mut controls: Vec<(PartNode, bool)>,
    cx: &mut Cx,
) -> PartNode {
    own_scrollbars(&cards, &mut controls);
    let mut by_id: std::collections::HashMap<u32, (PartNode, bool)> = controls
        .into_iter()
        .map(|(node, background)| (node.id as u32, (node, background)))
        .collect();
    let mut uses = std::collections::HashMap::new();
    for id in cards.iter().flat_map(|(_, on)| on) {
        *uses.entry(*id).or_insert(0) += 1;
    }
    let mut backgrounds: Vec<PartNode> = Vec::new();
    let mut card_nodes = Vec::new();
    for (mut card, on) in cards {
        for id in on {
            let is_background = by_id.get(&id).is_some_and(|(_, b)| *b);
            if !is_background && uses[&id] < 2 {
                card.children
                    .extend(by_id.remove(&id).map(|(control, _)| control));
                continue;
            }
            if let Some((mut group, _)) = by_id.remove(&id) {
                if is_background {
                    group.kind = "background".to_string();
                }
                backgrounds.push(group);
            }
            // At the very back, it is the card's background in older files too.
            let shared = backgrounds.iter().find(|g| g.id == i64::from(id));
            match shared.map(|g| g.kind == "background") {
                Some(true) if card.children.is_empty() && card.background.is_none() => {
                    card.background = Some(i64::from(id));
                }
                Some(_) => card.children.push(PartNode {
                    kind: xt_core::PLACED.to_string(),
                    id: i64::from(id),
                    ..PartNode::default()
                }),
                None => {}
            }
        }
        card_nodes.push(card);
    }
    // A background's fields have a text for each card (OBJ-32).
    let mut on_background = std::collections::HashSet::new();
    for bg in &mut backgrounds {
        texts_to_cards(bg, &mut on_background);
    }
    for (card, own) in std::mem::take(&mut cx.own) {
        let card = card_nodes.iter_mut().find(|c| c.id == i64::from(card));
        if let Some(card) = card.filter(|_| on_background.contains(&own.0)) {
            card.own.push(own);
        }
    }
    for card in &mut card_nodes {
        card.own.sort_by_key(|(id, _, _)| *id);
    }
    // A scrollbar no card shows is a field's or group's own scrollbar
    // (observed); anything else on no card is noted as such.
    let (own_scrollbars, others): (Vec<_>, Vec<_>) = by_id
        .values()
        .partition(|(node, _)| node.kind == "scrollbar");
    if !own_scrollbars.is_empty() {
        cx.notes
            .push("Group scrollbars aren't kept yet".to_string());
    }
    if !others.is_empty() {
        cx.notes.push(format!(
            "{} control(s) on no card weren't kept",
            others.len()
        ));
    }
    // libreXTalk cards need a background object only when they use one.
    stack.children.extend(backgrounds);
    stack.children.extend(card_nodes);
    stack
}

/// One control record: (node, whether it is a background group).
fn read_control(r: &mut Reader, cx: &mut Cx) -> Result<(PartNode, bool), XtError> {
    let at = r.pos;
    let tag = r.u8()?;
    let c = read_common(r, cx, tag)?;
    let f = c.flags;
    trace(|| {
        let bits: Vec<u32> = (0..32).filter(|k| f >> k & 1 == 1).collect();
        format!(
            "{at:#x} record {tag}, id {}, {:?}, flags {bits:?}, tail at {:#x}",
            c.id, c.name, r.pos
        )
    });
    match tag {
        8 => {
            let mut node = node_of("button", &c, cx);
            look(&mut node, f, "button");
            // Bit 15 is a button's autoHilite (OXT-15, observed).
            if !bit(f, 15) {
                set(&mut node, "autohilite", "false");
            }
            // OXT-31, observed: how it looks while hilited (BTN-18).
            for (b, prop) in [(30, "hilitefill"), (31, "hiliteborder")] {
                if !bit(f, b) {
                    set(&mut node, prop, "false");
                }
            }
            if bit(f, 20) {
                set(&mut node, "showhilite", "true");
            }
            // Bit 25 is F_HAS_ICONS (observed: an OXT stack with it alone
            // has the five icon ids; bit 17, set with it by `set the icon`,
            // adds no data).
            // The five ids are images, in the document's order (ICN-1).
            // MetaCard 2.1 and earlier: always the icon's id, and with bit 25
            // the highlighted one's (observed).
            if cx.version <= 2100 {
                let icons = ["icon", "hiliteicon"];
                for prop in &icons[..if bit(f, 25) { 2 } else { 1 }] {
                    let n = r.u32()?;
                    if n != 0 {
                        set(&mut node, prop, (n as i32).to_string());
                    }
                }
            } else if bit(f, 25) {
                for prop in ["armedicon", "disabledicon", "hiliteicon", "icon", "visitedicon"] {
                    let n = r.u32()?;
                    if n != 0 {
                        set(&mut node, prop, (n as i32).to_string());
                    }
                }
            }
            let wide = unicode_font(&c, cx);
            if bit(f, 21) {
                set(&mut node, "label", label_text(r, cx, wide)?);
            }
            // OXT-20: kept, so a save in OXT's format gives it back.
            if bit(f, 24) {
                set(&mut node, "titlewidth", r.u16()?.to_string());
            }
            // Bit 22 is F_NO_MARGINS (observed): then no margins follow.
            if !bit(f, 22) {
                margins(r, &mut node, 4)?;
            }
            // The stack this button opens as its menu (MNU-28).
            let menu_name = text(r, cx)?;
            if !menu_name.is_empty() {
                set(&mut node, "menuname", menu_name.clone());
            }
            let menu = if bit(f, 23) { label_text(r, cx, wide)? } else { String::new() };
            r.u8()?; // family and menuButton
            let mode = r.u8()?;
            let style = f & 7;
            // Button styles in flag bits 0-2 (observed): 0 is standard,
            // opaque, shadow, or transparent, told apart by the border (5),
            // opaque (6), and shadow (7) flags.
            let style_name = match style {
                0 if bit(f, 7) => "shadow",
                0 if bit(f, 5) => "standard",
                0 if bit(f, 6) => "opaque",
                0 => "transparent",
                1 => "roundRect",
                3 => "checkbox",
                4 => "radioButton",
                5 => "menu",
                7 => "rectangle",
                other => {
                    cx.notes.push(format!(
                        "A button style libreXTalk doesn't know yet (style {other}) became standard"
                    ));
                    "standard"
                }
            };
            if style_name != "standard" {
                set(&mut node, "style", style_name);
            }
            // A rectangle button with threeD is beveled (BTN-7). OpenXTalk's
            // threeD is true unless turned off, and the flag says so; ours
            // is false unless set, so say it here, where it shows.
            if style_name == "rectangle" && bit(f, 8) {
                set(&mut node, "threed", "true");
            }
            // Menu modes on disk (observed): 1 tabbed, 6 pulldown, 7 popup,
            // 8 option, 9 cascade, 10 comboBox; 0 for buttons that aren't
            // menus. An option or tabbed menu with items stores its
            // menuHistory next.
            if style == 5 {
                let name = match mode {
                    1 => "tabbed",
                    6 | 0 => "pulldown",
                    7 => "popup",
                    8 => "option",
                    9 => "cascade",
                    10 => "comboBox",
                    m => {
                        return Err(XtError::new(format!(
                            "This stack has a menu button mode libreXTalk can't read yet (mode {m}; see docs/design/oxt-import.md, 3a)"
                        )))
                    }
                };
                if name != "pulldown" {
                    set(&mut node, "menumode", name);
                }
                // With items of its own, or with a menuName (FN-6): a menu
                // made as a stack, so its own items are empty.
                if matches!(mode, 1 | 8) && !(menu.is_empty() && menu_name.is_empty()) {
                    set(&mut node, "menuhistory", r.u16()?.to_string());
                }
            } else if cx.version <= 2100 && mode == 8 {
                // Old option menus keep their choice whatever their style.
                set(&mut node, "menuhistory", r.u16()?.to_string());
            }
            set(&mut node, "text", menu);
            if bit(f, 26) {
                set(&mut node, "menulines", r.u16()?.to_string());
            }
            // OXT-37: the key that clicks it, as text to show and as an X11
            // key symbol, its modifiers, and its mnemonic.
            let shown = text(r, cx)?;
            if !shown.is_empty() {
                set(&mut node, "acceltext", shown);
            }
            if let Some(key) = key_name(r.u16()?) {
                set(&mut node, "accelkey", key);
            }
            let held = u32::from(r.u8()?);
            let held: Vec<&str> = KEY_MODIFIERS
                .iter()
                .enumerate()
                .filter(|(n, _)| bit(held, *n as u32))
                .map(|(_, name)| *name)
                .collect();
            if !held.is_empty() {
                set(&mut node, "accelmods", held.join(","));
            }
            let letter = r.u8()?;
            if letter != 0 {
                set(&mut node, "mnemonic", letter.to_string());
            }
            if !bit(f, 18) {
                set(&mut node, "showname", "false");
            }
            read_props(r, &mut node, cx)?;
            let mut hilite = false;
            while r.peek() == Some(9) {
                r.u8()?;
                let card = r.u32()?;
                let h = r.u8()? != 0;
                if card == 0 || !hilite {
                    hilite = h;
                }
            }
            if hilite {
                set(&mut node, "hilite", "true");
            }
            Ok((node, false))
        }
        10 => {
            let mut node = node_of("field", &c, cx);
            look(&mut node, f, "field");
            margins(r, &mut node, 8)?;
            // PAR-6: the field's own, for the lines that set none.
            let indent = r.u16()? as i16;
            if indent != 0 {
                set(&mut node, "firstindent", indent.to_string());
            }
            if bit(f, 26) {
                let tabs: Vec<String> = (0..r.u16()?)
                    .map(|_| Ok(r.u16()?.to_string()))
                    .collect::<Result<_, XtError>>()?;
                set(&mut node, "tabstops", tabs.join(","));
            }
            // SCL-1: the field says which scrollbars it has.
            for (b, prop) in [(23, "vscrollbar"), (22, "hscrollbar")] {
                if bit(f, b) {
                    set(&mut node, prop, "true");
                }
            }
            for (b, prop) in FIELD_FLAGS {
                if bit(f, b) {
                    set(&mut node, prop, "true");
                }
            }
            // LFD-5: a list opens locked, unless it says it isn't.
            if bit(f, 21) && !bit(f, 18) {
                set(&mut node, "locktext", "false");
            }
            // Bit 28 is set when the autoHilite is false.
            if bit(f, 28) {
                set(&mut node, "autohilite", "false");
            }
            read_props(r, &mut node, cx)?;
            let own_style = node.props.iter().any(|(k, _)| k == "textstyle");
            let mut content: Vec<(u32, Vec<(Pieces, Style)>)> = Vec::new();
            while r.peek() == Some(11) {
                r.u8()?;
                let card = r.u32()?;
                let mut lines = Vec::new();
                while matches!(r.peek(), Some(12) | Some(26)) {
                    lines.push(read_paragraph(r, cx, own_style)?);
                }
                content.push((card, lines));
            }
            // The text and its style runs (OXT-11): a styled field is kept
            // as its htmlText, which the engine reads back into runs.
            // A text for each card is kept apart (OBJ-32), and used if the
            // field turns out to be on a background. Card 0 is every card.
            let shared = content.iter().position(|(card, _)| *card == 0);
            let first = shared.unwrap_or(0);
            for (i, (card, lines)) in content.into_iter().enumerate() {
                let mut all = String::new();
                let mut pieces = Vec::new();
                let mut settings = Vec::new();
                for (i, (line, own)) in lines.into_iter().enumerate() {
                    settings.push(own);
                    if i > 0 {
                        all.push('\n');
                        pieces.push((1, Style::new()));
                    }
                    for (t, style) in line {
                        all.push_str(&t);
                        pieces.push((t.chars().count(), style));
                    }
                }
                let runs = Runs::from_pieces(pieces).with_lines(settings);
                let (key, value) = if runs.is_plain() {
                    ("text", all)
                } else {
                    ("htmltext", styles::to_html(&all, &runs))
                };
                if card != 0 && !value.is_empty() {
                    let value = Value::from(value.as_str());
                    cx.own.push((card, (node.id, key.to_string(), value)));
                }
                if i == first {
                    set(&mut node, key, value);
                }
                if card == 0 {
                    set(&mut node, "sharedtext", "true");
                }
            }
            // A field's own scrollbars follow it, but so can an ordinary
            // scrollbar control (observed): a scrollbar here is read as a
            // control of its own, and `own_scrollbars` tells them apart.
            Ok((node, false))
        }
        5 => {
            let mut node = node_of("group", &c, cx);
            if bit(f, 21) {
                set(&mut node, "label", text(r, cx)?);
            }
            // OXT-20: its margins (bit 19) and boundingRect (bit 25), kept
            // so a save in OXT's format gives them back.
            if bit(f, 19) {
                margins(r, &mut node, 4)?;
            }
            if bit(f, 25) {
                // Its left, top, width, and height (OXT-32).
                let (l, t) = (r.u16()? as i16 as i32, r.u16()? as i16 as i32);
                let (w, h) = (i32::from(r.u16()?), i32::from(r.u16()?));
                let rect = format!("{l},{t},{},{}", l + w, t + h);
                set(&mut node, "boundingrect", rect);
            }
            read_props(r, &mut node, cx)?;
            while r.peek().is_some_and(is_control_tag) {
                let (child, _) = read_control(r, cx)?;
                node.children.push(child);
            }
            if r.u8()? != 6 {
                return Err(XtError::new("A group in the stack file isn't closed"));
            }
            // A group that isn't group-only (observed: bit 24 clear) is a
            // background.
            Ok((node, !bit(f, 24)))
        }
        14 => {
            let mut node = node_of("image", &c, cx);
            if bit(f, 16) {
                set(&mut node, "filename", text(r, cx)?);
            } else {
                read_image_data(r, &c, &mut node, cx)?;
            }
            let spot = format!("{},{}", r.u16()?, r.u16()?);
            if spot != "1,1" {
                set(&mut node, "hotspot", spot);
            }
            // IMG-19: the engine works out its size unturned.
            if bit(f, 26) {
                let angle = r.u16()?;
                if angle != 0 {
                    set(&mut node, "angle", angle.to_string());
                }
            }
            read_props(r, &mut node, cx)?;
            Ok((node, false))
        }
        18 => {
            let mut node = node_of("graphic", &c, cx);
            // A graphic's bit 6 is filled, which its opaque also sets
            // (OXT-15, observed).
            if bit(f, 6) {
                set(&mut node, "filled", "true");
            }
            // GRC-15 and GRC-31: observed by saving stacks in OXT-Beyond
            // with one setting changed at a time (2026-12-20).
            for (b, prop) in [(17, "markerdrawn"), (18, "markerfilled")] {
                if bit(f, b) {
                    set(&mut node, prop, "true");
                }
            }
            // GRC-34: set when the edges are smooth.
            if !bit(f, 24) {
                set(&mut node, "antialiased", "false");
            }
            match (bit(f, 14), bit(f, 26)) {
                (true, _) => {} // round
                (_, true) => set(&mut node, "capstyle", "square"),
                _ => set(&mut node, "capstyle", "butt"),
            }
            match (bit(f, 16), bit(f, 15)) {
                (true, true) => set(&mut node, "joinstyle", "bevel"),
                (true, false) => set(&mut node, "joinstyle", "miter"),
                _ => {} // round
            }
            r.u16()?; // angle
            let line = r.u16()?;
            if line != 1 {
                set(&mut node, "linesize", line.to_string());
            }
            // Graphic styles in flag bits 0-2 (observed), each with the
            // data the document lists for it.
            let read_points = |r: &mut Reader| -> Result<String, XtError> {
                let n = r.u16()?;
                let mut lines = Vec::new();
                for _ in 0..n {
                    let x = r.u16()? as i16;
                    let y = r.u16()? as i16;
                    lines.push(format!("{x},{y}"));
                }
                Ok(lines.join("\n"))
            };
            match f & 7 {
                0 => {}
                1 => {
                    set(&mut node, "style", "roundRect");
                    set(&mut node, "roundradius", r.u16()?.to_string());
                }
                4 => {
                    set(&mut node, "style", "oval");
                    r.take(4)?;
                }
                5 => {
                    set(&mut node, "style", "regular");
                    set(&mut node, "polysides", r.u16()?.to_string());
                }
                kind @ (2 | 3 | 6) => {
                    if kind == 2 {
                        // A polygon's markers come first.
                        let width = r.u16()?;
                        let marker = read_points(r)?;
                        if !marker.is_empty() {
                            set(&mut node, "markerlinesize", width.to_string());
                            set(&mut node, "markerpoints", marker);
                        }
                    }
                    // OXT-29: arrowheads (found in the libDate stack, whose
                    // four lines are arrows, one of them both ways).
                    for (b, prop) in [(21, "startarrow"), (22, "endarrow")] {
                        if bit(f, b) {
                            set(&mut node, prop, "true");
                        }
                    }
                    let arrow = r.u16()?;
                    if arrow != 3 {
                        set(&mut node, "arrowsize", arrow.to_string());
                    }
                    let points = read_points(r)?;
                    let name = match kind {
                        2 => "polygon",
                        3 => "curve",
                        _ => "line",
                    };
                    set(&mut node, "style", name);
                    set(&mut node, "points", points);
                }
                other => {
                    return Err(XtError::new(format!(
                        "This stack has a graphic style libreXTalk can't read yet (style {other}; see docs/design/oxt-import.md, 3a)"
                    )))
                }
            }
            if bit(f, 20) {
                // GRC-31: a byte for each length.
                let n = r.u16()?;
                let lengths = r.take(n as usize)?.iter().map(u8::to_string);
                let dashes = lengths.collect::<Vec<_>>().join(",");
                set(&mut node, "dashes", dashes);
            }
            if bit(f, 25) {
                set(&mut node, "label", text(r, cx)?);
            }
            read_props(r, &mut node, cx)?;
            Ok((node, false))
        }
        15 => {
            let mut node = node_of("scrollbar", &c, cx);
            let (places, start, end) = read_scrollbar_tail(r, f, cx)?;
            // OXT-30: its style, before its thumb: only a standard
            // scrollbar's thumbSize holds the thumb back (SCB-4).
            if bit(f, 15) {
                set(&mut node, "style", "scale");
            } else if bit(f, 18) {
                set(&mut node, "style", "progress");
            }
            set(&mut node, "startvalue", start.clone());
            set(&mut node, "endvalue", end.clone());
            if let Some(places) = places {
                // Stored scaled to 0-65535 across the range.
                let (s, e) = (start.parse::<f64>().unwrap_or(0.0), end.parse::<f64>().unwrap_or(65535.0));
                let part = |n: u16| f64::from(n) / 65535.0 * (e - s);
                set(&mut node, "thumbposition", format_number((s + part(places[0])).round()));
                // OXT-30: the thumb's size and its two steps, to what the
                // two bytes can tell apart; a new scrollbar's own are left out.
                let names = ["thumbsize", "lineincrement", "pageincrement"];
                for (i, name) in names.into_iter().enumerate() {
                    if places[i + 1] != NEW_SCROLLBAR[i] {
                        let n = part(places[i + 1]).abs();
                        let step = if (e - s).abs() >= 100.0 { 100.0 } else { 10_000.0 };
                        set(&mut node, name, format_number((n * step).round() / step));
                    }
                }
            }
            if bit(f, SHOW_VALUE) {
                set(&mut node, "showvalue", "true");
            }
            if c.rect[2] - c.rect[0] > c.rect[3] - c.rect[1] {
                set(&mut node, "orientation", "horizontal");
            }
            read_props(r, &mut node, cx)?;
            Ok((node, false))
        }
        23 => {
            let mut node = node_of("part", &c, cx);
            node.part = Some("player".to_string());
            set(&mut node, "filename", text(r, cx)?);
            let (start, end) = (r.u32()?, r.u32()?);
            if start != u32::MAX || end != u32::MAX {
                cx.notes.push("A player's start and end times aren't kept yet".to_string());
            }
            let rate = r.u32()? as i32;
            let rate = f64::from(rate) / 2_147_483_647.0 * 10.0;
            if (rate - 1.0).abs() > 0.001 {
                set(&mut node, "playrate", format_number((rate * 1000.0).round() / 1000.0));
            }
            if !text(r, cx)?.is_empty() {
                cx.notes.push("A player's callbacks aren't kept: they count in a different time unit".to_string());
            }
            read_props(r, &mut node, cx)?;
            Ok((node, false))
        }
        28 => {
            // A LiveCode Builder widget: its kind and its saved state are
            // kept as properties, so nothing is lost and a libreXTalk part
            // definition can take them up later (OXT-7).
            let kind = r.string()?; // always modern (8000+)
            let state = read_typed_value(r)?;
            let mut node = node_of("part", &c, cx);
            set(&mut node, "widgetkind", kind.clone());
            if !state.text().is_empty() || state.is_array() {
                node.props.push(("widgetstate".to_string(), state));
            }
            read_props(r, &mut node, cx)?;
            cx.notes.push(format!(
                "A widget ({kind}) became a plain part, with its kind and saved state kept as its widgetKind and widgetState: libreXTalk doesn't run LiveCode Builder"
            ));
            Ok((node, false))
        }
        17 => {
            let mut node = node_of("part", &c, cx);
            read_props(r, &mut node, cx)?;
            cx.notes.push("A color palette object became a plain part".to_string());
            Ok((node, false))
        }
        16 => {
            cx.notes.push("Magnifier palettes aren't supported".to_string());
            Ok((node_of("part", &c, cx), false))
        }
        _ => Err(XtError::new(format!(
            "This stack has an object libreXTalk can't read yet (record {tag}: EPS objects aren't supported)"
        ))),
    }
}

/// A new scrollbar's thumbSize, line step, and page step, as OpenXTalk
/// stores them, of 65535 (OXT-30).
pub(crate) const NEW_SCROLLBAR: [u16; 3] = [0x2000, 0x0200, 0x2000];

/// The flag of a scrollbar's showValue (OXT-30, observed 2026-12-25).
pub(crate) const SHOW_VALUE: u32 = 17;

/// A scrollbar's tail: its thumb's place, size, line step, and page step, then its range.
type ScrollbarTail = (Option<[u16; 4]>, String, String);

fn read_scrollbar_tail(r: &mut Reader, f: u32, cx: &mut Cx) -> Result<ScrollbarTail, XtError> {
    let mut thumb = None;
    if bit(f, 14) {
        thumb = Some([r.u16()?, r.u16()?, r.u16()?, r.u16()?]);
    }
    let (mut start, mut end) = (String::from("0"), String::from("65535"));
    if bit(f, 16) {
        start = text(r, cx)?;
        end = text(r, cx)?;
        r.take(6)?;
    }
    Ok((thumb, start, end))
}

/// A picture's mask, and its size in pixels when it is shown at another.
type MaskAndSize = (Vec<u8>, Option<(u32, u32)>);

/// An image's embedded data (the document's Images section). GIF, JPEG,
/// and PNG bytes are kept as they are, as an image's text (BIN-8); the
/// engine's own run-length 32-bit pixels are kept too, turned into a PNG;
/// palette pictures and PICT or metafile pictures are skipped and noted.
fn read_image_data(
    r: &mut Reader,
    c: &Common,
    node: &mut PartNode,
    cx: &mut Cx,
) -> Result<(), XtError> {
    let f = c.flags;
    let compression = ((f >> 17) & 3) | if bit(f, 22) { 4 } else { 0 };
    // What follows any embedded data: the mask, then (bit 23) the pixel
    // size when it is shown at another size.
    let tail = |r: &mut Reader| -> Result<MaskAndSize, XtError> {
        let n = r.u32()? as usize;
        let mask = r.take(n)?.to_vec();
        let size = if bit(f, 23) {
            Some((u32::from(r.u16()?), u32::from(r.u16()?)))
        } else {
            None
        };
        Ok((mask, size))
    };
    match compression {
        1..=3 => {
            if bit(f, 20) {
                r.u16()?;
            }
            let n = r.u32()? as usize;
            let bytes = r.take(n)?.to_vec();
            node.props.push(("text".to_string(), Value::from(bytes)));
            tail(r)?;
        }
        0 if bit(f, 15) => {
            // Run-length 32-bit pixels (observed: a size, the runs, a
            // mask, then the pixel size with bit 23).
            let n = r.u32()? as usize;
            let runs = r.take(n)?.to_vec();
            let (mask, size) = tail(r)?;
            let (w, h) = size.unwrap_or((
                (c.rect[2] - c.rect[0]).max(0) as u32,
                (c.rect[3] - c.rect[1]).max(0) as u32,
            ));
            let pixels = unrle(&runs, w as usize * h as usize);
            keep_picture(node, cx, w, h, pixels, &mask);
        }
        0 => {
            // A palette picture, its colors in the object's header. An
            // empty image has no colors and writes nothing (observed). Up
            // to 8 colors have one run-length plane each, one bit a pixel;
            // more are one run of palette numbers, 4 bits a pixel up to 16
            // colors, else 8 (observed).
            let colors = c.palette.len();
            if colors == 0 {
                return Ok(());
            }
            let mut planes = Vec::new();
            for _ in 0..if colors > 8 { 1 } else { colors } {
                let n = r.u32()? as usize;
                planes.push(r.take(n)?);
            }
            let (mask, size) = tail(r)?;
            let (w, h) = size.unwrap_or((
                (c.rect[2] - c.rect[0]).max(0) as u32,
                (c.rect[3] - c.rect[1]).max(0) as u32,
            ));
            let pixels = palette_pixels(&planes, &c.palette, w as usize, h as usize);
            keep_picture(node, cx, w, h, pixels, &mask);
        }
        _ => {
            // A compiled drawing (bit 22, DRW-7), or PICT or a metafile:
            // the same layout as an embedded file.
            if bit(f, 20) {
                r.u16()?;
            }
            let n = r.u32()? as usize;
            let bytes = r.take(n)?.to_vec();
            tail(r)?;
            if compression == 4 && xt_core::drawing::is_drawing(&bytes) {
                // Kept as it is, as LiveCode keeps it; shown as SVG. One
                // that can't be shown whole is noted (DRW-6).
                match xt_core::drawing::to_svg(&bytes, "#C0C0C0") {
                    Ok(drawn) => {
                        if let Some(fault) = drawn.fault {
                            cx.notes.push(format!(
                                "The drawing in image id {} is shown only in part: {fault}",
                                node.id
                            ));
                        }
                    }
                    Err(e) => cx.notes.push(format!(
                        "The drawing in image id {} isn't shown: {}",
                        node.id, e.message
                    )),
                }
                node.props.push(("text".to_string(), Value::from(bytes)));
            } else {
                cx.notes
                    .push("A picture stored as PICT or a metafile wasn't kept".to_string());
            }
        }
    }
    Ok(())
}

/// Keep a picture stored as pixels, as a PNG, with its mask as its
/// transparency; note one that can't be read.
fn keep_picture(
    node: &mut PartNode,
    cx: &mut Cx,
    w: u32,
    h: u32,
    pixels: Option<Vec<u8>>,
    mask: &[u8],
) {
    let Some(mut pixels) = pixels else {
        cx.notes
            .push("A picture stored as pixels couldn't be read and wasn't kept".to_string());
        return;
    };
    if !mask.is_empty() {
        // One bit a pixel: set where the picture shows.
        let (w, h) = (w as usize, h as usize);
        match unrle_bytes(mask, row_bytes(w, 1) * h) {
            Some(bits) => {
                for (i, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    if sample(&bits, w, 1, i) == 0 {
                        pixel[3] = 0;
                    }
                }
            }
            None => cx
                .notes
                .push("A picture's transparency (its mask) wasn't kept".to_string()),
        }
    }
    node.props
        .push(("text".to_string(), Value::from(png(w, h, &pixels))));
}

/// Bytes in a row of pixels: rows are padded to 4 bytes (observed).
fn row_bytes(width: usize, bits: usize) -> usize {
    (width * bits).div_ceil(32) * 4
}

/// Pixel `i` (counting across, then down) of `bits` bits, high bits first.
fn sample(data: &[u8], width: usize, bits: usize, i: usize) -> usize {
    let bit = (i % width) * bits;
    let byte = data[i / width * row_bytes(width, bits) + bit / 8] as usize;
    byte >> (8 - bits - bit % 8) & ((1 << bits) - 1)
}

/// Run-length bytes: a byte n, then one byte repeated n - 128 times when n
/// is 128 or more, else n literal bytes. `None` if they aren't `count`.
fn unrle_bytes(runs: &[u8], count: usize) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < runs.len() && out.len() < count {
        let n = runs[i] as usize;
        i += 1;
        if n >= 128 {
            out.resize(out.len() + n - 128, *runs.get(i)?);
            i += 1;
        } else {
            out.extend(runs.get(i..i + n)?);
            i += n;
        }
    }
    (out.len() == count && count > 0).then_some(out)
}

/// A palette picture's pixels as RGBA. A pixel in none of the planes is
/// transparent.
fn palette_pixels(planes: &[&[u8]], palette: &[[u8; 3]], w: usize, h: usize) -> Option<Vec<u8>> {
    let bits = match palette.len() {
        0..=8 => 1,
        9..=16 => 4,
        _ => 8,
    };
    let planes: Vec<Vec<u8>> = planes
        .iter()
        .map(|p| unrle_bytes(p, row_bytes(w, bits) * h))
        .collect::<Option<_>>()?;
    let mut out = Vec::new();
    for i in 0..w * h {
        let color = if bits == 1 {
            planes.iter().position(|p| sample(p, w, 1, i) == 1)
        } else {
            Some(sample(&planes[0], w, bits, i))
        };
        match color.and_then(|n| palette.get(n)) {
            Some([r, g, b]) => out.extend([*r, *g, *b, 255]),
            None => out.extend([0; 4]),
        }
    }
    Some(out)
}

/// The engine's run-length pixels (the document's `rle_true_encode`): a
/// byte n, then n - 128 copies of one 4-byte pixel when n is 128 or more,
/// else n literal pixels; pixels are A, R, G, B. Returns RGBA, opaque (the
/// mask, if any, is separate), or None if the count doesn't match.
fn unrle(runs: &[u8], count: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(count * 4);
    let mut i = 0;
    while i < runs.len() && out.len() < count * 4 {
        let n = runs[i] as usize;
        i += 1;
        if n >= 128 {
            let p = runs.get(i..i + 4)?;
            i += 4;
            for _ in 0..n - 128 {
                out.extend([p[1], p[2], p[3], 255]);
            }
        } else {
            for _ in 0..n {
                let p = runs.get(i..i + 4)?;
                i += 4;
                out.extend([p[1], p[2], p[3], 255]);
            }
        }
    }
    (out.len() == count * 4 && count > 0).then_some(out)
}

/// A PNG of RGBA pixels, with stored (uncompressed) deflate blocks: no
/// dependency, and a browser shows it like any PNG.
fn png(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(rgba.len() + h as usize);
    for row in rgba.chunks((w * 4) as usize) {
        raw.push(0); // no filter
        raw.extend(row);
    }
    let mut z = vec![0x78, 0x01];
    let mut blocks = raw.chunks(65_535).peekable();
    if blocks.peek().is_none() {
        z.extend([1, 0, 0, 0xFF, 0xFF]);
    }
    while let Some(block) = blocks.next() {
        z.push(u8::from(blocks.peek().is_none()));
        let n = block.len() as u16;
        z.extend(n.to_le_bytes());
        z.extend((!n).to_le_bytes());
        z.extend(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + u32::from(x)) % 65_521;
        b = (b + a) % 65_521;
    }
    z.extend(((b << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend(w.to_be_bytes());
    ihdr.extend(h.to_be_bytes());
    ihdr.extend([8, 6, 0, 0, 0]);
    for (kind, data) in [(b"IHDR", ihdr), (b"IDAT", z), (b"IEND", Vec::new())] {
        out.extend((data.len() as u32).to_be_bytes());
        let mut chunk = kind.to_vec();
        chunk.extend(&data);
        out.extend(&chunk);
        out.extend(crc32(&chunk).to_be_bytes());
    }
    out
}

/// CRC-32 (the PNG and gzip one).
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// The modifiers an accelerator key needs, by their bits (OXT-37, observed
/// in OXT-Beyond 9.7.1, 2027-01-01).
pub(crate) const KEY_MODIFIERS: [&str; 4] = ["shift", "command", "option", "control"];

/// The keys that aren't characters, by X11's numbers for them, which a stack
/// file has (OXT-37); a character's number is its own.
const KEY_NAMES: [(u16, &str); 14] = [
    (0xFF08, "backspace"),
    (0xFF09, "tab"),
    (0xFF0D, "return"),
    (0xFF1B, "escape"),
    (0xFF50, "home"),
    (0xFF51, "left"),
    (0xFF52, "up"),
    (0xFF53, "right"),
    (0xFF54, "down"),
    (0xFF55, "pgup"),
    (0xFF56, "pgdown"),
    (0xFF57, "end"),
    (0xFF8D, "enter"),
    (0xFFFF, "delete"),
];

/// F1's number; the other function keys follow it.
const F1: u16 = 0xFFBE;

/// An accelerator key's name, or none for 0 and keys without one here.
fn key_name(number: u16) -> Option<String> {
    if let Some((_, name)) = KEY_NAMES.iter().find(|(n, _)| *n == number) {
        return Some((*name).to_string());
    }
    match number {
        F1..=0xFFC9 => Some(format!("f{}", number - F1 + 1)),
        0x20 => Some("space".to_string()),
        0x21..=0xFF => char::from_u32(number.into()).map(String::from),
        _ => None,
    }
}

/// The number of an accelerator key, 0 for one that has none.
pub(crate) fn key_number(name: &str) -> u16 {
    let name = name.trim().to_lowercase();
    if let Some((number, _)) = KEY_NAMES.iter().find(|(_, n)| *n == name) {
        return *number;
    }
    let function = name.strip_prefix('f').and_then(|n| n.parse::<u16>().ok());
    let mut chars = name.chars();
    match (function, chars.next(), chars.next()) {
        (Some(n @ 1..=12), ..) => F1 + n - 1,
        _ if name == "space" => 0x20,
        (_, Some(c), None) => u16::try_from(u32::from(c))
            .ok()
            .filter(|n| *n <= 0xFF)
            .unwrap_or(0),
        _ => 0,
    }
}

/// A paragraph's text in order, each piece with the style it sets.
type Pieces = Vec<(String, Style)>;

/// The style names in a font table entry's textStyle: weight in the low
/// half of the low byte and width in the high half (5 is normal, 0 unset),
/// and flags above.
fn font_style(word: u16) -> String {
    let (weight, width) = (word & 15, (word >> 4) & 15);
    let mut on = Vec::new();
    for (yes, name) in [
        (weight > 5, "bold"),
        (word & (1 << 8 | 1 << 9) != 0, "italic"),
        (word & 1 << 12 != 0, "underline"),
        (word & 1 << 13 != 0, "strikeout"),
        (word & 1 << 10 != 0, "box"),
        (word & 1 << 11 != 0, "threeDBox"),
        (word & 1 << 14 != 0, "link"),
        (width != 0 && width < 5, "condensed"),
        (width > 5, "expanded"),
    ] {
        if yes {
            on.push(name);
        }
    }
    on.join(",")
}

/// A paragraph's settings (PAR-6), which follow its text: a length, then
/// flags saying which are set, then the values, in this order (observed in
/// `tests/oxt2/field-paragraphs.oxtstack`): a word for the alignment, list
/// style, grids, and dontWrap together; the borderWidth, a byte; the
/// firstIndent (a listIndent takes its place); the leftIndent, rightIndent,
/// spaceAbove, and spaceBelow; the tabStops, counted; the two colors, blue
/// first; the padding, a byte; and a word of flags for the rest: hidden, the
/// listIndex, the tabAlign. Grids and tabAlign of single lines aren't kept,
/// which a note says.
fn paragraph_settings(bytes: &[u8], cx: &mut Cx) -> Result<Style, XtError> {
    let mut out = Style::new();
    let mut r = Reader::new(bytes);
    if bytes.is_empty() {
        return Ok(out);
    }
    let flags = u32::from(r.u16()?);
    let mut word = 0;
    if [0, 1, 11, 12, 14].iter().any(|b| bit(flags, *b)) {
        word = r.u16()?;
    }
    // PAR-11: a list's style is in four of its bits, its depth in the next.
    if bit(flags, 1) {
        let style = usize::from(word >> 2 & 15);
        if let Some(style) = style
            .checked_sub(1)
            .and_then(|n| styles::LIST_STYLES.get(n))
        {
            out.insert("liststyle".into(), style.to_string());
            out.insert("listdepth".into(), ((word >> 6 & 15) + 1).to_string());
        }
    }
    if bit(flags, 0) {
        let align = ["left", "center", "right", "justify"][usize::from(word & 3)];
        out.insert("textalign".into(), align.into());
    }
    if bit(flags, 14) {
        let on = word & 0x1000 != 0;
        out.insert("dontwrap".into(), on.to_string());
    }
    if bit(flags, 9) {
        out.insert("borderwidth".into(), r.u8()?.to_string());
    }
    if bit(flags, 10) {
        // One place for both, when both are set.
        let at = r.pos;
        out.insert("listindent".into(), (r.u16()? as i16).to_string());
        if bit(flags, 2) {
            r.pos = at;
        }
    }
    for (n, (key, _)) in styles::LINE_ATTRIBUTES[..styles::LINE_LENGTHS]
        .iter()
        .enumerate()
    {
        if bit(flags, n as u32 + 2) {
            out.insert(key.to_string(), (r.u16()? as i16).to_string());
        }
    }
    if bit(flags, 7) {
        let count = r.u16()?;
        let mut stops = Vec::new();
        for _ in 0..count {
            stops.push(r.u16()?.to_string());
        }
        out.insert("tabstops".into(), stops.join(","));
    }
    for (n, key) in [(8, styles::LINE_COLOR), (13, "bordercolor")] {
        if bit(flags, n) {
            let color = r.take(4)?;
            let color = format!("{},{},{}", color[3], color[2], color[1]);
            out.insert(key.into(), color);
        }
    }
    if bit(flags, 15) {
        out.insert("padding".into(), r.u8()?.to_string());
    }
    // Some settings are flagged only by a word that follows the rest.
    let more = if r.pos < bytes.len() {
        u32::from(r.u16()?)
    } else {
        0
    };
    if bit(more, 0) {
        out.insert("hidden".into(), "true".into());
    }
    // STY-22 (observed)
    if bit(more, 1) {
        let data = text(&mut r, cx)?;
        if !data.is_empty() {
            out.insert(styles::LINE_METADATA.into(), data);
        }
    }
    if bit(more, 2) {
        out.insert("listindex".into(), r.u16()?.to_string());
    }
    if bit(flags, 11) || bit(flags, 12) || r.pos < bytes.len() {
        cx.notes
            .push("The hGrid, vGrid, and tabAlign of single lines aren't kept yet".to_string());
    }
    Ok(out)
}

/// One paragraph: its text and style runs (OXT-11), and its settings.
fn read_paragraph(
    r: &mut Reader,
    cx: &mut Cx,
    own_style: bool,
) -> Result<(Pieces, Style), XtError> {
    let tag = r.u8()?;
    // From 7000 the text is UTF-8; below, raw bytes whose runs are 8-bit
    // or UTF-16 by each style run's bit 29 (decoded below).
    let modern = cx.version >= 7000;
    let raw: Vec<u8> = if modern {
        r.string()?.into_bytes()
    } else {
        let n = r.u16()? as usize;
        let bytes = r.take(n)?;
        bytes.strip_suffix(&[0]).unwrap_or(bytes).to_vec()
    };
    let mut settings = Style::new();
    if tag == 26 {
        let n = r.u16or32()? as usize;
        settings = paragraph_settings(r.take(n)?, cx)?;
    }
    // (offset, length, UTF-16, style)
    let mut runs: Vec<(usize, usize, bool, Style)> = Vec::new();
    while matches!(r.peek(), Some(13) | Some(27)) {
        let ext = r.u8()? == 27;
        if ext {
            r.u16or32()?;
        }
        let flags = r.u32()?;
        let mut style = Style::new();
        let color = |r: &mut Reader| -> Result<String, XtError> {
            let (red, green, blue) = (r.u16()?, r.u16()?, r.u16()?);
            // OXT-21: a triplet, as OpenXTalk gives it back.
            Ok(format!("{},{},{}", red >> 8, green >> 8, blue >> 8))
        };
        if bit(flags, 3) {
            let index = r.u16()? as usize;
            // Bits 24 to 26 set: the font, size, or style is the field's.
            if let Some((font, size, word, _)) = cx.fonts.get(index) {
                if !bit(flags, 24) && !font.is_empty() {
                    style.insert("textfont".into(), font.clone());
                }
                if !bit(flags, 25) && *size != 0 {
                    style.insert("textsize".into(), size.to_string());
                }
                let names = font_style(*word);
                if !bit(flags, 26) {
                    if !names.is_empty() {
                        style.insert("textstyle".into(), names);
                    } else if own_style {
                        // STY-13: plain, though its field has a style.
                        style.insert("textstyle".into(), "plain".to_string());
                    }
                }
            }
        }
        // A color, then (bits 18 and 20) its old color-name string, which
        // the document says is read and thrown away; observed to sit right
        // after its color. Before 2700 a name comes only with its color:
        // MetaCard 2.4 sets bit 18 on runs with no color and writes no
        // string (observed in its help stack, 2026-12-09).
        let old = cx.version < 2700;
        if bit(flags, 14) {
            style.insert("forecolor".into(), color(r)?);
        }
        if bit(flags, 18) && !(old && !bit(flags, 14)) {
            text(r, cx)?;
        }
        if bit(flags, 17) {
            style.insert("backcolor".into(), color(r)?);
        }
        if bit(flags, 20) && !(old && !bit(flags, 17)) {
            text(r, cx)?;
        }
        if bit(flags, 16) {
            let shift = r.u16()? as i16;
            if shift != 0 {
                style.insert("textshift".into(), shift.to_string());
            }
        }
        if bit(flags, 21) {
            let link = text(r, cx)?;
            if !link.is_empty() {
                style.insert("linktext".into(), link);
            }
        }
        if bit(flags, 22) && !text(r, cx)?.is_empty() {
            cx.notes
                .push("Pictures inside field text (imageSource) aren't kept yet".to_string());
        }
        if ext && bit(flags, 15) {
            let data = text(r, cx)?;
            if !data.is_empty() {
                style.insert("metadata".into(), data);
            }
        }
        let (offset, length) = if cx.version >= 8100 {
            (r.u32()? as usize, r.u32()? as usize)
        } else {
            (usize::from(r.u16()?), usize::from(r.u16()?))
        };
        runs.push((offset, length, bit(flags, 29), style));
    }
    runs.sort_by_key(|run| run.0);
    // The text as bytes that the runs' offsets count: UTF-16 from 7000 (two
    // bytes a unit), else the stored bytes.
    let units: Vec<u16> = if modern {
        String::from_utf8_lossy(&raw).encode_utf16().collect()
    } else {
        Vec::new()
    };
    let end_of_text = if modern { units.len() * 2 } else { raw.len() };
    let decode = |from: usize, to: usize, wide: bool| -> String {
        if modern {
            String::from_utf16_lossy(&units[from / 2..to / 2])
        } else if wide {
            let pairs: Vec<u16> = raw[from..to]
                .chunks(2)
                .filter(|p| p.len() == 2)
                .map(|p| u16::from_be_bytes([p[0], p[1]]))
                .collect();
            String::from_utf16_lossy(&pairs)
        } else {
            native(&raw[from..to], cx.mac_roman)
        }
    };
    let mut out = Pieces::new();
    let mut at = 0;
    for (offset, length, wide, style) in runs {
        let start = offset.min(end_of_text).max(at);
        let end = (offset + length).min(end_of_text).max(start);
        if start > at {
            out.push((decode(at, start, false), Style::new()));
        }
        out.push((decode(start, end, wide), style));
        at = end;
    }
    if at < end_of_text {
        out.push((decode(at, end_of_text, false), Style::new()));
    }
    Ok((out, settings))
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

    /// The next byte, without moving on.
    pub fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8], XtError> {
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
/// numbers are text that remembers its type, names and strings are text, data stays binary, and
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
        // Booleans and numbers keep how they were made (TYP-3), so `is
        // strictly` answers as OXT does and a widget's state is saved
        // back with its types (OXT-22).
        1 => Value::typed("false", Kind::Boolean),
        2 => Value::typed("true", Kind::Boolean),
        3 => Value::typed((r.u32()? as i32).to_string(), Kind::Integer),
        4 => {
            let b = r.take(8)?;
            let n = f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
            Value::typed(format_number(n), Kind::Real)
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

#[cfg(test)]
mod picture_tests {
    #[test]
    fn run_length_pixels_become_a_valid_png() {
        // 21 white pixels, then 21 pale blue (a real stack's bytes).
        let runs = [0x95, 0, 0xFF, 0xFF, 0xFF, 0x95, 0, 0xE6, 0xED, 0xF7];
        let pixels = super::unrle(&runs, 42).expect("42 pixels");
        assert_eq!(&pixels[..4], &[0xFF, 0xFF, 0xFF, 255]);
        assert_eq!(&pixels[84..88], &[0xE6, 0xED, 0xF7, 255]);
        let png = super::png(1, 42, &pixels);
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        if let Some(path) = std::env::var_os("XT_PNG_OUT") {
            std::fs::write(path, &png).unwrap();
        }
        assert!(
            super::unrle(&runs, 43).is_none(),
            "a count that doesn't match is refused"
        );
    }

    #[test]
    fn palette_pictures_become_pixels() {
        // OXT-12. Two colors: a plane each, one bit a pixel, rows of 4
        // bytes; the last pixel is in neither plane.
        let palette = [[255, 0, 0], [0, 0, 255]];
        let planes: [&[u8]; 2] = [&[1, 0b1000_0000, 131, 0], &[1, 0b0100_0000, 131, 0]];
        let pixels = super::palette_pixels(&planes, &palette, 3, 1).expect("pixels");
        assert_eq!(pixels, [255, 0, 0, 255, 0, 0, 255, 255, 0, 0, 0, 0]);
        // Ten colors: one run of palette numbers, 4 bits a pixel.
        let mut palette = [[0; 3]; 10];
        palette[9] = [1, 2, 3];
        let pixels = super::palette_pixels(&[&[1, 0x90, 131, 0]], &palette, 2, 1).expect("pixels");
        assert_eq!(pixels, [1, 2, 3, 255, 0, 0, 0, 255]);
        // Runs that don't fill the picture are refused.
        assert!(super::palette_pixels(&[&[1, 0x90]], &palette, 2, 1).is_none());
    }
}

#[cfg(test)]
mod scrollbar_tests {
    use super::*;

    /// A form is live only when its template's stack is in the file (DGR-1),
    /// whether its rows are all as high or not (DGR-16); any other grid is
    /// left for GRD-1.
    #[test]
    fn a_data_grid_form_becomes_the_data_grid_part() {
        let node = |kind: &str, name: &str, children: Vec<PartNode>| PartNode {
            kind: kind.to_string(),
            props: vec![("name".to_string(), Value::from(name))],
            children,
            ..PartNode::default()
        };
        let kind_of = |home: &str, style: &str, fixed: &str| {
            let mut props = Array::new();
            if style == "table" {
                props.set("columns", Value::from("Name\nAge"));
            }
            props.set("control type", Value::from("Data Grid"));
            props.set("style", Value::from(style));
            props.set("fixed row height", Value::from(fixed));
            let template = format!("group id 5 of card id 2 of stack \"{home}\"");
            props.set("row template", Value::from(template));
            let list = node("group", "dgList", Vec::new());
            let mut grid = node("group", "G", vec![node("group", "dgListMask", vec![list])]);
            let dg_props = ("dgprops".to_string(), Value::from(props));
            grid.props.push(dg_props);
            let card = node("card", "", vec![grid]);
            let templates = node("stack", "Data Grid Templates 1", Vec::new());
            let mut stack = node("stack", "Main", vec![card, templates]);
            let mut notes = Vec::new();
            live_grids(&mut stack, &mut notes);
            let grid = &stack.children[0].children[0];
            let kind = grid.props.iter().find(|(k, _)| k == PART_KIND);
            (kind.map(|(_, v)| v.text().to_string()), notes.len())
        };
        let live = (Some("dataGrid".to_string()), 1);
        assert_eq!(kind_of("Data Grid Templates 1", "form", "true"), live);
        // DGR-24: a note names the stack its template is in.
        assert_eq!(kind_of("Elsewhere", "form", "true"), (None, 1));
        // A table needs no template, nor columns: a script may give it some.
        assert_eq!(kind_of("Elsewhere", "table", "true"), live);
        assert_eq!(kind_of("Elsewhere", "Table", "true"), live);
        assert_eq!(kind_of("Data Grid Templates 1", "", "true"), (None, 0));
        assert_eq!(kind_of("Data Grid Templates 1", "form", "false"), live);
    }

    #[test]
    fn a_data_grid_becomes_a_table_field_with_its_data() {
        // GRD-1: as OXT-Beyond 0.2.7 stores a table grid (2026-12-10).
        let arr = |pairs: &[(&str, Value)]| {
            let mut a = Array::new();
            for (k, v) in pairs {
                a.set(k, v.clone());
            }
            Value::from(a)
        };
        let t = |s: &str| Value::from(s);
        let column = |label: &str, width: &str, align: &str, visible: &str| {
            arr(&[
                ("label", t(label)),
                ("width", t(width)),
                ("alignment", t(align)),
                ("visible", t(visible)),
            ])
        };
        let props = arr(&[
            ("control type", t("Data Grid")),
            ("columns", t("Name\nAge\nSecret\nCity")),
            ("row height", t("21")),
            ("show vscrollbar", t("true")),
            (
                "column properties",
                arr(&[
                    ("Name", column("", "90", "left", "true")),
                    ("Age", column("", "50", "right", "true")),
                    ("Secret", column("", "50", "left", "false")),
                    ("City", column("Home city", "", "left", "true")),
                ]),
            ),
        ]);
        let row = |name: &str, age: &str, city: &str| {
            arr(&[("Name", t(name)), ("Age", t(age)), ("City", t(city))])
        };
        let cache = arr(&[
            ("sequencing", t("2,1")),
            (
                "data",
                arr(&[
                    ("1", row("Ann", "34", "Oslo\tNorth")),
                    ("2", row("Bob", "27", "Lima\nPeru")),
                    ("10", row("Cy", "5", "")),
                ]),
            ),
        ]);
        let part = PartNode {
            kind: "graphic".to_string(),
            id: 4,
            ..PartNode::default()
        };
        let mut group = PartNode {
            kind: "group".to_string(),
            id: 3,
            props: vec![
                ("dgprops".to_string(), props),
                ("dgcache".to_string(), cache),
                ("rect".to_string(), t("0,0,200,100")),
            ],
            children: vec![part],
            ..PartNode::default()
        };
        let plain = group.clone();
        let mut card = PartNode {
            kind: "card".to_string(),
            id: 2,
            children: vec![
                group.clone(),
                PartNode {
                    kind: "group".to_string(),
                    id: 5,
                    ..PartNode::default()
                },
            ],
            ..PartNode::default()
        };
        let mut stack = PartNode {
            kind: "stack".to_string(),
            id: 1,
            children: vec![card.clone()],
            ..PartNode::default()
        };
        let mut notes = Vec::new();
        data_grids(&mut stack, &mut notes);
        card = stack.children[0].clone();
        group = card.children[0].clone();
        let prop = |n: &PartNode, name: &str| {
            n.props
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.text().to_string())
        };
        // The grid's own parts are hidden; the field is on top, new id.
        assert_eq!(
            prop(&group.children[0], "visible").as_deref(),
            Some("false")
        );
        let field = &group.children[1];
        assert_eq!((field.kind.as_str(), field.id), ("field", 6));
        assert_eq!(prop(field, "name").as_deref(), Some("Data Grid Table"));
        // Rows in the sequencing order, then the rest; hidden columns left
        // out; a cell's tab a space, its return a soft return.
        assert_eq!(
            prop(field, "text").as_deref(),
            Some("Bob\t27\tLima\u{0B}Peru\nAnn\t34\tOslo North\nCy\t5\t")
        );
        assert_eq!(
            prop(field, "colnames").as_deref(),
            Some("Name\nAge\nHome city")
        );
        assert_eq!(prop(field, "tabstops").as_deref(), Some("90,140,240"));
        assert_eq!(prop(field, "tabalign").as_deref(), Some("left,right,left"));
        assert_eq!(prop(field, "textheight").as_deref(), Some("21"));
        assert_eq!(prop(field, "rect").as_deref(), Some("0,0,200,100"));
        assert_eq!(prop(field, "vscrollbar").as_deref(), Some("true"));
        assert_eq!(prop(field, "hscrollbar"), None);
        assert_eq!(prop(field, "locktext").as_deref(), Some("true"));
        // A group that isn't a grid is left alone; a note says what happened.
        assert!(card.children[1].children.is_empty());
        assert!(
            notes[0].starts_with("1 data grid(s) became a table field"),
            "{notes:?}"
        );
        // A form grid, with no columns, gets a column a key.
        let mut form = plain;
        if let Some((_, Value::Array(p))) = form.props.iter_mut().find(|(k, _)| k == "dgprops") {
            let mut p2 = (**p).clone();
            p2.set("columns", t(""));
            p2.remove("column properties");
            *p = std::rc::Rc::new(p2);
        }
        let mut forms = 0;
        let table = grid_table(&form, &mut forms).expect("a form grid is a grid");
        assert_eq!(forms, 1);
        assert_eq!(prop(&table, "colnames").as_deref(), Some("Age\nCity\nName"));
    }

    #[test]
    fn a_field_s_own_scrollbars_become_its_properties() {
        // SCL-1: after their field, and on no card.
        let node = |kind: &str, id: i64, rect: &str| {
            let mut n = PartNode {
                kind: kind.to_string(),
                id,
                ..PartNode::default()
            };
            set(&mut n, "rect", rect);
            (n, false)
        };
        let mut controls = vec![
            node("field", 1, "0,0,100,100"),
            node("scrollbar", 2, "84,0,100,100"),
            node("scrollbar", 3, "0,84,100,100"),
            node("field", 4, "0,0,50,50"),
            node("scrollbar", 5, "60,0,80,50"),
        ];
        let cards = [(PartNode::default(), vec![1, 4, 5])];
        own_scrollbars(&cards, &mut controls);
        let left: Vec<i64> = controls.iter().map(|(n, _)| n.id).collect();
        assert_eq!(left, [1, 4, 5]);
        let on = |i: usize, name: &str| controls[i].0.props.iter().any(|(k, _)| k == name);
        assert!(on(0, "vscrollbar") && on(0, "hscrollbar") && !on(1, "vscrollbar"));
    }
}

#[cfg(test)]
mod style_run_tests {
    use super::*;

    fn cx(version: u32) -> Cx {
        Cx {
            version,
            mac_roman: true,
            notes: Vec::new(),
            fonts: vec![("Helvetica".to_string(), 12, 0, false)],
            own: Vec::new(),
            stopped_early: false,
        }
    }

    // "merge" with one run of flags 0x0004_0008 (bit 3, a font, and bit
    // 18), as MetaCard 2.4's help stack writes it: then the font index,
    // offset and length, and no color name; then the next paragraph.
    const MERGE: [u8; 23] = [
        12, 0, 6, b'm', b'e', b'r', b'g', b'e', 0, // the text
        13, 0, 4, 0, 8, 0, 0, 0, 0, 0, 5, // a run: flags, font 0, 0, 5
        12, 0, 1, // the next paragraph starts
    ];

    #[test]
    fn an_old_run_names_a_color_only_with_its_color() {
        let mut c = cx(2400);
        let mut r = Reader::new(&MERGE);
        let (pieces, _) = read_paragraph(&mut r, &mut c, false).unwrap();
        let text: String = pieces.iter().map(|p| p.0.as_str()).collect();
        assert_eq!(text, "merge");
        assert_eq!(r.peek(), Some(12), "the next paragraph follows");
    }

    #[test]
    fn a_newer_run_s_bit_18_still_has_its_name() {
        // From 2700 bit 18 is read as the document says: a string.
        let mut bytes = MERGE[..20].to_vec();
        bytes.splice(16..16, [0, 1, 0]); // after the font: an empty name, length 1 with its NUL
        bytes.extend([12, 0, 1]);
        let mut c = cx(2700);
        let mut r = Reader::new(&bytes);
        read_paragraph(&mut r, &mut c, false).unwrap();
        assert_eq!(r.peek(), Some(12));
    }

    #[test]
    fn text_with_a_wide_character_early_is_not_a_script_only_stack() {
        // The eighth byte falls inside `≠`: no stop, just "no".
        assert!(!is_script_only("put 1 ≠ 2".as_bytes()));
        assert!(!is_script_only("é".as_bytes()));
        assert!(is_script_only(b"script \"Lib\"\non x\nend x"));
    }
}
