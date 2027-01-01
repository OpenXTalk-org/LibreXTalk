//! Fonts from files (FNT-8): `start using font file`, `stop using font
//! file`, and `the fontFilesInUse`. The engine keeps the files and knows
//! their names; the backend draws with them. A stack may hold fonts of its
//! own (FNT-10), in use while it is open.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::{file_name, Interpreter};
use crate::font_file::{self, Face};
use crate::value::{Array, Bytes, Value};

/// What a file that isn't a font gives, in LiveCode's words.
const CANT_LOAD: &str = "can't load font file";

/// The custom property set a stack's own font files are in, by name.
const IN_STACK: &str = "xtfonts";

/// A font file in use.
#[derive(Clone)]
pub(super) struct FontFile {
    /// Never used again, so a backend can't take one file for another.
    number: u64,
    path: String,
    bytes: Rc<Bytes>,
    faces: Vec<Face>,
}

#[derive(Default)]
pub(super) struct Fonts {
    files: Vec<FontFile>,
    /// The fonts of the stacks open when last looked. The stacks say which
    /// there are, so opening, closing, copying, and undo need nothing here.
    in_stacks: RefCell<Vec<FontFile>>,
    count: Cell<u64>,
}

impl Interpreter {
    /// The file was read, or couldn't be: take its fonts, and say how it
    /// went in the result. Loading a file again reads it anew.
    pub(super) fn finish_font<E>(&mut self, path: String, read: Result<Vec<u8>, E>) {
        let bytes = read.unwrap_or_default();
        let faces = font_file::faces(&bytes);
        if faces.is_empty() {
            self.result = Value::from(CANT_LOAD);
            return;
        }
        self.fonts.files.retain(|f| f.path != path);
        let number = self.next_font();
        self.fonts.files.push(FontFile {
            number,
            path,
            bytes: Rc::new(Bytes::new(bytes)),
            faces,
        });
        self.result = Value::default();
    }

    fn next_font(&self) -> u64 {
        self.fonts.count.set(self.fonts.count.get() + 1);
        self.fonts.count.get()
    }

    /// Every font file there is to draw with: those loaded, then those in
    /// the open stacks. A file is read once, however often it is asked for.
    fn all_fonts(&self) -> Vec<FontFile> {
        let mut known = self.fonts.in_stacks.borrow_mut();
        let mut now: Vec<FontFile> = Vec::new();
        for stack in &self.world.stacks {
            let set = self.world.get(*stack).and_then(|o| o.props.get(IN_STACK));
            let Some(Value::Array(set)) = set else {
                continue;
            };
            for (name, value) in set.iter() {
                let Value::Data(bytes) = value else { continue };
                let same = |f: &&FontFile| Rc::ptr_eq(&f.bytes, bytes);
                if now.iter().any(|f| same(&f)) {
                    continue;
                }
                let file = known.iter().find(same).cloned();
                now.push(file.unwrap_or_else(|| FontFile {
                    number: self.next_font(),
                    path: name.to_string(),
                    faces: font_file::faces(bytes.as_bytes()),
                    bytes: bytes.clone(),
                }));
            }
        }
        known.clone_from(&now);
        self.fonts.files.iter().cloned().chain(now).collect()
    }

    pub(super) fn stop_font(&mut self, path: &str) {
        let before = self.fonts.files.len();
        self.fonts.files.retain(|f| f.path != path);
        self.result = match self.fonts.files.len() < before {
            true => Value::default(),
            false => Value::from(format!("The font file {} isn't in use", file_name(path))),
        };
    }

    /// `the fontFilesInUse`: their paths, one a line.
    pub(super) fn font_files_in_use(&self) -> String {
        let paths: Vec<&str> = self.fonts.files.iter().map(|f| f.path.as_str()).collect();
        paths.join("\n")
    }

    /// For the standard library: `xtFontFamilies()` is the names of the
    /// fonts there are, one a line, `xtFontData(name)` the file of one, and
    /// `xtFontKind(data)` whether that is a font file: `font`, `restricted`
    /// (not to be embedded), or empty.
    pub(super) fn font_function(&self, name: &str, args: &[Value]) -> Option<Value> {
        let names = |face: &Face| [Some(face.family.clone()), face.also.clone()];
        if name.eq_ignore_ascii_case("xtFontKind") {
            let bytes = args.first().map(|a| a.bytes()).unwrap_or_default();
            return Some(Value::from(match font_file::faces(&bytes).is_empty() {
                true => "",
                false if font_file::is_restricted(&bytes) => "restricted",
                false => "font",
            }));
        }
        if name.eq_ignore_ascii_case("xtFontFamilies") {
            let mut all: Vec<String> = Vec::new();
            let files = self.all_fonts();
            for name in files.iter().flat_map(|f| f.faces.iter().flat_map(names)) {
                all.extend(name.filter(|n| !all.contains(n)));
            }
            return Some(Value::from(all.join("\n")));
        }
        if !name.eq_ignore_ascii_case("xtFontData") {
            return None;
        }
        let wanted = args.first().map(|a| a.text().trim().to_lowercase());
        // The plainest of the family: upright, and nearest to regular.
        let files = self.all_fonts();
        let found = (files.iter())
            .flat_map(|file| file.faces.iter().enumerate().map(move |f| (file, f)))
            .filter(|(_, (_, face))| {
                let mut names = names(face).into_iter().flatten();
                names.any(|n| Some(n.to_lowercase()) == wanted)
            })
            .min_by_key(|(_, (_, face))| (face.italic, face.weight.0.abs_diff(400)));
        Some(found.map_or_else(Value::default, |(file, (index, _))| {
            let alone = font_file::alone(file.bytes.as_bytes(), index);
            Value::Data(alone.map_or_else(|| file.bytes.clone(), |b| Rc::new(Bytes::new(b))))
        }))
    }

    /// The fonts for the backend to draw with, by an address whose bytes
    /// `font_bytes` gives; `None` when there are none.
    pub fn fonts_view(&self) -> Option<Array> {
        let mut out = Array::new();
        for file in &self.all_fonts() {
            for (index, face) in file.faces.iter().enumerate() {
                let (low, high) = face.weight;
                let mut one = Array::new();
                one.set("family", Value::from(face.family.as_str()));
                if let Some(also) = &face.also {
                    one.set("also", Value::from(also.as_str()));
                }
                one.set("weight", Value::from(format!("{low} {high}")));
                one.set("italic", Value::from(face.italic.to_string()));
                out.set(&format!("{}.{index}", file.number), Value::from(one));
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// The font at an address of the view's `fonts`, as a file of its own.
    pub fn font_bytes(&self, address: &str) -> Option<Vec<u8>> {
        let (number, index) = address.split_once('.')?;
        let (number, index): (u64, usize) = (number.parse().ok()?, index.parse().ok()?);
        let files = self.all_fonts();
        let file = files.iter().find(|f| f.number == number)?;
        let bytes = file.bytes.as_bytes();
        Some(font_file::alone(bytes, index).unwrap_or_else(|| bytes.to_vec()))
    }
}
