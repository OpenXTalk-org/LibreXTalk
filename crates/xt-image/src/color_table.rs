//! The table of colors inside a picture file (IMG-14): `the colors` of an
//! image. Only the table's bytes change, so nothing is drawn again and a
//! GIF that moves keeps its frames. From the PNG specification (W3C, 2003)
//! and the GIF89a specification (CompuServe, 1990).

use std::ops::Range;

type Rgb = [u8; 3];

/// Where the color tables are, the one the picture shows first in front. A
/// PNG has one; a GIF may have one for the whole picture, and one for any
/// frame, which that frame uses instead.
fn tables(bytes: &[u8]) -> Option<Vec<Range<usize>>> {
    match crate::formats::kind(bytes)? {
        "png" => {
            // The header's color type: 3 is a palette.
            if bytes.get(25) != Some(&3) {
                return None;
            }
            let mut at = 8;
            loop {
                let length = u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize;
                let end = (at + 8).checked_add(length)?;
                // Its checksum, after it, is written again with it.
                if bytes.get(at + 4..at + 8)? == b"PLTE" {
                    bytes.get(at + 8..end + 4)?;
                    let table = at + 8..end;
                    return Some(vec![table]);
                }
                at = end.checked_add(4)?;
            }
        }
        "gif" => {
            let mut found = Vec::new();
            let mut table = |flags: u8, at: &mut usize| {
                if flags & 0x80 != 0 {
                    let end = *at + 3 * (2 << (flags & 7));
                    found.push(*at..end);
                    *at = end;
                }
            };
            let mut at = 13;
            let whole = *bytes.get(10)?;
            table(whole, &mut at);
            let mut first_has_own = None;
            // A file that ends early has the tables found so far.
            while let Some(&block) = bytes.get(at) {
                at += match block {
                    0x21 => 2,
                    0x2C => 10,
                    _ => break,
                };
                if block == 0x2C {
                    let Some(&flags) = bytes.get(at - 1) else {
                        break;
                    };
                    first_has_own.get_or_insert(flags & 0x80 != 0);
                    table(flags, &mut at);
                    at += 1; // the size of the first code
                }
                while let Some(&length) = bytes.get(at) {
                    at += 1 + usize::from(length);
                    if length == 0 {
                        break;
                    }
                }
            }
            // Some files have a table for the whole picture that the first
            // frame doesn't use.
            if whole & 0x80 != 0 && first_has_own == Some(true) && found.len() > 1 {
                found.swap(0, 1);
            }
            found.retain(|t| t.end <= bytes.len());
            (!found.is_empty()).then_some(found)
        }
        _ => None,
    }
}

/// The file's colors, in its table's order.
pub fn colors(bytes: &[u8]) -> Option<Vec<Rgb>> {
    let first = tables(bytes)?.into_iter().next()?;
    Some(bytes[first].as_chunks::<3>().0.to_vec())
}

/// The file with other colors: each in the place it has in the list, `None`
/// leaving one as it is, and more than the table holds not used. A GIF's
/// other tables change where they have a color that was changed.
pub fn with_colors(bytes: &[u8], colors: &[Option<Rgb>]) -> Option<Vec<u8>> {
    let tables = tables(bytes)?;
    let (first, others) = tables.split_first()?;
    let mut out = bytes.to_vec();
    let mut changes: Vec<(Rgb, Rgb)> = Vec::new();
    for (old, new) in out[first.clone()]
        .as_chunks_mut::<3>()
        .0
        .iter_mut()
        .zip(colors)
    {
        if let Some(new) = new {
            changes.push((*old, *new));
            *old = *new;
        }
    }
    for table in others {
        for color in out[table.clone()].as_chunks_mut::<3>().0 {
            if let Some((_, new)) = changes.iter().find(|(old, _)| old == color) {
                *color = *new;
            }
        }
    }
    if bytes.starts_with(crate::png::SIGNATURE) {
        let sum = crate::png::crc32(&out[first.start - 4..first.end]);
        out[first.end..first.end + 4].copy_from_slice(&sum.to_be_bytes());
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use xt_core::Pixels;

    fn three() -> Pixels {
        let mut p = Pixels::new(3, 1);
        p.set(0, 0, [255, 0, 0, 255]);
        p.set(1, 0, [0, 255, 0, 255]);
        p
    }

    #[test]
    fn a_png_takes_other_colors_in_place() {
        let file = crate::png::encode(&three());
        let red_green_clear = vec![[255, 0, 0], [0, 255, 0], [0, 0, 0]];
        assert_eq!(colors(&file), Some(red_green_clear));
        // The second stays; the fourth has no place.
        let new = [Some([1, 2, 3]), None, Some([9, 9, 9]), Some([7, 7, 7])];
        let other = with_colors(&file, &new).unwrap();
        let p = crate::png::decode(&other).unwrap();
        assert_eq!(p.get(0, 0), [1, 2, 3, 255]);
        assert_eq!(p.get(1, 0), [0, 255, 0, 255]);
        assert_eq!(p.get(2, 0)[3], 0);
    }

    #[cfg(feature = "gif")]
    #[test]
    fn the_table_is_the_one_the_first_frame_uses() {
        let mut file = Vec::new();
        let mut encoder = gif::Encoder::new(&mut file, 2, 1, &[0; 6]).unwrap();
        let own = vec![255, 0, 0, 0, 0, 255];
        let frame = gif::Frame::from_palette_pixels(2, 1, vec![0, 1], own, None);
        encoder.write_frame(&frame).unwrap();
        drop(encoder);
        assert_eq!(colors(&file), Some(vec![[255, 0, 0], [0, 0, 255]]));
        let other = with_colors(&file, &[None, Some([5, 6, 7])]).unwrap();
        let p = crate::gif_file::decode(&other).unwrap();
        assert_eq!(
            [p.get(0, 0), p.get(1, 0)],
            [[255, 0, 0, 255], [5, 6, 7, 255]]
        );
    }

    #[cfg(feature = "gif")]
    #[test]
    fn a_gif_keeps_its_frames_and_changes_their_tables() {
        // A table for all and one for the second frame, with red in both.
        let mut file = Vec::new();
        let all = [255, 0, 0, 0, 0, 255];
        let mut encoder = gif::Encoder::new(&mut file, 2, 1, &all).unwrap();
        let frame = gif::Frame::from_indexed_pixels(2, 1, vec![0, 1], None);
        encoder.write_frame(&frame).unwrap();
        let own = vec![0, 255, 0, 255, 0, 0];
        let frame = gif::Frame::from_palette_pixels(2, 1, vec![0, 1], own, None);
        encoder.write_frame(&frame).unwrap();
        drop(encoder);
        let other = with_colors(&file, &[Some([9, 8, 7])]).unwrap();
        assert_eq!(other.len(), file.len());
        assert_eq!(colors(&other), Some(vec![[9, 8, 7], [0, 0, 255]]));
        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        let mut decoder = options.read_info(&other[..]).unwrap();
        let mut frames = Vec::new();
        while let Some(frame) = decoder.read_next_frame().unwrap() {
            frames.push(frame.buffer.to_vec());
        }
        assert_eq!(
            frames,
            [
                [9, 8, 7, 255, 0, 0, 255, 255],
                [0, 255, 0, 255, 9, 8, 7, 255]
            ]
        );
        for file in [file, crate::png::encode(&three())] {
            for end in 0..file.len() {
                with_colors(&file[..end], &[Some([1, 1, 1])]);
            }
            for at in 0..file.len() {
                let mut broken = file.clone();
                broken[at] ^= 0xFF;
                with_colors(&broken, &[Some([1, 1, 1])]);
            }
        }
    }
}
