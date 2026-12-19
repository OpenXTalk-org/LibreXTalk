//! GIF files (IMG-5), with the `gif` crate. The page plays the ones that
//! move; their pixels are those of the first frame.

use crate::palette::{self, Palette};
use xt_core::Pixels;

/// The first frame, at its place in the whole picture.
pub fn decode(bytes: &[u8]) -> Result<Pixels, String> {
    let wrong = |e: gif::DecodingError| format!("This GIF picture can't be read: {e}");
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    // A broken file may claim a frame larger than the picture.
    let most = std::num::NonZeroU64::new(1 << 29).ok_or("no limit")?;
    options.set_memory_limit(gif::MemoryLimit::Bytes(most));
    let mut decoder = options.read_info(bytes).map_err(wrong)?;
    let mut p = Pixels::new(decoder.width().into(), decoder.height().into());
    let frame = decoder.read_next_frame().map_err(wrong)?;
    let frame = frame.ok_or("This GIF picture has no frames")?;
    let (left, top) = (usize::from(frame.left), usize::from(frame.top));
    for (i, px) in frame.buffer.as_chunks::<4>().0.iter().enumerate() {
        let width = usize::from(frame.width);
        p.set(left + i % width, top + i / width, *px);
    }
    Ok(p)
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
    let frame = gif::Frame::from_palette_pixels(w, h, made.pixels, colors, made.clear);
    let mut out = Vec::new();
    let wrong = |e: gif::EncodingError| format!("the GIF picture can't be made: {e}");
    let mut encoder = gif::Encoder::new(&mut out, w, h, &[]).map_err(wrong)?;
    encoder.write_frame(&frame).map_err(wrong)?;
    drop(encoder);
    Ok(out)
}
