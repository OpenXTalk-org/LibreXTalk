//! Reading the blocks of a Mac HyperCard 2.x stack file into plain Rust
//! values (MHC-2 to MHC-9). [`crate::build`] then turns them into a
//! libreXTalk stack.
//!
//! Ported from HC's `hc_origine.c` at commit 2410cab (Patricia Benedetto and
//! Claude, MIT; see LICENSE-HC). HC took the offsets from two independent
//! descriptions of the format, Pierre Lorenzi's HyperCardPreview
//! `StackFormat.md` (MIT) and Andrew Plotkin's `stakread.py`, and checked
//! its reader against the second. Comments here keep HC's reasons.
//!
//! **Never trust a size.** The format's own description warns that a
//! block's size is sometimes corrupted. A reader that adds up sizes it
//! hasn't checked reads, from a damaged file, bytes from anywhere, and makes
//! believable scripts of them: the worst result for old stacks, wrong and
//! credible. So every read is bounds-checked, and where the format gives a
//! second way to know where a structure ends, the two are compared.
//!
//! The whole file is big-endian, like everything on the 68000 Mac.

use crate::macroman;
use xt_core::XtError;

/// Every block starts with its size, its type, its id, and four bytes of
/// padding (HyperCard 2.x; 1.x has no padding).
const HEADER: usize = 0x10;

/// What the stack's header and blocks hold.
#[derive(Debug, Default)]
pub struct Stak {
    /// A HyperCard IIGS stack (MHC-26).
    pub iigs: bool,
    /// 9 or 10 for HyperCard 2.x; below 9 is HyperCard 1.x.
    pub format: u32,
    pub width: i32,
    pub height: i32,
    pub script: String,
    /// The fonts the stack names, by their id on the Mac that saved it:
    /// font ids differed from Mac to Mac, so HyperCard kept the names.
    pub fonts: Vec<(i32, String)>,
    /// The text styles field text refers to (the STBL block).
    pub styles: Vec<TextStyle>,
    pub backgrounds: Vec<Layer>,
    /// In the stack's order when the card list could be read and checked.
    pub cards: Vec<Layer>,
    /// Whether the card list gave the order (MHC-5).
    pub order_read: bool,
    /// The BMAP blocks the cards and backgrounds name, whole, by id: their
    /// pictures, decoded by [`crate::woba`] (MHC-14).
    pub bitmaps: std::collections::HashMap<i32, Vec<u8>>,
    /// HyperCard IIGS (MHC-28): the stack's 16 colors, when it uses its own.
    pub palette: Option<[u16; 16]>,
    /// Things the reader noticed but read past, for the import's notes.
    pub notes: Vec<String>,
    /// VER-6: the versions of HyperCard that made the stack, last compacted
    /// it, first changed it since, and last changed it, in Apple's 8-digit
    /// form (`02208000` is 2.2); 0 for one before 1.2.
    pub versions: [u32; 4],
}

/// One entry of the style table. `None` means "as the field".
#[derive(Debug, Clone, PartialEq)]
pub struct TextStyle {
    pub id: u32,
    pub font: Option<String>,
    /// QuickDraw's style bits: 1 bold, 2 italic, 4 underline, 8 outline,
    /// 16 shadow, 32 condense, 64 extend, 128 group.
    pub style: Option<u8>,
    pub size: Option<i32>,
}

/// A card or a background: the two blocks differ only in their header.
#[derive(Debug, Default)]
pub struct Layer {
    pub id: i32,
    /// For a card: the id of its background.
    pub background: i32,
    pub name: String,
    pub script: String,
    pub dont_search: bool,
    pub cant_delete: bool,
    pub show_pict: bool,
    /// The id of its picture's BMAP block, or 0 when it has none.
    pub bitmap: i32,
    /// HyperCard IIGS (MHC-28): its own 16 colors, when it has them.
    pub palette: Option<[u16; 16]>,
    /// For a card, from the card list.
    pub marked: bool,
    /// Buttons and fields, back to front.
    pub parts: Vec<Part>,
    pub contents: Vec<Content>,
}

/// A button or field.
#[derive(Debug, Default)]
pub struct Part {
    /// Unique only on its card or background (MHC-7).
    pub id: i32,
    pub button: bool,
    /// QuickDraw order: top, left, bottom, right.
    pub rect: [i32; 4],
    pub name: String,
    pub script: String,
    /// The flags with the inverted ones already turned round (MHC-6).
    pub visible: bool,
    pub enabled: bool,
    pub lock_text: bool,
    pub dont_wrap: bool,
    pub dont_search: bool,
    pub shared_text: bool,
    pub fixed_line_height: bool,
    pub auto_tab: bool,
    pub show_name: bool,
    pub hilite: bool,
    pub auto_hilite: bool,
    pub shared_hilite: bool,
    pub auto_select: bool,
    pub show_lines: bool,
    pub wide_margins: bool,
    pub multiple_lines: bool,
    /// The radio button family, 0 for none.
    pub family: u8,
    /// The style's name as HyperTalk writes it.
    pub style: &'static str,
    /// For a button: its pop-up title width and icon.
    pub title_width: i32,
    pub icon: i32,
    /// For a field: its selected lines (first, last), for list fields.
    pub selected_lines: (i32, i32),
    /// TextEdit's values: 0 left, 1 center, -1 right.
    pub text_align: i32,
    pub text_font: Option<String>,
    pub text_size: i32,
    pub text_style: u8,
    pub text_height: i32,
}

/// The text of a part on one card or background.
#[derive(Debug, Default)]
pub struct Content {
    /// The part's id.
    pub part: i32,
    /// In a card: the text of a field of the card's background, which this
    /// card holds for itself. Otherwise the part is on this layer.
    pub of_background: bool,
    pub text: String,
    /// Style runs: where each starts in `text`, in characters, and its id in
    /// the style table. A run whose start falls inside a character is left
    /// out (MHC-8).
    pub runs: Vec<(usize, u32)>,
    /// HyperCard IIGS (MHC-26): a record of the one byte 0x81 or 0x80 is a
    /// button's hilite on this card, on or off (as Hutchboy's HyperCardGS
    /// Stack Scope reads it), not text.
    pub hilite: Option<bool>,
}

/// The twelve part styles, in the format's order.
const STYLES: [&str; 12] = [
    "transparent",
    "opaque",
    "rectangle",
    "roundRect",
    "shadow",
    "checkBox",
    "radioButton",
    "scrolling",
    "standard",
    "default",
    "oval",
    "popup",
];

/// A bounds-checked view of the file. A read past the end gives zero and
/// remembers it, so a run of reads can be checked once at the end, without
/// any doubtful value having been used to go further.
struct View<'a> {
    bytes: &'a [u8],
    over: bool,
    /// HyperCard IIGS (MHC-26): the same blocks with every number
    /// little-endian, as the IIGS's 65816 keeps them.
    le: bool,
}

impl View<'_> {
    fn u8(&mut self, at: usize) -> u8 {
        match self.bytes.get(at) {
            Some(b) => *b,
            None => {
                self.over = true;
                0
            }
        }
    }
    fn u16(&mut self, at: usize) -> u16 {
        let (a, b) = (u16::from(self.u8(at)), u16::from(self.u8(at + 1)));
        if self.le {
            b << 8 | a
        } else {
            a << 8 | b
        }
    }
    fn i16(&mut self, at: usize) -> i32 {
        i32::from(self.u16(at) as i16)
    }
    fn u32(&mut self, at: usize) -> u32 {
        let (a, b) = (u32::from(self.u16(at)), u32::from(self.u16(at + 2)));
        if self.le {
            b << 16 | a
        } else {
            a << 16 | b
        }
    }
    fn i32(&mut self, at: usize) -> i32 {
        self.u32(at) as i32
    }
    /// The length of the zero-ended string at `at`, if its zero is before
    /// `end`. A string with no end is a broken structure: everything after
    /// it in the block (a card's script) can't be found.
    fn c_len(&self, at: usize, end: usize) -> Option<usize> {
        let end = end.min(self.bytes.len());
        let slice = self.bytes.get(at..end)?;
        slice.iter().position(|b| *b == 0)
    }
    /// MacRoman bytes from `at` to `end` as text.
    fn text(&self, at: usize, end: usize) -> String {
        self.bytes
            .get(at..end)
            .map(macroman::to_text)
            .unwrap_or_default()
    }
    /// Text from `at` up to its first zero, or `end`. A script stops at its
    /// first zero, since parts often end in padding.
    fn text_to_zero(&self, at: usize, end: usize) -> String {
        let end = end.min(self.bytes.len());
        let stop = self
            .bytes
            .get(at..end)
            .and_then(|s| s.iter().position(|b| *b == 0))
            .map_or(end, |n| at + n);
        self.text(at, stop)
    }
}

/// One block of the file.
#[derive(Debug, Clone)]
struct Block {
    kind: [u8; 4],
    id: i32,
    at: usize,
    size: usize,
}

impl Block {
    fn end(&self) -> usize {
        self.at + self.size
    }
}

fn broken(what: &str, at: usize) -> XtError {
    XtError::new(format!(
        "This HyperCard stack is damaged: {what} (at byte {at:#x}). Nothing was opened rather than open part of it"
    ))
}

/// Does the file start with a STAK block?
pub fn is_stak(bytes: &[u8]) -> bool {
    bytes.len() >= HEADER && bytes.get(4..8) == Some(b"STAK")
}

/// MHC-26: a HyperCard IIGS stack: a STAK block whose format, read
/// little-endian at 0x10, is 5 (observed on Apple's HyperTalk Help stack
/// for HyperCard IIGS; Hutchboy's HyperCardGS Stack Scope reads "IIGS
/// format 5"). A Mac stack's format there reads big-endian as 1 to 10, so
/// little-endian it is 0x01000000 and up, never 5.
pub fn is_iigs(bytes: &[u8]) -> bool {
    is_stak(bytes) && bytes.get(0x10..0x14) == Some(&[5, 0, 0, 0][..])
}

/// Read a whole stack (MHC-2). A HyperCard 1.x stack is first given the
/// 2.x layout (MHC-21).
pub fn read(bytes: &[u8]) -> Result<Stak, XtError> {
    let format = bytes
        .get(0x10..0x14)
        .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    if is_stak(bytes) && format.is_some_and(|f| (1..9).contains(&f)) {
        let upgraded = upgrade_v1(bytes)?;
        return read_blocks(&upgraded);
    }
    read_blocks(bytes)
}

/// MHC-21: HyperCard 1.x block headers are four bytes shorter than 2.x's:
/// they lack the unused number at 0xC (HyperCardPreview's `StackFormat.md`,
/// "Stacks of HyperCard 1.xx"). In card, background, and bitmap blocks
/// everything after the header moved with it, so those get the four bytes
/// back here, and the rest of the reader sees the 2.x layout. The stack
/// block keeps its places, and the card list, its pages, and the parts'
/// texts are read in their 1.x form where they are read.
fn upgrade_v1(bytes: &[u8]) -> Result<Vec<u8>, XtError> {
    const V1_HEADER: usize = 0x0C;
    let n = bytes.len();
    let mut out = Vec::with_capacity(n + n / 64);
    let mut at = 0;
    while at < n {
        let Some(head) = bytes.get(at..at + V1_HEADER) else {
            return Err(broken("the last block is cut short", at));
        };
        let size = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        if size < V1_HEADER || size > n - at {
            return Err(broken("a block's size is impossible", at));
        }
        let kind = &head[4..8];
        if matches!(kind, b"CARD" | b"BKGD" | b"BMAP") {
            let grown = u32::try_from(size + 4).map_err(|_| broken("a block is too large", at))?;
            out.extend_from_slice(&grown.to_be_bytes());
            out.extend_from_slice(&head[4..V1_HEADER]);
            out.extend_from_slice(&[0; 4]);
            out.extend_from_slice(&bytes[at + V1_HEADER..at + size]);
        } else {
            out.extend_from_slice(&bytes[at..at + size]);
        }
        at += size;
    }
    Ok(out)
}

fn read_blocks(bytes: &[u8]) -> Result<Stak, XtError> {
    let mut v = View {
        bytes,
        over: false,
        le: is_iigs(bytes),
    };
    let mut stak = Stak::default();
    let blocks = census(&mut v, &mut stak.notes)?;
    let Some(first) = blocks.first().filter(|b| &b.kind == b"STAK") else {
        return Err(broken("the first block is not STAK", 0));
    };
    read_header(&mut v, first, &mut stak)?;
    read_fonts(&mut v, &blocks, &mut stak);
    read_styles(&mut v, &blocks, &mut stak);
    let card_count = v.u32(0x2C) as usize;
    let background_count = v.u32(0x24) as usize;
    // There can't be more cards than blocks: each card has its own. So a
    // damaged count is bounded by the census, which comes from the whole
    // file and not from one number.
    if card_count > blocks.len() || background_count > blocks.len() {
        return Err(broken("more cards or backgrounds than blocks", 0x24));
    }
    let order = card_order(&mut v, &blocks, card_count, stak.format < 9);
    if order.is_none() && blocks.iter().any(|b| &b.kind == b"LIST") {
        stak.notes.push(
            "The stack's card list didn't check out, so its cards are in the order of the file"
                .to_string(),
        );
    }
    for block in &blocks {
        let card = &block.kind == b"CARD";
        if !card && &block.kind != b"BKGD" {
            continue;
        }
        // Its notes go aside first: `stak` is lent to it for the fonts.
        let mut notes = Vec::new();
        let layer = if v.le {
            read_layer_iigs(&mut v, block, card, &mut notes)?
        } else {
            read_layer(&mut v, block, card, &stak, &mut notes)?
        };
        stak.notes.append(&mut notes);
        if card {
            stak.cards.push(layer);
        } else {
            stak.backgrounds.push(layer);
        }
    }
    if stak.cards.len() != card_count || stak.backgrounds.len() != background_count {
        stak.notes.push(format!(
            "The stack says it has {card_count} cards and {background_count} backgrounds, but holds {} and {}",
            stak.cards.len(),
            stak.backgrounds.len()
        ));
    }
    if let Some(order) = order {
        place_cards(&mut stak, &order);
    }
    // MHC-14: the pictures the layers name. The census checked each
    // block's size, so its bytes are all in the file.
    let named: std::collections::HashSet<i32> = stak
        .cards
        .iter()
        .chain(&stak.backgrounds)
        .map(|l| l.bitmap)
        .filter(|id| *id != 0)
        .collect();
    for block in blocks
        .iter()
        .filter(|b| &b.kind == b"BMAP" && named.contains(&b.id))
    {
        if let Some(bytes) = bytes.get(block.at..block.end()) {
            stak.bitmaps.insert(block.id, bytes.to_vec());
        }
    }
    if v.over {
        return Err(broken("a read went past the end of the file", bytes.len()));
    }
    // Each layer's notes once, however many layers gave them.
    let mut seen = std::collections::HashSet::new();
    stak.notes.retain(|n| seen.insert(n.clone()));
    Ok(stak)
}

/// List the blocks (MHC-2). Each block's size must lead to the next, and the
/// chain must end exactly at the end of the file.
fn census(v: &mut View, notes: &mut Vec<String>) -> Result<Vec<Block>, XtError> {
    let n = v.bytes.len();
    let mut blocks = Vec::new();
    let mut at = 0;
    let mut repaired = None;
    while at + HEADER <= n {
        let raw = v.u32(at) as usize;
        let mut size = raw;
        if size < HEADER || size > n - at {
            // The size field is sometimes damaged, and the format's
            // description says so. Measured by HC on a real stack: a MAST
            // block's size was 0x40000400, whose low three bytes give a
            // believable 1024. So the top byte is dropped, but only where
            // the size is broken, and only believed if the chain then ends
            // exactly at the end of the file (checked below).
            let masked = raw & 0x00FF_FFFF;
            if masked >= HEADER && masked <= n - at {
                repaired.get_or_insert(at);
                size = masked;
            } else {
                return Err(broken("a block's size is impossible", at));
            }
        }
        let mut kind = [0; 4];
        kind.copy_from_slice(&v.bytes[at + 4..at + 8]);
        blocks.push(Block {
            kind,
            id: v.i32(at + 8),
            at,
            size,
        });
        at += size;
    }
    if let Some(first) = repaired {
        if at != n {
            return Err(broken(
                "a block's size is impossible, and repairing it doesn't lead to the end of the file",
                first,
            ));
        }
        notes.push("A damaged block size in the stack was repaired".to_string());
    }
    Ok(blocks)
}

/// The STAK block: the stack's size, its checksum, and its script (MHC-4).
fn read_header(v: &mut View, stak_block: &Block, stak: &mut Stak) -> Result<(), XtError> {
    stak.format = v.u32(0x10);
    stak.iigs = v.le;
    // MHC-28: a IIGS stack's own colors, at 0x60 when its flags at 0x4C say
    // so (as Stack Scope reads them).
    if v.le && v.u16(0x4C) & 0x0400 != 0 {
        stak.palette = palette(v, 0x60, &mut stak.notes);
    }
    // VER-6: observed in 285 stacks of HC Stuff (2026-12-24): four
    // version numbers from 0x60, the made one first and the last changed
    // one last, as Goodman's Handbook (p. 640) lists them. A Mac stack's
    // only: a IIGS stack keeps its colors there (MHC-28).
    if !v.le {
        for (i, version) in stak.versions.iter_mut().enumerate() {
            *version = v.u32(0x60 + 4 * i);
        }
    }
    // QuickDraw: height first. Zero means the classic 512 by 342, or on the
    // IIGS its screen, 640 by 200 (MHC-26).
    let (height, width) = (v.u16(0x1B8), v.u16(0x1BA));
    let (h0, w0) = if v.le { (200, 640) } else { (342, 512) };
    stak.height = if height == 0 { h0 } else { i32::from(height) };
    stak.width = if width == 0 { w0 } else { i32::from(width) };
    // The checksum: the 384 big-endian 32-bit numbers from 0 to 0x600 add
    // up to zero. The one check that comes wholly from outside this reader.
    if stak_block.size >= 0x600 {
        let sum = (0..0x600)
            .step_by(4)
            .fold(0u32, |sum, at| sum.wrapping_add(v.u32(at)));
        if sum != 0 {
            stak.notes.push(
                "The stack's header checksum is wrong, so the file may be damaged".to_string(),
            );
        }
    }
    // The stack's script is at a fixed place, after the patterns and the
    // free block table.
    if stak_block.size > 0x600 && v.le {
        stak.script = iigs_script(v, 0x600, stak_block.end());
    } else if stak_block.size > 0x600 {
        stak.script = v.text_to_zero(0x600, stak_block.end());
    }
    // A stack with private access has its blocks encrypted.
    if v.u16(0x4C) & 0x2000 != 0 {
        return Err(XtError::new(
            "This HyperCard stack has private access: its contents are encrypted, so it can't be opened",
        ));
    }
    Ok(())
}

/// The FTBL block: font names by id. Optional: a stack that never changed
/// a font has none.
fn read_fonts(v: &mut View, blocks: &[Block], stak: &mut Stak) {
    let Some(block) = blocks.iter().find(|b| &b.kind == b"FTBL") else {
        return;
    };
    let count = v.u32(block.at + 0x10) as usize;
    // An entry is at least three bytes (an id and an empty name), so the
    // block's size bounds their number without trusting the count.
    if count > block.size / 3 {
        stak.notes
            .push("The stack's font table is damaged, so fonts weren't kept".to_string());
        return;
    }
    let mut at = block.at + 0x18;
    for _ in 0..count {
        let Some(len) = v.c_len(at + 2, block.end()) else {
            stak.notes
                .push("Some of the stack's font names were damaged and weren't kept".to_string());
            return;
        };
        let id = v.i16(at);
        stak.fonts.push((id, v.text(at + 2, at + 2 + len)));
        at += 2 + len + 1;
        // Entries are aligned to two bytes from the block's start.
        if (at - block.at) % 2 == 1 {
            at += 1;
        }
    }
}

/// A font's name by its id in a part. A negative id in a part means the
/// font -id - 1 (the format's description).
fn font_name(stak: &Stak, id: i32) -> Option<String> {
    let id = if id < 0 { -id - 1 } else { id };
    stak.fonts
        .iter()
        .find(|(fid, _)| *fid == id)
        .map(|(_, name)| name.clone())
}

/// The STBL block: the styles that style runs point to. Each is a Mac
/// TextEdit record of 24 bytes, of which three fields are used: the font,
/// the style, and the size; -1 means "as the field".
fn read_styles(v: &mut View, blocks: &[Block], stak: &mut Stak) {
    let Some(block) = blocks.iter().find(|b| &b.kind == b"STBL") else {
        return;
    };
    let count = v.u32(block.at + 0x10) as usize;
    if count > block.size / 24 {
        stak.notes
            .push("The stack's style table is damaged, so text styles weren't kept".to_string());
        return;
    }
    for k in 0..count {
        let at = block.at + 0x18 + 24 * k;
        if at + 24 > block.end() {
            break;
        }
        let font = v.i16(at + 0x0C);
        let style = v.i16(at + 0x0E);
        let size = v.i16(at + 0x10);
        // Only the part rule turns a negative font id into another font;
        // for a style, every negative means "as the field".
        let font = if font < 0 {
            None
        } else {
            font_name(stak, font)
        };
        stak.styles.push(TextStyle {
            id: v.u32(at),
            font,
            // QuickDraw's style byte, in the high byte of the word.
            style: (style != -1).then_some((style >> 8) as u8),
            size: (size >= 0).then_some(size),
        });
    }
}

/// The card order from the LIST block and its PAGE blocks, with their
/// checksums (MHC-5): (card id, its flags byte). `None` when there is no
/// list or it doesn't check out; the file's order is used then.
fn card_order(
    v: &mut View,
    blocks: &[Block],
    card_count: usize,
    v1: bool,
) -> Option<Vec<(i32, u8)>> {
    let list = blocks.iter().find(|b| &b.kind == b"LIST")?.at;
    if v.le {
        return card_order_iigs(v, blocks, card_count, list);
    }
    // MHC-21: in a 1.x stack the numbers sit four bytes earlier; the page
    // references don't move.
    let head = list - if v1 { 4 } else { 0 };
    let pages = v.u32(head + 0x10) as usize;
    let total = v.u32(head + 0x18) as usize;
    let ref_size = usize::from(v.u16(head + 0x1C));
    let hashes = usize::from(v.u16(head + 0x20));
    let expected = v.u32(head + 0x24);
    // The card count is written twice, and must be the stack's.
    let total_again = v.u32(head + 0x28) as usize;
    // MHC-21: some 1.x stacks leave the checksums and the second count at
    // zero (values 1.x didn't write are zero, says StackFormat.md); then
    // only those checks are skipped.
    let unwritten = v1 && expected == 0 && total_again == 0;
    if v.over || (total != total_again && !unwritten) || total != card_count {
        return None;
    }
    if ref_size < 4 || ref_size != 4 + 4 * hashes || pages > blocks.len() {
        return None;
    }
    // The checksums come from HyperCard's own code: a 3-bit rotation to the
    // right between terms.
    let mut sum = 0u32;
    for p in 0..pages {
        let at = list + 0x30 + 6 * p;
        sum = sum.wrapping_add(v.u32(at)).rotate_right(3);
        sum = sum.wrapping_add(u32::from(v.u16(at + 4)));
    }
    if v.over || (sum != expected && !unwritten) {
        return None;
    }
    let mut order = Vec::with_capacity(total);
    for p in 0..pages {
        let at = list + 0x30 + 6 * p;
        let page_id = v.i32(at);
        let count = usize::from(v.u16(at + 4));
        let page = blocks
            .iter()
            .find(|b| &b.kind == b"PAGE" && b.id == page_id)?
            .at;
        // MHC-21: the page's checksum is four bytes earlier in 1.x; its
        // card references don't move.
        let expected = v.u32(page + if v1 { 0x10 } else { 0x14 });
        let mut sum = 0u32;
        for k in 0..count {
            let at = page + 0x18 + k * ref_size;
            sum = sum.wrapping_add(v.u32(at)).rotate_right(3);
            order.push((v.i32(at), v.u8(at + 4)));
        }
        if v.over || (sum != expected && !(unwritten && expected == 0)) {
            return None;
        }
    }
    (order.len() == total).then_some(order)
}

/// MHC-26: a HyperCard IIGS card list, as Hutchboy's HyperCardGS Stack
/// Scope reads it: the pages' count at 0xC, the cards' at 0x14, a card
/// reference's size at 0x18, and from 0x28 each page's id and its number
/// of cards; in a page, the card references from 0x18. Its checksums
/// aren't known, so the card counts must agree instead: the list's, the
/// pages' together, and the stack's. A reference's flags are the Mac's
/// in mirror order (observed on all 314 cards of Apple's HyperTalk Help
/// stack: 0x01 for a card with a name, the Mac's 0x80, and 0x02 for the
/// first card of a background, the Mac's 0x40), so they are turned round
/// and read as the Mac's; marked is then 0x08, which that stack, with no
/// marked card, doesn't show.
fn card_order_iigs(
    v: &mut View,
    blocks: &[Block],
    card_count: usize,
    list: usize,
) -> Option<Vec<(i32, u8)>> {
    let pages = v.u32(list + 0x0C) as usize;
    let total = v.u32(list + 0x14) as usize;
    let ref_size = usize::from(v.u16(list + 0x18));
    if v.over || total != card_count || ref_size < 5 || pages > blocks.len() {
        return None;
    }
    let mut order = Vec::with_capacity(total);
    for p in 0..pages {
        let at = list + 0x28 + 6 * p;
        let page_id = v.i32(at);
        let count = usize::from(v.u16(at + 4));
        let page = blocks
            .iter()
            .find(|b| &b.kind == b"PAGE" && b.id == page_id)?;
        if 0x18 + count * ref_size > page.size {
            return None;
        }
        for k in 0..count {
            let at = page.at + 0x18 + k * ref_size;
            order.push((v.i32(at), v.u8(at + 4).reverse_bits()));
        }
    }
    (!v.over && order.len() == total).then_some(order)
}

/// Put the cards in the list's order, and mark the marked ones. A card the
/// list doesn't name goes at the end, and is noted.
fn place_cards(stak: &mut Stak, order: &[(i32, u8)]) {
    let mut cards = std::mem::take(&mut stak.cards);
    let mut placed = Vec::with_capacity(cards.len());
    for (id, flags) in order {
        if let Some(i) = cards.iter().position(|c| c.id == *id) {
            let mut card = cards.remove(i);
            // Measured by HC on a real stack: bit 7 is set for the one card
            // with a name, bit 6 for the first card of each background.
            // Bit 4, marked, follows the same numbering.
            card.marked = flags & 0x10 != 0;
            // Two sources for one fact: the list says whether the card has a
            // name, and the card holds the name. If they disagree, the
            // wrong reference was matched with the wrong card.
            if (flags & 0x80 != 0) != !card.name.is_empty() {
                stak.notes.push(
                    "The card list and the cards disagree about which cards have names".to_string(),
                );
            }
            placed.push(card);
        }
    }
    if !cards.is_empty() {
        stak.notes.push(format!(
            "{} card(s) the card list doesn't name were put at the end",
            cards.len()
        ));
        placed.append(&mut cards);
    }
    stak.order_read = true;
    stak.cards = placed;
}

/// A CARD or BKGD block (MHC-6).
fn read_layer(
    v: &mut View,
    block: &Block,
    card: bool,
    stak: &Stak,
    notes: &mut Vec<String>,
) -> Result<Layer, XtError> {
    let at = block.at;
    let flags = v.u16(at + 0x14);
    let mut layer = Layer {
        id: block.id,
        bitmap: v.i32(at + 0x10),
        dont_search: flags & 0x0800 != 0,
        cant_delete: flags & 0x4000 != 0,
        // Inverted in the file: "not show pict".
        show_pict: flags & 0x2000 == 0,
        ..Layer::default()
    };
    // Where the part list's count, size, and the contents' count are, and
    // where the parts start. Only the header differs between the two.
    let (count_at, size_at, contents_at, parts_at) = if card {
        layer.background = v.i32(at + 0x24);
        (0x28, 0x2C, 0x30, 0x36)
    } else {
        (0x24, 0x28, 0x2C, 0x32)
    };
    let part_count = usize::from(v.u16(at + count_at));
    let list_size = v.u32(at + size_at) as usize;
    let content_count = usize::from(v.u16(at + contents_at));
    // Written so a huge damaged size can't overflow on a 32-bit machine.
    if at + parts_at > block.end() || list_size > block.end() - at - parts_at {
        return Err(broken("a part list is longer than its block", at));
    }
    let mut p = at + parts_at;
    for _ in 0..part_count {
        let (part, size) = read_part(v, p, block.end(), stak, notes)?;
        layer.parts.push(part);
        p += size;
    }
    // The check: going part by part must land exactly where the list's
    // size says it ends. Two independent ways to the same boundary.
    if p != at + parts_at + list_size {
        return Err(broken("the part list doesn't end where its size says", p));
    }
    for _ in 0..content_count {
        p = if stak.format < 9 {
            read_content_v1(v, p, block, &mut layer.contents, notes)?
        } else {
            read_content(v, p, block, &mut layer.contents, notes)?
        };
    }
    let Some(len) = v.c_len(p, block.end()) else {
        return Err(broken("a card or background name has no end", p));
    };
    layer.name = v.text(p, p + len);
    layer.script = v.text_to_zero(p + len + 1, block.end());
    if v.over {
        return Err(broken("a read went past the end of its block", at));
    }
    Ok(layer)
}

/// MHC-26: a HyperCard IIGS script: the number 4, then the text up to a
/// zero; a lone zero, or nothing, is an empty script (as Hutchboy's
/// HyperCardGS Stack Scope reads them, MIT).
fn iigs_script(v: &mut View, at: usize, end: usize) -> String {
    if at + 4 <= end && v.u32(at) == 4 {
        v.text_to_zero(at + 4, end)
    } else {
        String::new()
    }
}

/// The IIGS button styles, by number, and the field styles (MHC-26).
const IIGS_BUTTON_STYLES: [&str; 7] = [
    "transparent",
    "opaque",
    "rectangle",
    "roundRect",
    "shadow",
    "checkBox",
    "radioButton",
];
fn iigs_field_style(n: u8) -> Option<&'static str> {
    Some(match n {
        0 => "transparent",
        1 => "opaque",
        2 => "rectangle",
        4 => "shadow",
        7 => "scrolling",
        _ => return None,
    })
}

/// MHC-26: a HyperCard IIGS card or background. The layout is from
/// Hutchboy's HyperCardGS Stack Scope (MIT, ported with its notice, see
/// CLEANROOM.md), checked on Apple's HyperTalk Help stack: a 12-byte block
/// header (as in HyperCard 1.x), the picture's id at 0xC and the flags at
/// 0x10; a card's page at 0x1C and background at 0x20; then for both the
/// part count at 0x24, the part list's size at 0x28, the texts' count at
/// 0x2C and their size at 0x2E; the parts from 0x32, then the texts (an id
/// and text up to a zero, as in 1.x), a color set of 16 words when flag
/// 0x0400 is set, the name, and the script.
fn read_layer_iigs(
    v: &mut View,
    block: &Block,
    card: bool,
    notes: &mut Vec<String>,
) -> Result<Layer, XtError> {
    let at = block.at;
    let flags = v.u16(at + 0x10);
    let mut layer = Layer {
        id: block.id,
        // MHC-28: 640-mode paint, read by `iigs_paint`.
        bitmap: v.i32(at + 0x0C),
        dont_search: flags & 0x0800 != 0,
        cant_delete: flags & 0x4000 != 0,
        show_pict: flags & 0x2000 == 0,
        ..Layer::default()
    };
    if card {
        layer.background = v.i32(at + 0x20);
    }
    let part_count = usize::from(v.u16(at + 0x24));
    let list_size = v.u32(at + 0x28) as usize;
    let content_count = usize::from(v.u16(at + 0x2C));
    let content_size = v.u32(at + 0x2E) as usize;
    let parts_at = at + 0x32;
    if parts_at > block.end() || list_size > block.end() - parts_at {
        return Err(broken("a part list is longer than its block", at));
    }
    let mut p = parts_at;
    for _ in 0..part_count {
        let (part, size) = read_part_iigs(v, p, parts_at + list_size, notes)?;
        layer.parts.push(part);
        p += size;
    }
    if p != parts_at + list_size {
        return Err(broken("the part list doesn't end where its size says", p));
    }
    if content_size > block.end() - p {
        return Err(broken("a card's texts are longer than its block", p));
    }
    let texts_end = p + content_size;
    for _ in 0..content_count {
        p = read_content_v1(v, p, block, &mut layer.contents, notes)?;
    }
    if p != texts_end {
        return Err(broken("the texts don't end where their size says", p));
    }
    // MHC-28: its own 16 IIGS colors, for its picture.
    if flags & 0x0400 != 0 {
        layer.palette = palette(v, p, notes);
        p += 32;
    }
    let Some(len) = v.c_len(p, block.end()) else {
        return Err(broken("a card or background name has no end", p));
    };
    layer.name = v.text(p, p + len);
    layer.script = iigs_script(v, p + len + 1, block.end());
    if v.over {
        return Err(broken("a read went past the end of its block", at));
    }
    Ok(layer)
}

/// MHC-28: 16 IIGS colors at `at`, each a word of four bits of red, green,
/// and blue. One with its high bits set isn't a color: then none.
fn palette(v: &mut View, at: usize, notes: &mut Vec<String>) -> Option<[u16; 16]> {
    let mut words = [0u16; 16];
    for (i, w) in words.iter_mut().enumerate() {
        *w = v.u16(at + 2 * i);
    }
    if words.iter().any(|w| *w > 0xFFF) {
        notes.push(
            "A HyperCard IIGS color set isn't valid, so its picture has the standard colors"
                .to_string(),
        );
        return None;
    }
    Some(words)
}

/// MHC-26: one IIGS part and its size. Its size at 0, id at 2, kind and
/// flags at 4 (1 a button, 2 a field; 0x8000 hidden, 0x4000 shared, the
/// family in bits 4 to 7), its rect at 6, style at 0xE, more flags at 0xF
/// (a button's showName 0x80, hilite 0x40, autoHilite 0x20; a field's
/// showLines 0x40, wideMargins 0x20, lockText 0x08), its icon at 0x10, the
/// text's align, font, size, style, and line height from 0x18, colors at
/// 0x22 to 0x25, the name from 0x2A, then a zero and the script.
fn read_part_iigs(
    v: &mut View,
    p: usize,
    list_end: usize,
    notes: &mut Vec<String>,
) -> Result<(Part, usize), XtError> {
    let size = usize::from(v.u16(p));
    if size < 43 || p + size > list_end {
        return Err(broken("a part's size is impossible", p));
    }
    let kind = v.u16(p + 4);
    let button = kind & 3 == 1;
    if kind & 3 == 0 || kind & 3 == 3 {
        notes.push(
            "Some HyperCard IIGS parts are of a kind that isn't known, and were read as fields"
                .to_string(),
        );
    }
    let style_byte = v.u8(p + 0x0E);
    let f = v.u8(p + 0x0F);
    let style = if button {
        IIGS_BUTTON_STYLES.get(usize::from(style_byte)).copied()
    } else {
        iigs_field_style(style_byte)
    };
    if style.is_none() {
        notes.push("Some parts have a style that doesn't fit their kind".to_string());
    }
    let mut part = Part {
        id: i32::from(v.u16(p + 2)),
        button,
        rect: [v.i16(p + 6), v.i16(p + 8), v.i16(p + 10), v.i16(p + 12)],
        visible: kind & 0x8000 == 0,
        enabled: true,
        fixed_line_height: true,
        style: style.unwrap_or("transparent"),
        text_align: v.i16(p + 0x18),
        text_size: i32::from(v.u16(p + 0x1C)),
        text_style: v.u8(p + 0x1E),
        text_height: i32::from(v.u16(p + 0x20)),
        ..Part::default()
    };
    if button {
        part.family = ((kind >> 4) & 0x0F) as u8;
        part.shared_hilite = kind & 0x4000 != 0;
        part.show_name = f & 0x80 != 0;
        part.hilite = f & 0x40 != 0;
        part.auto_hilite = f & 0x20 != 0;
        part.icon = v.i32(p + 0x10);
    } else {
        part.shared_text = kind & 0x4000 != 0;
        part.show_lines = f & 0x40 != 0;
        part.wide_margins = f & 0x20 != 0;
        part.lock_text = f & 0x08 != 0;
    }
    let Some(len) = v.c_len(p + 0x2A, p + size) else {
        return Err(broken("a part's name has no end", p + 0x2A));
    };
    part.name = v.text(p + 0x2A, p + 0x2A + len);
    let after = p + 0x2A + len + 1;
    if after < p + size && v.u8(after) == 0 {
        part.script = iigs_script(v, after + 1, p + size);
    }
    Ok((part, size))
}

/// One part, and its size in the file.
fn read_part(
    v: &mut View,
    p: usize,
    block_end: usize,
    stak: &Stak,
    notes: &mut Vec<String>,
) -> Result<(Part, usize), XtError> {
    let size = usize::from(v.u16(p));
    // A part of size zero would loop for ever, and one shorter than its own
    // header has no name.
    if size < 0x1F || p + size > block_end {
        return Err(broken("a part's size is impossible", p));
    }
    let flags = v.u16(p + 0x04);
    let flags2 = v.u8(p + 0x0E);
    let style_byte = v.u8(p + 0x0F);
    let button = flags & 0x0100 != 0;
    let mut part = Part {
        id: i32::from(v.u16(p + 0x02)),
        button,
        // A QuickDraw rect: four signed numbers.
        rect: [v.i16(p + 6), v.i16(p + 8), v.i16(p + 10), v.i16(p + 12)],
        // The inverted flags: a set bit means false (MHC-6).
        visible: flags & 0x0080 == 0,
        fixed_line_height: flags & 0x0004 == 0,
        dont_wrap: flags & 0x0020 != 0,
        dont_search: flags & 0x0010 != 0,
        shared_text: flags & 0x0008 != 0,
        auto_tab: flags & 0x0002 != 0,
        family: flags2 & 0x0F,
        style: STYLES
            .get(usize::from(style_byte))
            .copied()
            .unwrap_or("transparent"),
        text_align: v.i16(p + 0x14),
        text_font: font_name(stak, v.i16(p + 0x16)),
        text_size: i32::from(v.u16(p + 0x18)),
        text_style: v.u8(p + 0x1A),
        text_height: i32::from(v.u16(p + 0x1C)),
        ..Part::default()
    };
    if usize::from(style_byte) >= STYLES.len() || !style_fits(style_byte, button) {
        notes.push("Some parts have a style that doesn't fit their kind".to_string());
    }
    // Bit 0 means "not enabled" for a button (inverted) but "lock text" for
    // a field. And the four high bits at 0xE mean different things for the
    // two kinds; only the right kind's are kept, since mixing them would
    // give believable, wrong properties.
    if button {
        part.enabled = flags & 0x0001 == 0;
        part.show_name = flags2 & 0x80 != 0;
        part.hilite = flags2 & 0x40 != 0;
        part.auto_hilite = flags2 & 0x20 != 0;
        part.shared_hilite = flags2 & 0x10 == 0;
        part.title_width = i32::from(v.u16(p + 0x10));
        part.icon = v.i16(p + 0x12);
    } else {
        part.enabled = true;
        part.lock_text = flags & 0x0001 != 0;
        part.auto_select = flags2 & 0x80 != 0;
        part.show_lines = flags2 & 0x40 != 0;
        part.wide_margins = flags2 & 0x20 != 0;
        part.multiple_lines = flags2 & 0x10 != 0;
        part.selected_lines = (v.i16(p + 0x12), i32::from(v.u16(p + 0x10)));
    }
    let Some(len) = v.c_len(p + 0x1E, p + size) else {
        return Err(broken("a part's name has no end", p + 0x1E));
    };
    part.name = v.text(p + 0x1E, p + 0x1E + len);
    // After the name: nothing if the part has no script, else a zero and
    // the script. A script whose first byte is zero is an AppleScript (OSA)
    // script, run by the system and not by HyperCard: it reads as empty.
    let after = p + 0x1E + len + 1;
    if after < p + size {
        if v.u8(after) == 0 {
            part.script = v.text_to_zero(after + 1, p + size);
        } else {
            notes.push("Some part scripts couldn't be read".to_string());
        }
    }
    Ok((part, size))
}

/// Some styles belong to one kind only: a scrolling button, or a checkbox
/// field, would mean the wrong byte was read.
fn style_fits(style: u8, button: bool) -> bool {
    match style {
        3 | 5 | 6 | 8 | 9 | 10 | 11 => button,
        7 => !button,
        _ => true,
    }
}

/// One part's text, and where the next starts (MHC-8).
fn read_content(
    v: &mut View,
    p: usize,
    block: &Block,
    contents: &mut Vec<Content>,
    notes: &mut Vec<String>,
) -> Result<usize, XtError> {
    let id = v.i16(p);
    let size = usize::from(v.u16(p + 2));
    if p + 4 + size > block.end() {
        return Err(broken("a part's text goes past its block", p));
    }
    // The id's sign says whose text it is: negative, a part of this layer;
    // positive, in a card, a background field whose text this card holds.
    let mut content = Content {
        part: id.abs(),
        of_background: id > 0,
        ..Content::default()
    };
    if size >= 1 && v.u8(p + 4) == 0 {
        // Plain text: a zero, then the text.
        content.text = v.text(p + 5, p + 4 + size);
    } else if size >= 2 {
        // Styled text: a size whose top bit is always set (and dropped),
        // counting itself and the runs of four bytes that follow, then the
        // text. HC found the two descriptions of the format disagree here;
        // it follows HyperCardPreview's, which is explicit and consistent,
        // and checks the result fits.
        let runs_size = usize::from(v.u16(p + 4) & 0x7FFF);
        if (2..=size).contains(&runs_size) {
            let text_at = p + 4 + runs_size;
            let bytes = &v.bytes[text_at..p + 4 + size];
            content.text = macroman::to_text(bytes);
            for k in 0..(runs_size - 2) / 4 {
                let at = p + 6 + 4 * k;
                let start = usize::from(v.u16(at));
                let style = u32::from(v.u16(at + 2));
                // A run past the end of the text styles nothing: real stacks
                // have them where a field's text was made shorter (measured
                // on Apple's 10th Anniversary stack), so it is left out
                // without a note, as HC does.
                if start >= bytes.len() {
                    continue;
                }
                match char_offset(bytes, start) {
                    Some(start) => content.runs.push((start, style)),
                    None => notes.push("Some text style runs were damaged".to_string()),
                }
            }
        } else {
            notes.push("Some field text was damaged and wasn't kept".to_string());
        }
    }
    contents.push(content);
    let mut next = p + 4 + size;
    // Aligned to two bytes counted from the block's start, not the file's.
    if (next - block.at) % 2 == 1 {
        next += 1;
    }
    Ok(next)
}

/// MHC-21: a part's text in a 1.x stack: the part's id, then plain text up
/// to a zero, with no length and no alignment (1.x has no styled text).
fn read_content_v1(
    v: &mut View,
    p: usize,
    block: &Block,
    contents: &mut Vec<Content>,
    notes: &mut Vec<String>,
) -> Result<usize, XtError> {
    let id = v.i16(p);
    let _ = notes;
    let Some(len) = v.c_len(p + 2, block.end()) else {
        return Err(broken("a part's text has no end", p));
    };
    let hilite = match (v.le, v.bytes.get(p + 2..p + 2 + len)) {
        (true, Some([0x81])) => Some(true),
        (true, Some([0x80])) => Some(false),
        _ => None,
    };
    contents.push(Content {
        part: id.abs(),
        of_background: id > 0,
        text: v.text(p + 2, p + 2 + len),
        hilite,
        ..Content::default()
    });
    Ok(p + 2 + len + 1)
}

/// Where byte `target` of MacRoman text falls in the text as characters.
/// Each MacRoman byte is one character, except a return and line feed,
/// which become one line break; a start between those two is refused.
fn char_offset(bytes: &[u8], target: usize) -> Option<usize> {
    if target > bytes.len() {
        return None;
    }
    let (mut byte, mut chars) = (0, 0);
    while byte < target {
        if bytes[byte] == b'\r' && bytes.get(byte + 1) == Some(&b'\n') {
            byte += 1;
        }
        byte += 1;
        chars += 1;
    }
    (byte == target).then_some(chars)
}
