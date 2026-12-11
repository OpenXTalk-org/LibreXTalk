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

mod png;

use xt_core::{ImageCodec, Interpreter, Pixels};

/// The codec, for `Interpreter::set_image_codec`.
pub struct Codec;

impl ImageCodec for Codec {
    fn decode(&self, bytes: &[u8]) -> Result<Pixels, String> {
        if bytes.starts_with(png::SIGNATURE) {
            png::decode(bytes)
        } else {
            Err("Only PNG pictures can be read so far".to_string())
        }
    }

    fn encode_png(&self, pixels: &Pixels) -> Vec<u8> {
        png::encode(pixels)
    }
}

/// Let an engine read and write picture files.
pub fn register(interp: &mut Interpreter) {
    interp.set_image_codec(Box::new(Codec));
}
