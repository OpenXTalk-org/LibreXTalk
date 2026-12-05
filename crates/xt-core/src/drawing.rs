//! Compiled drawings (DRW-5 to DRW-7): the "LCD" data that LiveCode's
//! `drawingSvgCompile` makes and its images hold, turned into SVG, which
//! the page shows as it shows any SVG picture.
//!
//! Written from the format's description in `svgdraw-spec/` (Seth Morrow,
//! 2026-12-05; see CLEANROOM.md), never from its source. Section numbers
//! in the comments ("spec 7") are that document's.
//!
//! A drawing is a header, a table of numbers (floats), and a stream of
//! operation bytes. Operations either change the current state (paints,
//! the transform, the stroke) or draw one shape with it, and every
//! operation takes its numbers from the table in order: nothing says how
//! many, the operations alone decide (spec 4). Here each shape becomes one
//! SVG element with the whole state written out on it (spec 14.7).

use crate::error::XtError;

/// Do these bytes hold a compiled drawing? Its first three bytes say so,
/// and are checked before any picture format (spec 3).
pub fn is_drawing(bytes: &[u8]) -> bool {
    bytes.starts_with(b"LCD")
}

/// A drawing turned into SVG.
pub struct Drawn {
    pub svg: String,
    /// Its size, rounded up to whole pixels, as an image shows it (spec 3).
    pub width: u32,
    pub height: u32,
    /// Why the drawing stopped early, if it did (DRW-6). What came before
    /// is drawn, as LiveCode draws it.
    pub fault: Option<String>,
}

/// A drawing as SVG (DRW-5). `current_color` is what the "current colour"
/// paint draws with: the image's background color (spec 10.6). An error,
/// and nothing to draw, when the header is wrong (DRW-6).
pub fn to_svg(bytes: &[u8], current_color: &str) -> Result<Drawn, XtError> {
    let bad = |why: &str| XtError::new(format!("This drawing can't be shown: {why}"));
    if !is_drawing(bytes) {
        return Err(bad("it doesn't start with LCD"));
    }
    // The header's numbers are little-endian, whatever made them (spec 4).
    let word = |at: usize| -> Option<[u8; 4]> { bytes.get(at..at + 4)?.try_into().ok() };
    let float = |at: usize| word(at).map(f32::from_le_bytes).map(f64::from);
    let count = |at: usize| word(at).map(u32::from_le_bytes).map(|n| n as usize);
    let short = || bad("it is shorter than its header says");
    if bytes.get(3) != Some(&0) {
        return Err(bad("only version 0 exists"));
    }
    let (width, height) = (float(4).ok_or_else(short)?, float(8).ok_or_else(short)?);
    if width < 0.0 || height < 0.0 || !width.is_finite() || !height.is_finite() {
        return Err(bad("its width and height can't be negative"));
    }
    let scalars_count = count(12).ok_or_else(short)?;
    let ops_at = scalars_count
        .checked_mul(4)
        .and_then(|n| n.checked_add(20))
        .ok_or_else(short)?;
    let ops_count = count(ops_at - 4).ok_or_else(short)?;
    // Exactly as long as its counts say: LiveCode draws nothing otherwise.
    if ops_at.checked_add(ops_count) != Some(bytes.len()) {
        return Err(if bytes.len() < ops_at.saturating_add(ops_count) {
            short()
        } else {
            bad("there are bytes after its operations")
        });
    }
    let scalars: Vec<f64> = (0..scalars_count)
        .filter_map(|i| float(16 + 4 * i))
        .collect();
    let (w, h) = (width.ceil() as u32, height.ceil() as u32);
    let mut machine = Machine::new(&bytes[ops_at..], &scalars);
    // A drawing with no width or height draws nothing (spec 4).
    let fault = if w == 0 || h == 0 {
        None
    } else {
        machine.run().err()
    };
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" \
         viewBox=\"0 0 {w} {h}\" preserveAspectRatio=\"none\" color=\"{current_color}\">"
    );
    if !machine.defs.is_empty() {
        svg.push_str(&format!("<defs>{}</defs>", machine.defs));
    }
    svg.push_str(&machine.body);
    // Clips never restored still end here (spec 10.7).
    for saved in &machine.saved {
        if saved.opened {
            svg.push_str("</g>");
        }
    }
    svg.push_str("</svg>");
    Ok(Drawn {
        svg,
        width: w,
        height: h,
        fault,
    })
}

/// A number as SVG writes it: rounded to 4 places, as `drawingDecode`
/// rounds, since the floats are single precision (0.1 is 0.100000001...).
fn num(v: f64) -> String {
    let r = (v * 10000.0).round() / 10000.0;
    // No "-0".
    format!("{}", if r == 0.0 { 0.0 } else { r })
}

/// A color's red, green, and blue, each from 0 to 1, as `#rrggbb`.
fn hex(c: &[f64]) -> String {
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(c[0]), byte(c[1]), byte(c[2]))
}

/// What fills or strokes a shape (spec 8.2).
#[derive(Clone)]
enum Paint {
    None,
    /// Red, green, blue, and alpha, each from 0 to 1.
    Solid([f64; 4]),
    /// A gradient written into the SVG's definitions, by its id.
    Gradient(String),
    /// The image's background color (spec 10.6).
    Current,
}

/// The current state (spec 6), starting from SVG's own values, as a reader
/// should: the drawing's compiler sets all it needs before its first shape.
#[derive(Clone)]
struct State {
    transform: Option<[f64; 6]>,
    fill: Paint,
    fill_opacity: f64,
    even_odd: bool,
    stroke: Paint,
    stroke_opacity: f64,
    stroke_width: f64,
    join: &'static str,
    cap: &'static str,
    dashes: Vec<f64>,
    dash_offset: f64,
    miter_limit: f64,
}

impl State {
    fn start() -> State {
        State {
            transform: None,
            fill: Paint::Solid([0.0, 0.0, 0.0, 1.0]),
            fill_opacity: 1.0,
            even_odd: false,
            stroke: Paint::None,
            stroke_opacity: 1.0,
            stroke_width: 1.0,
            join: "miter",
            cap: "butt",
            dashes: Vec::new(),
            dash_offset: 0.0,
            miter_limit: 4.0,
        }
    }

    /// The transform as an SVG attribute, if there is one.
    fn transform_attr(&self) -> String {
        match self.transform {
            Some(m) => format!(" transform=\"matrix({})\"", m.map(num).join(" ")),
            None => String::new(),
        }
    }

    /// Everything a drawn shape needs, as SVG attributes: the drawing fills
    /// then strokes every shape (spec 10.2).
    fn attrs(&self) -> String {
        let mut a = self.transform_attr();
        a.push_str(&paint_attrs("fill", &self.fill, self.fill_opacity));
        if self.even_odd {
            a.push_str(" fill-rule=\"evenodd\"");
        }
        a.push_str(&paint_attrs("stroke", &self.stroke, self.stroke_opacity));
        if !matches!(self.stroke, Paint::None) {
            if self.stroke_width == 0.0 {
                // A width of 0 draws a hairline in LiveCode, not nothing as
                // in SVG (spec 10.4).
                a.push_str(" stroke-width=\"1\" vector-effect=\"non-scaling-stroke\"");
            } else {
                a.push_str(&format!(" stroke-width=\"{}\"", num(self.stroke_width)));
            }
            a.push_str(&format!(
                " stroke-linejoin=\"{}\" stroke-linecap=\"{}\" stroke-miterlimit=\"{}\"",
                self.join,
                self.cap,
                num(self.miter_limit)
            ));
            if !self.dashes.is_empty() {
                let dashes: Vec<String> = self.dashes.iter().map(|d| num(*d)).collect();
                a.push_str(&format!(" stroke-dasharray=\"{}\"", dashes.join(" ")));
                if self.dash_offset != 0.0 {
                    a.push_str(&format!(" stroke-dashoffset=\"{}\"", num(self.dash_offset)));
                }
            }
        }
        a
    }
}

/// `fill` or `stroke` with its paint. A solid color's alpha and the opacity
/// both apply (spec 8.2), so they are multiplied.
fn paint_attrs(what: &str, paint: &Paint, opacity: f64) -> String {
    let (value, opacity) = match paint {
        Paint::None => return format!(" {what}=\"none\""),
        Paint::Solid(c) => (hex(c), c[3] * opacity),
        Paint::Gradient(id) => (format!("url(#{id})"), opacity),
        Paint::Current => ("currentColor".to_string(), opacity),
    };
    if opacity == 1.0 {
        format!(" {what}=\"{value}\"")
    } else {
        format!(" {what}=\"{value}\" {what}-opacity=\"{}\"", num(opacity))
    }
}

/// A state saved by clip-begin, and whether its clip has been applied: an
/// SVG group, closed when the state comes back (spec 10.7).
struct Saved {
    state: State,
    opened: bool,
}

/// Runs a drawing's operations, writing SVG.
struct Machine<'a> {
    ops: &'a [u8],
    at: usize,
    scalars: &'a [f64],
    next: usize,
    state: State,
    saved: Vec<Saved>,
    /// The outlines of a clip path being made: shapes aren't drawn then.
    collecting: Option<Vec<String>>,
    defs: String,
    body: String,
    ids: usize,
}

impl<'a> Machine<'a> {
    fn new(ops: &'a [u8], scalars: &'a [f64]) -> Machine<'a> {
        Machine {
            ops,
            at: 0,
            scalars,
            next: 0,
            state: State::start(),
            saved: Vec::new(),
            collecting: None,
            defs: String::new(),
            body: String::new(),
            ids: 0,
        }
    }

    /// Run to the end, or to the first fault, which stops the drawing there;
    /// the shape that failed isn't drawn (DRW-6, spec 11). Running out of
    /// operations without an end is no fault: all before it is drawn.
    fn run(&mut self) -> Result<(), String> {
        while self.at < self.ops.len() {
            let at = self.at;
            let op = self.byte()?;
            match self.step(op) {
                Ok(true) => return Ok(()),
                Ok(false) => {}
                Err(why) => return Err(format!("it stops at operation byte {at}: {why}")),
            }
        }
        Ok(())
    }

    fn byte(&mut self) -> Result<u8, String> {
        let b = *self.ops.get(self.at).ok_or("its operations run out")?;
        self.at += 1;
        Ok(b)
    }

    fn number(&mut self) -> Result<f64, String> {
        let n = *self.scalars.get(self.next).ok_or("its numbers run out")?;
        self.next += 1;
        Ok(n)
    }

    fn numbers(&mut self, n: usize) -> Result<Vec<f64>, String> {
        // Checked first, so a count far too big takes no memory.
        if self.next.saturating_add(n) > self.scalars.len() {
            return Err("its numbers run out".to_string());
        }
        let out = self.scalars[self.next..self.next + n].to_vec();
        self.next += n;
        Ok(out)
    }

    /// A count: 7 bits a byte, the lowest first, the top bit on every byte
    /// but the last; at most four bytes (spec 5).
    fn count(&mut self) -> Result<usize, String> {
        let mut value = 0usize;
        for i in 0..4 {
            let b = self.byte()?;
            value |= usize::from(b & 0x7F) << (7 * i);
            if b & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err("a count is longer than four bytes".to_string())
    }

    fn id(&mut self, prefix: &str) -> String {
        self.ids += 1;
        format!("{prefix}{}", self.ids)
    }

    /// One operation (spec 7). True at the end.
    fn step(&mut self, op: u8) -> Result<bool, String> {
        match op {
            0x00 => return Ok(true),
            0x01 => self.state.transform = self.transform()?,
            0x02 => self.state.fill = self.paint()?,
            0x03 => self.state.fill_opacity = self.number()?,
            0x04 => {
                self.state.even_odd = match self.byte()? {
                    0 => false,
                    1 => true,
                    b => return Err(format!("no fill rule {b}")),
                }
            }
            0x05 => self.state.stroke = self.paint()?,
            0x06 => self.state.stroke_opacity = self.number()?,
            0x07 => self.state.stroke_width = self.number()?,
            0x08 => {
                self.state.join = match self.byte()? {
                    0 => "bevel",
                    1 => "round",
                    2 => "miter",
                    b => return Err(format!("no line join {b}")),
                }
            }
            0x09 => {
                self.state.cap = match self.byte()? {
                    0 => "butt",
                    1 => "round",
                    2 => "square",
                    b => return Err(format!("no line cap {b}")),
                }
            }
            0x0A => {
                // A count of 0 is solid again (spec 7).
                let n = self.count()?;
                self.state.dashes = self.numbers(n)?;
            }
            0x0B => self.state.dash_offset = self.number()?,
            0x0C => self.state.miter_limit = self.number()?,
            0x0D => {
                let v = self.numbers(4)?;
                let e = format!(
                    "rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"",
                    num(v[0]),
                    num(v[1]),
                    num(v[2]),
                    num(v[3])
                );
                self.shape(e);
            }
            0x0E => {
                // SVG reduces radii too big for the rect, as LiveCode does
                // (spec 10.2).
                let v = self.numbers(6)?;
                let e = format!(
                    "rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" ry=\"{}\"",
                    num(v[0]),
                    num(v[1]),
                    num(v[2]),
                    num(v[3]),
                    num(v[4]),
                    num(v[5])
                );
                self.shape(e);
            }
            0x0F => {
                let v = self.numbers(3)?;
                let e = format!(
                    "circle cx=\"{}\" cy=\"{}\" r=\"{}\"",
                    num(v[0]),
                    num(v[1]),
                    num(v[2])
                );
                self.shape(e);
            }
            0x10 => {
                let v = self.numbers(4)?;
                let e = format!(
                    "ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"",
                    num(v[0]),
                    num(v[1]),
                    num(v[2]),
                    num(v[3])
                );
                self.shape(e);
            }
            0x11 => {
                let v = self.numbers(4)?;
                let e = format!(
                    "line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"",
                    num(v[0]),
                    num(v[1]),
                    num(v[2]),
                    num(v[3])
                );
                self.shape(e);
            }
            0x12 | 0x13 => {
                // The count is of numbers, two a point, so it is even. SVG
                // fills a polyline as if closed, as LiveCode does.
                let n = self.count()?;
                if n % 2 == 1 {
                    return Err(format!("a point list can't have {n} numbers"));
                }
                let v = self.numbers(n)?;
                let points: Vec<String> = v
                    .chunks(2)
                    .map(|p| format!("{},{}", num(p[0]), num(p[1])))
                    .collect();
                let tag = if op == 0x12 { "polyline" } else { "polygon" };
                self.shape(format!("{tag} points=\"{}\"", points.join(" ")));
            }
            0x14 => {
                let d = self.path()?;
                self.shape(format!("path d=\"{d}\""));
            }
            0x15 => self.clip_begin(),
            0x16 => self.clip_end(),
            0x17 => self.clip_restore(),
            _ => return Err(format!("no operation {op}")),
        }
        Ok(false)
    }

    /// A transform (spec 8.1): none, or the six numbers of SVG's matrix.
    fn transform(&mut self) -> Result<Option<[f64; 6]>, String> {
        match self.byte()? {
            0 => Ok(None),
            1 => {
                let v = self.numbers(6)?;
                Ok(Some([v[0], v[1], v[2], v[3], v[4], v[5]]))
            }
            b => Err(format!("no transform kind {b}")),
        }
    }

    /// A paint (spec 8.2). A gradient is written into the definitions.
    fn paint(&mut self) -> Result<Paint, String> {
        match self.byte()? {
            0 => Ok(Paint::None),
            1 => {
                let v = self.numbers(4)?;
                Ok(Paint::Solid([v[0], v[1], v[2], v[3]]))
            }
            kind @ 2..=4 => self.gradient(kind),
            5 => Ok(Paint::Current),
            b => Err(format!("no paint kind {b}")),
        }
    }

    /// A gradient (spec 8.3, 10.5): placed by its own transform in the
    /// shape's space (so `userSpaceOnUse`), from x 0 to 1 for a linear one,
    /// out to radius 1 for the others. All the stops' colors come first,
    /// then their offsets.
    fn gradient(&mut self, kind: u8) -> Result<Paint, String> {
        let spread = match self.byte()? {
            0 => "pad",
            1 => "reflect",
            2 => "repeat",
            b => return Err(format!("no spread method {b}")),
        };
        let transform = self.transform()?;
        let n = self.count()?;
        let colors = self.numbers(n.saturating_mul(4))?;
        let offsets = self.numbers(n)?;
        let mut stops: Vec<(f64, &[f64])> = offsets.iter().copied().zip(colors.chunks(4)).collect();
        let shape = match kind {
            2 => "linearGradient x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\"".to_string(),
            3 => "radialGradient cx=\"0\" cy=\"0\" r=\"1\"".to_string(),
            _ => {
                // A conical gradient: a focal circle too. LiveCode draws
                // its stops the other way round from SVG, offset 0 at the
                // outer circle (spec 10.5); this shows it as LiveCode does.
                let f = self.numbers(3)?;
                stops = stops.into_iter().rev().map(|(o, c)| (1.0 - o, c)).collect();
                format!(
                    "radialGradient cx=\"0\" cy=\"0\" r=\"1\" fx=\"{}\" fy=\"{}\" fr=\"{}\"",
                    num(f[0]),
                    num(f[1]),
                    num(f[2])
                )
            }
        };
        let tag = shape
            .split(' ')
            .next()
            .unwrap_or("linearGradient")
            .to_string();
        let id = self.id("g");
        let place = match transform {
            Some(m) => format!(" gradientTransform=\"matrix({})\"", m.map(num).join(" ")),
            None => String::new(),
        };
        let stops: String = stops
            .iter()
            .map(|(o, c)| {
                format!(
                    "<stop offset=\"{}\" stop-color=\"{}\" stop-opacity=\"{}\"/>",
                    num(*o),
                    hex(c),
                    num(c[3])
                )
            })
            .collect();
        self.defs.push_str(&format!(
            "<{shape} id=\"{id}\" gradientUnits=\"userSpaceOnUse\" spreadMethod=\"{spread}\"{place}>{stops}</{tag}>"
        ));
        Ok(Paint::Gradient(id))
    }

    /// A path's commands (spec 9), all absolute, up to its end. One that
    /// doesn't start with a move starts from 0,0. A path cut off isn't drawn.
    fn path(&mut self) -> Result<String, String> {
        let mut d: Vec<String> = Vec::new();
        loop {
            let code = self.byte()?;
            if code == 0 {
                return Ok(d.join(" "));
            }
            if d.is_empty() && code != 1 {
                d.push("M0 0".to_string());
            }
            let (letter, count) = match code {
                1 => ("M", 2),
                2 => ("L", 2),
                3 => ("H", 1),
                4 => ("V", 1),
                5 => ("C", 6),
                6 => ("S", 4),
                7 => ("Q", 4),
                8 => ("T", 2),
                9..=12 => ("A", 5),
                13 => ("Z", 0),
                _ => return Err(format!("no path command {code}")),
            };
            let v: Vec<String> = self.numbers(count)?.into_iter().map(num).collect();
            if letter == "A" {
                // The arc's two flags are in its code, not its numbers.
                let (large, sweep) = match code {
                    9 => (0, 0),
                    10 => (1, 0),
                    11 => (0, 1),
                    _ => (1, 1),
                };
                d.push(format!(
                    "A{} {} {} {large} {sweep} {} {}",
                    v[0], v[1], v[2], v[3], v[4]
                ));
            } else {
                d.push(format!("{letter}{}", v.join(" ")));
            }
        }
    }

    /// Draw a shape, or add its outline to the clip path being made.
    fn shape(&mut self, element: String) {
        match &mut self.collecting {
            Some(outlines) => {
                let place = self.state.transform_attr();
                outlines.push(format!("<{element}{place}/>"));
            }
            None => {
                let attrs = self.state.attrs();
                self.body.push_str(&format!("<{element}{attrs}/>"));
            }
        }
    }

    /// Start a clip path: the state is saved and the transform reset (spec
    /// 10.7). One inside a clip path being made is ignored.
    fn clip_begin(&mut self) {
        if self.collecting.is_some() {
            return;
        }
        self.saved.push(Saved {
            state: self.state.clone(),
            opened: false,
        });
        self.state.transform = None;
        self.collecting = Some(Vec::new());
    }

    /// End a clip path: what follows is drawn inside it, and inside any
    /// clip already in force. Its rule is always non-zero (spec 10.7).
    fn clip_end(&mut self) {
        let Some(outlines) = self.collecting.take() else {
            return;
        };
        let id = self.id("c");
        self.defs.push_str(&format!(
            "<clipPath id=\"{id}\" clipPathUnits=\"userSpaceOnUse\" clip-rule=\"nonzero\">{}</clipPath>",
            outlines.concat()
        ));
        self.body.push_str(&format!("<g clip-path=\"url(#{id})\">"));
        if let Some(saved) = self.saved.last_mut() {
            saved.opened = true;
        }
    }

    /// Give back the state, and the clip, that the last clip-begin saved.
    fn clip_restore(&mut self) {
        let Some(saved) = self.saved.pop() else {
            return;
        };
        // A clip path never ended is dropped.
        self.collecting = None;
        if saved.opened {
            self.body.push_str("</g>");
        }
        self.state = saved.state;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A drawing from its numbers and operation bytes.
    fn lcd(width: f32, height: f32, scalars: &[f32], ops: &[u8]) -> Vec<u8> {
        let mut out = b"LCD\0".to_vec();
        out.extend(width.to_le_bytes());
        out.extend(height.to_le_bytes());
        out.extend((scalars.len() as u32).to_le_bytes());
        for s in scalars {
            out.extend(s.to_le_bytes());
        }
        out.extend((ops.len() as u32).to_le_bytes());
        out.extend(ops);
        out
    }

    fn body(svg: &str) -> &str {
        let start = svg.find('>').map_or(0, |i| i + 1);
        &svg[start..svg.len() - "</svg>".len()]
    }

    #[test]
    fn a_rectangle_with_no_state_is_filled_black() {
        // DRW-5: SVG's starting state (spec 6).
        let d = to_svg(
            &lcd(10.0, 10.0, &[1.0, 2.0, 3.0, 4.0], &[0x0D, 0x00]),
            "#c0c0c0",
        )
        .unwrap();
        assert_eq!(
            d.svg,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\" viewBox=\"0 0 10 10\" \
             preserveAspectRatio=\"none\" color=\"#c0c0c0\"><rect x=\"1\" y=\"2\" width=\"3\" height=\"4\" \
             fill=\"#000000\" stroke=\"none\"/></svg>"
        );
        assert!(d.fault.is_none());
    }

    #[test]
    fn the_size_is_rounded_up() {
        let d = to_svg(&lcd(10.2, 3.0, &[], &[0x00]), "red").unwrap();
        assert_eq!((d.width, d.height), (11, 3));
    }

    #[test]
    fn a_wrong_header_draws_nothing() {
        // DRW-6, spec 11: before drawing.
        let good = lcd(10.0, 10.0, &[0.0, 0.0, 1.0, 1.0], &[0x0D, 0x00]);
        let mut trailing = good.clone();
        trailing.push(0);
        assert!(to_svg(&trailing, "red").is_err());
        let mut version = good.clone();
        version[3] = 1;
        assert!(to_svg(&version, "red").is_err());
        assert!(to_svg(&good[..good.len() - 1], "red").is_err());
        assert!(to_svg(&lcd(-10.0, 10.0, &[], &[0]), "red").is_err());
        assert!(to_svg(b"PNG", "red").is_err());
        assert!(to_svg(b"LC", "red").is_err());
        // A width of 0 draws nothing, without a fault.
        let empty = to_svg(&lcd(0.0, 10.0, &[0.0, 0.0, 1.0, 1.0], &[0x0D, 0x00]), "red").unwrap();
        assert_eq!(body(&empty.svg), "");
    }

    #[test]
    fn a_fault_stops_the_drawing_there() {
        // DRW-6, spec 11: what came before stays; the shape that failed and
        // all after it aren't drawn.
        let s = [0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0];
        let rects = |bad: &[u8]| {
            let mut ops = vec![0x0D];
            ops.extend(bad);
            ops.extend([0x0D, 0x00]);
            to_svg(&lcd(10.0, 10.0, &s, &ops), "red").unwrap()
        };
        for bad in [
            &[0x63][..],
            &[0x13, 0x05],
            &[0x13, 0x80, 0x80, 0x80, 0x80, 0x01],
            &[0x14, 0x01, 0x63],
        ] {
            let d = rects(bad);
            assert_eq!(d.svg.matches("<rect").count(), 1, "{bad:?}");
            assert!(d.fault.is_some(), "{bad:?}");
        }
        // A rectangle with only two numbers left.
        let d = to_svg(
            &lcd(
                10.0,
                10.0,
                &[0.0, 0.0, 1.0, 1.0, 5.0, 5.0],
                &[0x0D, 0x0D, 0x00],
            ),
            "red",
        )
        .unwrap();
        assert_eq!(d.svg.matches("<rect").count(), 1);
        // No end is no fault; numbers left over are none either.
        let d = to_svg(&lcd(10.0, 10.0, &s, &[0x0D]), "red").unwrap();
        assert!(d.fault.is_none() && d.svg.contains("<rect"));
    }

    #[test]
    fn counts_take_seven_bits_a_byte_lowest_first() {
        // Spec 5: 80 as 50, and as D0 00, which LiveCode reads too.
        let points: Vec<f32> = (0..80).map(|i| i as f32).collect();
        for count in [&[0x50][..], &[0xD0, 0x00]] {
            let mut ops = vec![0x13];
            ops.extend(count);
            ops.push(0x00);
            let d = to_svg(&lcd(100.0, 100.0, &points, &ops), "red").unwrap();
            assert!(d.fault.is_none());
            assert!(d.svg.contains("points=\"0,1 2,3 "), "{}", d.svg);
            assert!(d.svg.contains(" 78,79\""));
        }
    }

    #[test]
    fn paths_start_at_zero_and_arcs_keep_their_flags_in_the_code() {
        let s = [10.0, 0.0, 10.0, 10.0, 5.0, 5.0, 0.0, 20.0, 0.0];
        let d = to_svg(
            &lcd(30.0, 30.0, &s, &[0x14, 0x02, 0x02, 0x0A, 0x0D, 0x00, 0x00]),
            "red",
        )
        .unwrap();
        assert!(
            d.svg.contains("d=\"M0 0 L10 0 L10 10 A5 5 0 1 0 20 0 Z\""),
            "{}",
            d.svg
        );
    }

    #[test]
    fn opacity_and_alpha_multiply_and_a_zero_stroke_is_a_hairline() {
        // Spec 8.2, 10.4.
        // Fill red at alpha 0.5, opacity 0.5; stroke width 0; stroke blue.
        let s = [
            1.0, 0.0, 0.0, 0.5, 0.5, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 9.0, 9.0,
        ];
        let ops = [0x02, 0x01, 0x03, 0x07, 0x05, 0x01, 0x0D, 0x00];
        let d = to_svg(&lcd(10.0, 10.0, &s, &ops), "red").unwrap();
        assert!(
            d.svg.contains("fill=\"#ff0000\" fill-opacity=\"0.25\""),
            "{}",
            d.svg
        );
        assert!(
            d.svg.contains(
                "stroke=\"#0000ff\" stroke-width=\"1\" vector-effect=\"non-scaling-stroke\""
            ),
            "{}",
            d.svg
        );
    }

    #[test]
    fn a_clip_wraps_what_follows_until_it_is_restored() {
        // Spec 10.7: the clip's shapes aren't drawn; the state comes back.
        let s = [
            0.0, 0.0, 5.0, 10.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 10.0, 10.0, 0.0, 0.0, 10.0, 10.0,
        ];
        let ops = [0x15, 0x0D, 0x16, 0x02, 0x01, 0x0D, 0x17, 0x0D, 0x00];
        let d = to_svg(&lcd(10.0, 10.0, &s, &ops), "red").unwrap();
        assert_eq!(
            body(&d.svg),
            "<defs><clipPath id=\"c1\" clipPathUnits=\"userSpaceOnUse\" clip-rule=\"nonzero\">\
             <rect x=\"0\" y=\"0\" width=\"5\" height=\"10\"/></clipPath></defs>\
             <g clip-path=\"url(#c1)\"><rect x=\"0\" y=\"0\" width=\"10\" height=\"10\" fill=\"#ff0000\" stroke=\"none\"/></g>\
             <rect x=\"0\" y=\"0\" width=\"10\" height=\"10\" fill=\"#000000\" stroke=\"none\"/>"
        );
        // Unmatched ends and restores are ignored; a clip never restored is
        // still closed.
        let d = to_svg(
            &lcd(10.0, 10.0, &s[..4], &[0x17, 0x16, 0x15, 0x16, 0x00]),
            "red",
        )
        .unwrap();
        assert!(
            d.fault.is_none() && d.svg.ends_with("<g clip-path=\"url(#c1)\"></g></svg>"),
            "{}",
            d.svg
        );
    }

    /// The samples written for the format's description, compiled by
    /// LiveCode's library (svgdraw-spec/samples).
    // Files can't be read where the tests run as WebAssembly.
    #[cfg(not(target_family = "wasm"))]
    fn sample(name: &str) -> Vec<u8> {
        let path = format!(
            "{}/../../svgdraw-spec/samples/compiled/{name}.lcd",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    // Files can't be read where the tests run as WebAssembly.
    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn the_minimal_sample_is_one_red_rectangle() {
        // Spec 14.1.
        let d = to_svg(&sample("minimal"), "#c0c0c0").unwrap();
        assert_eq!(
            body(&d.svg),
            "<rect x=\"1\" y=\"2\" width=\"3\" height=\"4\" fill=\"#ff0000\" stroke=\"none\"/>"
        );
    }

    // Files can't be read where the tests run as WebAssembly.
    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn every_sample_draws_without_a_fault() {
        for (name, shapes) in [
            ("minimal", 1),
            ("shapes", 6),
            ("paths", 3),
            ("gradients", 3),
            ("clip", 1),
            ("clip-without-option", 1),
            ("longpoly", 1),
        ] {
            let d = to_svg(&sample(name), "#c0c0c0").unwrap();
            assert!(d.fault.is_none(), "{name}: {:?}", d.fault);
            let drawn = body(&d.svg);
            let drawn = drawn.split("</defs>").last().unwrap_or(drawn);
            assert_eq!(drawn.matches(" fill=").count(), shapes, "{name}: {}", d.svg);
        }
    }

    // Files can't be read where the tests run as WebAssembly.
    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn the_samples_shapes_and_gradients_are_as_described() {
        // Spec 14.2: the viewBox's scale, current color, dashes; the
        // rotated polygon's whole transform.
        let shapes = to_svg(&sample("shapes"), "#c0c0c0").unwrap().svg;
        assert!(shapes.contains("<rect x=\"2\" y=\"2\" width=\"30\" height=\"20\" rx=\"4\" ry=\"4\" transform=\"matrix(2 0 0 2 0 0)\""), "{shapes}");
        assert!(shapes.contains("<circle cx=\"50\" cy=\"12\" r=\"10\" transform=\"matrix(2 0 0 2 0 0)\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\""));
        assert!(shapes.contains("stroke-dasharray=\"3 1\""));
        assert!(shapes.contains("<polyline points=\"2,40 20,50 40,40 60,50\""));
        assert!(shapes.contains("<polygon points=\"70,35 95,45 70,55\" transform=\"matrix(1.9696 0.3473 -0.3473 1.9696 18.0591 -26.4164)\" fill=\"#ffa500\""));
        // Spec 14.3: absolute points; the arcs' flags.
        let paths = to_svg(&sample("paths"), "#c0c0c0").unwrap().svg;
        assert!(
            paths.contains("d=\"M40 10 C45 0 55 0 60 10 S75 20 80 10 Q85 0 90 10 T95 20 T97 22\""),
            "{paths}"
        );
        assert!(paths.contains("d=\"M10 50 A10 5 30 0 0 30 50 A10 5 0 1 0 50 50 A10 10 0 0 1 70 50 A10 10 0 1 1 90 50\""));
        // Spec 14.4: the three gradients; the conical one's stops reversed.
        let g = to_svg(&sample("gradients"), "#c0c0c0").unwrap().svg;
        assert!(g.contains("<linearGradient x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\" id=\"g1\" gradientUnits=\"userSpaceOnUse\" spreadMethod=\"pad\" gradientTransform=\"matrix(30 0 0 -40 0 0)\"><stop offset=\"0\" stop-color=\"#ff0000\" stop-opacity=\"1\"/><stop offset=\"1\" stop-color=\"#0000ff\" stop-opacity=\"0.5\"/></linearGradient>"), "{g}");
        assert!(
            g.contains("spreadMethod=\"reflect\" gradientTransform=\"matrix(15 0 0 20 50 20)\"")
        );
        assert!(g.contains("fx=\"-0.3333\" fy=\"-0.3333\" fr=\"0\""));
        assert!(g.contains("<stop offset=\"0\" stop-color=\"#008000\" stop-opacity=\"1\"/><stop offset=\"0.8\" stop-color=\"#ffff00\""), "{g}");
        // Spec 14.5: a teal square inside a circle.
        let clip = to_svg(&sample("clip"), "#c0c0c0").unwrap().svg;
        assert!(clip.contains("<clipPath id=\"c1\" clipPathUnits=\"userSpaceOnUse\" clip-rule=\"nonzero\"><circle cx=\"25\" cy=\"25\" r=\"20\"/></clipPath>"), "{clip}");
        assert!(clip.contains("<g clip-path=\"url(#c1)\"><rect x=\"0\" y=\"0\" width=\"50\" height=\"50\" fill=\"#008080\""));
        // Spec 14.6: forty points as one path.
        let long = to_svg(&sample("longpoly"), "#c0c0c0").unwrap().svg;
        assert_eq!(long.matches(" L").count(), 39, "{long}");
        assert!(long.contains(" Z\""));
    }
}
