//! JPEG files: read with `zune-jpeg`, and written here as the baseline form
//! of the standard (ITU-T T.81, 1992), with the example tables of its
//! Annex K (IMG-5).

use xt_core::Pixels;

#[cfg(feature = "jpeg")]
/// The pixels, turned as the file's orientation says, as browsers show them.
pub fn decode(bytes: &[u8]) -> Result<Pixels, String> {
    use zune_jpeg::zune_core::bytestream::ZCursor;
    use zune_jpeg::zune_core::colorspace::ColorSpace;
    use zune_jpeg::zune_core::options::DecoderOptions;
    let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut decoder = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    let rgb = decoder
        .decode()
        .map_err(|e| format!("This JPEG picture can't be read: {e:?}"))?;
    let info = decoder.info().ok_or("This JPEG picture has no size")?;
    let mut p = Pixels::new(info.width.into(), info.height.into());
    if rgb.len() != p.width * p.height * 3 {
        return Err("This JPEG picture's colors can't be read".to_string());
    }
    for (px, c) in p
        .rgba
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(rgb.as_chunks::<3>().0)
    {
        *px = [c[0], c[1], c[2], 255];
    }
    Ok(upright(p, orientation(bytes)))
}

#[cfg(feature = "jpeg")]
/// Cameras keep a turned photo as it was taken, and say how to turn it:
/// 1 is upright, 2 to 8 the other ways to flip and turn (TIFF 6.0).
fn upright(p: Pixels, orientation: u16) -> Pixels {
    let turned = |degrees: f64| p.turned(degrees, p.turned_size(degrees));
    match orientation {
        2 => p.flipped(true),
        3 => turned(180.0),
        4 => p.flipped(false),
        5 => turned(-90.0).flipped(true),
        6 => turned(-90.0),
        7 => turned(90.0).flipped(true),
        8 => turned(90.0),
        _ => p,
    }
}

/// The orientation in the file's Exif part, or 1.
pub fn orientation(bytes: &[u8]) -> u16 {
    find_orientation(bytes).unwrap_or(1)
}

fn find_orientation(bytes: &[u8]) -> Option<u16> {
    let mut at = 2;
    let exif = loop {
        let &[0xFF, marker, a, b] = bytes.get(at..at + 4)? else {
            return None;
        };
        let length = usize::from(u16::from_be_bytes([a, b]));
        let part = bytes.get(at + 4..at + 2 + length)?;
        match marker {
            0xE1 if part.starts_with(b"Exif\0\0") => break &part[6..],
            // The picture itself begins: there was none.
            0xDA => return None,
            _ => at += 2 + length,
        }
    };
    // A small TIFF file: its byte order, then a list of 12-byte entries.
    let little = exif.starts_with(b"II");
    let two = |i: usize| -> Option<u16> {
        let b = exif.get(i..i + 2)?.try_into().ok()?;
        Some(if little {
            u16::from_le_bytes(b)
        } else {
            u16::from_be_bytes(b)
        })
    };
    let four = |i: usize| -> Option<usize> {
        let (a, b) = (usize::from(two(i)?), usize::from(two(i + 2)?));
        Some(if little { b << 16 | a } else { a << 16 | b })
    };
    let list = four(4)?;
    let entries = usize::from(two(list)?);
    (0..entries)
        .map(|i| list + 2 + i * 12)
        .find(|&e| two(e) == Some(0x0112))
        .and_then(|e| two(e + 8))
}

/// How much each frequency is rounded, for brightness and for color
/// (T.81, tables K.1 and K.2), a row at a time.
#[rustfmt::skip]
const ROUNDING: [[u16; 64]; 2] = [
    [
        16, 11, 10, 16, 24, 40, 51, 61,
        12, 12, 14, 19, 26, 58, 60, 55,
        14, 13, 16, 24, 40, 57, 69, 56,
        14, 17, 22, 29, 51, 87, 80, 62,
        18, 22, 37, 56, 68, 109, 103, 77,
        24, 35, 55, 64, 81, 104, 113, 92,
        49, 64, 78, 87, 103, 121, 120, 101,
        72, 92, 95, 98, 112, 100, 103, 99,
    ],
    [
        17, 18, 24, 47, 99, 99, 99, 99,
        18, 21, 26, 66, 99, 99, 99, 99,
        24, 26, 56, 99, 99, 99, 99, 99,
        47, 66, 99, 99, 99, 99, 99, 99,
        99, 99, 99, 99, 99, 99, 99, 99,
        99, 99, 99, 99, 99, 99, 99, 99,
        99, 99, 99, 99, 99, 99, 99, 99,
        99, 99, 99, 99, 99, 99, 99, 99,
    ],
];

/// The order frequencies are written in: from corner to corner.
#[rustfmt::skip]
const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5,
    12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28,
    35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51,
    58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

/// Huffman codes (T.81, tables K.3 to K.6): how many have each length from
/// 1 to 16 bits, and what they stand for, shortest first.
type Codes = ([u8; 16], &'static [u8]);

const FIRST: [Codes; 2] = [
    (
        [0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0],
        &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
    ),
    (
        [0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0],
        &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
    ),
];

#[rustfmt::skip]
const REST: [Codes; 2] = [
    (
        [0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 125],
        &[
            0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07,
            0x22, 0x71, 0x14, 0x32, 0x81, 0x91, 0xA1, 0x08, 0x23, 0x42, 0xB1, 0xC1, 0x15, 0x52, 0xD1, 0xF0,
            0x24, 0x33, 0x62, 0x72, 0x82, 0x09, 0x0A, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x25, 0x26, 0x27, 0x28,
            0x29, 0x2A, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49,
            0x4A, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69,
            0x6A, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89,
            0x8A, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7,
            0xA8, 0xA9, 0xAA, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xC2, 0xC3, 0xC4, 0xC5,
            0xC6, 0xC7, 0xC8, 0xC9, 0xCA, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8, 0xD9, 0xDA, 0xE1, 0xE2,
            0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8,
            0xF9, 0xFA,
        ],
    ),
    (
        [0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 119],
        &[
            0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31, 0x06, 0x12, 0x41, 0x51, 0x07, 0x61, 0x71,
            0x13, 0x22, 0x32, 0x81, 0x08, 0x14, 0x42, 0x91, 0xA1, 0xB1, 0xC1, 0x09, 0x23, 0x33, 0x52, 0xF0,
            0x15, 0x62, 0x72, 0xD1, 0x0A, 0x16, 0x24, 0x34, 0xE1, 0x25, 0xF1, 0x17, 0x18, 0x19, 0x1A, 0x26,
            0x27, 0x28, 0x29, 0x2A, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48,
            0x49, 0x4A, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68,
            0x69, 0x6A, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87,
            0x88, 0x89, 0x8A, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0xA2, 0xA3, 0xA4, 0xA5,
            0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xC2, 0xC3,
            0xC4, 0xC5, 0xC6, 0xC7, 0xC8, 0xC9, 0xCA, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8, 0xD9, 0xDA,
            0xE2, 0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8,
            0xF9, 0xFA,
        ],
    ),
];

/// Each value's code and its length in bits.
fn code_table((counts, values): &Codes) -> [(u32, u32); 256] {
    let mut table = [(0, 0); 256];
    let (mut code, mut next) = (0, values.iter());
    for (length, count) in (1..).zip(counts) {
        for value in next.by_ref().take((*count).into()) {
            table[usize::from(*value)] = (code, length);
            code += 1;
        }
        code <<= 1;
    }
    table
}

/// Bits, gathered into bytes; a byte of all ones is followed by a zero, so
/// it isn't taken for a marker.
#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    held: u32,
    count: u32,
}

impl Bits {
    fn put(&mut self, (code, length): (u32, u32)) {
        self.held = self.held << length | code;
        self.count += length;
        while self.count >= 8 {
            self.count -= 8;
            let byte = (self.held >> self.count) as u8;
            self.out.push(byte);
            if byte == 0xFF {
                self.out.push(0);
            }
            self.held &= (1 << self.count) - 1;
        }
    }

    /// A number: the code for how many bits it has (after `zeros` zeros),
    /// then those bits, one less for a negative number.
    fn number(&mut self, table: &[(u32, u32); 256], zeros: usize, n: i32) {
        let length = 32 - n.unsigned_abs().leading_zeros();
        self.put(table[zeros << 4 | length as usize]);
        let bits = if n < 0 { n - 1 } else { n } as u32;
        self.put((bits & ((1 << length) - 1), length));
    }
}

/// A picture as a JPEG file, with a quality from 1 to 100. JPEG has no clear
/// pixels: they go on white, as OpenXTalk does (observed in OXT-Beyond,
/// 2026-12-19).
pub fn encode(p: &Pixels, quality: u32) -> Result<Vec<u8>, String> {
    let side = |n: usize| {
        let n = u16::try_from(n).ok().filter(|n| *n > 0);
        n.ok_or_else(|| "a JPEG picture is from 1 to 65535 pixels on each side".to_string())
    };
    let (width, height) = (side(p.width)?, side(p.height)?);
    // The usual scale: 50 is the tables as they are, 100 rounds nothing off.
    let q = quality.clamp(1, 100);
    let scale = if q < 50 { 5000 / q } else { 200 - 2 * q };
    let rounding =
        ROUNDING.map(|t| t.map(|n| ((u32::from(n) * scale + 50) / 100).clamp(1, 255) as u8));

    let mut out = vec![0xFF, 0xD8];
    let mut part = |marker: u8, data: &[u8]| {
        out.extend([0xFF, marker]);
        out.extend((data.len() as u16 + 2).to_be_bytes());
        out.extend(data);
    };
    part(0xE0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
    for (i, table) in (0..).zip(&rounding) {
        let mut data = vec![i];
        data.extend(ZIGZAG.map(|z| table[z]));
        part(0xDB, &data);
    }
    let [h1, h2] = height.to_be_bytes();
    let [w1, w2] = width.to_be_bytes();
    // Brightness, then two of color, all at full size so thin colored lines
    // stay clean.
    part(
        0xC0,
        &[8, h1, h2, w1, w2, 3, 1, 0x11, 0, 2, 0x11, 1, 3, 0x11, 1],
    );
    for (class, tables) in [(0, &FIRST), (0x10, &REST)] {
        for (i, (counts, values)) in (0..).zip(tables) {
            let mut data = vec![class | i];
            data.extend(counts);
            data.extend(*values);
            part(0xC4, &data);
        }
    }
    part(0xDA, &[3, 1, 0, 2, 0x11, 3, 0x11, 0, 63, 0]);

    let first = [code_table(&FIRST[0]), code_table(&FIRST[1])];
    let rest = [code_table(&REST[0]), code_table(&REST[1])];
    let waves = waves();
    let mut bits = Bits::default();
    let mut last = [0; 3];
    for top in (0..p.height).step_by(8) {
        for left in (0..p.width).step_by(8) {
            let mut block = [[0.0f32; 64]; 3];
            for i in 0..64 {
                // Past the edge, the last pixel again.
                let x = (left + i % 8).min(p.width - 1);
                let y = (top + i / 8).min(p.height - 1);
                let [r, g, b, a] = p.get(x, y).map(f32::from);
                let [r, g, b] = [r, g, b].map(|c| (c * a + 255.0 * (255.0 - a)) / 255.0);
                // JFIF 1.02's brightness and two color differences.
                block[0][i] = 0.299 * r + 0.587 * g + 0.114 * b - 128.0;
                block[1][i] = -0.168_736 * r - 0.331_264 * g + 0.5 * b;
                block[2][i] = 0.5 * r - 0.418_688 * g - 0.081_312 * b;
            }
            for (c, block) in block.iter().enumerate() {
                let kind = c.min(1);
                let found = frequencies(block, &waves);
                let at = |i: usize| {
                    let z = ZIGZAG[i];
                    (found[z] / f32::from(rounding[kind][z])).round() as i32
                };
                let average = at(0);
                bits.number(&first[kind], 0, average - last[c]);
                last[c] = average;
                let mut zeros = 0;
                for n in (1..64).map(at) {
                    if n == 0 {
                        zeros += 1;
                        continue;
                    }
                    while zeros > 15 {
                        bits.put(rest[kind][0xF0]);
                        zeros -= 16;
                    }
                    // The tables go to 10 bits.
                    bits.number(&rest[kind], zeros, n.clamp(-1023, 1023));
                    zeros = 0;
                }
                if zeros > 0 {
                    bits.put(rest[kind][0]);
                }
            }
        }
    }
    // The last byte is filled with ones.
    bits.put((0x7F, 7));
    out.extend(bits.out);
    out.extend([0xFF, 0xD9]);
    Ok(out)
}

/// The cosine waves a block is measured against, by frequency and place.
fn waves() -> [[f32; 8]; 8] {
    std::array::from_fn(|u| {
        std::array::from_fn(|x| {
            let wave = ((2 * x + 1) as f32 * u as f32 * std::f32::consts::PI / 16.0).cos();
            let size = if u == 0 { 0.125f32.sqrt() } else { 0.5 };
            size * wave
        })
    })
}

/// How much of each frequency is in a block of 8 by 8 (T.81, A.3.3): its
/// rows first, then the columns of that.
fn frequencies(block: &[f32; 64], waves: &[[f32; 8]; 8]) -> [f32; 64] {
    let pass = |from: &[f32; 64]| -> [f32; 64] {
        // Turned over as it goes, so the second pass does the columns.
        std::array::from_fn(|i| {
            let (u, row) = (i / 8, i % 8);
            (0..8).map(|x| from[row * 8 + x] * waves[u][x]).sum()
        })
    };
    pass(&pass(block))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(width: usize, height: usize) -> Pixels {
        let mut p = Pixels::new(width, height);
        for y in 0..height {
            for x in 0..width {
                let c = [(x * 9) as u8, (y * 11) as u8, (255 - x * 5) as u8, 255];
                p.set(x, y, c);
            }
        }
        p
    }

    fn most_off(a: &Pixels, b: &Pixels) -> u8 {
        let pairs = a.rgba.iter().zip(&b.rgba);
        pairs.map(|(a, b)| a.abs_diff(*b)).max().unwrap()
    }

    #[test]
    fn a_picture_reads_back_nearly_as_it_was() {
        // Sizes that end inside a block, too.
        for (w, h) in [(1, 1), (8, 8), (23, 17), (24, 9)] {
            let p = picture(w, h);
            let file = encode(&p, 100).unwrap();
            assert_eq!(crate::formats::size(&file), Some((w, h)));
            let back = decode(&file).unwrap();
            assert_eq!((back.width, back.height), (w, h));
            assert!(most_off(&p, &back) <= 3, "{w} by {h}");
        }
        let p = picture(24, 20);
        let sizes = [10, 50, 90, 100].map(|q| encode(&p, q).unwrap().len());
        assert!(sizes.is_sorted(), "{sizes:?}");
        assert!(encode(&Pixels::new(70000, 1), 100).is_err());
    }

    #[test]
    fn hard_edges_at_every_quality_make_a_file_that_reads() {
        // Checks of black and white give the largest numbers there are.
        let mut p = Pixels::new(32, 32);
        for i in 0..1024 {
            let on = (i % 32 + i / 32) % 2 == 0 || i % 7 == 0;
            p.set(i % 32, i / 32, if on { [255; 4] } else { [0, 0, 0, 255] });
        }
        for q in [1, 25, 75, 100] {
            assert!(decode(&encode(&p, q).unwrap()).is_ok(), "{q}");
        }
        assert!(most_off(&p, &decode(&encode(&p, 100).unwrap()).unwrap()) <= 4);
    }

    #[test]
    fn clear_pixels_go_on_white() {
        let back = decode(&encode(&Pixels::new(8, 8), 100).unwrap()).unwrap();
        assert_eq!(back.get(4, 4), [255; 4]);
    }

    /// An Exif part that gives this orientation, in either byte order.
    fn with_orientation(file: &[u8], value: u8, little: bool) -> Vec<u8> {
        let tiff: &[u8] = if little {
            &[
                b'I', b'I', 42, 0, 8, 0, 0, 0, 1, 0, 0x12, 1, 3, 0, 1, 0, 0, 0, value, 0, 0, 0,
            ]
        } else {
            &[
                b'M', b'M', 0, 42, 0, 0, 0, 8, 0, 1, 1, 0x12, 0, 3, 0, 0, 0, 1, 0, value, 0, 0,
            ]
        };
        let mut out = file[..2].to_vec();
        out.extend([0xFF, 0xE1, 0, tiff.len() as u8 + 8]);
        out.extend(b"Exif\0\0");
        out.extend(tiff);
        out.extend(&file[2..]);
        out
    }

    #[test]
    fn a_photo_is_turned_as_its_file_says() {
        // Red at the stored top left, the rest blue: where it ends up.
        let mut p = Pixels::new(16, 8);
        for i in 0..128 {
            let red = i % 16 < 8 && i / 16 < 4;
            p.set(
                i % 16,
                i / 16,
                if red {
                    [255, 0, 0, 255]
                } else {
                    [0, 0, 255, 255]
                },
            );
        }
        let file = encode(&p, 100).unwrap();
        let corners = [
            (1, (16, 8), (1, 1)),
            (2, (16, 8), (14, 1)),
            (3, (16, 8), (14, 6)),
            (4, (16, 8), (1, 6)),
            (5, (8, 16), (1, 1)),
            (6, (8, 16), (6, 1)),
            (7, (8, 16), (6, 14)),
            (8, (8, 16), (1, 14)),
        ];
        for (value, size, (x, y)) in corners {
            for little in [true, false] {
                let file = with_orientation(&file, value, little);
                assert_eq!(crate::formats::size(&file), Some(size), "{value}");
                let back = decode(&file).unwrap();
                assert_eq!((back.width, back.height), size, "{value}");
                assert!(back.get(x, y)[0] > 200, "{value}");
                let (w, h) = size;
                assert!(back.get(w - 1 - x, h - 1 - y)[2] > 200, "{value}");
            }
        }
        for end in 0..60 {
            orientation(&with_orientation(&file, 6, true)[..end]);
        }
    }
}
