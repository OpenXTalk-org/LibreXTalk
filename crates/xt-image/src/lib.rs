//! Picture files for libreXTalk (CLAUDE.md 5.20, rules IMG-1 and IMG-2).
//!
//! The engine keeps an image's picture as the bytes of its file, which is
//! the smallest form and the one a stack is saved in. It needs the pixels
//! themselves only when a script reads `the imageData` or a paint tool
//! paints, and then asks the codec registered here: `decode` turns the file
//! into pixels, and `encode_png` turns painted pixels back into a file.
//!
//! PNG is read and written here, with the deflate from `miniz_oxide`, as
//! are BMP and PBM, PGM, and PPM; JPEG is written here too. GIF files, and
//! the pixels of JPEG and WebP, need the features of those names. A program
//! that leaves this crate out has images that show but can't be painted in
//! (reducibility, CLAUDE.md 5.2).

mod color_table;
mod formats;
#[cfg(feature = "gif")]
mod gif_file;
mod jpeg;
mod palette;
mod pict;
mod png;

use palette::Palette;
use xt_core::{ImageCodec, Interpreter, Pixels, Value, XtError};

/// The codec, for `Interpreter::set_image_codec`.
pub struct Codec;

impl ImageCodec for Codec {
    fn decode(&self, bytes: &[u8]) -> Result<Pixels, String> {
        too_large(bytes)?;
        match formats::kind(bytes) {
            Some("png") => png::decode(bytes),
            Some("bmp") => formats::decode_bmp(bytes),
            Some("paint") => formats::decode_paint(bytes),
            // A QuickDraw picture (IMG-22): what it draws only roughly is
            // in `notes`.
            Some("pict") => pict_pixels(bytes).map(|(p, _)| p),
            #[cfg(feature = "gif")]
            Some("gif") => gif_file::decode(bytes),
            #[cfg(feature = "jpeg")]
            Some("jpeg") => jpeg::decode(bytes),
            #[cfg(feature = "webp")]
            Some("webp") => decode_webp(bytes),
            Some(kind) => Err(format!(
                "This program can't read the pixels of {} pictures",
                kind.to_uppercase()
            )),
            None => Err("This isn't a picture libreXTalk knows".to_string()),
        }
    }

    fn encode_png(&self, pixels: &Pixels) -> Vec<u8> {
        png::encode(pixels)
    }

    fn notes(&self, bytes: &[u8]) -> Vec<String> {
        match formats::kind(bytes) {
            Some("pict") => pict_pixels(bytes).map(|(_, n)| n).unwrap_or_default(),
            _ => Vec::new(),
        }
    }

    fn colors(&self, bytes: &[u8]) -> Option<Vec<[u8; 3]>> {
        color_table::colors(&with_table(bytes)?)
    }

    fn with_colors(&self, bytes: &[u8], colors: &[Option<[u8; 3]>]) -> Option<Vec<u8>> {
        color_table::with_colors(&with_table(bytes)?, colors)
    }

    #[cfg(feature = "gif")]
    fn frames(&self, bytes: &[u8]) -> Option<(Vec<u16>, bool)> {
        (formats::kind(bytes) == Some("gif"))
            .then(|| gif_file::frames(bytes).ok())
            .flatten()
    }

    #[cfg(feature = "gif")]
    fn frame(&self, bytes: &[u8], number: usize) -> Result<Pixels, String> {
        if formats::kind(bytes) != Some("gif") {
            return self.decode(bytes);
        }
        too_large(bytes)?;
        gif_file::frame(bytes, number)
    }

    #[cfg(feature = "gif")]
    fn replay(
        &self,
        bytes: &[u8],
        order: &[usize],
        repeats: Option<u16>,
        delays: &[u16],
    ) -> Option<Vec<u8>> {
        // Written whole, the frames of a long, large one take too much
        // memory; it then plays as the file says.
        let (w, h) = formats::size(bytes)?;
        if w.saturating_mul(h).saturating_mul(order.len()) > 1 << 27 {
            return None;
        }
        gif_file::replay(bytes, order, repeats, delays).ok()
    }

    #[cfg(feature = "gif")]
    fn frame_file(&self, bytes: &[u8], number: usize) -> Result<Vec<u8>, String> {
        too_large(bytes)?;
        gif_file::frame_file(bytes, number)
    }

    #[cfg(feature = "gif")]
    fn with_frame(&self, bytes: &[u8], number: usize, p: &Pixels) -> Result<Vec<u8>, String> {
        let (w, h) = formats::size(bytes).unwrap_or_default();
        let count = self.frames(bytes).map_or(0, |(d, _)| d.len());
        if w.saturating_mul(h).saturating_mul(count) > 1 << 27 {
            return Err("this moving picture is too large to change a frame of".to_string());
        }
        gif_file::with_frame(bytes, number, p)
    }
}

/// A short file that claims a huge picture is broken, or meant to fill the
/// memory.
fn too_large(bytes: &[u8]) -> Result<(), String> {
    let (w, h) = formats::size(bytes).unwrap_or_default();
    if w.saturating_mul(h) > 1 << 27 {
        return Err(format!(
            "A picture of {w} by {h} pixels is too large to read"
        ));
    }
    Ok(())
}

/// A picture file with a table of colors (IMG-14): the same one, or, when
/// another has few enough colors for a table, a PNG of it. A JPEG has none:
/// it is for photos, and its colors are never exact.
fn with_table(bytes: &[u8]) -> Option<Vec<u8>> {
    if color_table::colors(bytes).is_some() {
        return Some(bytes.to_vec());
    }
    match formats::kind(bytes)? {
        "jpeg" => None,
        _ => png::encode_indexed(&Codec.decode(bytes).ok()?),
    }
}

/// Pixels as a PNG file, in its smallest form (IMG-2): for importers that
/// make pictures, such as HyperCard's card pictures (MHC-14).
pub fn encode_png(p: &Pixels) -> Vec<u8> {
    png::encode(p)
}

/// A QuickDraw picture (a `PICT` resource's bytes, without a file's
/// 512-byte header) as pixels the size of its frame, with notes for what
/// wasn't drawn (MHC-19).
pub fn decode_pict(bytes: &[u8]) -> Result<(Pixels, Vec<String>), String> {
    pict::decode(bytes)
}

/// The name of a picture's format from its first bytes ("png", "pict",
/// ...), or `None` for a file that isn't a picture this crate knows.
pub fn kind(bytes: &[u8]) -> Option<&'static str> {
    formats::kind(bytes)
}

/// A `.pict` file's picture, or a picture with no header (IMG-22).
fn pict_pixels(bytes: &[u8]) -> Result<(Pixels, Vec<String>), String> {
    let picture = pict::find(bytes).ok_or("it isn't a version 1 or 2 picture")?;
    pict::decode(&picture)
}

/// Let an engine read and write picture files.
pub fn register(interp: &mut Interpreter) {
    interp.set_image_codec(Box::new(Codec));
    // What `export` and `import` (IMG-5, IMG-6) need of a picture file; the
    // rest of them is xTalk, in xt-core's stdlib/images.xt.
    interp.register_native("xtPictureInfo", |args| {
        let bytes = args.first().map(|v| v.bytes()).unwrap_or_default();
        Ok(Value::from(match formats::kind(&bytes) {
            Some(kind) => {
                let (w, h) = formats::size(&bytes).unwrap_or_default();
                format!("{kind},{w},{h}")
            }
            None => String::new(),
        }))
    });
    // What a picture draws only roughly or leaves out, a line each
    // (IMG-22): a QuickDraw picture's text, for one.
    interp.register_native("xtPictureNotes", |args| {
        let bytes = args.first().map(|v| v.bytes()).unwrap_or_default();
        Ok(Value::from(Codec.notes(&bytes).join("\n")))
    });
    // A picture, the width and height it is shown at, a format, and then,
    // if need be, a JPEG's quality, a palette: which kind, and its number
    // of colors or its list (IMG-12), the resizeQuality (IMG-16), and the
    // frame of a moving one (IMG-15).
    interp.register_native("xtPictureAs", |args| {
        let [bytes, width, height, format, more @ ..] = args else {
            return Err(XtError::new(
                "xtPictureAs needs a picture, its width and height, and a format",
            ));
        };
        let text = |i: usize| {
            more.get(i)
                .map(|v| v.text().to_string())
                .unwrap_or_default()
        };
        let side = |v: &Value| v.text().trim().parse::<f64>().unwrap_or(0.0).max(0.0) as usize;
        let palette = read_palette(&text(1), &text(2))?;
        convert(
            &bytes.bytes(),
            (side(width), side(height)),
            (&text(3), text(4).trim().parse().unwrap_or(1)),
            &format.text().to_lowercase(),
            text(0).trim().parse().unwrap_or(100),
            palette.as_ref(),
        )
        .map(Value::from)
        .map_err(|e| XtError::new(format!("export: {e}")))
    });
}

/// The palette of `export ... with palette` (IMG-12).
fn read_palette(kind: &str, value: &str) -> Result<Option<Palette>, XtError> {
    Ok(Some(match kind {
        "standard" => Palette::Standard,
        "optimized" => Palette::Best(256),
        "count" => {
            let n = value.trim().parse::<f64>().ok();
            let n = n.filter(|n| (0.0..=256.0).contains(n)).ok_or_else(|| {
                XtError::new(format!(
                    "export: a palette has up to 256 colors, not \"{value}\""
                ))
            })?;
            Palette::Best(n.round() as usize)
        }
        "list" => {
            let mut colors = Vec::new();
            for line in value.lines().filter(|l| !l.trim().is_empty()) {
                let color = xt_core::color::parse(line)
                    .map_err(|e| XtError::new(format!("export: {}", e.message)))?;
                if let Some(c) = color {
                    let part = |v| xt_core::color::Color::channel(v, 255) as u8;
                    colors.push([part(c.r), part(c.g), part(c.b)]);
                }
            }
            if colors.is_empty() || colors.len() > 256 {
                return Err(XtError::new(format!(
                    "export: a palette has 1 to 256 colors, not {}",
                    colors.len()
                )));
            }
            Palette::These(colors)
        }
        _ => return Ok(None),
    }))
}

/// A picture as a file of this format, at the size it is shown (IMG-5). No
/// bytes are an image with nothing in it yet: transparent pixels.
fn convert(
    bytes: &[u8],
    shown: (usize, usize),
    (scaling, frame): (&str, usize),
    format: &str,
    quality: u32,
    palette: Option<&Palette>,
) -> Result<Vec<u8>, String> {
    // Already what was asked for: the same file, with nothing lost, and a
    // GIF that moves still does.
    let same = formats::kind(bytes) == Some(format) && formats::size(bytes) == Some(shown);
    if same && palette.is_none() {
        return Ok(bytes.to_vec());
    }
    let pixels = if bytes.is_empty() {
        Pixels::new(shown.0, shown.1)
    } else {
        Codec
            .frame(bytes, frame.saturating_sub(1))?
            .scaled(shown.0, shown.1, scaling)
    };
    match (format, palette) {
        #[cfg(feature = "gif")]
        ("gif", _) => gif_file::encode(&pixels, palette.unwrap_or(&Palette::Best(256))),
        // PNG keeps a palette by itself when there are few colors (IMG-2).
        ("png", Some(palette)) => {
            let few = palette::index(&pixels, palette).to_pixels(pixels.width, pixels.height);
            Ok(png::encode(&few))
        }
        ("png", None) => Ok(png::encode(&pixels)),
        (_, Some(_)) => Err("only PNG and GIF pictures have a palette".to_string()),
        ("jpeg", _) => jpeg::encode(&pixels, quality),
        ("bmp", _) => Ok(formats::encode_bmp(&pixels)),
        ("paint", _) => Ok(formats::encode_paint(&pixels)),
        _ => Err(format!(
            "this program can't make {} pictures",
            format.to_uppercase()
        )),
    }
}

/// A WebP file's pixels: the first frame of one that moves.
#[cfg(feature = "webp")]
fn decode_webp(bytes: &[u8]) -> Result<Pixels, String> {
    let wrong = |e: image_webp::DecodingError| format!("This WebP picture can't be read: {e}");
    let mut decoder = image_webp::WebPDecoder::new(std::io::Cursor::new(bytes)).map_err(wrong)?;
    let (w, h) = decoder.dimensions();
    let parts = if decoder.has_alpha() { 4 } else { 3 };
    let length = decoder
        .output_buffer_size()
        .ok_or("This WebP picture is too large")?;
    let mut data = vec![0; length];
    if decoder.is_animated() {
        decoder.read_frame(&mut data).map_err(wrong)?;
    } else {
        decoder.read_image(&mut data).map_err(wrong)?;
    }
    let mut p = Pixels::new(w as usize, h as usize);
    for (px, c) in p
        .rgba
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(data.chunks_exact(parts))
    {
        *px = [c[0], c[1], c[2], c.get(3).copied().unwrap_or(255)];
    }
    Ok(p)
}

#[cfg(all(test, feature = "gif", feature = "jpeg", feature = "webp"))]
mod tests {
    use super::*;

    #[test]
    fn every_format_is_read_and_gif_and_jpeg_are_written() {
        let mut p = Pixels::new(6, 4);
        for i in 0..24 {
            let c = if i % 6 < 3 {
                [200, 30, 7, 255]
            } else {
                [0, 0, 255, 255]
            };
            p.set(i % 6, i / 6, c);
        }
        p.set(5, 3, [0, 0, 0, 0]);
        let png = png::encode(&p);
        let as_file = |format: &str, palette: Option<&Palette>| {
            convert(&png, (6, 4), ("normal", 1), format, 100, palette).unwrap()
        };
        let gif = as_file("gif", None);
        assert_eq!(
            (formats::kind(&gif), formats::size(&gif)),
            (Some("gif"), Some((6, 4)))
        );
        assert_eq!(Codec.decode(&gif).unwrap().rgba, p.rgba);
        let jpeg = Codec.decode(&as_file("jpeg", None)).unwrap();
        assert!(jpeg.get(0, 0)[0] > 190 && jpeg.get(0, 0)[2] < 20);
        // WebP is only read, so one is made with the reader's own crate.
        let mut webp = Vec::new();
        image_webp::WebPEncoder::new(&mut webp)
            .encode(&p.rgba, 6, 4, image_webp::ColorType::Rgba8)
            .unwrap();
        assert_eq!(formats::size(&webp), Some((6, 4)));
        assert_eq!(Codec.decode(&webp).unwrap().rgba, p.rgba);
        // With a palette, each pixel takes the nearest color.
        let gray = read_palette("list", "black\n255,255,255").unwrap().unwrap();
        for format in ["png", "gif"] {
            let two = Codec.decode(&as_file(format, Some(&gray))).unwrap();
            assert_eq!(two.get(0, 0), [0, 0, 0, 255]);
            assert_eq!(two.get(5, 3)[3], 0);
        }
        assert!(convert(&png, (6, 4), ("normal", 1), "jpeg", 100, Some(&gray)).is_err());
        for (kind, value) in [
            ("list", "nocolor"),
            ("list", ""),
            ("count", "300"),
            ("count", "x"),
        ] {
            assert!(read_palette(kind, value).is_err());
        }
    }

    #[test]
    fn broken_pictures_are_errors_not_crashes() {
        let p = Pixels::new(9, 9);
        let mut webp = Vec::new();
        image_webp::WebPEncoder::new(&mut webp)
            .encode(&p.rgba, 9, 9, image_webp::ColorType::Rgba8)
            .unwrap();
        let gif = gif_file::encode(&p, &Palette::Best(256)).unwrap();
        for file in [webp, gif, jpeg::encode(&p, 90).unwrap()] {
            for end in 0..file.len() {
                let _ = Codec.decode(&file[..end]);
            }
            for at in 0..file.len() {
                let mut broken = file.clone();
                broken[at] ^= 0x55;
                let _ = Codec.decode(&broken);
            }
        }
    }
}
