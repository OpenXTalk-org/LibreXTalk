//! GIF files (IMG-5), with the `gif` crate. The page plays the ones that
//! move. A script may choose the frame and how it repeats (IMG-15): then the
//! file is written again as it should play, and the page still plays it.

use crate::palette::{self, Palette};
use xt_core::Pixels;

fn wrong(e: gif::DecodingError) -> String {
    format!("This GIF picture can't be read: {e}")
}

/// How long each frame shows, in hundredths of a second, as the file says,
/// and whether the file says to play it forever.
pub fn frames(bytes: &[u8]) -> Result<(Vec<u16>, bool), String> {
    let mut options = gif::DecodeOptions::new();
    options.skip_frame_decoding(true);
    let mut decoder = options.read_info(bytes).map_err(wrong)?;
    let mut delays = Vec::new();
    // A file that ends early has the frames found so far.
    while let Ok(Some(frame)) = decoder.next_frame_info() {
        delays.push(frame.delay);
    }
    Ok((delays, matches!(decoder.repeat(), gif::Repeat::Infinite)))
}

/// Draw the frames in turn, each over what the one before left, and give
/// each whole picture to `show`, with its number from 0, until it says stop.
fn each_frame(
    bytes: &[u8],
    show: &mut dyn FnMut(usize, &Pixels) -> Result<bool, String>,
) -> Result<(), String> {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    // A broken file may claim a frame larger than the picture.
    let most = std::num::NonZeroU64::new(1 << 29).ok_or("no limit")?;
    options.set_memory_limit(gif::MemoryLimit::Bytes(most));
    let mut decoder = options.read_info(bytes).map_err(wrong)?;
    let mut p = Pixels::new(decoder.width().into(), decoder.height().into());
    let mut number = 0;
    loop {
        let frame = match decoder.read_next_frame() {
            Ok(Some(frame)) => frame,
            Ok(None) if number == 0 => return Err("This GIF picture has no frames".to_string()),
            Err(e) if number == 0 => return Err(wrong(e)),
            // A file that ends early has the frames found so far.
            _ => return Ok(()),
        };
        let (left, top) = (usize::from(frame.left), usize::from(frame.top));
        let width = usize::from(frame.width);
        let dispose = frame.dispose;
        let before = (dispose == gif::DisposalMethod::Previous).then(|| p.clone());
        let pixels = frame.buffer.as_chunks::<4>().0;
        for (i, px) in pixels.iter().enumerate() {
            // Where a frame is clear, what is beneath it shows.
            if px[3] != 0 {
                p.set(left + i % width, top + i / width, *px);
            }
        }
        let count = pixels.len();
        if !show(number, &p)? {
            return Ok(());
        }
        number += 1;
        if let Some(before) = before {
            p = before;
        } else if dispose == gif::DisposalMethod::Background {
            for i in 0..count {
                p.set(left + i % width, top + i / width, [0; 4]);
            }
        }
    }
}

/// A frame, counted from 0, as the whole picture looks then; the last one
/// when there are fewer.
pub fn frame(bytes: &[u8], wanted: usize) -> Result<Pixels, String> {
    let mut found = None;
    each_frame(bytes, &mut |i, p| {
        // Only the last one drawn is kept.
        found = Some(p.clone());
        Ok(i < wanted)
    })?;
    found.ok_or_else(|| "This GIF picture has no frames".to_string())
}

/// The first frame, at its place in the whole picture.
pub fn decode(bytes: &[u8]) -> Result<Pixels, String> {
    frame(bytes, 0)
}

/// A GIF that plays these frames, counted from 0, in this order: `repeats`
/// more times after the first, or forever. Each frame is written whole, as
/// it may now follow any other.
pub fn replay(bytes: &[u8], order: &[usize], repeats: Option<u16>) -> Result<Vec<u8>, String> {
    let (delays, _) = frames(bytes)?;
    let mut whole: Vec<Option<gif::Frame<'static>>> = vec![None; delays.len()];
    let mut size = (0, 0);
    each_frame(bytes, &mut |i, p| {
        let side = |n: usize| u16::try_from(n).map_err(|_| "too large for a GIF".to_string());
        size = (side(p.width)?, side(p.height)?);
        let Some(place) = whole.get_mut(i) else {
            return Ok(false);
        };
        let made = palette::index(p, &Palette::Best(256));
        let colors = made.colors.concat();
        let mut frame =
            gif::Frame::from_palette_pixels(size.0, size.1, made.pixels, colors, made.clear);
        frame.delay = delays[i];
        frame.dispose = gif::DisposalMethod::Background;
        *place = Some(frame);
        Ok(true)
    })?;
    let mut out = Vec::new();
    let failed = |e: gif::EncodingError| format!("the GIF picture can't be made: {e}");
    let mut encoder = gif::Encoder::new(&mut out, size.0, size.1, &[]).map_err(failed)?;
    match repeats {
        None => encoder.set_repeat(gif::Repeat::Infinite).map_err(failed)?,
        Some(0) => {}
        Some(n) => encoder.set_repeat(gif::Repeat::Finite(n)).map_err(failed)?,
    }
    for &i in order {
        if let Some(Some(frame)) = whole.get(i) {
            encoder.write_frame(frame).map_err(failed)?;
        }
    }
    drop(encoder);
    Ok(out)
}

/// A GIF of one frame, with this palette.
pub fn encode(p: &Pixels, palette: &Palette) -> Result<Vec<u8>, String> {
    let side = |n: usize| {
        let n = u16::try_from(n).ok().filter(|n| *n > 0);
        n.ok_or_else(|| "a GIF picture is from 1 to 65535 pixels on each side".to_string())
    };
    let (w, h) = (side(p.width)?, side(p.height)?);
    let made = palette::index(p, palette);
    let colors = made.colors.concat();
    let frame = gif::Frame::from_indexed_pixels(w, h, made.pixels, made.clear);
    let mut out = Vec::new();
    let failed = |e: gif::EncodingError| format!("the GIF picture can't be made: {e}");
    let mut encoder = gif::Encoder::new(&mut out, w, h, &colors).map_err(failed)?;
    encoder.write_frame(&frame).map_err(failed)?;
    drop(encoder);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three 2 by 1 frames: red; then blue at the right, clear at the left;
    /// the second disposed of as asked; then one clear frame.
    fn moving(dispose: gif::DisposalMethod) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder =
            gif::Encoder::new(&mut out, 2, 1, &[255, 0, 0, 0, 0, 255, 0, 0, 0]).unwrap();
        for (pixels, dispose) in [
            (vec![0, 0], gif::DisposalMethod::Keep),
            (vec![2, 1], dispose),
            (vec![2, 2], gif::DisposalMethod::Keep),
        ] {
            let mut frame = gif::Frame::from_indexed_pixels(2, 1, pixels, Some(2));
            frame.delay = 20;
            frame.dispose = dispose;
            encoder.write_frame(&frame).unwrap();
        }
        drop(encoder);
        out
    }

    #[test]
    fn frames_are_drawn_over_what_the_one_before_left() {
        // IMG-15, and the GIF89a specification's ways to dispose of a frame.
        const RED: [u8; 4] = [255, 0, 0, 255];
        const BLUE: [u8; 4] = [0, 0, 255, 255];
        for (dispose, last) in [
            (gif::DisposalMethod::Keep, [RED, BLUE]),
            (gif::DisposalMethod::Previous, [RED, RED]),
            (gif::DisposalMethod::Background, [[0; 4], [0; 4]]),
        ] {
            let file = moving(dispose);
            assert_eq!(frames(&file).unwrap(), (vec![20; 3], false));
            let at = |file: &[u8], i| {
                let p = frame(file, i).unwrap();
                [p.get(0, 0), p.get(1, 0)]
            };
            assert_eq!(
                [at(&file, 0), at(&file, 1), at(&file, 2)],
                [[RED, RED], [RED, BLUE], last]
            );
            assert_eq!(at(&file, 99), last);
            // Written again in another order, each is as it was.
            let again = replay(&file, &[2, 0, 1], None).unwrap();
            assert_eq!(frames(&again).unwrap(), (vec![20; 3], true));
            assert_eq!(
                [at(&again, 0), at(&again, 1), at(&again, 2)],
                [last, [RED, RED], [RED, BLUE]]
            );
        }
    }

    #[test]
    fn a_broken_gif_has_the_frames_before_the_break() {
        let file = moving(gif::DisposalMethod::Keep);
        for end in 0..file.len() {
            // Any answer will do, but no panic.
            let _ = (
                frames(&file[..end]),
                frame(&file[..end], 2),
                replay(&file[..end], &[1, 0], Some(2)),
            );
        }
    }
}
