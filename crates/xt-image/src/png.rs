//! PNG, read and written (IMG-1), from the PNG specification (W3C, second
//! edition, 2003): its chunks, its five row filters, Adam7 interlacing,
//! every color type and bit depth, and transparency from `tRNS`.
//! Animation (APNG's extra chunks) is skipped for now: the first picture is
//! read.

use xt_core::Pixels;

pub const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// The most pixels a picture may have, so a damaged or hostile file can't
/// ask for gigabytes: 16384 by 16384.
const MAX_PIXELS: usize = 1 << 28;

struct Header {
    width: usize,
    height: usize,
    depth: u8,
    color: u8,
    interlaced: bool,
}

impl Header {
    /// Samples a pixel has: gray, RGB, palette index, gray and alpha, RGBA.
    fn channels(&self) -> usize {
        match self.color {
            0 | 3 => 1,
            2 => 3,
            4 => 2,
            _ => 4,
        }
    }

    /// The bytes in one row of `width` pixels, after its filter byte.
    fn row_bytes(&self, width: usize) -> usize {
        (width * self.channels() * self.depth as usize).div_ceil(8)
    }
}

pub fn decode(bytes: &[u8]) -> Result<Pixels, String> {
    let bad = |why: &str| format!("This PNG can't be read: {why}");
    let mut at = SIGNATURE.len();
    let mut header = None;
    let mut palette: Vec<[u8; 3]> = Vec::new();
    let mut trns: Vec<u8> = Vec::new();
    let mut data = Vec::new();
    while at + 8 <= bytes.len() {
        let len = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap_or_default()) as usize;
        let kind = &bytes[at + 4..at + 8];
        let body = bytes
            .get(at + 8..at + 8 + len)
            .ok_or_else(|| bad("a chunk runs past the end"))?;
        match kind {
            b"IHDR" if body.len() >= 13 => {
                let num =
                    |i: usize| u32::from_be_bytes(body[i..i + 4].try_into().unwrap_or_default());
                let h = Header {
                    width: num(0) as usize,
                    height: num(4) as usize,
                    depth: body[8],
                    color: body[9],
                    interlaced: body[12] == 1,
                };
                let depth_ok = match h.color {
                    0 => matches!(h.depth, 1 | 2 | 4 | 8 | 16),
                    3 => matches!(h.depth, 1 | 2 | 4 | 8),
                    2 | 4 | 6 => matches!(h.depth, 8 | 16),
                    _ => false,
                };
                if !depth_ok {
                    return Err(bad("its color type or bit depth is unknown"));
                }
                if h.width == 0 || h.height == 0 || h.width.saturating_mul(h.height) > MAX_PIXELS {
                    return Err(bad("it is empty or too large"));
                }
                header = Some(h);
            }
            b"PLTE" => {
                palette = body
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|c| [c[0], c[1], c[2]])
                    .collect()
            }
            b"tRNS" => trns = body.to_vec(),
            b"IDAT" => data.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        // The chunk's length, kind, body, and CRC.
        at += 12 + len;
    }
    let h = header.ok_or_else(|| bad("it has no header"))?;
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&data)
        .map_err(|_| bad("its picture data is damaged"))?;
    let mut out = Pixels::new(h.width, h.height);
    // Each pass of Adam7 is a smaller picture of every so many pixels; a
    // picture that isn't interlaced is one pass of every pixel.
    const ADAM7: [(usize, usize, usize, usize); 7] = [
        (0, 0, 8, 8),
        (4, 0, 8, 8),
        (0, 4, 4, 8),
        (2, 0, 4, 4),
        (0, 2, 2, 4),
        (1, 0, 2, 2),
        (0, 1, 1, 2),
    ];
    let passes: &[(usize, usize, usize, usize)] = if h.interlaced {
        &ADAM7
    } else {
        &[(0, 0, 1, 1)]
    };
    let mut at = 0;
    for &(x0, y0, dx, dy) in passes {
        let w = (h.width + dx - 1 - x0) / dx;
        let rows = (h.height + dy - 1 - y0) / dy;
        if w == 0 || rows == 0 || x0 >= h.width || y0 >= h.height {
            continue;
        }
        let stride = h.row_bytes(w);
        let size = (stride + 1) * rows;
        let pass = raw
            .get(at..at + size)
            .ok_or_else(|| bad("its picture data is short"))?;
        at += size;
        let rows_data = unfilter(pass, stride, rows, bytes_per_pixel(&h))?;
        for (r, row) in rows_data.chunks_exact(stride).enumerate() {
            for c in 0..w {
                let rgba = pixel(&h, row, c, &palette, &trns);
                out.set(x0 + c * dx, y0 + r * dy, rgba);
            }
        }
    }
    Ok(out)
}

/// The filters look back this many bytes: one pixel, at least one byte.
fn bytes_per_pixel(h: &Header) -> usize {
    (h.channels() * h.depth as usize).div_ceil(8).max(1)
}

/// Undo each row's filter (PNG section 9): none, sub, up, average, Paeth.
fn unfilter(data: &[u8], stride: usize, rows: usize, bpp: usize) -> Result<Vec<u8>, String> {
    let mut out = vec![0u8; stride * rows];
    for r in 0..rows {
        let line = &data[r * (stride + 1)..(r + 1) * (stride + 1)];
        let (kind, src) = (line[0], &line[1..]);
        let (done, rest) = out.split_at_mut(r * stride);
        let prev = if r == 0 {
            None
        } else {
            Some(&done[(r - 1) * stride..])
        };
        let cur = &mut rest[..stride];
        for i in 0..stride {
            let a = if i >= bpp { cur[i - bpp] } else { 0 };
            let b = prev.map_or(0, |p| p[i]);
            let c = if i >= bpp {
                prev.map_or(0, |p| p[i - bpp])
            } else {
                0
            };
            let add = match kind {
                0 => 0,
                1 => a,
                2 => b,
                3 => ((a as u16 + b as u16) / 2) as u8,
                4 => paeth(a, b, c),
                _ => return Err("This PNG can't be read: a row's filter is unknown".to_string()),
            };
            cur[i] = src[i].wrapping_add(add);
        }
    }
    Ok(out)
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = a as i16 + b as i16 - c as i16;
    let (pa, pb, pc) = (
        (p - a as i16).abs(),
        (p - b as i16).abs(),
        (p - c as i16).abs(),
    );
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

/// Pixel `c` of an unfiltered row, as RGBA.
fn pixel(h: &Header, row: &[u8], c: usize, palette: &[[u8; 3]], trns: &[u8]) -> [u8; 4] {
    let d = h.depth as usize;
    // Sample `s` of the pixel, as it is stored (up to 16 bits).
    let raw = |s: usize| -> u16 {
        let i = c * h.channels() + s;
        match d {
            16 => u16::from_be_bytes([row[i * 2], row[i * 2 + 1]]),
            8 => row[i] as u16,
            _ => {
                let bit = i * d;
                ((row[bit / 8] >> (8 - d - bit % 8)) & ((1 << d) - 1) as u8) as u16
            }
        }
    };
    // As 8 bits: the high byte of 16, or scaled up from fewer.
    let to8 = |v: u16| -> u8 {
        match d {
            16 => (v >> 8) as u8,
            8 => v as u8,
            _ => (v as u32 * 255 / ((1u32 << d) - 1)) as u8,
        }
    };
    let trns16 = |i: usize| {
        trns.get(i * 2..i * 2 + 2)
            .map(|b| u16::from_be_bytes([b[0], b[1]]))
    };
    match h.color {
        0 => {
            let g = raw(0);
            let a = if trns16(0) == Some(g) { 0 } else { 255 };
            let g = to8(g);
            [g, g, g, a]
        }
        2 => {
            let (r, g, b) = (raw(0), raw(1), raw(2));
            let clear = trns16(0) == Some(r) && trns16(1) == Some(g) && trns16(2) == Some(b);
            [to8(r), to8(g), to8(b), if clear { 0 } else { 255 }]
        }
        3 => {
            let i = raw(0) as usize;
            let [r, g, b] = palette.get(i).copied().unwrap_or_default();
            [r, g, b, trns.get(i).copied().unwrap_or(255)]
        }
        4 => {
            let g = to8(raw(0));
            [g, g, g, to8(raw(1))]
        }
        _ => [to8(raw(0)), to8(raw(1)), to8(raw(2)), to8(raw(3))],
    }
}

/// Pixels as a PNG (IMG-2), in the smallest form that keeps every pixel:
/// a picture of 256 colors or fewer is saved with a palette, at 1, 2, 4,
/// or 8 bits a pixel, as the pictures of the 1-bit and 8-bit era were (a
/// black-and-white card picture stays 1 bit); else RGB when every pixel is
/// opaque, or RGBA.
pub fn encode(p: &Pixels) -> Vec<u8> {
    if let Some(png) = encode_indexed(p) {
        return png;
    }
    encode_true_color(p)
}

/// With a palette, if the picture has 256 colors or fewer. Rows are left
/// unfiltered, as the PNG specification advises for palettes (12.8).
pub fn encode_indexed(p: &Pixels) -> Option<Vec<u8>> {
    let mut colors: Vec<[u8; 4]> = Vec::new();
    let mut index = Vec::with_capacity(p.width * p.height);
    for px in p.rgba.as_chunks::<4>().0 {
        let px = [px[0], px[1], px[2], px[3]];
        // Recently found colors are near the end, so look from there.
        let i = match colors.iter().rposition(|c| *c == px) {
            Some(i) => i,
            None => {
                if colors.len() == 256 {
                    return None;
                }
                colors.push(px);
                colors.len() - 1
            }
        };
        index.push(i as u8);
    }
    let depth: usize = match colors.len() {
        0..=2 => 1,
        3..=4 => 2,
        5..=16 => 4,
        _ => 8,
    };
    let stride = (p.width * depth).div_ceil(8);
    let mut rows = Vec::with_capacity((stride + 1) * p.height);
    for row in index.chunks_exact(p.width) {
        rows.push(0);
        let mut packed = vec![0u8; stride];
        for (x, &i) in row.iter().enumerate() {
            let bit = x * depth;
            packed[bit / 8] |= i << (8 - depth - bit % 8);
        }
        rows.extend(packed);
    }
    let mut out = SIGNATURE.to_vec();
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend((p.width as u32).to_be_bytes());
    ihdr.extend((p.height as u32).to_be_bytes());
    ihdr.extend([depth as u8, 3, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    let plte: Vec<u8> = colors.iter().flat_map(|c| [c[0], c[1], c[2]]).collect();
    chunk(&mut out, b"PLTE", &plte);
    // Alphas only up to the last color that isn't opaque.
    if let Some(last) = colors.iter().rposition(|c| c[3] != 255) {
        let trns: Vec<u8> = colors[..=last].iter().map(|c| c[3]).collect();
        chunk(&mut out, b"tRNS", &trns);
    }
    chunk(
        &mut out,
        b"IDAT",
        &miniz_oxide::deflate::compress_to_vec_zlib(&rows, 6),
    );
    chunk(&mut out, b"IEND", &[]);
    Some(out)
}

/// RGB when every pixel is opaque, else RGBA, 8 bits, each row with the
/// filter that leaves the smallest sum, as the PNG specification suggests
/// (section 12.8), so files stay small.
fn encode_true_color(p: &Pixels) -> Vec<u8> {
    let opaque = p.rgba.as_chunks::<4>().0.iter().all(|px| px[3] == 255);
    let channels = if opaque { 3 } else { 4 };
    let stride = p.width * channels;
    let mut rows = Vec::with_capacity((stride + 1) * p.height);
    let mut prev = vec![0u8; stride];
    let mut cur = vec![0u8; stride];
    let mut trial = vec![0u8; stride];
    let mut best = vec![0u8; stride];
    for y in 0..p.height {
        for x in 0..p.width {
            let px = &p.rgba[(y * p.width + x) * 4..][..4];
            cur[x * channels..][..channels].copy_from_slice(&px[..channels]);
        }
        let mut best_kind = 0;
        let mut best_sum = u64::MAX;
        for kind in 0..5u8 {
            for i in 0..stride {
                let a = if i >= channels { cur[i - channels] } else { 0 };
                let b = prev[i];
                let c = if i >= channels { prev[i - channels] } else { 0 };
                let pred = match kind {
                    0 => 0,
                    1 => a,
                    2 => b,
                    3 => ((a as u16 + b as u16) / 2) as u8,
                    _ => paeth(a, b, c),
                };
                trial[i] = cur[i].wrapping_sub(pred);
            }
            // Small differences either side of zero compress best.
            let sum: u64 = trial.iter().map(|&v| (v as i8).unsigned_abs() as u64).sum();
            if sum < best_sum {
                best_sum = sum;
                best_kind = kind;
                best.copy_from_slice(&trial);
            }
        }
        rows.push(best_kind);
        rows.extend_from_slice(&best);
        std::mem::swap(&mut prev, &mut cur);
    }
    let mut out = SIGNATURE.to_vec();
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend((p.width as u32).to_be_bytes());
    ihdr.extend((p.height as u32).to_be_bytes());
    ihdr.extend([8, if opaque { 2 } else { 6 }, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(
        &mut out,
        b"IDAT",
        &miniz_oxide::deflate::compress_to_vec_zlib(&rows, 6),
    );
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
    out.extend((body.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(body);
    let crc = crc32(&out[start..]);
    out.extend(crc.to_be_bytes());
}

/// The CRC-32 PNG chunks end with (PNG section 5.5).
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Pixels {
        let mut p = Pixels::new(5, 3);
        for y in 0..3 {
            for x in 0..5 {
                p.set(
                    x,
                    y,
                    [
                        (x * 50) as u8,
                        (y * 100) as u8,
                        7,
                        if x == 4 { 0 } else { 255 },
                    ],
                );
            }
        }
        p
    }

    #[test]
    fn what_is_written_reads_back_the_same() {
        // IMG-1, IMG-2: with transparency (RGBA), and without (RGB).
        let p = sample();
        assert_eq!(decode(&encode_true_color(&p)).unwrap().rgba, p.rgba);
        let mut solid = sample();
        solid
            .rgba
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .for_each(|px| px[3] = 255);
        let png = encode_true_color(&solid);
        assert_eq!(png[25], 2, "opaque pixels are saved as RGB");
        assert_eq!(decode(&png).unwrap().rgba, solid.rgba);
        // 15 colors: a palette, 4 bits a pixel.
        let png = encode(&p);
        assert_eq!((png[24], png[25]), (4, 3));
        assert_eq!(decode(&png).unwrap().rgba, p.rgba);
    }

    #[test]
    fn black_and_white_stays_one_bit() {
        // IMG-2: a 1-bit picture, as HyperCard's were, 8 times smaller than
        // 8-bit indexes and 32 times smaller than RGBA before compression.
        let mut p = Pixels::new(64, 64);
        for y in 0..64 {
            for x in 0..64 {
                let on = (x + y) % 3 == 0;
                p.set(
                    x,
                    y,
                    if on {
                        [0, 0, 0, 255]
                    } else {
                        [255, 255, 255, 255]
                    },
                );
            }
        }
        let png = encode(&p);
        assert_eq!((png[24], png[25]), (1, 3), "1 bit, with a palette");
        assert_eq!(decode(&png).unwrap().rgba, p.rgba);
        assert!(png.len() < encode_true_color(&p).len());
        // 257 colors don't fit a palette.
        let mut many = Pixels::new(257, 1);
        for x in 0..257 {
            many.set(x, 0, [x as u8, (x / 256) as u8, 0, 255]);
        }
        assert!(encode_indexed(&many).is_none());
    }

    #[test]
    fn crc_matches_the_specification() {
        // The CRC of "IEND" with no body, as every PNG ends.
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
    }

    #[test]
    fn palette_and_low_bit_depths_are_read() {
        // A 4 by 1 picture, 2-bit palette indexes 0, 1, 2, 3; index 1 is
        // transparent through tRNS.
        let mut png = SIGNATURE.to_vec();
        let mut ihdr = Vec::new();
        ihdr.extend(4u32.to_be_bytes());
        ihdr.extend(1u32.to_be_bytes());
        ihdr.extend([2, 3, 0, 0, 0]);
        chunk(&mut png, b"IHDR", &ihdr);
        chunk(
            &mut png,
            b"PLTE",
            &[255, 0, 0, 0, 255, 0, 0, 0, 255, 9, 9, 9],
        );
        chunk(&mut png, b"tRNS", &[255, 0]);
        let rows = [0u8, 0b0001_1011];
        chunk(
            &mut png,
            b"IDAT",
            &miniz_oxide::deflate::compress_to_vec_zlib(&rows, 6),
        );
        chunk(&mut png, b"IEND", &[]);
        let p = decode(&png).unwrap();
        assert_eq!(
            p.rgba,
            vec![255, 0, 0, 255, 0, 255, 0, 0, 0, 0, 255, 255, 9, 9, 9, 255]
        );
    }

    #[test]
    fn interlaced_pictures_are_read() {
        // A 3 by 3 gray picture, interlaced: pass 1 has pixel (0,0), pass 4
        // (2,0), pass 5 (0,2) and (2,2), pass 6 (1,0) and (1,2), pass 7
        // row 1. Each pixel's value is 10 times its number, reading order.
        let mut png = SIGNATURE.to_vec();
        let mut ihdr = Vec::new();
        ihdr.extend(3u32.to_be_bytes());
        ihdr.extend(3u32.to_be_bytes());
        ihdr.extend([8, 0, 0, 0, 1]);
        chunk(&mut png, b"IHDR", &ihdr);
        let v = |x: usize, y: usize| ((y * 3 + x) * 10) as u8;
        let rows = [
            0,
            v(0, 0), // pass 1
            0,
            v(2, 0), // pass 4
            0,
            v(0, 2),
            v(2, 2), // pass 5
            0,
            v(1, 0), // pass 6, row 0
            0,
            v(1, 2), // pass 6, row 2
            0,
            v(0, 1),
            v(1, 1),
            v(2, 1), // pass 7
        ];
        chunk(
            &mut png,
            b"IDAT",
            &miniz_oxide::deflate::compress_to_vec_zlib(&rows, 6),
        );
        chunk(&mut png, b"IEND", &[]);
        let p = decode(&png).unwrap();
        let grays: Vec<u8> = p.rgba.as_chunks::<4>().0.iter().map(|px| px[0]).collect();
        assert_eq!(grays, (0..9).map(|i| i * 10).collect::<Vec<u8>>());
    }
}
