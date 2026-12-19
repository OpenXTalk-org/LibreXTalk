//! Picture files for libreXTalk (CLAUDE.md 5.20, rules IMG-1 and IMG-2).
//!
//! The engine keeps an image's picture as the bytes of its file, which is
//! the smallest form and the one a stack is saved in. It needs the pixels
//! themselves only when a script reads `the imageData` or a paint tool
//! paints, and then asks the codec registered here: `decode` turns the file
//! into pixels, and `encode_png` turns painted pixels back into a file.
//!
//! PNG is read and written here, with the deflate from `miniz_oxide`. A
//! program that leaves this crate out has images that show but can't be
//! painted in (reducibility, CLAUDE.md 5.2).

mod formats;
mod png;

use xt_core::{ImageCodec, Interpreter, Pixels, Value, XtError};

/// The codec, for `Interpreter::set_image_codec`.
pub struct Codec;

impl ImageCodec for Codec {
    fn decode(&self, bytes: &[u8]) -> Result<Pixels, String> {
        match formats::kind(bytes) {
            Some("png") => png::decode(bytes),
            Some("bmp") => formats::decode_bmp(bytes),
            Some("paint") => formats::decode_paint(bytes),
            _ => Err("Only PNG, BMP, PBM, PGM, and PPM pictures can be read so far".to_string()),
        }
    }

    fn encode_png(&self, pixels: &Pixels) -> Vec<u8> {
        png::encode(pixels)
    }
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
    interp.register_native("xtPictureAs", |args| {
        let [bytes, width, height, format] = args else {
            return Err(XtError::new(
                "xtPictureAs needs a picture, its width and height, and a format",
            ));
        };
        let side = |v: &Value| v.text().trim().parse::<f64>().unwrap_or(0.0).max(0.0) as usize;
        convert(
            &bytes.bytes(),
            (side(width), side(height)),
            &format.text().to_lowercase(),
        )
        .map(Value::from)
        .map_err(|e| XtError::new(format!("export: {e}")))
    });
}

/// A picture as a file of this format, at the size it is shown (IMG-5). No
/// bytes are an image with nothing in it yet: transparent pixels.
fn convert(bytes: &[u8], shown: (usize, usize), format: &str) -> Result<Vec<u8>, String> {
    // Already what was asked for: the same file, with nothing lost.
    if formats::kind(bytes) == Some(format) && formats::size(bytes) == Some(shown) {
        return Ok(bytes.to_vec());
    }
    let encode: fn(&Pixels) -> Vec<u8> = match format {
        "png" => png::encode,
        "bmp" => formats::encode_bmp,
        "paint" => formats::encode_paint,
        _ => {
            return Err(format!(
                "libreXTalk can't make {} pictures yet; use PNG, BMP, or paint",
                format.to_uppercase()
            ));
        }
    };
    let pixels = if bytes.is_empty() {
        Pixels::new(shown.0, shown.1)
    } else {
        Codec.decode(bytes)?.resized(shown.0, shown.1)
    };
    Ok(encode(&pixels))
}
