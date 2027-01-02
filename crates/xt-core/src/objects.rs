//! The object model: stacks, backgrounds, cards, groups, and controls.
//!
//! Objects live in an arena and are named by `ObjId`, which carries a
//! generation so a reference to a deleted object is detected, not reused.
//! This file holds only data and tree logic. Messages, scripts, and the
//! commands that act on objects are in the VM.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::{ChildDecl, LayerPlace, ObjKind, PropDecl};
use crate::compile::Handler;
use crate::error::XtError;
use crate::interp::{format_number, to_number};
use crate::value::Value;

/// A handle to an object in the arena.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjId {
    index: usize,
    gen: u32,
}

pub struct Object {
    pub kind: ObjKind,
    /// The id scripts see. Unique and never reused.
    pub id: i64,
    pub parent: Option<ObjId>,
    /// What it holds, back to front. A card's list also has the shared groups
    /// placed on it (OBJ-33), whose `parent` is the stack.
    pub children: Vec<ObjId>,
    /// All properties except the computed ones, with lowercase keys. Built-in
    /// properties hold text; custom properties may hold arrays (PRP-3).
    pub props: HashMap<String, Value>,
    /// The handlers of this object's script, by lowercase name.
    pub handlers: HashMap<String, Rc<Handler>>,
    /// Script locals (VAR-2): variables declared with `local` outside the
    /// handlers of this object's script, shared by those handlers, by
    /// lowercase name. Reset when the script is set; not saved.
    pub script_locals: HashMap<String, Value>,
    /// The same for the part definitions this object is an instance of
    /// (VAR-5), by the definition's lowercase name: those it has changed, so
    /// each instance has its own. The others have their first values.
    pub part_locals: HashMap<String, HashMap<String, Value>>,
    /// The same for the behaviors this object uses (BHV-4): by the behavior
    /// object, the script locals of its script as this object has changed
    /// them, so each object using one behavior has its own, as in OpenXTalk.
    pub behavior_locals: HashMap<ObjId, HashMap<String, Value>>,
    /// The scripted kind this object is an instance of (PRT-2), as its
    /// definition names it: `Counter`. Its `kind` is then the built-in kind
    /// the definition extends, so it draws, holds parts, and is saved like
    /// one, and a program without the definition still has all of it.
    pub part: Option<String>,
    /// A field's styled runs beside its plain `text` (STY-1); empty for
    /// plain text and for every other kind.
    pub styles: crate::styles::Runs,
    /// For a card that isn't the one its stack shows: the text of each field
    /// on its background, and the hilite of each button, that it keeps for
    /// itself (OBJ-32), with a field's styles. See `World::bring_in`.
    own: HashMap<ObjId, (Value, crate::styles::Runs)>,
}

/// A scripted kind (PRT-1): what `part Counter extends group ... end part`
/// made, kept in the world's registry by lowercase name.
pub struct PartDef {
    pub name: String,
    pub plural: String,
    /// The built-in kind at the root of what it extends.
    pub base: ObjKind,
    /// The scripted kind it extends, by lowercase name, if it extends one.
    pub extends: Option<String>,
    pub props: Vec<PropDecl>,
    /// The messages it declares (PRT-16), besides its base kind's.
    pub messages: Vec<String>,
    pub contains: Vec<ChildDecl>,
    /// Its handlers, which come right after an instance's own script on
    /// the message path (PRT-5).
    pub handlers: HashMap<String, Rc<Handler>>,
    /// Its script locals' first values (VAR-5), by lowercase name.
    pub locals: HashMap<String, Value>,
    /// The object whose script defined it; `None` for loaded source.
    pub source: Option<ObjId>,
    /// The part file it came from (PRT-7), by file name.
    pub file: Option<String>,
}

/// What an object's parts take their look from (`World::passes_on`).
#[derive(Clone, PartialEq)]
pub struct PassedOn {
    /// In the order of `COLOR_PROPS`.
    pub colors: [Option<String>; 8],
    /// Whether there is any pattern.
    pub patterned: bool,
}

struct Slot {
    gen: u32,
    /// The world's `clock` when this object may last have changed (BKD-6).
    stamp: u64,
    obj: Option<Object>,
}

#[derive(Default)]
pub struct World {
    /// New buttons without a name, whose label is still the one they started
    /// with (BTN-20). Not saved: from then on it is a label like any other.
    starter_labels: HashSet<ObjId>,
    slots: Vec<Slot>,
    free: Vec<usize>,
    /// Objects other than stacks, by their stack and their id. Ids are
    /// numbered within each stack (OBJ-15), as in HyperCard and LiveCode, so
    /// an object keeps its id when its stack is saved and opened again.
    by_id: HashMap<(ObjId, i64), ObjId>,
    /// The last id used in each stack.
    next_ids: HashMap<ObjId, i64>,
    /// Stacks by their id. A stack's own id is unique in the whole engine,
    /// so references can name the stack (OBJ-16).
    stack_ids: HashMap<i64, ObjId>,
    next_stack_id: i64,
    pub stacks: Vec<ObjId>,
    pub current_stack: Option<ObjId>,
    /// How many times a card was shown, which tells whether a handler went
    /// anywhere (WIN-14).
    pub shows: u64,
    pub current_card: Option<ObjId>,
    /// The file each stack was opened from or last saved to. This is kept
    /// out of the stack's properties so it is never written into the file
    /// itself, and moving a file does not change its contents (SFM-6).
    pub files: HashMap<ObjId, String>,
    /// The open stacks, front to back: the first is `the topStack` (WIN-1).
    /// Every stack in memory is in `stacks`; only open ones are windows.
    pub open: Vec<ObjId>,
    /// The card each stack shows, for stacks other than the current one.
    shown: HashMap<ObjId, ObjId>,
    /// The card of each stack whose own texts are in its background's fields
    /// now (OBJ-32).
    live: HashMap<ObjId, ObjId>,
    /// Each stack's mode (WIN-2), when it is not `toplevel`. Not saved in
    /// stack files: a mode is how a stack is opened, not part of it.
    modes: HashMap<ObjId, String>,
    /// Stacks whose windows are minimized (`the iconic`, WIN-8). Not saved.
    iconic: std::collections::HashSet<ObjId>,
    /// How far each stack's window is scrolled over its card (WIN-15): right
    /// and down. Not saved.
    scrolled: HashMap<ObjId, (f64, f64)>,
    /// The stacks whose fullscreen is true (WIN-50), each with the rect it
    /// goes back to.
    fullscreen: HashMap<ObjId, String>,
    /// Where scripts scrolled fields to, with a count so a backend does each
    /// once and never undoes the person's own scrolling (SCL-2).
    script_scrolls: HashMap<ObjId, (f64, f64, u64)>,
    scroll_count: u64,
    /// The selected objects, in the order they were selected (SEL-8). Not
    /// saved: a selection is the author's, not part of the stack.
    pub selected: Vec<ObjId>,
    /// Goes up whenever an object may have changed, so that what depends on
    /// the objects is worked out again only then (PUB-2).
    pub revision: u64,
    /// Like `revision`, but never set back, as `unmake` sets that.
    clock: u64,
    /// The `clock` when something may last have changed that other objects'
    /// looks depend on: a group, card, stack, or image, or what is where
    /// (BKD-6).
    pub wide: u64,
    /// How often a group's own color has changed: only what is in the group
    /// may take it (BKD-14).
    pub tints: u64,
    /// Scripted kinds, by lowercase name (PRT-1).
    pub parts: HashMap<String, Rc<PartDef>>,
    /// The built-in kinds' properties, as data (PRT-9).
    pub kinds: KindRegistry,
    /// While importing another program's stack: properties that couldn't
    /// be kept (OXT-10).
    pub import_notes: Option<Vec<String>>,
    /// Whether a saved stack or copy is being put together: its groups keep
    /// the rects they were saved with (GRP-6).
    opening: bool,
    /// The template objects (TPL-1), by kind: `the templateButton` and its
    /// relatives, made when a script first names one. They belong to no
    /// stack; `create` gives a new object what its template set.
    templates: HashMap<ObjKind, ObjId>,
    /// When each button's default was last set to true (BTN-8): the one set
    /// most recently is a card's defaultButton, as in OpenXTalk. Not saved:
    /// a stack just opened goes by layer.
    default_set: HashMap<ObjId, u64>,
    /// The buttons clicked since their stack was opened (BTN-19); not saved.
    visited: HashSet<ObjId>,
    default_seq: u64,
}

/// The kinds that have a template object (TPL-1), by the word after
/// `template`: one for each built-in kind, `the templateButton`, `the
/// templateGraphic`, ... (`templateBackground` as well, for HyperCard's
/// backgrounds). Kinds written in xTalk, such as player, have none yet.
pub const TEMPLATE_KINDS: &[(&str, ObjKind)] = &[
    ("stack", ObjKind::Stack),
    ("background", ObjKind::Background),
    ("card", ObjKind::Card),
    ("group", ObjKind::Group),
    ("button", ObjKind::Button),
    ("field", ObjKind::Field),
    ("scrollbar", ObjKind::Scrollbar),
    ("graphic", ObjKind::Graphic),
    ("image", ObjKind::Image),
    ("audioClip", ObjKind::AudioClip),
    ("videoClip", ObjKind::VideoClip),
];

/// The kind of `templateButton` and its relatives, by name, any case.
pub fn template_kind(word: &str) -> Option<ObjKind> {
    let rest = word
        .get(..8)?
        .eq_ignore_ascii_case("template")
        .then(|| &word[8..])?;
    TEMPLATE_KINDS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(rest))
        .map(|(_, kind)| *kind)
}

/// A graphic's line property (GRC-31), checked: the one that is kept, and
/// its value.
fn line_style(key: &str, value: &str) -> Result<(&'static str, String), XtError> {
    let word = value.trim().to_lowercase();
    let wrong = |what: &str| Err(XtError::new(format!("{what}, not \"{value}\"")));
    match key {
        "capstyle" if matches!(word.as_str(), "round" | "butt" | "square") => {
            Ok(("capstyle", word))
        }
        "capstyle" => wrong("The capStyle is round, butt, or square"),
        "joinstyle" if matches!(word.as_str(), "round" | "bevel" | "miter") => {
            Ok(("joinstyle", word))
        }
        "joinstyle" => wrong("The joinStyle is round, bevel, or miter"),
        "roundends" => match word.as_str() {
            "true" => Ok(("capstyle", "round".to_string())),
            "false" => Ok(("capstyle", "butt".to_string())),
            _ => wrong("The roundEnds is true or false"),
        },
        "miterlimit" => match word.parse::<f64>() {
            // Less than 1 is 1, as observed in OXT-Beyond (2026-12-20).
            Ok(n) if n.is_finite() => Ok(("miterlimit", format_number(n.max(1.0)))),
            _ => wrong("The miterLimit is a number of line widths, 1 or more"),
        },
        _ => {
            let lengths: Option<Vec<String>> = match word.as_str() {
                "" => Some(Vec::new()),
                _ => word
                    .split(',')
                    .map(|n| n.trim().parse::<f64>().ok())
                    .map(|n| n.filter(|n| n.is_finite() && *n >= 0.0).map(format_number))
                    .collect(),
            };
            match lengths {
                // Nothing but zeros is a solid line, as there.
                Some(lengths) if lengths.iter().all(|n| n == "0") => Ok(("dashes", String::new())),
                Some(lengths) => Ok(("dashes", lengths.join(","))),
                None => wrong("The dashes are lengths in pixels, 0 or more, with commas between"),
            }
        }
    }
}

/// How a template is written: `the templateButton`.
fn template_text(kind: ObjKind) -> String {
    let name = TEMPLATE_KINDS
        .iter()
        .find(|(_, k)| *k == kind)
        .map_or("", |(n, _)| n);
    let mut chars = name.chars();
    let cap: String = chars
        .next()
        .map(|c| c.to_ascii_uppercase())
        .into_iter()
        .chain(chars)
        .collect();
    format!("the template{cap}")
}

/// The properties of each built-in kind as data (PRT-9): name, default,
/// and type, the same declarations a part definition makes. The standard
/// library fills it from its `part ... end part` definitions
/// (`stdlib/parts.xt`, PRT-10); without the library it is empty, and the
/// kinds have no properties of their own (5.10).
#[derive(Default, Clone)]
pub struct KindRegistry {
    props: HashMap<ObjKind, Rc<[PropDecl]>>,
    /// The messages each built-in kind declares (PRT-16), as written.
    messages: HashMap<ObjKind, Vec<String>>,
}

impl KindRegistry {
    /// PRT-17: give every control kind the generic part's properties (the
    /// base set every control has, as OXT's controls and a widget of no
    /// kind share), before its own; a kind's own declaration of the same
    /// name wins, with its default. Called once the library has defined
    /// every kind.
    pub fn inherit_from_part(&mut self) {
        let Some(base) = self.props.get(&ObjKind::Part).cloned() else {
            return;
        };
        for (kind, own) in self.props.iter_mut() {
            if *kind == ObjKind::Part || !(is_control(*kind) || *kind == ObjKind::Background) {
                continue;
            }
            let mut merged: Vec<PropDecl> = base
                .iter()
                .map(|b| own.iter().find(|o| o.name == b.name).unwrap_or(b).clone())
                .collect();
            merged.extend(
                own.iter()
                    .filter(|o| !base.iter().any(|b| b.name == o.name))
                    .cloned(),
            );
            *own = Rc::from(merged);
        }
    }

    /// Give a kind the messages its instances receive, replacing what it
    /// had (PRT-16).
    pub fn define_messages(&mut self, kind: ObjKind, messages: Vec<String>) {
        self.messages.insert(kind, messages);
    }

    /// The messages a built-in kind's objects receive (PRT-16): for a
    /// control or a card, first those of the generic `part` kind (the
    /// mouse, keys, dragging, focus), then the kind's own; for others,
    /// their own. No name twice, ignoring case.
    pub fn messages(&self, kind: ObjKind) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let inherits = kind != ObjKind::Part
            && (is_control(kind) || matches!(kind, ObjKind::Card | ObjKind::Background));
        let lists = inherits
            .then(|| self.messages.get(&ObjKind::Part))
            .flatten()
            .into_iter()
            .chain(self.messages.get(&kind));
        for list in lists {
            for m in list {
                if !out.iter().any(|o| o.eq_ignore_ascii_case(m)) {
                    out.push(m.clone());
                }
            }
        }
        out
    }

    /// Give a kind its properties, replacing what it had.
    pub fn define(&mut self, kind: ObjKind, props: Vec<PropDecl>) {
        self.props.insert(kind, Rc::from(props));
    }

    /// Every property name of every kind, lowercase.
    pub fn all_names(&self) -> Vec<String> {
        self.props
            .values()
            .flat_map(|p| p.iter().map(|d| d.name.clone()).collect::<Vec<_>>())
            .collect()
    }

    /// A kind's own properties, in declaration order.
    pub fn props(&self, kind: ObjKind) -> Rc<[PropDecl]> {
        self.props
            .get(&kind)
            .cloned()
            .unwrap_or_else(|| Rc::from(Vec::new()))
    }

    /// One of a kind's own properties.
    pub fn decl(&self, kind: ObjKind, key: &str) -> Option<PropDecl> {
        self.props
            .get(&kind)?
            .iter()
            .find(|d| d.name == key)
            .cloned()
    }

    /// Is `key` a built-in property of this kind, which only holds text?
    /// Whether any kind declares a property by this name.
    fn is_known(&self, key: &str) -> bool {
        self.props.values().any(|p| p.iter().any(|d| d.name == key))
    }

    /// The ones every object has, the rect and its parts, the colors, and
    /// the kind's own.
    pub fn is_builtin(&self, kind: ObjKind, key: &str) -> bool {
        matches!(
            key,
            "name"
                | "script"
                | "id"
                | "number"
                | "layer"
                | "owner"
                | "mainstack"
                | "substacks"
                | "filename"
                | "rect"
                | "left"
                | "top"
                | "right"
                | "bottom"
                | "width"
                | "height"
                | "loc"
                | "location"
                | "topleft"
                | "topright"
                | "bottomleft"
                | "bottomright"
        ) || self.decl(kind, key).is_some()
            || is_color_prop(kind, key)
            || is_pattern_prop(kind, key)
    }
}

/// A control taken out of its card, to be put back (EDM-10): where it was in
/// each list that held it, and the ids of what it holds.
#[derive(Debug)]
pub struct SetAside {
    pub id: ObjId,
    stack: ObjId,
    places: Vec<(ObjId, usize)>,
    ids: Vec<(i64, ObjId)>,
}

/// The stack modes this engine knows (WIN-2); the last three show a stack
/// as a menu (MNU-28).
pub const MODES: &[&str] = &[
    "toplevel", "modeless", "palette", "modal", "pulldown", "popup", "option",
];

/// Is a stack in this mode shown as a menu (MNU-28)?
pub fn is_menu_mode(mode: &str) -> bool {
    matches!(mode, "pulldown" | "popup" | "option")
}

// ----- kinds and prototypes -------------------------------------------------

pub fn kind_name(kind: ObjKind) -> &'static str {
    match kind {
        ObjKind::Stack => "stack",
        ObjKind::Background => "background",
        ObjKind::Card => "card",
        ObjKind::Group => "group",
        ObjKind::Button => "button",
        ObjKind::Field => "field",
        ObjKind::Scrollbar => "scrollbar",
        ObjKind::Image => "image",
        ObjKind::Graphic => "graphic",
        ObjKind::Part => "part",
        ObjKind::AudioClip => "audioClip",
        ObjKind::VideoClip => "videoClip",
    }
}

/// Is this kind a control: something that sits on a card, a background, or
/// in a group? These are the kinds the generic `part` matches (OBJ-13).
pub fn is_control(kind: ObjKind) -> bool {
    matches!(
        kind,
        ObjKind::Group
            | ObjKind::Button
            | ObjKind::Field
            | ObjKind::Scrollbar
            | ObjKind::Image
            | ObjKind::Graphic
            | ObjKind::Part
    )
}

/// Resource objects belong to a stack and are not drawn (OBJ-14).
pub fn is_resource(kind: ObjKind) -> bool {
    matches!(kind, ObjKind::AudioClip | ObjKind::VideoClip)
}

/// Does an object of kind `actual` answer to a reference of kind `wanted`?
/// A reference to `part 2` finds a button as well as a plain part.
pub fn kind_matches(wanted: ObjKind, actual: ObjKind) -> bool {
    wanted == actual
        || (wanted == ObjKind::Part && (is_control(actual) || actual == ObjKind::Background))
        // A background is a group too (OBJ-33).
        || (wanted == ObjKind::Group && actual == ObjKind::Background)
}

/// Whether an object has a `layer` (OBJ-36).
fn has_layer(kind: ObjKind) -> bool {
    is_control(kind) || matches!(kind, ObjKind::Background | ObjKind::Card)
}

/// A group, or a background, which is a group whose `backgroundBehavior` is
/// true (OBJ-33).
pub fn is_group(kind: ObjKind) -> bool {
    matches!(kind, ObjKind::Group | ObjKind::Background)
}

/// The icons a button can have (ICN-1): the plain one, and one for each
/// state; the last while the pointer is over it (BTN-9).
pub const ICONS: [&str; 6] = [
    "icon",
    "armedicon",
    "hiliteicon",
    "disabledicon",
    "visitedicon",
    "hovericon",
];

/// The kind of a marked card (MRK-1), as `is_part` and the parser know it.
pub const MARKED: &str = "marked card";

/// Recognize a kind of object by its name. Returns the kind and whether the
/// word was a plural. Short forms such as `btn` and `cd` are accepted. The
/// words come from the standard library's part definitions (PRT-12), read
/// once from their first lines.
pub fn kind_of_word(word: &str) -> Option<(ObjKind, bool)> {
    static WORDS: std::sync::OnceLock<HashMap<String, (ObjKind, bool)>> =
        std::sync::OnceLock::new();
    WORDS
        .get_or_init(|| kind_words(crate::stdlib::PARTS))
        .get(&word.to_lowercase())
        .copied()
}

/// Every built-in kind, for finding one by its name.
const ALL_KINDS: [ObjKind; 12] = [
    ObjKind::Stack,
    ObjKind::Background,
    ObjKind::Card,
    ObjKind::Group,
    ObjKind::Button,
    ObjKind::Field,
    ObjKind::Scrollbar,
    ObjKind::Image,
    ObjKind::Graphic,
    ObjKind::Part,
    ObjKind::AudioClip,
    ObjKind::VideoClip,
];

/// The words for each built-in kind (PRT-12), from lines such as `part
/// card plural cards, cds synonyms cd`. Read without the parser, which
/// itself asks which words are kinds. Lines for kinds that aren't built in
/// (player, browser) are skipped: those are scripted kinds.
fn kind_words(source: &str) -> HashMap<String, (ObjKind, bool)> {
    let mut words = HashMap::new();
    for line in source.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("part ") else {
            continue;
        };
        let parts: Vec<String> = rest
            .replace(',', " ")
            .split_whitespace()
            .map(str::to_lowercase)
            .collect();
        let Some(kind) = parts.first().and_then(|name| {
            ALL_KINDS
                .into_iter()
                .find(|k| kind_name(*k).eq_ignore_ascii_case(name))
        }) else {
            continue;
        };
        words.insert(parts[0].clone(), (kind, false));
        let mut plural = false;
        for word in &parts[1..] {
            match word.as_str() {
                "plural" => plural = true,
                "synonyms" => plural = false,
                "extends" => break,
                w => {
                    words.insert(w.to_string(), (kind, plural));
                }
            }
        }
    }
    words
}

/// MRG-3 (observed in OXT-Beyond 9.7.1, 2027-01-01; its Dictionary says
/// 20): the margins a field gets from `wideMargins`, and the least left one
/// that makes it true.
const WIDE_MARGIN: f64 = 14.0;

/// MRG-1: the margin of each side, in the order `the margins` lists them.
pub(crate) const MARGIN_PROPS: [&str; 4] =
    ["leftmargin", "topmargin", "rightmargin", "bottommargin"];

/// Is this one of the engine's properties that no kind declares: a gradient
/// (GRD-1), a graphic effect (FX-1), or a pixel number (CLR-7)?
fn is_engines(key: &str) -> bool {
    let gradient = |graphic| crate::gradients::stored_name(graphic, key).is_some();
    gradient(true)
        || gradient(false)
        || crate::graphic_effects::is_effect(key)
        || pixel_color(key).is_some()
}

/// The color properties every visible part has (CLR-5, 5.25), as in
/// LiveCode. They are not in the prototype tables: unset means *inherit*,
/// so a color is stored only once a script sets one.
pub const COLOR_PROPS: [&str; 8] = [
    "forecolor",
    "backcolor",
    "hilitecolor",
    "bordercolor",
    "topcolor",
    "bottomcolor",
    "shadowcolor",
    "focuscolor",
];

/// The pattern of each color slot (PAT-1), in the same order: the id of an
/// image, drawn over and over in place of the color.
pub const PATTERN_PROPS: [&str; 8] = [
    "forepattern",
    "backpattern",
    "hilitepattern",
    "borderpattern",
    "toppattern",
    "bottompattern",
    "shadowpattern",
    "focuspattern",
];

fn is_pattern_prop(kind: ObjKind, key: &str) -> bool {
    has_colors(kind) && PATTERN_PROPS.contains(&key)
}

/// A pattern as it is kept (PAT-1), as observed in OXT-Beyond
/// (2026-12-20): a whole number, and empty for 0 or less.
fn pattern_number(text: &str) -> Result<String, XtError> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(String::new());
    }
    match text.parse::<f64>() {
        Ok(n) if n.round() < 1.0 => Ok(String::new()),
        Ok(n) if n <= f64::from(u32::MAX) => Ok(format_number(n.round())),
        _ => Err(XtError::new(format!(
            "A pattern is the id of an image, not \"{text}\""
        ))),
    }
}

/// The same colors as numbers (CLR-7), in the same order: `the
/// backPixel` is `the backColor` as red * 65536 + green * 256 + blue, as
/// OpenXTalk gives it on a 24-bit screen (observed in OXT-Beyond,
/// 2026-12-17, reading each color name's backPixel). Its dictionary
/// describes the 8-bit meaning, an index into a color table, which no
/// screen uses now.
pub const PIXEL_PROPS: [&str; 8] = [
    "forepixel",
    "backpixel",
    "hilitepixel",
    "borderpixel",
    "toppixel",
    "bottompixel",
    "shadowpixel",
    "focuspixel",
];

/// The color a pixel property stands for: `backpixel` is `backcolor`.
pub fn pixel_color(key: &str) -> Option<&'static str> {
    PIXEL_PROPS
        .iter()
        .position(|p| *p == key)
        .map(|i| COLOR_PROPS[i])
}

/// The same colors as an IDE shows their names (IDE-5).
const COLOR_NAMES: [&str; 8] = [
    "foreColor",
    "backColor",
    "hiliteColor",
    "borderColor",
    "topColor",
    "bottomColor",
    "shadowColor",
    "focusColor",
];

/// A field's tab stops (TBL-1), as positions from its left edge: whole
/// numbers 1 or more, by commas. A stop less than the one before is
/// measured from it, so "20,100,30" is 20, 100 and 130, as OpenXTalk
/// reads them. Empty for none.
pub fn tab_stops(text: &str) -> Result<Vec<i64>, XtError> {
    let mut stops: Vec<i64> = Vec::new();
    for item in text.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        let n = match item.parse::<f64>() {
            Ok(n) if n >= 1.0 => n.round() as i64,
            _ => {
                return Err(XtError::new(format!(
                    "The tabStops are pixels from the field's left, such as 100,200, not \"{item}\""
                )))
            }
        };
        let last = stops.last().copied().unwrap_or(0);
        stops.push(if n <= last { last + n } else { n });
    }
    Ok(stops)
}

/// A list field's chosen lines (LFD-2): line numbers by commas (or on
/// lines), each 1 or more, in order and once each; empty for none.
pub fn hilited_lines(text: &str) -> Result<Vec<usize>, XtError> {
    let mut lines = Vec::new();
    for item in text
        .split([',', '\n'])
        .map(str::trim)
        .filter(|t| !t.is_empty())
    {
        match item.parse::<usize>() {
            Ok(n) if n >= 1 => lines.push(n),
            _ => {
                return Err(XtError::new(format!(
                    "The hilitedLine is line numbers, such as 1,4, not \"{item}\""
                )))
            }
        }
    }
    lines.sort_unstable();
    lines.dedup();
    Ok(lines)
}

/// The canonical name of a property, from a lowercase name: synonyms that
/// xTalk scripts commonly use become the one name the engine stores
/// (PRP-8). As remembered from LiveCode's and HyperTalk's documentation;
/// check against OXT's. British spellings (`colour`) are accepted for every
/// color.
pub fn canonical_prop(key: &str) -> String {
    // `colour` only within the color names, so a custom property such as
    // `myColour` keeps its own name.
    let american = key.replace("colour", "color");
    let canonical = match american.as_str() {
        "foregroundcolor" | "textcolor" => "forecolor",
        // SYN-9: SuperTalk's names for a line's and a shape's colors, and
        // OpenXTalk's for an object's pen and a graphic's markers, as
        // OXT-Beyond maps them (2027-01-01). The penBack, which does nothing
        // there, is the borderColor, as its Dictionary explains it
        // (maintainer: a synonym, not a stub).
        "penfore" | "pencolor" => "forecolor",
        "penback" | "markerfillcolor" => "bordercolor",
        "fillfore" | "brushcolor" => "backcolor",
        "markercolor" => "hilitecolor",
        "penpat" | "penpattern" => "forepattern",
        "penwidth" | "penheight" => "linesize",
        // BTN-21: HyperCard's name, and MetaCard's.
        "labelwidth" => "titlewidth",
        // PRP-14: OpenXTalk's dictionary gives userProperties as a synonym.
        "userproperties" => "customkeys",
        // BHV-1: parentScript is OpenXTalk's old name for the behavior.
        "parentscript" => "behavior",
        "backgroundcolor" => "backcolor",
        // PAT-1: OpenXTalk's names for the patterns.
        "foregroundpattern" | "textpattern" | "thumbpattern" => "forepattern",
        "backgroundpattern" | "fillpat" | "brushpattern" => "backpattern",
        "markerpattern" | "thirdpattern" => "hilitepattern",
        // CLR-7: OpenXTalk's names for the pixels, the ordinals included.
        "foregroundpixel" | "firstpixel" => "forepixel",
        "backgroundpixel" | "secondpixel" => "backpixel",
        "thirdpixel" => "hilitepixel",
        "fourthpixel" => "borderpixel",
        "fifthpixel" => "toppixel",
        "sixthpixel" => "bottompixel",
        "seventhpixel" => "shadowpixel",
        "eighthpixel" => "focuspixel",
        "highlightcolor" | "highlitecolor" => "hilitecolor",
        "highlight" | "highlighted" | "hilited" | "highlite" | "hilight" | "hilighted"
        | "highlited" => "hilite",
        // List fields (LFD-1), HyperCard 2.2's names and LiveCode's.
        "autoselect" => "listbehavior",
        "multiplelines" => "multiplehilites",
        "hilitedlines" => "hilitedline",
        // MediaTalk's names for table fields (TBL-5).
        "multihilite" => "multiplehilites",
        "hilitedrows" => "hilitedline",
        "rowheight" => "textheight",
        "autohilight" => "autohilite",
        // OpenXTalk's short forms (SYN-4), each in its `the propertyNames`
        // (OXT-Beyond, 2026-12-23), to the name libreXTalk keeps.
        "lockloc" => "locklocation",
        // CLR-23: the lines of `the colors`, one by one, and hilitedIcon.
        "firstcolor" => COLOR_PROPS[0],
        "secondcolor" => COLOR_PROPS[1],
        "thirdcolor" => COLOR_PROPS[2],
        "fourthcolor" => COLOR_PROPS[3],
        "fifthcolor" => COLOR_PROPS[4],
        "sixthcolor" => COLOR_PROPS[5],
        "seventhcolor" => COLOR_PROPS[6],
        "eighthcolor" => COLOR_PROPS[7],
        "hilitedicon" => "hiliteicon",
        "vis" => "visible",
        "inv" => "invisible",
        "botleft" => "bottomleft",
        "botright" => "bottomright",
        "rectangle" => "rect",
        "num" => "number",
        "acceleratorkey" => "accelkey",
        "acceleratortext" => "acceltext",
        "acceleratormodifiers" => "accelmods",
        "thumbpos" => "thumbposition",
        "lineinc" => "lineincrement",
        "pageinc" => "pageincrement",
        "wmplace" => "windowmanagerplace",
        "bgbehavior" => "backgroundbehavior",
        // A graphic's filled (and its synonym showFill) is its opaque, as in
        // OpenXTalk (GRC-30); the global `the filled` is the paint tools'.
        "filled" | "showfill" => "opaque",
        "mark" => "marked",
        k if COLOR_PROPS.contains(&k) || PIXEL_PROPS.contains(&k) => k,
        _ => return key.to_string(),
    };
    canonical.to_string()
}

/// Another name that only some kinds have, so that others can keep a custom
/// property called that (SYN-8, GRC-32; observed in OXT-Beyond, 2026-12-26):
/// `title` for the label, `roundWidth` and `roundHeight` for a graphic's
/// roundRadius, `collapseBox` and `zoomBox` for a stack's boxes.
fn kinds_synonym(kind: ObjKind, key: &str) -> Option<&'static str> {
    use ObjKind::*;
    Some(match key {
        "title" if is_group(kind) || matches!(kind, Stack | Button | Graphic) => "label",
        "roundwidth" | "roundheight" if kind == Graphic => "roundradius",
        "collapsebox" if kind == Stack => "minimizebox",
        "zoombox" if kind == Stack => "maximizebox",
        _ => return None,
    })
}

/// The part of a stack's decorations that `closeBox` and its like say is
/// there (WIN-49).
fn box_of(key: &str) -> Option<&'static str> {
    match key {
        "closebox" => Some("close"),
        "minimizebox" => Some("minimize"),
        "maximizebox" => Some("maximize"),
        // WIN-54, as OpenXTalk's Dictionary says.
        "systemwindow" => Some("system"),
        _ => None,
    }
}

/// What a stack's decorations hold; "default" is all of them, as OpenXTalk
/// spells them out once a box is changed.
fn decorations_list(text: &str) -> Vec<String> {
    let text = match text.trim().to_lowercase() {
        t if t == "default" => "title,menu,minimize,maximize,close".to_string(),
        t => t,
    };
    text.split(',')
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty())
        .collect()
}

/// TXT-6: the property whose text a `unicode...` one gives as UTF-16, for
/// the kinds that have it (observed in OXT-Beyond, 2026-12-25).
fn utf16_of(kind: ObjKind, key: &str) -> Option<&'static str> {
    use ObjKind::*;
    let group = is_group(kind);
    Some(match key {
        "unicodetext" if matches!(kind, Button | Field | Graphic) => "text",
        "unicodeplaintext" if kind == Field => "text",
        "unicodelabel" | "unicodetitle" if group || matches!(kind, Stack | Button | Graphic) => {
            "label"
        }
        "unicodetooltip" if is_control(kind) || group => "tooltip",
        _ => return None,
    })
}

/// Every built-in property name, lowercase, for the dictionary's coverage
/// check (DIC-2): the prototype properties of every kind, the common and
/// rect-derived ones, the colors, and the computed ones.
pub fn property_names() -> Vec<String> {
    let mut names = base_property_names();
    // The kinds' own properties, from the standard library (PRT-10).
    names.extend(crate::stdlib::kinds().all_names());
    names.sort_unstable();
    names.dedup();
    names
}

/// The properties every script knows, for the parser (EXP-7), without
/// parsing anything: the built-in kinds' own come from the `property`
/// lines of their definitions in the standard library, read as text, as
/// `kind_of_word` reads the kinds. Parsing the library here would ask the
/// parser, while the library is being parsed, which words are properties:
/// the table it is building, which then waits for itself forever (a
/// library handler with `item i of x` did that, 2026-12-17).
pub fn property_names_for_parsing() -> Vec<String> {
    let mut names = base_property_names();
    let mut built_in = false;
    for line in crate::stdlib::PARTS.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("part ") {
            let name = rest.split_whitespace().next().unwrap_or("");
            built_in = ALL_KINDS
                .into_iter()
                .any(|k| kind_name(k).eq_ignore_ascii_case(name));
        } else if let Some(rest) = line.strip_prefix("property ").filter(|_| built_in) {
            if let Some(name) = rest.split_whitespace().next() {
                names.push(name.to_lowercase());
            }
        }
    }
    names.sort_unstable();
    names.dedup();
    names
}

/// The properties the engine itself keeps, and the color ones.
fn base_property_names() -> Vec<String> {
    let mut names: Vec<String> = [
        "xtpropertyinfo",
        "cardnames",
        "cardids",
        "title",
        "roundwidth",
        "roundheight",
        "collapsebox",
        "zoombox",
        "closebox",
        "minimizebox",
        "maximizebox",
        "systemwindow",
        "formattedtext",
        "relativepoints",
        "visited",
        "widemargins",
        "unicodetext",
        "unicodeplaintext",
        "unicodelabel",
        "unicodetitle",
        "unicodetooltip",
        "childcontrolnames",
        "childcontrolids",
        "controlnames",
        "controlids",
        "groupnames",
        "groupids",
        "backgroundnames",
        "backgroundids",
        "sharedgroupnames",
        "sharedgroupids",
        "name",
        "id",
        "number",
        "layer",
        "owner",
        "mainstack",
        "substacks",
        "script",
        "left",
        "top",
        "right",
        "bottom",
        "width",
        "height",
        "loc",
        "topleft",
        "topright",
        "bottomleft",
        "bottomright",
        "mode",
        "iconic",
        "selected",
        "properties",
        "formattedwidth",
        "formattedheight",
        "formattedleft",
        "formattedtop",
        "formattedrect",
        "scroll",
        "hscroll",
        "vscroll",
        "hscrollbar",
        "vscrollbar",
        "xhot",
        "yhot",
    ]
    .iter()
    .map(|n| n.to_string())
    .collect();
    names.extend(COLOR_PROPS.iter().map(|n| n.to_string()));
    names.extend(PIXEL_PROPS.iter().map(|n| n.to_string()));
    names.push("colors".to_string());
    names.extend(PATTERN_PROPS.iter().map(|n| n.to_string()));
    names.push("patterns".to_string());
    names
}

/// Does this kind have colors? Every kind that is drawn, or holds parts
/// that are; not the resource kinds (clips).
/// IDE-25: the properties of a kind that `parts.xt` doesn't declare,
/// because the engine works them out or an object has none until it is
/// given one: name, type, choices.
fn undeclared_props(kind: ObjKind) -> &'static [(&'static str, &'static str, &'static str)] {
    match kind {
        ObjKind::Stack => &[
            ("title", "text", ""),
            ("filename", "file", ""),
            ("mainStack", "text", ""),
            ("substacks", "lines", ""),
            ("closeBox", "boolean", ""),
            ("minimizeBox", "boolean", ""),
            ("maximizeBox", "boolean", ""),
            ("systemWindow", "boolean", ""),
            ("iconic", "boolean", ""),
            ("textFont", "text", ""),
            ("textSize", "text", ""),
            ("textStyle", "text", ""),
        ],
        ObjKind::Card => &[
            ("textFont", "text", ""),
            ("textSize", "text", ""),
            ("textStyle", "text", ""),
        ],
        ObjKind::Group | ObjKind::Background => &[
            ("label", "text", ""),
            ("textFont", "text", ""),
            ("textSize", "text", ""),
            ("textStyle", "text", ""),
            ("backgroundBehavior", "boolean", ""),
            ("sharedBehavior", "boolean", ""),
            ("radioBehavior", "boolean", ""),
            ("tabGroupBehavior", "boolean", ""),
            ("hilitedButton", "integer", ""),
            ("clipsToRect", "boolean", ""),
            ("boundingRect", "text", ""),
            ("hScroll", "integer", ""),
            ("vScroll", "integer", ""),
            ("unboundedHScroll", "boolean", ""),
            ("unboundedVScroll", "boolean", ""),
        ],
        ObjKind::Button => &[
            ("text", "lines", ""),
            ("textStyle", "text", ""),
            ("textAlign", "text", "left,center,right"),
            ("default", "boolean", ""),
            ("visited", "boolean", ""),
        ],
        ObjKind::Field => &[
            ("htmlText", "lines", ""),
            ("wideMargins", "boolean", ""),
            ("hScrollbar", "boolean", ""),
            ("vScrollbar", "boolean", ""),
            ("hScroll", "integer", ""),
            ("vScroll", "integer", ""),
        ],
        ObjKind::Graphic => &[
            ("label", "text", ""),
            ("filled", "boolean", ""),
            ("relativePoints", "lines", ""),
        ],
        ObjKind::AudioClip | ObjKind::VideoClip => &[("text", "data", "")],
        _ => &[],
    }
}

/// IDE-25: a property that is only read: the engine or the backend tells
/// it, and a script that sets it gets an error or changes nothing.
fn is_reported(kind: ObjKind, key: &str) -> bool {
    match key {
        "id" | "substacks" => true,
        "filename" => kind == ObjKind::Stack,
        "orientation" => kind == ObjKind::Scrollbar,
        "framecount" | "paintcompression" => kind == ObjKind::Image,
        // Told by the player's backend as its media loads (PLY-7).
        "duration" | "loadedtime" | "mediatypes" | "trackcount" => true,
        _ => false,
    }
}

/// IDE-25: the type an inspector is told, where it says more than the
/// declaration: a file to choose, bytes that aren't text, and text of
/// several lines.
fn shown_type<'a>(kind: ObjKind, key: &str, ty: &'a str) -> &'a str {
    if ty != "text" {
        return ty;
    }
    match key {
        "filename" => "file",
        "text" if kind == ObjKind::Image => "data",
        "text" | "points" | "markerpoints" | "svgpath" | "svgxml" | "stackfiles" | "callbacks"
        | "colnames" | "tooltip" => "lines",
        _ => ty,
    }
}

pub fn has_colors(kind: ObjKind) -> bool {
    !matches!(kind, ObjKind::AudioClip | ObjKind::VideoClip)
}

fn is_color_prop(kind: ObjKind, key: &str) -> bool {
    has_colors(kind) && (COLOR_PROPS.contains(&key) || PIXEL_PROPS.contains(&key))
}

/// A color as its pixel number (CLR-7): empty for empty or none.
fn color_pixel(color: &str) -> String {
    match crate::color::parse(color) {
        Ok(Some(c)) => {
            let n = |v: f64| crate::color::Color::channel(v, 255);
            (n(c.r) * 65536 + n(c.g) * 256 + n(c.b)).to_string()
        }
        _ => String::new(),
    }
}

/// The properties that hold an image's picture (BIN-8, DRW-3).
fn is_picture(kind: ObjKind, key: &str) -> bool {
    kind == ObjKind::Image && matches!(key, "text" | "svgxml")
}

/// Cards take their size from the stack, and resource objects are not drawn,
/// so neither has a rect.
fn has_rect(kind: ObjKind) -> bool {
    kind != ObjKind::Card && !is_resource(kind)
}

// ----- rectangles -----------------------------------------------------------

pub(crate) fn parse_rect(text: &str) -> Option<[f64; 4]> {
    let parts: Vec<f64> = text
        .split(',')
        .map(|p| p.trim().parse::<f64>())
        .collect::<Result<Vec<f64>, _>>()
        .ok()?;
    if parts.len() == 4 && parts.iter().all(|n| n.is_finite()) {
        Some([parts[0], parts[1], parts[2], parts[3]])
    } else {
        None
    }
}

fn format_rect(r: [f64; 4]) -> String {
    format!(
        "{},{},{},{}",
        format_number(r[0]),
        format_number(r[1]),
        format_number(r[2]),
        format_number(r[3])
    )
}

/// A graphic's points (GRC-2), each `x,y` line mapped from one rect to
/// another: moved by as much as the rect moved, and stretched as it was.
/// Empty lines (breaks between pieces) and lines that aren't points stay.
fn map_points(points: &str, from: [f64; 4], to: [f64; 4]) -> String {
    let scale = |a0: f64, a1: f64, b0: f64, b1: f64, v: f64| {
        if a1 - a0 == 0.0 {
            v - a0 + b0
        } else {
            b0 + (v - a0) * (b1 - b0) / (a1 - a0)
        }
    };
    points
        .lines()
        .map(|line| match parse_point(line) {
            Some((x, y)) => format!(
                "{},{}",
                format_number(scale(from[0], from[2], to[0], to[2], x).round()),
                format_number(scale(from[1], from[3], to[1], to[3], y).round())
            ),
            None => line.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `x,y`, as numbers.
fn parse_point(line: &str) -> Option<(f64, f64)> {
    let (x, y) = line.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

/// The points moved; a line that isn't one (the gap between two shapes)
/// stays as it is.
fn shift_points(points: &str, dx: f64, dy: f64) -> String {
    let lines: Vec<String> = points
        .lines()
        .map(|line| match parse_point(line) {
            Some((x, y)) => format!("{},{}", format_number(x + dx), format_number(y + dy)),
            None => line.to_string(),
        })
        .collect();
    lines.join("\n")
}

/// A property that is a place on the card, moved; none if it isn't one, or
/// its value is none, which is then the setter's to refuse.
fn moved_place(key: &str, kind: Option<ObjKind>, value: &str, dx: f64, dy: f64) -> Option<String> {
    match key.strip_prefix("formatted").unwrap_or(key) {
        "left" | "right" => Some(format_number(value.trim().parse::<f64>().ok()? + dx)),
        "top" | "bottom" => Some(format_number(value.trim().parse::<f64>().ok()? + dy)),
        "rect" => {
            let [l, t, r, b] = parse_rect(value)?;
            Some(format_rect([l + dx, t + dy, r + dx, b + dy]))
        }
        "loc" | "location" | "topleft" | "topright" | "bottomleft" | "bottomright" => {
            let (x, y) = parse_point(value)?;
            Some(format!(
                "{},{}",
                format_number(x + dx),
                format_number(y + dy)
            ))
        }
        "points" if kind == Some(ObjKind::Graphic) => Some(shift_points(value, dx, dy)),
        _ => None,
    }
}

/// The rect around a graphic's points, with room for half the line on
/// each side (GRC-2); `None` when there are no points.
fn points_rect(points: &str, line_size: f64) -> Option<[f64; 4]> {
    let pts: Vec<(f64, f64)> = points.lines().filter_map(parse_point).collect();
    if pts.is_empty() {
        return None;
    }
    let half = (line_size / 2.0).ceil().max(0.0);
    let min_x = pts.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let min_y = pts.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let max_x = pts.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let max_y = pts.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    Some([min_x - half, min_y - half, max_x + half, max_y + half])
}

/// The rect, and the properties worked out from it (OBJ-40).
pub fn is_rect_key(key: &str) -> bool {
    matches!(
        key,
        "rect"
            | "left"
            | "top"
            | "right"
            | "bottom"
            | "width"
            | "height"
            | "loc"
            | "location"
            | "topleft"
            | "topright"
            | "bottomleft"
            | "bottomright"
    )
}

/// The point of a rectangle that a property names: its center or a corner.
fn rect_point(key: &str, [l, t, r, b]: [f64; 4]) -> Option<(f64, f64)> {
    match key {
        "loc" | "location" => Some(((l + r) / 2.0, (t + b) / 2.0)),
        "topleft" => Some((l, t)),
        "topright" => Some((r, t)),
        "bottomleft" => Some((l, b)),
        "bottomright" => Some((r, b)),
        _ => None,
    }
}

/// A rect, or a property worked out from it, with a frame around it: how far
/// the frame reaches past each side (WIN-16).
pub fn framed_rect(rect: &str, frame: &str, key: &str) -> String {
    let Some([l, t, r, b]) = parse_rect(rect) else {
        return String::new();
    };
    let f = parse_rect(frame).unwrap_or_default();
    let framed = format_rect([l - f[0], t - f[1], r + f[2], b + f[3]]);
    rect_part(&framed, key).unwrap_or(framed)
}

/// A computed property of a rectangle, such as its width.
fn rect_part(rect: &str, key: &str) -> Option<String> {
    let [l, t, r, b] = parse_rect(rect)?;
    match key {
        "left" => Some(format_number(l)),
        "top" => Some(format_number(t)),
        "right" => Some(format_number(r)),
        "bottom" => Some(format_number(b)),
        "width" => Some(format_number(r - l)),
        "height" => Some(format_number(b - t)),
        _ => rect_point(key, [l, t, r, b])
            .map(|(x, y)| format!("{},{}", format_number(x), format_number(y))),
    }
}

/// The rectangle after setting one of its parts. Moving a side moves the
/// whole rectangle. Setting the width or height keeps the top left corner.
fn changed_rect(key: &str, [l, t, r, b]: [f64; 4], value: &str) -> Result<[f64; 4], XtError> {
    // Setting the center or a corner moves the whole rectangle there.
    if let Some((from_x, from_y)) = rect_point(key, [l, t, r, b]) {
        let parts: Vec<&str> = value.split(',').collect();
        if parts.len() != 2 {
            return Err(XtError::new("Expected two numbers, like 100,80"));
        }
        let (dx, dy) = (to_number(parts[0])? - from_x, to_number(parts[1])? - from_y);
        return Ok([l + dx, t + dy, r + dx, b + dy]);
    }
    match key {
        "rect" => parse_rect(value)
            .ok_or_else(|| XtError::new("Expected four numbers, like 10,20,110,60")),
        _ => {
            let n = to_number(value)?;
            Ok(match key {
                "left" => [n, t, r + (n - l), b],
                "top" => [l, n, r, b + (n - t)],
                "right" => [l + (n - r), t, n, b],
                "bottom" => [l, t + (n - b), r, n],
                "width" => [l, t, l + n, b],
                _ => [l, t, r, t + n], // height
            })
        }
    }
}

// ----- stacks as plain trees ------------------------------------------------

/// One object of a stack, with everything a stack file needs to keep, as
/// plain data (SFM-1). This is the bridge between the object model and the
/// stack file formats: the engine turns a stack into a tree when saving and
/// a tree into a stack when opening, and each file format reads and writes
/// trees. The engine never sees file bytes, and the formats never see the
/// engine's arena.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PartNode {
    /// The kind's name, as scripts write it: `stack`, `button`, `audioClip`.
    pub kind: String,
    pub id: i64,
    /// Properties that differ from the kind's defaults, sorted by name, with
    /// lowercase names. The name is here when it is not empty. The script is
    /// kept apart, and computed properties (`width`, `number`) are left out.
    /// Built-in properties are text; a custom property may be an array.
    pub props: Vec<(String, Value)>,
    pub script: String,
    /// For a card: the id of the background at its back. Other shared groups
    /// on it are among its children, as nodes of the kind `PLACED`.
    pub background: Option<i64>,
    /// For a card: what it keeps for the controls of its background (OBJ-32),
    /// as (the control's id, `text`, `htmltext`, or `hilite`, the value),
    /// sorted by id.
    pub own: Vec<(i64, String, Value)>,
    /// The scripted kind of an instance (PRT-6): `Counter`. `kind` is the
    /// built-in kind it extends.
    pub part: Option<String>,
    /// For a stack: copies of the part files its instances use (PRT-8),
    /// as (file name, source), sorted by name, so it opens where the
    /// files are not.
    pub part_files: Vec<(String, String)>,
    /// For a stack read from another program's file: what the import
    /// couldn't keep (OXT-4). Shown in `the result`; never saved.
    pub notes: Vec<String>,
    /// For a stack read from another program's file (OXT-6): scripts that
    /// don't compile in libreXTalk are kept as text and noted, instead of
    /// the stack not opening.
    pub imported: bool,
    pub children: Vec<PartNode>,
}

impl PartNode {
    /// Give the object with this id, this one or one in it, a property.
    pub(crate) fn put_inside(&mut self, id: i64, name: &str, value: Value) {
        if self.id == id {
            self.props.push((name.to_string(), value));
            return;
        }
        for child in &mut self.children {
            child.put_inside(id, name, value.clone());
        }
    }
}

/// What `copy` keeps of an object (CPY-2): its tree, the shared groups a card
/// shows, and the stack it is from.
#[derive(Clone)]
pub struct Copied {
    node: PartNode,
    groups: Vec<PartNode>,
    /// None for one copied in another program.
    from: Option<ObjId>,
}

impl Copied {
    /// An object another program copied (CPY-9), from no stack here.
    pub fn from_elsewhere(node: PartNode) -> Copied {
        Copied {
            node,
            groups: Vec::new(),
            from: None,
        }
    }

    pub fn is_card(&self) -> bool {
        self.node.kind.eq_ignore_ascii_case("card")
    }

    /// The object on its own, for another program (CPY-11): a card with the
    /// shared groups it shows in their places, holding what it keeps for
    /// their controls.
    fn whole(&self) -> PartNode {
        let mut node = self.node.clone();
        let shared = |id: i64| self.groups.iter().find(|g| g.id == id).cloned();
        for child in &mut node.children {
            if child.kind == PLACED {
                *child = shared(child.id).unwrap_or_default();
            }
        }
        if let Some(back) = node.background.take().and_then(shared) {
            node.children.insert(0, back);
        }
        for (id, prop, value) in std::mem::take(&mut node.own) {
            for child in &mut node.children {
                keep_own(child, id, &prop, &value);
            }
        }
        node
    }
}

/// Give the control with this id what a card keeps for it (OBJ-32).
fn keep_own(node: &mut PartNode, id: i64, prop: &str, value: &Value) {
    if node.id == id {
        node.props.retain(|(k, _)| {
            k != prop && (prop == "hilite" || !matches!(k.as_str(), "text" | "htmltext"))
        });
        node.props.push((prop.to_string(), value.clone()));
    }
    for child in &mut node.children {
        keep_own(child, id, prop, value);
    }
}

/// Can an object of kind `child` live directly inside one of kind `parent`?
fn may_contain(parent: ObjKind, child: ObjKind) -> bool {
    match parent {
        ObjKind::Stack => is_group(child) || child == ObjKind::Card || is_resource(child),
        ObjKind::Card | ObjKind::Background | ObjKind::Group => is_control(child),
        _ => false,
    }
}

impl World {
    /// Is `key` a custom property of this object: one a script made up,
    /// not built in or computed? Only these go to getProp and setProp
    /// handlers (PRP-5).
    pub fn is_custom_prop(&self, id: ObjId, key: &str) -> bool {
        let Some(obj) = self.get(id) else {
            return false;
        };
        let key = canonical_prop(&key.to_lowercase());
        !self.kinds.is_builtin(obj.kind, &key)
            && !matches!(
                key.as_str(),
                "mode" | "iconic" | "properties" | "openstacks" | "customkeys" | "customproperties"
                    | "custompropertyset" | "custompropertysets"
                    | "behavior"
            )
            && !(is_group(obj.kind)
                && matches!(key.as_str(), "backgroundbehavior" | "sharedbehavior"))
            && !(key == "selected" && is_control(obj.kind))
            // SYN-4: kept as the opposite of visible.
            && key != "invisible"
            // PRT-17: kept as the opposite of enabled, not as a custom property.
            && !(key == "disabled" && (is_control(obj.kind) || obj.kind == ObjKind::Background))
            // A field's vScroll by its older name (SCL-2).
            && !(key == "scroll" && obj.kind == ObjKind::Field)
            // SCL-3: kept as the person's or script's scroll, as a field's.
            && !(is_group(obj.kind)
                && matches!(
                    key.as_str(),
                    "vscroll" | "hscroll" | "hilitedbutton" | "hilitedbuttonid" | "hilitedbuttonname"
                ))
    }
}

/// "a button", "an audioClip": a kind with its article, for messages.
fn with_kind_article(kind: ObjKind) -> String {
    let name = kind_name(kind);
    let vowel = name.starts_with(['a', 'e', 'i', 'o', 'u']);
    format!("{} {name}", if vowel { "an" } else { "a" })
}

fn gone() -> XtError {
    XtError::new("That object no longer exists")
}

// ----- the world ------------------------------------------------------------

impl World {
    pub fn get(&self, id: ObjId) -> Option<&Object> {
        self.slots
            .get(id.index)
            .filter(|slot| slot.gen == id.gen)
            .and_then(|slot| slot.obj.as_ref())
    }

    pub fn get_mut(&mut self, id: ObjId) -> Option<&mut Object> {
        self.revision += 1;
        self.clock += 1;
        let clock = self.clock;
        let slot = self
            .slots
            .get_mut(id.index)
            .filter(|slot| slot.gen == id.gen)?;
        slot.stamp = clock;
        let object = slot.obj.as_mut()?;
        if object.part.is_some() || !crate::interp::stands_alone(object.kind) {
            self.wide = clock;
        }
        Some(object)
    }

    /// To change what is never drawn nor read by another object: its script
    /// locals. It counts as no change (BKD-15).
    pub fn get_unseen(&mut self, id: ObjId) -> Option<&mut Object> {
        let slot = self.slots.get_mut(id.index);
        slot.filter(|slot| slot.gen == id.gen)?.obj.as_mut()
    }

    /// To change a property that no other object's look depends on, except
    /// by its color (BKD-14).
    fn get_mut_alone(&mut self, id: ObjId) -> Option<&mut Object> {
        let wide = self.wide;
        self.get_mut(id)?;
        self.wide = wide;
        // Got above, so it is there.
        self.slots.get_mut(id.index)?.obj.as_mut()
    }

    /// A group that isn't a scripted part, whose look only what is in it has.
    fn is_plain_group(&self, id: ObjId) -> bool {
        self.get(id)
            .is_some_and(|o| is_group(o.kind) && o.part.is_none())
    }

    /// The colors, or with `patterns` the patterns too, that what is in
    /// this object takes where it has none itself: each slot's nearest.
    pub fn passes_on(&self, id: ObjId) -> PassedOn {
        let chain = self.color_chain(id);
        let nearest = |key: &str| {
            let set = |o: &ObjId| Some(self.get(*o)?.props.get(key)?.text().to_string());
            chain.iter().filter_map(set).find(|v| !v.is_empty())
        };
        PassedOn {
            colors: COLOR_PROPS.map(nearest),
            patterned: PATTERN_PROPS.iter().any(|p| nearest(p).is_some()),
        }
    }

    /// When this object may last have changed, by a clock that only goes on.
    pub fn stamp(&self, id: ObjId) -> u64 {
        self.slots.get(id.index).map_or(0, |slot| slot.stamp)
    }

    /// This object's own look changed, and no other's, by something kept
    /// outside it, such as its scroll (BKD-6).
    fn touch(&mut self, id: ObjId) {
        self.clock += 1;
        if let Some(slot) = self.slots.get_mut(id.index) {
            slot.stamp = self.clock;
        }
    }

    /// Something other than one control's own properties changed.
    fn changed_widely(&mut self) {
        self.revision += 1;
        self.clock += 1;
        self.wide = self.clock;
    }

    fn insert(&mut self, object: Object) -> ObjId {
        self.changed_widely();
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index];
            slot.obj = Some(object);
            ObjId {
                index,
                gen: slot.gen,
            }
        } else {
            self.slots.push(Slot {
                gen: 0,
                stamp: 0,
                obj: Some(object),
            });
            ObjId {
                index: self.slots.len() - 1,
                gen: 0,
            }
        }
    }

    /// The template object of a kind (TPL-1), made with the kind's defaults
    /// the first time. It has no parent and no id, so no stack has it.
    pub fn template(&mut self, kind: ObjKind) -> ObjId {
        if let Some(id) = self
            .templates
            .get(&kind)
            .copied()
            .filter(|id| self.get(*id).is_some())
        {
            return id;
        }
        let mut props = HashMap::new();
        props.insert("name".to_string(), Value::default());
        props.insert("script".to_string(), Value::default());
        for def in self.kinds.props(kind).iter() {
            props.insert(def.name.clone(), Value::from(def.default.as_str()));
        }
        let id = self.insert(Object {
            kind,
            id: 0,
            parent: None,
            children: Vec::new(),
            props,
            handlers: HashMap::new(),
            script_locals: HashMap::new(),
            part_locals: HashMap::new(),
            behavior_locals: HashMap::new(),
            part: None,
            styles: Default::default(),
            own: HashMap::new(),
        });
        self.templates.insert(kind, id);
        id
    }

    /// What a kind's template has for a property, lowercase; `None` before
    /// the template is first used.
    pub(crate) fn template_prop(&self, kind: ObjKind, prop: &str) -> Option<String> {
        let template = self.get(*self.templates.get(&kind)?)?;
        Some(template.props.get(prop)?.text().to_lowercase())
    }

    /// `reset the templateButton` (TPL-2): back to the kind's defaults.
    pub fn reset_template(&mut self, kind: ObjKind) {
        if let Some(id) = self.templates.remove(&kind) {
            self.delete(id);
        }
    }

    /// The kind whose template this is, if it is one.
    fn template_of(&self, id: ObjId) -> Option<ObjKind> {
        self.templates
            .iter()
            .find(|(_, t)| **t == id)
            .map(|(k, _)| *k)
    }

    /// Give a new object what its kind's template set (TPL-3): every
    /// property that differs from the kind's default, the script too, but
    /// not the name, which `create` gives. Then a button with neither a
    /// name nor a label gets a label to start with (BTN-20).
    pub fn apply_template(&mut self, id: ObjId) {
        self.copy_template(id);
        self.give_starter_label(id);
    }

    fn copy_template(&mut self, id: ObjId) {
        let Some(kind) = self.get(id).map(|o| o.kind) else {
            return;
        };
        let Some(template) = self.templates.get(&kind).copied() else {
            return;
        };
        let Some(t) = self.get(template) else {
            return;
        };
        let defaults: HashMap<String, String> = self
            .kinds
            .props(kind)
            .iter()
            .map(|d| (d.name.clone(), d.default.clone()))
            .collect();
        let changed: Vec<(String, Value)> = t
            .props
            .iter()
            .filter(|(k, v)| {
                // An array (a gradient, the effects) has no text: it was
                // set if it has keys (GRD-8).
                k.as_str() != "name"
                    && (v.as_array().is_some_and(|a| !a.is_empty())
                        || defaults
                            .get(k.as_str())
                            .map_or(!v.text().is_empty(), |d| v.text() != *d))
            })
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        if let Some(obj) = self.get_mut(id) {
            for (k, v) in changed {
                obj.props.insert(k, v);
            }
        }
    }

    /// Make an object of `kind` with its prototype's default properties and
    /// add it to the end of its parent's children.
    pub fn create(&mut self, kind: ObjKind, name: &str, parent: Option<ObjId>) -> ObjId {
        self.create_with_id(kind, name, parent, None)
    }

    /// Like `create`, but with a chosen id (when opening a stack file). The
    /// caller makes sure the id is free in its stack.
    fn create_with_id(
        &mut self,
        kind: ObjKind,
        name: &str,
        parent: Option<ObjId>,
        wanted: Option<i64>,
    ) -> ObjId {
        // A stack takes the next engine-wide stack id. Anything else takes
        // the next id of its stack. Every object but a stack has a parent,
        // so it always has a stack.
        let stack = if kind == ObjKind::Stack {
            None
        } else {
            parent.and_then(|p| self.stack_of(p))
        };
        let id = match stack {
            None => {
                let id = wanted.unwrap_or(self.next_stack_id + 1);
                self.next_stack_id = self.next_stack_id.max(id);
                id
            }
            Some(stack) => {
                let last = self.next_ids.entry(stack).or_insert(0);
                let id = wanted.unwrap_or(*last + 1);
                *last = (*last).max(id);
                id
            }
        };
        let mut props = HashMap::new();
        props.insert("name".to_string(), Value::from(name));
        props.insert("script".to_string(), Value::default());
        for def in self.kinds.props(kind).iter() {
            props.insert(def.name.clone(), Value::from(def.default.as_str()));
        }
        let obj_id = self.insert(Object {
            kind,
            id,
            parent,
            children: Vec::new(),
            props,
            handlers: HashMap::new(),
            script_locals: HashMap::new(),
            part_locals: HashMap::new(),
            behavior_locals: HashMap::new(),
            part: None,
            styles: Default::default(),
            own: HashMap::new(),
        });
        match stack {
            None => {
                self.stack_ids.insert(id, obj_id);
            }
            Some(stack) => {
                self.by_id.insert((stack, id), obj_id);
            }
        }
        if let Some(parent) = parent {
            if let Some(p) = self.get_mut(parent) {
                p.children.push(obj_id);
            }
        }
        obj_id
    }

    /// Make a stack with one card. The card's id is 2, as it was when every
    /// stack also had a background, so ids in scripts and examples still fit.
    pub fn create_stack(&mut self, name: &str) -> ObjId {
        let stack = self.create(ObjKind::Stack, name, None);
        self.stacks.push(stack);
        let card = self.create_with_id(ObjKind::Card, "", Some(stack), Some(2));
        self.bring_in(card);
        stack
    }

    /// Delete an object and everything inside it.
    pub fn delete(&mut self, id: ObjId) {
        self.changed_widely();
        let Some(obj) = self.get(id) else { return };
        let children = obj.children.clone();
        let parent = obj.parent;
        let object_id = obj.id;
        let is_stack = obj.kind == ObjKind::Stack;
        let is_shared = self.is_shared(id);
        let stack = self.stack_of(id);
        // Its texts leave the background with it (OBJ-32).
        let was_live = stack.filter(|s| self.live.get(s) == Some(&id));
        if let Some(stack) = was_live {
            self.put_away(id);
            self.live.remove(&stack);
        }
        // A mainstack's substacks go with it (SUB-1).
        if is_stack {
            for sub in self.substacks(id) {
                self.delete(sub);
            }
        }
        // A shared group on a card isn't the card's (OBJ-33).
        for child in children {
            if self.get(child).is_some_and(|c| c.parent == Some(id)) {
                self.delete(child);
            }
        }
        let mut holders: Vec<ObjId> = parent.into_iter().collect();
        if is_shared {
            holders.extend(
                parent
                    .iter()
                    .flat_map(|s| self.children_of_kind(*s, ObjKind::Card)),
            );
        }
        for holder in holders {
            if let Some(p) = self.get_mut(holder) {
                p.children.retain(|c| *c != id);
            }
        }
        self.fit_groups(parent);
        self.stacks.retain(|s| *s != id);
        self.open.retain(|s| *s != id);
        self.shown.remove(&id);
        self.visited.remove(&id);
        self.modes.remove(&id);
        self.iconic.remove(&id);
        self.scrolled.remove(&id);
        self.script_scrolls.remove(&id);
        self.selected.retain(|s| *s != id);
        self.files.remove(&id);
        self.live.remove(&id);
        if is_stack {
            self.stack_ids.remove(&object_id);
            self.next_ids.remove(&id);
        } else if let Some(stack) = stack {
            self.by_id.remove(&(stack, object_id));
        }
        let slot = &mut self.slots[id.index];
        slot.obj = None;
        slot.gen += 1;
        self.free.push(id.index);
        // Another card's window contents take their place.
        if let Some(card) = was_live.and_then(|s| self.shown_card(s)) {
            self.bring_in(card);
        }
    }

    /// Take back a control just made, as if it had never been: the next one
    /// gets its id, and the world counts as unchanged (TL-8).
    pub fn unmake(&mut self, id: ObjId, revision: u64) {
        let number = self.get(id).map(|o| o.id);
        let stack = self.stack_of(id);
        self.delete(id);
        if let (Some(number), Some(stack)) = (number, stack) {
            self.next_ids.insert(stack, number - 1);
        }
        self.revision = revision;
    }

    /// Take a control out of its card, but keep it, so `put_back` can return
    /// it as it was (EDM-10): its id, its layer, and its texts on each card.
    /// Until then nothing finds it. `delete` ends it for good.
    pub fn set_aside(&mut self, id: ObjId) -> Option<SetAside> {
        let obj = self.get(id).filter(|o| is_control(o.kind))?;
        let mut holders: Vec<ObjId> = obj.parent.into_iter().collect();
        if self.is_shared(id) {
            let stack = obj.parent?;
            holders.extend(self.children_of_kind(stack, ObjKind::Card));
        }
        let stack = self.stack_of(id)?;
        // A background's texts go with the cards they belong to: the one
        // shown now too, since another may be shown before it comes back.
        let live = self.live.get(&stack).copied();
        let on_card = live
            .map(|c| self.background_controls(c))
            .unwrap_or_default();
        let mut mine = vec![id];
        let mut i = 0;
        while let Some(&next) = mine.get(i) {
            mine.extend(
                self.get(next)
                    .map(|o| o.children.clone())
                    .unwrap_or_default(),
            );
            i += 1;
        }
        if let Some(card) = live {
            for each in mine.iter().filter(|c| on_card.contains(c)) {
                self.put_away_one(card, *each);
            }
        }
        let mut places = Vec::new();
        for holder in holders {
            let children = &mut self.get_mut(holder)?.children;
            if let Some(at) = children.iter().position(|c| *c == id) {
                children.remove(at);
                places.push((holder, at));
            }
        }
        // Not found by id, with all it holds.
        let mut ids = Vec::new();
        for each in mine {
            let Some(obj) = self.get(each) else { continue };
            if self.by_id.get(&(stack, obj.id)) == Some(&each) {
                ids.push((obj.id, each));
                self.by_id.remove(&(stack, obj.id));
            }
            self.selected.retain(|s| *s != each);
        }
        Some(SetAside {
            id,
            stack,
            places,
            ids,
        })
    }

    /// Return a control `set_aside` kept. Gives false, and ends it, if what
    /// held it is gone.
    pub fn put_back(&mut self, aside: SetAside) -> bool {
        if self.get(aside.id).is_none() {
            return false;
        }
        if aside.places.iter().any(|(h, _)| self.get(*h).is_none()) {
            self.end_aside(aside);
            return false;
        }
        for (holder, at) in &aside.places {
            if let Some(h) = self.get_mut(*holder) {
                let at = (*at).min(h.children.len());
                h.children.insert(at, aside.id);
            }
        }
        let live = self.live.get(&aside.stack).copied();
        for (n, each) in aside.ids {
            self.by_id.insert((aside.stack, n), each);
            if let Some(card) = live {
                if self.background_controls(card).contains(&each) {
                    self.restore_one(card, each);
                }
            }
        }
        true
    }

    /// End a control `set_aside` kept, for good.
    pub fn end_aside(&mut self, aside: SetAside) {
        // Put back in the arena's books first, so `delete` frees all of it.
        for (n, each) in aside.ids {
            self.by_id.insert((aside.stack, n), each);
        }
        self.delete(aside.id);
    }

    /// The text that stands for an object: `stack id 1`, or
    /// `button id 12 of stack id 1`, because ids are numbered per stack
    /// (OBJ-16).
    pub fn ref_string(&self, id: ObjId) -> Option<String> {
        let obj = self.get(id)?;
        if let Some(kind) = self.template_of(id) {
            return Some(template_text(kind));
        }
        let kind = kind_name(obj.kind);
        if obj.kind == ObjKind::Stack {
            return Some(format!("{kind} id {}", obj.id));
        }
        let stack = self.get(self.stack_of(id)?)?;
        Some(format!("{kind} id {} of stack id {}", obj.id, stack.id))
    }

    /// Whether the object's stack uses HyperCard's addressing (OBJ-31).
    /// MHC-15: whether this is a card's or background's picture from a
    /// HyperCard stack, an image marked `hcPicture`. It isn't counted or
    /// numbered among the parts, clicks go through it, and its card's or
    /// background's `showPict` shows and hides it, as in HyperCard.
    pub fn is_layer_picture(&self, id: ObjId) -> bool {
        self.get(id).is_some_and(|o| {
            o.kind == ObjKind::Image && o.props.get("hcpicture").is_some_and(|v| v.text() == "true")
        })
    }

    /// The pictures of a card or background (MHC-15): its own images
    /// marked `hcPicture`.
    pub fn layer_pictures(&self, layer: ObjId) -> Vec<ObjId> {
        self.get(layer).map_or_else(Vec::new, |o| {
            o.children
                .iter()
                .copied()
                .filter(|c| self.is_layer_picture(*c))
                .collect()
        })
    }

    pub fn hc_addressing(&self, id: ObjId) -> bool {
        self.stack_of(id)
            .and_then(|s| self.get_prop(s, "hcaddressing").ok())
            .is_some_and(|v| v == "true")
    }

    /// The HyperCard id an imported button or field keeps (OBJ-43): in
    /// HyperCard a part's id is unique only on its card or background, so
    /// the import keeps it as `hcID` beside the stack-wide id. Scripts see
    /// it only in a stack with HyperCard's addressing.
    pub fn kept_id(&self, id: ObjId) -> Option<i64> {
        let obj = self.get(id)?;
        if !is_control(obj.kind) || !self.hc_addressing(id) {
            return None;
        }
        obj.props.get("hcid")?.text().trim().parse().ok()
    }

    /// The id scripts see: the kept HyperCard id if there is one (OBJ-43),
    /// else the object's own.
    fn shown_id(&self, id: ObjId) -> Option<i64> {
        let own = self.get(id)?.id;
        Some(self.kept_id(id).unwrap_or(own))
    }

    /// With HyperCard's addressing, the word a control's name and id start
    /// with: `card ` or `bkgnd ` (OBJ-31). Otherwise empty.
    fn layer_word(&self, id: ObjId) -> &'static str {
        let built_in = |o: &Object| is_control(o.kind) && o.part.is_none();
        if !self.get(id).is_some_and(built_in) || !self.hc_addressing(id) {
            return "";
        }
        let mut current = self.get(id).and_then(|o| o.parent);
        while let Some(o) = current.and_then(|c| self.get(c)) {
            match o.kind {
                ObjKind::Background => return "bkgnd ",
                ObjKind::Card => return "card ",
                _ => current = o.parent,
            }
        }
        ""
    }

    /// An object and what it is in, out to the stack. A shared group is on a
    /// card here, though it belongs to the stack (OBJ-33).
    fn owners(&self, id: ObjId) -> Vec<ObjId> {
        let mut out = vec![id];
        let mut at = id;
        while let Some(o) = self.get(at).filter(|o| o.kind != ObjKind::Stack) {
            let card = if self.is_shared(at) {
                self.card_with(at)
            } else {
                None
            };
            let Some(next) = card.or(o.parent) else { break };
            out.push(next);
            at = next;
        }
        out
    }

    /// The forms of an object's name and id (NAM-1), as LiveCode gives them
    /// (as remembered): `form` is `name` or `abbreviated name` (`button
    /// "OK"`), `short name` (`OK`), `long name` (`button "OK" of card
    /// "Main" of stack "Untitled"`, with the stack's file name once saved),
    /// `short id` (`3`), `abbreviated id` (`button id 3`), or `long id` (the
    /// full reference, `button id 3 of stack id 1`, which works anywhere a
    /// reference does). An object with no name uses its abbreviated id.
    pub fn name_form(&self, id: ObjId, form: &str) -> Option<String> {
        let obj = self.get(id)?;
        // A template is named as it is written, in every form (TPL-1).
        if let Some(kind) = self.template_of(id) {
            return Some(template_text(kind));
        }
        // An instance of a scripted kind is named by it: `Counter "c1"`.
        let kind = obj.part.as_deref().unwrap_or(kind_name(obj.kind));
        let layer = self.layer_word(id);
        let short = self.get_prop(id, "name").ok().unwrap_or_default();
        let shown = self.shown_id(id)?;
        let abbr_id = format!("{layer}{kind} id {shown}");
        let abbr_name = if short.is_empty() {
            abbr_id.clone()
        } else {
            format!("{layer}{kind} \"{short}\"")
        };
        Some(match form {
            "short name" => {
                if short.is_empty() {
                    abbr_id
                } else {
                    short
                }
            }
            "name" | "abbreviated name" => abbr_name,
            "long name" => {
                let mut parts = Vec::new();
                let mut current = Some(id);
                while let Some(c) = current {
                    let o = self.get(c)?;
                    if o.kind == ObjKind::Stack {
                        let file = self.files.get(&c).cloned().unwrap_or_default();
                        let label = if file.is_empty() {
                            self.get_prop(c, "name").ok().unwrap_or_default()
                        } else {
                            file
                        };
                        parts.push(format!("stack \"{label}\""));
                        break;
                    }
                    let name = self.name_form(c, "name")?;
                    // Only the object itself says its layer, not its groups.
                    let says = if c == id { "" } else { self.layer_word(c) };
                    parts.push(name[says.len()..].to_string());
                    current = o.parent;
                }
                parts.join(" of ")
            }
            "short id" => shown.to_string(),
            "abbreviated id" => abbr_id,
            "long id" => {
                // `button id 5 of group id 4 of card id 2 of stack "S"`, as
                // observed in OpenXTalk.
                let mut text = String::from(layer);
                for at in self.owners(id) {
                    let o = self.get(at)?;
                    if o.kind == ObjKind::Stack {
                        text.push_str(&self.stack_text(at));
                        break;
                    }
                    let kind = match o.kind {
                        ObjKind::Background => "group",
                        _ => o.part.as_deref().unwrap_or(kind_name(o.kind)),
                    };
                    text.push_str(&format!("{kind} id {} of ", o.id));
                }
                text
            }
            _ => return None,
        })
    }

    /// Find the object a reference stands for: `button id 12 of stack id 1`,
    /// or the short `button id 12`, which means the current stack.
    /// A kind word in a reference: a built-in kind's, or a scripted kind's
    /// name, which stands for the kind it extends (PRT-2), so the long id
    /// of an instance, `svgIcon id 3 of card id 2 of stack id 1`, finds it.
    fn ref_kind(&self, word: &str) -> Option<(ObjKind, bool)> {
        kind_of_word(word).or_else(|| {
            let word = word.to_lowercase();
            self.parts.get(&word).map(|d| (d.base, false)).or_else(|| {
                self.parts
                    .values()
                    .find(|d| d.plural.eq_ignore_ascii_case(&word))
                    .map(|d| (d.base, true))
            })
        })
    }

    pub fn lookup_ref(&self, text: &str) -> Result<ObjId, XtError> {
        let mut words: Vec<&str> = text.split_whitespace().collect();
        // `the templateButton` (TPL-1), once a script has named it.
        if let [the, word] = words[..] {
            if let Some(kind) = template_kind(word).filter(|_| the.eq_ignore_ascii_case("the")) {
                return self
                    .templates
                    .get(&kind)
                    .copied()
                    .ok_or_else(|| XtError::new(format!("No such object: {text}")));
            }
        }
        let is_id = |w: &str| w.eq_ignore_ascii_case("id");
        // `card field id 3`, as ids are given with HCAddressing (OBJ-31).
        let mut written_layer = None;
        if let [first, second, ..] = words[..] {
            let layer = match kind_of_word(first) {
                Some((k @ (ObjKind::Card | ObjKind::Background), false)) => Some(k),
                _ => None,
            };
            if layer.is_some() && matches!(kind_of_word(second), Some((k, false)) if is_control(k))
            {
                written_layer = layer;
                words.remove(0);
            }
        }
        let shape_ok = match words.len() {
            3 => is_id(words[1]),
            // As it is on one card (OBJ-32): `field id 5 of card id 3 of
            // stack id 1`.
            // Not a stack's name of two words, as a long id can have.
            11 if words[4..6].join(" ").eq_ignore_ascii_case("card id")
                && words[8..10].join(" ").eq_ignore_ascii_case("stack id") =>
            {
                words.drain(3..7);
                is_id(words[1])
            }
            7 => {
                is_id(words[1])
                    && words[3].eq_ignore_ascii_case("of")
                    && kind_of_word(words[4]) == Some((ObjKind::Stack, false))
                    && is_id(words[5])
            }
            _ => false,
        };
        if shape_ok {
            if let (Some((kind, false)), Ok(n)) = (self.ref_kind(words[0]), words[2].parse::<i64>())
            {
                // `card button id 7`, as names give it: a kept HyperCard id
                // on the current card first (OBJ-43).
                if words.len() == 3 {
                    if let Some(found) = self.kept_on_current_card(kind, n, written_layer) {
                        return Ok(found);
                    }
                }
                let stack = if words.len() == 7 {
                    words[6]
                        .parse::<i64>()
                        .ok()
                        .and_then(|m| self.stack_ids.get(&m).copied())
                } else {
                    self.current_stack
                };
                return self
                    .find_by_id(kind, n, stack)
                    .ok_or_else(|| XtError::new(format!("{text} no longer exists")));
            }
        }
        self.lookup_name(text).ok_or_else(|| {
            let mut words = text.split_whitespace();
            let was_one = words.next().is_some_and(|w| self.ref_kind(w).is_some())
                && words.next().is_some_and(is_id)
                && words.next().is_some_and(|n| n.parse::<i64>().is_ok());
            XtError::new(if was_one {
                format!("{text} no longer exists")
            } else {
                format!("Expected an object but found \"{text}\"")
            })
        })
    }

    /// The control with the kept HyperCard id `n` (OBJ-43) on the current
    /// card, in the layer written or else the one HyperCard means: the
    /// background for a field, the card for any other control (OBJ-31).
    fn kept_on_current_card(&self, kind: ObjKind, n: i64, layer: Option<ObjKind>) -> Option<ObjId> {
        let card = self.current_card?;
        if !is_control(kind) || !self.hc_addressing(card) {
            return None;
        }
        let layer = layer.or(match kind {
            ObjKind::Part => None,
            ObjKind::Field => Some(ObjKind::Background),
            _ => Some(ObjKind::Card),
        });
        self.controls(card, kind, layer)
            .into_iter()
            .find(|c| self.kept_id(*c) == Some(n))
    }

    /// The object that text such as `button "OK" of card "Main"` names
    /// (NAM-2): what `the name` and `the long name` give, which scripts keep
    /// in variables and use as references.
    fn lookup_name(&self, text: &str) -> Option<ObjId> {
        // The words, and whether each was in quotes.
        let mut words: Vec<(String, bool)> = Vec::new();
        for (i, part) in text.split('"').enumerate() {
            if i % 2 == 1 {
                words.push((part.to_string(), true));
            } else {
                words.extend(part.split_whitespace().map(|w| (w.to_string(), false)));
            }
        }
        // From the outermost owner in: `stack "S"`, then `card "Main"` ...
        let mut owner = None;
        let of = |w: &(String, bool)| !w.1 && w.0.eq_ignore_ascii_case("of");
        for part in words.rsplit(of) {
            owner = Some(self.lookup_name_in(part, owner)?);
        }
        owner
    }

    /// One part of such a text, in the owner found so far.
    fn lookup_name_in(&self, part: &[(String, bool)], owner: Option<ObjId>) -> Option<ObjId> {
        let kind_at = |i: usize| match part.get(i) {
            Some((word, false)) => self.ref_kind(word).filter(|k| !k.1).map(|k| k.0),
            _ => None,
        };
        // `card button "OK"`, as names are given with HCAddressing (OBJ-31).
        let layer = kind_at(0).filter(|k| {
            matches!(k, ObjKind::Card | ObjKind::Background) && kind_at(1).is_some_and(is_control)
        });
        let part = &part[usize::from(layer.is_some())..];
        let (word, quoted) = part.first()?;
        let kind = self.ref_kind(word).filter(|k| !k.1 && !quoted)?.0;
        // A scripted kind's name counts only its instances (PRT-2).
        let scripted = kind_of_word(word).is_none().then(|| word.clone());
        let stack = match owner {
            Some(o) => self.stack_of(o),
            None => self.current_stack,
        };
        let (name, quoted) = match part {
            [_, (id, false), (n, false)] if id.eq_ignore_ascii_case("id") => {
                return self.find_by_id(kind, n.parse().ok()?, stack);
            }
            [_, (name, quoted)] => (name, *quoted),
            _ => return None,
        };
        let list = match kind {
            ObjKind::Stack => self.stacks.clone(),
            ObjKind::Background => self.stack_groups(stack?),
            _ if is_control(kind) => {
                let holder = match owner {
                    Some(o) if Some(o) == stack => self.shown_card(o)?,
                    Some(o) => o,
                    None => self.current_card?,
                };
                self.controls(holder, kind, layer)
            }
            _ => self.children_of_kind(stack?, kind),
        };
        let list: Vec<ObjId> = match &scripted {
            Some(part) => list
                .into_iter()
                .filter(|c| self.is_part(*c, part))
                .collect(),
            None => list,
        };
        if !quoted {
            if let Ok(n) = name.parse::<usize>() {
                return list.get(n.checked_sub(1)?).copied();
            }
        }
        // A saved stack's long name has its file.
        let by_file = || {
            let mut stacks = list.iter().filter(|_| kind == ObjKind::Stack);
            stacks.find(|s| self.files.get(s) == Some(name)).copied()
        };
        self.first_named(&list, name).or_else(by_file)
    }

    /// A stack as `the topStack` and `the defaultStack` give it: by name, or
    /// by id when the name wouldn't find it.
    pub fn stack_text(&self, stack: ObjId) -> String {
        let name = self.name_form(stack, "name").unwrap_or_default();
        if self.lookup_name(&name) == Some(stack) {
            return name;
        }
        self.ref_string(stack).unwrap_or_default()
    }

    /// The object of `kind` with id `n`: a stack by its engine-wide id, or
    /// anything else by its id in `stack`.
    pub fn find_by_id(&self, kind: ObjKind, n: i64, stack: Option<ObjId>) -> Option<ObjId> {
        let found = if kind == ObjKind::Stack {
            self.stack_ids.get(&n).copied()
        } else {
            self.by_id.get(&(stack?, n)).copied()
        };
        // `background id 5` finds any group (OBJ-34).
        let matches = |o: &Object| {
            kind_matches(kind, o.kind) || (kind == ObjKind::Background && is_group(o.kind))
        };
        found.filter(|id| self.get(*id).is_some_and(matches))
    }

    /// The controls of a card or group in layer order, going into groups: what
    /// numbers and counts mean (OBJ-34). `layer` leaves out the card's
    /// backgrounds, or everything else (OBJ-30). A scripted kind (PRT-2) is
    /// one control: what it is made of isn't counted.
    pub fn controls(&self, holder: ObjId, kind: ObjKind, layer: Option<ObjKind>) -> Vec<ObjId> {
        fn walk(w: &World, id: ObjId, kind: ObjKind, out: &mut Vec<ObjId>) {
            let Some(obj) = w.get(id) else { return };
            // A HyperCard picture isn't one of the parts (MHC-15).
            if w.is_layer_picture(id) {
                return;
            }
            if kind_matches(kind, obj.kind) {
                out.push(id);
            }
            if is_group(obj.kind) && obj.part.is_none() {
                for child in &obj.children {
                    walk(w, *child, kind, out);
                }
            }
        }
        let mut out = Vec::new();
        for child in self.get(holder).map_or(&[][..], |o| &o.children) {
            let background = self.get(*child).map(|o| o.kind) == Some(ObjKind::Background);
            match layer {
                Some(ObjKind::Background) if !background => {}
                Some(ObjKind::Card) if background => {}
                _ => walk(self, *child, kind, &mut out),
            }
        }
        out
    }

    /// Whether an object of this kind has the list `key` of its parts
    /// (OBJ-47), as observed in OXT-Beyond, 2026-12-25.
    fn lists_parts(&self, kind: ObjKind, key: &str) -> bool {
        let what = key
            .strip_suffix("names")
            .or_else(|| key.strip_suffix("ids"))
            .unwrap_or_default();
        match what {
            "childcontrol" | "control" => kind == ObjKind::Card || is_group(kind),
            "group" => kind == ObjKind::Card,
            "background" | "sharedgroup" => matches!(kind, ObjKind::Card | ObjKind::Stack),
            _ => false,
        }
    }

    /// What such a list holds, from the back: the controls right in a card
    /// or group (`childControl`), all of them (`control`), a card's groups
    /// (`group`), or the groups that are backgrounds, a stack's or a card's
    /// (`background`, `sharedGroup`: a group is shared by being one).
    fn part_list(&self, id: ObjId, key: &str) -> Vec<ObjId> {
        let Some(obj) = self.get(id) else {
            return Vec::new();
        };
        let children = || {
            let shown = |c: &ObjId| {
                self.get(*c)
                    .is_some_and(|o| is_control(o.kind) || is_group(o.kind))
                    && !self.is_layer_picture(*c)
            };
            obj.children.iter().copied().filter(shown)
        };
        let group = |c: &ObjId| self.get(*c).is_some_and(|o| is_group(o.kind));
        if key.starts_with("childcontrol") {
            children().collect()
        } else if key.starts_with("control") {
            self.controls(id, ObjKind::Part, None)
        } else if key.starts_with("group") {
            children().filter(group).collect()
        } else if obj.kind == ObjKind::Card {
            children().filter(|c| self.is_shared(*c)).collect()
        } else {
            self.stack_groups(id)
                .into_iter()
                .filter(|c| self.is_shared(*c))
                .collect()
        }
    }

    /// A card's default button (BTN-8), the one Return presses: of its
    /// buttons (its backgrounds' too) whose default property is true, the
    /// one whose default became true most recently, as OpenXTalk's
    /// dictionary says and OXT-Beyond does; otherwise the first in layer
    /// order. HyperCard's `default` style only draws the ring (BTN-6):
    /// OpenXTalk has no such style.
    pub fn default_button(&self, card: ObjId) -> Option<ObjId> {
        let is_default = |b: &ObjId| {
            self.get(*b).is_some_and(|o| {
                o.props
                    .get("default")
                    .is_some_and(|v| v.text().trim().eq_ignore_ascii_case("true"))
            })
        };
        let buttons: Vec<ObjId> = self
            .controls(card, ObjKind::Button, None)
            .into_iter()
            .filter(is_default)
            .collect();
        let latest = buttons
            .iter()
            .filter_map(|b| self.default_set.get(b).map(|n| (*n, *b)))
            .max_by_key(|(n, _)| *n);
        latest.map(|(_, b)| b).or_else(|| buttons.first().copied())
    }

    /// What `background 1` counts in a stack: every group that isn't inside
    /// another one, whether or not it is a background (OBJ-34).
    pub fn stack_groups(&self, stack: ObjId) -> Vec<ObjId> {
        let mut out = self.children_of_kind(stack, ObjKind::Group);
        for card in self.children_of_kind(stack, ObjKind::Card) {
            for group in self.children_of_kind(card, ObjKind::Group) {
                if !out.contains(&group) {
                    out.push(group);
                }
            }
        }
        out.sort_by_key(|id| self.get(*id).map(|o| o.id));
        out
    }

    /// PRT-16: the messages an object's kind receives: its built-in kind's
    /// (with the generic part's, for a control or card), then those its
    /// scripted kind and the kinds that one extends declare, base first.
    pub fn messages_of(&self, id: ObjId) -> Vec<String> {
        let Some(obj) = self.get(id) else {
            return Vec::new();
        };
        let mut out = self.kinds.messages(obj.kind);
        for def in self.part_chain(id).iter().rev() {
            for m in &def.messages {
                if !out.iter().any(|o| o.eq_ignore_ascii_case(m)) {
                    out.push(m.clone());
                }
            }
        }
        out
    }

    /// PRT-18: set a button's or field's style, opaque, showBorder, or
    /// shadow, keeping the others in step, as OXT-Beyond does (observed
    /// 2026-12-17). Setting the style transparent, opaque, shadow, or
    /// standard (a button's) or rectangle (a field's) sets the three flags;
    /// setting a flag of a button or field in one of those styles gives it
    /// the style the flags make: shadow if shadow, else transparent if not
    /// opaque, else opaque if not bordered, else standard (a field:
    /// rectangle). A standard button made not opaque is transparent, border
    /// or not, as OXT has it.
    /// Other styles (rectangle and roundRect buttons, a scrolling field)
    /// keep their style and take the flag as it is.
    fn set_look(
        &mut self,
        id: ObjId,
        kind: ObjKind,
        key: &str,
        value: &str,
    ) -> Result<(), XtError> {
        let bordered = if kind == ObjKind::Button {
            "standard"
        } else {
            "rectangle"
        };
        let flags_of = |style: &str| -> Option<[bool; 3]> {
            // opaque, showBorder, shadow
            match style {
                "transparent" => Some([false, false, false]),
                "opaque" => Some([true, false, false]),
                "shadow" => Some([true, true, true]),
                s if s == bordered => Some([true, true, false]),
                _ => None,
            }
        };
        let store = |world: &mut Self, name: &str, v: &str| {
            if let Some(obj) = world.get_mut(id) {
                obj.props.insert(name.to_string(), Value::from(v));
            }
        };
        let flag = |b: bool| if b { "true" } else { "false" };
        if key == "style" {
            let style = value.trim().to_lowercase();
            // The scrolling and table styles keep their own handling there.
            self.set_prop_plain(id, key, value)?;
            if let Some([o, b, s]) = flags_of(&style) {
                store(self, "opaque", flag(o));
                store(self, "showborder", flag(b));
                store(self, "shadow", flag(s));
            }
            return Ok(());
        }
        let on = match value.trim().to_lowercase().as_str() {
            "true" => true,
            "false" => false,
            _ => {
                return Err(XtError::new(format!(
                    "The {key} must be true or false, not \"{value}\""
                )))
            }
        };
        store(self, key, flag(on));
        let style = self.get_prop(id, "style")?.trim().to_lowercase();
        if flags_of(&style).is_some() {
            let is = |name: &str| self.get_prop(id, name).is_ok_and(|v| v.trim() == "true");
            let now = if is("shadow") {
                "shadow"
            } else if !is("opaque") {
                "transparent"
            } else if !is("showborder") {
                "opaque"
            } else {
                bordered
            };
            store(self, "style", now);
        }
        Ok(())
    }

    /// IDE-5: an object's properties for the Property Inspector: its name and
    /// id, its rect (not a card's or a clip's), the properties its kind
    /// declares (`parts.xt`) and those of its scripted kind's chain, the
    /// ones the engine has without a declaration (IDE-25), then its colors,
    /// patterns, gradients, and effects.
    fn property_info(&self, id: ObjId) -> String {
        let Some(obj) = self.get(id) else {
            return String::new();
        };
        let kind = obj.kind;
        let mut lines: Vec<String> = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        // PRT-22: a fourth item, the choices an IDE offers, when there are.
        let mut add = |shown: &str, ty: &str, choices: &str| {
            let key = shown.to_lowercase();
            if seen.contains(&key) {
                return;
            }
            let ty = shown_type(kind, &key, ty);
            let access = if is_reported(kind, &key) {
                "readonly"
            } else {
                "settable"
            };
            lines.push(match choices {
                "" => format!("{shown}\t{ty}\t{access}"),
                _ => format!("{shown}\t{ty}\t{access}\t{choices}"),
            });
            seen.push(key);
        };
        add("name", "text", "");
        add("id", "integer", "");
        let clip = matches!(kind, ObjKind::AudioClip | ObjKind::VideoClip);
        if kind != ObjKind::Card && !clip {
            add("rect", "rect", "");
        }
        for decl in self.kinds.props(kind).iter() {
            add(&decl.shown, &decl.ty, &decl.choices);
        }
        for def in self.part_chain(id) {
            for decl in def.props.iter() {
                add(&decl.shown, &decl.ty, &decl.choices);
            }
        }
        for (shown, ty, choices) in undeclared_props(kind) {
            add(shown, ty, choices);
        }
        if has_layer(kind) {
            add("layer", "integer", "");
        }
        add("behavior", "text", "");
        add("customProperties", "array", "");
        if has_colors(kind) {
            for shown in COLOR_NAMES {
                add(shown, "color", "");
            }
            for shown in COLOR_NAMES {
                add(&shown.replace("Color", "Pattern"), "text", "");
            }
            // A graphic's fore and back gradients are its stroke and fill.
            for shown in COLOR_NAMES {
                let shown = match (kind, shown) {
                    (ObjKind::Graphic, "foreColor") => "strokeColor",
                    (ObjKind::Graphic, "backColor") => "fillColor",
                    _ => shown,
                };
                add(&shown.replace("Color", "Gradient"), "array", "");
            }
        }
        if is_control(kind) {
            for shown in [
                "dropShadow",
                "innerShadow",
                "outerGlow",
                "innerGlow",
                "colorOverlay",
            ] {
                add(shown, "array", "");
            }
        }
        lines.join("\n")
    }

    /// GRP-5: a group's own buttons, back to front.
    fn group_buttons(&self, group: ObjId) -> Vec<ObjId> {
        self.get(group)
            .map(|g| g.children.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|b| self.get(*b).is_some_and(|o| o.kind == ObjKind::Button))
            .collect()
    }

    /// `this background`: the group furthest back on a card (OBJ-34).
    pub fn this_background(&self, card: ObjId) -> Option<ObjId> {
        self.children_of_kind(card, ObjKind::Group).first().copied()
    }

    /// The card a control is on: for one in a shared group, the card its
    /// stack shows, or else the first card with that group.
    pub fn card_with(&self, id: ObjId) -> Option<ObjId> {
        let mut at = id;
        while !self.is_shared(at) {
            let obj = self.get(at)?;
            if obj.kind == ObjKind::Card {
                return Some(at);
            }
            at = obj.parent?;
        }
        let stack = self.stack_of(at)?;
        let cards = self.children_of_kind(stack, ObjKind::Card);
        let mut cards = self.shown_card(stack).into_iter().chain(cards);
        cards.find(|c| self.get(*c).is_some_and(|o| o.children.contains(&at)))
    }

    pub fn children_of_kind(&self, parent: ObjId, kind: ObjKind) -> Vec<ObjId> {
        match self.get(parent) {
            Some(p) => p
                .children
                .iter()
                .copied()
                .filter(|c| self.get(*c).is_some_and(|o| kind_matches(kind, o.kind)))
                .collect(),
            None => Vec::new(),
        }
    }

    /// The first object in `list` with this name, ignoring case.
    pub fn first_named(&self, list: &[ObjId], name: &str) -> Option<ObjId> {
        list.iter().copied().find(|id| {
            self.get(*id).is_some_and(|o| {
                o.props
                    .get("name")
                    .is_some_and(|n| n.text().eq_ignore_ascii_case(name))
            })
        })
    }

    /// Find a control by name anywhere inside `holder`: inside its groups,
    /// and for a card also on its background and inside the background's
    /// groups (OBJ-17). Its own parts come first, then deeper ones, each in
    /// creation order. Only controls are found this way.
    /// With `part`, only instances of that scripted kind count
    /// (PRT-2). `with_background` false leaves the card's background out
    /// (OBJ-30).
    pub fn find_named_within_part(
        &self,
        holder: ObjId,
        kind: ObjKind,
        name: &str,
        part: Option<&str>,
        with_background: bool,
    ) -> Option<ObjId> {
        if !is_control(kind) {
            return None;
        }
        // Breadth first: nearer parts win over parts nested deeper.
        let mut queue = std::collections::VecDeque::from([holder]);
        while let Some(h) = queue.pop_front() {
            let children = self.get(h).map(|o| o.children.clone()).unwrap_or_default();
            let mut list = self.children_of_kind(h, kind);
            if let Some(p) = part {
                list.retain(|c| self.is_part(*c, p));
            }
            if let Some(found) = self.first_named(&list, name) {
                return Some(found);
            }
            for child in children {
                let into = |o: &Object| match o.kind {
                    ObjKind::Background => with_background,
                    kind => kind == ObjKind::Group,
                };
                if self.get(child).is_some_and(into) {
                    queue.push_back(child);
                }
            }
        }
        None
    }

    /// Move every part inside `holder`, and inside its groups, by (dx, dy).
    fn shift_parts(&mut self, holder: ObjId, dx: f64, dy: f64) {
        let mut todo = self
            .get(holder)
            .map(|o| o.children.clone())
            .unwrap_or_default();
        while let Some(child) = todo.pop() {
            let Some(obj) = self.get_mut(child) else {
                continue;
            };
            todo.extend(obj.children.iter().copied());
            if let Some(rect) = obj.props.get("rect").and_then(|r| parse_rect(r.text())) {
                let moved = [rect[0] + dx, rect[1] + dy, rect[2] + dx, rect[3] + dy];
                obj.props
                    .insert("rect".to_string(), Value::from(format_rect(moved)));
                if obj.kind == ObjKind::Graphic {
                    self.map_graphic_points(child, rect, moved);
                }
            }
        }
    }

    /// Move a graphic's points from one rect to another (GRC-2).
    fn map_graphic_points(&mut self, id: ObjId, from: [f64; 4], to: [f64; 4]) {
        let Some(obj) = self.get_mut(id) else { return };
        let Some(points) = obj.props.get("points").map(|p| p.text().to_string()) else {
            return;
        };
        if !points.trim().is_empty() {
            obj.props.insert(
                "points".to_string(),
                Value::from(map_points(&points, from, to)),
            );
        }
    }

    /// The definitions an object follows (PRT-5): its scripted kind, then
    /// the kinds that one extends, nearest first. Empty for an object that
    /// is no scripted kind's instance, or whose definition isn't loaded.
    pub fn part_chain(&self, id: ObjId) -> Vec<Rc<PartDef>> {
        let mut chain: Vec<Rc<PartDef>> = Vec::new();
        let mut next = self
            .get(id)
            .and_then(|o| o.part.as_ref())
            .map(|p| p.to_lowercase());
        while let Some(name) = next {
            let Some(def) = self.parts.get(&name) else {
                break;
            };
            if chain.iter().any(|d| Rc::ptr_eq(d, def)) {
                break;
            }
            chain.push(Rc::clone(def));
            next = def.extends.clone();
        }
        chain
    }

    /// Is this object an instance of the scripted kind `name`, or of a kind
    /// that extends it (PRT-2)?
    pub fn is_part(&self, id: ObjId, name: &str) -> bool {
        if name == MARKED {
            return self.get_prop(id, "marked").is_ok_and(|m| m == "true");
        }
        let own = self
            .get(id)
            .and_then(|o| o.part.as_deref())
            .is_some_and(|p| p.eq_ignore_ascii_case(name));
        own || self
            .part_chain(id)
            .iter()
            .any(|d| d.name.eq_ignore_ascii_case(name))
    }

    /// A property an object's part definitions declare (PRT-3).
    pub fn declared(&self, id: ObjId, key: &str) -> Option<PropDecl> {
        self.part_chain(id)
            .iter()
            .find_map(|d| d.props.iter().find(|p| p.name == key).cloned())
    }

    /// Where a control is among all those on its card, or a card in its
    /// stack, from 1 at the back (OBJ-36).
    pub fn layer_of(&self, id: ObjId) -> usize {
        let list = match self.card_with(id) {
            Some(card) if card != id => self.controls(card, ObjKind::Part, None),
            _ => return self.number_of(id),
        };
        list.iter().position(|c| *c == id).map_or(0, |i| i + 1)
    }

    /// `set the layer of button 1 to 3`, or to `top` or `bottom` (OBJ-36). A
    /// control goes around groups, never into one, and a shared group moves
    /// on the card its stack shows only.
    fn set_layer(&mut self, id: ObjId, value: &str) -> Result<(), XtError> {
        let is_card = self.get(id).map(|o| o.kind) == Some(ObjKind::Card);
        let holder = if is_card {
            self.stack_of(id)
        } else {
            self.card_with(id)
        };
        let holder = holder.ok_or_else(gone)?;
        let siblings = self
            .get(holder)
            .map(|o| o.children.clone())
            .unwrap_or_default();
        if !siblings.contains(&id) {
            return Err(XtError::new(
                "A control inside a group can't change its layer",
            ));
        }
        let list = if is_card {
            self.children_of_kind(holder, ObjKind::Card)
        } else {
            self.controls(holder, ObjKind::Part, None)
        };
        let to = match value.trim().to_lowercase().as_str() {
            "top" => usize::MAX,
            "bottom" => 1,
            number => to_number(number)?.max(1.0) as usize,
        };
        let mut order = siblings;
        if to > list.len() {
            order.retain(|c| *c != id);
            order.push(id);
        } else {
            let there = list[to - 1];
            // What is there, or the group on the card that it is in.
            let mut on_card = there;
            while !order.contains(&on_card) {
                on_card = self.get(on_card).and_then(|o| o.parent).ok_or_else(gone)?;
            }
            if on_card == id {
                return Ok(());
            }
            let forward = there == on_card && to > self.layer_of(id);
            order.retain(|c| *c != id);
            let at = order.iter().position(|c| *c == on_card).unwrap_or(0);
            order.insert(at + usize::from(forward), id);
        }
        if let Some(h) = self.get_mut(holder) {
            h.children = order;
        }
        Ok(())
    }

    /// The control at a layer of the card `beside` is on (LYR-1).
    pub fn at_layer(&self, beside: ObjId, layer: &str) -> Result<ObjId, XtError> {
        let card = self.card_with(beside).ok_or_else(gone)?;
        let n = to_number(layer)?;
        let list = self.controls(card, ObjKind::Part, None);
        let found = (n >= 1.0).then(|| list.get(n as usize - 1)).flatten();
        found
            .copied()
            .ok_or_else(|| XtError::new(format!("There is no control at layer {layer}")))
    }

    /// An object and what it is in, up to its card, or up to the shared
    /// group it is in, which belongs to the stack and not to a card.
    fn holders_of(&self, id: ObjId) -> Vec<ObjId> {
        let mut out = vec![id];
        let mut at = id;
        while !self.is_shared(at) && self.get(at).map(|o| o.kind) != Some(ObjKind::Card) {
            let Some(parent) = self.get(at).and_then(|o| o.parent) else {
                break;
            };
            out.push(parent);
            at = parent;
        }
        out
    }

    /// `relayer` (LYR-1): move a control beside another, which puts it in
    /// the same card or group, or to the front or back of a card or group.
    /// Unlike `set the layer`, it goes into and out of groups.
    pub fn relayer(&mut self, id: ObjId, place: LayerPlace, target: ObjId) -> Result<(), XtError> {
        let movable = |k: ObjKind| is_control(k) || k == ObjKind::Background;
        if !self.get(id).is_some_and(|o| movable(o.kind)) {
            return Err(XtError::new("relayer: only a control can be moved"));
        }
        let inside = matches!(place, LayerPlace::Front | LayerPlace::Back);
        let there = self.get(target).ok_or_else(gone)?;
        if inside {
            // What a scripted kind is made of is its own (PRT-2).
            let holds =
                there.kind == ObjKind::Card || (is_group(there.kind) && there.part.is_none());
            if !holds {
                return Err(XtError::new(
                    "relayer: only a card or a group has a front and a back to go to",
                ));
            }
        } else if !movable(there.kind) {
            return Err(XtError::new(
                "relayer: before and after need a control, not a card or a stack",
            ));
        }
        // The card it happens on. What is in a shared group is on every card
        // that shows the group: then the other one's card is meant.
        let (from, to) = (self.holders_of(id), self.holders_of(target));
        let from_top = from.last().copied().ok_or_else(gone)?;
        let to_top = to.last().copied().ok_or_else(gone)?;
        let card = if self.is_shared(from_top) && !self.is_shared(to_top) {
            to_top
        } else {
            self.card_with(id).ok_or_else(gone)?
        };
        let on_card =
            |top: ObjId| top == card || self.get(card).is_some_and(|c| c.children.contains(&top));
        if !on_card(from_top) || !on_card(to_top) {
            return Err(XtError::new("relayer: both must be on the same card"));
        }
        if to.contains(&id) {
            // Beside itself it stays where it is; inside itself is nowhere.
            if target == id && !inside {
                return Ok(());
            }
            return Err(XtError::new("relayer: a group can't go inside itself"));
        }
        let holder = if inside {
            target
        } else if self.is_shared(target) {
            card
        } else {
            self.get(target).and_then(|o| o.parent).ok_or_else(gone)?
        };
        let shared = self.is_shared(id);
        if shared && holder != card {
            return Err(XtError::new(
                "relayer: a shared group can't go inside another group",
            ));
        }
        // A background's texts belong to the cards (OBJ-32): what moves
        // keeps the ones it has on this card.
        let shown = self.bring_in(card);
        let left = match from.get(1) {
            Some(parent) if !shared => *parent,
            _ => card,
        };
        if let Some(h) = self.get_mut(left) {
            h.children.retain(|c| *c != id);
        }
        if let Some(h) = self.get_mut(holder) {
            let beside = h.children.iter().position(|c| *c == target);
            let at = match place {
                LayerPlace::Back => 0,
                LayerPlace::Front => h.children.len(),
                LayerPlace::Before => beside.unwrap_or(0),
                LayerPlace::After => beside.map_or(h.children.len(), |i| i + 1),
            };
            h.children.insert(at, id);
        }
        if !shared {
            if let Some(o) = self.get_mut(id) {
                o.parent = Some(holder);
            }
        }
        // Out of a shared group: the other cards don't have it any more, nor
        // their texts for it.
        if !shared && self.is_shared(from_top) && !self.is_shared(to_top) {
            let mut moved = vec![id];
            let mut i = 0;
            while let Some(&next) = moved.get(i) {
                moved.extend(self.get(next).map_or(&[][..], |o| &o.children));
                i += 1;
            }
            let stack = self.stack_of(card).ok_or_else(gone)?;
            for each in self.children_of_kind(stack, ObjKind::Card) {
                if let Some(c) = self.get_mut(each) {
                    c.own.retain(|control, _| !moved.contains(control));
                }
            }
        }
        if let Some(shown) = shown {
            self.bring_in(shown);
        }
        Ok(())
    }

    /// The number that finds an object, from 1: a control's on its card
    /// (OBJ-34), and any other's among those of its kind in its container.
    pub fn number_of(&self, id: ObjId) -> usize {
        let Some(obj) = self.get(id) else { return 0 };
        if obj.kind == ObjKind::Background {
            let groups = self.stack_of(id).map(|s| self.stack_groups(s));
            let at = groups.and_then(|g| g.iter().position(|s| *s == id));
            return at.map_or(0, |i| i + 1);
        }
        if let Some(card) = self.card_with(id).filter(|_| is_control(obj.kind)) {
            let on = |layer| {
                let list = self.controls(card, obj.kind, layer);
                list.iter().position(|s| *s == id).map(|i| i + 1)
            };
            // With HyperCard's addressing, each layer has its own numbers.
            let found = if self.hc_addressing(id) {
                on(Some(ObjKind::Card)).or_else(|| on(Some(ObjKind::Background)))
            } else {
                on(None)
            };
            if let Some(number) = found {
                return number;
            }
        }
        // Stacks, substacks too (SUB-1), count among all the stacks.
        let siblings = match obj.parent {
            Some(parent) if obj.kind != ObjKind::Stack => self.children_of_kind(parent, obj.kind),
            _ => self.stacks.clone(),
        };
        siblings.iter().position(|s| *s == id).map_or(0, |i| i + 1)
    }

    /// The stack an object belongs to.
    /// Where an object's colors come from, nearest first (THM-1): the
    /// object, its groups, its card, the card's background, then the stack.
    /// A part on a background goes from the background to the stack.
    pub fn color_chain(&self, id: ObjId) -> Vec<ObjId> {
        let mut chain = Vec::new();
        let mut current = Some(id);
        while let Some(c) = current {
            let Some(obj) = self.get(c) else { break };
            chain.push(c);
            if obj.kind == ObjKind::Card {
                chain.extend(self.backgrounds(c));
            }
            current = obj.parent;
        }
        chain
    }

    /// `the effective textFont` and `textSize` (EFF-2): the object's own if
    /// set, else the nearest one set along its color chain (its groups, its
    /// card, the card's background, the stack), as OpenXTalk does
    /// (observed in OXT-Beyond, 2026-12-23). `None` when nothing sets it.
    pub fn inherited_text(&self, id: ObjId, key: &str) -> Option<String> {
        self.color_chain(id).into_iter().find_map(|owner| {
            let v = self.get(owner)?.props.get(key)?.text().trim().to_string();
            (!v.is_empty()).then_some(v)
        })
    }

    /// `the effective visible` (EFF-5): false when the object or any group
    /// it is in is hidden. Its card and stack don't count: in OXT-Beyond
    /// (2026-12-23) a button on a hidden stack is effectively visible.
    pub fn effectively_visible(&self, id: ObjId) -> Result<bool, XtError> {
        let mut current = Some(id);
        while let Some(c) = current {
            let obj = self.get(c).ok_or_else(gone)?;
            if c != id && !matches!(obj.kind, ObjKind::Group) {
                break;
            }
            if obj
                .props
                .get("visible")
                .is_some_and(|v| v.text() == "false")
            {
                return Ok(false);
            }
            current = obj.parent;
        }
        Ok(true)
    }

    /// Is `prop` (any synonym) one of the eight colors of this object?
    pub fn has_color_prop(&self, id: ObjId, prop: &str) -> bool {
        let key = canonical_prop(&prop.to_lowercase());
        self.get(id).is_some_and(|o| is_color_prop(o.kind, &key))
    }

    /// The color set for `prop` nearest along an object's color chain
    /// (THM-1): its own if set, else its groups', card's, background's, or
    /// stack's; `None` when nothing sets it, and the theme decides (THM-2).
    /// `prop` may be a synonym (`textColor`). An error if `prop` is not a
    /// color.
    pub fn inherited_color(&self, id: ObjId, prop: &str) -> Result<Option<String>, XtError> {
        let key = canonical_prop(&prop.to_lowercase());
        let kind = self.get(id).ok_or_else(gone)?.kind;
        if !is_color_prop(kind, &key) {
            return Err(XtError::new(format!(
                "'the effective {prop}' works for colors, the rect, and the stackAppearance so far"
            )));
        }
        for owner in self.color_chain(id) {
            if let Some(v) = self.get(owner).and_then(|o| o.props.get(&key)) {
                if !v.text().is_empty() {
                    return Ok(Some(v.text().to_string()));
                }
            }
        }
        Ok(None)
    }

    /// The pattern set for a slot nearest along an object's color chain
    /// (PAT-2), whatever colors are nearer, as OpenXTalk's `effective` says;
    /// for `patterns`, all eight. `None` if `prop` isn't a pattern.
    pub fn inherited_pattern(&self, id: ObjId, prop: &str) -> Option<String> {
        let key = canonical_prop(&prop.to_lowercase());
        if key == "patterns" {
            let all = PATTERN_PROPS.map(|p| self.inherited_pattern(id, p).unwrap_or_default());
            return Some(all.join("\n"));
        }
        if !is_pattern_prop(self.get(id)?.kind, &key) {
            return None;
        }
        let chain = self.color_chain(id).into_iter();
        let set = |o| Some(self.get(o)?.props.get(&key)?.text().to_string());
        Some(
            chain
                .filter_map(set)
                .find(|v| !v.is_empty())
                .unwrap_or_default(),
        )
    }

    /// The pattern an object is drawn with in a slot (PAT-2): the nearest
    /// along its color chain, unless a color is nearer.
    pub fn shown_pattern(&self, id: ObjId, slot: usize) -> Option<i64> {
        for owner in self.color_chain(id) {
            let props = &self.get(owner)?.props;
            let text = |key: &str| props.get(key).map(|v| v.text().to_string());
            if let Some(n) = text(PATTERN_PROPS[slot]).filter(|t| !t.is_empty()) {
                return n.parse().ok();
            }
            if text(COLOR_PROPS[slot]).is_some_and(|t| !t.is_empty()) {
                return None;
            }
        }
        None
    }

    // ----- substacks (SUB-1) -------------------------------------------------
    //
    // A substack is a stack whose parent is its mainstack: it isn't one of
    // the mainstack's children (so cards and controls are counted and found
    // as before), but messages go on from it to the mainstack, it is saved
    // in the mainstack's file, and it goes away with it. Substacks have no
    // substacks of their own.

    /// The substacks of a stack, in the order they were made or loaded.
    pub fn substacks(&self, main: ObjId) -> Vec<ObjId> {
        self.stacks
            .iter()
            .copied()
            .filter(|s| self.get(*s).is_some_and(|o| o.parent == Some(main)))
            .collect()
    }

    /// A stack's mainstack: its parent if it is a substack, else itself.
    pub fn mainstack(&self, stack: ObjId) -> ObjId {
        match self.get(stack).and_then(|o| o.parent) {
            Some(p) if self.get(p).is_some_and(|o| o.kind == ObjKind::Stack) => p,
            _ => stack,
        }
    }

    /// Make `stack` a substack of `main`, or a mainstack again when `main`
    /// is itself (SUB-2).
    pub fn set_mainstack(&mut self, stack: ObjId, main: ObjId) -> Result<(), XtError> {
        if main == stack {
            if let Some(o) = self.get_mut(stack) {
                o.parent = None;
            }
            return Ok(());
        }
        if !self.substacks(stack).is_empty() {
            return Err(XtError::new(
                "This stack has substacks of its own, so it can't become a substack",
            ));
        }
        if self.mainstack(main) != main {
            return Err(XtError::new(
                "A substack can't have substacks: choose a mainstack",
            ));
        }
        if let Some(o) = self.get_mut(stack) {
            o.parent = Some(main);
        }
        // Only a mainstack is saved in its own file (SFM-6).
        self.files.remove(&stack);
        Ok(())
    }

    pub fn stack_of(&self, id: ObjId) -> Option<ObjId> {
        let mut current = Some(id);
        while let Some(c) = current {
            let obj = self.get(c)?;
            if obj.kind == ObjKind::Stack {
                return Some(c);
            }
            current = obj.parent;
        }
        None
    }

    /// Where a message goes, in order: the object, its groups, its card, the
    /// card's backgrounds from front to back, and the stack. From a control in
    /// a shared group, the card is the one its stack shows (OBJ-33).
    pub fn path(&self, start: ObjId) -> Vec<ObjId> {
        let mut out = Vec::new();
        let mut current = Some(start);
        while let Some(id) = current {
            let Some(obj) = self.get(id) else { break };
            if !out.contains(&id) {
                out.push(id);
            }
            if obj.kind == ObjKind::Card {
                for background in self.backgrounds(id).into_iter().rev() {
                    if !out.contains(&background) {
                        out.push(background);
                    }
                }
            }
            current = obj.parent;
            if id != start && self.is_shared(id) {
                let card = self.stack_of(id).and_then(|s| self.shown_card(s));
                let on_it = |c: &ObjId| self.get(*c).is_some_and(|o| o.children.contains(&id));
                current = card.filter(on_it).or(current);
            }
        }
        out
    }

    /// BHV-2: the objects whose scripts act as this object's, in order: its
    /// behavior, that object's behavior, and so on. A behavior that can't be
    /// found ends the chain there, and one met again (a loop) is left out.
    pub fn behavior_chain(&self, id: ObjId) -> Vec<ObjId> {
        let mut chain = Vec::new();
        let mut current = id;
        // A chain longer than this is surely a mistake; stop rather than hang.
        while chain.len() < 32 {
            let Some(text) = self
                .get(current)
                .and_then(|o| o.props.get("behavior"))
                .map(|v| v.text().trim().to_string())
                .filter(|t| !t.is_empty())
            else {
                break;
            };
            match self.lookup_ref(&text) {
                Ok(next) if next != id && !chain.contains(&next) => {
                    chain.push(next);
                    current = next;
                }
                _ => break,
            }
        }
        chain
    }

    // ----- shared groups and backgrounds (OBJ-33) ----------------------------

    /// Whether this is a shared group: it belongs to the stack, and any number
    /// of cards can show it.
    pub fn is_shared(&self, id: ObjId) -> bool {
        let Some(obj) = self.get(id).filter(|o| is_group(o.kind)) else {
            return false;
        };
        let owner = obj.parent.and_then(|p| self.get(p));
        owner.is_some_and(|o| o.kind == ObjKind::Stack)
    }

    /// The backgrounds on a card, back to front.
    pub fn backgrounds(&self, card: ObjId) -> Vec<ObjId> {
        self.children_of_kind(card, ObjKind::Background)
    }

    /// Make a card the current one for a moment, without showing it or
    /// telling anyone (MRK-3).
    pub fn visit(&mut self, card: ObjId) {
        self.current_stack = self.stack_of(card);
        self.current_card = Some(card);
        self.bring_in(card);
    }

    /// How far a field is scrolled, right and down (SCL-2).
    pub fn field_scroll(&self, field: ObjId) -> (f64, f64) {
        self.scrolled.get(&field).copied().unwrap_or_default()
    }

    /// GRP-9: whether a group scrolls past what it holds, `across` or down:
    /// its unboundedHScroll or unboundedVScroll, while it has no such
    /// scrollbar.
    fn scrolls_freely(&self, id: ObjId, across: bool) -> bool {
        let (unbounded, bar) = if across {
            ("unboundedhscroll", "hscrollbar")
        } else {
            ("unboundedvscroll", "vscrollbar")
        };
        self.get(id).is_some_and(|o| {
            let on = |name: &str| {
                o.props
                    .get(name)
                    .is_some_and(|v| v.text().eq_ignore_ascii_case("true"))
            };
            is_group(o.kind) && on(unbounded) && !on(bar)
        })
    }

    /// Bring a group's scroll back to where some of what it holds shows.
    fn scroll_within(&mut self, id: ObjId, across: bool) -> Result<(), XtError> {
        let most = self.most_scroll(id, across)?;
        let (mut x, mut y) = self.field_scroll(id);
        let at = if across { &mut x } else { &mut y };
        *at = at.min(most).max(0.0);
        self.scroll_count += 1;
        self.scrolled.insert(id, (x, y));
        self.touch(id);
        self.script_scrolls.insert(id, (x, y, self.scroll_count));
        Ok(())
    }

    /// SCL-8: how far the scrolled groups an object is in have moved it from
    /// where its rect is kept, across and down.
    pub fn scrolled_by(&self, id: ObjId) -> (f64, f64) {
        let mut by = (0.0, 0.0);
        let mut owner = self.get(id).and_then(|o| o.parent);
        while let Some(obj) = owner.and_then(|o| self.get(o)) {
            if is_group(obj.kind) {
                let (x, y) = owner.map(|o| self.field_scroll(o)).unwrap_or_default();
                by = (by.0 + x, by.1 + y);
            }
            owner = obj.parent;
        }
        by
    }

    /// SCL-8: a property as a script reads it. A place is where the object
    /// shows: a scrolled group's parts move with the scroll, as in OXT. What
    /// is kept, saved, and drawn from stays as it is with no scroll.
    pub fn shown_prop_value(&self, id: ObjId, name: &str) -> Result<Value, XtError> {
        let value = self.get_prop_value(id, name)?;
        let (mut x, mut y) = self.scrolled_by(id);
        let key = canonical_prop(&name.to_lowercase());
        let kind = self.get(id).map(|o| o.kind);
        // What a group holds moves with its own scroll too.
        if key.starts_with("formatted") && kind.is_some_and(is_group) {
            let own = self.field_scroll(id);
            (x, y) = (x + own.0, y + own.1);
        }
        if (x, y) == (0.0, 0.0) {
            return Ok(value);
        }
        Ok(match moved_place(&key, kind, value.text(), -x, -y) {
            Some(moved) => Value::from(moved),
            None => value,
        })
    }

    /// SCL-8: a property as a script sets it, a place being where the object
    /// is to show.
    pub fn set_shown_prop_value(
        &mut self,
        id: ObjId,
        name: &str,
        value: Value,
    ) -> Result<(), XtError> {
        let (x, y) = self.scrolled_by(id);
        let moved = if (x, y) == (0.0, 0.0) {
            None
        } else {
            let key = canonical_prop(&name.to_lowercase());
            let kind = self.get(id).map(|o| o.kind);
            moved_place(&key, kind, value.text(), x, y)
        };
        self.set_prop_value(id, name, moved.map(Value::from).unwrap_or(value))
    }

    /// How far a script can scroll a group, across or down: until the end of
    /// what it holds shows (SCL-9). The other scrollbar covers some of it.
    fn most_scroll(&self, id: ObjId, across: bool) -> Result<f64, XtError> {
        let far = |rect: String| {
            rect.split(',')
                .nth(if across { 2 } else { 3 })
                .and_then(|n| n.trim().parse::<f64>().ok())
                .unwrap_or_default()
        };
        let other = if across { "vscrollbar" } else { "hscrollbar" };
        let bar = if self.get_prop(id, other)? == "true" {
            let width = self.get_prop(id, "scrollbarwidth")?;
            width.trim().parse::<f64>().unwrap_or_default()
        } else {
            0.0
        };
        let most = far(self.get_prop(id, "formattedrect")?) - far(self.get_prop(id, "rect")?);
        Ok((most + bar).max(0.0).round())
    }

    pub fn person_scrolled(&mut self, field: ObjId, x: f64, y: f64) {
        self.scrolled.insert(field, (x, y));
        self.touch(field);
    }

    pub fn scrolled_by_script(&self, field: ObjId) -> Option<(f64, f64, u64)> {
        self.script_scrolls.get(&field).copied()
    }

    /// Put a shared group on a card: in front, as the `place` command does, or
    /// behind the card's own controls (in front of other backgrounds).
    pub fn place(&mut self, group: ObjId, card: ObjId, in_front: bool) {
        let shown = self.bring_in(card);
        let is_background =
            |w: &World, id: ObjId| w.get(id).is_some_and(|o| o.kind == ObjKind::Background);
        let at = match self.get(card) {
            Some(c) if c.children.contains(&group) => return,
            Some(c) if !in_front => c
                .children
                .iter()
                .take_while(|c| is_background(self, **c))
                .count(),
            Some(c) => c.children.len(),
            None => return,
        };
        if let Some(c) = self.get_mut(card) {
            c.children.insert(at, group);
        }
        self.restore(card);
        if let Some(shown) = shown {
            self.bring_in(shown);
        }
    }

    /// Take a shared group off a card. It stays in the stack, and the card
    /// keeps its own texts in it, for when it is placed again.
    pub fn unplace(&mut self, group: ObjId, card: ObjId) {
        let shown = self.bring_in(card);
        self.put_away(card);
        if let Some(c) = self.get_mut(card) {
            c.children.retain(|c| *c != group);
        }
        self.restore(card);
        if let Some(shown) = shown {
            self.bring_in(shown);
        }
    }

    /// `set the sharedBehavior of group "Nav" to true`: the group belongs to
    /// the stack from now on, or to its one card again.
    pub fn set_shared(&mut self, group: ObjId, shared: bool) -> Result<(), XtError> {
        if self.is_shared(group) == shared {
            return Ok(());
        }
        let stack = self.stack_of(group).ok_or_else(gone)?;
        let (card, owner) = if shared {
            let owner = self.get(group).and_then(|o| o.parent).ok_or_else(gone)?;
            if self.get(owner).map(|o| o.kind) != Some(ObjKind::Card) {
                return Err(XtError::new("A group inside another group can't be shared"));
            }
            (owner, stack)
        } else {
            let mut on = self.children_of_kind(stack, ObjKind::Card);
            on.retain(|c| self.get(*c).is_some_and(|o| o.children.contains(&group)));
            let [card] = on[..] else {
                return Err(XtError::new(
                    "A shared group must be on exactly one card to become that card's own",
                ));
            };
            (card, card)
        };
        // The texts in its fields now are that card's.
        let shown = self.bring_in(card);
        if shared {
            if let Some(s) = self.get_mut(stack) {
                s.children.push(group);
            }
        } else if let Some(s) = self.get_mut(stack) {
            s.children.retain(|c| *c != group);
        }
        if let Some(g) = self.get_mut(group) {
            g.parent = Some(owner);
            g.kind = ObjKind::Group;
        }
        if let Some(shown) = shown {
            self.bring_in(shown);
        }
        Ok(())
    }

    /// `set the backgroundBehavior of group "Nav" to true`: it is a background
    /// from now on, and shared. It stays at its layer, as in OpenXTalk.
    pub fn set_background(&mut self, group: ObjId, background: bool) -> Result<(), XtError> {
        if background {
            self.set_shared(group, true)?;
        }
        if let Some(g) = self.get_mut(group) {
            g.kind = if background {
                ObjKind::Background
            } else {
                ObjKind::Group
            };
        }
        Ok(())
    }

    // ----- windows (WIN-1 to WIN-3) -----------------------------------------

    /// Make `card` the current card. Its stack becomes the current stack and
    /// comes to the front of the open stacks, and the stack that was current
    /// remembers the card it was showing.
    pub fn show(&mut self, card: ObjId) {
        if let (Some(stack), Some(current)) = (self.current_stack, self.current_card) {
            self.shown.insert(stack, current);
        }
        let stack = self.stack_of(card);
        self.current_stack = stack;
        self.current_card = Some(card);
        self.shows += 1;
        if let Some(stack) = stack {
            self.shown.insert(stack, card);
            self.open.retain(|s| *s != stack);
            self.open.insert(0, stack);
        }
        self.bring_in(card);
    }

    /// Make a stack the default one (WIN-14): what `this card` and
    /// references without a stack mean. Its window doesn't open or move.
    pub fn set_default(&mut self, stack: ObjId) {
        let card = self.shown_card(stack);
        if let (Some(old), Some(current)) = (self.current_stack, self.current_card) {
            self.shown.insert(old, current);
        }
        self.current_stack = Some(stack);
        self.current_card = card;
    }

    // ----- text for each card (OBJ-32) ---------------------------------------
    //
    // A field on a background has a text for each card, but is one object
    // with one `text`. That `text` is always the one of the card its stack
    // shows. Showing another card puts the old card's texts away, with the
    // card, and brings in the new one's, so everything that draws, reads, or
    // edits a field works as it does for any other field.

    /// The property a control on a background has for each card: a field's
    /// text unless its `sharedText` is true, and a button's hilite if its
    /// `sharedHilite` is false. With it, the value a new card has.
    fn own_prop(&self, id: ObjId) -> Option<(&'static str, &'static str)> {
        let obj = self.get(id)?;
        let is = |prop: &str, value: &str| obj.props.get(prop).is_some_and(|v| v.text() == value);
        match obj.kind {
            ObjKind::Field if !is("sharedtext", "true") => Some(("text", "")),
            ObjKind::Button if is("sharedhilite", "false") => Some(("hilite", "false")),
            _ => None,
        }
    }

    /// The controls of the shared groups on a card, with those in groups.
    fn background_controls(&self, card: ObjId) -> Vec<ObjId> {
        let mut out = Vec::new();
        let mut holders = self
            .get(card)
            .map(|c| c.children.clone())
            .unwrap_or_default();
        holders.retain(|c| self.is_shared(*c));
        while let Some(holder) = holders.pop() {
            for &child in self.get(holder).map_or(&[][..], |o| &o.children) {
                out.push(child);
                holders.push(child);
            }
        }
        out
    }

    /// Put a card's own texts and hilites away, with the card.
    fn put_away(&mut self, card: ObjId) {
        for id in self.background_controls(card) {
            self.put_away_one(card, id);
        }
    }

    fn put_away_one(&mut self, card: ObjId, id: ObjId) {
        let Some((prop, default)) = self.own_prop(id) else {
            return;
        };
        let Some(obj) = self.get_mut(id) else {
            return;
        };
        let value = obj.props.insert(prop.to_string(), Value::from(default));
        let styles = std::mem::take(&mut obj.styles);
        let value = value.filter(|v| v.text() != default);
        if let Some(card) = self.get_mut(card) {
            match value {
                Some(v) => card.own.insert(id, (v, styles)),
                None => card.own.remove(&id),
            };
        }
    }

    /// Make the background's fields and buttons hold `card`'s own texts and
    /// hilites. Returns the card whose they were.
    pub fn bring_in(&mut self, card: ObjId) -> Option<ObjId> {
        let stack = self.stack_of(card)?;
        let old = self.live.get(&stack).copied();
        if old == Some(card) {
            return old;
        }
        if let Some(old) = old {
            self.put_away(old);
        }
        self.live.insert(stack, card);
        self.restore(card);
        old
    }

    /// Put the values a card keeps for itself back in its controls.
    fn restore(&mut self, card: ObjId) {
        for id in self.background_controls(card) {
            self.restore_one(card, id);
        }
    }

    fn restore_one(&mut self, card: ObjId, id: ObjId) {
        let Some((prop, _)) = self.own_prop(id) else {
            return;
        };
        let kept = self.get_mut(card).and_then(|c| c.own.remove(&id));
        if let (Some((value, styles)), Some(obj)) = (kept, self.get_mut(id)) {
            obj.props.insert(prop.to_string(), value);
            obj.styles = styles;
        }
    }

    /// Whether `control` has a value of its own on `card`, and it isn't in
    /// the control now.
    pub fn is_put_away(&self, control: ObjId, card: ObjId) -> bool {
        self.own_prop(control).is_some()
            && self.stack_of(card).and_then(|s| self.live.get(&s)) != Some(&card)
            && self.background_controls(card).contains(&control)
    }

    /// A field's text on a card.
    pub fn text_on(&self, field: ObjId, card: ObjId) -> String {
        if self.is_put_away(field, card) {
            let kept = self.get(card).and_then(|c| c.own.get(&field));
            return kept.map(|(v, _)| v.text().to_string()).unwrap_or_default();
        }
        self.get_prop(field, "text").unwrap_or_default()
    }

    /// A reference to a control as it is on one card: `field id 5 of card id
    /// 3 of stack id 1`.
    pub fn ref_on_card(&self, control: ObjId, card: ObjId) -> Option<String> {
        let full = self.ref_string(control)?;
        let (own, stack) = full.split_once(" of ")?;
        Some(format!(
            "{own} of card id {} of {stack}",
            self.get(card)?.id
        ))
    }

    /// The card such a reference names.
    pub fn card_of_ref(&self, text: &str) -> Option<ObjId> {
        let rest = text.split_once(" of card id ")?.1;
        self.lookup_ref(&format!("card id {rest}")).ok()
    }

    /// What a card keeps for its background's controls, for saving.
    fn export_own(&self, card: ObjId) -> Result<Vec<(i64, String, Value)>, XtError> {
        let is_live = self.stack_of(card).and_then(|s| self.live.get(&s)) == Some(&card);
        let mut out = Vec::new();
        for id in self.background_controls(card) {
            let (Some(obj), Some(c)) = (self.get(id), self.get(card)) else {
                continue;
            };
            let in_place = self.own_prop(id).filter(|_| is_live);
            let (value, styles) = match (in_place, c.own.get(&id)) {
                (Some((prop, default)), _) => match obj.props.get(prop) {
                    Some(v) if v.text() != default => (v, &obj.styles),
                    _ => continue,
                },
                (None, Some((v, s))) => (v, s),
                (None, None) => continue,
            };
            out.push(if obj.kind == ObjKind::Button {
                (obj.id, "hilite".to_string(), value.clone())
            } else if styles.is_plain() {
                (obj.id, "text".to_string(), value.clone())
            } else {
                let html = crate::styles::to_html(value.text(), styles);
                (obj.id, "htmltext".to_string(), Value::from(html))
            });
        }
        out.sort_by_key(|(id, _, _)| *id);
        Ok(out)
    }

    /// The other way: give a card from a file what it keeps.
    fn import_own(
        &mut self,
        card: ObjId,
        own: &[(i64, String, Value)],
        new_of_old: &HashMap<i64, ObjId>,
    ) -> Result<(), XtError> {
        for (id, prop, value) in own {
            let control = new_of_old.get(id).copied().ok_or_else(|| {
                XtError::new(format!(
                    "A card keeps the {prop} of the control id {id}, which is not in the file"
                ))
            })?;
            let kept = if prop == "htmltext" {
                let (text, runs) = crate::styles::from_form(prop, value.text())?;
                (Value::from(text), runs)
            } else {
                (value.clone(), Default::default())
            };
            if let Some(c) = self.get_mut(card) {
                c.own.insert(control, kept);
            }
        }
        Ok(())
    }

    /// The card a stack shows: the current card for the current stack,
    /// otherwise the card it showed last, or its first card.
    pub fn shown_card(&self, stack: ObjId) -> Option<ObjId> {
        if self.current_stack == Some(stack) {
            if let Some(card) = self.current_card.filter(|c| self.get(*c).is_some()) {
                return Some(card);
            }
        }
        self.shown
            .get(&stack)
            .copied()
            .filter(|c| self.get(*c).is_some() && self.stack_of(*c) == Some(stack))
            .or_else(|| self.first_card(stack))
    }

    /// Close a stack's window: it stays in memory, so `go` opens it again.
    /// When it was the current stack, the stack now in front becomes current.
    pub fn close(&mut self, stack: ObjId) {
        self.open.retain(|s| *s != stack);
        if self.current_stack == Some(stack) {
            if let Some(card) = self.current_card {
                self.shown.insert(stack, card);
            }
            if let Some(next) = self.open.first().copied() {
                if let Some(card) = self.shown_card(next) {
                    self.show(card);
                }
            }
        }
    }

    /// The rect around the visible objects a card or group holds (MSR-2);
    /// `None` without any. A background isn't a box of its own: what it holds
    /// is on the card.
    fn content_rect(&self, id: ObjId) -> Option<[f64; 4]> {
        let mut around: Option<[f64; 4]> = None;
        for &child in &self.get(id)?.children {
            let Some(obj) = self.get(child) else { continue };
            let hidden = self.get_prop(child, "visible").is_ok_and(|v| v == "false");
            if hidden || !has_rect(obj.kind) {
                continue;
            }
            let rect = if obj.kind == ObjKind::Background {
                self.content_rect(child)
            } else {
                obj.props.get("rect").and_then(|r| parse_rect(r.text()))
            };
            around = match (around, rect) {
                (Some(a), Some(b)) => Some([
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ]),
                (a, b) => a.or(b),
            };
        }
        around
    }

    /// `the formattedRect` (MSR-2), as observed in OpenXTalk: an empty card's
    /// is the point at its middle, and a group's has its margins around it.
    fn formatted_rect(&self, id: ObjId) -> [f64; 4] {
        let Some([l, t, r, b]) = self.content_rect(id) else {
            let loc = self.get_prop(id, "loc").unwrap_or_default();
            let (x, y) = parse_point(&loc).unwrap_or_default();
            return [x, y, x, y];
        };
        if self.get(id).is_some_and(|o| o.kind == ObjKind::Card) {
            return [l, t, r, b];
        }
        let [left, top, right, bottom] = self.margins_of(id);
        [l - left, t - top, r + right, b + bottom]
    }

    /// How far a stack's window is scrolled over the card it shows (WIN-15).
    /// It never goes past the controls that reach outside the window.
    pub fn scroll_of(&self, stack: ObjId) -> (f64, f64) {
        let Some(&(x, y)) = self.scrolled.get(&stack) else {
            return (0.0, 0.0);
        };
        let side = |name| {
            let v = self.get_prop(stack, name).unwrap_or_default();
            v.parse::<f64>().unwrap_or(0.0)
        };
        let [l, t, r, b] = self
            .shown_card(stack)
            .and_then(|card| self.content_rect(card))
            .unwrap_or_default();
        let within = |at: f64, low: f64, high: f64| at.min(high.max(0.0)).max(low.min(0.0));
        (
            within(x, l, r - side("width")),
            within(y, t, b - side("height")),
        )
    }

    pub fn is_iconic(&self, stack: ObjId) -> bool {
        self.iconic.contains(&stack)
    }

    pub fn set_iconic(&mut self, stack: ObjId, iconic: bool) {
        if iconic {
            self.iconic.insert(stack);
        } else {
            self.iconic.remove(&stack);
        }
    }

    /// `the topStack` (WIN-19): the frontmost open stack that isn't a
    /// palette, as LiveCode's dictionary describes it (the front window of
    /// the lowest mode), so a palette such as the message box (MSG-3) in
    /// front doesn't take the place of the stack the person works in. Only
    /// palettes, or nothing, open: the frontmost.
    pub fn top_stack(&self) -> Option<ObjId> {
        self.open
            .iter()
            .copied()
            .find(|&s| self.mode_of(s) != "palette" && !is_menu_mode(self.mode_of(s)))
            .or_else(|| self.open.first().copied())
    }

    pub fn mode_of(&self, stack: ObjId) -> &str {
        self.modes.get(&stack).map_or("toplevel", String::as_str)
    }

    /// `the mode of stack` as a script reads it (WIN-2): OpenXTalk's number,
    /// as its Dictionary lists them: 0 closed but in memory, 1 an editable
    /// window, 2 one whose cantModify is true, 3 modeless, 4 palette,
    /// 5 modal, 6 sheet, 7 pulldown, 8 popup, 9 option menu.
    pub fn mode_number(&self, stack: ObjId) -> u8 {
        if !self.open.contains(&stack) {
            return 0;
        }
        match self.mode_of(stack) {
            "modeless" => 3,
            "palette" => 4,
            "modal" => 5,
            "sheet" => 6,
            "pulldown" => 7,
            "popup" => 8,
            "option" => 9,
            _ if self
                .get_prop(stack, "cantmodify")
                .is_ok_and(|v| v == "true") =>
            {
                2
            }
            _ => 1,
        }
    }

    pub fn set_mode(&mut self, stack: ObjId, mode: &str) {
        if mode == "toplevel" {
            self.modes.remove(&stack);
        } else {
            self.modes.insert(stack, mode.to_string());
        }
    }

    pub fn first_card(&self, stack: ObjId) -> Option<ObjId> {
        self.children_of_kind(stack, ObjKind::Card).first().copied()
    }

    // ----- stack trees -------------------------------------------------------

    /// The stack (or any object) as a tree of plain data, for saving.
    pub fn export(&self, id: ObjId) -> Result<PartNode, XtError> {
        let obj = self.get(id).ok_or_else(gone)?;
        let defaults = self.kinds.props(obj.kind);
        let mut props: Vec<(String, Value)> = obj
            .props
            .iter()
            .filter(|(k, v)| {
                // PRP-16: the set chosen is a script's, for now; the sets
                // themselves are saved.
                if matches!(k.as_str(), "script" | "custompropertyset") {
                    return false;
                }
                // LFD-5: a list opens locked, so one a script unlocked says so.
                if k.as_str() == "locktext"
                    && (obj.props.get("listbehavior")).is_some_and(|l| l.text() == "true")
                {
                    return true;
                }
                // An array is never a default, so it is always kept.
                if v.is_array() {
                    return true;
                }
                let default = if k.as_str() == "name" {
                    Some("")
                } else {
                    defaults
                        .iter()
                        .find(|d| d.name == k.as_str())
                        .map(|d| d.default.as_str())
                };
                default != Some(v.text())
            })
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        // A styled field is saved as its htmlText, which carries its text
        // too (STY-1, SFH-11).
        if obj.kind == ObjKind::Field && !obj.styles.is_plain() {
            props.retain(|(k, _)| k != "text");
            props.push((
                "htmltext".to_string(),
                Value::from(self.form_of(id, "htmltext", None)?),
            ));
        }
        // What belongs to the card shown now is saved with that card (OBJ-32).
        let live = self.stack_of(id).and_then(|s| self.live.get(&s));
        if let (Some((prop, _)), Some(card)) = (self.own_prop(id), live) {
            if self.background_controls(*card).contains(&id) {
                props.retain(|(k, _)| k != prop && (prop != "text" || k != "htmltext"));
            }
        }
        // WIN-50: a fullscreen stack is saved with the rect it goes back to.
        if let Some(rect) = self.fullscreen.get(&id) {
            props.retain(|(k, _)| k != "rect");
            props.push(("rect".to_string(), rect.as_str().into()));
        }
        let own = match obj.kind {
            ObjKind::Card => self.export_own(id)?,
            _ => Vec::new(),
        };
        props.sort_by(|a, b| a.0.cmp(&b.0));
        // The background at the back of a card is written with the card, and
        // any other shared group on it as a `placed` entry (OBJ-33).
        let mut background = None;
        let mut children = Vec::with_capacity(obj.children.len());
        for (i, &child) in obj.children.iter().enumerate() {
            match self.get(child) {
                Some(c) if obj.kind == ObjKind::Card && c.parent != Some(id) => {
                    if i == 0 && c.kind == ObjKind::Background {
                        background = Some(c.id);
                    } else {
                        children.push(PartNode {
                            kind: PLACED.to_string(),
                            id: c.id,
                            ..PartNode::default()
                        });
                    }
                }
                _ => children.push(self.export(child)?),
            }
        }
        // A mainstack's substacks are saved inside it, after its own
        // objects (SUB-3).
        if obj.kind == ObjKind::Stack {
            for sub in self.substacks(id) {
                children.push(self.export(sub)?);
            }
        }
        Ok(PartNode {
            kind: kind_name(obj.kind).to_string(),
            id: obj.id,
            props,
            script: obj
                .props
                .get("script")
                .map(|v| v.text().to_string())
                .unwrap_or_default(),
            background,
            own,
            part: obj.part.clone(),
            part_files: Vec::new(),
            notes: Vec::new(),
            imported: false,
            children,
        })
    }

    /// Build a stack from a tree, for opening (SFM-2). Returns the new stack
    /// and every object that has a script, so the caller can compile them.
    ///
    /// Ids are kept when none of them is in use already. Ids are unique in
    /// the whole engine for now, not per stack, so when any id clashes every
    /// object of the opened stack gets a fresh id instead (SFM-3).
    pub fn import_stack(
        &mut self,
        tree: &PartNode,
    ) -> Result<(ObjId, Vec<(ObjId, String)>), XtError> {
        let (stack, mut scripts) = self.import_one_stack(tree, None)?;
        // Its substacks (SUB-3), each with ids of its own; none may have
        // substacks of its own. If one can't be built, none of it stays.
        for sub in tree.children.iter().filter(|c| is_stack_node(c)) {
            match self.import_one_stack(sub, Some(stack)) {
                Ok((_, more)) => scripts.extend(more),
                Err(e) => {
                    self.delete(stack);
                    return Err(e);
                }
            }
        }
        Ok((stack, scripts))
    }

    /// One stack from a tree, without its substacks; a substack when
    /// `main` is given.
    fn import_one_stack(
        &mut self,
        tree: &PartNode,
        main: Option<ObjId>,
    ) -> Result<(ObjId, Vec<(ObjId, String)>), XtError> {
        if main.is_some() && tree.children.iter().any(is_stack_node) {
            return Err(XtError::new(format!(
                "The substack id {} has substacks of its own, which a substack can't have",
                tree.id
            )));
        }
        if kind_of_word(&tree.kind) != Some((ObjKind::Stack, false)) {
            return Err(XtError::new(format!(
                "Expected a stack at the top of the file but found a {}",
                tree.kind
            )));
        }
        // Ids inside the stack are its own, so they are always kept. Only
        // the stack's id must be unique in the engine: if another open stack
        // has it, the opened stack gets a fresh one (SFM-3).
        let mut ids = Vec::new();
        for child in tree.children.iter().filter(|c| !is_stack_node(c)) {
            collect_ids(child, &mut ids);
        }
        let mut seen = std::collections::HashSet::new();
        let mut own = tree.children.iter().filter(|c| !is_stack_node(c));
        let impossible = own.find_map(impossible_id);
        for id in impossible.into_iter().chain(ids) {
            if Some(id) == impossible || !seen.insert(id) {
                return Err(XtError::new(format!(
                    "The stack file uses the object id {id} more than once, or an id below 1"
                )));
            }
        }
        let stack_id = (tree.id >= 1 && !self.stack_ids.contains_key(&tree.id)).then_some(tree.id);
        let stack = self.create_with_id(ObjKind::Stack, "", None, stack_id);
        let mut new_of_old = HashMap::new();
        let mut scripts = Vec::new();
        let built = self.set_imported_props(stack, tree).and_then(|()| {
            if !tree.script.is_empty() {
                scripts.push((stack, tree.script.clone()));
            }
            for child in tree.children.iter().filter(|c| !is_stack_node(c)) {
                self.import_node(child, stack, &mut new_of_old, &mut scripts)?;
            }
            Ok(())
        });
        if let Err(e) = built {
            // Remove whatever was made before the problem was found.
            self.delete(stack);
            return Err(e);
        }
        // Cards name their shared groups by id, so link them once all exist.
        for node in tree
            .children
            .iter()
            .filter(|c| c.kind.eq_ignore_ascii_case("card"))
        {
            let placed = node.children.iter().map(|c| (c.id, c.kind == PLACED));
            let mut children = Vec::new();
            for (id, shared) in node.background.map(|b| (b, true)).into_iter().chain(placed) {
                match new_of_old.get(&id) {
                    Some(&child) if !shared || self.is_shared(child) => children.push(child),
                    _ => {
                        self.delete(stack);
                        return Err(XtError::new(format!(
                            "Card id {} uses background id {id}, which is not in the file",
                            node.id
                        )));
                    }
                }
            }
            if let Some(c) = self.get_mut(new_of_old[&node.id]) {
                c.children = children;
            }
        }
        // Every stack used to have a background, used or not. One with nothing
        // in it, no name, and no script is left out.
        for node in &tree.children {
            let empty = node.children.is_empty() && node.props.is_empty() && node.script.is_empty();
            if node.kind.eq_ignore_ascii_case("background") && empty {
                self.delete(new_of_old[&node.id]);
            }
        }
        let Some(first) = self.first_card(stack) else {
            self.delete(stack);
            return Err(XtError::new("The stack in the file has no cards"));
        };
        // A text kept with a background's field, not with a card, is the same
        // on every card: every file was like that before OBJ-32.
        for card in self.children_of_kind(stack, ObjKind::Card) {
            for id in self.background_controls(card) {
                if let Some(o) = self.get_mut(id).filter(|o| o.kind == ObjKind::Field) {
                    if o.props.get("text").is_some_and(|t| !t.text().is_empty()) {
                        o.props
                            .insert("sharedtext".to_string(), Value::from("true"));
                    }
                }
            }
        }
        for node in tree.children.iter().filter(|c| !c.own.is_empty()) {
            if let Err(e) = self.import_own(new_of_old[&node.id], &node.own, &new_of_old) {
                self.delete(stack);
                return Err(e);
            }
        }
        self.bring_in(first);
        if let Some(main) = main {
            if let Some(o) = self.get_mut(stack) {
                o.parent = Some(main);
            }
        }
        self.stacks.push(stack);
        Ok((stack, scripts))
    }

    fn set_imported_props(&mut self, obj: ObjId, node: &PartNode) -> Result<(), XtError> {
        let before = std::mem::replace(&mut self.opening, true);
        let done = self.set_saved_props(obj, node);
        self.opening = before;
        done
    }

    fn set_saved_props(&mut self, obj: ObjId, node: &PartNode) -> Result<(), XtError> {
        // A graphic's points are kept exactly as saved, after everything
        // else: setting them would refit the rect, and setting the rect
        // after them would move them (GRC-2).
        let mut points = None;
        for (name, value) in &node.props {
            // A card has no rect of its own (OBJ-40); older files may hold one
            // that a script set when it was only a custom property.
            if is_rect_key(name) && self.get(obj).is_some_and(|o| o.kind == ObjKind::Card) {
                continue;
            }
            if name == "points" && self.get(obj).is_some_and(|o| o.kind == ObjKind::Graphic) {
                points = Some(value.text().to_string());
                continue;
            }
            // SCB-2: a scrollbar's orientation is its shape, so one a file
            // stored (older libreXTalk stacks, imports) is left to its rect.
            if name.eq_ignore_ascii_case("orientation")
                && self.get(obj).is_some_and(|o| o.kind == ObjKind::Scrollbar)
            {
                continue;
            }
            if let Err(e) = self.set_prop_value(obj, name, value.clone()) {
                // From another program (OXT-10): leave that property out
                // and say so, rather than refuse the stack.
                if let Some(notes) = self.import_notes.as_mut() {
                    notes.push(format!(
                        "The {name} of {} id {} ({}) wasn't kept: {}",
                        node.kind,
                        node.id,
                        value.text(),
                        e.message
                    ));
                    continue;
                }
                return Err(XtError::new(format!(
                    "The {name} of {} id {} in the file is wrong: {}",
                    node.kind, node.id, e.message
                )));
            }
        }
        if let (Some(points), Some(o)) = (points, self.get_mut(obj)) {
            o.props.insert("points".to_string(), Value::from(points));
        }
        Ok(())
    }

    fn import_node(
        &mut self,
        node: &PartNode,
        parent: ObjId,
        new_of_old: &mut HashMap<i64, ObjId>,
        scripts: &mut Vec<(ObjId, String)>,
    ) -> Result<(), XtError> {
        let kind = match kind_of_word(&node.kind) {
            Some((kind, false)) => kind,
            _ => {
                return Err(XtError::new(format!(
                    "Unknown kind of object: {}",
                    node.kind
                )))
            }
        };
        if let Some(p) = self.get(parent) {
            if !may_contain(p.kind, kind) {
                let message = format!(
                    "{} id {} can't hold a {} (id {})",
                    kind_name(p.kind),
                    p.id,
                    node.kind,
                    node.id
                );
                return Err(XtError::new(message));
            }
        }
        let created = self.create_with_id(kind, "", Some(parent), Some(node.id));
        if let Some(o) = self.get_mut(created) {
            o.part = node.part.clone();
        }
        new_of_old.insert(node.id, created);
        self.set_imported_props(created, node)?;
        if !node.script.is_empty() {
            scripts.push((created, node.script.clone()));
        }
        for child in node.children.iter().filter(|c| c.kind != PLACED) {
            self.import_node(child, created, new_of_old, scripts)?;
        }
        Ok(())
    }

    // ----- copies (CPY) -------------------------------------------------------

    /// An object as it is now, ready to be put somewhere else.
    /// What was copied, for another program's clipboard form (CPY-11): each
    /// object on its own, the script's custom properties apart from the
    /// engine's (`Host::write_objects`).
    pub fn for_elsewhere(&self, copied: &[Copied]) -> Vec<PartNode> {
        let mut nodes: Vec<PartNode> = copied.iter().map(Copied::whole).collect();
        for node in &mut nodes {
            self.custom_apart(node);
        }
        nodes
    }

    /// Each object's own custom properties together in an array without a
    /// name, apart from the engine's (CPY-11, OXT-20).
    pub fn custom_apart(&self, node: &mut PartNode) {
        let kind = kind_of_word(&node.kind).map(|(kind, _)| kind);
        let mut custom = crate::Array::new();
        node.props.retain(|(name, value)| {
            // A widget's kind and state are the engine's (OXT-7, WID-4).
            let widget = matches!(name.as_str(), "widgetkind" | "widgetstate");
            // An array of the script's own is a set or one value, as the
            // customPropertySets says (PRP-16).
            let own = !(value.is_array() && is_engines(name))
                && !widget
                && kind.is_some_and(|k| !self.kinds.is_builtin(k, name));
            if own {
                custom.set(name, value.clone());
            }
            !own
        });
        if !custom.is_empty() {
            node.props.push((String::new(), Value::from(custom)));
        }
        for child in &mut node.children {
            self.custom_apart(child);
        }
    }

    pub fn copied(&self, id: ObjId) -> Result<Copied, XtError> {
        let stack = self.stack_of(id).ok_or_else(gone)?;
        let kind = self.get(id).map(|o| o.kind).ok_or_else(gone)?;
        if kind == ObjKind::Stack {
            return Err(XtError::new("A stack can be cloned, not copied"));
        }
        let mut node = self.export(id)?;
        let mut groups = Vec::new();
        if kind == ObjKind::Card {
            // With it, the shared groups it shows (OBJ-33).
            for &child in &self.get(id).ok_or_else(gone)?.children {
                if self.is_shared(child) {
                    groups.push(self.export(child)?);
                }
            }
        } else {
            self.keep_shown(&mut node, stack);
            if is_group(kind) {
                node.kind = kind_name(ObjKind::Group).to_string();
            }
        }
        Ok(Copied {
            node,
            groups,
            from: Some(stack),
        })
    }

    /// A background's field is saved without its text, which is the card's
    /// (OBJ-32). A copy of the field alone keeps the text it shows.
    fn keep_shown(&self, node: &mut PartNode, stack: ObjId) {
        let id = self.by_id.get(&(stack, node.id)).copied();
        if let Some((id, (prop, _))) = id.and_then(|id| Some((id, self.own_prop(id)?))) {
            let saved = |(k, _): &(String, Value)| k == prop || (prop == "text" && k == "htmltext");
            if !node.props.iter().any(saved) {
                let styled = self.get(id).is_some_and(|o| !o.styles.is_plain());
                let form = if styled { "htmltext" } else { prop };
                if let Ok(value) = self.get_prop(id, form) {
                    node.props.push((form.to_string(), Value::from(value)));
                }
            }
        }
        for child in &mut node.children {
            self.keep_shown(child, stack);
        }
    }

    /// Put a copy on a card, in a group, or in a stack. Returns it, and the
    /// scripts to compile.
    pub fn add_copy(
        &mut self,
        copied: &Copied,
        place: ObjId,
    ) -> Result<(ObjId, Vec<(ObjId, String)>), XtError> {
        let mut place = place;
        let mut holder = self.get(place).map(|o| o.kind).ok_or_else(gone)?;
        // CPY-13: a control copied to a stack goes on the card it shows.
        if holder == ObjKind::Stack && !copied.is_card() {
            place = self.shown_card(place).ok_or_else(gone)?;
            holder = ObjKind::Card;
        }
        if (holder == ObjKind::Stack) != copied.is_card() {
            return Err(XtError::new(
                "Cards can be copied to a stack, and controls to a card, a group, or a stack",
            ));
        }
        let mut scripts = Vec::new();
        if !copied.is_card() {
            let made = self.add_node(&copied.node, place, &mut scripts)?;
            return Ok((made[&copied.node.id], scripts));
        }
        // In the same stack, the card shows the same shared groups. Another
        // stack gets copies of them.
        let mut shared = HashMap::new();
        for group in &copied.groups {
            let here = self.by_id.get(&(place, group.id)).copied();
            if copied.from == Some(place) && here.is_some_and(|g| self.is_shared(g)) {
                let mut ids = Vec::new();
                collect_ids(group, &mut ids);
                let known = ids
                    .iter()
                    .filter_map(|id| Some((*id, *self.by_id.get(&(place, *id))?)));
                shared.extend(known);
            } else {
                shared.extend(self.add_node(group, place, &mut scripts)?);
            }
        }
        let node = &copied.node;
        let own = self.add_node(node, place, &mut scripts)?;
        let card = own[&node.id];
        let children = node
            .background
            .iter()
            .filter_map(|b| shared.get(b))
            .chain(node.children.iter().filter_map(|c| {
                let from = if c.kind == PLACED { &shared } else { &own };
                from.get(&c.id)
            }))
            .copied()
            .collect();
        if let Some(c) = self.get_mut(card) {
            c.children = children;
        }
        // What it keeps for a control deleted since has nowhere to go.
        let kept: Vec<_> = node
            .own
            .iter()
            .filter(|(id, _, _)| shared.contains_key(id))
            .cloned()
            .collect();
        self.import_own(card, &kept, &shared)?;
        // It comes after the card shown now.
        let after = self.shown_card(place);
        if let Some(s) = self.get_mut(place) {
            s.children.retain(|c| *c != card);
            let at = s.children.iter().position(|c| Some(*c) == after);
            s.children
                .insert(at.map_or(s.children.len(), |i| i + 1), card);
        }
        Ok((card, scripts))
    }

    /// Make what a tree describes, with new ids. Returns the new object for
    /// each old id.
    fn add_node(
        &mut self,
        node: &PartNode,
        parent: ObjId,
        scripts: &mut Vec<(ObjId, String)>,
    ) -> Result<HashMap<i64, ObjId>, XtError> {
        fn renumber(node: &mut PartNode, next: &mut i64) {
            *next += 1;
            node.id = *next;
            for child in node.children.iter_mut().filter(|c| c.kind != PLACED) {
                renumber(child, next);
            }
        }
        let stack = self.stack_of(parent).ok_or_else(gone)?;
        let mut new = node.clone();
        renumber(
            &mut new,
            &mut self.next_ids.get(&stack).copied().unwrap_or(0),
        );
        let mut made = HashMap::new();
        if let Err(e) = self.import_node(&new, parent, &mut made, scripts) {
            if let Some(&partial) = made.get(&new.id) {
                self.delete(partial);
            }
            return Err(e);
        }
        let (mut old_ids, mut new_ids) = (Vec::new(), Vec::new());
        collect_ids(node, &mut old_ids);
        collect_ids(&new, &mut new_ids);
        Ok(old_ids
            .into_iter()
            .zip(new_ids)
            .map(|(old, new)| (old, made[&new]))
            .collect())
    }

    // ----- grouping (GRP) -----------------------------------------------------

    /// Put controls into a new group, at the layer of the one in front.
    pub fn group(&mut self, members: &[ObjId]) -> Result<ObjId, XtError> {
        let holder = members
            .first()
            .and_then(|m| self.get(*m)?.parent)
            .ok_or_else(|| XtError::new("No objects are selected to group"))?;
        let together = |m: &ObjId| {
            self.get(*m)
                .is_some_and(|o| is_control(o.kind) && o.parent == Some(holder))
        };
        // A shared group's parent is the stack.
        let in_stack = self.get(holder).map(|o| o.kind) == Some(ObjKind::Stack);
        if in_stack || !members.iter().all(together) {
            return Err(XtError::new(
                "Only controls on the same card, or in the same group, can be grouped, and not shared groups",
            ));
        }
        let group = self.create(ObjKind::Group, "", Some(holder));
        let Some(h) = self.get_mut(holder) else {
            return Err(gone());
        };
        // In their order on the card, whatever order they were named in.
        let children: Vec<ObjId> = h
            .children
            .iter()
            .filter(|c| members.contains(c))
            .copied()
            .collect();
        let front = h.children.iter().rposition(|c| members.contains(c));
        h.children.retain(|c| *c != group);
        h.children.insert(front.map_or(0, |i| i + 1), group);
        h.children.retain(|c| !members.contains(c));
        for child in &children {
            if let Some(c) = self.get_mut(*child) {
                c.parent = Some(group);
            }
        }
        if let Some(g) = self.get_mut(group) {
            g.children = children;
        }
        let rect = format_rect(self.formatted_rect(group));
        if let Some(g) = self.get_mut(group) {
            g.props.insert("rect".to_string(), Value::from(rect));
        }
        Ok(group)
    }

    /// Put a group's controls where the group was, and delete it. A shared
    /// group's stay on the card shown now, and leave the others.
    pub fn ungroup(&mut self, group: ObjId) -> Result<Vec<ObjId>, XtError> {
        if !self.get(group).is_some_and(|o| is_group(o.kind)) {
            return Err(XtError::new("Only a group can be ungrouped"));
        }
        if self.is_shared(group) {
            let stack = self.stack_of(group).ok_or_else(gone)?;
            let keep = self.card_with(group).ok_or_else(gone)?;
            let shown = self.bring_in(keep);
            let controls = self.background_controls(keep);
            let cards = self.children_of_kind(stack, ObjKind::Card);
            for &card in cards.iter().filter(|c| **c != keep) {
                self.unplace(group, card);
            }
            self.set_shared(group, false)?;
            // The other cards' texts for these controls go with the group.
            let left = self.background_controls(keep);
            for control in controls.iter().filter(|c| !left.contains(c)) {
                for &card in &cards {
                    if let Some(c) = self.get_mut(card) {
                        c.own.remove(control);
                    }
                }
            }
            if let Some(shown) = shown {
                self.bring_in(shown);
            }
        }
        let (holder, children) = match self.get(group) {
            Some(o) => (o.parent.ok_or_else(gone)?, o.children.clone()),
            None => return Err(gone()),
        };
        for child in &children {
            if let Some(c) = self.get_mut(*child) {
                c.parent = Some(holder);
            }
        }
        if let Some(g) = self.get_mut(group) {
            g.children.clear();
        }
        if let Some(h) = self.get_mut(holder) {
            let at = h.children.iter().position(|c| *c == group).unwrap_or(0);
            h.children.splice(at..at, children.iter().copied());
        }
        self.delete(group);
        Ok(children)
    }

    // ----- properties --------------------------------------------------------

    pub fn get_prop(&self, id: ObjId, name: &str) -> Result<String, XtError> {
        let obj = self.get(id).ok_or_else(gone)?;
        let key = canonical_prop(&name.to_lowercase());
        if let Some(other) = kinds_synonym(obj.kind, &key) {
            return self.get_prop(id, other);
        }
        match key.as_str() {
            // WIN-50
            "fullscreen" if obj.kind == ObjKind::Stack => {
                return Ok(self.is_fullscreen(id).to_string())
            }
            // WIN-49
            "closebox" | "minimizebox" | "maximizebox" | "systemwindow"
                if obj.kind == ObjKind::Stack =>
            {
                let held = decorations_list(&self.get_prop(id, "decorations")?);
                let part = box_of(&key).unwrap_or_default();
                return Ok(held.iter().any(|d| d == part).to_string());
            }
            // GRC-32: from the points' own top left.
            "relativepoints" if obj.kind == ObjKind::Graphic => {
                let points = self.get_prop(id, "points")?;
                let at = points_rect(&points, 0.0).unwrap_or_default();
                return Ok(shift_points(&points, -at[0], -at[1]));
            }
            // MRG-1: one number, or four when they differ; a side with none
            // of its own has that of the margins.
            "margins" | "leftmargin" | "topmargin" | "rightmargin" | "bottommargin"
                if self.kinds.is_builtin(obj.kind, "margins") =>
            {
                let sides = self.margins_of(id);
                if let Some(i) = MARGIN_PROPS.iter().position(|p| *p == key) {
                    return Ok(format_number(sides[i]));
                }
                if sides.iter().all(|n| *n == sides[0]) {
                    return Ok(format_number(sides[0]));
                }
                return Ok(sides.map(format_number).join(","));
            }
            // MRG-3
            "widemargins" if obj.kind == ObjKind::Field => {
                return Ok((self.margins_of(id)[0] >= WIDE_MARGIN).to_string());
            }
            // BTN-19
            "visited" if obj.kind == ObjKind::Button => {
                return Ok(self.visited.contains(&id).to_string())
            }
            "id" => return Ok(self.shown_id(id).unwrap_or(obj.id).to_string()),
            "number" => return Ok(self.number_of(id).to_string()),
            "layer" if has_layer(obj.kind) => return Ok(self.layer_of(id).to_string()),
            form if obj.kind == ObjKind::Field && crate::styles::is_form(form) => {
                return self.form_of(id, form, None)
            }
            "filename" if obj.kind == ObjKind::Stack => {
                return Ok(self.files.get(&id).cloned().unwrap_or_default())
            }
            "mode" if obj.kind == ObjKind::Stack => return Ok(self.mode_number(id).to_string()),
            // SCB-2: a scrollbar's orientation is its shape (OXT's
            // dictionary): vertical when it is at least as tall as wide.
            "orientation" if obj.kind == ObjKind::Scrollbar => {
                let rect = self.get_prop(id, "rect")?;
                let [l, t, r, b] = parse_rect(&rect).unwrap_or([0.0, 0.0, 16.0, 100.0]);
                let tall = b - t >= r - l;
                return Ok(if tall { "vertical" } else { "horizontal" }.to_string());
            }
            // SCB-3: not set, OpenXTalk's shares of the whole range.
            "thumbsize" | "pageincrement" | "lineincrement" if obj.kind == ObjKind::Scrollbar => {
                let (start, end) = self.scrollbar_range(id);
                let range = (end - start).abs();
                let own = obj.props.get(&key).and_then(|v| to_number(v.text()).ok());
                return Ok(format_number(match (key.as_str(), own) {
                    ("thumbsize", Some(n)) => n.min(range),
                    (_, Some(n)) => n,
                    ("lineincrement", None) => range / 128.0,
                    (_, None) => range / 8.0,
                }));
            }
            // SYN-4: invisible (inv) is the opposite of visible, as in
            // OpenXTalk; only visible is kept.
            "invisible" => {
                let visible = self.get_prop(id, "visible")?;
                return Ok((visible.trim().eq_ignore_ascii_case("false")).to_string());
            }
            // PRT-17: a control's disabled is the opposite of its enabled,
            // as in OpenXTalk; only enabled is kept.
            "disabled" if is_control(obj.kind) || obj.kind == ObjKind::Background => {
                let enabled = self.get_prop(id, "enabled")?;
                return Ok((enabled.trim().eq_ignore_ascii_case("false")).to_string());
            }
            // All eight colors, one a line, in COLOR_PROPS order (CLR-6), as
            // OpenXTalk's dictionary describes; a line is empty when the
            // object doesn't set that color.
            "colors" if has_colors(obj.kind) => {
                let lines: Vec<String> = COLOR_PROPS
                    .iter()
                    .map(|p| {
                        obj.props
                            .get(*p)
                            .map(|v| v.text().to_string())
                            .unwrap_or_default()
                    })
                    .collect();
                return Ok(lines.join("\n"));
            }
            // PAT-1: all eight patterns, one a line, as the colors are.
            "patterns" if has_colors(obj.kind) => {
                let own = |p: &str| obj.props.get(p).map(|v| v.text().to_string());
                return Ok(PATTERN_PROPS.map(|p| own(p).unwrap_or_default()).join("\n"));
            }
            // CLR-7: the object's own color as a number; empty when it
            // inherits, as OpenXTalk's dictionary says.
            k if has_colors(obj.kind) && pixel_color(k).is_some() => {
                let color = pixel_color(k).unwrap_or_default();
                let own = obj
                    .props
                    .get(color)
                    .map(|v| v.text().to_string())
                    .unwrap_or_default();
                return Ok(color_pixel(&own));
            }
            "defaultbutton" if obj.kind == ObjKind::Card => {
                return Ok(self
                    .default_button(id)
                    .and_then(|b| self.name_form(b, "long id"))
                    .unwrap_or_default())
            }
            // As OpenXTalk gives it (TBL-4): 4/3 of the textSize, rounded
            // down, unless a script set one.
            "textheight" if obj.kind == ObjKind::Field => {
                let own = obj.props.get("textheight").map(|v| v.text().to_string());
                if let Some(own) = own.filter(|t| !t.trim().is_empty()) {
                    return Ok(own);
                }
                // The textSize it uses: its own, else the nearest along its
                // groups, card, and stack (EFF-7), else 12.
                let size = self
                    .inherited_text(id, "textsize")
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|n| *n > 0.0)
                    .unwrap_or(12.0);
                return Ok(((size * 4.0 / 3.0).floor() as i64).to_string());
            }
            // MediaTalk's width of every column (TBL-5): the first.
            "colwidth" if obj.kind == ObjKind::Field => {
                let widths = self.get_prop(id, "tabwidths")?;
                return Ok(widths.split(',').next().unwrap_or_default().to_string());
            }
            // Each column's width, from the tab stops (TBL-1).
            "tabwidths" if obj.kind == ObjKind::Field => {
                let stops = tab_stops(&self.get_prop(id, "tabstops")?)?;
                let widths: Vec<String> = stops
                    .iter()
                    .scan(0, |last, s| {
                        let w = s - *last;
                        *last = *s;
                        Some(w.to_string())
                    })
                    .collect();
                return Ok(widths.join(","));
            }
            // The short name of the card a stack shows (OBJ-41), as in
            // LiveCode: "card id 1002" for a card with no name.
            // BTN-9: until set, whether it has an icon.
            "showicon" if obj.kind == ObjKind::Button && !obj.props.contains_key("showicon") => {
                let has = |icon: &&str| {
                    let icon = self.get_prop(id, icon).unwrap_or_default();
                    !matches!(icon.trim(), "" | "0")
                };
                return Ok(ICONS.iter().any(has).to_string());
            }
            "currentcard" if obj.kind == ObjKind::Stack => {
                let card = self.shown_card(id);
                return Ok(card
                    .and_then(|c| self.name_form(c, "short name"))
                    .unwrap_or_default());
            }
            // IDE-5: what the Property Inspector shows of an object: its
            // properties, one a line, each its name as written, its type, and
            // "readonly" or "settable", tab between.
            "xtpropertyinfo" => return Ok(self.property_info(id)),
            // PRT-16: the messages its kind receives, one a line.
            "xtmessages" => return Ok(self.messages_of(id).join("\n")),
            // OBJ-46: every card of a stack, or every card a background is
            // on, in card order, one a line: short names (an unnamed card's
            // is "card id 1004") or ids, as in OpenXTalk (OXT-Beyond,
            // observed 2026-12-12).
            "cardnames" | "cardids" if obj.kind == ObjKind::Stack || self.is_shared(id) => {
                let stack = if obj.kind == ObjKind::Stack {
                    Some(id)
                } else {
                    self.stack_of(id)
                };
                let cards = stack
                    .map(|s| self.children_of_kind(s, ObjKind::Card))
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|c| {
                        obj.kind == ObjKind::Stack
                            || self.get(*c).is_some_and(|o| o.children.contains(&id))
                    });
                let lines: Vec<String> = if key == "cardnames" {
                    cards
                        .filter_map(|c| self.name_form(c, "short name"))
                        .collect()
                } else {
                    cards
                        .map(|c| self.shown_id(c).unwrap_or_default().to_string())
                        .collect()
                };
                return Ok(lines.join("\n"));
            }
            // OBJ-47: the same for what a card, a group, or a stack holds.
            list if self.lists_parts(obj.kind, list) => {
                let ids = self.part_list(id, list);
                let lines: Vec<String> = if list.ends_with("names") {
                    ids.into_iter()
                        .filter_map(|c| self.name_form(c, "short name"))
                        .collect()
                } else {
                    ids.into_iter()
                        .map(|c| self.shown_id(c).unwrap_or_default().to_string())
                        .collect()
                };
                return Ok(lines.join("\n"));
            }
            // CUR-3: the two numbers of the hotSpot.
            "xhot" | "yhot" if obj.kind == ObjKind::Image => {
                let spot = self.get_prop(id, "hotspot")?;
                let (x, y) = spot.split_once(',').unwrap_or(("1", "1"));
                return Ok(if key == "xhot" { x } else { y }.to_string());
            }
            // GRC-31: roundEnds is the capStyle, said another way.
            "roundends" if obj.kind == ObjKind::Graphic => {
                return Ok((self.get_prop(id, "capstyle")? == "round").to_string());
            }
            // An oval's startAngle is its angle (GRC-10).
            "startangle"
                if obj.kind == ObjKind::Graphic
                    && obj
                        .props
                        .get("style")
                        .is_some_and(|s| s.text().eq_ignore_ascii_case("oval")) =>
            {
                return self.get_prop(id, "angle");
            }
            "selected" if is_control(obj.kind) => {
                return Ok(self.selected.contains(&id).to_string());
            }
            "iconic" if obj.kind == ObjKind::Stack => {
                return Ok(self.is_iconic(id).to_string());
            }
            // SUB-1: a mainstack's own short name, a substack's mainstack's.
            "mainstack" if obj.kind == ObjKind::Stack => {
                let main = self.mainstack(id);
                return self.get_prop(main, "name");
            }
            "scroll" | "vscroll" if obj.kind == ObjKind::Field => {
                return Ok(format_number(self.field_scroll(id).1));
            }
            // GRP-5: which of the group's buttons is hilited.
            "hilitedbutton" | "hilitedbuttonid" | "hilitedbuttonname" if is_group(obj.kind) => {
                let buttons = self.group_buttons(id);
                let at = buttons
                    .iter()
                    .position(|b| self.get_prop(*b, "hilite").is_ok_and(|h| h == "true"));
                return Ok(match (key.as_str(), at) {
                    ("hilitedbutton", Some(n)) => (n + 1).to_string(),
                    ("hilitedbutton", None) => "0".to_string(),
                    ("hilitedbuttonid", Some(n)) => self.get_prop(buttons[n], "id")?,
                    ("hilitedbuttonid", None) => "0".to_string(),
                    (_, Some(n)) => self.get_prop(buttons[n], "name")?,
                    (_, None) => String::new(),
                });
            }
            // SCL-3: a group scrolls as a field does.
            "vscroll" if matches!(obj.kind, ObjKind::Group | ObjKind::Background) => {
                return Ok(format_number(self.field_scroll(id).1));
            }
            "hscroll"
                if matches!(
                    obj.kind,
                    ObjKind::Field | ObjKind::Group | ObjKind::Background
                ) =>
            {
                return Ok(format_number(self.field_scroll(id).0));
            }
            // SCL-1: until it is set, a field's style says.
            "vscrollbar" | "hscrollbar" if obj.kind == ObjKind::Field => {
                let set = obj.props.get(&key).map(|v| v.text().to_string());
                let scrolling = key == "vscrollbar"
                    && obj
                        .props
                        .get("style")
                        .is_some_and(|s| s.text().eq_ignore_ascii_case("scrolling"));
                return Ok(set.unwrap_or_else(|| scrolling.to_string()));
            }
            "scroll" if obj.kind == ObjKind::Stack => {
                let (x, y) = self.scroll_of(id);
                return Ok(format!("{},{}", format_number(x), format_number(y)));
            }
            "formattedrect" | "formattedleft" | "formattedtop" | "formattedwidth"
            | "formattedheight"
                if obj.kind == ObjKind::Card || is_group(obj.kind) =>
            {
                let rect = format_rect(self.formatted_rect(id));
                return Ok(match key.trim_start_matches("formatted") {
                    "rect" => rect,
                    side => rect_part(&rect, side).unwrap_or_default(),
                });
            }
            // MSR-3: its picture's own size, however large it is shown.
            "formattedwidth" | "formattedheight" if obj.kind == ObjKind::Image => {
                let (w, h) = self.picture_size(id).unwrap_or_default();
                let side = if key == "formattedwidth" { w } else { h };
                return Ok(format_number(side.round()));
            }
            "substacks" if obj.kind == ObjKind::Stack => {
                let mut names = Vec::new();
                for sub in self.substacks(id) {
                    names.push(self.get_prop(sub, "name")?);
                }
                return Ok(names.join("\n"));
            }
            "backgroundbehavior" if is_group(obj.kind) => {
                return Ok((obj.kind == ObjKind::Background).to_string())
            }
            "sharedbehavior" if is_group(obj.kind) => return Ok(self.is_shared(id).to_string()),
            // SYN-7: the owner's abbreviated name, `card id 1002` or
            // `group "Nav"`, as OpenXTalk gives it (observed 2026-12-23);
            // `the long owner` is the full reference.
            "owner" => {
                return Ok(obj
                    .parent
                    .and_then(|p| self.name_form(p, "abbreviated name"))
                    .unwrap_or_default())
            }
            _ => {}
        }
        // A card fills its stack's window, from 0,0 (OBJ-40).
        if obj.kind == ObjKind::Card && is_rect_key(&key) {
            let stack = self.stack_of(id).ok_or_else(gone)?;
            let size = |side| self.get_prop(stack, side);
            let rect = format!("0,0,{},{}", size("width")?, size("height")?);
            return Ok(if key == "rect" {
                rect
            } else {
                rect_part(&rect, &key).unwrap_or_default()
            });
        }
        if has_rect(obj.kind) {
            if let Some(rect) = obj.props.get("rect") {
                if let Some(part) = rect_part(rect.text(), &key) {
                    return Ok(part);
                }
            }
        }
        // An array-valued custom property reads as empty text here. A
        // property a part definition declares has its default (PRT-3).
        Ok(match obj.props.get(&key) {
            Some(v) => v.text().to_string(),
            None => self
                .declared(id, &key)
                .map(|d| d.default)
                .unwrap_or_default(),
        })
    }

    /// A property's whole value: an array for a custom property that holds
    /// one (PRP-3), and text for everything else.
    pub fn get_prop_value(&self, id: ObjId, name: &str) -> Result<Value, XtError> {
        let obj = self.get(id).ok_or_else(gone)?;
        let mut key = canonical_prop(&name.to_lowercase());
        // PRP-16: while a set is chosen, its properties are the object's.
        if let Some(set) = self.chosen_set(id, &key) {
            let values = self.prop_set(id, &set);
            return Ok(values.get(&key).cloned().unwrap_or_default());
        }
        // GRD-1: a graphic's backGradient is its fillGradient.
        if let Some(Ok(stored)) = crate::gradients::stored_name(obj.kind == ObjKind::Graphic, &key)
        {
            key = stored.to_string();
        }
        // TXT-6: low byte first, as OpenXTalk gives it on today's computers.
        if let Some(plain) = utf16_of(obj.kind, &key) {
            let text = self.get_prop(id, plain)?;
            let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
            return Ok(Value::from(bytes));
        }
        if let Some(value) = obj.props.get(&key).filter(|v| v.is_array() || v.is_data()) {
            return Ok(value.clone());
        }
        // A field's styledText is an array of its paragraphs (STY-5).
        if key == "styledtext" && obj.kind == ObjKind::Field {
            let text = self.get_prop(id, "text")?;
            return Ok(crate::styles::to_styled(&text, &obj.styles));
        }
        self.get_prop(id, name).map(Value::from)
    }

    /// Set a property to a whole value. Text goes through `set_prop`. An
    /// array may only go into a custom property: built-in properties such as
    /// `rect` and `visible` are text, so an array there is an error (PRP-3).
    pub fn set_prop_value(&mut self, id: ObjId, name: &str, value: Value) -> Result<(), XtError> {
        self.store_prop_value(id, name, value)?;
        self.one_source(id, name);
        Ok(())
    }

    /// MED-6 (maintainer, 2026-12-27): an image or a clip is either linked
    /// (its filename) or embedded (its text, or an image's svgXML), never
    /// both. Setting a filename drops what was embedded, and embedding
    /// something drops the filename. An emptied one leaves the other alone,
    /// so clearing a link can't lose a picture; and a stack being opened
    /// keeps all its file has.
    fn one_source(&mut self, id: ObjId, name: &str) {
        let key = canonical_prop(&name.to_lowercase());
        let drops: &[&str] = match key.as_str() {
            "filename" => &["text", "svgxml", "xtunturned"],
            "text" | "svgxml" => &["filename"],
            _ => return,
        };
        if self.opening || self.chosen_set(id, &key).is_some() {
            return;
        }
        let clips = [ObjKind::Image, ObjKind::AudioClip, ObjKind::VideoClip];
        if !self.get(id).is_some_and(|o| clips.contains(&o.kind)) {
            return;
        }
        let Some(obj) = self.get_mut(id) else { return };
        // SVG set as an image's text is kept as its svgXML (DRW-3).
        let has = |k: &str| obj.props.get(k).is_some_and(|v| !v.bytes().is_empty());
        let given = match key.as_str() {
            "filename" => has("filename"),
            _ => has("text") || has("svgxml"),
        };
        if given {
            for k in drops {
                obj.props.remove(*k);
            }
        }
    }

    fn store_prop_value(&mut self, id: ObjId, name: &str, value: Value) -> Result<(), XtError> {
        let key = canonical_prop(&name.to_lowercase());
        let kind = self.get(id).ok_or_else(gone)?.kind;
        if let Some(set) = self.chosen_set(id, &key) {
            let mut values = self.prop_set(id, &set);
            values.set(name, value);
            return self.store_set(id, &set, values);
        }
        if key == "styledtext" && kind == ObjKind::Field {
            let (text, runs) = crate::styles::from_styled(&value)?;
            return self.set_styled(id, &text, runs);
        }
        // TXT-6: UTF-16 bytes, a last odd one left out.
        if let Some(plain) = utf16_of(kind, &key) {
            if key == "unicodeplaintext" {
                return Err(XtError::new(
                    "The unicodePlainText of a field can't be changed; set its unicodeText",
                ));
            }
            let bytes = value.bytes();
            let units = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| u16::from_le_bytes(*b));
            let text: String = char::decode_utf16(units)
                .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
                .collect();
            return self.set_prop(id, plain, &text);
        }
        // CLR-7: a pixel number sets its color as red,green,blue.
        if let Some(color) = pixel_color(&key).filter(|_| has_colors(kind)) {
            let text = value.text().trim().to_string();
            let rgb = if text.is_empty() {
                String::new()
            } else {
                match text.parse::<u32>() {
                    Ok(n) if n <= 0xFF_FFFF => {
                        format!("{},{},{}", n >> 16, (n >> 8) & 255, n & 255)
                    }
                    _ => {
                        return Err(XtError::new(format!(
                            "A pixel is a whole number from 0 to 16777215, not \"{text}\""
                        )))
                    }
                }
            };
            return self.set_prop_value(id, color, Value::from(rgb));
        }
        // A declared property takes only values of its type (PRT-3).
        if let Some(decl) = self.declared(id, &key) {
            check_type(&decl, &value)?;
        }
        // GRD-1 to GRD-3: a gradient keeps all its settings, placed in the
        // object's rect.
        if let Some(stored) = crate::gradients::stored_name(kind == ObjKind::Graphic, &key) {
            let stored = stored?;
            let rect = parse_rect(&self.get_prop(id, "rect")?).unwrap_or([0.0; 4]);
            let settled = crate::gradients::settle(stored, &value, rect)?;
            if let Some(obj) = self.get_mut(id) {
                match settled {
                    Some(v) => obj.props.insert(stored.to_string(), v),
                    None => obj.props.remove(stored),
                };
            }
            return Ok(());
        }
        // FX-2, FX-3: an effect keeps all its settings, its color as numbers.
        if crate::graphic_effects::is_effect(&key)
            && (is_control(kind) || kind == ObjKind::Background)
        {
            let settled = crate::graphic_effects::settle(&key, &value)?;
            if let Some(obj) = self.get_mut(id) {
                match settled {
                    Some(v) => obj.props.insert(key, v),
                    None => obj.props.remove(&key),
                };
            }
            return Ok(());
        }
        if is_picture(kind, &key) && value.is_data() {
            return self.set_picture(id, &key, value);
        }
        // Binary data stays binary in custom properties and in an image's
        // text (BIN-8); a built-in text property takes it as text.
        if value.is_data() {
            if self.kinds.is_builtin(kind, &key) {
                return self.set_prop(id, name, value.text());
            }
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert(key, value);
            }
            return Ok(());
        }
        let Value::Array(_) = &value else {
            return self.set_prop(id, name, value.text());
        };
        if self.kinds.is_builtin(kind, &key) {
            return Err(XtError::new(format!(
                "The {key} of {} can't be an array; only custom properties can hold arrays",
                with_kind_article(kind)
            )));
        }
        if let Some(obj) = self.get_mut(id) {
            obj.props.insert(key, value);
        }
        Ok(())
    }

    /// An image's `text` (a picture file's bytes) or `svgXML` (DRW-3). An
    /// image has one picture, so setting either replaces the other. SVG set
    /// as the text becomes the svgXML, so scripts written for LiveCode's
    /// `drawingSvgCompile` work unchanged.
    fn set_picture(&mut self, id: ObjId, key: &str, value: Value) -> Result<(), XtError> {
        let svg = if value.is_data() {
            // SVG in another encoding than UTF-8 stays as its bytes.
            String::from_utf8(value.bytes().to_vec()).ok()
        } else {
            Some(value.text().to_string())
        };
        let svg = svg.filter(|s| crate::svg::root(s.as_bytes()).is_some());
        let empty = value.bytes().is_empty();
        if key == "svgxml" && svg.is_none() && !empty {
            return Err(XtError::new("The svgXML of an image must be SVG"));
        }
        let obj = self.get_mut(id).ok_or_else(gone)?;
        obj.props.remove("text");
        obj.props.remove("svgxml");
        if let Some(svg) = svg {
            let svg = svg.trim_start_matches('\u{feff}');
            obj.props.insert("svgxml".to_string(), Value::from(svg));
        } else if !empty {
            obj.props.insert("text".to_string(), value);
        }
        Ok(())
    }

    /// Has this image SVG whose pixels haven't been drawn yet (DRW-4)?
    pub fn needs_pixels(&self, id: ObjId) -> bool {
        self.get(id).is_some_and(|o| {
            let has = |k: &str| o.props.get(k).is_some_and(|v| !v.bytes().is_empty());
            o.kind == ObjKind::Image && has("svgxml") && !has("text")
        })
    }

    /// `the properties of` an object, as an array (PRP-2): every stored
    /// property, custom ones included, and its `id`. The script is left
    /// out, as in LiveCode; `the script of` reads it.
    pub fn properties(&self, id: ObjId) -> Result<crate::value::Array, XtError> {
        let obj = self.get(id).ok_or_else(gone)?;
        let mut array = crate::value::Array::new();
        array.set("id", obj.id.to_string().into());
        // Declared properties first, at their defaults (PRT-3); stored
        // values below replace them.
        for def in self.part_chain(id).iter().rev() {
            for decl in &def.props {
                array.set(&decl.name, decl.default.as_str().into());
            }
        }
        // The stored ones in name order: `props` is a hash table, whose
        // order changes from run to run, and arrays keep the order keys
        // were added in (ARR-14).
        let mut stored: Vec<(&String, &Value)> = obj.props.iter().collect();
        stored.sort_by(|a, b| a.0.cmp(b.0));
        for (key, value) in stored {
            if key != "script" {
                array.set(key, value.clone());
            }
        }
        // MRG-1: as each reads, so they can be set on another object in
        // any order.
        if self.kinds.is_builtin(obj.kind, "margins") {
            for key in ["margins"].iter().chain(&MARGIN_PROPS) {
                array.set(key, self.get_prop(id, key)?.into());
            }
        }
        Ok(array)
    }

    /// PRP-16: the names of an object's custom property sets, as written.
    /// Each is kept as an array property of that name; this list, kept with
    /// the object as a property too, says which arrays are sets.
    pub fn prop_sets(&self, id: ObjId) -> Vec<String> {
        let list = self.get(id).and_then(|o| o.props.get("custompropertysets"));
        let names = list.map(|l| l.text().to_string()).unwrap_or_default();
        let names = names.lines().map(str::trim).filter(|n| !n.is_empty());
        names.map(str::to_string).collect()
    }

    fn is_prop_set(&self, id: ObjId, name: &str) -> bool {
        let sets = self.prop_sets(id);
        sets.iter().any(|s| s.eq_ignore_ascii_case(name))
    }

    /// The set a custom property is looked for in: the customPropertySet,
    /// unless none is chosen, or `key` isn't a script's own or is a set.
    fn chosen_set(&self, id: ObjId, key: &str) -> Option<String> {
        let chosen = self.get(id)?.props.get("custompropertyset")?;
        let chosen = chosen.text().to_string();
        let applies =
            !chosen.is_empty() && self.is_own_custom(id, key) && !self.is_prop_set(id, key);
        applies.then_some(chosen)
    }

    /// What is in a set; nothing if there is no such set.
    pub fn prop_set(&self, id: ObjId, set: &str) -> crate::value::Array {
        let key = canonical_prop(&set.to_lowercase());
        match self.get(id).and_then(|o| o.props.get(&key)) {
            Some(Value::Array(a)) if self.is_prop_set(id, set) => (**a).clone(),
            _ => crate::value::Array::new(),
        }
    }

    /// Make a set exactly this, adding it first in the list if it is new.
    pub fn store_set(
        &mut self,
        id: ObjId,
        set: &str,
        values: crate::value::Array,
    ) -> Result<(), XtError> {
        let key = canonical_prop(&set.trim().to_lowercase());
        if key.is_empty() || !self.is_custom_prop(id, &key) {
            return Err(XtError::new(format!(
                "\"{}\" can't be the name of a custom property set",
                set.trim()
            )));
        }
        let mut sets = self.prop_sets(id);
        if !sets.iter().any(|s| s.eq_ignore_ascii_case(set.trim())) {
            sets.insert(0, set.trim().to_string());
        }
        let obj = self.get_mut(id).ok_or_else(gone)?;
        obj.props.insert(key, Value::from(values));
        obj.props
            .insert("custompropertysets".to_string(), sets.join("\n").into());
        Ok(())
    }

    /// `set the customPropertySets`: those listed stay or are made, empty;
    /// the others go, with what is in them.
    pub fn set_prop_sets(&mut self, id: ObjId, names: &str) -> Result<(), XtError> {
        let mut wanted: Vec<&str> = Vec::new();
        for name in names.lines().map(str::trim).filter(|n| !n.is_empty()) {
            if !wanted.iter().any(|w| w.eq_ignore_ascii_case(name)) {
                wanted.push(name);
            }
        }
        for name in &wanted {
            let values = self.prop_set(id, name);
            self.store_set(id, name, values)?;
        }
        let gone_sets = self.prop_sets(id);
        let obj = self.get_mut(id).ok_or_else(gone)?;
        for set in &gone_sets {
            if !wanted.iter().any(|w| w.eq_ignore_ascii_case(set)) {
                obj.props.remove(&canonical_prop(&set.to_lowercase()));
            }
        }
        obj.props
            .insert("custompropertysets".to_string(), wanted.join("\n").into());
        Ok(())
    }

    /// `set the customPropertySet`: choose a set, made if it is new; empty
    /// goes back to the properties in none.
    pub fn choose_prop_set(&mut self, id: ObjId, name: &str) -> Result<(), XtError> {
        let mut name = name.trim().to_string();
        if !name.is_empty() {
            let values = self.prop_set(id, &name);
            self.store_set(id, &name, values)?;
            let sets = self.prop_sets(id);
            let known = sets.into_iter().find(|s| s.eq_ignore_ascii_case(&name));
            name = known.unwrap_or(name);
        }
        let obj = self.get_mut(id).ok_or_else(gone)?;
        obj.props
            .insert("custompropertyset".to_string(), name.into());
        Ok(())
    }

    /// PRP-16: `set the uSet["key"]`: does it make a set? It does unless the
    /// property already has an array that isn't one, or isn't a script's own.
    pub fn makes_set(&self, id: ObjId, name: &str) -> bool {
        let key = canonical_prop(&name.to_lowercase());
        let array = |o: &Object| o.props.get(&key).is_some_and(|v| v.is_array());
        self.is_own_custom(id, &key)
            && (self.is_prop_set(id, name) || !self.get(id).is_some_and(array))
    }

    /// PRP-14: the custom properties a script gave an object, by name in
    /// name order (`props` is a hash table, so it is sorted for a steady
    /// order). Names are kept in lowercase, so they come back that way.
    pub fn custom_properties(&self, id: ObjId) -> Result<crate::value::Array, XtError> {
        let obj = self.get(id).ok_or_else(gone)?;
        // PRP-16: those of the set chosen, or those in no set.
        if let Some(set) = obj.props.get("custompropertyset") {
            if !set.text().is_empty() {
                return Ok(self.prop_set(id, set.text()));
            }
        }
        self.custom_properties_in_no_set(id)
    }

    pub fn custom_properties_in_no_set(&self, id: ObjId) -> Result<crate::value::Array, XtError> {
        let obj = self.get(id).ok_or_else(gone)?;
        let mut custom: Vec<(&String, &Value)> = obj
            .props
            .iter()
            .filter(|(key, _)| self.is_own_custom(id, key) && !self.is_prop_set(id, key))
            .collect();
        custom.sort_by(|a, b| a.0.cmp(b.0));
        let mut array = crate::value::Array::new();
        for (key, value) in custom {
            array.set(key, value.clone());
        }
        Ok(array)
    }

    /// PRP-14: a property a script made up, as `the customKeys` lists it:
    /// not one built into any kind of object (a button's `textAlign`, kept
    /// as a field's), not one of OpenXTalk's standard properties that isn't
    /// built yet (WRN-2), and not one a part definition declares (PRT-3).
    fn is_own_custom(&self, id: ObjId, key: &str) -> bool {
        !key.is_empty()
            && !is_engines(key)
            && self.is_custom_prop(id, key)
            && !ALL_KINDS
                .iter()
                .any(|&kind| self.kinds.is_builtin(kind, key))
            && !crate::interp::is_unbuilt_standard(key)
            && self.declared(id, key).is_none()
    }

    /// PRP-14: replace an object's custom properties. With `values`, they
    /// become exactly that array's keys and values (`set the
    /// customProperties`); with only `keys`, the ones not listed go and the
    /// new ones start empty, while those kept keep their values (`set the
    /// customKeys`), as in OpenXTalk.
    pub fn set_custom_properties(
        &mut self,
        id: ObjId,
        keys: &[String],
        values: Option<&crate::value::Array>,
    ) -> Result<(), XtError> {
        let chosen = self.get(id).and_then(|o| o.props.get("custompropertyset"));
        let chosen = chosen.map(|s| s.text().to_string()).unwrap_or_default();
        if !chosen.is_empty() {
            return self.set_prop_set(id, &chosen, keys, values);
        }
        let old: Vec<String> = self
            .custom_properties(id)?
            .iter()
            .map(|(k, _)| k.to_string())
            .collect();
        let wanted: Vec<String> = keys
            .iter()
            .map(|k| canonical_prop(&k.trim().to_lowercase()))
            .collect();
        for key in &wanted {
            if !key.is_empty() && !self.is_custom_prop(id, key) {
                return Err(XtError::new(format!(
                    "\"{key}\" is a built-in property, so it can't be a custom one"
                )));
            }
        }
        let obj = self.get_mut(id).ok_or_else(gone)?;
        for key in &old {
            if values.is_some() || !wanted.contains(key) {
                obj.props.remove(key);
            }
        }
        for key in wanted.iter().filter(|k| !k.is_empty()) {
            let value = match values {
                Some(array) => array
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(key))
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default(),
                None => obj.props.get(key).cloned().unwrap_or_default(),
            };
            obj.props.insert(key.clone(), value);
        }
        Ok(())
    }

    /// PRP-16: `set the customKeys["uSet"]` or the customProperties; with an
    /// empty set name, of the properties in none.
    pub fn set_keys_of(
        &mut self,
        id: ObjId,
        set: &str,
        keys: &[String],
        values: Option<&crate::value::Array>,
    ) -> Result<(), XtError> {
        if !set.is_empty() {
            return self.set_prop_set(id, set, keys, values);
        }
        let obj = self.get_mut(id).ok_or_else(gone)?;
        let chosen = obj.props.remove("custompropertyset");
        let done = self.set_custom_properties(id, keys, values);
        if let (Some(chosen), Some(obj)) = (chosen, self.get_mut(id)) {
            obj.props.insert("custompropertyset".to_string(), chosen);
        }
        done
    }

    /// PRP-16: the same for the properties in a set.
    pub fn set_prop_set(
        &mut self,
        id: ObjId,
        set: &str,
        keys: &[String],
        values: Option<&crate::value::Array>,
    ) -> Result<(), XtError> {
        let old = self.prop_set(id, set);
        let from = values.unwrap_or(&old);
        let mut new = crate::value::Array::new();
        for key in keys.iter().map(|k| k.trim()).filter(|k| !k.is_empty()) {
            new.set(key, from.get(key).cloned().unwrap_or_default());
        }
        self.store_set(id, set, new)
    }

    /// Replace a field's text and styles at once (STY-4, STY-5).
    pub fn set_styled(
        &mut self,
        id: ObjId,
        text: &str,
        runs: crate::styles::Runs,
    ) -> Result<(), XtError> {
        let obj = self.get_mut(id).ok_or_else(gone)?;
        obj.props.insert("text".to_string(), Value::from(text));
        obj.styles = runs;
        Ok(())
    }

    /// A field's style attribute over characters `start..end` (STY-3).
    pub fn chunk_style(
        &self,
        id: ObjId,
        start: usize,
        end: usize,
        key: &str,
    ) -> Result<String, XtError> {
        let obj = self.get(id).ok_or_else(gone)?;
        let text = obj.props.get("text").map_or("", |t| t.text());
        // A line's setting is one for every character in it (PAR-2).
        if crate::styles::is_line_attribute(key) {
            let unset = if key == "hidden" { "false" } else { "" };
            return Ok(obj.styles.get_line(text, start, end, key, unset));
        }
        Ok(obj.styles.get(text.chars().count(), start, end, key))
    }

    /// `the effective <setting>` of the lines characters `start..end` of a
    /// field are in (PAR-2): what a line doesn't set is the field's
    /// firstIndent, or 0.
    pub fn effective_line_setting(
        &self,
        id: ObjId,
        start: usize,
        end: usize,
        key: &str,
    ) -> Result<String, XtError> {
        let obj = self.get(id).ok_or_else(gone)?;
        let text = obj.props.get("text").map_or("", |t| t.text());
        let unset = match key {
            "firstindent" => self.get_prop(id, key)?,
            // Empty for a line that isn't in a list (observed).
            _ if crate::styles::is_list_attribute(key) => String::new(),
            // PAR-12: the field's own, for the lines without one.
            "textalign" => match self.get_prop(id, key)? {
                own if own.is_empty() => "left".to_string(),
                own => own,
            },
            "dontwrap" | "tabstops" => self.get_prop(id, key)?,
            "hidden" => "false".to_string(),
            "bordercolor" | crate::styles::LINE_COLOR => String::new(),
            _ => "0".to_string(),
        };
        Ok(obj.styles.get_line(text, start, end, key, &unset))
    }

    /// Set a field's style attribute over characters `start..end` (STY-3).
    pub fn set_chunk_style(
        &mut self,
        id: ObjId,
        start: usize,
        end: usize,
        key: &str,
        value: &str,
    ) -> Result<(), XtError> {
        let value = if key == "textstyle" {
            // STY-13: plain text in a field with a style of its own says
            // so; elsewhere `plain` is having no style.
            let own = self.get(id).and_then(|o| o.props.get("textstyle"));
            let styled = own.is_some_and(|s| !matches!(s.text().trim(), "" | "plain"));
            match crate::styles::normalize_style(value)? {
                none if none.is_empty() && styled && !value.trim().is_empty() => {
                    "plain".to_string()
                }
                names => names,
            }
        } else if crate::styles::is_line_attribute(key) {
            crate::styles::line_value(key, value)?
        } else if key == "forecolor" || key == "backcolor" {
            crate::color::parse(value.trim())?;
            value.trim().to_string()
        } else if key == "metadata" {
            value.to_string()
        } else {
            value.trim().to_string()
        };
        let obj = self.get_mut(id).ok_or_else(gone)?;
        let text = obj.props.get("text").map_or("", |t| t.text());
        obj.styles = if crate::styles::is_line_attribute(key) {
            obj.styles.set_line(text, start, end, key, &value)
        } else {
            let len = text.chars().count();
            obj.styles.set(len, start, end, key, &value)
        };
        Ok(())
    }

    /// A field's characters `start..end`, or all of them, as htmlText,
    /// RTFText, or markdownText.
    pub fn form_of(
        &self,
        id: ObjId,
        form: &str,
        range: Option<(usize, usize)>,
    ) -> Result<String, XtError> {
        let obj = self.get(id).ok_or_else(gone)?;
        let text = obj
            .props
            .get("text")
            .map(|t| t.text().to_string())
            .unwrap_or_default();
        let len = text.chars().count();
        let (start, end) = range.unwrap_or((0, len));
        let piece: String = text
            .chars()
            .skip(start)
            .take(end.saturating_sub(start))
            .collect();
        Ok(crate::styles::to_form(
            form,
            &piece,
            &obj.styles.slice(&text, start, end),
        ))
    }

    pub fn set_prop(&mut self, id: ObjId, name: &str, value: &str) -> Result<(), XtError> {
        self.set_prop_linked(id, name, value)?;
        self.one_source(id, name);
        // A stack being opened keeps the rects its file has.
        if !self.opening {
            let key = canonical_prop(&name.to_lowercase());
            self.fit_groups_after(id, &key);
            self.starter_label_after(id, &key);
        }
        Ok(())
    }

    /// BTN-20 (maintainer, 2026-12-26): a new button without a name or a
    /// label says what it is, so there is something to see. A name given
    /// after (`create button`, then `set the name of it`) takes the label's
    /// place, as it did before there was one.
    fn give_starter_label(&mut self, id: ObjId) {
        let empty = |key: &str| self.prop_or(id, key, "").is_empty();
        let button = |o: &Object| o.kind == ObjKind::Button && o.part.is_none();
        if self.get(id).is_some_and(button) && empty("name") && empty("label") {
            self.starter_labels.insert(id);
            self.starter_label_after(id, "style");
        }
    }

    /// The starter label follows what the button becomes, until it has a
    /// name or a label of its own.
    fn starter_label_after(&mut self, id: ObjId, key: &str) {
        if !self.starter_labels.contains(&id) {
            return;
        }
        let label = match key {
            "label" => {
                self.starter_labels.remove(&id);
                return;
            }
            "name" => {
                self.starter_labels.remove(&id);
                ""
            }
            "style" | "menumode" | "default" => {
                let is = |key: &str| self.prop_or(id, key, "").to_lowercase();
                match (is("style").as_str(), is("menumode").as_str()) {
                    ("checkbox", _) => "Check Box",
                    ("radiobutton", _) => "Radio Button",
                    // These show their choice, or their tabs.
                    ("menu", "option" | "combobox" | "tabbed") => "",
                    ("menu", "popup") => "Popup",
                    ("menu", _) => "Menu",
                    _ if is("default") == "true" => "Default",
                    _ => "Button",
                }
            }
            _ => return,
        };
        if let Some(obj) = self.get_mut(id) {
            obj.props.insert("label".into(), Value::from(label));
        }
    }

    fn prop_or(&self, id: ObjId, key: &str, or: &str) -> String {
        self.get_prop(id, key).unwrap_or_else(|_| or.to_string())
    }

    /// Mark a button as clicked, or not (BTN-19).
    pub fn set_visited(&mut self, id: ObjId, on: bool) {
        let changed = match on {
            true => self.visited.insert(id),
            false => self.visited.remove(&id),
        };
        if changed {
            self.revision += 1;
            self.touch(id);
        }
    }

    /// GRP-6: after a property that changes how much room an object takes,
    /// the groups around it fit it again.
    fn fit_groups_after(&mut self, id: ObjId, key: &str) {
        let Some(obj) = self.get(id) else { return };
        let (kind, parent) = (obj.kind, obj.parent);
        if is_group(kind)
            && matches!(
                key,
                "margins"
                    | "leftmargin"
                    | "topmargin"
                    | "rightmargin"
                    | "bottommargin"
                    | "clipstorect"
                    | "boundingrect"
            )
        {
            self.fit_groups(Some(id));
        } else if is_rect_key(key) || matches!(key, "visible" | "invisible" | "points") {
            self.fit_groups(parent);
        }
    }

    /// GRP-6 (observed in OXT-Beyond, 2026-12-25): a group's rect fits what
    /// it shows, with its margins around it, then its border and scrollbars;
    /// then the group it is in fits that one. With nothing shown it is only
    /// its margins, at its topLeft. A group whose lockLocation or
    /// clipsToRect is true keeps its rect, and one with a boundingRect has
    /// that for its rect (GRP-7). What it holds stays where it is.
    pub(crate) fn fit_groups(&mut self, first: Option<ObjId>) {
        let mut next = first;
        while let Some(id) = next {
            // A scripted kind (PRT-2) lays out its own parts.
            let Some(obj) = self
                .get(id)
                .filter(|o| is_group(o.kind) && o.part.is_none())
            else {
                return;
            };
            next = obj.parent;
            let is = |name: &str| self.get_prop(id, name).is_ok_and(|v| v == "true");
            if is("locklocation") || is("clipstorect") {
                return;
            }
            let own = |name: &str| obj.props.get(name).map(|v| v.text().to_string());
            let old = own("rect").and_then(|r| parse_rect(&r)).unwrap_or_default();
            let bounds = own("boundingrect").and_then(|r| parse_rect(&r));
            let fitted = bounds.unwrap_or_else(|| {
                let number = |name: &str, other: f64| {
                    let text = self.get_prop(id, name).unwrap_or_default();
                    text.trim().parse::<f64>().unwrap_or(other)
                };
                let all = number("margins", 4.0);
                let border = if is("showborder") {
                    number("borderwidth", 2.0)
                } else {
                    0.0
                };
                let bar = |name: &str| {
                    if is(name) {
                        number("scrollbarwidth", 16.0)
                    } else {
                        0.0
                    }
                };
                let [l, t, r, b] = self.content_rect(id).unwrap_or_else(|| {
                    let (x, y) = (
                        old[0] + border + number("leftmargin", all),
                        old[1] + border + number("topmargin", all),
                    );
                    [x, y, x, y]
                });
                [
                    l - number("leftmargin", all) - border,
                    t - number("topmargin", all) - border,
                    r + number("rightmargin", all) + border + bar("vscrollbar"),
                    b + number("bottommargin", all) + border + bar("hscrollbar"),
                ]
            });
            if fitted == old {
                return;
            }
            if let Some(obj) = self.get_mut(id) {
                obj.props
                    .insert("rect".to_string(), Value::from(format_rect(fitted)));
            }
        }
    }

    /// `set_prop`, without fitting the groups around the object.
    fn set_prop_linked(&mut self, id: ObjId, name: &str, value: &str) -> Result<(), XtError> {
        let key = canonical_prop(&name.to_lowercase());
        let kind = self.get(id).ok_or_else(gone)?.kind;
        if kind == ObjKind::Stack {
            match key.as_str() {
                "fullscreen" => return self.set_fullscreen(id, value),
                "fullscreenmode" => return self.set_fullscreen_mode(id, value),
                // As OpenXTalk's Dictionary says: its size and place are
                // the screen's until it isn't fullscreen.
                k if is_rect_key(k) && self.is_fullscreen(id) => return Ok(()),
                _ => {}
            }
        }
        if let Some(other) = kinds_synonym(kind, &key) {
            return self.set_prop(id, other, value);
        }
        let window_box = box_of(&key).filter(|_| kind == ObjKind::Stack);
        if window_box.is_some() || (key == "visited" && kind == ObjKind::Button) {
            let on = match value.trim().to_lowercase().as_str() {
                "true" => true,
                "false" => false,
                _ => {
                    return Err(XtError::new(format!(
                        "The {name} is true or false, not \"{value}\""
                    )))
                }
            };
            let Some(part) = window_box else {
                self.set_visited(id, on); // BTN-19
                return Ok(());
            };
            // WIN-49: the decorations with that part, or without it.
            let mut held = decorations_list(&self.get_prop(id, "decorations")?);
            if held.iter().any(|d| d == part) == on {
                return Ok(());
            }
            held.retain(|d| d != part);
            if on {
                held.push(part.to_string());
            }
            return self.set_prop(id, "decorations", &held.join(","));
        }
        // TXT-9: hard-wrapped text is unwrapped: two line ends are one, and
        // one is a space.
        if key == "formattedtext" && kind == ObjKind::Field {
            let paragraphs = value.split("\n\n").map(|p| p.replace('\n', " "));
            return self.set_prop(id, "text", &paragraphs.collect::<Vec<_>>().join("\n"));
        }
        // GRC-32: the points' top left stays where it is.
        if key == "relativepoints" && kind == ObjKind::Graphic {
            let now = self.get_prop(id, "points")?;
            let at = match points_rect(&now, 0.0) {
                Some(at) => at,
                None => parse_rect(&self.get_prop(id, "rect")?).unwrap_or_default(),
            };
            return self.set_prop(id, "points", &shift_points(value, at[0], at[1]));
        }
        // SYN-4: setting invisible sets visible to the opposite.
        if key == "invisible" {
            let on = match value.trim().to_lowercase().as_str() {
                "true" => true,
                "false" => false,
                _ => {
                    return Err(XtError::new(format!(
                        "invisible must be true or false, not \"{value}\""
                    )))
                }
            };
            return self.set_prop(id, "visible", if on { "false" } else { "true" });
        }
        // PRT-17: setting disabled sets enabled to the opposite.
        if key == "disabled" && (is_control(kind) || kind == ObjKind::Background) {
            let on = match value.trim().to_lowercase().as_str() {
                "true" => true,
                "false" => false,
                _ => {
                    return Err(XtError::new(format!(
                        "disabled must be true or false, not \"{value}\""
                    )))
                }
            };
            return self.set_prop(id, "enabled", if on { "false" } else { "true" });
        }
        // SCB-3, SCB-4: the thumb's size and steps, and the thumb kept in range.
        if kind == ObjKind::Scrollbar {
            let size = matches!(
                key.as_str(),
                "thumbsize" | "pageincrement" | "lineincrement"
            );
            let ranges = matches!(key.as_str(), "startvalue" | "endvalue" | "thumbposition");
            if (size || ranges || key == "style") && !value.trim().is_empty() {
                if size {
                    let n = to_number(value).map_err(|_| {
                        XtError::new(format!("The {name} is a number, not \"{value}\""))
                    })?;
                    // Observed: a step loses its sign. A thumb's size has none to
                    // lose here (OXT-Beyond keeps a negative one).
                    let n = if key == "thumbsize" {
                        n.max(0.0)
                    } else {
                        n.abs()
                    };
                    self.set_prop_plain(id, &key, &format_number(n))?;
                } else {
                    self.set_prop_plain(id, name, value)?;
                }
                return self.keep_thumb_in_range(id);
            }
        }
        // MHC-15: a card's or background's showPict shows and hides its
        // picture, as `show card picture` does in HyperCard.
        if key == "showpict" && matches!(kind, ObjKind::Card | ObjKind::Background) {
            self.set_prop_plain(id, name, value)?;
            let shown = self.get_prop(id, "showpict")?;
            for picture in self.layer_pictures(id) {
                self.set_prop_plain(picture, "visible", &shown)?;
            }
            return Ok(());
        }
        // PRT-18: a button's or field's style and its opaque, showBorder,
        // and shadow are one setting seen two ways, as in OpenXTalk.
        if matches!(kind, ObjKind::Button | ObjKind::Field)
            && matches!(key.as_str(), "style" | "opaque" | "showborder" | "shadow")
        {
            return self.set_look(id, kind, &key, value);
        }
        // GRD-4: a gradient's points move and stretch with its object.
        let gradients: Vec<String> = self
            .get(id)
            .map(|o| {
                o.props
                    .iter()
                    .filter(|(k, v)| {
                        v.is_array()
                            && crate::gradients::stored_name(kind == ObjKind::Graphic, k).is_some()
                    })
                    .map(|(k, _)| k.clone())
                    .collect()
            })
            .unwrap_or_default();
        if gradients.is_empty() || !is_rect_key(&key) {
            return self.set_prop_plain(id, name, value);
        }
        let before = parse_rect(&self.get_prop(id, "rect")?);
        self.set_prop_plain(id, name, value)?;
        let after = parse_rect(&self.get_prop(id, "rect")?);
        if let (Some(old), Some(new)) = (before, after) {
            if let Some(obj) = self.get_mut(id) {
                for name in gradients {
                    if let Some(Value::Array(a)) = obj.props.get(&name) {
                        let moved = crate::gradients::remap(a, old, new);
                        obj.props.insert(name, Value::from(moved));
                    }
                }
            }
        }
        Ok(())
    }

    /// A scrollbar's startValue and endValue, as numbers.
    fn scrollbar_range(&self, id: ObjId) -> (f64, f64) {
        let number = |name, other| {
            let text = self.get_prop(id, name).unwrap_or_default();
            to_number(&text).unwrap_or(other)
        };
        (number("startvalue", 0.0), number("endvalue", 100.0))
    }

    /// SCB-4 (observed in OXT-Beyond, 2026-12-25): the thumbPosition stays
    /// between the startValue and the endValue; a standard scrollbar's goes
    /// only as far as leaves room for its thumb, once its thumbSize is set.
    fn keep_thumb_in_range(&mut self, id: ObjId) -> Result<(), XtError> {
        let Ok(thumb) = to_number(&self.get_prop(id, "thumbposition")?) else {
            return Ok(());
        };
        let (start, end) = self.scrollbar_range(id);
        let own = |name: &str| self.get(id).and_then(|o| o.props.get(name));
        let bar = !matches!(
            self.get_prop(id, "style")?.trim().to_lowercase().as_str(),
            "scale" | "progress"
        );
        let size = own("thumbsize").and_then(|v| to_number(v.text()).ok());
        let room = size.filter(|_| bar).unwrap_or(0.0);
        let (low, high) = (start.min(end), start.max(end));
        let kept = thumb.min(high - room).max(low);
        if kept != thumb {
            self.set_prop_plain(id, "thumbposition", &format_number(kept))?;
        }
        Ok(())
    }

    /// The margin a new object of this kind has on every side.
    pub(crate) fn usual_margin(&self, kind: ObjKind) -> f64 {
        let props = self.kinds.props(kind);
        let usual = props.iter().find(|d| d.name == "margins");
        usual
            .and_then(|d| d.default.trim().parse().ok())
            .unwrap_or(4.0)
    }

    /// WIN-50: does the stack cover the screen?
    pub fn is_fullscreen(&self, stack: ObjId) -> bool {
        self.fullscreen.contains_key(&stack)
    }

    /// `set the fullscreen` (WIN-50): true remembers the rect, which false
    /// puts back. The interpreter then gives it the screen's (`fill_screen`).
    fn set_fullscreen(&mut self, stack: ObjId, value: &str) -> Result<(), XtError> {
        match value.trim().to_lowercase().as_str() {
            "true" => {
                if !self.is_fullscreen(stack) {
                    let rect = self.get_prop(stack, "rect")?;
                    self.fullscreen.insert(stack, rect);
                }
                Ok(())
            }
            "false" => match self.fullscreen.remove(&stack) {
                Some(rect) => self.set_prop(stack, "rect", &rect),
                None => Ok(()),
            },
            _ => Err(XtError::new(format!(
                "The fullscreen of a stack is true or false, not \"{value}\""
            ))),
        }
    }

    /// WIN-51: how a fullscreen stack fills the screen. Read back in
    /// lowercase but for `showAll`, as observed in OXT-Beyond 9.7.1.
    fn set_fullscreen_mode(&mut self, stack: ObjId, value: &str) -> Result<(), XtError> {
        let mode = match value.trim().to_lowercase().as_str() {
            "" => "",
            "exactfit" => "exactfit",
            "letterbox" => "letterbox",
            "noborder" => "noborder",
            "noscale" => "noscale",
            "showall" => "showAll",
            _ => {
                return Err(XtError::new(format!(
                    "The fullscreenMode is empty, exactFit, letterbox, noBorder, noScale, or showAll, not \"{value}\""
                )))
            }
        };
        // Only the empty mode changes the stack's size.
        if let Some(rect) = self.fullscreen.get(&stack).cloned() {
            self.fill_screen(stack, &rect);
        }
        let obj = self.get_mut(stack).ok_or_else(gone)?;
        obj.props.insert("fullscreenmode".to_string(), mode.into());
        Ok(())
    }

    /// Give a fullscreen stack this rect: in the empty mode, the screen's.
    pub(crate) fn fill_screen(&mut self, stack: ObjId, rect: &str) {
        if let Some(obj) = self.get_mut(stack) {
            obj.props.insert("rect".to_string(), rect.into());
        }
    }

    /// MRG-1: an object's margins: left, top, right, and bottom.
    pub(crate) fn margins_of(&self, id: ObjId) -> [f64; 4] {
        let Some(obj) = self.get(id) else {
            return [0.0; 4];
        };
        let own = |name: &str| {
            let value = obj.props.get(name)?;
            value.text().trim().parse::<f64>().ok()
        };
        let all = own("margins").unwrap_or_else(|| self.usual_margin(obj.kind));
        MARGIN_PROPS.map(|side| own(side).unwrap_or(all))
    }

    /// MRG-2 (observed in OXT-Beyond 9.7.1, 2026-12-26): how far in from a
    /// field's or button's rect its text is: left, top, right, and bottom.
    /// It is the margin, and what the borderWidth is over 2, shown or not;
    /// a field's text is 4 pixels nearer its top and bottom than that. A
    /// checkbox's or radio button's label comes after its box, 13 pixels
    /// wide, and the margin twice.
    pub(crate) fn text_room(&self, id: ObjId) -> [f64; 4] {
        let mut room = self.margins_of(id);
        let prop = |name: &str| self.get_prop(id, name).unwrap_or_default();
        let kind = self.get(id).map(|o| o.kind);
        let style = prop("style").to_lowercase();
        if kind == Some(ObjKind::Button) && matches!(style.as_str(), "checkbox" | "radiobutton") {
            room[0] = 13.0 + 2.0 * room[0];
            return room;
        }
        let border = prop("borderwidth").trim().parse::<f64>().unwrap_or(2.0) - 2.0;
        let up = if kind == Some(ObjKind::Field) {
            4.0
        } else {
            0.0
        };
        for (i, side) in room.iter_mut().enumerate() {
            *side += border - if i % 2 == 1 { up } else { 0.0 };
        }
        room
    }

    /// MRG-1 (observed in OXT-Beyond 9.7.1, 2026-12-26): the margins are one
    /// number for every side, or four: left, top, right, and bottom. A side
    /// set alone leaves the others. They are whole numbers, kept either as
    /// the margins alone or as all four sides, so the order a saved stack's
    /// properties are read in makes no difference.
    fn set_margins(&mut self, id: ObjId, key: &str, value: &str) -> Result<(), XtError> {
        let numbers: Option<Vec<f64>> = value
            .split(',')
            .map(|n| n.trim().parse::<f64>().ok().filter(|n| n.is_finite()))
            .map(|n| n.map(f64::round))
            .collect();
        let (one, sides) = match numbers.as_deref() {
            Some([n]) => (*n, None),
            Some(&[l, t, r, b]) if key == "margins" => (l, Some([l, t, r, b])),
            _ if key == "margins" => {
                return Err(XtError::new(format!(
                "The margins are one number, or four (left, top, right, bottom), not \"{value}\""
            )))
            }
            _ => {
                return Err(XtError::new(format!(
                    "The {key} is a number, not \"{value}\""
                )))
            }
        };
        let sides = sides.unwrap_or_else(|| {
            let mut sides = self.margins_of(id);
            match MARGIN_PROPS.iter().position(|p| *p == key) {
                Some(i) => sides[i] = one,
                None => sides = [one; 4],
            }
            sides
        });
        let same = sides.iter().all(|n| *n == sides[0]);
        let usual = self.usual_margin(self.get(id).ok_or_else(gone)?.kind);
        let obj = self.get_mut(id).ok_or_else(gone)?;
        let all = if same { sides[0] } else { usual };
        obj.props
            .insert("margins".to_string(), format_number(all).into());
        for (side, n) in MARGIN_PROPS.iter().zip(sides) {
            let own = if same {
                String::new()
            } else {
                format_number(n)
            };
            obj.props.insert(side.to_string(), own.into());
        }
        Ok(())
    }

    /// Is this object in a stack that came from HyperCard, or in a substack
    /// of one, as its icons are?
    pub(crate) fn is_from_hypercard(&self, id: ObjId) -> bool {
        let stack = self.stack_of(id);
        let main = stack.and_then(|s| self.get(s)).and_then(|s| s.parent);
        [stack, main]
            .into_iter()
            .flatten()
            .any(|s| self.hc_addressing(s))
    }

    /// IMG-24: an image's id can be set, as in OpenXTalk, so that icons keep
    /// their numbers. OpenXTalk leaves it to scripts not to take one that is
    /// in use in the stack; here that is an error, as one of the two objects
    /// couldn't be found any more.
    ///
    /// IMG-25 (maintainer, 2027-01-01): in a stack from HyperCard it can be
    /// below 0. Resources of the classic Mac were numbered from -32768 to
    /// 32767, so such a stack's icon can have such a number, and its scripts
    /// ask for it by that. Elsewhere a number below 1 changes nothing, and
    /// nor does 0 anywhere, as in OXT-Beyond 9.7.1 (observed that day).
    fn set_image_id(&mut self, id: ObjId, value: &str) -> Result<(), XtError> {
        let new: i64 = (value.trim().parse())
            .map_err(|_| XtError::new("The id of an image is a whole number"))?;
        if new == 0 || (new < 0 && !self.is_from_hypercard(id)) {
            return Ok(());
        }
        let stack = self.stack_of(id).ok_or_else(gone)?;
        let old = self.get(id).ok_or_else(gone)?.id;
        if new == old {
            return Ok(());
        }
        if self.by_id.contains_key(&(stack, new)) {
            return Err(XtError::new(format!(
                "Another object of this stack has the id {new}"
            )));
        }
        self.by_id.remove(&(stack, old));
        self.by_id.insert((stack, new), id);
        self.get_mut(id).ok_or_else(gone)?.id = new;
        // The next object made gets a higher one: ids aren't used again.
        let last = self.next_ids.entry(stack).or_insert(0);
        *last = (*last).max(new);
        Ok(())
    }

    /// Set a property, without the PRT-17 and PRT-18 links between
    /// properties that `set_prop` keeps.
    fn set_prop_plain(&mut self, id: ObjId, name: &str, value: &str) -> Result<(), XtError> {
        let key = canonical_prop(&name.to_lowercase());
        let kind = self.get(id).ok_or_else(gone)?.kind;
        if key == "id" && kind == ObjKind::Image {
            return self.set_image_id(id, value);
        }
        if matches!(
            key.as_str(),
            "id" | "number"
                | "owner"
                | "formattedwidth"
                | "formattedheight"
                | "defaultbutton"
                | "xtchanged"
                | "cardnames"
                | "cardids"
                | "xtpropertyinfo"
                | "xtmessages"
        ) {
            return Err(XtError::new(format!(
                "The {key} of an object can't be changed"
            )));
        }
        if self.lists_parts(kind, &key) {
            return Err(XtError::new(format!(
                "The {key} of an object can't be changed"
            )));
        }
        if self.kinds.is_builtin(kind, "margins")
            && (key == "margins" || MARGIN_PROPS.contains(&key.as_str()))
        {
            return self.set_margins(id, &key, value);
        }
        // MRG-3: nothing of its own, but the margins.
        if key == "widemargins" && kind == ObjKind::Field {
            let wide = match value.trim().to_lowercase().as_str() {
                "true" => WIDE_MARGIN,
                "false" => self.usual_margin(kind),
                _ => {
                    return Err(XtError::new(format!(
                        "The wideMargins is true or false, not \"{value}\""
                    )))
                }
            };
            return self.set_margins(id, "margins", &format_number(wide));
        }
        if key == "orientation" && kind == ObjKind::Scrollbar {
            return Err(XtError::new(
                "The orientation of a scrollbar can't be set: change its width and height",
            ));
        }
        if is_picture(kind, &key) {
            return self.set_picture(id, &key, Value::from(value));
        }
        if key == "layer" && has_layer(kind) {
            return self.set_layer(id, value);
        }
        // Each line sets the color in its place (CLR-6); an empty line
        // leaves that color as it is. Checked before any is set, so a bad
        // line changes nothing.
        if key == "colors" && has_colors(kind) {
            let lines: Vec<&str> = value.lines().collect();
            if lines.len() > COLOR_PROPS.len() {
                return Err(XtError::new(format!(
                    "The colors are {} lines, one for each color, so they can't be {} lines",
                    COLOR_PROPS.len(),
                    lines.len()
                )));
            }
            for line in &lines {
                if !line.trim().is_empty() && crate::color::parse(line.trim())?.is_none() {
                    return Err(XtError::new(format!("\"{}\" isn't a color", line.trim())));
                }
            }
            for (line, prop) in lines.iter().zip(COLOR_PROPS) {
                if !line.trim().is_empty() {
                    self.set_prop(id, prop, line.trim())?;
                }
            }
            return Ok(());
        }
        // PAT-1: as with the colors, an empty line leaves its pattern.
        if key == "patterns" && has_colors(kind) {
            let lines: Vec<&str> = value.lines().collect();
            if lines.len() > PATTERN_PROPS.len() {
                return Err(XtError::new(format!(
                    "The patterns are 8 lines, one for each color, so they can't be {} lines",
                    lines.len()
                )));
            }
            for line in &lines {
                pattern_number(line)?;
            }
            for (line, prop) in lines.iter().zip(PATTERN_PROPS) {
                if !line.trim().is_empty() {
                    self.set_prop(id, prop, line.trim())?;
                }
            }
            return Ok(());
        }
        // Remember when a button became the default (BTN-8). Setting it to
        // true again changes nothing: in OXT-Beyond 9.7.1, A, then C, then A
        // again leaves C the defaultButton (observed 2026-12-11).
        if key == "default" && kind == ObjKind::Button {
            if value.trim().eq_ignore_ascii_case("true") {
                if !self.default_set.contains_key(&id) {
                    self.default_seq += 1;
                    self.default_set.insert(id, self.default_seq);
                }
            } else {
                self.default_set.remove(&id);
            }
        }
        // BTN-11: buttons with the same family number act as one set, as
        // in OpenXTalk (OXT-Beyond, observed 2026-12-12): setting one's
        // hilite to true sets the others' on the same card or background
        // to false.
        if key == "hilite" && kind == ObjKind::Button && value.trim().eq_ignore_ascii_case("true") {
            let family = self.get_prop(id, "family").unwrap_or_default();
            if !matches!(family.trim(), "" | "0") {
                let parent = self.get(id).and_then(|o| o.parent);
                let others: Vec<ObjId> = parent
                    .and_then(|p| self.get(p))
                    .map(|p| p.children.clone())
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|o| *o != id)
                    .filter(|o| self.get(*o).is_some_and(|b| b.kind == ObjKind::Button))
                    .filter(|o| {
                        self.get_prop(*o, "family")
                            .is_ok_and(|f| f.trim() == family.trim())
                    })
                    .collect();
                for other in others {
                    self.set_prop(other, "hilite", "false")?;
                }
            }
        }
        // GRP-4: in a group whose radioBehavior is true (as at first), its
        // radio buttons act as one set.
        if key == "hilite" && kind == ObjKind::Button && value.trim().eq_ignore_ascii_case("true") {
            let radio = |w: &Self, b: ObjId| {
                w.get_prop(b, "style")
                    .is_ok_and(|s| s.eq_ignore_ascii_case("radiobutton"))
            };
            let parent = self.get(id).and_then(|o| o.parent);
            if let Some(group) = parent.filter(|p| self.get(*p).is_some_and(|g| is_group(g.kind))) {
                if radio(self, id)
                    && self
                        .get_prop(group, "radiobehavior")
                        .is_ok_and(|r| r != "false")
                {
                    for other in self.group_buttons(group) {
                        if other != id && radio(self, other) {
                            self.set_prop(other, "hilite", "false")?;
                        }
                    }
                }
            }
        }
        // GRP-5: the hilitedButton is a number among the group's buttons;
        // setting it hilites that one and turns the others off, and 0 turns
        // them all off. Its id and its name too.
        if is_group(kind)
            && matches!(
                key.as_str(),
                "hilitedbutton" | "hilitedbuttonid" | "hilitedbuttonname"
            )
        {
            let buttons = self.group_buttons(id);
            let want = value.trim();
            let chosen =
                match key.as_str() {
                    "hilitedbutton" => {
                        let n: usize = want.parse().map_err(|_| {
                            XtError::new(format!("The hilitedButton is a number, not \"{want}\""))
                        })?;
                        match n {
                            0 => None,
                            _ => Some(*buttons.get(n - 1).ok_or_else(|| {
                                XtError::new(format!("The group has no button {n}"))
                            })?),
                        }
                    }
                    "hilitedbuttonid" => match want {
                        "" | "0" => None,
                        _ => Some(
                            *buttons
                                .iter()
                                .find(|b| self.get_prop(**b, "id").is_ok_and(|i| i == want))
                                .ok_or_else(|| {
                                    XtError::new(format!("The group has no button id {want}"))
                                })?,
                        ),
                    },
                    _ => match want {
                        "" => None,
                        _ => Some(
                            *buttons
                                .iter()
                                .find(|b| {
                                    self.get_prop(**b, "name")
                                        .is_ok_and(|n| n.eq_ignore_ascii_case(want))
                                })
                                .ok_or_else(|| {
                                    XtError::new(format!("The group has no button \"{want}\""))
                                })?,
                        ),
                    },
                };
            for b in buttons {
                if Some(b) != chosen {
                    self.set_prop(b, "hilite", "false")?;
                }
            }
            if let Some(b) = chosen {
                self.set_prop(b, "hilite", "true")?;
            }
            return Ok(());
        }
        // showIcon (BTN-9) is worked out from the icons until set; setting
        // any of them shows them, and taking the last away hides them, as in
        // OpenXTalk (BTN-25, observed in OXT-Beyond 2027-01-01).
        if kind == ObjKind::Button && ICONS.contains(&key.as_str()) {
            let has = |value: &str| !matches!(value.trim(), "" | "0");
            let others = ICONS
                .iter()
                .any(|other| *other != key && self.get_prop(id, other).is_ok_and(|v| has(&v)));
            let show = has(value).to_string();
            if (has(value) || !others) && !self.holds(id, "showicon", &show) {
                if let Some(obj) = self.get_mut(id) {
                    obj.props.insert("showicon".to_string(), Value::from(show));
                }
            }
        }
        if key == "mode" && kind == ObjKind::Stack {
            return Err(XtError::new(
                "Change a stack's mode with toplevel, modeless, palette, or modal stack, or go stack ... as modal",
            ));
        }
        // A number above 0, or empty for 1 (WIN-32), as in OpenXTalk; a
        // card's the same (WIN-33).
        if key == "scalefactor" && matches!(kind, ObjKind::Stack | ObjKind::Card) {
            let t = value.trim();
            if !t.is_empty() && !to_number(t).is_ok_and(|n| n > 0.0) {
                return Err(XtError::new(format!(
                    "The scaleFactor must be a number above 0, so it can't be {t}"
                )));
            }
        }
        if key == "substacks" && kind == ObjKind::Stack {
            return Err(XtError::new(
                "Make a substack by setting its mainStack to the name of a stack",
            ));
        }
        if is_group(kind) && (key == "backgroundbehavior" || key == "sharedbehavior") {
            let on = match value.trim().to_lowercase().as_str() {
                "true" => true,
                "false" => false,
                _ => return Err(XtError::new(format!("The {key} must be true or false"))),
            };
            return if key == "sharedbehavior" {
                self.set_shared(id, on)
            } else {
                self.set_background(id, on)
            };
        }
        if key == "mainstack" && kind == ObjKind::Stack {
            // SUB-2: by name, as LiveCode scripts write it.
            let main = self
                .first_named(&self.stacks.clone(), value.trim())
                .ok_or_else(|| {
                    XtError::new(format!("There is no stack named \"{}\"", value.trim()))
                })?;
            return self.set_mainstack(id, main);
        }
        // List fields (LFD-1, LFD-2), as LiveCode's dictionary describes
        // them: a list can't wrap; toggling lines needs several of them.
        let mut tidied = None;
        if kind == ObjKind::Field {
            let on = value.trim().eq_ignore_ascii_case("true");
            match key.as_str() {
                // LFD-5: a list is locked too, as nobody types into one; a
                // script can unlock it again (both observed in OXT-Beyond
                // 9.7.1, 2026-12-25).
                "listbehavior" if on => {
                    self.set_prop(id, "dontwrap", "true")?;
                    self.set_prop(id, "locktext", "true")?;
                }
                "dontwrap" if !on && self.get_prop(id, "listbehavior")? == "true" => {
                    return Ok(());
                }
                "togglehilites" if on => {
                    self.set_prop(id, "multiplehilites", "true")?;
                    self.set_prop(id, "noncontiguoushilites", "true")?;
                }
                // Each column's width: the stops add them up (TBL-1).
                "tabwidths" => {
                    let mut at = 0;
                    let mut stops = Vec::new();
                    for w in value.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                        match w.parse::<f64>() {
                            Ok(n) if n >= 0.0 => at += n.round() as i64,
                            _ => {
                                return Err(XtError::new(format!(
                                    "The tabWidths are column widths in pixels, such as 100,80, not \"{w}\""
                                )))
                            }
                        }
                        stops.push(at.to_string());
                    }
                    return self.set_prop(id, "tabstops", &stops.join(","));
                }
                "tabstops" => {
                    tab_stops(value)?;
                }
                // A new textSize brings the textHeight back to 4/3 of it, as
                // in OpenXTalk (TBL-4).
                "textsize" => {
                    if let Some(o) = self.get_mut(id) {
                        o.props.remove("textheight");
                    }
                }
                // Every column this wide (TBL-5): one stop, which repeats.
                "colwidth" => return self.set_prop(id, "tabstops", value),
                "textheight" => {
                    let t = value.trim();
                    if !t.is_empty() && !t.parse::<f64>().is_ok_and(|n| n >= 4.0) {
                        return Err(XtError::new(format!(
                            "The textHeight is 4 pixels or more, or empty for the textSize's, not \"{t}\""
                        )));
                    }
                }
                "tabalign" => {
                    for a in value.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                        if !["left", "center", "right"].contains(&a.to_lowercase().as_str()) {
                            return Err(XtError::new(format!(
                                "The tabAlign is left, center or right for each column, not \"{a}\""
                            )));
                        }
                    }
                }
                // A table (TBL-2): grid lines, columns and a header row.
                "style" if value.trim().eq_ignore_ascii_case("table") => {
                    self.set_prop(id, "hgrid", "true")?;
                    self.set_prop(id, "vgrid", "true")?;
                    self.set_prop(id, "dontwrap", "true")?;
                    if self.get_prop(id, "tabstops")?.is_empty() {
                        self.set_prop(id, "tabstops", "75")?;
                    }
                }
                // Kept in order, once each: "1,4".
                "hilitedline" => {
                    let lines = hilited_lines(value)?;
                    let text: Vec<String> = lines.iter().map(|n| n.to_string()).collect();
                    tidied = Some(text.join(","));
                }
                _ => {}
            }
        }
        let value = tidied.as_deref().unwrap_or(value);
        // SEL-8: one object, the others staying as they are.
        if key == "selected" && is_control(kind) {
            let on = match value.trim().to_lowercase().as_str() {
                "true" => true,
                "false" => false,
                _ => {
                    return Err(XtError::new(format!(
                        "Expected true or false but found \"{value}\""
                    )))
                }
            };
            self.selected.retain(|s| *s != id);
            if on {
                self.selected.push(id);
            }
            return Ok(());
        }
        if (kind == ObjKind::Card || is_group(kind))
            && matches!(
                key.as_str(),
                "formattedrect" | "formattedleft" | "formattedtop"
            )
        {
            return Err(XtError::new(format!(
                "The {key} of an object can't be changed"
            )));
        }
        if (kind == ObjKind::Field && matches!(key.as_str(), "scroll" | "vscroll" | "hscroll"))
            || (matches!(kind, ObjKind::Group | ObjKind::Background)
                && matches!(key.as_str(), "vscroll" | "hscroll"))
        {
            let to = value
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or_else(|| XtError::new(format!("Expected a number but found \"{value}\"")))?
                .round();
            // GRP-9: a group may scroll past what it holds.
            let to = if self.scrolls_freely(id, key == "hscroll") {
                to
            } else if is_group(kind) {
                // SCL-9: no further than its end, as in OXT.
                to.min(self.most_scroll(id, key == "hscroll")?).max(0.0)
            } else {
                to.max(0.0)
            };
            let (mut x, mut y) = self.field_scroll(id);
            *(if key == "hscroll" { &mut x } else { &mut y }) = to;
            self.scroll_count += 1;
            self.scrolled.insert(id, (x, y));
            self.touch(id);
            self.script_scrolls.insert(id, (x, y, self.scroll_count));
            return Ok(());
        }
        if kind == ObjKind::Field && matches!(key.as_str(), "vscrollbar" | "hscrollbar") {
            let on = value.trim().to_lowercase();
            if on != "true" && on != "false" {
                return Err(XtError::new(format!("The {key} must be true or false")));
            }
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert(key, Value::from(on));
            }
            return Ok(());
        }
        // GRP-9: bounded again, a group goes back to what it holds.
        if is_group(kind)
            && matches!(
                key.as_str(),
                "vscrollbar" | "hscrollbar" | "unboundedvscroll" | "unboundedhscroll"
            )
        {
            let on = value.trim().to_lowercase();
            if on != "true" && on != "false" {
                return Err(XtError::new(format!("The {key} must be true or false")));
            }
            let across = key.contains("hscroll");
            let was_free = self.scrolls_freely(id, across);
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert(key, Value::from(on));
            }
            if was_free && !self.scrolls_freely(id, across) {
                self.scroll_within(id, across)?;
            }
            return Ok(());
        }
        // The scrolling style has a vertical scrollbar (SCL-1).
        if kind == ObjKind::Field && key == "style" && value.eq_ignore_ascii_case("scrolling") {
            if let Some(obj) = self.get_mut(id) {
                obj.props.remove("vscrollbar");
            }
        }
        if key == "scroll" && kind == ObjKind::Stack {
            let to = parse_point(value)
                .filter(|(x, y)| x.is_finite() && y.is_finite())
                .ok_or_else(|| XtError::new("Expected two numbers, like 100,80"))?;
            self.scrolled.insert(id, to);
            self.touch(id);
            // Kept within the card now, so a later change of size can't bring
            // back a scroll that was never possible.
            let kept = self.scroll_of(id);
            self.scrolled.insert(id, kept);
            self.touch(id);
            return Ok(());
        }
        if key == "iconic" && kind == ObjKind::Stack {
            match value.trim().to_lowercase().as_str() {
                "true" => self.set_iconic(id, true),
                "false" => self.set_iconic(id, false),
                _ => {
                    return Err(XtError::new(format!(
                        "Expected true or false but found \"{value}\""
                    )))
                }
            }
            return Ok(());
        }
        // STF-1: the last line's end isn't kept, as observed.
        if key == "stackfiles" && kind == ObjKind::Stack && value.ends_with('\n') {
            return self.set_prop_plain(id, name, value.trim_end_matches('\n'));
        }
        if key == "filename" && kind == ObjKind::Stack {
            self.files.insert(id, value.to_string());
            return Ok(());
        }
        // A field's text: its styles follow the change (STY-2).
        if key == "text" && kind == ObjKind::Field {
            if self.holds(id, &key, value) {
                return Ok(());
            }
            let old = self.get_prop(id, "text")?;
            if let Some(obj) = self.get_mut(id) {
                obj.styles = obj.styles.adjust(&old, value);
                obj.props.insert(key, Value::from(value));
            }
            return Ok(());
        }
        // Its text and styles together, as htmlText (STY-4), RTFText
        // (STY-6), or markdownText (STY-7).
        if kind == ObjKind::Field && crate::styles::is_form(&key) {
            let (text, runs) = crate::styles::from_form(&key, value)?;
            return self.set_styled(id, &text, runs);
        }
        if key == "styledtext" && kind == ObjKind::Field {
            return Err(XtError::new(
                "The styledText of a field is an array; set it to one",
            ));
        }
        // The firstIndent of the lines that set none (PAR-2).
        if key == "firstindent" && kind == ObjKind::Field {
            let mut v = crate::styles::line_value(&key, value)?;
            if v.is_empty() {
                v = "0".to_string();
            }
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert(key, Value::from(v));
            }
            return Ok(());
        }
        // A field's own textStyle, in its usual form (STY-1).
        if key == "textstyle" && kind == ObjKind::Field {
            let v = crate::styles::normalize_style(value)?;
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert(key, Value::from(v));
            }
            return Ok(());
        }
        let rect_key = is_rect_key(&key);
        if rect_key && kind == ObjKind::Card {
            return Err(XtError::new(format!(
                "A card is as big as its stack: set the {key} of the stack instead"
            )));
        }
        if rect_key && has_rect(kind) {
            let current = self
                .get(id)
                .and_then(|o| o.props.get("rect"))
                .and_then(|r| parse_rect(r.text()))
                .unwrap_or([0.0; 4]);
            let updated = changed_rect(&key, current, value)?;
            let rect = format_rect(updated);
            if self.holds(id, "rect", &rect) {
                return Ok(());
            }
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert("rect".to_string(), Value::from(rect));
            }
            // An SVG picture is drawn again at its new size (DRW-4).
            let size = |r: [f64; 4]| (r[2] - r[0], r[3] - r[1]);
            if kind == ObjKind::Image && size(updated) != size(current) {
                if let Some(obj) = self.get_mut(id) {
                    if obj.props.contains_key("svgxml") {
                        obj.props.remove("text");
                    }
                }
            }
            // Moving a group moves what it holds (OBJ-18): its parts shift
            // by as much as its top left did. Resizing it moves nothing.
            let (dx, dy) = (updated[0] - current[0], updated[1] - current[1]);
            if is_group(kind) && (dx != 0.0 || dy != 0.0) && !self.opening {
                // GRP-7: and its boundingRect goes with it.
                if let Some(obj) = self.get_mut(id) {
                    let bounds = obj.props.get("boundingrect");
                    if let Some([l, t, r, b]) = bounds.and_then(|v| parse_rect(v.text())) {
                        let moved = format_rect([l + dx, t + dy, r + dx, b + dy]);
                        obj.props.insert("boundingrect".to_string(), moved.into());
                    }
                }
                self.shift_parts(id, dx, dy);
            }
            // A graphic's points follow its rect, moved and stretched (GRC-2).
            if kind == ObjKind::Graphic && updated != current {
                self.map_graphic_points(id, current, updated);
            }
            return Ok(());
        }
        // What handles a graphic shows (EDM-12), as LiveCode writes them.
        if key == "editmode" && kind == ObjKind::Graphic {
            let mode = match value.trim().to_lowercase().as_str() {
                "none" | "" => "none",
                "polygon" => "polygon",
                "strokegradient" => "strokeGradient",
                "fillgradient" => "fillGradient",
                _ => {
                    return Err(XtError::new(format!(
                        "The editMode of a graphic is none, polygon, strokeGradient, or fillGradient, not \"{value}\""
                    )))
                }
            };
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert(key, Value::from(mode));
            }
            return Ok(());
        }
        // A graphic's SVG path (GRC-3, GRC-4): checked, kept as written, and
        // the points are emptied.
        if key == "svgpath" && kind == ObjKind::Graphic {
            crate::path::parse(value)?;
            if let Some(obj) = self.get_mut(id) {
                if value.trim().is_empty() {
                    obj.props.remove("svgpath");
                } else {
                    obj.props.insert(key, Value::from(value));
                    obj.props.remove("points");
                }
            }
            return Ok(());
        }
        // IMG-19
        if kind == ObjKind::Image && key == "angle" {
            let n: f64 = value.trim().parse().unwrap_or(f64::NAN);
            if !n.is_finite() {
                return Err(XtError::new(format!(
                    "The angle of an image is a number of degrees, not \"{value}\""
                )));
            }
            self.turn_image(id, n.rem_euclid(360.0));
            return Ok(());
        }
        // Angles (GRC-10), as LiveCode keeps them: 0 to 359, and an arc of
        // at most a whole turn. An oval's startAngle is its angle.
        if kind == ObjKind::Graphic && matches!(key.as_str(), "angle" | "startangle" | "arcangle") {
            let n: f64 = value.trim().parse().map_err(|_| {
                XtError::new(format!(
                    "The {key} of a graphic is a number of degrees, not \"{value}\""
                ))
            })?;
            let oval = self.get_prop(id, "style")?.eq_ignore_ascii_case("oval");
            let (key, n) = match key.as_str() {
                "arcangle" => (key, n.clamp(0.0, 360.0)),
                "startangle" if oval => ("angle".to_string(), n.rem_euclid(360.0)),
                _ => (key, n.rem_euclid(360.0)),
            };
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert(key, Value::from(format_number(n)));
            }
            return Ok(());
        }
        // PRT-19, as observed in OXT-Beyond (2026-12-20): a blendLevel is
        // rounded, and kept from 0 to 100.
        let blends = is_control(kind) || kind == ObjKind::Background;
        if key == "blendlevel" && (blends || kind == ObjKind::Stack) {
            let level: f64 = value.trim().parse().unwrap_or(f64::NAN);
            if level.is_nan() {
                return Err(XtError::new(format!(
                    "The blendLevel is a number from 0 (solid) to 100 (clear), not \"{value}\""
                )));
            }
            let level = format_number(level.round().clamp(0.0, 100.0));
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert(key, Value::from(level));
            }
            return Ok(());
        }
        if key == "ink" && blends {
            let Some(n) = crate::inks::number(value.trim()) else {
                return Err(XtError::new(format!(
                    "There is no ink \"{value}\". The usual one is srcCopy; others are blendMultiply, blendScreen, and blendDifference"
                )));
            };
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert(key, Value::from(crate::inks::INKS[n]));
            }
            return Ok(());
        }
        // GRC-31: how a graphic's lines are drawn.
        if kind == ObjKind::Graphic
            && matches!(
                key.as_str(),
                "capstyle" | "joinstyle" | "miterlimit" | "dashes" | "roundends"
            )
        {
            let (key, value) = line_style(&key, value)?;
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert(key.to_string(), Value::from(value));
            }
            return Ok(());
        }
        // CUR-3
        if matches!(key.as_str(), "hotspot" | "xhot" | "yhot") && kind == ObjKind::Image {
            let whole: Option<Vec<i64>> = value.split(',').map(|n| n.trim().parse().ok()).collect();
            let wrong = || {
                XtError::new(format!(
                    "The hotSpot is a point of the image, such as 1,1 for its top left, not \"{value}\""
                ))
            };
            let spot = match (key.as_str(), whole.ok_or_else(wrong)?.as_slice()) {
                ("hotspot", [x, y]) => format!("{x},{y}"),
                ("xhot", [x]) => format!("{x},{}", self.get_prop(id, "yhot")?),
                ("yhot", [y]) => format!("{},{y}", self.get_prop(id, "xhot")?),
                _ => return Err(wrong()),
            };
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert("hotspot".to_string(), Value::from(spot));
            }
            return Ok(());
        }
        if key == "fillrule" && kind == ObjKind::Graphic {
            // LiveCode's SVG Icon widget writes non-zero and even-odd.
            let rule = value.trim().to_lowercase().replace('-', "");
            if !matches!(rule.as_str(), "none" | "nonzero" | "evenodd") {
                return Err(XtError::new(format!(
                    "The fillRule is none, nonzero (non-zero), or evenodd (even-odd), not \"{value}\""
                )));
            }
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert(key, Value::from(rule));
            }
            return Ok(());
        }
        // Setting a graphic's points fits its rect around them (GRC-2).
        if key == "points" && kind == ObjKind::Graphic {
            let line = self
                .get_prop(id, "linesize")?
                .trim()
                .parse::<f64>()
                .unwrap_or(1.0);
            if let Some(obj) = self.get_mut(id) {
                if value.trim().is_empty() {
                    obj.props.remove("points");
                    return Ok(());
                }
                obj.props.insert(key, Value::from(value));
                // The last one set wins (GRC-4).
                obj.props.remove("svgpath");
                if let Some(rect) = points_rect(value, line) {
                    obj.props
                        .insert("rect".to_string(), Value::from(format_rect(rect)));
                }
            }
            return Ok(());
        }
        // A color (CLR-5): checked, then kept as written, so `navy` reads
        // back as `navy`. Empty removes it: the part inherits again.
        if is_color_prop(kind, &key) {
            let text = value.trim();
            crate::color::parse(text)?;
            // A file may hold both a color and a pattern for it.
            let slot = COLOR_PROPS.iter().position(|p| *p == key);
            let pattern = slot.and_then(|n| self.get(id)?.props.get(PATTERN_PROPS[n]));
            if pattern.is_none() && self.holds(id, &key, text) {
                return Ok(());
            }
            let plain = self.is_plain_group(id) && pattern.is_none();
            let object = if plain {
                self.tints += 1;
                self.get_mut_alone(id)
            } else {
                self.get_mut(id)
            };
            if let Some(obj) = object {
                if text.is_empty() {
                    obj.props.remove(&key);
                } else {
                    // PAT-1: a color takes the place of its slot's pattern.
                    if let Some(slot) = COLOR_PROPS.iter().position(|p| *p == key) {
                        obj.props.remove(PATTERN_PROPS[slot]);
                    }
                    obj.props.insert(key, Value::from(text));
                }
            }
            return Ok(());
        }
        // PAT-1: a pattern takes the place of its slot's color.
        if is_pattern_prop(kind, &key) {
            let number = pattern_number(value)?;
            if let Some(obj) = self.get_mut(id) {
                if number.is_empty() {
                    obj.props.remove(&key);
                } else {
                    if let Some(slot) = PATTERN_PROPS.iter().position(|p| *p == key) {
                        obj.props.remove(COLOR_PROPS[slot]);
                    }
                    obj.props.insert(key, Value::from(number));
                }
            }
            return Ok(());
        }
        if key == "stackappearance" && kind == ObjKind::Stack {
            let v = value.trim().to_lowercase();
            if !matches!(v.as_str(), "system" | "light" | "dark") {
                return Err(XtError::new(format!(
                    "The stackAppearance is system, light, or dark, not \"{value}\""
                )));
            }
            if let Some(obj) = self.get_mut(id) {
                obj.props.insert(key, Value::from(v));
            }
            return Ok(());
        }
        // A property whose type is boolean takes only true or false (PRT-9).
        let is_boolean = self
            .kinds
            .decl(kind, &key)
            .is_some_and(|d| d.ty == "boolean");
        let stored = if is_boolean {
            match value.trim().to_lowercase().as_str() {
                "true" => "true".to_string(),
                "false" => "false".to_string(),
                _ => {
                    return Err(XtError::new(format!(
                        "Expected true or false but found \"{value}\""
                    )))
                }
            }
        } else {
            value.to_string()
        };
        if self.holds(id, &key, &stored) {
            return Ok(());
        }
        // Lists of names are kept until something changes widely.
        if key == "name" {
            self.changed_widely();
        }
        // A group's custom property is no one else's affair (BKD-14), unless
        // it means something to other kinds: a group's cantSelect does to
        // what is in it.
        // Its visible isn't either: a backend hides it with all it holds.
        let own = self.is_custom_prop(id, &key) && !self.kinds.is_known(&key);
        let object = if self.is_plain_group(id) && (own || key == "visible") {
            self.get_mut_alone(id)
        } else {
            self.get_mut(id)
        };
        if let Some(obj) = object {
            obj.props.insert(key, Value::from(stored));
        }
        Ok(())
    }

    /// Does the object have this very text there already, or, for empty
    /// text, nothing? Then setting it changes nothing, and nothing has to be
    /// described again: for a group, that is everything on the card (BKD-12).
    fn holds(&self, id: ObjId, key: &str, text: &str) -> bool {
        let held = self.get(id).map(|o| o.props.get(key));
        match held {
            Some(Some(Value::Text(held))) => held.as_str() == text,
            Some(None) => text.is_empty() && !self.is_custom_prop(id, key),
            _ => false,
        }
    }
}

/// Is this node a stack: a substack inside its mainstack's tree (SUB-3)?
fn is_stack_node(node: &PartNode) -> bool {
    kind_of_word(&node.kind) == Some((ObjKind::Stack, false))
}

/// The kind of an entry that stands for a shared group on a card (OBJ-33).
pub const PLACED: &str = "placed";

/// An id an object can't have: 0, or one below it that isn't an image's
/// (IMG-25).
fn impossible_id(node: &PartNode) -> Option<i64> {
    let image = node.kind.eq_ignore_ascii_case("image");
    let wrong = node.id == 0 || (node.id < 0 && !image);
    wrong.then_some(node.id).or_else(|| {
        let mut inside = node.children.iter().filter(|c| c.kind != PLACED);
        inside.find_map(impossible_id)
    })
}

fn collect_ids(node: &PartNode, out: &mut Vec<i64>) {
    out.push(node.id);
    for child in node.children.iter().filter(|c| c.kind != PLACED) {
        collect_ids(child, out);
    }
}

/// The types a declared property can have (PRT-3).
pub const PROP_TYPES: &[&str] = &[
    "text", "number", "integer", "boolean", "color", "rect", "point", "array", "data",
];

/// Does `value` suit a declared property's type (PRT-3)? Empty is always
/// allowed, as an unset property.
pub fn check_type(decl: &PropDecl, value: &Value) -> Result<(), XtError> {
    let text = value.text();
    let t = text.trim();
    let numbers = |n: usize| {
        let parts: Vec<&str> = t.split(',').collect();
        parts.len() == n && parts.iter().all(|p| to_number(p.trim()).is_ok())
    };
    let ok = (t.is_empty() && !value.is_array())
        || match decl.ty.as_str() {
            "number" => to_number(t).is_ok(),
            "integer" => to_number(t).is_ok_and(|n| n.fract() == 0.0),
            "boolean" => t.eq_ignore_ascii_case("true") || t.eq_ignore_ascii_case("false"),
            "color" => crate::color::parse(t).is_ok(),
            "rect" => numbers(4),
            "point" => numbers(2),
            "array" => value.is_array(),
            _ => !value.is_array() || decl.ty == "array",
        };
    if ok {
        return Ok(());
    }
    let shown = if value.is_array() {
        "an array".to_string()
    } else {
        format!("\"{text}\"")
    };
    Err(XtError::new(format!(
        "The {} is {}, so it can't be {shown}",
        decl.name,
        match decl.ty.as_str() {
            "integer" => "a whole number",
            "number" => "a number",
            "boolean" => "true or false",
            "color" => "a color",
            "rect" => "a rect (four numbers)",
            "point" => "a point (two numbers)",
            "array" => "an array",
            _ => "text",
        }
    )))
}
