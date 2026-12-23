//! The simple picture files: BMP, and the portable formats PBM, PGM, and
//! PPM (IMG-5), which `export` writes when no format is named. And how
//! large any picture is, read from the start of its file, so `import` can
//! make an image of its size without decoding it (the page draws GIF, JPEG,
//! and WebP itself; QuickDraw pictures, IMG-22, are read in pict.rs).
//! Written from the formats' published descriptions.

use xt_core::Pixels;

/// The name of a picture file's format, from its first bytes.
pub fn kind(bytes: &[u8]) -> Option<&'static str> {
    let pnm = bytes.len() > 2 && bytes[0] == b'P' && bytes[2].is_ascii_whitespace();
    match bytes {
        b if b.starts_with(crate::png::SIGNATURE) => Some("png"),
        b if b.starts_with(b"GIF8") => Some("gif"),
        [0xFF, 0xD8, 0xFF, ..] => Some("jpeg"),
        b if b.starts_with(b"BM") => Some("bmp"),
        b if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP") => Some("webp"),
        b if pnm && (b'1'..=b'6').contains(&b[1]) => Some("paint"),
        // Last, as it has no signature of its own: a QuickDraw picture
        // (IMG-22), with its file's 512-byte header or without one, or
        // in a MacBinary, AppleSingle, or BinHex file.
        b if crate::pict::find(b).is_some() => Some("pict"),
        _ => None,
    }
}

/// A picture's width and height in pixels, as its file says.
pub fn size(bytes: &[u8]) -> Option<(usize, usize)> {
    let be16 = |i: usize| Some(u16::from_be_bytes(bytes.get(i..i + 2)?.try_into().ok()?) as usize);
    let le16 = |i: usize| Some(u16::from_le_bytes(bytes.get(i..i + 2)?.try_into().ok()?) as usize);
    let le24 = |i: usize| Some(le16(i)? | (*bytes.get(i + 2)? as usize) << 16);
    let be32 = |i: usize| Some(u32::from_be_bytes(bytes.get(i..i + 4)?.try_into().ok()?) as usize);
    match kind(bytes)? {
        "png" => Some((be32(16)?, be32(20)?)),
        "gif" => Some((le16(6)?, le16(8)?)),
        "bmp" => {
            let side = |i| Some(le32(bytes, i)?.unsigned_abs() as usize);
            Some((side(18)?, side(22)?))
        }
        "pict" => crate::pict::size(bytes),
        "paint" => {
            let mut at = 2;
            Some((number(bytes, &mut at)?, number(bytes, &mut at)?))
        }
        "webp" => match bytes.get(12..16)? {
            b"VP8X" => Some((le24(24)? + 1, le24(27)? + 1)),
            b"VP8 " => Some((le16(26)? & 0x3FFF, le16(28)? & 0x3FFF)),
            b"VP8L" => {
                let bits = le32(bytes, 21)? as u32 as usize;
                Some(((bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1))
            }
            _ => None,
        },
        // JPEG: from marker to marker, to the one that starts the frame.
        _ => {
            let mut at = 2;
            loop {
                while *bytes.get(at)? == 0xFF && *bytes.get(at + 1)? == 0xFF {
                    at += 1; // filling between markers
                }
                if *bytes.get(at)? != 0xFF {
                    return None;
                }
                match *bytes.get(at + 1)? {
                    // C4, C8, and CC are tables, not frames.
                    0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => {
                        let (w, h) = (be16(at + 7)?, be16(at + 5)?);
                        // 5 to 8 lie on their side (as browsers show them).
                        let on_side = crate::jpeg::orientation(bytes) >= 5;
                        return Some(if on_side { (h, w) } else { (w, h) });
                    }
                    0x01 | 0xD0..=0xD8 => at += 2,
                    _ => at += 2 + be16(at + 2)?,
                }
            }
        }
    }
}

fn le32(bytes: &[u8], i: usize) -> Option<i32> {
    Some(i32::from_le_bytes(bytes.get(i..i + 4)?.try_into().ok()?))
}

/// The next number in a portable file's text, past spaces and `#` comments.
fn number(bytes: &[u8], at: &mut usize) -> Option<usize> {
    loop {
        match *bytes.get(*at)? {
            b'#' => {
                while *bytes.get(*at)? != b'\n' {
                    *at += 1;
                }
            }
            c if c.is_ascii_whitespace() => *at += 1,
            c if c.is_ascii_digit() => break,
            _ => return None,
        }
    }
    let mut n: usize = 0;
    while let Some(c) = bytes.get(*at).filter(|c| c.is_ascii_digit()) {
        n = n.checked_mul(10)?.checked_add((c - b'0') as usize)?;
        *at += 1;
    }
    Some(n)
}

/// The most pixels a file may claim: 2 GB of them decoded. A short file
/// that claims more is broken, or meant to fill the memory.
const MOST: usize = 1 << 29;

/// A portable file's pixels: P1 to P3 are text, P4 to P6 bytes; bits,
/// grays, or colors. 1 is black in a bitmap.
pub fn decode_paint(bytes: &[u8]) -> Result<Pixels, String> {
    let broken = || "This PBM, PGM, or PPM picture is broken".to_string();
    let form = *bytes.get(1).ok_or_else(broken)?;
    let mut at = 2;
    let next = |at: &mut usize| number(bytes, at).ok_or_else(broken);
    let (w, h) = (next(&mut at)?, next(&mut at)?);
    let bitmap = matches!(form, b'1' | b'4');
    let max = if bitmap { 1 } else { next(&mut at)? };
    let count = w.checked_mul(h).filter(|n| *n <= MOST).ok_or_else(broken)?;
    if !(1..=65535).contains(&max) {
        return Err(broken());
    }
    // One white space ends the header; the bytes start right after it.
    let data = bytes.get(at + 1..).unwrap_or_default();
    let channels = if matches!(form, b'3' | b'6') { 3 } else { 1 };
    let wide = if max > 255 { 2 } else { 1 };
    let need = match form {
        b'4' => w.div_ceil(8) * h,
        b'5' | b'6' => count * channels * wide,
        // At least one digit each.
        _ => count * channels,
    };
    if data.len() < need {
        return Err(broken());
    }
    let mut out = Pixels::new(w, h);
    let mut text_at = at;
    for i in 0..count {
        let mut c = [0u8; 3];
        for (k, level) in c.iter_mut().enumerate().take(channels) {
            let n = i * channels + k;
            let v = match form {
                // Bits may stand together with no space between them.
                b'1' => {
                    while bytes
                        .get(text_at)
                        .is_some_and(|b| !matches!(b, b'0' | b'1'))
                    {
                        text_at += 1;
                    }
                    text_at += 1;
                    (*bytes.get(text_at - 1).ok_or_else(broken)? - b'0') as usize
                }
                b'2' | b'3' => next(&mut text_at)?,
                b'4' => {
                    let (x, y) = (i % w, i / w);
                    (data[y * w.div_ceil(8) + x / 8] >> (7 - x % 8) & 1) as usize
                }
                _ if wide == 2 => (data[n * 2] as usize) << 8 | data[n * 2 + 1] as usize,
                _ => data[n] as usize,
            };
            let v = if bitmap { 1 - v } else { v.min(max) };
            *level = (v * 255 / max) as u8;
        }
        if channels == 1 {
            c = [c[0]; 3];
        }
        out.rgba[i * 4..i * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
    }
    Ok(out)
}

/// The pixels as the smallest portable file that keeps their colors, as
/// OpenXTalk's `paint` format does: a bitmap when all are black or white,
/// grays, or colors. None keeps transparency, so it is left out.
pub fn encode_paint(p: &Pixels) -> Vec<u8> {
    let px = || p.rgba.as_chunks::<4>().0.iter();
    let gray = px().all(|c| c[0] == c[1] && c[1] == c[2]);
    let bits = gray && px().all(|c| matches!(c[0], 0 | 255));
    let head =
        |form: u8, max: &str| format!("P{form}\n{} {}\n{max}", p.width, p.height).into_bytes();
    if bits {
        let mut out = head(4, "");
        for row in p.rgba.chunks(p.width.max(1) * 4) {
            for eight in row.chunks(32) {
                let mut byte = 0;
                for (i, c) in eight.as_chunks::<4>().0.iter().enumerate() {
                    byte |= u8::from(c[0] == 0) << (7 - i);
                }
                out.push(byte);
            }
        }
        out
    } else if gray {
        let mut out = head(5, "255\n");
        out.extend(px().map(|c| c[0]));
        out
    } else {
        let mut out = head(6, "255\n");
        out.extend(px().flat_map(|c| [c[0], c[1], c[2]]));
        out
    }
}

/// A BMP's pixels: 24 or 32 bits a pixel, uncompressed, which is what
/// `encode_bmp` and most programs write.
pub fn decode_bmp(bytes: &[u8]) -> Result<Pixels, String> {
    let broken = || "This BMP picture is broken".to_string();
    let num = |i| le32(bytes, i).ok_or_else(broken);
    let start = num(10)? as usize;
    let (w, high) = (num(18)?, num(22)?);
    let depth = num(28)? & 0xFFFF;
    let packed = num(30)?;
    // 3 says where each color's bits are; only the usual places are read.
    let usual = packed == 3 && depth == 32 && num(54)? == 0x00FF_0000 && num(58)? == 0xFF00;
    if !matches!(depth, 24 | 32) || !(packed == 0 || usual) {
        return Err(
            "Only BMP pictures of 24 or 32 bits a pixel, uncompressed, can be read".to_string(),
        );
    }
    let (w, h) = (
        usize::try_from(w).map_err(|_| broken())?,
        high.unsigned_abs() as usize,
    );
    let step = depth as usize / 8;
    w.checked_mul(h).filter(|n| *n <= MOST).ok_or_else(broken)?;
    let stride = (w * step).next_multiple_of(4);
    let data = bytes
        .get(start..)
        .filter(|d| d.len() >= stride * h)
        .ok_or_else(broken)?;
    let mut out = Pixels::new(w, h);
    for y in 0..h {
        // The rows go up from the bottom, unless the height is negative.
        let row = if high < 0 { y } else { h - 1 - y };
        for x in 0..w {
            let c = &data[row * stride + x * step..];
            out.set(x, y, [c[2], c[1], c[0], 255]);
        }
    }
    Ok(out)
}

/// The pixels as a BMP of 24 bits a pixel, which has no transparency.
pub fn encode_bmp(p: &Pixels) -> Vec<u8> {
    let stride = (p.width * 3).next_multiple_of(4);
    let data = stride * p.height;
    let mut out = b"BM".to_vec();
    for n in [54 + data, 0, 54, 40, p.width, p.height] {
        out.extend((n as u32).to_le_bytes());
    }
    out.extend([1, 0, 24, 0]); // one plane, 24 bits
                               // Not compressed; 72 pixels an inch, which is 2835 a meter.
    for n in [0, data, 2835, 2835, 0, 0] {
        out.extend((n as u32).to_le_bytes());
    }
    for y in (0..p.height).rev() {
        let row = out.len();
        for x in 0..p.width {
            let [r, g, b, _] = p.get(x, y);
            out.extend([b, g, r]);
        }
        out.resize(row + stride, 0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(colors: &[[u8; 3]], width: usize) -> Pixels {
        let mut p = Pixels::new(width, colors.len() / width);
        for (i, c) in colors.iter().enumerate() {
            p.set(i % width, i / width, [c[0], c[1], c[2], 255]);
        }
        p
    }

    #[test]
    fn each_format_reads_back_as_it_was_written() {
        let (k, w, r) = ([0; 3], [255; 3], [200, 30, 7]);
        let g = [90; 3];
        // Nine across, so a bitmap's row ends inside a byte.
        let bits = picture(&[k, w, k, k, w, w, k, w, k, w, w, w, k, k, k, w, k, w], 9);
        let grays = picture(&[k, g, w, g, g, k], 3);
        let colors = picture(&[r, g, w, k, r, r], 3);
        for (p, form) in [(&bits, b'4'), (&grays, b'5'), (&colors, b'6')] {
            let file = encode_paint(p);
            assert_eq!(file[..2], [b'P', form]);
            assert_eq!(decode_paint(&file).unwrap().rgba, p.rgba);
            assert_eq!(size(&file), Some((p.width, p.height)));
            let file = encode_bmp(p);
            assert_eq!(decode_bmp(&file).unwrap().rgba, p.rgba);
            assert_eq!(size(&file), Some((p.width, p.height)));
            assert_eq!(size(&crate::png::encode(p)), Some((p.width, p.height)));
        }
    }

    #[test]
    fn text_forms_and_comments_are_read() {
        let p = decode_paint(b"P1\n# a comment\n3 1\n101\n").unwrap();
        assert_eq!(
            [p.get(0, 0)[0], p.get(1, 0)[0], p.get(2, 0)[0]],
            [0, 255, 0]
        );
        let p = decode_paint(b"P3 1 1 15 15 0 5").unwrap();
        assert_eq!(p.get(0, 0), [255, 0, 85, 255]);
    }

    #[test]
    fn broken_files_are_errors_not_crashes() {
        for file in [
            &b"P6\n4 4\n255\nxx"[..],
            b"P6\n99999999 99999999\n255\n",
            b"P4\n9",
            b"P1\n2 2\n1",
            b"P",
        ] {
            assert!(decode_paint(file).is_err());
        }
        for end in 0..60 {
            let file = encode_bmp(&picture(&[[1, 2, 3]], 1));
            let _ = (
                decode_bmp(&file[..end.min(file.len())]),
                size(&file[..end.min(file.len())]),
            );
        }
        for file in [
            &b"\xFF\xD8\xFF"[..],
            b"\xFF\xD8\xFF\xE0\x00\x00",
            b"GIF89a",
            b"RIFFxxxxWEBPVP8X",
        ] {
            assert_eq!(size(file), None);
        }
    }

    #[test]
    fn the_size_comes_from_the_header() {
        assert_eq!(size(b"GIF89a\x05\x00\x03\x00"), Some((5, 3)));
        // A JPEG's start, an APP0 of 4 bytes, then its frame: 3 high, 5 wide.
        let jpeg = b"\xFF\xD8\xFF\xE0\x00\x04\x00\x00\xFF\xC0\x00\x11\x08\x00\x03\x00\x05\x03";
        assert_eq!(size(jpeg), Some((5, 3)));
        assert_eq!(kind(jpeg), Some("jpeg"));
        assert_eq!(kind(b"<svg/>"), None);
    }
}
