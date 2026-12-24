//! HyperCard IIGS card and background pictures (MHC-28).
//!
//! A IIGS BMAP block is laid out like the Mac's (MHC-14), with every number
//! little-endian, but its pixels are the IIGS's 640 mode: two bits each,
//! four to a byte, so a pixel is one of four colors. Its rows are packed in
//! a IIGS form of Bill Atkinson's scheme (the Mac's is in `woba.rs`): a
//! command for each row, and inside a packed row, runs of zero, literal, or
//! repeated bytes.
//!
//! Written anew from the layout in Hutchboy's HyperCardGS Stack Scope (MIT,
//! read for design, see CLEANROOM.md) and checked on all eight pictures of
//! Apple's HyperTalk Help stack for HyperCard IIGS, each of which reads to
//! its last byte. The colors are the IIGS's 640-mode palette, as Apple's
//! *Apple IIGS Hardware Reference* and *Toolbox Reference* (QuickDraw II)
//! describe it.
//!
//! The header, from the block's start: the format word 4 at 0x10 and the
//! byte 2 at 0x13; the card's rect at 0x14, the mask's at 0x1C, the image's
//! at 0x24 (top, left, bottom, right); the packed sizes of the mask and the
//! image at 0x34 and 0x38; the packed mask, then the image, from 0x3C.

use xt_core::Pixels;

/// The IIGS's standard 640-mode colors, as QuickDraw II sets them: black,
/// red, green, white; black, blue, yellow, white; twice. Each is a word of
/// four bits each of red, green, and blue.
pub const STANDARD_640: [u16; 16] = [
    0x000, 0xF00, 0x0F0, 0xFFF, 0x000, 0x00F, 0xFF0, 0xFFF, 0x000, 0xF00, 0x0F0, 0xFFF, 0x000,
    0x00F, 0xFF0, 0xFFF,
];

/// QuickDraw's order: top, left, bottom, right.
#[derive(Clone, Copy, Debug)]
struct Rect {
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
}

fn word(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*b.get(at)?, *b.get(at + 1)?]))
}

fn long(b: &[u8], at: usize) -> Option<usize> {
    let s = b.get(at..at + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize)
}

fn rect(b: &[u8], at: usize) -> Option<Rect> {
    let n = |i: usize| word(b, at + i).map(|w| i32::from(w as i16));
    Some(Rect {
        top: n(0)?,
        left: n(2)?,
        bottom: n(4)?,
        right: n(6)?,
    })
}

/// One plane, mask or image: its rect, and its rows, which start at the
/// 8-pixel column at or left of the rect.
struct Plane {
    rect: Rect,
    left: i32,
    stride: usize,
    rows: Option<Vec<u8>>,
}

impl Plane {
    /// The 2-bit value at a card pixel: `outside` beyond its rect, `empty`
    /// inside a rect without data.
    fn get(&self, x: i32, y: i32, empty: u8, outside: u8) -> u8 {
        let r = self.rect;
        if x < r.left || x >= r.right || y < r.top || y >= r.bottom {
            return outside;
        }
        let Some(rows) = &self.rows else { return empty };
        let col = (x - self.left) as usize;
        let byte = rows
            .get((y - r.top) as usize * self.stride + col / 4)
            .copied()
            .unwrap_or(0);
        (byte >> (6 - 2 * (col % 4))) & 3
    }
}

/// A picture's pixels, and whether its mask has partial values (1 or 2),
/// which combine bit by bit in the IIGS and are shown here as opaque.
pub struct Picture {
    pub pixels: Pixels,
    pub partial_mask: bool,
}

/// A card's or background's picture from its whole BMAP block, in the
/// colors of `palette` (MHC-28). The error says what was wrong, for the
/// notes.
pub fn decode(block: &[u8], palette: &[u16; 16]) -> Result<Picture, String> {
    let short = || "its block is too short".to_string();
    if word(block, 0x10) != Some(4) || block.get(0x13) != Some(&2) {
        return Err(
            "it isn't in the one picture format HyperCard IIGS is known to write".to_string(),
        );
    }
    let card = rect(block, 0x14).ok_or_else(short)?;
    let (width, height) = (card.right - card.left, card.bottom - card.top);
    // The IIGS's screen is 640 by 200; a stack's cards are never bigger
    // than a few screens, so anything past that is a damaged block.
    if card.top != 0
        || card.left != 0
        || !(1..=2048).contains(&width)
        || !(1..=2048).contains(&height)
    {
        return Err(format!("its size, {width} by {height}, is impossible"));
    }
    let mask_rect = rect(block, 0x1C).ok_or_else(short)?;
    let image_rect = rect(block, 0x24).ok_or_else(short)?;
    let mask_size = long(block, 0x34).ok_or_else(short)?;
    let image_size = long(block, 0x38).ok_or_else(short)?;
    let mask_end = 0x3Cusize.checked_add(mask_size).ok_or_else(short)?;
    let image_end = mask_end.checked_add(image_size).ok_or_else(short)?;
    let mask = plane(
        mask_rect,
        card,
        block.get(0x3C..mask_end).ok_or_else(short)?,
    )?;
    let image = plane(
        image_rect,
        card,
        block.get(mask_end..image_end).ok_or_else(short)?,
    )?;

    let colors: Vec<[u8; 3]> = palette
        .iter()
        .map(|w| {
            [
                (w >> 8 & 15) as u8 * 17,
                (w >> 4 & 15) as u8 * 17,
                (w & 15) as u8 * 17,
            ]
        })
        .collect();
    let mut pixels = Pixels::new(width as usize, height as usize);
    let mut partial_mask = false;
    for y in 0..height {
        for x in 0..width {
            // A mask with a rect and no data covers all of it.
            let m = mask.get(x, y, 3, 0);
            if m == 0 {
                continue; // Clear: what is under it shows.
            }
            partial_mask |= m != 3;
            // Where the mask is partly set, white (3) shows through its
            // clear bits, as on a white card.
            let value = (image.get(x, y, 0, 3) & m) | (3 & !m);
            // In 640 mode the column picks the palette's quarter: columns
            // 0, 1, 2, and 3 of each four use colors 8, 12, 0, and 4 on.
            let index = ((x as usize + 2) % 4) * 4 + usize::from(value);
            let at = (y as usize * width as usize + x as usize) * 4;
            let [r, g, b] = colors[index];
            pixels.rgba[at..at + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    Ok(Picture {
        pixels,
        partial_mask,
    })
}

/// A plane from its rect and its packed rows; none when it has no data.
fn plane(r: Rect, card: Rect, data: &[u8]) -> Result<Plane, String> {
    if r.left < 0
        || r.top < 0
        || r.right > card.right
        || r.bottom > card.bottom
        || r.right < r.left
        || r.bottom < r.top
    {
        return Err("a layer's rectangle is outside the card".to_string());
    }
    let left = r.left / 8 * 8;
    let right = (r.right + 7) / 8 * 8;
    let stride = ((right - left) / 4) as usize;
    let height = (r.bottom - r.top) as usize;
    let rows = if data.is_empty() || stride == 0 || height == 0 {
        None
    } else {
        Some(unpack(data, stride, height)?)
    };
    Ok(Plane {
        rect: r,
        left,
        stride,
        rows,
    })
}

/// Reads the packed bytes in order, never past their end.
struct Input<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(n).filter(|&e| e <= self.data.len());
        let end = end.ok_or_else(|| "its packed rows end early".to_string())?;
        let s = &self.data[self.at..end];
        self.at = end;
        Ok(s)
    }

    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
}

/// The rows of a plane. Each row has a command: 0 its bytes as they are; 1
/// a word repeated across it; 2 to 5 packed (`packed_row`), then 3 as it
/// is, 4 or 5 combined (exclusive or) with the row before or the one before
/// that, and 2 as the last mode said; 16 and 17 a copy of the row before or
/// the one before that; 18 to 20 set the mode (none, the row before, the
/// one before that) and make no row; 33 to 79 say the next command makes
/// that many rows less 32. The row before the first is all ones.
fn unpack(data: &[u8], stride: usize, height: usize) -> Result<Vec<u8>, String> {
    let mut input = Input { data, at: 0 };
    let mut out = Vec::with_capacity(stride * height);
    let mut before = vec![0xFFu8; stride];
    let mut older = vec![0u8; stride];
    let mut mode = 0u8;
    let (mut repeat, mut op) = (0usize, 0u8);
    while out.len() < stride * height {
        if repeat > 0 {
            repeat -= 1;
        } else {
            op = input.byte()?;
            if (33..=79).contains(&op) {
                repeat = usize::from(op - 33);
                op = input.byte()?;
                if op >= 32 {
                    return Err("a repeated row command is itself a repeat".to_string());
                }
            }
        }
        let row = match op {
            0 => input.take(stride)?.to_vec(),
            1 => {
                let w = input.take(2)?;
                (0..stride).map(|i| w[i % 2]).collect()
            }
            2..=5 => {
                let mut row = packed_row(&mut input, stride)?;
                let with = if op == 2 { mode } else { op - 3 };
                let base = match with {
                    1 => Some(&before),
                    2 => Some(&older),
                    _ => None,
                };
                if let Some(base) = base {
                    for (b, a) in row.iter_mut().zip(base) {
                        *b ^= a;
                    }
                }
                row
            }
            16 => before.clone(),
            17 => older.clone(),
            18..=20 => {
                mode = op - 18;
                continue;
            }
            other => {
                return Err(format!(
                    "it has a row command libreXTalk doesn't know ({other})"
                ))
            }
        };
        out.extend_from_slice(&row);
        older = std::mem::replace(&mut before, row);
    }
    // Every byte is used, and no repeat is left: else it was misread.
    if input.at != data.len() || repeat > 0 {
        return Err("its packed rows don't end where its size says".to_string());
    }
    Ok(out)
}

/// One packed row. Each code: below 0x80, its low three bits of zero bytes,
/// then its high bits of bytes as they are; 0x80 to 0x9F, eight times its
/// low five bits of zero bytes; 0xA0 to 0xBF that many bytes as they are;
/// 0xC0 to 0xDF four times its low bits of one byte; 0xE0 and up four
/// times its low bits of a 4-byte pattern.
fn packed_row(input: &mut Input, stride: usize) -> Result<Vec<u8>, String> {
    let mut row = vec![0u8; stride];
    let mut x = 0;
    let past = || "a packed run goes past the end of its row".to_string();
    while x < stride {
        let code = input.byte()?;
        if code < 0x80 {
            let (zeros, literal) = (usize::from(code & 7), usize::from(code >> 3));
            if x + zeros + literal > stride {
                return Err(past());
            }
            x += zeros;
            row[x..x + literal].copy_from_slice(input.take(literal)?);
            x += literal;
            continue;
        }
        let n = usize::from(code & 31) * if code < 0xC0 { 8 } else { 4 };
        if x + n > stride {
            return Err(past());
        }
        match code {
            0x80..=0x9F => {}
            0xA0..=0xBF => row[x..x + n].copy_from_slice(input.take(n)?),
            0xC0..=0xDF => row[x..x + n].fill(input.byte()?),
            _ => {
                let pattern = input.take(4)?;
                for (i, b) in row[x..x + n].iter_mut().enumerate() {
                    *b = pattern[i % 4];
                }
            }
        }
        x += n;
    }
    Ok(row)
}
