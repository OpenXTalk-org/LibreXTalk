//! Objects as OpenXTalk and LiveCode put them on the clipboard (CPY-11),
//! the other way round from [`crate::oxt::read_objects`]. The layout and
//! the meaning of each flag were worked out from objects copied in
//! OXT-Beyond, one property changed at a time (`docs/design/oxt-import.md`
//! 3i and 3j).
//!
//! OXT writes each object three times, for engines of different ages, but
//! reads a block that holds only the newest form, and writes one itself for
//! a widget. So this writes that one, format 8100, whose text is Unicode.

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
    fn string(&mut self, text: &str) {
        let n = text.len();
        if n < 0x8000 {
            self.u16(n);
        } else {
            self.u16(0x8000 | (n & 0x7FFF));
            self.u16(n >> 15);
        }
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
        } else {
            self.u8(8);
            self.string(value.text());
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
        out.u32(0); // Pasting gives it an id.
        out.string(&props.text("name"));
        out.u32(flags);
        if has_font {
            let size = if size == 0 { 12 } else { size as u16 };
            out.u16(self.font(&font, size, style_word(&style)));
            out.u16(height);
        }
        if !node.script.is_empty() {
            out.string(&node.script);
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
        let mut more = 0x8000;
        on(&mut more, 12, !tip.is_empty());
        // PRT-19, as OXT-Beyond saves them (observed 2026-12-20).
        let ink = xt_core::inks::number(&props.text("ink")).filter(|n| *n != 3);
        on(&mut more, 10, ink.is_some());
        on(&mut more, 5, blend != 0);
        on(&mut more, 9, props.is("cantselect", false));
        on(&mut more, 6, !props.is("showfocusborder", true));
        // A graphic's miterLimit, unless it is the usual (GRC-31).
        let miter = match k.record {
            18 => props.number("miterlimit", 10.0),
            _ => 10.0,
        };
        let has_block = has_font || miter != 10.0;
        on(&mut more, 4, has_block);
        out.u16(more as usize | patterns.len());
        for (_, id) in &patterns {
            out.u32(if *id <= 164 { id + 136 } else { *id });
        }
        if k.record == 4 {
            // A card has no rect: a place, and a size it doesn't use.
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
                block.u32(props.whole("hovericon", 0) as u32);
            }
            if miter == 10.0 {
                block.u32(0);
            } else {
                block.u32(0x0401);
                block.u32((miter as f32).to_bits());
            }
            if has_font {
                block.u32(0x0110);
                block.u8(own);
            }
            out.data(&block.0);
        }
        if blend != 0 {
            out.u8(100 - blend);
        }
        out.u8(k.last);
    }

    /// The custom properties: the unnamed set, then a set for each array.
    /// What else is left has no place in OXT.
    fn custom(&self, out: &mut Bytes, node: &PartNode, props: &mut Props) {
        let own = node.props.iter().find(|(k, _)| k.is_empty());
        let own = own.and_then(|(_, v)| v.as_array());
        let mut unnamed = Array::new();
        for (name, value) in &props.0 {
            let custom = own.is_some_and(|a| a.get(name).is_some());
            // Where it is scrolled to, and an icon's angle, aren't scripts' own.
            let engines = matches!(
                name.as_str(),
                "scroll" | "hscroll" | "vscroll" | "xtangleasset"
            );
            if custom && !value.is_array() && !engines {
                unnamed.set(name, value.clone());
            }
        }
        out.u8(24);
        out.string("");
        out.value(&Value::from(unnamed));
        for (name, value) in props.0.iter().filter(|(_, v)| v.is_array()) {
            out.u8(24);
            out.string(name);
            out.value(value);
        }
    }

    fn card(&mut self, out: &mut Bytes, node: &PartNode) -> Result<(), XtError> {
        let props = &mut Props::of(node);
        let k = kind(4, 0x0940, 0x59, (0.0, 0.0));
        self.common(out, &k, node, props, k.flags);
        self.custom(out, node, props);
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
        look(&mut f, props, "center");
        // The style's own look (bits 0 to 2, and the border and background),
        // unless the button turned them off itself.
        match style.as_str() {
            "opaque" => on(&mut f, 5, false),
            "transparent" => f &= !0x60,
            "shadow" => on(&mut f, 7, true),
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
        let icons = [
            "armedicon",
            "disabledicon",
            "hiliteicon",
            "icon",
            "visitedicon",
        ]
        .map(|p| props.whole(p, 0) as u32);
        let has_icons = icons.iter().any(|n| *n != 0);
        on(&mut f, 25, has_icons);
        on(&mut f, 17, has_icons);
        let label = props.text("label");
        on(&mut f, 21, !label.is_empty());
        let items = props.text("text");
        on(&mut f, 23, !items.is_empty());
        let lines = props.whole("menulines", 5);
        on(&mut f, 26, lines != 5);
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
        out.u16(0); // The key, its modifiers, and the mnemonic.
        out.u16(0);
        let hilite = props.is("hilite", false);
        self.custom(out, node, props);
        if hilite {
            out.u8(9);
            out.u32(0); // Whatever card it is on.
            out.u8(1);
        }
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
        look(&mut f, props, "left");
        match style.as_str() {
            "transparent" => f &= !0x60,
            "opaque" => on(&mut f, 5, false),
            "shadow" => on(&mut f, 7, true),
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
            (18, props.is("locktext", false) || list),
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
        out.u8(11);
        out.u32(0); // Whatever card it is on.
        self.text(out, &text, &runs);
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
        let mut runs: Vec<(usize, Style)> = runs.0.clone();
        runs.reverse();
        let mut now = runs.pop().unwrap_or((usize::MAX, Style::new()));
        for line in text.split('\n') {
            out.u8(12);
            out.string(line);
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
        out.u8(13);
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
        out.u32(offset);
        out.u32(length);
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
        let label = props.text("label");
        on(&mut f, 21, !label.is_empty());
        self.common(out, &k, node, props, f);
        if !label.is_empty() {
            out.string(&label);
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

    fn image(&mut self, out: &mut Bytes, node: &PartNode, props: &mut Props) {
        let k = kind(14, 0x0000_0940, 0x59, (100.0, 100.0));
        let mut f = k.flags;
        let file = props.text("filename");
        let picture = props.take("text").map(|v| v.bytes().into_owned());
        let picture = picture.unwrap_or_default();
        // Bits 17 and 18: GIF, JPEG, or both for PNG.
        let format = match xt_core::clipboard::picture_kind(&picture) {
            _ if !file.is_empty() => 0,
            Some("gif") => 1,
            Some("jpeg") => 2,
            Some("png") => 3,
            _ => 0,
        };
        f |= format << 17;
        on(&mut f, 16, !file.is_empty());
        let angle = props.number("angle", 0.0).rem_euclid(360.0).round() as usize % 360;
        on(&mut f, 26, angle != 0);
        let _ = props.take("xtunturned");
        self.common(out, &k, node, props, f);
        if !file.is_empty() {
            out.string(&file);
        } else if format != 0 {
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
        state.set("hilited", yes_no(props.is("hilite", false)));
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
        // The widget fills with its foreColor.
        if let Some(back) = props.take("backcolor").filter(|c| !c.text().is_empty()) {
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
                    _ => out.value(value),
                }
            }
        }
        self.custom(out, node, props);
    }

    fn scrollbar(&mut self, out: &mut Bytes, node: &PartNode, props: &mut Props) {
        let k = kind(15, 0x0001_6961, 0x79, (16.0, 100.0));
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
        let thumb = props.number("thumbposition", 0.0);
        props.take("orientation"); // Its shape says.
        self.common(out, &k, node, props, f);
        // The thumb's place, then its size and steps as OXT has them, all
        // scaled to the whole range.
        let place = if end == start {
            0.0
        } else {
            (thumb - start) / (end - start)
        };
        out.u16((place.clamp(0.0, 1.0) * 65535.0).round() as usize);
        for n in [0x2000, 0x0200, 0x2000] {
            out.u16(n);
        }
        out.string(&xt_core::format_number(start));
        out.string(&xt_core::format_number(end));
        for _ in 0..3 {
            out.u16(0);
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
