//! Text to outlines for libreXTalk (OUT-1 to OUT-4): the letters of a
//! TrueType or OpenType font file as one SVG path, for a graphic's SVGPath.
//!
//! The engine has no fonts of its own: what draws the text does. So this
//! reads a font file a script gives it, with `skrifa`. A program that
//! leaves this crate out has no `textOutlines` (reducibility, CLAUDE.md 5.2).

use skrifa::instance::{LocationRef, Size};
use skrifa::outline::OutlinePen;
use skrifa::raw::tables::gpos::{PairPos, PositionSubtables};
use skrifa::raw::tables::kern::SubtableKind;
use skrifa::raw::{ReadError, TableProvider};
use skrifa::{FontRef, GlyphId, GlyphId16, MetadataProvider, Tag};
use xt_core::{Interpreter, Value, XtError};

/// Let scripts turn text into outlines.
pub fn register(interp: &mut Interpreter) {
    // The text, the font file's bytes, and the size in pixels. The rest of
    // it is xTalk, in xt-core's stdlib/outlines.xt.
    interp.register_native("xtTextOutlines", |args| {
        let [text, font, size] = args else {
            return Err(XtError::new(
                "xtTextOutlines needs the text, a font file, and a size",
            ));
        };
        let size = size.text().trim().parse::<f64>().unwrap_or(0.0);
        outlines(text.text(), &font.bytes(), size)
            .map(Value::from)
            .map_err(|e| XtError::new(format!("textOutlines: {e}")))
    });
}

/// The text's letters as one SVG path (OUT-1): pixels from the top left
/// corner of the first line, y going down.
pub fn outlines(text: &str, font: &[u8], size: f64) -> Result<String, String> {
    if !(size.is_finite() && size > 0.0) {
        return Err("the size is a number above 0".to_string());
    }
    // OUT-4: say what is wrong with a file that isn't read.
    if font.starts_with(b"wOFF") || font.starts_with(b"wOF2") {
        return Err("this is a web font (WOFF); use the .ttf or .otf file".to_string());
    }
    // The first font of a collection (.ttc).
    let not_a_font = || "this isn't a TrueType or OpenType font file".to_string();
    let font = FontRef::from_index(font, 0).map_err(|_| not_a_font())?;
    // All in the font's own units; the pen makes pixels of them.
    let (units, place) = (Size::unscaled(), LocationRef::default());
    let metrics = font.metrics(units, place);
    if metrics.units_per_em == 0 {
        return Err(not_a_font());
    }
    let scale = size / f64::from(metrics.units_per_em);
    let ascent = f64::from(metrics.ascent);
    let line_height = ascent - f64::from(metrics.descent) + f64::from(metrics.leading);
    let (letters, widths) = (font.charmap(), font.glyph_metrics(units, place));
    let (shapes, kerning) = (font.outline_glyphs(), Kerning::new(&font));
    let mut pen = Pen {
        path: String::new(),
        x: 0.0,
        y: ascent,
        scale,
    };
    for line in text.split('\n') {
        pen.x = 0.0;
        let mut before: Option<GlyphId> = None;
        for letter in line.chars().filter(|c| *c != '\r') {
            // The font's own "missing" box where it has no such letter, as
            // text on the screen shows one.
            let glyph = letters.map(letter).unwrap_or(GlyphId::new(0));
            if let Some(before) = before {
                pen.x += f64::from(kerning.between(before, glyph));
            }
            // A space has no outline.
            if let Some(shape) = shapes.get(glyph) {
                shape
                    .draw((units, place), &mut pen)
                    .map_err(|e| format!("the font's letter \"{letter}\" can't be read: {e}"))?;
            }
            pen.x += f64::from(widths.advance_width(glyph).unwrap_or(0.0));
            before = Some(glyph);
        }
        pen.y += line_height;
    }
    Ok(pen.path)
}

/// How much closer (below 0) two letters stand (OUT-2): from the newer GPOS
/// table, or the older kern table of a font that has no GPOS kerning.
struct Kerning<'a> {
    /// The GPOS lookups of the `kern` feature, each its tables of pairs.
    lookups: Vec<Vec<PairPos<'a>>>,
    old: Vec<SubtableKind<'a>>,
}

impl<'a> Kerning<'a> {
    /// Found once for the font. A damaged table counts as one without pairs:
    /// the letters are still there to draw.
    fn new(font: &FontRef<'a>) -> Self {
        let lookups = gpos_kerning(font).unwrap_or_default();
        let mut old = Vec::new();
        if lookups.is_empty() {
            if let Ok(table) = font.kern() {
                old = table
                    .subtables()
                    .flatten()
                    .filter(|s| s.is_horizontal() && !s.is_variable() && !s.is_cross_stream())
                    .filter_map(|s| s.kind().ok())
                    .collect();
            }
        }
        Kerning { lookups, old }
    }

    fn between(&self, left: GlyphId, right: GlyphId) -> i32 {
        if self.lookups.is_empty() {
            return self
                .old
                .iter()
                .find_map(|table| match table {
                    SubtableKind::Format0(t) => t.kerning(left, right),
                    SubtableKind::Format2(t) => t.kerning(left, right),
                    SubtableKind::Format3(t) => t.kerning(left, right),
                    // Needs the whole line, not a pair; few fonts have it.
                    SubtableKind::Format1(_) => None,
                })
                .unwrap_or(0);
        }
        // In each lookup the first table that has the pair counts, as the
        // format says.
        self.lookups
            .iter()
            .find_map(|tables| tables.iter().find_map(|t| pair(t, left, right)))
            .unwrap_or(0)
    }
}

/// The font's GPOS lookups for kerning, none if it has no such feature.
fn gpos_kerning<'a>(font: &FontRef<'a>) -> Result<Vec<Vec<PairPos<'a>>>, ReadError> {
    let gpos = font.gpos()?;
    let features = gpos.feature_list()?;
    // The same lookup serves several scripts: each once.
    let mut wanted = std::collections::BTreeSet::new();
    for record in features.feature_records() {
        if record.feature_tag() == Tag::new(b"kern") {
            let feature = record.feature(features.offset_data())?;
            wanted.extend(feature.lookup_list_indices().iter().map(|i| i.get()));
        }
    }
    let lookups = gpos.lookup_list()?.lookups();
    let mut found = Vec::new();
    for index in wanted {
        if let PositionSubtables::Pair(tables) = lookups.get(usize::from(index))?.subtables()? {
            found.push(tables.iter().flatten().collect());
        }
    }
    Ok(found)
}

/// A pair's kerning in one GPOS table, if it has the pair.
fn pair(table: &PairPos, left: GlyphId, right: GlyphId) -> Option<i32> {
    let by = match table {
        PairPos::Format1(t) => {
            let set = t.coverage().ok()?.get(left)?;
            let set = t.pair_sets().get(set as usize).ok()?;
            let right = GlyphId16::try_from(right).ok()?;
            set.find_pair_value_record(right)?
                .value_record1()
                .x_advance()
        }
        PairPos::Format2(t) => {
            t.coverage().ok()?.get(left)?;
            let (a, b) = (t.class_def1().ok()?, t.class_def2().ok()?);
            let a = u16::try_from(a.get(left)).ok()?;
            let b = u16::try_from(b.get(right)).ok()?;
            t.class_value_records().get(a, b)?[0].x_advance()
        }
        // For fonts with more than 65535 letters.
        _ => return None,
    };
    Some(i32::from(by.unwrap_or(0)))
}

/// Writes outlines as SVG, at a place in the font's units, whose y goes up.
struct Pen {
    path: String,
    x: f64,
    y: f64,
    scale: f64,
}

impl Pen {
    fn point(&mut self, x: f32, y: f32) {
        for v in [self.x + f64::from(x), self.y - f64::from(y)] {
            // A thousandth of a pixel is enough, and keeps paths short.
            let v = (v * self.scale * 1000.0).round() / 1000.0;
            if !self.path.ends_with(|c: char| c.is_ascii_alphabetic()) {
                self.path.push(' ');
            }
            // No "-0".
            self.path.push_str(&(v + 0.0).to_string());
        }
    }

    fn step(&mut self, letter: char, points: &[(f32, f32)]) {
        self.path.push(letter);
        for &(x, y) in points {
            self.point(x, y);
        }
    }
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.step('M', &[(x, y)]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.step('L', &[(x, y)]);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.step('Q', &[(x1, y1), (x, y)]);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.step('C', &[(x1, y1), (x2, y2), (x, y)]);
    }
    fn close(&mut self) {
        self.path.push('Z');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A font made here, so no one's font is in the project: 100 units to
    /// the em, ascent 80, descent -20, and two letters, A a box 40 by 50
    /// and B a triangle, each 50 wide; A before B stands 10 closer.
    fn font() -> Vec<u8> {
        let words = |list: &[i32]| -> Vec<u8> {
            list.iter()
                .flat_map(|n| (*n as u16).to_be_bytes())
                .collect()
        };
        let glyph = |points: &[(i32, i32)]| {
            let mut g = words(&[1, 0, 0, 40, 50, points.len() as i32 - 1, 0]);
            g.extend(points.iter().map(|_| 1u8));
            let mut last = (0, 0);
            let (mut xs, mut ys) = (Vec::new(), Vec::new());
            for &(x, y) in points {
                xs.extend(words(&[x - last.0]));
                ys.extend(words(&[y - last.1]));
                last = (x, y);
            }
            g.extend(xs);
            g.extend(ys);
            g.resize(g.len().next_multiple_of(4), 0);
            g
        };
        let a = glyph(&[(0, 0), (0, 50), (40, 50), (40, 0)]);
        let b = glyph(&[(0, 0), (20, 50), (40, 0)]);
        let ends = [0, 0, a.len() as i32, (a.len() + b.len()) as i32];
        let mut head = words(&[1, 0, 1, 0, 0, 0, 0x5F0F, 0x3CF5, 0, 100]);
        head.extend([0; 16]);
        head.extend(words(&[0, 0, 40, 50, 0, 8, 2, 0, 0]));
        let mut hhea = words(&[1, 0, 80, -20, 0, 50]);
        hhea.extend([0; 22]);
        hhea.extend(words(&[3]));
        // A format 4 map: A and B (65, 66) to letters 1 and 2.
        let cmap = words(&[
            0, 1, 3, 1, 0, 12, 4, 32, 0, 4, 4, 1, 0, 66, 0xFFFF, 0, 65, 0xFFFF, -64, 1, 0, 0,
        ]);
        let kern = words(&[0, 1, 0, 20, 1, 1, 6, 0, 0, 1, 2, -10]);
        let tables: Vec<(&[u8; 4], Vec<u8>)> = vec![
            (b"cmap", cmap),
            (b"glyf", [a, b].concat()),
            (b"head", head),
            (b"hhea", hhea),
            (b"hmtx", words(&[50, 0, 50, 0, 50, 0])),
            (b"kern", kern),
            (b"loca", words(&ends.map(|n| n / 2))),
            (b"maxp", words(&[0, 0x5000, 3])),
        ];
        let mut out = words(&[1, 0, tables.len() as i32, 0, 0, 0]);
        let mut at = 12 + 16 * tables.len();
        for (tag, data) in &tables {
            out.extend(*tag);
            out.extend([0; 4]);
            out.extend((at as u32).to_be_bytes());
            out.extend((data.len() as u32).to_be_bytes());
            at += data.len().next_multiple_of(4);
        }
        for (_, mut data) in tables {
            data.resize(data.len().next_multiple_of(4), 0);
            out.extend(data);
        }
        out
    }

    #[test]
    fn letters_become_a_path() {
        // OUT-1: at 100 pixels, a unit is a pixel; the baseline is at 80.
        let a = "M0 80L0 30L40 30L40 80Z";
        assert_eq!(outlines("A", &font(), 100.0).unwrap(), a);
        // Half the size, and a second line, 50 pixels lower.
        assert_eq!(
            outlines("A\nB", &font(), 50.0).unwrap(),
            "M0 40L0 15L20 15L20 40ZM0 90L10 65L20 90Z"
        );
    }

    #[test]
    fn kerning_brings_letters_closer() {
        // OUT-2: B would be at 50, and is at 40.
        let path = outlines("AB", &font(), 100.0).unwrap();
        assert!(path.ends_with("ZM40 80L60 30L80 80Z"), "{path}");
    }

    #[test]
    fn a_script_gets_outlines_for_a_graphic() {
        // OUT-3: from the font file's bytes, as a script calls it.
        struct Screen(Vec<String>);
        impl xt_core::Host for Screen {
            fn message(&mut self, text: &str) {
                self.0.push(text.to_string());
            }
        }
        let mut interp = Interpreter::new();
        register(&mut interp);
        let bytes: Vec<String> = font().iter().map(|b| b.to_string()).collect();
        let script = format!(
            "repeat for each item tByte in \"{}\"
  put numToByte(tByte) after tFont
end repeat
create graphic \"G\"
set the SVGPath of graphic \"G\" to textOutlines(\"A\", tFont, 100)
put the SVGPath of graphic \"G\"",
            bytes.join(",")
        );
        let mut host = Screen(Vec::new());
        interp.run_source(&script, &mut host).expect("it runs");
        assert_eq!(host.0, ["M0 80L0 30L40 30L40 80Z"]);
    }

    #[test]
    fn what_is_not_a_font_says_so() {
        // OUT-4
        let wrong = |font: &[u8]| outlines("A", font, 12.0).unwrap_err();
        assert!(wrong(b"hello").contains("TrueType or OpenType"));
        assert!(wrong(b"wOF2....").contains("web font"));
        assert!(outlines("A", &font(), 0.0).unwrap_err().contains("size"));
    }
}
