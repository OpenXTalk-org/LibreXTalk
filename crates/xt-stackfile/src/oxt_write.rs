//! Objects as OpenXTalk and LiveCode put them on the clipboard (CPY-11),
//! the other way round from [`crate::oxt::read_objects`]. The layout and
//! the meaning of each flag were worked out from objects copied in
//! OXT-Beyond, one property changed at a time (`docs/design/oxt-import.md`
//! 3i and 3j).
//!
//! OXT writes each object three times, for engines of different ages, but
//! reads a block that holds only the newest form, and writes one itself for
//! a widget. So this writes that one, format 8100, whose text is Unicode.

use crate::oxt_play;
use std::collections::{BTreeMap, BTreeSet};
use xt_core::pictures::system_icon;
use xt_core::styles::{Runs, Style};
use xt_core::{color, styles, Array, PartNode, Value, XtError};

/// The first line of a block: the newest format there is.
const HEADER: &[u8] = b"REVO8100";
/// The font of text that has none of its own, as OXT names it.
const NO_FONT: &str = "(Text)";

/// The colors, in the order of their flag bits.
const COLORS: [&str; 8] = [
    "forecolor",
    "backcolor",
    "hilitecolor",
    "bordercolor",
    "topcolor",
    "bottomcolor",
    "shadowcolor",
    "focuscolor",
];

/// The objects as one clipboard's data. An object OpenXTalk has no kind for
/// is left out; none at all gives empty data.
pub fn write_objects(objects: &[PartNode]) -> Result<Vec<u8>, XtError> {
    let mut out = Vec::new();
    for object in objects {
        let mut w = Writer::default();
        let mut body = Bytes::default();
        if object.kind == "card" {
            w.card(&mut body, object)?;
        } else if !w.control(&mut body, object)? {
            continue;
        }
        body.u8(0);
        let mut block = Bytes::default();
        block.u8(1); // The character set, for text that isn't Unicode.
        block.u16(w.fonts.len());
        for (font, size, style) in &w.fonts {
            block.u16(*size as usize);
            block.u16(*style as usize);
            block.string(&format!("{font},unicode"));
        }
        block.0.extend(body.0);
        out.extend(HEADER);
        out.extend((block.0.len() as u32).to_be_bytes());
        out.extend(block.0);
    }
    Ok(out)
}

/// OXT-20: a whole stack file in format `version` (7000 or 8100), with its
/// substacks, and notes saying what OpenXTalk has no place for.
pub fn write_stack(stack: &PartNode, version: u32) -> Result<(Vec<u8>, Vec<String>), XtError> {
    let mut out = Bytes::default();
    out.0.extend(format!("REVO{version:04}").as_bytes());
    // The character set, then (as OXT-Beyond writes them) a byte that says
    // one legacy string follows, and that string, empty.
    out.u8(1);
    out.u8(2);
    out.u16(0);
    let mut notes = Vec::new();
    let renumbered = images_from_one(stack, &mut notes);
    let stack = renumbered.as_ref().unwrap_or(stack);
    write_one_stack(&mut out, stack, version, &mut notes)?;
    for sub in stack.children.iter().filter(|c| c.kind == "stack") {
        write_one_stack(&mut out, sub, version, &mut notes)?;
    }
    out.u8(0); // The end.
    notes.dedup();
    Ok((out.0, notes))
}

/// OXT-38: OpenXTalk's ids are from 1, and a HyperCard stack's icon can be
/// numbered below 0 (IMG-25). The stack with such images numbered without the
/// sign (maintainer, 2027-01-01), so -3970 is 3970, and its buttons' icons
/// with them; `None` if nothing changes. Where that number is an object's or
/// a button's icon already, or is one OpenXTalk keeps for its own pictures (1
/// to 1000), the image gets a number after all others.
///
/// Icons of a HyperCard stack with the numbers of OpenXTalk's cursors,
/// brushes, and patterns get 1000 more, so 128 is 1128: it looks for those
/// in the stack first, and would show the icon (observed, OXT-Beyond 9.7.1).
/// Its own icons' numbers, 301 to 1000, do no harm. A button's alert that
/// the stack doesn't hold is OpenXTalk's own picture of it (HCI-4).
fn images_from_one(stack: &PartNode, notes: &mut Vec<String>) -> Option<PartNode> {
    #[derive(Default)]
    struct Numbers {
        moving: BTreeSet<i64>,
        taken: BTreeSet<i64>,
        icons: BTreeSet<i64>,
    }
    fn look(node: &PartNode, hypercards: bool, out: &mut Numbers) {
        let kept = matches!(node.id, 1..=135 | 236..=300);
        if node.kind == "image" && (node.id < 1 || hypercards && kept) {
            out.moving.insert(node.id);
        } else {
            out.taken.insert(node.id);
        }
        if node.kind == "button" {
            for (name, value) in &node.props {
                if xt_core::ICONS.contains(&name.as_str()) {
                    out.icons.extend(value.text().trim().parse::<i64>());
                }
            }
        }
        for child in &node.children {
            look(child, hypercards, out);
        }
    }
    fn renumber(node: &mut PartNode, to: &impl Fn(i64) -> Option<i64>) {
        if node.kind == "image" {
            node.id = to(node.id).unwrap_or(node.id);
        }
        if node.kind == "button" {
            for (name, value) in &mut node.props {
                let icon = xt_core::ICONS.contains(&name.as_str());
                let number = value.text().trim().parse().ok().filter(|_| icon);
                if let Some(new) = number.and_then(to) {
                    *value = Value::from(new.to_string());
                }
            }
        }
        for child in &mut node.children {
            renumber(child, to);
        }
    }
    let hypercards = (stack.props.iter()).any(|(k, v)| k == "hcaddressing" && v.text() == "true");
    let mut all = Numbers::default();
    look(stack, hypercards, &mut all);
    let (moving, mut taken) = (all.moving, all.taken);
    let mut new: BTreeMap<i64, i64> = BTreeMap::new();
    if hypercards {
        let missing = all.icons.iter().filter(|n| !moving.contains(n));
        new.extend(missing.filter_map(|&n| Some((n, system_icon(n)?))));
    }
    if !new.is_empty() {
        notes.push(format!("The Mac system's alert icons are OpenXTalk's own pictures of them, and a script that names the old numbers needs the new ones: {}", pairs(&new)));
    }
    if !moving.is_empty() {
        taken.extend(all.icons);
        let wanted = |old: i64| if old < 0 { -old } else { old + 1000 };
        let largest = moving
            .iter()
            .map(|n| wanted(*n))
            .chain(taken.iter().copied());
        let mut next = largest.max().unwrap_or(0).max(1000);
        let mut moved = BTreeMap::new();
        for old in moving {
            let mut id = wanted(old);
            if id <= 1000 || taken.contains(&id) {
                next += 1;
                id = next;
            }
            taken.insert(id);
            moved.insert(old, id);
        }
        notes.push(format!(
            "OpenXTalk has no image ids below 0, and keeps some for its cursors, brushes, and patterns, so these images have new ones, and a script that names the old ones needs them: {}",
            pairs(&moved)
        ));
        new.extend(moved);
    }
    if new.is_empty() {
        return None;
    }
    let mut stack = stack.clone();
    renumber(&mut stack, &|old| new.get(&old).copied());
    Some(stack)
}

/// "-3970 is 3970, 128 is 1128", for a note.
fn pairs(new: &BTreeMap<i64, i64>) -> String {
    let each = new.iter().map(|(old, id)| format!("{old} is {id}"));
    each.collect::<Vec<_>>().join(", ")
}

/// One stack record, its cards, and then every control it has.
fn write_one_stack(
    out: &mut Bytes,
    stack: &PartNode,
    version: u32,
    notes: &mut Vec<String>,
) -> Result<(), XtError> {
    let mut file = File {
        version,
        ..File::default()
    };
    let cards: Vec<&PartNode> = stack.children.iter().filter(|c| c.kind == "card").collect();
    for card in &cards {
        for (id, key, value) in &card.own {
            let card_id = u32::try_from(card.id).unwrap_or(0);
            file.own
                .entry(*id)
                .or_default()
                .push((card_id, key.clone(), value.clone()));
        }
    }
    let mut w = Writer {
        file: Some(file),
        ..Writer::default()
    };
    // The cards and controls first, into their own bytes: the font table,
    // which comes before them, is made as they are written.
    let mut cards_out = Bytes::default();
    for card in &cards {
        w.card(&mut cards_out, card)?;
    }
    let mut controls = Bytes::default();
    let set_card = |w: &mut Writer, id: i64| {
        if let Some(f) = w.file.as_mut() {
            f.card = u32::try_from(id).unwrap_or(0);
        }
    };
    for bg in stack.children.iter().filter(|c| c.kind == "background") {
        set_card(&mut w, 0);
        let showing = cards
            .iter()
            .rev()
            .filter(|c| {
                c.background == Some(bg.id)
                    || c.children
                        .iter()
                        .any(|p| p.kind == xt_core::PLACED && p.id == bg.id)
            })
            .map(|c| u32::try_from(c.id).unwrap_or(0))
            .collect();
        if let Some(f) = w.file.as_mut() {
            f.showing = showing;
        }
        w.control(&mut controls, bg)?;
    }
    for card in &cards {
        set_card(&mut w, card.id);
        for child in card.children.iter().filter(|c| c.kind != xt_core::PLACED) {
            if !w.control(&mut controls, child)? {
                notes.push(format!(
                    "OpenXTalk has no kind for {} \"{}\", so it wasn't saved",
                    child.part.as_deref().unwrap_or(&child.kind),
                    Props::of(child).text("name")
                ));
            }
        }
    }
    // OXT-24: the stack's clips, after its controls, as OXT-Beyond saves them.
    let mut clips = Bytes::default();
    for other in &stack.children {
        match other.kind.to_lowercase().as_str() {
            "card" | "background" | "stack" => {}
            "audioclip" | "videoclip" => {
                // MED-5: a linked clip has nothing OXT's record can hold.
                let mut props = Props::of(other);
                let link = props.text("filename");
                let empty = props.take("text").is_none_or(|v| v.bytes().is_empty());
                if empty && !link.is_empty() {
                    notes.push(format!(
                        "The clip \"{}\" is linked to \"{link}\", which OpenXTalk's format has no place for; it wasn't saved",
                        props.text("name")
                    ));
                    continue;
                }
                if let Err(why) = w.clip(&mut clips, other) {
                    notes.push(format!(
                        "The {} \"{}\" wasn't saved in OpenXTalk's format: {why}",
                        if other.kind.eq_ignore_ascii_case("audioclip") {
                            "audioClip"
                        } else {
                            "videoClip"
                        },
                        Props::of(other).text("name")
                    ));
                }
            }
            kind => notes.push(format!(
                "A stack's {kind} wasn't saved in OpenXTalk's format"
            )),
        }
    }
    // OXT-25: format 7.0 has no place for a behavior that has been seen,
    // so leaving them out is said.
    let with_behavior = count_behaviors(stack);
    if with_behavior > 0 {
        notes.push(format!(
            "Behaviors aren't saved in OpenXTalk's format yet: {with_behavior} object{} will need theirs set again",
            if with_behavior == 1 { "" } else { "s" }
        ));
    }
    // OXT-27: an audioClip keeps plain samples only (OXT-24), so a sound's
    // base note and loops (MED-3, a WAV file's `smpl` chunk) are left out.
    let tuned = count_tuned_sounds(stack);
    if tuned > 0 {
        notes.push(format!(
            "OpenXTalk's format has no place for a sound's base note and loops: {tuned} audioClip{} lost theirs",
            if tuned == 1 { "" } else { "s" }
        ));
    }
    // The stack's own record.
    let props = &mut Props::of(stack);
    // Only libreXTalk's: what the reader made of the file it came from.
    for name in ["compatibleversion", "version"] {
        props.take(name);
    }
    let k = kind(3, 0x0120_0840, 0x3B, (400.0, 300.0));
    let mut f = k.flags;
    let title = props.text("label");
    let menubar = props.text("menubar");
    let resizable = props.is("resizable", true);
    on(&mut f, 25, !title.is_empty());
    on(&mut f, 17, !menubar.is_empty());
    let stack_files = props.text("stackfiles");
    on(&mut f, 31, !stack_files.is_empty()); // STF-1
    on(&mut f, 24, resizable);
    on(&mut f, 22, props.is("hcaddressing", false));
    on(&mut f, 29, props.is("destroystack", false));
    let mut head = Bytes::default();
    w.common(&mut head, &k, stack, props, f);
    head.u16(0); // Two legacy strings, empty.
    head.u16(0);
    head.u32(0); // The icon's id.
    if !title.is_empty() {
        head.string(&title);
    }
    head.u16(0x021F); // The window's decorations, as a new stack has them.
    if resizable {
        // Its least and greatest width and height.
        for (name, default) in [
            ("minwidth", 32),
            ("minheight", 32),
            ("maxwidth", 65535),
            ("maxheight", 65535),
        ] {
            head.u16(props.whole(name, default));
        }
    }
    head.string(""); // Externals: libreXTalk loads extensions its own way.
    head.u16(w.fonts.len());
    for (font, size, style) in &w.fonts {
        head.u16(*size as usize);
        head.u16(*style as usize);
        head.string(&format!("{font},unicode"));
    }
    if !stack_files.is_empty() {
        head.string(&stack_files);
    }
    if !menubar.is_empty() {
        head.string(&menubar);
    }
    w.custom(&mut head, stack, props);
    out.0.extend(head.0);
    out.0.extend(cards_out.0);
    out.0.extend(controls.0);
    out.0.extend(clips.0);
    if let Some(f) = w.file.take() {
        notes.extend(f.notes);
    }
    notes.extend(w.music.notes());
    Ok(())
}

/// Big-endian numbers and the format's strings.
#[derive(Default)]
struct Bytes(Vec<u8>);

impl Bytes {
    fn u8(&mut self, n: u8) {
        self.0.push(n);
    }

    /// Sizes and places: kept within what two bytes hold.
    fn u16(&mut self, n: usize) {
        let n = u16::try_from(n).unwrap_or(u16::MAX);
        self.0.extend(n.to_be_bytes());
    }

    fn i16(&mut self, n: f64) {
        let n = n.round().clamp(f64::from(i16::MIN), f64::from(i16::MAX));
        self.0.extend((n as i16).to_be_bytes());
    }

    fn u32(&mut self, n: u32) {
        self.0.extend(n.to_be_bytes());
    }

    /// A byte count, in four bytes once two with a flag bit can't hold it,
    /// then UTF-8.
    /// A count in two bytes, or four for a large one.
    fn u16or32(&mut self, n: usize) {
        if n < 0x8000 {
            self.u16(n);
        } else {
            self.u16(0x8000 | (n & 0x7FFF));
            self.u16(n >> 15);
        }
    }

    fn string(&mut self, text: &str) {
        self.u16or32(text.len());
        self.0.extend(text.as_bytes());
    }

    /// Bytes with their count before them.
    fn data(&mut self, data: &[u8]) {
        self.u32(data.len() as u32);
        self.0.extend(data);
    }

    /// A value of a custom property or a widget (OXT-3).
    fn value(&mut self, value: &Value) {
        if let Some(array) = value.as_array() {
            if array.is_empty() {
                return self.u8(11);
            }
            self.u8(13);
            self.u32(array.len() as u32);
            for (key, value) in array.iter() {
                self.string(key);
                self.value(value);
            }
        } else if value.is_data() {
            self.u8(10);
            self.data(&value.bytes());
        } else if let Some(n) = real(value.text()) {
            // A number in its own form, as OXT keeps one (the real, code 4,
            // little-endian): it reads back as the same text (OXT-20).
            self.u8(4);
            self.0.extend(n.to_le_bytes());
        } else {
            self.u8(8);
            self.string(value.text());
        }
    }
}

impl Bytes {
    /// A value of a widget's state (OXT-22). A widget's `OnLoad` takes each
    /// as the type it saved (the piano's octaves are strings, its border
    /// width a number), and a value of the wrong type stops it there. So
    /// text stays a string, even `4`; only a value made as a number or a
    /// boolean (TYP-3), as an OXT stack's are read, is written as one.
    fn state_value(&mut self, value: &Value) {
        use xt_core::ValueKind as Kind;
        if let Some(array) = value.as_array() {
            if array.is_empty() {
                return self.u8(11);
            }
            self.u8(13);
            self.u32(array.len() as u32);
            for (key, value) in array.iter() {
                self.string(key);
                self.state_value(value);
            }
            return;
        }
        let text = value.text().trim();
        match (value.kind(), text.parse::<f64>()) {
            (Some(Kind::Boolean), _) if text.eq_ignore_ascii_case("true") => self.u8(2),
            (Some(Kind::Boolean), _) if text.eq_ignore_ascii_case("false") => self.u8(1),
            (Some(Kind::Integer), Ok(n)) if n.fract() == 0.0 && n.abs() <= f64::from(i32::MAX) => {
                self.u8(3);
                self.u32(n as i32 as u32);
            }
            (Some(Kind::Integer | Kind::Real), Ok(n)) if n.is_finite() => {
                self.u8(4);
                self.0.extend(n.to_le_bytes());
            }
            _ if value.is_data() => self.value(value),
            _ => {
                self.u8(8);
                self.string(value.text());
            }
        }
    }
}

/// An object's properties, each taken out as it is written, so what is left
/// is what OXT has no place for.
struct Props(Vec<(String, Value)>);

impl Props {
    /// The script's own custom properties come apart from the rest, in an
    /// array without a name (`Host::write_objects`). Some that OXT has and
    /// libreXTalk only keeps, such as showBorder, are among them.
    fn of(node: &PartNode) -> Props {
        let mut all = node.props.clone();
        if let Some(i) = all.iter().position(|(k, _)| k.is_empty()) {
            let (_, custom) = all.remove(i);
            if let Some(array) = custom.as_array() {
                all.extend(array.iter().map(|(k, v)| (k.to_string(), v.clone())));
            }
        }
        Props(all)
    }

    fn take(&mut self, name: &str) -> Option<Value> {
        let i = self.0.iter().position(|(k, _)| k == name)?;
        Some(self.0.remove(i).1)
    }

    fn text(&mut self, name: &str) -> String {
        self.take(name)
            .map(|v| v.text().to_string())
            .unwrap_or_default()
    }

    fn is(&mut self, name: &str, default: bool) -> bool {
        match self.text(name).to_ascii_lowercase().as_str() {
            "true" => true,
            "false" => false,
            _ => default,
        }
    }

    fn number(&mut self, name: &str, default: f64) -> f64 {
        self.text(name).trim().parse().unwrap_or(default)
    }

    /// A number a field or button writes as two bytes, when it has its own.
    /// An icon's image id, which can be below 0 (OXT-38).
    fn icon_id(&mut self, name: &str) -> u32 {
        self.text(name).trim().parse::<i32>().unwrap_or(0) as u32
    }

    fn whole(&mut self, name: &str, default: usize) -> usize {
        self.text(name).trim().parse().unwrap_or(default)
    }
}

fn on(flags: &mut u32, bit: u32, yes: bool) {
    if yes {
        *flags |= 1 << bit;
    } else {
        *flags &= !(1 << bit);
    }
}

/// What each kind starts from: its record, the flags of a new one, its last
/// byte (which OXT works out again), and libreXTalk's default rect.
struct Kind {
    record: u8,
    flags: u32,
    last: u8,
    rect: [f64; 4],
}

const fn kind(record: u8, flags: u32, last: u8, size: (f64, f64)) -> Kind {
    Kind {
        record,
        flags,
        last,
        rect: [0.0, 0.0, size.0, size.1],
    }
}

#[derive(Default)]
struct Writer {
    /// The font table: name, size, and style word.
    fonts: Vec<(String, u16, u16)>,
    /// OXT-20: writing a stack file, not the clipboard.
    file: Option<File>,
    /// Lines of music said OpenXTalk's way (OXT-35).
    music: oxt_play::Changed,
}

/// OXT-20: what writing a whole stack file needs beyond the clipboard's.
#[derive(Default)]
struct File {
    /// 7000 or 8100: the format's number. 8100's text runs count in four
    /// bytes, 7000's in two.
    version: u32,
    /// The card the control being written is on; 0 for a background's.
    card: u32,
    /// What each card keeps for a background's fields and buttons
    /// (OBJ-32): by the control's id, (the card's id, `text`, `htmltext`,
    /// or `hilite`, the value).
    own: std::collections::HashMap<i64, Vec<(u32, String, Value)>>,
    /// What OXT has no place for, for the save's notes.
    notes: Vec<String>,
    /// The cards that show the background being written, last first, as
    /// OXT-Beyond lists their texts.
    showing: Vec<u32>,
}

impl Writer {
    fn font(&mut self, font: &str, size: u16, style: u16) -> usize {
        let font = if font.is_empty() { NO_FONT } else { font };
        let entry = (font.to_string(), size, style);
        if let Some(i) = self.fonts.iter().position(|f| *f == entry) {
            return i;
        }
        self.fonts.push(entry);
        self.fonts.len() - 1
    }

    /// What every object starts with. `flags` has the kind's own in it.
    fn common(
        &mut self,
        out: &mut Bytes,
        k: &Kind,
        node: &PartNode,
        props: &mut Props,
        mut flags: u32,
    ) {
        on(&mut flags, 11, props.is("visible", true));
        on(&mut flags, 12, !props.is("enabled", true));
        on(&mut flags, 27, props.is("locklocation", false));
        if matches!(k.record, 8 | 10 | 15 | 23) {
            on(&mut flags, 13, props.is("traversalon", true));
        }
        // The font's parts this object sets itself, as OXT marks them.
        let (font, size) = (props.text("textfont"), props.whole("textsize", 0));
        let (style, height) = (props.text("textstyle"), props.whole("textheight", 0));
        let mut own = 0u8;
        own |= u8::from(!font.is_empty());
        own |= u8::from(!style.is_empty()) << 1;
        own |= u8::from(size != 0) << 2;
        let has_font = own != 0 || height != 0;
        on(&mut flags, 3, has_font);
        on(&mut flags, 4, !node.script.is_empty());
        out.u8(k.record);
        // Pasting gives an object an id; a file keeps each one's (OXT-20).
        out.u32(match self.file {
            Some(_) => u32::try_from(node.id).unwrap_or(0),
            None => 0,
        });
        out.string(&props.text("name"));
        out.u32(flags);
        if has_font {
            let size = if size == 0 { 12 } else { size as u16 };
            out.u16(self.font(&font, size, style_word(&style)));
            out.u16(height);
        }
        if !node.script.is_empty() {
            out.string(&oxt_play::for_oxt(&node.script, &mut self.music));
        }
        let colors: Vec<(usize, color::Color, String)> = COLORS
            .iter()
            .enumerate()
            .filter_map(|(bit, name)| {
                let text = props.text(name);
                // A color OXT couldn't read either is left out.
                Some((bit, color::parse(&text).ok()??, text))
            })
            .collect();
        // PAT-4
        let patterns: Vec<(usize, u32)> = xt_core::PATTERN_PROPS
            .iter()
            .enumerate()
            .filter_map(|(bit, name)| Some((bit, props.text(name).parse().ok()?)))
            .collect();
        let color_bits: usize = colors.iter().map(|(bit, _, _)| 1 << bit).sum();
        let pattern_bits: usize = patterns.iter().map(|(bit, _)| 0x100 << bit).sum();
        out.u16(color_bits | pattern_bits);
        out.u16(colors.len());
        for (_, c, text) in &colors {
            rgb(out, *c);
            // A name is kept beside its color.
            let named = text.chars().all(|c| c.is_alphanumeric() || c == ' ');
            out.string(if named && color::named(text).is_some() {
                text
            } else {
                ""
            });
        }
        let tip = props.text("tooltip");
        let blend = props.number("blendlevel", 0.0).clamp(0.0, 100.0) as u8;
        // A clip's word is 0 (OXT-24, observed); everything else has bit 15.
        let mut more = if matches!(k.record, 20 | 21) {
            0
        } else {
            0x8000
        };
        on(&mut more, 12, !tip.is_empty());
        // PRT-19, as OXT-Beyond saves them (observed 2026-12-20).
        let ink = xt_core::inks::number(&props.text("ink")).filter(|n| *n != 3);
        on(&mut more, 10, ink.is_some());
        on(&mut more, 5, blend != 0);
        on(&mut more, 9, props.is("cantselect", false));
        on(&mut more, 6, !props.is("showfocusborder", true));
        // OXT-23: the borderWidth, a byte after the rect, unless it is 2. A
        // stack and a card have none.
        let border = match k.record {
            2..=4 => None,
            _ => Some(props.number("borderwidth", 2.0).round().clamp(0.0, 255.0) as u8),
        }
        .filter(|w| *w != 2);
        on(&mut more, 14, border.is_some());
        // A graphic's miterLimit, unless it is the usual (GRC-31).
        let miter = match k.record {
            18 => props.number("miterlimit", 10.0),
            _ => 10.0,
        };
        // A stack always has the block (observed in OXT-Beyond's files).
        let clips = k.record == 5 && props.is("clipstorect", false); // OXT-32
                                                                     // PRT-20
        let layer = match props.text("layermode").to_lowercase().as_str() {
            "dynamic" => 1u8,
            "scrolling" => 2,
            "container" => 3,
            _ => 0,
        };
        let has_block = clips || layer != 0 || has_font || miter != 10.0 || k.record == 3;
        on(&mut more, 4, has_block);
        out.u16(more as usize | patterns.len());
        for (_, id) in &patterns {
            out.u32(if *id <= 164 { id + 136 } else { *id });
        }
        if k.record == 4 {
            // A card has no rect: a place, and a size it doesn't use.
            // (A stack's is its window's, as any other object's below.)
            for n in [0.0, 0.0, 256.0, 256.0] {
                out.i16(n);
            }
        } else {
            let [l, t, r, b] = numbers(&props.text("rect")).unwrap_or(k.rect);
            out.i16(l);
            out.i16(t);
            out.u16((r - l).max(0.0).round() as usize);
            out.u16((b - t).max(0.0).round() as usize);
        }
        if let Some(w) = border {
            out.u8(w);
        }
        if !tip.is_empty() {
            out.string(&tip);
        }
        if let Some(n) = ink {
            out.u8(n as u8);
        }
        if has_block {
            // A section for the kind's own, empty but for a miterLimit and
            // after a button's hover icon, then which parts of the font are this object's.
            let mut block = Bytes::default();
            if k.record == 8 {
                block.u32(props.icon_id("hovericon"));
            }
            if clips {
                block.u32(1);
            } else if miter == 10.0 {
                block.u32(0);
            } else {
                block.u32(0x0401);
                block.u32((miter as f32).to_bits());
            }
            // A tag for the two: their flags, and how many bytes follow.
            let parts = [(layer != 0, 0x08, layer), (has_font, 0x10, own)];
            let parts = parts.iter().filter(|(there, _, _)| *there);
            let tag: u32 = parts.clone().map(|(_, flag, _)| 0x100 + flag).sum();
            if tag != 0 {
                block.u32(tag);
            }
            for (_, _, value) in parts {
                block.u8(*value);
            }
            out.data(&block.0);
        }
        if blend != 0 {
            out.u8(100 - blend);
        }
        // The last byte, which OXT works out again: in its files 0x3B for a
        // stack and 0x3A for a card (observed).
        out.u8(match (&self.file, k.record) {
            (Some(_), 3) => 0x3B,
            (Some(_), 4) => 0x3A,
            _ => k.last,
        });
    }

    /// The custom properties: the unnamed set, then each set. An array a
    /// script put in a property is one value of the unnamed set (PRP-16).
    /// What else is left has no place in OXT.
    fn custom(&self, out: &mut Bytes, node: &PartNode, props: &mut Props) {
        let own = node.props.iter().find(|(k, _)| k.is_empty());
        let own = own.and_then(|(_, v)| v.as_array());
        let sets = props.text("custompropertysets");
        let named = |name: &str| sets.lines().find(|s| s.eq_ignore_ascii_case(name));
        let mut unnamed = Array::new();
        for (name, value) in &props.0 {
            let custom = own.is_some_and(|a| a.get(name).is_some());
            // Where it is scrolled to, and an icon's angle, aren't scripts' own.
            let engines = matches!(
                name.as_str(),
                "scroll" | "hscroll" | "vscroll" | "xtangleasset"
            );
            if custom && named(name).is_none() && !engines {
                unnamed.set(name, value.clone());
            }
            // OXT-36: an image's drawing, which OXT has no property for. A
            // script there can compile it, and here it is the drawing again.
            if name == "svgxml" && !custom && !value.bytes().is_empty() {
                unnamed.set("svgXML", value.clone());
            }
            // TWO-4: the same for an image that follows the colors.
            if name == "followcolors" && !custom && value.text() == "true" {
                unnamed.set("followColors", value.clone());
            }
        }
        // A file's object with no custom properties at all has no empty
        // unnamed set; the clipboard's objects have one (observed).
        let is_set = |name: &str, value: &Value| {
            let single = own.is_some_and(|a| a.get(name).is_some()) && named(name).is_none();
            value.is_array() && !single
        };
        let sets = props.0.iter().any(|(k, v)| is_set(k, v));
        if !(self.file.is_some() && !sets && unnamed.is_empty()) {
            out.u8(24);
            out.string("");
            out.value(&Value::from(unnamed));
        }
        for (name, value) in props.0.iter().filter(|(k, v)| is_set(k, v)) {
            out.u8(24);
            out.string(named(name).unwrap_or(name));
            out.value(value);
        }
    }

    fn card(&mut self, out: &mut Bytes, node: &PartNode) -> Result<(), XtError> {
        let props = &mut Props::of(node);
        let k = kind(4, 0x0940, 0x59, (0.0, 0.0));
        self.common(out, &k, node, props, k.flags);
        self.custom(out, node, props);
        if self.file.is_some() {
            // OXT-20: a file's card lists what it shows, at the back first:
            // its background, then its controls and the shared groups
            // placed among them. The controls follow all the cards.
            let ids = node.background.into_iter().chain(
                node.children
                    .iter()
                    .filter(|c| c.kind == xt_core::PLACED || has_record(&c.kind, c))
                    .map(|c| c.id),
            );
            for id in ids {
                out.u8(7);
                out.u32(u32::try_from(id).unwrap_or(0));
            }
            return Ok(());
        }
        let mut controls = Vec::new();
        for child in &node.children {
            let mut one = Bytes::default();
            if self.control(&mut one, child)? {
                // A card lists its controls; they follow in that order.
                out.u8(7);
                out.u32(child.id as u32);
                controls.extend(one.0);
            }
        }
        out.0.extend(controls);
        Ok(())
    }

    /// One control, and whether OXT has a kind for it.
    fn control(&mut self, out: &mut Bytes, node: &PartNode) -> Result<bool, XtError> {
        let props = &mut Props::of(node);
        match node.kind.as_str() {
            "button" => self.button(out, node, props),
            "field" => self.field(out, node, props)?,
            "group" | "background" => self.group(out, node, props)?,
            "image" => self.image(out, node, props),
            "graphic" => self.graphic(out, node, props),
            "scrollbar" => self.scrollbar(out, node, props),
            "part" => return Ok(self.part(out, node, props)),
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn button(&mut self, out: &mut Bytes, node: &PartNode, props: &mut Props) {
        let k = kind(8, 0xE005_AB60, 0xFD, (100.0, 24.0));
        let mut f = k.flags;
        let style = props.text("style").to_lowercase();
        let own = Own::of(props);
        look(&mut f, props, "center");
        // The style's own look (bits 0 to 2, and the border and background),
        // where the button doesn't say its own (the engine keeps those, and
        // works the style out from them).
        match style.as_str() {
            "opaque" => own.style(&mut f, Some(true), Some(false), None),
            "transparent" => own.style(&mut f, Some(false), own.alone(false), None),
            "shadow" => own.style(&mut f, None, None, Some(true)),
            "roundrect" => f |= 1,
            "checkbox" => f = (f & !0x660) | 3,
            "radiobutton" => f = (f & !0x660) | 4,
            "menu" | "popup" => f |= 5,
            "rectangle" => f |= 7,
            _ => {}
        }
        on(&mut f, 15, props.is("autohilite", true));
        on(&mut f, 16, props.is("sharedhilite", true));
        on(&mut f, 18, props.is("showname", true));
        on(&mut f, 14, props.is("autoarm", false));
        on(&mut f, 29, props.is("armborder", true));
        on(&mut f, 31, props.is("hiliteborder", true));
        on(&mut f, 30, props.is("hilitefill", true)); // OXT-31
        on(&mut f, 20, props.is("showhilite", false));
        let icons = [
            "armedicon",
            "disabledicon",
            "hiliteicon",
            "icon",
            "visitedicon",
        ]
        .map(|p| props.icon_id(p));
        let has_icons = icons.iter().any(|n| *n != 0);
        on(&mut f, 25, has_icons);
        // Bit 17 comes with an icon in OXT (observed); libreXTalk's engine
        // keeps it as showIcon, set when an icon is.
        let show_icon = props.is("showicon", has_icons);
        on(&mut f, 17, has_icons && show_icon);
        let label = props.text("label");
        on(&mut f, 21, !label.is_empty());
        let items = props.text("text");
        on(&mut f, 23, !items.is_empty());
        let lines = props.whole("menulines", 5);
        on(&mut f, 26, lines != 5);
        let label_width = props.text("titlewidth");
        let label_width = label_width.trim().parse::<usize>().ok().filter(|w| *w > 0);
        on(&mut f, 24, label_width.is_some());
        let menu = f & 7 == 5;
        self.common(out, &k, node, props, f);
        if has_icons {
            for n in icons {
                out.u32(n);
            }
        }
        if !label.is_empty() {
            out.string(&label);
        }
        if let Some(width) = label_width {
            out.u16(width);
        }
        margins(out, props, 4);
        let menu_name = props.text("menuname");
        out.string(&menu_name);
        if !items.is_empty() {
            out.string(&items);
        }
        out.u8((props.whole("family", 0).min(15) as u8) << 4 | 1);
        let mode = match props.text("menumode").to_lowercase().as_str() {
            _ if !menu => 0,
            "tabbed" => 1,
            "popup" => 7,
            "option" => 8,
            "cascade" => 9,
            "combobox" => 10,
            _ => 6,
        };
        out.u8(mode);
        let history = props.whole("menuhistory", 1);
        if matches!(mode, 1 | 8) && !(items.is_empty() && menu_name.is_empty()) {
            out.u16(history);
        }
        if lines != 5 {
            out.u16(lines);
        }
        out.string(&props.text("acceltext"));
        // OXT-37: the key, its modifiers, and the mnemonic.
        out.u16(crate::oxt::key_number(&props.text("accelkey")).into());
        let held = props.text("accelmods").to_lowercase();
        let mut bits = 0u8;
        for name in held.split(',').map(str::trim) {
            let name = name.strip_suffix("key").unwrap_or(name);
            let name = if name == "alt" { "option" } else { name };
            let n = crate::oxt::KEY_MODIFIERS.iter().position(|m| *m == name);
            bits |= n.map_or(0, |n| 1 << n);
        }
        out.u8(bits);
        out.u8(props.whole("mnemonic", 0).min(255) as u8);
        let hilite = props.is("hilite", false);
        self.custom(out, node, props);
        match self.file.as_ref().map(|f| f.card) {
            // OXT-20: a background's button keeps a hilite for each card.
            Some(0) => {
                // Every card's, then each card's own.
                out.u8(9);
                out.u32(0);
                out.u8(0);
                for (card, key, value) in self.own_of(node.id) {
                    if key == "hilite" && value.text().eq_ignore_ascii_case("true") {
                        out.u8(9);
                        out.u32(card);
                        out.u8(1);
                    }
                }
            }
            // A card's button always has its hilite, for every card (0).
            Some(_) => {
                out.u8(9);
                out.u32(0);
                out.u8(u8::from(hilite));
            }
            None if hilite => {
                out.u8(9);
                out.u32(0); // Whatever card it is on.
                out.u8(1);
            }
            _ => {}
        }
    }

    /// OXT-20: what each card keeps for a background's control.
    fn own_of(&self, id: i64) -> Vec<(u32, String, Value)> {
        self.file
            .as_ref()
            .and_then(|f| f.own.get(&id))
            .cloned()
            .unwrap_or_default()
    }

    fn field(
        &mut self,
        out: &mut Bytes,
        node: &PartNode,
        props: &mut Props,
    ) -> Result<(), XtError> {
        let k = kind(10, 0x0002_2960, 0x7B, (200.0, 100.0));
        let mut f = k.flags;
        let style = props.text("style").to_lowercase();
        let own = Own::of(props);
        look(&mut f, props, "left");
        match style.as_str() {
            "transparent" => own.style(&mut f, Some(false), own.alone(false), None),
            "opaque" => own.style(&mut f, Some(true), Some(false), None),
            "shadow" => own.style(&mut f, None, None, Some(true)),
            _ => {}
        }
        let vertical = props.is("vscrollbar", style == "scrolling");
        let across = props.is("hscrollbar", false);
        let list = props.is("listbehavior", false);
        let tabs = numbers_of(&props.text("tabstops"));
        let grid = props.is("vgrid", false);
        for (bit, yes) in [
            (0, grid),
            (1, props.is("hgrid", false)),
            (14, props.is("autotab", false)),
            (15, props.is("dontsearch", false)),
            (16, props.is("dontwrap", false) || list || grid),
            (17, props.is("fixedlineheight", true)),
            (18, props.is("locktext", list)),
            (19, props.is("showlines", false)),
            (20, props.is("sharedtext", false)),
            (21, list),
            (22, across),
            (23, vertical),
            (24, props.is("multiplehilites", false)),
            (25, props.is("noncontiguoushilites", false)),
            (26, !tabs.is_empty()),
            (28, !props.is("autohilite", true)),
            (29, props.is("togglehilites", false)),
        ] {
            on(&mut f, bit, yes);
        }
        let rect = numbers(&Props::of(node).text("rect")).unwrap_or(k.rect);
        let width = props.number("scrollbarwidth", 20.0);
        let (text, runs) = match props.take("htmltext") {
            Some(html) => styles::from_form("htmltext", html.text())?,
            None => (props.text("text"), Runs::default()),
        };
        self.common(out, &k, node, props, f);
        margins(out, props, 8);
        out.i16(props.number("firstindent", 0.0));
        if !tabs.is_empty() {
            out.u16(tabs.len());
            for tab in tabs {
                out.u16(tab.max(0.0) as usize);
            }
        }
        self.custom(out, node, props);
        match self.file.as_ref().map(|f| f.card) {
            // OXT-20: a card's field has its text for its card; a
            // background's has one for each card that has some, and for
            // card 0, every card, when the text is shared (OBJ-32).
            Some(card) if card != 0 => {
                out.u8(11);
                out.u32(card);
                self.text(out, &text, &runs);
            }
            Some(_) => {
                let own = self.own_of(node.id);
                let showing = self.file.as_ref().map(|f| f.showing.clone());
                // A text for each card that shows the background, its own or
                // empty (as OXT-Beyond writes them), unless it is shared.
                for card in showing
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|_| !props_shared(node))
                {
                    let kept = own
                        .iter()
                        .find(|(c, k, _)| *c == card && (k == "text" || k == "htmltext"));
                    let (text, runs) = match kept {
                        Some((_, k, v)) if k == "htmltext" => {
                            styles::from_form("htmltext", v.text())?
                        }
                        Some((_, _, v)) => (v.text().to_string(), Runs::default()),
                        None => (String::new(), Runs::default()),
                    };
                    out.u8(11);
                    out.u32(card);
                    self.text(out, &text, &runs);
                }
                if props_shared(node) {
                    out.u8(11);
                    out.u32(0);
                    self.text(out, &text, &runs);
                }
            }
            None => {
                out.u8(11);
                out.u32(0); // Whatever card it is on.
                self.text(out, &text, &runs);
            }
        }
        // Its scrollbars follow it, inside its right and lower edges.
        let [l, t, r, b] = rect;
        let corner = |yes: bool| if yes { width } else { 0.0 };
        if vertical {
            scrollbar_of(
                out,
                [r - width - 1.0, t + 1.0, r - 1.0, b - 1.0 - corner(across)],
            );
        }
        if across {
            scrollbar_of(
                out,
                [
                    l + 1.0,
                    b - width - 1.0,
                    r - 1.0 - corner(vertical),
                    b - 1.0,
                ],
            );
        }
        Ok(())
    }

    /// A field's text: a record for each line, and one for each run of one
    /// style in it, which says what isn't the field's own.
    fn text(&mut self, out: &mut Bytes, text: &str, runs: &Runs) {
        let lines = runs.lines.clone();
        let mut runs: Vec<(usize, Style)> = runs.chars.clone();
        runs.reverse();
        let mut now = runs.pop().unwrap_or((usize::MAX, Style::new()));
        for (n, line) in text.split('\n').enumerate() {
            // PAR-6: a line with settings has a tag of its own, and they
            // follow its text: their length, which are set, and each one.
            let settings = lines.get(n).filter(|s| !s.is_empty());
            out.u8(if settings.is_some() { 26 } else { 12 });
            out.string(line);
            if let Some(settings) = settings {
                let get = |key: &str| settings.get(key).and_then(|v| v.parse::<i16>().ok());
                let byte = |key: &str| settings.get(key).and_then(|v| v.parse::<u8>().ok());
                let (mut flags, mut word) = (0, 0);
                // PAR-11: a list's style and depth in one word, and its
                // indent in the firstIndent's place.
                let style = settings.get("liststyle");
                let style = style.and_then(|s| styles::LIST_STYLES.iter().position(|x| x == s));
                if let Some(style) = style {
                    flags |= 1 << 1;
                    let depth = get("listdepth").unwrap_or(1).clamp(1, 16) as usize;
                    word |= (style + 1) << 2 | (depth - 1) << 6;
                }
                // PAR-15: the alignment and dontWrap share that word.
                let align = settings.get("textalign").map(String::as_str);
                let aligns = ["left", "center", "right", "justify"];
                if let Some(n) = aligns.iter().position(|a| Some(*a) == align) {
                    flags |= 1;
                    word |= n;
                }
                if let Some(on) = settings.get("dontwrap") {
                    flags |= 1 << 14;
                    word |= if on == "true" { 0x1000 } else { 0 };
                }
                let mut values = Bytes(Vec::new());
                if flags != 0 {
                    values.u16(word);
                }
                if let Some(width) = byte("borderwidth") {
                    flags |= 1 << 9;
                    values.u8(width);
                }
                let list_indent = get("listindent");
                if let Some(indent) = list_indent {
                    flags |= 1 << 10;
                    values.i16(f64::from(indent));
                }
                let lengths = &styles::LINE_ATTRIBUTES[..styles::LINE_LENGTHS];
                for (n, (key, _)) in lengths.iter().enumerate() {
                    if let Some(value) = get(key) {
                        flags |= 4 << n;
                        if n > 0 || list_indent.is_none() {
                            values.i16(f64::from(value));
                        }
                    }
                }
                if let Some(stops) = settings.get("tabstops") {
                    let stops: Vec<u16> = stops.split(',').filter_map(|n| n.parse().ok()).collect();
                    flags |= 1 << 7;
                    values.u16(stops.len());
                    for stop in stops {
                        values.u16(usize::from(stop));
                    }
                }
                for (n, key) in [(8, styles::LINE_COLOR), (13, "bordercolor")] {
                    let rgb = settings.get(key).map(|c| c.split(',').collect::<Vec<_>>());
                    if let Some([r, g, b]) = rgb.as_deref().and_then(|c| c.first_chunk()) {
                        flags |= 1 << n;
                        values.u8(255);
                        for part in [b, g, r] {
                            values.u8(part.trim().parse().unwrap_or(0));
                        }
                    }
                }
                if let Some(padding) = byte("padding") {
                    flags |= 1 << 15;
                    values.u8(padding);
                }
                let index = settings.get("listindex").and_then(|v| v.parse().ok());
                let hidden = settings.contains_key("hidden");
                let data = settings.get(styles::LINE_METADATA); // STY-22
                let more = usize::from(hidden)
                    | usize::from(data.is_some()) << 1
                    | usize::from(index.is_some()) << 2;
                if more != 0 {
                    values.u16(more);
                }
                if let Some(data) = data {
                    values.string(data);
                }
                if let Some(index) = index {
                    values.u16(index);
                }
                out.u16or32(2 + values.0.len());
                out.u16(flags);
                out.0.extend(values.0);
            }
            let (mut at, mut from) = (0u32, 0u32);
            let mut chars = line.chars().peekable();
            loop {
                // As far as this run goes in this line. Offsets count
                // UTF-16 units, two bytes each.
                while let (true, Some(c)) = (now.0 > 0, chars.peek()) {
                    at += 2 * c.len_utf16() as u32;
                    now.0 = now.0.saturating_sub(1);
                    chars.next();
                }
                if at > from || line.is_empty() {
                    self.run(out, &now.1, from, at - from);
                    from = at;
                }
                if chars.peek().is_none() {
                    break;
                }
                now = runs.pop().unwrap_or((usize::MAX, Style::new()));
            }
            // The line's end belongs to a run too.
            if now.0 == 0 {
                now = runs.pop().unwrap_or((usize::MAX, Style::new()));
            }
            now.0 = now.0.saturating_sub(1);
        }
    }

    fn run(&mut self, out: &mut Bytes, style: &Style, offset: u32, length: u32) {
        let get = |name: &str| style.get(name).map(String::as_str).unwrap_or_default();
        let (font, size, names) = (get("textfont"), get("textsize"), get("textstyle"));
        let link = get("linktext");
        let size: u16 = size.trim().parse().unwrap_or(0);
        let color = |name: &str| color::parse(get(name)).ok().flatten();
        let (fore, back) = (color("forecolor"), color("backcolor"));
        let shift: f64 = get("textshift").trim().parse().unwrap_or(0.0);
        let mut f = 1 << 3 | 1 << 29;
        // Set: the field's own font, size, or style.
        on(&mut f, 24, font.is_empty());
        on(&mut f, 25, size == 0);
        on(&mut f, 26, names.is_empty());
        on(&mut f, 14, fore.is_some());
        on(&mut f, 17, back.is_some());
        on(&mut f, 16, shift != 0.0);
        on(&mut f, 21, !link.is_empty());
        // STY-22: a run with metadata has a tag of its own, and how long it
        // is but for its place.
        let data = get("metadata");
        on(&mut f, 15, !data.is_empty());
        let whole = out;
        let out = &mut Bytes::default();
        out.u32(f);
        let size = if size == 0 { 12 } else { size };
        out.u16(self.font(font, size, style_word(names)));
        for color in [fore, back].into_iter().flatten() {
            rgb(out, color);
        }
        if shift != 0.0 {
            out.i16(shift);
        }
        if !link.is_empty() {
            out.string(link);
        }
        if data.is_empty() {
            whole.u8(13);
        } else {
            out.string(data);
            whole.u8(27);
            whole.u16or32(out.0.len());
        }
        whole.0.extend(&out.0);
        let out = whole;
        // Format 7000 counts a run in two bytes, 8100 in four (OXT-20).
        if self.file.as_ref().is_some_and(|f| f.version < 8100) {
            out.u16(offset as usize);
            out.u16(length as usize);
        } else {
            out.u32(offset);
            out.u32(length);
        }
    }

    fn group(
        &mut self,
        out: &mut Bytes,
        node: &PartNode,
        props: &mut Props,
    ) -> Result<(), XtError> {
        let mut k = kind(5, 0x0100_6900, 0x19, (100.0, 100.0));
        k.rect = around(&node.children).unwrap_or(k.rect);
        let mut f = k.flags;
        on(&mut f, 5, props.is("showborder", false));
        on(&mut f, 6, props.is("opaque", false));
        on(&mut f, 18, props.is("showname", false));
        // A background is a group that isn't group-only (bit 24 clear).
        on(&mut f, 24, node.kind != "background");
        let label = props.text("label");
        on(&mut f, 21, !label.is_empty());
        let has_margins = [
            "margins",
            "leftmargin",
            "rightmargin",
            "topmargin",
            "bottommargin",
        ]
        .iter()
        .any(|n| props.0.iter().any(|(k, _)| k == n));
        on(&mut f, 19, has_margins);
        let bounds = numbers(&props.text("boundingrect"));
        on(&mut f, 25, bounds.is_some());
        self.common(out, &k, node, props, f);
        if !label.is_empty() {
            out.string(&label);
        }
        if has_margins {
            margins(out, props, 4);
        }
        if let Some([l, t, r, b]) = bounds {
            for n in [l, t, r - l, b - t] {
                out.i16(n);
            }
        }
        self.custom(out, node, props);
        for child in &node.children {
            let mut one = Bytes::default();
            if self.control(&mut one, child)? {
                out.0.extend(one.0);
            }
        }
        out.u8(6);
        Ok(())
    }

    /// OXT-24: an audioClip or videoClip, as OXT-Beyond 9.7.1 saves one
    /// (observed 2026-12-24): the common header, the data's length and
    /// bytes, and for an audioClip its format (2: plain samples), channels,
    /// sample width, and rate. An audioClip's text is a sound file; only a
    /// WAV of 8- or 16-bit samples has OXT's form, its samples kept as they
    /// are (8-bit unsigned, 16-bit low byte first, as OXT keeps them). A
    /// videoClip's text is its movie file, kept whole.
    fn clip(&mut self, out: &mut Bytes, node: &PartNode) -> Result<(), String> {
        let props = &mut Props::of(node);
        let data = props
            .take("text")
            .map(|v| v.bytes().into_owned())
            .unwrap_or_default();
        let audio = node.kind.eq_ignore_ascii_case("audioclip");
        let sound = if audio {
            Some(wav_samples(&data)?)
        } else {
            None
        };
        // The videoClip's record is the audioClip's but for its tag and the
        // sound's numbers (as the reader takes it); not yet seen in a file.
        let k = kind(if audio { 20 } else { 21 }, 0x0000_0960, 0x1A, (0.0, 0.0));
        let mut body = Bytes::default();
        self.common(&mut body, &k, node, props, k.flags);
        match sound {
            Some((samples, channels, width, rate)) => {
                body.u32(u32::try_from(samples.len()).map_err(|_| "it is too long")?);
                body.0.extend_from_slice(samples);
                body.u16(2);
                body.u16(usize::from(channels));
                body.u16(usize::from(width));
                body.u16(rate as usize);
            }
            None => {
                body.u32(u32::try_from(data.len()).map_err(|_| "it is too long")?);
                body.0.extend_from_slice(&data);
            }
        }
        self.custom(&mut body, node, props);
        out.0.extend(body.0);
        Ok(())
    }

    fn image(&mut self, out: &mut Bytes, node: &PartNode, props: &mut Props) {
        let k = kind(14, 0x0000_0940, 0x59, (100.0, 100.0));
        let mut f = k.flags;
        let file = props.text("filename");
        let picture = props.take("text").map(|v| v.bytes().into_owned());
        let mut picture = picture.unwrap_or_default();
        // OXT-37: SVG goes as a compiled drawing, which OXT draws as sharp
        // as it is here; its text stays as a custom property (OXT-36). If a
        // drawing can't say all of it, pixels already drawn say more.
        // Read from the node: they are still to be written further on.
        let stored = |name: &str| {
            let found = node.props.iter().find(|(k, _)| k == name);
            found.map(|(_, v)| v.text().to_string()).unwrap_or_default()
        };
        let svg = stored("svgxml");
        if file.is_empty() && !svg.is_empty() {
            let name = || match stored("name") {
                n if n.is_empty() => format!("image id {}", node.id),
                n => format!("image \"{n}\""),
            };
            let missing = match xt_core::drawing_write::from_svg(&svg) {
                Ok(made) if made.left_out.is_empty() => {
                    picture = made.data;
                    None
                }
                _ if !picture.is_empty() => None,
                Ok(made) => {
                    picture = made.data;
                    Some(format!(
                        "OpenXTalk shows the SVG drawing of {} without its {}",
                        name(),
                        made.left_out.join(", ")
                    ))
                }
                Err(e) => Some(format!(
                    "OpenXTalk shows nothing in {}: {}",
                    name(),
                    e.message
                )),
            };
            // The clipboard's have nobody to tell.
            if let (Some(note), Some(f)) = (missing, &mut self.file) {
                f.notes.push(note);
            }
        }
        let drawing = file.is_empty() && xt_core::drawing::is_drawing(&picture);
        // Bits 17 and 18: GIF, JPEG, or both for PNG.
        let format = match xt_core::clipboard::picture_kind(&picture) {
            _ if !file.is_empty() => 0,
            Some("gif") => 1,
            Some("jpeg") => 2,
            Some("png") => 3,
            _ => 0,
        };
        f |= format << 17;
        // Bit 22: a compiled drawing (DRW-7), laid out as a picture is.
        on(&mut f, 22, drawing);
        on(&mut f, 16, !file.is_empty());
        let angle = props.number("angle", 0.0).rem_euclid(360.0).round() as usize % 360;
        on(&mut f, 26, angle != 0);
        let _ = props.take("xtunturned");
        self.common(out, &k, node, props, f);
        if !file.is_empty() {
            out.string(&file);
        } else if format != 0 || drawing {
            out.data(&picture);
            out.u32(0); // No mask: the picture has its own.
        }
        // CUR-3: the hot spot, for a cursor.
        let spot = props.text("hotspot");
        let (x, y) = spot.split_once(',').unwrap_or(("1", "1"));
        for n in [x, y] {
            out.i16(n.parse().unwrap_or(1.0));
        }
        if angle != 0 {
            out.u16(angle);
        }
        self.custom(out, node, props);
    }

    fn graphic(&mut self, out: &mut Bytes, node: &PartNode, props: &mut Props) {
        let path = props.text("svgpath");
        let points = props.text("points");
        // OXT's graphics have no paths, and no gaps in their points: its
        // icon widget draws those, all in one color.
        if !path.is_empty() || points.trim().contains("\n\n") {
            let path = match path.is_empty() {
                true => xt_core::path::from_points(&points, &props.text("style")),
                false => path,
            };
            return self.icon(out, node, props, &path);
        }
        let k = kind(18, 0x1100_4B00, 0x19, (100.0, 100.0));
        let mut f = k.flags;
        let style = props.text("style").to_lowercase();
        let number = match style.as_str() {
            "roundrect" => 1,
            "polygon" => 2,
            "curve" => 3,
            "oval" => 4,
            "regular" => 5,
            "line" => 6,
            _ => 0,
        };
        f |= number;
        // Here a backColor fills a graphic; there it is asked to.
        let colored = node
            .props
            .iter()
            .any(|(k, v)| k == "backcolor" && !v.text().is_empty());
        let filled = props.is("opaque", colored) || props.is("filled", colored);
        on(&mut f, 6, filled);
        on(&mut f, 21, props.is("startarrow", false));
        on(&mut f, 22, props.is("endarrow", false));
        // GRC-15 and GRC-31: see `read_control` for what the bits are.
        on(&mut f, 17, props.is("markerdrawn", false));
        on(&mut f, 18, props.is("markerfilled", false));
        on(&mut f, 24, props.is("antialiased", true));
        let (cap, join) = (props.text("capstyle"), props.text("joinstyle"));
        on(&mut f, 14, !matches!(cap.as_str(), "butt" | "square"));
        on(&mut f, 26, cap == "square");
        on(&mut f, 16, matches!(join.as_str(), "miter" | "bevel"));
        on(&mut f, 15, join == "bevel");
        let dashes = numbers_of(&props.text("dashes"));
        on(&mut f, 20, !dashes.is_empty());
        let label = props.text("label");
        on(&mut f, 25, !label.is_empty());
        self.common(out, &k, node, props, f);
        out.u16(props.number("angle", 0.0).rem_euclid(360.0) as usize);
        out.u16(props.number("linesize", 1.0).max(0.0).round() as usize);
        let arrow = props.whole("arrowsize", 3);
        match number {
            1 => out.u16(props.whole("roundradius", 15)),
            4 => {
                out.u16(props.whole("startangle", 0));
                out.u16(props.whole("arcangle", 360));
            }
            5 => out.u16(props.whole("polysides", 4)),
            2 | 3 | 6 => {
                if number == 2 {
                    // A polygon's markers: their line, and their points.
                    let marker: Vec<[f64; 2]> = props
                        .text("markerpoints")
                        .lines()
                        .filter_map(|l| numbers_of(l).try_into().ok())
                        .collect();
                    out.u16(props.whole("markerlinesize", 1));
                    out.u16(marker.len());
                    for [x, y] in marker.iter().take(usize::from(u16::MAX)) {
                        out.i16(*x);
                        out.i16(*y);
                    }
                }
                out.u16(arrow);
                let points: Vec<[f64; 2]> = points
                    .lines()
                    .filter_map(|l| numbers_of(l).try_into().ok())
                    .collect();
                out.u16(points.len());
                for [x, y] in points.iter().take(usize::from(u16::MAX)) {
                    out.i16(*x);
                    out.i16(*y);
                }
            }
            _ => {}
        }
        if !dashes.is_empty() {
            out.u16(dashes.len());
            for length in &dashes {
                // The file has a byte for each.
                out.u8(length.round().clamp(0.0, 255.0) as u8);
            }
        }
        if !label.is_empty() {
            out.string(&label);
        }
        self.custom(out, node, props);
    }

    /// OXT's SVG icon widget, for an icon or a graphic drawn by a path.
    fn icon(&mut self, out: &mut Bytes, node: &PartNode, props: &mut Props, path: &str) {
        let mut state = Array::new();
        let yes_no = |yes: bool| Value::from(if yes { "true" } else { "false" });
        let rule = match props.text("fillrule").to_lowercase().as_str() {
            "evenodd" | "even-odd" => "even-odd",
            _ => "non-zero",
        };
        let hilited = props.is("hilite", false);
        state.set("hilited", yes_no(hilited));
        state.set("flip vertically", yes_no(props.is("flipped", false)));
        let keep = props.is("maintainaspectratio", false);
        state.set("maintain aspect ratio", yes_no(keep));
        state.set("angle", Value::from(props.text("angle")));
        state.set("svg path", Value::from(path));
        state.set("fillRule", Value::from(rule));
        state.set(
            "iconPresetName",
            Value::from(props.text("iconpresetname").as_str()),
        );
        // The widget fills with its foreColor, or its hiliteColor while
        // highlighted. A highlighted svgIcon's backColor is its hiliteColor,
        // put there to fill it (GRC-8), so its foreColor stays; any other
        // graphic drawn by a path fills with its backColor.
        let back = props.take("backcolor").filter(|c| !c.text().is_empty());
        if let (Some(back), false) = (back, hilited) {
            props.take("forecolor");
            props.0.push(("forecolor".to_string(), back));
        }
        self.widget(out, node, props, "com.livecode.widget.svgpath", &state);
    }

    fn widget(
        &mut self,
        out: &mut Bytes,
        node: &PartNode,
        props: &mut Props,
        name: &str,
        state: &Array,
    ) {
        let k = kind(28, 0x0000_0960, 0x79, (100.0, 100.0));
        self.common(out, &k, node, props, k.flags);
        out.string(name);
        if state.is_empty() {
            out.u8(11);
        } else {
            out.u8(13);
            out.u32(state.len() as u32);
            for (key, value) in state.iter() {
                out.string(key);
                match (key, value.text()) {
                    // As the widget saves them: yes or no, and a number.
                    (_, "true") => out.u8(2),
                    (_, "false") => out.u8(1),
                    ("angle", angle) => {
                        out.u8(3);
                        let angle: f64 = angle.trim().parse().unwrap_or(0.0);
                        out.u32(angle.round() as i32 as u32);
                    }
                    _ => out.state_value(value),
                }
            }
        }
        self.custom(out, node, props);
    }

    fn scrollbar(&mut self, out: &mut Bytes, node: &PartNode, props: &mut Props) {
        let k = kind(15, 0x0000_2960, 0x79, (16.0, 100.0));
        let mut f = k.flags;
        match props.text("style").to_lowercase().as_str() {
            "scale" => on(&mut f, 15, true),
            "progress" => on(&mut f, 18, true),
            _ => {}
        }
        let (start, end) = (
            props.number("startvalue", 0.0),
            props.number("endvalue", 100.0),
        );
        let given = props.take("thumbposition");
        let thumb = given
            .as_ref()
            .and_then(|v| v.text().trim().parse().ok())
            .unwrap_or(start);
        props.take("orientation"); // Its shape says.
                                   // OXT-20, as OXT-Beyond writes them: a range other than its own
                                   // (0 to 65535) sets bits 16 and 0 and follows the thumb as text; a
                                   // thumb's place (bit 14) is there with a range or a place of its own.
        let range = (start, end) != (0.0, 65535.0);
        // OXT-35: its thumb's size and steps, when they are its own.
        let steps = ["thumbsize", "lineincrement", "pageincrement"]
            .map(|name| props.text(name).trim().parse::<f64>().ok());
        let has_thumb = range || given.is_some() || steps.iter().any(Option::is_some);
        on(&mut f, crate::oxt::SHOW_VALUE, props.is("showvalue", false));
        on(&mut f, 0, range);
        on(&mut f, 14, has_thumb);
        on(&mut f, 16, range);
        self.common(out, &k, node, props, f);
        if has_thumb {
            // The thumb's place, then its size and steps as OXT has them,
            // all scaled to the whole range.
            let place = if end == start {
                0.0
            } else {
                (thumb - start) / (end - start)
            };
            out.u16((place.clamp(0.0, 1.0) * 65535.0).round() as usize);
            for (n, new) in steps.into_iter().zip(crate::oxt::NEW_SCROLLBAR) {
                out.u16(n.map_or(usize::from(new), |n| {
                    let part = if end == start {
                        0.0
                    } else {
                        n / (end - start).abs()
                    };
                    (part.clamp(0.0, 1.0) * 65535.0).round() as usize
                }));
            }
        }
        if range {
            out.string(&xt_core::format_number(start));
            out.string(&xt_core::format_number(end));
            for _ in 0..3 {
                out.u16(0);
            }
        }
        self.custom(out, node, props);
    }

    /// Kinds written in a script (PRT-6), and the widgets kept from an OXT
    /// stack. Whether OXT has the kind.
    fn part(&mut self, out: &mut Bytes, node: &PartNode, props: &mut Props) -> bool {
        let widget = props.text("widgetkind");
        if !widget.is_empty() {
            let state = props.take("widgetstate");
            let state = state.as_ref().and_then(Value::as_array).cloned();
            self.widget(out, node, props, &widget, &state.unwrap_or_default());
            return true;
        }
        if !node
            .part
            .as_ref()
            .is_some_and(|p| p.eq_ignore_ascii_case("player"))
        {
            return false;
        }
        let k = kind(23, 0x0000_2960, 0x79, (100.0, 100.0));
        self.common(out, &k, node, props, k.flags);
        out.string(&props.text("filename"));
        out.u32(u32::MAX); // All of it, from start to end.
        out.u32(u32::MAX);
        let rate = props.number("playrate", 1.0).clamp(-10.0, 10.0);
        out.u32((rate / 10.0 * 2_147_483_647.0) as i32 as u32);
        out.string(""); // Its callbacks count in another unit.
        self.custom(out, node, props);
        true
    }
}

/// Which of the look flags an object has of its own: opaque, showBorder,
/// and shadow. A style sets only the others.
struct Own([bool; 3]);

impl Own {
    fn of(props: &Props) -> Own {
        let has = |n: &str| props.0.iter().any(|(k, _)| k == n);
        Own([has("opaque"), has("showborder"), has("shadow")])
    }

    /// For a transparent style: the engine works out `transparent` from
    /// opaque alone, so it says nothing of the border unless the style is
    /// all the object has.
    fn alone(&self, yes: bool) -> Option<bool> {
        (!self.0[0] && !self.0[1]).then_some(yes)
    }

    /// Bits 6, 5, and 7, from a style, where the object has none of its own.
    fn style(
        &self,
        flags: &mut u32,
        opaque: Option<bool>,
        border: Option<bool>,
        shadow: Option<bool>,
    ) {
        for ((bit, given), own) in [(6, opaque), (5, border), (7, shadow)]
            .into_iter()
            .zip(self.0)
        {
            if let (Some(yes), false) = (given, own) {
                on(flags, bit, yes);
            }
        }
    }
}

/// A text that is a number written as libreXTalk writes numbers, so that
/// keeping it as one loses nothing.
fn real(text: &str) -> Option<f64> {
    let n: f64 = text.parse().ok()?;
    (n.is_finite() && xt_core::format_number(n) == text).then_some(n)
}

/// Whether a field's text is every card's (OBJ-32).
fn props_shared(node: &PartNode) -> bool {
    node.props
        .iter()
        .any(|(k, v)| k == "sharedtext" && v.text().eq_ignore_ascii_case("true"))
}

/// Whether a kind is one a card lists: the controls OXT has records for.
/// A part only when it is a player or a widget OXT has (`Writer::part`).
fn has_record(kind: &str, node: &PartNode) -> bool {
    match kind {
        "button" | "field" | "group" | "image" | "graphic" | "scrollbar" => true,
        "part" => {
            node.props.iter().any(|(k, _)| k == "widgetkind")
                || node
                    .part
                    .as_ref()
                    .is_some_and(|p| p.eq_ignore_ascii_case("player"))
        }
        _ => false,
    }
}

/// The border, background, 3D look, and alignment of a button or field
/// (OXT-15).
fn look(flags: &mut u32, props: &mut Props, align: &str) {
    for (bit, name) in [(5, "showborder"), (6, "opaque"), (8, "threed")] {
        on(flags, bit, props.is(name, true));
    }
    let own = props.text("textalign").to_lowercase();
    let align = if own.is_empty() { align } else { &own };
    on(flags, 9, align == "center");
    on(flags, 10, align == "right");
}

/// Left, right, top, and bottom (OXT-15).
fn margins(out: &mut Bytes, props: &mut Props, default: usize) {
    let all = numbers_of(&props.text("margins"));
    for (i, name) in ["leftmargin", "topmargin", "rightmargin", "bottommargin"]
        .iter()
        .enumerate()
    {
        // `the margins` is one number, or left, top, right, and bottom.
        let given = all.get(i).or(all.first().filter(|_| all.len() == 1));
        if let (Some(n), None) = (given, props.0.iter().find(|(k, _)| k == name)) {
            let n = Value::from(n.to_string());
            props.0.push((name.to_string(), n));
        }
    }
    for name in ["leftmargin", "rightmargin", "topmargin", "bottommargin"] {
        out.u16(props.whole(name, default));
    }
}

/// A field's own scrollbar: one without a name.
fn scrollbar_of(out: &mut Bytes, [l, t, r, b]: [f64; 4]) {
    out.u8(15);
    out.u32(0);
    out.string("");
    out.u32(0x0000_0961);
    for _ in 0..3 {
        out.u16(0);
    }
    out.i16(l);
    out.i16(t);
    out.u16((r - l).max(0.0) as usize);
    out.u16((b - t).max(0.0) as usize);
    out.u8(0x79);
}

fn rgb(out: &mut Bytes, c: color::Color) {
    for part in [c.r, c.g, c.b] {
        out.u16(color::Color::channel(part, 65535) as usize);
    }
}

/// Style names as a font's style word: the weight in the lowest four bits
/// and the width in the next (5 is normal), and flags above.
fn style_word(names: &str) -> u16 {
    let (mut weight, mut width, mut flags) = (5, 5, 0);
    for name in names.split(',') {
        match name.trim().to_lowercase().as_str() {
            "bold" => weight = 7,
            "condensed" => width = 3,
            "expanded" => width = 7,
            "italic" => flags |= 1 << 8,
            "box" => flags |= 1 << 10,
            "threedbox" => flags |= 1 << 11,
            "underline" => flags |= 1 << 12,
            "strikeout" => flags |= 1 << 13,
            "link" | "group" => flags |= 1 << 14,
            _ => {}
        }
    }
    flags | width << 4 | weight
}

/// Numbers with commas between; ones that aren't numbers are left out.
fn numbers_of(text: &str) -> Vec<f64> {
    text.split(',')
        .filter_map(|n| n.trim().parse::<f64>().ok())
        .filter(|n| n.is_finite())
        .collect()
}

fn numbers(rect: &str) -> Option<[f64; 4]> {
    numbers_of(rect).try_into().ok()
}

/// The rect around these controls.
fn around(nodes: &[PartNode]) -> Option<[f64; 4]> {
    let rects = nodes.iter().filter_map(|n| {
        let rect = n.props.iter().find(|(k, _)| k == "rect");
        rect.and_then(|(_, v)| numbers(v.text()))
    });
    rects.reduce(|a, b| {
        [
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ]
    })
}

/// OXT-24: a WAV file's samples, channels, sample width in bytes, and
/// rate, when OXT can keep them: plain 8- or 16-bit samples at a rate two
/// bytes hold. Anything else says why not.
fn wav_samples(file: &[u8]) -> Result<(&[u8], u16, u16, u32), String> {
    if file.get(..4) != Some(b"RIFF") || file.get(8..12) != Some(b"WAVE") {
        return Err(
            "OpenXTalk keeps WAV, AIFF, and AU sounds, and this one is another kind".into(),
        );
    }
    let le16 = |i: usize| file.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let le32 = |i: usize| {
        file.get(i..i + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let (mut format, mut data) = (None, None);
    let mut at = 12;
    while let (Some(id), Some(size)) = (file.get(at..at + 4), le32(at + 4)) {
        let size = size as usize;
        let body = at + 8;
        match id {
            b"fmt " => format = Some((le16(body), le16(body + 2), le32(body + 4), le16(body + 14))),
            b"data" => data = file.get(body..(body + size).min(file.len())),
            _ => {}
        }
        // Chunks are padded to an even length.
        at = body + size + (size & 1);
    }
    let wrong = || "its WAV file can't be read".to_string();
    let (Some(tag), Some(channels), Some(rate), Some(bits)) = format.ok_or_else(wrong)? else {
        return Err(wrong());
    };
    if tag != 1 || !matches!(bits, 8 | 16) {
        return Err(format!(
            "OpenXTalk keeps 8- and 16-bit samples, and these are {bits}-bit"
        ));
    }
    if rate > 65535 {
        return Err(format!(
            "OpenXTalk keeps rates up to 65535, and this is {rate}"
        ));
    }
    Ok((data.ok_or_else(wrong)?, channels.max(1), bits / 8, rate))
}

/// How many objects in this stack (its substacks aside) have a behavior.
/// OXT-27: how many audioClips in this stack (not its substacks, which
/// count their own) are WAV files with a `smpl` chunk.
fn count_tuned_sounds(node: &PartNode) -> usize {
    let own = node.kind.eq_ignore_ascii_case("audioClip")
        && node
            .props
            .iter()
            .find(|(k, _)| k == "text")
            .is_some_and(|(_, v)| has_smpl(&v.bytes()));
    let children = node
        .children
        .iter()
        .filter(|c| !c.kind.eq_ignore_ascii_case("stack"));
    usize::from(own) + children.map(count_tuned_sounds).sum::<usize>()
}

/// Whether a WAV file has a `smpl` chunk, walking its chunks.
fn has_smpl(file: &[u8]) -> bool {
    if file.get(..4) != Some(b"RIFF") {
        return false;
    }
    let mut at = 12;
    while let (Some(id), Some(size)) = (file.get(at..at + 4), file.get(at + 4..at + 8)) {
        if id == b"smpl" {
            return true;
        }
        let size = u32::from_le_bytes([size[0], size[1], size[2], size[3]]) as usize;
        // Chunks are padded to an even length.
        at += 8 + size + (size & 1);
    }
    false
}

fn count_behaviors(node: &PartNode) -> usize {
    let own = node
        .props
        .iter()
        .any(|(k, v)| k.eq_ignore_ascii_case("behavior") && !v.text().trim().is_empty());
    let children = node
        .children
        .iter()
        .filter(|c| !c.kind.eq_ignore_ascii_case("stack"));
    usize::from(own) + children.map(count_behaviors).sum::<usize>()
}
