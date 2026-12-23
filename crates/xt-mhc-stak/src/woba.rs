//! Card and background pictures (MHC-14): HyperCard keeps each one in a
//! BMAP block, compressed in Bill Atkinson's own way, which Rebecca
//! Bettencourt worked out and named WOBA ("Wrath of Bill Atkinson").
//!
//! Written from the description in Pierre Lorenzi's HyperCardPreview
//! `StackFormat.md` ("Bitmap Block" and "Decompress a bitmap image", MIT,
//! commit bc91fae, read 2026-12-23), and checked against its decoder
//! `BitmapLoading.swift` (MIT, read for design): see CLEANROOM.md.
//!
//! A picture has two layers of one bit a pixel. Where the image's bit is
//! set the pixel is black; else where the mask's is set it is white; else
//! it is transparent, and what is under it shows. Each layer has its own
//! rectangle on the card. A layer with a rectangle and no data is all set
//! inside it; one with neither is all clear.

use xt_core::Pixels;

/// QuickDraw's order: top, left, bottom, right.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Rect {
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
}

impl Rect {
    fn read(b: &[u8], at: usize) -> Option<Rect> {
        let n = |i: usize| -> Option<i32> {
            let s = b.get(at + i..at + i + 2)?;
            Some(i32::from(i16::from_be_bytes([s[0], s[1]])))
        };
        Some(Rect {
            top: n(0)?,
            left: n(2)?,
            bottom: n(4)?,
            right: n(6)?,
        })
    }
    fn is_empty(&self) -> bool {
        self.bottom <= self.top || self.right <= self.left
    }
    fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

/// One layer, decoded: its bits, a row at a time, inside its rectangle
/// widened to whole 32-bit words, as HyperCard stored it.
struct Layer {
    /// The rectangle the layer covers on the card.
    rect: Rect,
    /// `None` when every pixel inside `rect` is set.
    bits: Option<Bits>,
}

struct Bits {
    left: i32,
    top: i32,
    row_bytes: usize,
    data: Vec<u8>,
}

impl Layer {
    fn get(&self, x: i32, y: i32) -> bool {
        if !self.rect.contains(x, y) {
            return false;
        }
        let Some(bits) = &self.bits else { return true };
        let (cx, cy) = ((x - bits.left) as usize, (y - bits.top) as usize);
        let byte = bits
            .data
            .get(cy * bits.row_bytes + cx / 8)
            .copied()
            .unwrap_or(0);
        byte & (0x80 >> (cx % 8)) != 0
    }
}

/// A card or background picture from its whole BMAP block, as pixels the
/// size of the card (MHC-14). The error says what was wrong, for the notes.
pub fn decode(block: &[u8]) -> Result<Pixels, String> {
    let short = || "its block is too short".to_string();
    let card = Rect::read(block, 0x18).ok_or_else(short)?;
    let mask_rect = Rect::read(block, 0x20).ok_or_else(short)?;
    let image_rect = Rect::read(block, 0x28).ok_or_else(short)?;
    let size = |at: usize| -> Option<usize> {
        let s = block.get(at..at + 4)?;
        Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]) as usize)
    };
    let mask_size = size(0x38).ok_or_else(short)?;
    let image_size = size(0x3C).ok_or_else(short)?;
    let (width, height) = (card.right - card.left, card.bottom - card.top);
    // A card is never bigger than HyperCard's largest, 1280 by 1280; a
    // bigger one is a damaged block, not a picture to fill memory with.
    if width <= 0 || height <= 0 || width > 4096 || height > 4096 {
        return Err(format!("its size, {width} by {height}, is impossible"));
    }
    let mask_end = 0x40usize.checked_add(mask_size).ok_or_else(short)?;
    let image_end = mask_end.checked_add(image_size).ok_or_else(short)?;
    let mask_data = block.get(0x40..mask_end).ok_or_else(short)?;
    let image_data = block.get(mask_end..image_end).ok_or_else(short)?;
    let mask = layer(mask_rect, mask_data)?;
    let image = layer(image_rect, image_data)?;

    let mut p = Pixels::new(width as usize, height as usize);
    for y in 0..height {
        for x in 0..width {
            let (cx, cy) = (x + card.left, y + card.top);
            let rgba = if image.get(cx, cy) {
                [0, 0, 0, 255]
            } else if mask.get(cx, cy) {
                [255, 255, 255, 255]
            } else {
                // Clear: the card's color, or the background's picture, shows.
                [255, 255, 255, 0]
            };
            let at = (y as usize * width as usize + x as usize) * 4;
            p.rgba[at..at + 4].copy_from_slice(&rgba);
        }
    }
    Ok(p)
}

/// A layer from its rectangle and its compressed data.
fn layer(rect: Rect, data: &[u8]) -> Result<Layer, String> {
    if rect.is_empty() {
        return Ok(Layer {
            rect: Rect::default(),
            bits: None,
        });
    }
    if data.is_empty() {
        return Ok(Layer { rect, bits: None });
    }
    // Rows start and end on whole 32-bit words.
    let left = rect.left.div_euclid(32) * 32;
    let right = (rect.right + 31).div_euclid(32) * 32;
    let row_bytes = ((right - left) / 8) as usize;
    let rows = (rect.bottom - rect.top) as usize;
    let data = unpack(data, row_bytes, rows)?;
    Ok(Layer {
        rect,
        bits: Some(Bits {
            left,
            top: rect.top,
            row_bytes,
            data,
        }),
    })
}

/// Undo the compression: `rows` rows of `row_bytes` bytes. The opcodes are
/// as `StackFormat.md` lists them.
fn unpack(data: &[u8], row_bytes: usize, rows: usize) -> Result<Vec<u8>, String> {
    let mut out = vec![0u8; row_bytes * rows];
    let mut at = 0;
    let mut next = || -> Result<u8, String> {
        let b = *data.get(at).ok_or("its data ends early")?;
        at += 1;
        Ok(b)
    };
    // The bytes 0x83 and 0x84 fill rows with, by the row's number modulo 8;
    // a gray pattern until 0x83 sets one.
    let mut pattern = [0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55];
    // How each finished row is changed (opcodes 0x88 to 0x8F): XORed with
    // itself shifted `dh` bits right, over and over, and with the row `dv`
    // above.
    let (mut dh, mut dv) = (0usize, 0usize);
    let mut y = 0;
    'rows: while y < rows {
        let row = y * row_bytes;
        let mut x = 0; // bytes written in this row
        let mut repeat = 1;
        // Put a byte at byte `x` of this row; past its end is dropped.
        let put = |out: &mut Vec<u8>, x: usize, b: u8| {
            if x < row_bytes {
                out[row + x] = b;
            }
        };
        while x < row_bytes {
            let op = next()?;
            match op {
                // `dz`: z zero bytes, then d bytes of data.
                0x00..=0x7F => {
                    let (d, z) = (usize::from(op >> 4), usize::from(op & 0x0F));
                    let mut bytes = Vec::with_capacity(d);
                    for _ in 0..d {
                        bytes.push(next()?);
                    }
                    for _ in 0..repeat {
                        x += z;
                        for b in &bytes {
                            put(&mut out, x, *b);
                            x += 1;
                        }
                    }
                    repeat = 1;
                }
                // Whole rows, `repeat` of them, not changed by dh and dv.
                0x80..=0x86 => {
                    let mut fill = vec![0u8; row_bytes];
                    match op {
                        0x80 => {
                            for b in fill.iter_mut() {
                                *b = next()?;
                            }
                        }
                        0x82 => fill.fill(0xFF),
                        0x83 => {
                            let b = next()?;
                            pattern[y % 8] = b;
                            fill.fill(b);
                        }
                        _ => {}
                    }
                    for _ in 0..repeat {
                        if y >= rows {
                            break;
                        }
                        let start = y * row_bytes;
                        match op {
                            0x84 => out[start..start + row_bytes].fill(pattern[y % 8]),
                            0x85 if y >= 1 => out.copy_within(start - row_bytes..start, start),
                            0x86 if y >= 2 => {
                                out.copy_within(start - 2 * row_bytes..start - row_bytes, start)
                            }
                            0x85 | 0x86 | 0x81 => {}
                            _ => out[start..start + row_bytes].copy_from_slice(&fill),
                        }
                        y += 1;
                    }
                    continue 'rows;
                }
                0x87 => return Err(format!("it uses an unknown code, {op:#04x}")),
                0x88..=0x8F => {
                    (dh, dv) = match op {
                        0x88 => (16, 0),
                        0x89 => (0, 0),
                        0x8A => (0, 1),
                        0x8B => (0, 2),
                        0x8C => (1, 0),
                        0x8D => (1, 1),
                        0x8E => (2, 2),
                        _ => (8, 0),
                    };
                }
                0x90..=0x9F => return Err(format!("it uses an unknown code, {op:#04x}")),
                0xA0..=0xBF => repeat = usize::from(op & 0x1F),
                // d times 8 bytes of data.
                0xC0..=0xDF => {
                    let n = usize::from(op & 0x1F) * 8;
                    let mut bytes = Vec::with_capacity(n);
                    for _ in 0..n {
                        bytes.push(next()?);
                    }
                    for _ in 0..repeat {
                        for b in &bytes {
                            put(&mut out, x, *b);
                            x += 1;
                        }
                    }
                    repeat = 1;
                }
                // z times 16 bytes of zeros.
                0xE0..=0xFF => {
                    x += usize::from(op & 0x1F) * 16 * repeat;
                    repeat = 1;
                }
            }
        }
        // The row is done: change it as dh and dv say.
        if dh != 0 {
            // XOR with itself shifted dh, 2dh, 3dh ... bits right: each bit
            // becomes the XOR of itself and the bit dh to its left, already
            // changed, left to right.
            for bit in dh..row_bytes * 8 {
                let from = bit - dh;
                if out[row + from / 8] & (0x80 >> (from % 8)) != 0 {
                    out[row + bit / 8] ^= 0x80 >> (bit % 8);
                }
            }
        }
        if dv != 0 && y >= dv {
            for i in 0..row_bytes {
                out[row + i] ^= out[row - dv * row_bytes + i];
            }
        }
        y += 1;
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A BMAP block for a card of `w` by `h`, with these layers.
    pub fn block(w: i16, h: i16, mask: ([i16; 4], &[u8]), image: ([i16; 4], &[u8])) -> Vec<u8> {
        let mut b = vec![0u8; 0x18];
        for side in [0, 0, h, w].into_iter().chain(mask.0).chain(image.0) {
            b.extend(side.to_be_bytes());
        }
        b.extend([0u8; 8]);
        b.extend((mask.1.len() as u32).to_be_bytes());
        b.extend((image.1.len() as u32).to_be_bytes());
        b.extend(mask.1);
        b.extend(image.1);
        b
    }

    fn px(p: &Pixels, x: usize, y: usize) -> [u8; 4] {
        let at = (y * p.width + x) * 4;
        p.rgba[at..at + 4].try_into().unwrap()
    }
    const BLACK: [u8; 4] = [0, 0, 0, 255];
    const WHITE: [u8; 4] = [255, 255, 255, 255];
    const CLEAR: [u8; 4] = [255, 255, 255, 0];

    #[test]
    fn mhc_14_black_white_and_clear() {
        // The mask: a rectangle with no data, all white; the image: one row
        // of 0x80 data (4 bytes, 32 pixels), then a black row.
        let image = [0x80, 0xF0, 0, 0, 0x01, 0x82];
        let p = decode(&block(64, 4, ([0, 0, 3, 40], &[]), ([0, 0, 2, 32], &image))).unwrap();
        assert_eq!((p.width, p.height), (64, 4));
        assert_eq!(px(&p, 0, 0), BLACK);
        assert_eq!(px(&p, 4, 0), WHITE); // mask only
        assert_eq!(px(&p, 31, 0), BLACK); // the 0x01 byte's last bit
        assert_eq!(px(&p, 10, 1), BLACK); // the black row
        assert_eq!(px(&p, 39, 2), WHITE);
        assert_eq!(px(&p, 40, 2), CLEAR); // outside both
        assert_eq!(px(&p, 0, 3), CLEAR);
    }

    #[test]
    fn mhc_14_data_zeros_repeats_and_patterns() {
        // Rows of 8 bytes (a rectangle 64 wide). Row 0: `21` = 1 zero byte
        // then 2 data bytes ... `E0`-codes and repeats fill the rest.
        let image = [
            0x21, 0xFF, 0x0F, // row 0: 00 FF 0F, then
            0x05, // 5 zero bytes: the row is 8 bytes
            0xA2, 0x83, 0x3C, // rows 1 and 2: 3C, the pattern for rows 1..
            0x84, // row 3: the pattern for 3 is still gray: 0x55
            0x85, // row 4: a copy of row 3
            0xC1, 1, 2, 3, 4, 5, 6, 7, 8, // row 5: eight data bytes
        ];
        let p = decode(&block(64, 6, ([0, 0, 0, 0], &[]), ([0, 0, 6, 64], &image))).unwrap();
        let byte = |y: usize, i: usize| -> u8 {
            (0..8).fold(0, |b, bit| {
                b << 1 | u8::from(px(&p, i * 8 + bit, y) == BLACK)
            })
        };
        assert_eq!(
            (byte(0, 0), byte(0, 1), byte(0, 2), byte(0, 7)),
            (0, 0xFF, 0x0F, 0)
        );
        assert_eq!((byte(1, 0), byte(2, 5)), (0x3C, 0x3C));
        assert_eq!((byte(3, 0), byte(4, 3)), (0x55, 0x55));
        assert_eq!((byte(5, 0), byte(5, 7)), (1, 8));
        // No mask, so what isn't black is clear.
        assert_eq!(px(&p, 0, 0), CLEAR);
    }

    #[test]
    fn mhc_14_rows_are_changed_by_dh_and_dv() {
        // dh 8: each byte is XORed with the bytes to its left, so one
        // 0xFF byte fills the row. dv 1 (0x8A): each row XORed with the one
        // above.
        let image = [
            0x8F, 0x10, 0xFF, 0x07, // dh 8, then one data byte and 7 zeros
            0x8A, 0x08, // dv 1 and dh 0; then 8 zero bytes: a copy of row 0
        ];
        let p = decode(&block(64, 2, ([0, 0, 0, 0], &[]), ([0, 0, 2, 64], &image))).unwrap();
        assert!((0..64).all(|x| px(&p, x, 0) == BLACK), "dh fills the row");
        assert!((0..64).all(|x| px(&p, x, 1) == BLACK), "dv copies it");
    }

    #[test]
    fn mhc_14_a_damaged_picture_is_an_error_not_a_guess() {
        let image = [0x80, 0xFF]; // a whole row promised, one byte given
        let err = decode(&block(32, 1, ([0, 0, 0, 0], &[]), ([0, 0, 1, 32], &image)));
        assert!(err.unwrap_err().contains("ends early"));
        assert!(decode(&[0; 0x20]).is_err());
        let huge = block(i16::MAX, i16::MAX, ([0, 0, 0, 0], &[]), ([0, 0, 0, 0], &[]));
        assert!(decode(&huge).unwrap_err().contains("impossible"));
    }
}
