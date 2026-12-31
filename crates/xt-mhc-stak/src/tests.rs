//! Tests for the HyperCard import. Stacks are built here byte by byte by a
//! small writer, ported from HC's test harness (`tests/harnais/origine.c`).
//! A writer and a reader written together could agree on a wrong belief, so
//! the writer must satisfy the format's own checksums, which come from
//! HyperCard and not from us. Real stacks are tried by
//! `real_stacks_open_when_given`, when a folder of them is named.

use crate::format;
use xt_core::{Host, Interpreter, PartNode, Pending, Value, XtError};

// ----- the writer -------------------------------------------------------

#[derive(Default)]
struct W {
    b: Vec<u8>,
    /// Write parts' texts as HyperCard 1.x does (MHC-21).
    v1: bool,
}

impl W {
    fn u8(&mut self, v: u8) {
        self.b.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.b.extend(v.to_be_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.b.extend(v.to_be_bytes());
    }
    fn zeros(&mut self, n: usize) {
        self.b.extend(std::iter::repeat_n(0, n));
    }
    fn cstr(&mut self, s: &[u8]) {
        self.b.extend(s);
        self.b.push(0);
    }
    fn patch32(&mut self, at: usize, v: u32) {
        self.b[at..at + 4].copy_from_slice(&v.to_be_bytes());
    }
    /// Pad to an even length counted from `from`.
    fn even(&mut self, from: usize) {
        if (self.b.len() - from) % 2 == 1 {
            self.u8(0);
        }
    }
    /// A block: header, body, padding to 32 bytes, then its size.
    fn block(&mut self, kind: &[u8; 4], id: u32, body: impl FnOnce(&mut W, usize)) {
        let start = self.b.len();
        self.u32(0);
        self.b.extend(kind);
        self.u32(id);
        self.u32(0);
        body(self, start);
        while !(self.b.len() - start).is_multiple_of(32) {
            self.u8(0);
        }
        let size = (self.b.len() - start) as u32;
        self.patch32(start, size);
    }
}

/// A part, as in HC's `pose_part`.
struct P<'a> {
    id: u16,
    button: bool,
    /// QuickDraw order: top, left, bottom, right.
    rect: [u16; 4],
    flags: u16,
    flags2: u8,
    style: u8,
    font: u16,
    name: &'a [u8],
    script: Option<&'a [u8]>,
}

fn part(w: &mut W, p: &P) {
    let start = w.b.len();
    w.u16(0);
    w.u16(p.id);
    w.u16(if p.button { 0x0100 } else { 0 } | p.flags);
    for side in p.rect {
        w.u16(side);
    }
    w.u8(p.flags2);
    w.u8(p.style);
    w.u16(0); // 0x10 title width or last selected line
    w.u16(0); // 0x12 icon or first selected line
    w.u16(if p.button { 1 } else { 0 }); // 0x14 align: center or left
    w.u16(p.font); // 0x16
    w.u16(12); // 0x18 text size
    w.u8(0x01); // 0x1A bold
    w.u8(0);
    w.u16(16); // 0x1C line height
    w.cstr(p.name);
    if let Some(script) = p.script {
        w.u8(0);
        w.cstr(script);
    }
    w.even(start);
    let size = (w.b.len() - start) as u16;
    w.b[start..start + 2].copy_from_slice(&size.to_be_bytes());
}

/// A part's plain text: id (negative for this layer's part), size, a zero,
/// the text.
fn content(w: &mut W, block: usize, id: i16, text: &[u8]) {
    w.u16(id as u16);
    // MHC-21: in 1.x, the id and the text up to a zero, unaligned.
    if w.v1 {
        w.cstr(text);
        return;
    }
    w.u16(text.len() as u16 + 1);
    w.u8(0);
    w.b.extend(text);
    w.even(block);
}

/// Styled text: the runs' size with its top bit set, the runs, the text.
fn styled(w: &mut W, block: usize, id: i16, text: &[u8], runs: &[(u16, u16)]) {
    // 1.x has no styled text.
    if w.v1 {
        return content(w, block, id, text);
    }
    let runs_size = 2 + 4 * runs.len();
    w.u16(id as u16);
    w.u16((runs_size + text.len()) as u16);
    w.u16(0x8000 | runs_size as u16);
    for (start, style) in runs {
        w.u16(*start);
        w.u16(*style);
    }
    w.b.extend(text);
    w.even(block);
}

/// A card or background block with its parts and texts.
fn layer(
    w: &mut W,
    card: Option<u32>,
    id: u32,
    parts: &[P],
    contents: impl FnOnce(&mut W, usize) -> u16,
    name: &[u8],
    script: &[u8],
) {
    let kind = if card.is_some() { b"CARD" } else { b"BKGD" };
    w.block(kind, id, |w, start| {
        let mut list = W::default();
        for p in parts {
            part(&mut list, p);
        }
        w.u32(0); // 0x10 no picture
        w.u16(0); // 0x14 flags
        w.u16(0);
        let counts_at;
        if let Some(background) = card {
            w.zeros(8); // 0x18
            w.u32(0); // 0x20 its page
            w.u32(background); // 0x24
            counts_at = w.b.len();
            w.u16(parts.len() as u16); // 0x28
            w.u16(50); // 0x2A next part id
            w.u32(list.b.len() as u32); // 0x2C
            w.u16(0); // 0x30 contents count, patched
            w.u32(0); // 0x32
        } else {
            w.u32(2); // 0x18 cards
            w.u32(0);
            w.u32(0);
            counts_at = w.b.len();
            w.u16(parts.len() as u16); // 0x24
            w.u16(50);
            w.u32(list.b.len() as u32); // 0x28
            w.u16(0); // 0x2C contents count, patched
            w.u32(0); // 0x2E
        }
        w.b.extend(&list.b);
        let count = contents(w, start);
        w.b[counts_at + 8..counts_at + 10].copy_from_slice(&count.to_be_bytes());
        w.cstr(name);
        w.cstr(script);
    });
}

/// How a test stack is spoiled.
#[derive(Default, Clone, Copy)]
struct Spoil {
    format: Option<u32>,
    /// Written in HyperCard 1.x's layout (MHC-21), with format 8.
    v1: bool,
    private: bool,
    bad_checksum: bool,
    bad_list: bool,
}

const LIST: u32 = 4803;
const PAGE: u32 = 4804;
/// The card list's order, which is the reverse of the file's, so a reader
/// that kept the file's order would be seen. 3001 is marked and starts its
/// background (bits 4 and 6); 3000 has a name (bit 7).
const ORDER: [(u32, u8); 2] = [(3001, 0x10 | 0x40), (3000, 0x80)];

fn stack_bytes(spoil: Spoil) -> Vec<u8> {
    let mut w = W {
        v1: spoil.v1,
        ..W::default()
    };
    let format = if spoil.v1 { 8 } else { 10 };
    // STAK
    w.block(b"STAK", 0xFFFF_FFFF, |w, _| {
        w.u32(spoil.format.unwrap_or(format)); // 0x10
        w.zeros(0x24 - 0x14);
        w.u32(1); // 0x24 backgrounds
        w.u32(2000);
        w.u32(2); // 0x2C cards
        w.u32(3000);
        w.u32(LIST); // 0x34
        w.zeros(0x4C - 0x38);
        w.u16(if spoil.private { 0x2000 } else { 0 }); // 0x4C
        w.zeros(0x60 - 0x4E);
        // 0x60: made with 1.2.5, compacted and changed by 2.1, last
        // changed with 2.3 (VER-6), as "Files" in HC Stuff has them.
        for version in [0x0125_8000, 0x0210_8000, 0x0210_8000, 0x0230_8000] {
            w.u32(version);
        }
        w.zeros(0x1B8 - 0x70);
        w.u16(342); // 0x1B8 height first
        w.u16(512);
        w.zeros(0x600 - 0x1BC);
        w.cstr(b"on openStack\r  put \"pr\x90t\"\rend openStack");
    });
    // The checksum: the 384 numbers up to 0x600 add up to zero; 0x70 is
    // there for it.
    let sum = (0..0x600)
        .step_by(4)
        .filter(|at| *at != 0x70)
        .map(|at| u32::from_be_bytes(w.b[at..at + 4].try_into().unwrap()))
        .fold(0u32, u32::wrapping_add);
    let fix = 0u32.wrapping_sub(sum) ^ u32::from(spoil.bad_checksum);
    w.patch32(0x70, fix);

    // LIST and its PAGE, with HyperCard's checksums.
    let ref_size = 4 + 4 * 4;
    let page_sum = ORDER
        .iter()
        .fold(0u32, |s, (id, _)| s.wrapping_add(*id).rotate_right(3));
    let list_sum =
        PAGE.rotate_right(3).wrapping_add(ORDER.len() as u32) ^ u32::from(spoil.bad_list);
    w.block(b"LIST", LIST, |w, _| {
        w.u32(1); // 0x10 pages
        w.u32(0);
        w.u32(2); // 0x18 cards
        w.u16(ref_size as u16); // 0x1C
        w.u16(0);
        w.u16(4); // 0x20 hash numbers
        w.u16(0);
        w.u32(list_sum); // 0x24
        w.u32(2); // 0x28 cards again
        w.u32(0);
        w.u32(PAGE); // 0x30
        w.u16(2);
    });
    w.block(b"PAGE", PAGE, |w, _| {
        w.u32(LIST);
        w.u32(page_sum);
        for (id, flags) in ORDER {
            w.u32(id);
            w.u8(flags);
            w.zeros(ref_size - 5);
        }
    });

    // The background: a shared field, a field with each card's text, and
    // two buttons whose flags differ in every bit that matters.
    let bg_parts = [
        P {
            id: 1,
            button: false,
            rect: [10, 20, 30, 120],
            flags: 0x0008, // sharedText
            flags2: 0x40,  // showLines
            style: 7,      // scrolling
            font: 3,
            name: b"Shared",
            script: None,
        },
        P {
            id: 2,
            button: false,
            rect: [40, 20, 60, 120],
            flags: 0x0001 | 0x0004, // lockText; not fixed line height
            flags2: 0,
            style: 1,
            font: 3,
            name: b"Notes",
            script: None,
        },
        P {
            id: 3,
            button: true,
            rect: [300, 400, 320, 480],
            flags: 0,
            flags2: 0x80 | 0x20 | 0x10 | 0x02, // showName, autoHilite, not shared, family 2
            style: 3,                          // roundRect
            font: (-16384i16) as u16,          // a negative id: font 16383
            name: b"Next",
            script: Some(b"on mouseUp\r  go next\rend mouseUp"),
        },
        P {
            id: 4,
            button: true,
            rect: [0, 0, 10, 10],
            flags: 0x0080 | 0x0001, // not visible, not enabled
            flags2: 0x40,           // hilite, no showName
            style: 0,
            font: 3,
            name: b"Hidden",
            script: None,
        },
    ];
    layer(
        &mut w,
        None,
        2000,
        &bg_parts,
        |w, block| {
            content(w, block, -1, b"for all");
            1
        },
        b"Main",
        b"on openCard\r  pass openCard\rend openCard",
    );

    // Card 3000 first in the file: a field of its own with accented text,
    // a button whose script has HyperTalk's MacRoman ≤, styled text, and
    // its own text for the background's field 2.
    let card_parts = [
        P {
            id: 1,
            button: false,
            rect: [100, 10, 140, 200],
            flags: 0,
            flags2: 0,
            style: 0,
            font: 3,
            name: b"Title",
            script: None,
        },
        P {
            id: 2,
            button: true,
            rect: [150, 10, 170, 90],
            flags: 0,
            flags2: 0x80 | 0x20,
            style: 6, // radioButton
            font: 3,
            name: b"Go",
            script: Some(b"on mouseUp\r  if 1 \xB2 2 then put \"\x8El\x8Fve\"\rend mouseUp"),
        },
        P {
            id: 3,
            button: false,
            rect: [180, 10, 220, 200],
            flags: 0,
            flags2: 0,
            style: 0,
            font: 3,
            name: b"Styled",
            script: None,
        },
    ];
    layer(
        &mut w,
        Some(2000),
        3000,
        &card_parts,
        |w, block| {
            content(w, block, -1, b"\x8El\x8Fve");
            content(w, block, 2, b"own notes 3000");
            styled(
                w,
                block,
                -3,
                b"a\r\nbold",
                &[(0, 4), (3, 4), (2, 4), (50, 4)],
            );
            content(w, block, -99, b"no part");
            4
        },
        b"Atelier",
        b"",
    );
    layer(
        &mut w,
        Some(2000),
        3001,
        &[],
        |w, block| {
            content(w, block, 2, b"own notes 3001");
            1
        },
        b"",
        b"on openCard\r  put 1\rend openCard",
    );

    if spoil.v1 {
        // 1.x has no font or style table.
        w.block(b"TAIL", 0xFFFF_FFFF, |_, _| {});
        return to_v1(&w.b);
    }
    // Fonts: 3 is Geneva, 16383 Chicago (a real stack's high id).
    w.block(b"FTBL", 6000, |w, start| {
        w.u32(2);
        w.u32(0);
        w.u16(3);
        w.cstr(b"Geneva");
        w.even(start);
        w.u16(16383);
        w.cstr(b"Chicago");
        w.even(start);
    });
    w.block(b"STBL", 7000, |w, _| {
        w.u32(1);
        w.u32(100);
        w.u32(4); // id
        w.u32(1);
        w.u32(0);
        w.u16(3); // Geneva
        w.u16(0x0100); // bold, in the high byte
        w.u16(12);
        w.zeros(6);
    });
    w.block(b"TAIL", 0xFFFF_FFFF, |_, _| {});
    w.b
}

/// MHC-21: a stack written in the 2.x layout, moved to 1.x's as
/// HyperCardPreview's `StackFormat.md` describes it: the block headers lose
/// their four unused bytes at 0xC; in cards, backgrounds, and pictures
/// everything after moves with them; in the card list the numbers move but
/// the page references stay at 0x30; in a page the two numbers move but the
/// card references stay at 0x18. The stack block keeps its places.
fn to_v1(v2: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < v2.len() {
        let size = u32::from_be_bytes(v2[at..at + 4].try_into().unwrap()) as usize;
        let block = &v2[at..at + size];
        let mut body: Vec<u8> = match &block[4..8] {
            b"STAK" => block.to_vec(),
            b"LIST" => [&block[..0x0C], &block[0x10..0x2C], &[0; 4], &block[0x2C..]].concat(),
            b"PAGE" => [&block[..0x0C], &block[0x10..0x18], &[0; 4], &block[0x18..]].concat(),
            _ => [&block[..0x0C], &block[0x10..]].concat(),
        };
        let len = body.len() as u32;
        body[..4].copy_from_slice(&len.to_be_bytes());
        out.extend(body);
        at += size;
    }
    out
}

// ----- the reader -------------------------------------------------------

fn prop<'a>(node: &'a PartNode, name: &str) -> Option<&'a str> {
    node.props
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.text())
}

fn named<'a>(node: &'a PartNode, name: &str) -> &'a PartNode {
    node.children
        .iter()
        .find(|c| prop(c, "name") == Some(name))
        .unwrap_or_else(|| panic!("no {name}"))
}

#[test]
fn mhc_1_the_built_stack_reads() {
    let bytes = stack_bytes(Spoil::default());
    assert!(crate::is_stak(&bytes));
    let stak = format::read(&bytes).expect("reads");
    // The one note is for the broken style run the stack holds on purpose.
    assert_eq!(stak.notes, ["Some text style runs were damaged"]);
    assert_eq!((stak.width, stak.height), (512, 342));
    assert_eq!(stak.script, "on openStack\n  put \"prêt\"\nend openStack");
    assert_eq!(
        stak.fonts,
        vec![(3, "Geneva".to_string()), (16383, "Chicago".to_string())]
    );
    assert_eq!(stak.styles[0].font.as_deref(), Some("Geneva"));
    assert_eq!(stak.styles[0].style, Some(1));
}

#[test]
fn mhc_5_cards_are_in_the_lists_order_and_keep_their_marks() {
    let stak = format::read(&stack_bytes(Spoil::default())).expect("reads");
    assert!(stak.order_read);
    let ids: Vec<i32> = stak.cards.iter().map(|c| c.id).collect();
    assert_eq!(ids, [3001, 3000]);
    assert!(stak.cards[0].marked);
    assert!(!stak.cards[1].marked);

    // A card list whose checksum is wrong: the file's order, and a note.
    let stak = format::read(&stack_bytes(Spoil {
        bad_list: true,
        ..Spoil::default()
    }))
    .expect("reads");
    assert!(!stak.order_read);
    let ids: Vec<i32> = stak.cards.iter().map(|c| c.id).collect();
    assert_eq!(ids, [3000, 3001]);
    assert!(stak.notes[0].contains("card list"));
}

#[test]
fn mhc_4_the_header_is_checked() {
    let stak = format::read(&stack_bytes(Spoil {
        bad_checksum: true,
        ..Spoil::default()
    }))
    .expect("still reads");
    assert!(stak.notes[0].contains("checksum"));

    let err = crate::read(&stack_bytes(Spoil {
        private: true,
        ..Spoil::default()
    }))
    .unwrap_err();
    assert!(err.message.contains("private access"), "{}", err.message);
}

// MHC-23: a HyperCard stack opens in light mode, as HyperCard had no dark one.
#[test]
fn mhc_23_a_hypercard_stack_opens_light() {
    let tree = crate::read(&stack_bytes(Spoil::default())).expect("reads");
    assert_eq!(prop(&tree, "stackappearance"), Some("light"));
}

// MHC-21: a HyperCard 1.x stack opens: its cards in the list's order with
// their marks, its parts, and their texts.
#[test]
fn mhc_21_a_hypercard_1_stack_opens() {
    let stak = format::read(&stack_bytes(Spoil {
        v1: true,
        ..Spoil::default()
    }))
    .expect("reads");
    assert_eq!(stak.format, 8);
    assert!(stak.order_read, "{:?}", stak.notes);
    let ids: Vec<i32> = stak.cards.iter().map(|c| c.id).collect();
    assert_eq!(ids, [3001, 3000]);
    assert!(stak.cards[0].marked);
    assert_eq!(stak.cards[1].name, "Atelier");
    assert_eq!(stak.cards[1].parts.len(), 3);
    let texts: Vec<&str> = stak.cards[1]
        .contents
        .iter()
        .map(|c| c.text.as_str())
        .collect();
    assert_eq!(
        texts,
        ["\u{e9}l\u{e8}ve", "own notes 3000", "a\nbold", "no part"]
    );
    assert_eq!(stak.backgrounds[0].parts.len(), 4);
    assert_eq!(stak.backgrounds[0].contents[0].text, "for all");
    assert_eq!(
        stak.script,
        "on openStack\n  put \"pr\u{ea}t\"\nend openStack"
    );
    // Some 1.x stacks leave the card list's checksums and second count at
    // zero: the order is still read from it.
    let mut bytes = stack_bytes(Spoil {
        v1: true,
        ..Spoil::default()
    });
    let mut at = 0;
    while at < bytes.len() {
        let size = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        match &bytes[at + 4..at + 8] {
            b"LIST" => bytes[at + 0x20..at + 0x28].fill(0),
            b"PAGE" => bytes[at + 0x10..at + 0x14].fill(0),
            _ => {}
        }
        at += size;
    }
    let stak = format::read(&bytes).expect("reads");
    assert!(stak.order_read, "{:?}", stak.notes);
    assert_eq!(stak.cards[0].id, 3001);
    // A private 1.x stack is still refused.
    let err = crate::read(&stack_bytes(Spoil {
        v1: true,
        private: true,
        ..Spoil::default()
    }))
    .unwrap_err();
    assert!(err.message.contains("private access"), "{}", err.message);
}

#[test]
fn mhc_6_flags_are_read_for_each_kind_with_the_inverted_ones_turned_round() {
    let stak = format::read(&stack_bytes(Spoil::default())).expect("reads");
    let bg = &stak.backgrounds[0];
    let [shared, notes, next, hidden] = &bg.parts[..] else {
        panic!("four parts")
    };
    assert!(shared.shared_text && shared.show_lines && shared.fixed_line_height);
    assert!(notes.lock_text && !notes.fixed_line_height && notes.enabled);
    assert!(next.show_name && next.auto_hilite && !next.shared_hilite && !next.hilite);
    assert_eq!(next.family, 2);
    assert_eq!(next.text_font.as_deref(), Some("Chicago"));
    assert!(!hidden.visible && !hidden.enabled && hidden.hilite && !hidden.show_name);
    assert!(hidden.shared_hilite);
    assert_eq!(next.style, "roundRect");
    assert_eq!(shared.style, "scrolling");
}

#[test]
fn mhc_8_text_and_style_runs() {
    let stak = format::read(&stack_bytes(Spoil::default())).expect("reads");
    let card = stak.cards.iter().find(|c| c.id == 3000).unwrap();
    assert_eq!(card.contents[0].text, "élève");
    assert!(card.contents[1].of_background);
    // "a\r\nbold": the run at byte 3 is at character 2; the one at byte 2,
    // between the return and the line feed, is left out and noted.
    assert_eq!(card.contents[2].text, "a\nbold");
    assert_eq!(card.contents[2].runs, vec![(0, 4), (2, 4)]);
    assert!(stak.notes.iter().any(|n| n.contains("style runs")));
}

#[test]
fn mhc_2_damaged_files_are_refused_never_half_read() {
    let bytes = stack_bytes(Spoil::default());
    // Every shortened copy, and every byte spoiled in turn: an error or a
    // stack, never a crash.
    for n in 0..bytes.len() {
        let _ = crate::read(&bytes[..n]);
    }
    for at in 0..bytes.len() {
        let mut spoiled = bytes.clone();
        spoiled[at] ^= 0xFF;
        let _ = crate::read(&spoiled);
    }
    let err = crate::read(&bytes[..bytes.len() - 10]).unwrap_err();
    assert!(err.message.contains("damaged"), "{}", err.message);
}

#[test]
fn mhc_2_a_damaged_block_size_is_repaired_only_when_the_chain_holds() {
    let mut bytes = stack_bytes(Spoil::default());
    // The top byte of a block's size, as HC measured on a real stack.
    let list = (u32::from_be_bytes(bytes[0..4].try_into().unwrap())) as usize;
    bytes[list] = 0x40;
    let stak = format::read(&bytes).expect("repaired");
    assert!(stak.notes.iter().any(|n| n.contains("repaired")));
    // The same with a byte missing at the end: the chain doesn't hold.
    bytes.pop();
    assert!(format::read(&bytes).is_err());
}

// ----- the stack tree ---------------------------------------------------

#[test]
fn mhc_10_the_tree_has_backgrounds_cards_and_their_parts() {
    let tree = crate::read(&stack_bytes(Spoil::default())).expect("reads");
    assert!(tree.imported);
    assert_eq!(prop(&tree, "hcaddressing"), Some("true"));
    // VER-6: HyperCard's five items, the last (when it was changed) empty.
    assert_eq!(
        prop(&tree, "version"),
        Some("01258000,02108000,02108000,02308000,")
    );
    assert_eq!(prop(&tree, "rect"), Some("0,0,512,342"));
    let kinds: Vec<(&str, i64)> = tree
        .children
        .iter()
        .map(|c| (c.kind.as_str(), c.id))
        .collect();
    assert_eq!(
        kinds,
        [("background", 2000), ("card", 3001), ("card", 3000)]
    );
    let bg = &tree.children[0];
    assert_eq!(prop(bg, "name"), Some("Main"));
    let shared = named(bg, "Shared");
    assert_eq!(prop(shared, "text"), Some("for all"));
    assert_eq!(prop(shared, "sharedtext"), Some("true"));
    assert_eq!(prop(shared, "rect"), Some("20,10,120,30"));
    assert_eq!(prop(named(bg, "Notes"), "text"), None);
    let next = named(bg, "Next");
    assert_eq!(prop(next, "style"), Some("roundRect"));
    assert_eq!(prop(next, "sharedhilite"), Some("false"));
    assert_eq!(prop(next, "family"), Some("2"));
    assert_eq!(prop(next, "textfont"), Some("Chicago"));
    assert_eq!(prop(next, "textstyle"), Some("bold"));
    assert_eq!(next.script, "on mouseUp\n  go next\nend mouseUp");
    let hidden = named(bg, "Hidden");
    for (k, v) in [
        ("visible", "false"),
        ("enabled", "false"),
        ("showname", "false"),
    ] {
        assert_eq!(prop(hidden, k), Some(v), "{k}");
    }

    let first = &tree.children[1];
    assert_eq!(prop(first, "marked"), Some("true"));
    assert_eq!(first.background, Some(2000));
    let notes_id = named(bg, "Notes").id;
    assert_eq!(
        first.own,
        vec![(notes_id, "text".to_string(), Value::from("own notes 3001"))]
    );
    let atelier = &tree.children[2];
    assert_eq!(prop(atelier, "name"), Some("Atelier"));
    assert_eq!(prop(named(atelier, "Title"), "text"), Some("élève"));
    assert!(named(atelier, "Go").script.contains("1 ≤ 2"));
}

#[test]
fn mhc_11_parts_get_ids_unique_in_the_stack_and_losses_are_noted() {
    let tree = crate::read(&stack_bytes(Spoil::default())).expect("reads");
    let mut ids = std::collections::HashSet::new();
    for layer in &tree.children {
        assert!(ids.insert(layer.id));
        for part in &layer.children {
            assert!(ids.insert(part.id), "{} twice", part.id);
        }
    }
    // Each keeps its HyperCard id (OBJ-43), which repeats across layers.
    let bg = &tree.children[0];
    assert_eq!(prop(named(bg, "Shared"), "hcid"), Some("1"));
    assert_eq!(prop(named(&tree.children[2], "Title"), "hcid"), Some("1"));
    let said = |what: &str| tree.notes.iter().any(|n| n.contains(what));
    assert!(!said("new ids"));
    assert!(said("Text styles"));
    assert!(said("no button or field"));
    assert!(said("same highlight"));
}

// ----- in the engine ----------------------------------------------------

/// A host that has one file, the stack, and keeps what scripts put.
struct OneFile {
    tree: PartNode,
    out: Vec<String>,
}

impl Host for OneFile {
    fn message(&mut self, text: &str) {
        self.out.push(text.to_string());
    }
    fn open_stack(&mut self, _path: &str) -> Pending<Result<PartNode, XtError>> {
        Pending::Ready(Ok(self.tree.clone()))
    }
}

#[test]
fn mhc_13_the_stack_opens_and_its_scripts_run() {
    let tree = crate::read(&stack_bytes(Spoil::default())).expect("reads");
    let mut host = OneFile {
        tree,
        out: Vec::new(),
    };
    let mut interp = Interpreter::new();
    let script = r#"
open stack "Atelier.stak"
put the number of cards
put the name of this stack
put the marked of card 1
put field "Notes"
go card "Atelier"
put field 1
put card field 1
put the textFont of bg button "Next"
send "mouseUp" to card button "Go"
put the short name of card field id 1 && the short name of field id 1 && the id of card button "Go"
"#;
    interp.run_source(script, &mut host).expect("runs");
    // The stack's openStack and card 3001's openCard, then the puts.
    // Without a name in the file, the stack takes the file's (SFM-8). As
    // in HyperCard, `field 1` is a background field (OBJ-30).
    assert_eq!(
        host.out,
        vec![
            "prêt",
            "1",
            "2",
            "stack \"Atelier\"",
            "true",
            "own notes 3001",
            "for all",
            "élève",
            "Chicago",
            "élève",
            "Title Shared 2"
        ],
        "{:?}",
        host.out
    );
}

/// The test stack with pictures (MHC-14): a white background picture with
/// a black bar, and a small black square on card 3000, hidden (its
/// showPict false), each in a BMAP block put before the TAIL.
fn stack_with_pictures() -> Vec<u8> {
    use crate::woba::tests::block;
    let mut b = stack_bytes(Spoil::default());
    let mut at = 0;
    let mut tail = 0;
    while at + 16 <= b.len() {
        let size = u32::from_be_bytes(b[at..at + 4].try_into().unwrap()) as usize;
        let id = u32::from_be_bytes(b[at + 8..at + 12].try_into().unwrap());
        match (&b[at + 4..at + 8], id) {
            (b"BKGD", 2000) => b[at + 0x10..at + 0x14].copy_from_slice(&8000u32.to_be_bytes()),
            (b"CARD", 3000) => {
                b[at + 0x10..at + 0x14].copy_from_slice(&8001u32.to_be_bytes());
                b[at + 0x14] |= 0x20; // flag 0x2000: the picture is hidden
            }
            (b"TAIL", _) => tail = at,
            _ => {}
        }
        at += size;
    }
    let mut bmaps = Vec::new();
    for (id, body) in [
        (
            8000u32,
            block(512, 342, ([0, 0, 342, 512], &[]), ([10, 10, 20, 40], &[])),
        ),
        (
            8001,
            block(512, 342, ([0, 0, 0, 0], &[]), ([100, 100, 110, 110], &[])),
        ),
    ] {
        let size = 16 + body.len() - 0x10;
        bmaps.extend((size as u32).to_be_bytes());
        bmaps.extend(b"BMAP");
        bmaps.extend(id.to_be_bytes());
        bmaps.extend([0; 4]);
        bmaps.extend(&body[0x10..]);
    }
    b.splice(tail..tail, bmaps);
    b
}

#[test]
fn mhc_14_card_and_background_pictures_become_images() {
    let tree = crate::read(&stack_with_pictures()).expect("reads");
    assert!(
        !tree.notes.iter().any(|n| n.contains("picture")),
        "{:?}",
        tree.notes
    );
    let background = tree
        .children
        .iter()
        .find(|c| c.kind == "background")
        .unwrap();
    let picture = &background.children[0];
    assert_eq!(picture.kind, "image", "at the bottom of its background");
    assert_eq!(prop(picture, "hcpicture"), Some("true"));
    assert_eq!(prop(picture, "rect"), Some("0,0,512,342"));
    let png = picture.props.iter().find(|(k, _)| k == "text").unwrap();
    assert!(png.1.bytes().starts_with(b"\x89PNG"));
    let card = named(&tree, "Atelier");
    assert_eq!(prop(card, "showpict"), Some("false"));
    assert_eq!(card.children[0].kind, "image", "under the card's parts");
    assert_eq!(prop(&card.children[0], "visible"), Some("false"));

    // MHC-15: in the engine they aren't parts, and showPict shows them.
    let picture = card.children[0].id;
    let mut host = OneFile {
        tree,
        out: Vec::new(),
    };
    let script = r#"
lock messages
open stack "x"
go card "Atelier"
put the number of images && the number of card parts && the number of bg fields
show card picture
put the visible of image id PICTURE && the showPict of this card
"#;
    // Above every number an icon can have (HCI-2).
    assert!(picture > 32767);
    Interpreter::new()
        .run_source(&script.replace("PICTURE", &picture.to_string()), &mut host)
        .expect("runs");
    assert_eq!(host.out, ["0 3 2", "true true"]);
}

#[test]
fn mhc_14_a_damaged_picture_is_noted() {
    let mut b = stack_with_pictures();
    // Break the card picture's sizes: its data now ends past its block.
    let at = b
        .windows(8)
        .position(|w| w[..4] == *b"BMAP" && w[4..] == 8001u32.to_be_bytes());
    let at = at.unwrap() - 4;
    b[at + 0x3C..at + 0x40].copy_from_slice(&1000u32.to_be_bytes());
    let tree = crate::read(&b).expect("reads");
    assert!(
        tree.notes
            .iter()
            .any(|n| n.starts_with("The picture of card or background id 3000 wasn't kept")),
        "{:?}",
        tree.notes
    );
}

/// Real stacks, when `XT_MHC_STACKS` names a folder of them: each must
/// open with nothing refused. They stay outside the repository, since
/// most are Apple's or other people's.
#[test]
fn real_stacks_open_when_given() {
    let Ok(dir) = std::env::var("XT_MHC_STACKS") else {
        return;
    };
    let mut count = 0;
    let mut older = 0;
    let mut pictures = 0;
    let mut failures: Vec<String> = Vec::new();
    let mut total_scripts = 0;
    for path in walk(std::path::Path::new(&dir)) {
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        // Wrapped stacks too (MAF-8): MacBinary, BinHex, AppleSingle.
        let bytes = match xt_macfile::unwrap(&bytes) {
            Some(w) => match w.files.into_iter().find(|f| crate::is_stak(&f.data)) {
                Some(f) => f.data,
                None => continue,
            },
            None => bytes,
        };
        if !crate::is_stak(&bytes) {
            continue;
        }
        // HyperCard 1.x stacks open too (MHC-21); they are counted apart.
        if bytes.get(0x10..0x14).is_some_and(|f| f < &[0, 0, 0, 9][..]) {
            older += 1;
        }
        let tree =
            crate::read(&bytes).unwrap_or_else(|e| panic!("{}: {}", path.display(), e.message));
        fn images(node: &PartNode) -> usize {
            usize::from(node.kind == "image") + node.children.iter().map(images).sum::<usize>()
        }
        pictures += images(&tree);
        let mut host = OneFile {
            tree: tree.clone(),
            out: Vec::new(),
        };
        let mut interp = Interpreter::new();
        // Opening runs no script here: open messages are only sent to the
        // stack being opened, so check it opens and count its cards.
        interp
            .run_source(
                "lock messages\nopen stack \"x\"\nput the number of cards",
                &mut host,
            )
            .unwrap_or_else(|e| panic!("{}: {}", path.display(), e.message));
        let cards = tree.children.iter().filter(|c| c.kind == "card").count();
        assert_eq!(
            host.out.last(),
            Some(&cards.to_string()),
            "{}",
            path.display()
        );
        eprintln!("{}: {cards} cards; notes {:?}", path.display(), tree.notes);
        // The scripts that don't compile, by their first error (MHC-27).
        fn scripts(node: &PartNode, failed: &mut Vec<String>, total: &mut usize) {
            if !node.script.trim().is_empty() {
                *total += 1;
                // As the engine compiles them: an imported HyperCard stack
                // has HyperCard's addressing (HCW-1).
                if let Err(e) = xt_core::parse_script_hc(&node.script, &[], true) {
                    if std::env::var("XT_SHOW_LINES").is_ok() {
                        let line = e
                            .line
                            .and_then(|l| node.script.lines().nth(l))
                            .unwrap_or("");
                        eprintln!("      {}: {:?}", e.message, line.trim());
                    }
                    failed.push(e.message);
                }
            }
            for child in &node.children {
                scripts(child, failed, total);
            }
        }
        let mut stack_total = 0;
        let before = failures.len();
        scripts(&tree, &mut failures, &mut stack_total);
        total_scripts += stack_total;
        if failures.len() > before {
            eprintln!(
                "   {} of {stack_total} scripts don't compile",
                failures.len() - before
            );
        }
        count += 1;
    }
    eprintln!("{count} stacks opened, {older} of them HyperCard 1.x; {pictures} pictures");
    // The commonest first errors, with the words in quotes kept, so the
    // forms to build next stand out.
    let mut tally = std::collections::BTreeMap::new();
    for message in &failures {
        *tally.entry(message.clone()).or_insert(0) += 1;
    }
    let mut tally: Vec<_> = tally.into_iter().collect();
    tally.sort_by_key(|t| std::cmp::Reverse(t.1));
    eprintln!(
        "{} of {total_scripts} scripts don't compile; the commonest first errors:",
        failures.len()
    );
    for (message, n) in tally.iter().take(40) {
        eprintln!("   {n:4}  {message}");
    }
    assert!(count > 0, "no HyperCard stacks in {dir}");
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(walk(&path));
        } else {
            found.push(path);
        }
    }
    found
}

#[test]
fn maf_8_a_stack_in_macbinary_reads_from_its_data_fork() {
    // MAF-8: the wrapper gives back the data fork the stack is read from.
    let file = xt_macfile::MacFile {
        name: b"Addresses".to_vec(),
        file_type: *b"STAK",
        creator: *b"WILD",
        data: stack_bytes(Spoil::default()),
        rsrc: Vec::new(),
    };
    let wrapped = xt_macfile::to_macbinary(&file);
    let out = xt_macfile::unwrap(&wrapped).expect("MacBinary");
    assert_eq!(out.files[0].data, file.data);
    let tree = crate::read(&out.files[0].data).expect("reads");
    assert_eq!(tree.children.iter().filter(|c| c.kind == "card").count(), 2);
}

#[test]
fn mhc_16_a_stacks_icons_and_sounds_open_with_it() {
    // MHC-16: the resource fork's ICON 9831 becomes image id 9831 in the
    // "Icons" substack, where a button's icon 9831 is looked for (ICN-1).
    // MHC-18 too: snd 3000 (a card's number) becomes audioClip "Boing".
    let sound = crate::sound::tests::format1(&crate::sound::tests::standard(&[0x80; 8]));
    let rsrc = xt_macfile::resource::write(&[
        xt_macfile::resource::Resource {
            kind: *b"ICON",
            id: 9831,
            name: b"Arrow".to_vec(),
            data: crate::resources::tests::icon_data(),
        },
        xt_macfile::resource::Resource {
            kind: *b"snd ",
            id: 3000,
            name: b"Boing".to_vec(),
            data: sound,
        },
    ]);
    let file = xt_macfile::MacFile {
        name: b"Addresses".to_vec(),
        file_type: *b"STAK",
        creator: *b"WILD",
        data: stack_with_pictures(),
        rsrc,
    };
    let out = xt_macfile::unwrap(&xt_macfile::to_macbinary(&file)).expect("MacBinary");
    let list = xt_macfile::resource::read(&out.files[0].rsrc).expect("resources");
    let tree = crate::read_with_resources(&out.files[0].data, &list).expect("reads");
    // The pictures' ids start above the icons', so none takes 9831.
    let picture = &tree
        .children
        .iter()
        .find(|c| c.kind == "background")
        .unwrap()
        .children[0];
    assert!(picture.id > 9831);
    // HCI-2: with the icon pack, a built-in icon a script names comes too.
    let mut with_icons = tree.clone();
    with_icons.script.push_str("\n-- the icon 1011\n");
    let mut engine = Interpreter::new();
    engine
        .add_pictures(include_str!("../../../web/pictures/hypercard.tsv"))
        .expect("the pack");
    let mut home = OneFile {
        tree: with_icons,
        out: Vec::new(),
    };
    let script = "lock messages\nopen stack \"x\"\nput the short name of image id 1011 of stack \"Resources\" && the number of images of card 1 of stack \"Resources\"\nput there is an image id 9831 of stack \"Icons\"";
    engine.run_source(script, &mut home).expect("runs");
    assert_eq!(home.out, ["Home 1", "true"]);
    let mut host = OneFile {
        tree,
        out: Vec::new(),
    };
    let script = r#"
lock messages
open stack "x"
put the short name of image id 9831 of card 1 of stack "Icons"
put the number of images of card 1 of stack "Icons" && the mainStack of stack "Icons"
set the icon of bg button "Next" to 9831
put the icon of bg button "Next"
put the number of audioClips && the short name of audioClip 1
play "Boing"
"#;
    Interpreter::new()
        .run_source(script, &mut host)
        .expect("runs");
    assert_eq!(host.out, ["Arrow", "1 x", "9831", "1 Boing"]);
}

// MHC-22: AddColor's colors come in as parts drawn with the darkening ink:
// a button's color just beneath it (and as an opaque one's backColor), a
// rectangle above the card's painting, and colors for a card the stack no
// longer has in one note.
#[test]
fn mhc_22_addcolor_colors_become_parts() {
    use xt_macfile::resource::Resource;
    let bytes = stack_bytes(Spoil::default());
    let mut data = vec![0x01, 0, 2, 0, 0, 0xFF, 0xFF, 0, 0, 0, 0]; // button 2, red
    data.extend([
        0x03, 0, 10, 0, 20, 0, 30, 0, 40, 0, 3, 0, 0, 0, 0, 0xFF, 0xFF,
    ]); // blue rectangle, bevel 3
    let rsrc = [
        Resource {
            kind: *b"HCcd",
            id: 3000,
            name: Vec::new(),
            data,
        },
        Resource {
            kind: *b"HCcd",
            id: 9999,
            name: Vec::new(),
            data: vec![0x03; 17],
        },
    ];
    let tree = crate::read_with_resources(&bytes, &rsrc).expect("reads");
    let card = tree
        .children
        .iter()
        .find(|c| c.kind == "card" && c.id == 3000)
        .unwrap();
    let kinds: Vec<(&str, Option<&str>)> = card
        .children
        .iter()
        .map(|c| (c.kind.as_str(), prop(c, "name")))
        .collect();
    assert_eq!(
        kinds,
        [
            ("graphic", Some("AddColor")),
            ("field", Some("Title")),
            ("graphic", Some("AddColor")),
            ("button", Some("Go")),
            ("field", Some("Styled")),
        ]
    );
    let rect = &card.children[0];
    assert_eq!(prop(rect, "rect"), Some("20,10,40,30"));
    assert_eq!(prop(rect, "backcolor"), Some("0,0,255"));
    assert_eq!(prop(rect, "ink"), Some("blendMultiply"));
    assert_eq!(prop(rect, "borderwidth"), Some("3"));
    let under = &card.children[2];
    assert_eq!(prop(under, "rect"), Some("10,150,90,170"));
    assert_eq!(prop(&card.children[3], "backcolor"), Some("255,0,0"));
    assert!(
        tree.notes
            .iter()
            .any(|n| n.contains("1 of AddColor's resources")),
        "{:?}",
        tree.notes
    );
}

// ----- HyperCard IIGS (MHC-26) -----------------------------------------

/// A little-endian writer for IIGS stacks.
#[derive(Default)]
struct Le(Vec<u8>);

impl Le {
    fn u16(&mut self, v: u16) {
        self.0.extend(v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.0.extend(v.to_le_bytes());
    }
    fn at(&mut self, at: usize, v: &[u8]) {
        self.0[at..at + v.len()].copy_from_slice(v);
    }
    /// A block with a 12-byte header, padded to 32 bytes.
    fn block(&mut self, kind: &[u8; 4], id: u32, body: impl FnOnce(&mut Le, usize)) {
        let start = self.0.len();
        self.u32(0);
        self.0.extend(kind);
        self.u32(id);
        body(self, start);
        while !(self.0.len() - start).is_multiple_of(32) {
            self.0.push(0);
        }
        let size = (self.0.len() - start) as u32;
        self.at(start, &size.to_le_bytes());
    }
}

/// One IIGS part: its size, id, kind and flags, rect, style, more flags,
/// then the text settings, and its name and script from 0x2A.
fn iigs_part(
    id: u16,
    kind: u16,
    rect: [i16; 4],
    style: u8,
    flags: u8,
    name: &[u8],
    script: &[u8],
) -> Vec<u8> {
    let mut p = Le::default();
    p.u16(0);
    p.u16(id);
    p.u16(kind);
    for n in rect {
        p.u16(n as u16);
    }
    p.0.extend([style, flags]);
    p.0.resize(0x18, 0);
    p.u16(1); // align: centered
    p.u16(0); // font
    p.u16(12); // size
    p.u16(1); // style: bold
    p.u16(16); // line height
    p.0.resize(0x2A, 0);
    p.0.extend(name);
    p.0.push(0);
    if !script.is_empty() {
        p.0.push(0);
        p.u32(4);
        p.0.extend(script);
        p.0.push(0);
    }
    if p.0.len() % 2 == 1 {
        p.0.push(0);
    }
    let len = p.0.len() as u16;
    p.at(0, &len.to_le_bytes());
    p.0
}

/// A IIGS card or background body after its header: picture, flags, the
/// card's page and background, the counts and sizes, the parts and texts,
/// a color set if asked, the name, and the script.
fn iigs_layer(
    w: &mut Le,
    flags: u16,
    background: u32,
    parts: &[Vec<u8>],
    texts: &[(i16, &[u8])],
    name: &[u8],
    script: &[u8],
) {
    let start = w.0.len() - 12;
    w.u32(0); // 0xC: no picture
    w.u16(flags);
    w.0.resize(start + 0x20, 0);
    w.u32(background);
    let list: Vec<u8> = parts.concat();
    let mut text = Vec::new();
    for (id, t) in texts {
        text.extend(id.to_le_bytes());
        text.extend(*t);
        text.push(0);
    }
    w.u16(parts.len() as u16);
    w.u16(0); // 0x26: the next part id
    w.u32(list.len() as u32);
    w.u16(texts.len() as u16);
    w.u32(text.len() as u32);
    w.0.extend(list);
    w.0.extend(text);
    if flags & 0x0400 != 0 {
        // MHC-28: 16 colors, all red (0x0F00).
        for _ in 0..16 {
            w.u16(0x0F00);
        }
    }
    w.0.extend(name);
    w.0.push(0);
    if !script.is_empty() {
        w.u32(4);
        w.0.extend(script);
        w.0.push(0);
    }
}

/// A small IIGS stack: one background with a button and a field, and two
/// cards in the list's order (card 3 first, then card 2).
fn iigs_bytes() -> Vec<u8> {
    let mut w = Le::default();
    w.block(b"STAK", 0xFFFF_FFFF, |w, start| {
        w.0.resize(start + 0x10, 0);
        w.u32(5); // 0x10: the format
        w.0.resize(start + 0x24, 0);
        w.u32(1); // backgrounds
        w.u32(10);
        w.u32(2); // cards
        w.0.resize(start + 0x600, 0);
        w.u32(4);
        w.0.extend(b"on openStack\rput 1\rend openStack");
        w.0.push(0);
        // The checksum over the first 0x600 bytes, little-endian, in an
        // unused word.
        let sum = (0..0x600).step_by(4).fold(0u32, |s, at| {
            s.wrapping_add(u32::from_le_bytes(w.0[at..at + 4].try_into().unwrap()))
        });
        w.at(0x70, &0u32.wrapping_sub(sum).to_le_bytes());
    });
    w.block(b"LIST", 20, |w, start| {
        w.u32(1); // 0xC: pages
        w.0.resize(start + 0x14, 0);
        w.u32(2); // cards
        w.u16(5); // a card reference's size
        w.0.resize(start + 0x28, 0);
        w.u32(21);
        w.u16(2);
    });
    w.block(b"PAGE", 21, |w, start| {
        w.0.resize(start + 0x18, 0);
        // The Mac's flags in mirror order: named 0x01, first of its
        // background 0x02, marked 0x08.
        w.u32(3);
        w.0.push(0x01 | 0x02 | 0x08);
        w.u32(2);
        w.0.push(0x01);
    });
    w.block(b"BKGD", 10, |w, _| {
        let button = iigs_part(
            1,
            0x0001,
            [10, 20, 30, 80],
            3,
            0x80 | 0x20,
            b"Next",
            b"on mouseUp\rgo next\rend mouseUp",
        );
        let field = iigs_part(2, 0x0002, [40, 20, 150, 300], 7, 0x08 | 0x40, b"Notes", b"");
        iigs_layer(
            w,
            0,
            0,
            &[button, field],
            &[],
            b"Main",
            b"on openBackground\rend openBackground",
        );
    });
    w.block(b"CARD", 2, |w, _| {
        iigs_layer(
            w,
            0,
            10,
            &[],
            &[(2, b"second\rcard"), (1, &[0x80])],
            b"Two",
            b"",
        );
    });
    w.block(b"CARD", 3, |w, _| {
        let own = iigs_part(3, 0x8001, [60, 400, 80, 500], 5, 0, b"Check", b"");
        iigs_layer(
            w,
            0x0400,
            10,
            &[own],
            &[(2, b"first"), (1, &[0x81]), (-3, &[0x81])],
            b"One",
            b"on openCard\rend openCard",
        );
    });
    // MHC-28: a picture no layer names yet, 8 by 2.
    w.block(b"BMAP", 7, |w, _| {
        w.0.extend(iigs_bmap(&[0, 0x1B, 0xE4, 16], 8, 2));
    });
    w.block(b"TAIL", 0xFFFF_FFFF, |_, _| {});
    w.0
}

/// A IIGS BMAP block's body after its 12-byte header (MHC-28): the
/// picture format, the card's, mask's, and image's rects (all the card),
/// no mask data (so all of it is covered), and the image's packed rows.
fn iigs_bmap(rows: &[u8], width: u16, height: u16) -> Vec<u8> {
    let mut w = Le::default();
    w.0.resize(4, 0); // 0xC
    w.u16(4); // 0x10: the format
    w.0.extend([0, 2]); // 0x13: 2
    for _ in 0..3 {
        for n in [0, 0, height, width] {
            w.u16(n);
        }
    }
    w.0.resize(0x34 - 12, 0);
    w.u32(0); // the mask's packed size
    w.u32(rows.len() as u32);
    w.0.extend(rows);
    w.0
}

/// MHC-28: a whole BMAP block, its 12-byte header first.
fn iigs_bmap_block(rows: &[u8], width: u16, height: u16) -> Vec<u8> {
    let mut block = vec![0u8; 12];
    block.extend(iigs_bmap(rows, width, height));
    block
}

/// The colors of a picture's first row, as RGB.
fn first_row(p: &xt_core::Pixels) -> Vec<[u8; 3]> {
    (0..p.width)
        .map(|x| [p.rgba[x * 4], p.rgba[x * 4 + 1], p.rgba[x * 4 + 2]])
        .collect()
}

#[test]
fn mhc_28_iigs_pixels_are_640_mode() {
    // Values 0, 1, 2, 3, 3, 2, 1, 0 in two bytes: in 640 mode each
    // column of four uses its own quarter of the palette (8, 12, 0, 4).
    let block = iigs_bmap_block(&[0, 0x1B, 0xE4, 16], 8, 2);
    let pic = crate::iigs_paint::decode(&block, &crate::iigs_paint::STANDARD_640)
        .unwrap_or_else(|e| panic!("{e}"));
    let (k, r, g, b, y, w) = (
        [0, 0, 0],
        [255, 0, 0],
        [0, 255, 0],
        [0, 0, 255],
        [255, 255, 0],
        [255; 3],
    );
    // Column 0 value 0 is color 8 (black); 1 value 1 is 13 (blue); 2
    // value 2 is 2 (green); 3 value 3 is 7 (white); then 4 value 3 is 11
    // (white), 5 value 2 is 14 (yellow), 6 value 1 is 1 (red), 7 value
    // 0 is 4 (black).
    assert_eq!(first_row(&pic.pixels), vec![k, b, g, w, w, y, r, k]);
    // Row 2 is row 1 again (command 16), and every pixel is opaque.
    assert_eq!(pic.pixels.rgba[..32], pic.pixels.rgba[32..]);
    assert!(pic.pixels.rgba.chunks(4).all(|p| p[3] == 255));
    assert!(!pic.partial_mask);
}

#[test]
fn mhc_28_iigs_rows_unpack() {
    // 32 pixels a row (8 bytes). Row 1, packed (3): one zero and one
    // byte as it is (0x09), four of one byte (0xC1), two zeros (0x02).
    // Row 2, packed and combined with the row before (4): eight zeros
    // (0x81), so the same. Rows 3 and 4: a word across the row (1),
    // repeated (34 = once more), each time with its own word. A mode
    // (18) makes no row.
    let rows = [
        3, 0x09, 0xAB, 0xC1, 0x55, 0x02, 4, 0x81, 18, 34, 1, 0xE4, 0x1B, 0xE4, 0x1B,
    ];
    let block = iigs_bmap_block(&rows, 32, 4);
    let pic = crate::iigs_paint::decode(&block, &crate::iigs_paint::STANDARD_640)
        .unwrap_or_else(|e| panic!("{e}"));
    let value = |x: usize, y: usize| {
        let at = (y * 32 + x) * 4;
        let rgb = [
            pic.pixels.rgba[at],
            pic.pixels.rgba[at + 1],
            pic.pixels.rgba[at + 2],
        ];
        // Back to the value, from the column's quarter of the palette.
        let quarter = ((x + 2) % 4) * 4;
        (0..4)
            .find(|v| {
                let w = crate::iigs_paint::STANDARD_640[quarter + v];
                rgb == [
                    (w >> 8 & 15) as u8 * 17,
                    (w >> 4 & 15) as u8 * 17,
                    (w & 15) as u8 * 17,
                ]
            })
            .unwrap()
    };
    // The second byte, 0xAB, is the values 2, 2, 2, 3 at x 4 to 7; the
    // third, 0x55, is 1, 1, 1, 1.
    for y in 0..2 {
        assert_eq!(
            (4..12).map(|x| value(x, y)).collect::<Vec<_>>(),
            [2, 2, 2, 3, 1, 1, 1, 1],
            "row {y}"
        );
        assert_eq!(value(0, y), 0);
    }
    // 0xE4 then 0x1B, over and over.
    for y in 2..4 {
        assert_eq!(
            (0..8).map(|x| value(x, y)).collect::<Vec<_>>(),
            [3, 2, 1, 0, 0, 1, 2, 3]
        );
    }
}

#[test]
fn mhc_28_damaged_iigs_pictures_are_refused() {
    let palette = crate::iigs_paint::STANDARD_640;
    // A byte left over, a row past its end, a command not known, and
    // another picture format.
    for rows in [&[0u8, 1, 2, 16, 9][..], &[0, 1], &[0, 1, 2, 99]] {
        assert!(
            crate::iigs_paint::decode(&iigs_bmap_block(rows, 8, 2), &palette).is_err(),
            "{rows:?}"
        );
    }
    let mut block = iigs_bmap_block(&[0, 0x1B, 0xE4, 16], 8, 2);
    block[0x10] = 5;
    assert!(crate::iigs_paint::decode(&block, &palette).is_err());
}

#[test]
fn mhc_28_iigs_pictures_have_their_cards_colors() {
    // Card 3 (the first card) names picture 7, and has its own colors,
    // all red.
    let mut bytes = iigs_bytes();
    let at = bytes.windows(4).rposition(|w| w == b"CARD").unwrap() - 4;
    bytes[at + 0x0C..at + 0x10].copy_from_slice(&7u32.to_le_bytes());
    let tree = crate::read(&bytes).unwrap_or_else(|e| panic!("{}", e.message));
    assert!(
        tree.notes.iter().all(|n| !n.contains("picture")),
        "{:?}",
        tree.notes
    );
    let card = tree.children.iter().find(|c| c.kind == "card").unwrap();
    let picture = &card.children[0];
    let prop = |k: &str| {
        picture
            .props
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.clone())
    };
    assert_eq!(
        prop("hcpicture").map(|v| v.text().to_string()).as_deref(),
        Some("true")
    );
    assert_eq!(
        prop("rect").map(|v| v.text().to_string()).as_deref(),
        Some("0,0,8,2")
    );
    assert!(prop("text").is_some_and(|png| png.bytes().starts_with(b"\x89PNG")));
    // Its colors are the card's own; the second card, with none, has the
    // standard ones (its background has none, nor the stack).
    let stak = format::read(&bytes).unwrap_or_else(|e| panic!("{}", e.message));
    let (one, two) = (
        stak.cards.iter().find(|c| c.id == 3).unwrap(),
        stak.cards.iter().find(|c| c.id == 2).unwrap(),
    );
    assert_eq!(crate::build::iigs_palette(&stak, one), [0x0F00; 16]);
    assert_eq!(
        crate::build::iigs_palette(&stak, two),
        crate::iigs_paint::STANDARD_640
    );
}

#[test]
fn mhc_26_a_hypercard_iigs_stack_reads() {
    let bytes = iigs_bytes();
    assert!(format::is_iigs(&bytes));
    assert!(!format::is_iigs(&stack_bytes(Spoil::default())));
    let stak = format::read(&bytes).unwrap_or_else(|e| panic!("{}", e.message));
    assert!(stak.iigs);
    assert_eq!((stak.width, stak.height), (640, 200));
    assert!(stak.order_read, "{:?}", stak.notes);
    assert_eq!(stak.script, "on openStack\nput 1\nend openStack");
    let ids: Vec<i32> = stak.cards.iter().map(|c| c.id).collect();
    assert_eq!(ids, [3, 2]);
    assert!(stak.cards[0].marked);
    let bg = &stak.backgrounds[0];
    assert_eq!(bg.name, "Main");
    let button = &bg.parts[0];
    assert!(button.button && button.show_name && button.auto_hilite && !button.hilite);
    assert_eq!(
        (button.name.as_str(), button.style, button.rect),
        ("Next", "roundRect", [10, 20, 30, 80])
    );
    assert_eq!(button.script, "on mouseUp\ngo next\nend mouseUp");
    assert_eq!(
        (
            button.text_align,
            button.text_size,
            button.text_style,
            button.text_height
        ),
        (1, 12, 1, 16)
    );
    let field = &bg.parts[1];
    assert!(!field.button && field.lock_text && field.show_lines);
    assert_eq!(field.style, "scrolling");
    // The card with a color set: it is passed over to the name.
    let one = &stak.cards[0];
    assert_eq!(
        (one.name.as_str(), one.script.as_str()),
        ("One", "on openCard\nend openCard")
    );
    assert!(!one.parts[0].visible);
    assert_eq!(one.parts[0].style, "checkBox");
    assert_eq!(one.contents[0].text, "first");
    assert_eq!(one.contents[1].hilite, Some(true));
    assert_eq!(stak.cards[1].contents[1].hilite, Some(false));
    assert_eq!(stak.cards[1].contents[0].text, "second\ncard");
}

#[test]
fn mhc_26_iigs_button_records_become_hilites() {
    let tree = crate::read(&iigs_bytes()).unwrap_or_else(|e| panic!("{}", e.message));
    assert_eq!(prop(&tree, "rect"), Some("0,0,640,200"));
    let cards: Vec<&PartNode> = tree.children.iter().filter(|c| c.kind == "card").collect();
    let check = named(cards[0], "Check");
    assert_eq!(prop(check, "hilite"), Some("true"));
    assert_eq!(prop(check, "text"), None);
    let own = |card: &PartNode, what: &str| {
        card.own
            .iter()
            .find(|(_, k, _)| k == what)
            .map(|(_, _, v)| v.text().to_string())
    };
    assert_eq!(own(cards[0], "hilite").as_deref(), Some("true"));
    assert_eq!(own(cards[1], "hilite").as_deref(), Some("false"));
    assert_eq!(own(cards[1], "text").as_deref(), Some("second\ncard"));
}

#[test]
fn mhc_26_a_damaged_iigs_stack_is_refused() {
    let mut bytes = iigs_bytes();
    // The background's part list says it is longer than its block.
    let at = bytes.windows(4).position(|w| w == b"BKGD").unwrap() - 4;
    bytes[at + 0x28..at + 0x2C].copy_from_slice(&0xFFFFu32.to_le_bytes());
    assert!(format::read(&bytes).is_err());
}

// MHC-26: Apple's HyperCard IIGS stacks, tried when one is named
// (they can't be in the repository): `XT_IIGS_STACK=<file>`.
#[test]
#[cfg(not(target_family = "wasm"))]
fn iigs_stack_reads_when_given() {
    let Ok(path) = std::env::var("XT_IIGS_STACK") else {
        return;
    };
    let bytes = std::fs::read(&path).expect("the stack named");
    let stak = format::read(&bytes).unwrap_or_else(|e| panic!("{}", e.message));
    eprintln!(
        "{} cards, {} backgrounds, card order read: {}; notes: {:?}",
        stak.cards.len(),
        stak.backgrounds.len(),
        stak.order_read,
        stak.notes
    );
    // MHC-28: every picture reads, and with `XT_IIGS_PNG=<folder>` is
    // written there to look at.
    let tree = crate::read(&bytes).unwrap_or_else(|e| panic!("{}", e.message));
    let mut pictures = Vec::new();
    fn find(n: &PartNode, out: &mut Vec<Vec<u8>>) {
        if n.props.iter().any(|(k, _)| k == "hcpicture") {
            if let Some((_, v)) = n.props.iter().find(|(k, _)| k == "text") {
                out.push(v.bytes().into_owned());
            }
        }
        for c in &n.children {
            find(c, out);
        }
    }
    find(&tree, &mut pictures);
    eprintln!("{} pictures; notes {:?}", pictures.len(), tree.notes);
    assert!(
        !tree.notes.iter().any(|n| n.contains("picture")),
        "{:?}",
        tree.notes
    );
    if let Ok(dir) = std::env::var("XT_IIGS_PNG") {
        for (i, png) in pictures.iter().enumerate() {
            std::fs::write(format!("{dir}/picture-{i}.png"), png).expect("written");
        }
    }
}
