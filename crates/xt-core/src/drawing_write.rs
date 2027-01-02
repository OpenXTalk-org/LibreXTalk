//! SVG turned into a compiled drawing (DRW-9, DRW-10): the "LCD" data that
//! OpenXTalk's `drawingSvgCompile` makes, so an image that holds SVG shows
//! as a drawing there too.
//!
//! Written from the format's description in `svgdraw-spec/`, as its reader
//! `drawing.rs` is, and from the SVG standard; never from the compiler's
//! source. Section numbers in the comments are that document's.
//!
//! The work goes in two steps: the SVG text becomes a tree of elements,
//! then the tree is walked, each shape drawn with the state its attributes
//! give it. What the format can't say (text, filters, masks, patterns,
//! pictures) is left out and named, never dropped silently.

use std::collections::{BTreeSet, HashMap};

use crate::color;
use crate::error::XtError;

/// A drawing made from SVG.
pub struct Compiled {
    pub data: Vec<u8>,
    /// What the drawing had to leave out: `text`, `filter`, ...
    pub left_out: Vec<String>,
}

/// `use` can repeat shapes many times over, so a small file could ask for
/// an endless drawing.
const MOST_SHAPES: usize = 50_000;
const DEEPEST: usize = 64;

/// Its size in pixels: a percentage, or no size, is of its viewBox.
fn size_of(doc: &Element) -> (f64, f64) {
    let (vw, vh) = view_box(doc).map_or((100.0, 100.0), |v| (v[2], v[3]));
    let side = |name: &str, whole: f64| match doc.attr(name) {
        Some(t) if t.trim() != "auto" => length(t, whole).unwrap_or(whole),
        _ => whole,
    };
    (side("width", vw), side("height", vh))
}

/// The size SVG text gives itself (MSR-3).
pub(crate) fn svg_size(svg: &str) -> Option<(f64, f64)> {
    let (w, h) = size_of(&parse_xml(svg).ok()?);
    (w > 0.0 && h > 0.0).then_some((w, h))
}

/// SVG text as a compiled drawing (DRW-9).
pub fn from_svg(svg: &str) -> Result<Compiled, XtError> {
    let bad = |why: &str| XtError::new(format!("This SVG can't be made into a drawing: {why}"));
    let doc = parse_xml(svg).map_err(bad)?;
    let mut out = Writer {
        ids: HashMap::new(),
        rules: Vec::new(),
        scalars: Vec::new(),
        ops: Vec::new(),
        written: None,
        saved: Vec::new(),
        clipping: false,
        shapes: 0,
        left_out: BTreeSet::new(),
    };
    index(&doc, &mut out.ids, &mut out.rules);
    let style = out.style_of(&doc, &Style::start(), 1.0);
    let view = view_box(&doc);
    let (vw, vh) = view.map_or((100.0, 100.0), |v| (v[2], v[3]));
    let (width, height) = size_of(&doc);
    if !(width > 0.0 && height > 0.0) {
        return Err(bad("it has no size"));
    }
    let place = view.map_or(IDENTITY, |v| fit(v, width, height, &doc));
    let size = (vw, vh);
    out.children(&doc, &style, place, size, 0);
    out.ops.push(0x00);
    let mut data = b"LCD\0".to_vec();
    data.extend((width as f32).to_le_bytes());
    data.extend((height as f32).to_le_bytes());
    data.extend((out.scalars.len() as u32).to_le_bytes());
    for s in &out.scalars {
        data.extend(s.to_le_bytes());
    }
    data.extend((out.ops.len() as u32).to_le_bytes());
    data.extend(&out.ops);
    Ok(Compiled {
        data,
        left_out: out.left_out.into_iter().collect(),
    })
}

// ----- the tree -------------------------------------------------------

#[derive(Default)]
struct Element {
    /// Its name with no namespace prefix: `svg:rect` is `rect`.
    name: String,
    attrs: Vec<(String, String)>,
    children: Vec<Element>,
    /// Only a style sheet's is used.
    text: String,
}

impl Element {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// The id a `href="#id"` points to.
    fn href(&self) -> Option<&str> {
        let link = self.attr("href").or_else(|| self.attr("xlink:href"))?;
        link.trim().strip_prefix('#')
    }
}

/// As much of XML as SVG files use: elements, attributes, text, comments,
/// CDATA; a document type and processing instructions are passed over.
fn parse_xml(text: &str) -> Result<Element, &'static str> {
    // The document itself, which holds the one `svg` element.
    let mut open = vec![Element::default()];
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        if let Some(e) = open.last_mut() {
            if e.name == "style" {
                e.text.push_str(&unescape(&rest[..at]));
            }
        }
        rest = &rest[at..];
        let past = |end: &str| rest.find(end).map(|i| i + end.len());
        if rest.starts_with("<!--") {
            rest = &rest[past("-->").ok_or("a comment doesn't end")?..];
        } else if rest.starts_with("<![CDATA[") {
            let end = past("]]>").ok_or("a CDATA part doesn't end")?;
            if let Some(e) = open.last_mut() {
                e.text.push_str(&rest[9..end - 3]);
            }
            rest = &rest[end..];
        } else if rest.starts_with("<?") {
            rest = &rest[past("?>").ok_or("a tag doesn't end")?..];
        } else if rest.starts_with("<!") {
            // A document type's own part is in square brackets.
            let close = past(">").ok_or("a tag doesn't end")?;
            let end = match rest[..close].contains('[') {
                true => {
                    let inner = past("]").ok_or("a tag doesn't end")?;
                    inner + rest[inner..].find('>').ok_or("a tag doesn't end")? + 1
                }
                false => close,
            };
            rest = &rest[end..];
        } else if rest.starts_with("</") {
            rest = &rest[past(">").ok_or("a tag doesn't end")?..];
            // One end too many is passed over.
            if open.len() > 1 {
                close(&mut open);
            }
        } else {
            let end = tag_end(rest).ok_or("a tag doesn't end")?;
            let inside = &rest[1..end];
            let (inside, empty) = match inside.strip_suffix('/') {
                Some(i) => (i, true),
                None => (inside, false),
            };
            open.push(start_tag(inside));
            if open.len() > 1000 {
                return Err("its elements are too deep");
            }
            if empty {
                close(&mut open);
            }
            rest = &rest[end + 1..];
        }
    }
    while open.len() > 1 {
        close(&mut open);
    }
    let doc = open.pop().unwrap_or_default();
    doc.children
        .into_iter()
        .find(|e| e.name == "svg")
        .ok_or("it has no svg element")
}

/// End the innermost open element: it goes into the one around it.
fn close(open: &mut Vec<Element>) {
    if let Some(done) = open.pop() {
        if let Some(parent) = open.last_mut() {
            parent.children.push(done);
        }
    }
}

/// Where a tag's `>` is, not one inside an attribute's quotes.
fn tag_end(text: &str) -> Option<usize> {
    let mut quote = None;
    for (i, b) in text.bytes().enumerate() {
        match (quote, b) {
            (None, b'>') => return Some(i),
            (None, b'"' | b'\'') => quote = Some(b),
            (Some(q), _) if q == b => quote = None,
            _ => {}
        }
    }
    None
}

fn start_tag(inside: &str) -> Element {
    let space = |c: char| c.is_ascii_whitespace();
    let (name, mut rest) = inside.split_once(space).unwrap_or((inside, ""));
    let mut e = Element {
        name: name.rsplit(':').next().unwrap_or(name).to_string(),
        ..Element::default()
    };
    while let Some((name, after)) = rest.split_once('=') {
        let after = after.trim_start();
        let Some(quote) = after.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
            break;
        };
        let Some((value, more)) = after[1..].split_once(quote) else {
            break;
        };
        e.attrs.push((name.trim().to_string(), unescape(value)));
        rest = more;
    }
    e
}

fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.find(';').filter(|e| *e < 12);
        let found = end.and_then(|e| {
            let name = &rest[1..e];
            let code = match name.strip_prefix('#') {
                Some(n) => match n.strip_prefix(['x', 'X']) {
                    Some(h) => u32::from_str_radix(h, 16).ok(),
                    None => n.parse().ok(),
                },
                None => None,
            };
            match name {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "amp" => Some('&'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => code.and_then(char::from_u32),
            }
        });
        match (found, end) {
            (Some(c), Some(e)) => {
                out.push(c);
                rest = &rest[e + 1..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

/// One rule of a style sheet: its selector and what it sets.
type Rule = (String, Vec<(String, String)>);

/// Every element by its id, and the style sheets' rules.
fn index<'a>(e: &'a Element, ids: &mut HashMap<&'a str, &'a Element>, rules: &mut Vec<Rule>) {
    if let Some(id) = e.attr("id") {
        ids.entry(id).or_insert(e);
    }
    if e.name == "style" {
        let mut text = e.text.clone();
        while let Some(at) = text.find("/*") {
            let end = text[at..].find("*/").map_or(text.len(), |i| at + i + 2);
            text.replace_range(at..end, "");
        }
        for part in text.split('}') {
            if let Some((names, body)) = part.split_once('{') {
                for name in names.split(',') {
                    rules.push((name.trim().to_string(), declarations(body)));
                }
            }
        }
    }
    for child in &e.children {
        index(child, ids, rules);
    }
}

/// `fill: red; stroke: none` as names and values.
fn declarations(text: &str) -> Vec<(String, String)> {
    text.split(';')
        .filter_map(|d| d.split_once(':'))
        .map(|(n, v)| {
            let v = v.trim().trim_end_matches("!important").trim();
            (n.trim().to_lowercase(), v.to_string())
        })
        .collect()
}

/// Whether a rule is for an element: `rect`, `.cls`, `#id`, `rect.cls`, or
/// `*`, the simple ones drawing programs write.
fn selects(selector: &str, e: &Element) -> bool {
    if selector.is_empty() || selector.contains([' ', '>', '+', '~', ':', '[']) {
        return false;
    }
    let mut rest = selector;
    let mut kind = ' '; // an element's name comes first, with no mark
    loop {
        let end = rest.find(['.', '#']).unwrap_or(rest.len());
        let name = &rest[..end];
        let fits = match kind {
            '.' => e
                .attr("class")
                .is_some_and(|c| c.split_whitespace().any(|c| c == name)),
            '#' => e.attr("id") == Some(name),
            _ => name.is_empty() || name == "*" || name == e.name,
        };
        if !fits {
            return false;
        }
        match rest[end..].chars().next() {
            Some(c) => kind = c,
            None => return true,
        }
        rest = &rest[end + 1..];
    }
}

// ----- numbers, lengths, transforms -----------------------------------

type Matrix = [f64; 6];
const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// `a` after `b`: a point goes through `b` first.
fn times(a: Matrix, b: Matrix) -> Matrix {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}

/// Reads numbers written as SVG writes them, often with nothing between:
/// `1.5.5-2` is 1.5, 0.5, and -2.
struct Numbers<'a> {
    text: &'a [u8],
    at: usize,
}

impl Numbers<'_> {
    fn new(text: &str) -> Numbers<'_> {
        Numbers {
            text: text.as_bytes(),
            at: 0,
        }
    }

    fn skip(&mut self) {
        while matches!(
            self.text.get(self.at),
            Some(b' ' | b',' | b'\t' | b'\n' | b'\r' | b'\x0C')
        ) {
            self.at += 1;
        }
    }

    fn next(&mut self) -> Option<f64> {
        self.skip();
        let from = self.at;
        let peek = |at: usize| self.text.get(at).copied().unwrap_or(0);
        let mut at = from;
        if matches!(peek(at), b'+' | b'-') {
            at += 1;
        }
        let digits = |mut at: usize| {
            while peek(at).is_ascii_digit() {
                at += 1;
            }
            at
        };
        at = digits(at);
        if peek(at) == b'.' {
            at = digits(at + 1);
        }
        if matches!(peek(at), b'e' | b'E') {
            let sign = usize::from(matches!(peek(at + 1), b'+' | b'-'));
            // `1em` is no exponent.
            if peek(at + 1 + sign).is_ascii_digit() {
                at = digits(at + 1 + sign);
            }
        }
        let n = std::str::from_utf8(&self.text[from..at])
            .ok()?
            .parse()
            .ok()?;
        self.at = at;
        f64::is_finite(n).then_some(n)
    }

    /// An arc's flag: one digit, perhaps with the next number right after.
    fn flag(&mut self) -> Option<bool> {
        self.skip();
        let b = *self.text.get(self.at)?;
        self.at += 1;
        match b {
            b'0' => Some(false),
            b'1' => Some(true),
            _ => None,
        }
    }
}

fn numbers(text: &str) -> Vec<f64> {
    let mut n = Numbers::new(text);
    std::iter::from_fn(|| n.next()).collect()
}

/// A length in pixels: its unit, or a percentage of `whole`.
fn length(text: &str, whole: f64) -> Option<f64> {
    let t = text.trim();
    let mut n = Numbers::new(t);
    let value = n.next()?;
    Some(match t[n.at..].trim() {
        "%" => value / 100.0 * whole,
        "pt" => value * 96.0 / 72.0,
        "pc" => value * 16.0,
        "in" => value * 96.0,
        "cm" => value * 96.0 / 2.54,
        "mm" => value * 96.0 / 25.4,
        "em" | "rem" => value * 16.0,
        "ex" => value * 8.0,
        _ => value,
    })
}

fn view_box(e: &Element) -> Option<[f64; 4]> {
    let v: [f64; 4] = numbers(e.attr("viewBox")?).try_into().ok()?;
    (v[2] > 0.0 && v[3] > 0.0).then_some(v)
}

/// Where a viewBox goes in a space of this size (`preserveAspectRatio`).
fn fit(v: [f64; 4], width: f64, height: f64, e: &Element) -> Matrix {
    let how = e.attr("preserveAspectRatio").unwrap_or("xMidYMid meet");
    let (mut sx, mut sy) = (width / v[2], height / v[3]);
    let (mut x, mut y) = (0.0, 0.0);
    if !how.contains("none") {
        let s = if how.contains("slice") {
            sx.max(sy)
        } else {
            sx.min(sy)
        };
        (sx, sy) = (s, s);
        let part = |min: &str, max: &str| match how {
            h if h.contains(min) => 0.0,
            h if h.contains(max) => 1.0,
            _ => 0.5,
        };
        x = (width - v[2] * s) * part("xMin", "xMax");
        y = (height - v[3] * s) * part("YMin", "YMax");
    }
    [sx, 0.0, 0.0, sy, x - v[0] * sx, y - v[1] * sy]
}

fn transform(text: &str) -> Matrix {
    let mut out = IDENTITY;
    for part in text.split(')') {
        let Some((name, args)) = part.split_once('(') else {
            break;
        };
        let v = numbers(args);
        let n = |i: usize| v.get(i).copied().unwrap_or(0.0);
        let turn = |m: Matrix, x: f64, y: f64| {
            times(
                times([1.0, 0.0, 0.0, 1.0, x, y], m),
                [1.0, 0.0, 0.0, 1.0, -x, -y],
            )
        };
        let one = match name.trim_matches(|c: char| c == ',' || c.is_ascii_whitespace()) {
            "matrix" if v.len() == 6 => [v[0], v[1], v[2], v[3], v[4], v[5]],
            "translate" => [1.0, 0.0, 0.0, 1.0, n(0), n(1)],
            "scale" => [n(0), 0.0, 0.0, v.get(1).copied().unwrap_or(n(0)), 0.0, 0.0],
            "rotate" => {
                let (s, c) = n(0).to_radians().sin_cos();
                turn([c, s, -s, c, 0.0, 0.0], n(1), n(2))
            }
            "skewX" => [1.0, 0.0, n(0).to_radians().tan(), 1.0, 0.0, 0.0],
            "skewY" => [1.0, n(0).to_radians().tan(), 0.0, 1.0, 0.0, 0.0],
            _ => IDENTITY,
        };
        out = times(out, one);
    }
    out
}

/// The color names SVG and CSS have (CSS Color 4), in order. A script's own
/// names (CLR-3) are other colors in places: SVG's `green` is 0,128,0.
#[rustfmt::skip]
const CSS_NAMES: &[(&str, u32)] = &[
    ("aliceblue", 0xF0F8FF),
    ("antiquewhite", 0xFAEBD7),
    ("aqua", 0x00FFFF),
    ("aquamarine", 0x7FFFD4),
    ("azure", 0xF0FFFF),
    ("beige", 0xF5F5DC),
    ("bisque", 0xFFE4C4),
    ("black", 0x000000),
    ("blanchedalmond", 0xFFEBCD),
    ("blue", 0x0000FF),
    ("blueviolet", 0x8A2BE2),
    ("brown", 0xA52A2A),
    ("burlywood", 0xDEB887),
    ("cadetblue", 0x5F9EA0),
    ("chartreuse", 0x7FFF00),
    ("chocolate", 0xD2691E),
    ("coral", 0xFF7F50),
    ("cornflowerblue", 0x6495ED),
    ("cornsilk", 0xFFF8DC),
    ("crimson", 0xDC143C),
    ("cyan", 0x00FFFF),
    ("darkblue", 0x00008B),
    ("darkcyan", 0x008B8B),
    ("darkgoldenrod", 0xB8860B),
    ("darkgray", 0xA9A9A9),
    ("darkgreen", 0x006400),
    ("darkgrey", 0xA9A9A9),
    ("darkkhaki", 0xBDB76B),
    ("darkmagenta", 0x8B008B),
    ("darkolivegreen", 0x556B2F),
    ("darkorange", 0xFF8C00),
    ("darkorchid", 0x9932CC),
    ("darkred", 0x8B0000),
    ("darksalmon", 0xE9967A),
    ("darkseagreen", 0x8FBC8F),
    ("darkslateblue", 0x483D8B),
    ("darkslategray", 0x2F4F4F),
    ("darkslategrey", 0x2F4F4F),
    ("darkturquoise", 0x00CED1),
    ("darkviolet", 0x9400D3),
    ("deeppink", 0xFF1493),
    ("deepskyblue", 0x00BFFF),
    ("dimgray", 0x696969),
    ("dimgrey", 0x696969),
    ("dodgerblue", 0x1E90FF),
    ("firebrick", 0xB22222),
    ("floralwhite", 0xFFFAF0),
    ("forestgreen", 0x228B22),
    ("fuchsia", 0xFF00FF),
    ("gainsboro", 0xDCDCDC),
    ("ghostwhite", 0xF8F8FF),
    ("gold", 0xFFD700),
    ("goldenrod", 0xDAA520),
    ("gray", 0x808080),
    ("green", 0x008000),
    ("greenyellow", 0xADFF2F),
    ("grey", 0x808080),
    ("honeydew", 0xF0FFF0),
    ("hotpink", 0xFF69B4),
    ("indianred", 0xCD5C5C),
    ("indigo", 0x4B0082),
    ("ivory", 0xFFFFF0),
    ("khaki", 0xF0E68C),
    ("lavender", 0xE6E6FA),
    ("lavenderblush", 0xFFF0F5),
    ("lawngreen", 0x7CFC00),
    ("lemonchiffon", 0xFFFACD),
    ("lightblue", 0xADD8E6),
    ("lightcoral", 0xF08080),
    ("lightcyan", 0xE0FFFF),
    ("lightgoldenrodyellow", 0xFAFAD2),
    ("lightgray", 0xD3D3D3),
    ("lightgreen", 0x90EE90),
    ("lightgrey", 0xD3D3D3),
    ("lightpink", 0xFFB6C1),
    ("lightsalmon", 0xFFA07A),
    ("lightseagreen", 0x20B2AA),
    ("lightskyblue", 0x87CEFA),
    ("lightslategray", 0x778899),
    ("lightslategrey", 0x778899),
    ("lightsteelblue", 0xB0C4DE),
    ("lightyellow", 0xFFFFE0),
    ("lime", 0x00FF00),
    ("limegreen", 0x32CD32),
    ("linen", 0xFAF0E6),
    ("magenta", 0xFF00FF),
    ("maroon", 0x800000),
    ("mediumaquamarine", 0x66CDAA),
    ("mediumblue", 0x0000CD),
    ("mediumorchid", 0xBA55D3),
    ("mediumpurple", 0x9370DB),
    ("mediumseagreen", 0x3CB371),
    ("mediumslateblue", 0x7B68EE),
    ("mediumspringgreen", 0x00FA9A),
    ("mediumturquoise", 0x48D1CC),
    ("mediumvioletred", 0xC71585),
    ("midnightblue", 0x191970),
    ("mintcream", 0xF5FFFA),
    ("mistyrose", 0xFFE4E1),
    ("moccasin", 0xFFE4B5),
    ("navajowhite", 0xFFDEAD),
    ("navy", 0x000080),
    ("oldlace", 0xFDF5E6),
    ("olive", 0x808000),
    ("olivedrab", 0x6B8E23),
    ("orange", 0xFFA500),
    ("orangered", 0xFF4500),
    ("orchid", 0xDA70D6),
    ("palegoldenrod", 0xEEE8AA),
    ("palegreen", 0x98FB98),
    ("paleturquoise", 0xAFEEEE),
    ("palevioletred", 0xDB7093),
    ("papayawhip", 0xFFEFD5),
    ("peachpuff", 0xFFDAB9),
    ("peru", 0xCD853F),
    ("pink", 0xFFC0CB),
    ("plum", 0xDDA0DD),
    ("powderblue", 0xB0E0E6),
    ("purple", 0x800080),
    ("rebeccapurple", 0x663399),
    ("red", 0xFF0000),
    ("rosybrown", 0xBC8F8F),
    ("royalblue", 0x4169E1),
    ("saddlebrown", 0x8B4513),
    ("salmon", 0xFA8072),
    ("sandybrown", 0xF4A460),
    ("seagreen", 0x2E8B57),
    ("seashell", 0xFFF5EE),
    ("sienna", 0xA0522D),
    ("silver", 0xC0C0C0),
    ("skyblue", 0x87CEEB),
    ("slateblue", 0x6A5ACD),
    ("slategray", 0x708090),
    ("slategrey", 0x708090),
    ("snow", 0xFFFAFA),
    ("springgreen", 0x00FF7F),
    ("steelblue", 0x4682B4),
    ("tan", 0xD2B48C),
    ("teal", 0x008080),
    ("thistle", 0xD8BFD8),
    ("tomato", 0xFF6347),
    ("turquoise", 0x40E0D0),
    ("violet", 0xEE82EE),
    ("wheat", 0xF5DEB3),
    ("white", 0xFFFFFF),
    ("whitesmoke", 0xF5F5F5),
    ("yellow", 0xFFFF00),
    ("yellowgreen", 0x9ACD32),
];

/// An SVG color; None for one it doesn't know.
fn svg_color(text: &str) -> Option<[f64; 4]> {
    let t = text.trim().to_lowercase();
    if t == "transparent" {
        return Some([0.0; 4]);
    }
    if let Ok(i) = CSS_NAMES.binary_search_by_key(&t.as_str(), |c| c.0) {
        let part = |shift: u32| f64::from((CSS_NAMES[i].1 >> shift) & 0xFF) / 255.0;
        return Some([part(16), part(8), part(0), 1.0]);
    }
    if let Some((kind, args)) = t.strip_suffix(')').and_then(|t| t.split_once('(')) {
        let args = args.replace('/', " ");
        let parts: Vec<&str> = args.split([',', ' ']).filter(|p| !p.is_empty()).collect();
        if parts.len() < 3 {
            return None;
        }
        let ratio = |p: &str, whole: f64| -> Option<f64> {
            let v = match p.strip_suffix('%') {
                Some(n) => n.parse::<f64>().ok()? / 100.0,
                None => p.parse::<f64>().ok()? / whole,
            };
            Some(v.clamp(0.0, 1.0))
        };
        let alpha = parts.get(3).map_or(Some(1.0), |p| ratio(p, 1.0))?;
        if kind.starts_with("hsl") {
            let hue = parts[0].trim_end_matches("deg").parse::<f64>().ok()?;
            let (s, l) = (ratio(parts[1], 100.0)?, ratio(parts[2], 100.0)?);
            let channel = |n: f64| {
                let k = (n + hue.rem_euclid(360.0) / 30.0) % 12.0;
                l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
            };
            return Some([channel(0.0), channel(8.0), channel(4.0), alpha]);
        }
        if !kind.starts_with("rgb") {
            return None;
        }
        return Some([
            ratio(parts[0], 255.0)?,
            ratio(parts[1], 255.0)?,
            ratio(parts[2], 255.0)?,
            alpha,
        ]);
    }
    // #RGBA is SVG's, not a script's.
    let t = match t.strip_prefix('#') {
        Some(h) if h.len() == 4 => {
            format!("#{}", h.chars().flat_map(|c| [c, c]).collect::<String>())
        }
        _ => t,
    };
    // Only `#...` is left that SVG and scripts both have.
    if !t.starts_with('#') {
        return None;
    }
    let c = color::parse(&t).ok()??;
    Some([c.r, c.g, c.b, c.a])
}

// ----- the state ------------------------------------------------------

/// What `fill` or `stroke` says, before it is known for which shape.
#[derive(Clone, PartialEq)]
enum Ink {
    None,
    Color([f64; 4]),
    /// The image's own background color (spec 10.6).
    Current,
    /// A gradient's id, and what to use if there is no such gradient.
    Server(String, Option<Box<Ink>>),
}

/// The attributes a shape gets from the elements around it.
#[derive(Clone)]
struct Style {
    fill: Ink,
    stroke: Ink,
    /// `color`, which `currentColor` stands for; None is the image's.
    color: Option<[f64; 4]>,
    fill_opacity: f64,
    stroke_opacity: f64,
    /// Every `opacity` around it, multiplied: the format has none of its
    /// own for a group (spec 10.9).
    opacity: f64,
    even_odd: bool,
    clip_even_odd: bool,
    width: f64,
    join: u8,
    cap: u8,
    miter: f64,
    dashes: Vec<f64>,
    dash_offset: f64,
    visible: bool,
    /// `display: none`, which nothing inside can undo.
    gone: bool,
}

impl Style {
    fn start() -> Style {
        Style {
            fill: Ink::Color([0.0, 0.0, 0.0, 1.0]),
            stroke: Ink::None,
            color: None,
            fill_opacity: 1.0,
            stroke_opacity: 1.0,
            opacity: 1.0,
            even_odd: false,
            clip_even_odd: false,
            width: 1.0,
            join: 2,
            cap: 0,
            miter: 4.0,
            dashes: Vec::new(),
            dash_offset: 0.0,
            visible: true,
            gone: false,
        }
    }

    fn ink(&self, text: &str) -> Option<Ink> {
        let t = text.trim();
        if let Some(rest) = t.strip_prefix("url(") {
            let (id, after) = rest.split_once(')')?;
            let id = id.trim().trim_matches(['"', '\'']).trim_start_matches('#');
            let instead = self.ink(after).map(Box::new);
            return Some(Ink::Server(id.to_string(), instead));
        }
        match t {
            "" => None,
            "none" => Some(Ink::None),
            "currentColor" | "currentcolor" => Some(self.color.map_or(Ink::Current, Ink::Color)),
            _ => svg_color(t).map(Ink::Color),
        }
    }
}

/// A paint ready to write (spec 8.2).
#[derive(Clone, PartialEq)]
enum Paint {
    None,
    Solid([f64; 4]),
    Current,
    Gradient {
        spread: u8,
        place: Matrix,
        stops: Vec<([f64; 4], f64)>,
        /// The focal point and radius of a conical one, a radial one whose
        /// focus isn't its center.
        radial: bool,
        focus: Option<[f64; 3]>,
    },
}

/// The state the drawing is in (spec 6): what was written last.
#[derive(Clone)]
struct State {
    transform: Matrix,
    fill: Paint,
    fill_opacity: f64,
    even_odd: bool,
    stroke: Paint,
    stroke_opacity: f64,
    width: f64,
    join: u8,
    cap: u8,
    miter: f64,
    dashes: Vec<f64>,
    dash_offset: f64,
}

/// A shape, as the format has them (spec 7, 9).
enum Shape {
    /// The operation and its numbers.
    Plain(u8, Vec<f64>),
    Points(Vec<f64>, bool),
    Path(Vec<(u8, Vec<f64>)>),
}

struct Writer<'a> {
    ids: HashMap<&'a str, &'a Element>,
    rules: Vec<Rule>,
    scalars: Vec<f32>,
    ops: Vec<u8>,
    written: Option<State>,
    saved: Vec<Option<State>>,
    /// Collecting a clip path's outlines.
    clipping: bool,
    shapes: usize,
    left_out: BTreeSet<String>,
}

impl<'a> Writer<'a> {
    /// What an element says about how things are drawn: its attributes,
    /// then the style sheets' rules, then its own `style`.
    fn said(&self, e: &Element) -> Vec<(String, String)> {
        let mut all = e.attrs.clone();
        // An id is stronger than a class, and a class than a name.
        let strength = |s: &str| (s.contains('#'), s.contains('.'));
        let mut rules: Vec<&Rule> = self.rules.iter().filter(|r| selects(&r.0, e)).collect();
        rules.sort_by_key(|r| strength(&r.0));
        all.extend(rules.iter().flat_map(|r| r.1.clone()));
        if let Some(own) = e.attr("style") {
            all.extend(declarations(own));
        }
        // `var(--ink, red)`: nothing here sets a variable, so it is red.
        for (_, v) in &mut all {
            if let Some((_, instead)) = v
                .trim()
                .strip_prefix("var(")
                .and_then(|v| v.strip_suffix(')'))
                .and_then(|v| v.split_once(','))
            {
                *v = instead.trim().to_string();
            }
        }
        all
    }

    /// The value that counts for one name.
    fn value(&self, e: &Element, name: &str) -> Option<String> {
        let mut said = self.said(e);
        said.reverse();
        said.into_iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    /// `whole` is what a stroke width's percentage is of.
    fn style_of(&mut self, e: &Element, around: &Style, whole: f64) -> Style {
        let mut s = around.clone();
        let said = self.said(e);
        // First, as fill and stroke may be `currentColor`.
        if let Some((_, v)) = said.iter().rev().find(|(n, _)| n == "color") {
            if let Some(c) = svg_color(v) {
                s.color = Some(c);
                // Inherited as the word, so a new color changes it.
                for ink in [&mut s.fill, &mut s.stroke] {
                    if *ink == Ink::Current {
                        *ink = Ink::Color(c);
                    }
                }
            }
        }
        let mut opacity = 1.0;
        for (name, v) in &said {
            let v = v.trim();
            if v == "inherit" {
                continue;
            }
            let part = || length(v, 1.0).map(|n| n.clamp(0.0, 1.0));
            match name.as_str() {
                "fill" => s.fill = s.ink(v).unwrap_or(s.fill),
                "stroke" => s.stroke = s.ink(v).unwrap_or(s.stroke),
                "fill-opacity" => s.fill_opacity = part().unwrap_or(s.fill_opacity),
                "stroke-opacity" => s.stroke_opacity = part().unwrap_or(s.stroke_opacity),
                "opacity" => opacity = part().unwrap_or(1.0),
                "fill-rule" => s.even_odd = v == "evenodd",
                "clip-rule" => s.clip_even_odd = v == "evenodd",
                "stroke-width" => s.width = length(v, whole).unwrap_or(s.width).max(0.0),
                "stroke-linejoin" => {
                    s.join = match v {
                        "bevel" => 0,
                        "round" => 1,
                        _ => 2,
                    }
                }
                "stroke-linecap" => {
                    s.cap = match v {
                        "round" => 1,
                        "square" => 2,
                        _ => 0,
                    }
                }
                "stroke-miterlimit" => s.miter = length(v, 1.0).unwrap_or(s.miter).max(1.0),
                "stroke-dasharray" => {
                    let mut d: Vec<f64> = v
                        .split([',', ' ', '\n', '\t'])
                        .filter_map(|p| length(p, whole))
                        .collect();
                    // An odd list goes round twice; one with no length, or
                    // that makes no sense, is a solid line.
                    if d.len() % 2 == 1 {
                        d.extend(d.clone());
                    }
                    let sum: f64 = d.iter().sum();
                    if sum <= 0.0 || d.iter().any(|n| *n < 0.0) {
                        d.clear();
                    }
                    s.dashes = d;
                }
                "stroke-dashoffset" => s.dash_offset = length(v, whole).unwrap_or(s.dash_offset),
                // Only a style sheet's; SVG's own transforms say where.
                "transform-origin" if said.iter().any(|(n, _)| n == "transform") => {
                    self.left_out.insert(name.clone());
                }
                "visibility" => s.visible = v == "visible",
                "display" => s.gone |= v == "none",
                "mask" | "filter" | "marker" | "marker-start" | "marker-mid" | "marker-end"
                    if v != "none" && !v.is_empty() =>
                {
                    let word = if name.starts_with("marker") {
                        "marker"
                    } else {
                        name
                    };
                    self.left_out.insert(word.to_string());
                }
                _ => {}
            }
        }
        s.opacity *= opacity;
        s
    }

    fn children(
        &mut self,
        e: &'a Element,
        style: &Style,
        at: Matrix,
        size: (f64, f64),
        deep: usize,
    ) {
        for child in &e.children {
            self.element(child, style, at, size, deep + 1);
            // A `switch` shows the first it can; the rest are the same
            // thing for others.
            if e.name == "switch" {
                break;
            }
        }
    }

    /// Draw one element. `at` is where its parent is, `size` what
    /// percentages are of.
    fn element(
        &mut self,
        e: &'a Element,
        around: &Style,
        at: Matrix,
        size: (f64, f64),
        deep: usize,
    ) {
        if deep > DEEPEST || self.shapes > MOST_SHAPES {
            self.left_out
                .insert("shapes beyond the most a drawing may have".to_string());
            return;
        }
        match e.name.as_str() {
            // Used by others, or nothing to see.
            "defs" | "symbol" | "clipPath" | "linearGradient" | "radialGradient" | "style"
            | "title" | "desc" | "metadata" | "script" | "namedview" | "marker" | "mask"
            | "filter" | "pattern" | "view" => return,
            "svg" | "g" | "a" | "switch" | "use" | "rect" | "circle" | "ellipse" | "line"
            | "polyline" | "polygon" | "path" => {}
            other => {
                self.left_out.insert(other.to_string());
                return;
            }
        }
        let whole = ((size.0 * size.0 + size.1 * size.1) / 2.0).sqrt();
        let style = self.style_of(e, around, whole);
        if style.gone {
            return;
        }
        let own = self
            .value(e, "transform")
            .map_or(IDENTITY, |t| transform(&t));
        let at = times(at, own);
        let x = |name: &str| e.attr(name).and_then(|t| length(t, size.0));
        let y = |name: &str| e.attr(name).and_then(|t| length(t, size.1));
        let shape = match e.name.as_str() {
            "g" | "a" | "switch" | "svg" | "use" => None,
            name => shape_of(e, name, size, whole),
        };
        let clip = self.value(e, "clip-path").filter(|v| v.trim() != "none");
        let clipped = clip.is_some_and(|v| self.clip(&v, at, shape.as_ref(), size, deep));
        match e.name.as_str() {
            "g" | "a" | "switch" => self.children(e, &style, at, size, deep),
            "svg" => {
                let (w, h) = (x("width").unwrap_or(size.0), y("height").unwrap_or(size.1));
                let corner = [
                    1.0,
                    0.0,
                    0.0,
                    1.0,
                    x("x").unwrap_or(0.0),
                    y("y").unwrap_or(0.0),
                ];
                self.viewport(e, &style, times(at, corner), (w, h), deep);
            }
            "use" => {
                let corner = [
                    1.0,
                    0.0,
                    0.0,
                    1.0,
                    x("x").unwrap_or(0.0),
                    y("y").unwrap_or(0.0),
                ];
                let at = times(at, corner);
                match e.href().and_then(|id| self.ids.get(id).copied()) {
                    Some(used) if used.name == "symbol" => {
                        let style = self.style_of(used, &style, whole);
                        let (w, h) = (x("width").unwrap_or(size.0), y("height").unwrap_or(size.1));
                        self.viewport(used, &style, at, (w, h), deep);
                    }
                    Some(used) => self.element(used, &style, at, size, deep + 1),
                    None => {
                        self.left_out.insert("use".to_string());
                    }
                }
            }
            _ => {
                if let Some(shape) = shape {
                    if style.visible {
                        self.draw(&shape, &style, at, size);
                    }
                }
            }
        }
        if clipped {
            // The state comes back with the clip (spec 10.7).
            self.ops.push(0x17);
            self.written = self.saved.pop().flatten();
        }
    }

    /// An `svg` or `symbol` inside: a space of its own size.
    fn viewport(
        &mut self,
        e: &'a Element,
        style: &Style,
        at: Matrix,
        (w, h): (f64, f64),
        deep: usize,
    ) {
        match view_box(e) {
            Some(v) => self.children(e, style, times(at, fit(v, w, h, e)), (v[2], v[3]), deep),
            None => self.children(e, style, at, (w, h), deep),
        }
    }

    /// Start drawing inside a clip path; true if there is one to end.
    fn clip(
        &mut self,
        value: &str,
        at: Matrix,
        shape: Option<&Shape>,
        size: (f64, f64),
        deep: usize,
    ) -> bool {
        // One inside a clip path being made can't be said (spec 10.7).
        let id = value
            .trim()
            .strip_prefix("url(")
            .and_then(|v| v.split_once(')'))
            .map(|(id, _)| id.trim().trim_matches(['"', '\'']).trim_start_matches('#'));
        let path = id.and_then(|id| self.ids.get(id).copied());
        let Some(path) = path.filter(|p| p.name == "clipPath" && !self.clipping) else {
            self.left_out.insert("clip-path".to_string());
            return false;
        };
        let mut place = at;
        if path.attr("clipPathUnits") == Some("objectBoundingBox") {
            let Some(b) = shape.and_then(bounds) else {
                self.left_out.insert("clip-path".to_string());
                return false;
            };
            place = times(place, [b[2] - b[0], 0.0, 0.0, b[3] - b[1], b[0], b[1]]);
        }
        if let Some(t) = path.attr("transform") {
            place = times(place, transform(t));
        }
        self.ops.push(0x15);
        self.saved.push(self.written.clone());
        if let Some(w) = &mut self.written {
            w.transform = IDENTITY;
        }
        self.clipping = true;
        let style = self.style_of(path, &Style::start(), 1.0);
        self.children(path, &style, place, size, deep);
        self.clipping = false;
        self.ops.push(0x16);
        true
    }

    /// Write what changed in the state, then the shape (spec 10.9).
    fn draw(&mut self, shape: &Shape, style: &Style, at: Matrix, size: (f64, f64)) {
        self.shapes += 1;
        if self.clipping {
            // Only its outline and place matter (spec 10.7). The format's
            // clip is always non-zero.
            if style.clip_even_odd {
                self.left_out.insert("clip-rule".to_string());
            }
            let plain = Style {
                opacity: 1.0,
                ..Style::start()
            };
            self.state(shape, &plain, at, size);
        } else {
            self.state(shape, style, at, size);
        }
        match shape {
            Shape::Plain(op, v) => {
                self.ops.push(*op);
                self.put(v);
            }
            // A long list becomes a path, as OpenXTalk's own does, so old
            // engines read its count (spec 10.9).
            Shape::Points(v, closed) if v.len() >= 64 => {
                self.ops.push(0x14);
                self.ops.push(1);
                self.ops.extend(std::iter::repeat_n(2, v.len() / 2 - 1));
                if *closed {
                    self.ops.push(13);
                }
                self.ops.push(0);
                self.put(v);
            }
            Shape::Points(v, closed) => {
                self.ops.push(if *closed { 0x13 } else { 0x12 });
                self.count(v.len());
                self.put(v);
            }
            Shape::Path(steps) => {
                self.ops.push(0x14);
                for (code, v) in steps {
                    self.ops.push(*code);
                    self.put(v);
                }
                self.ops.push(0);
            }
        }
    }

    fn put(&mut self, numbers: &[f64]) {
        self.scalars.extend(numbers.iter().map(|n| *n as f32));
    }

    /// A count, 7 bits a byte, the lowest first (spec 5).
    fn count(&mut self, mut n: usize) {
        while n >= 0x80 {
            self.ops.push((n & 0x7F) as u8 | 0x80);
            n >>= 7;
        }
        self.ops.push(n as u8);
    }

    fn state(&mut self, shape: &Shape, style: &Style, at: Matrix, size: (f64, f64)) {
        let mut new = State {
            transform: at,
            fill: self.paint(&style.fill, shape, size),
            fill_opacity: style.fill_opacity * style.opacity,
            even_odd: style.even_odd,
            // No width is no line in SVG, but a hairline there (spec 10.4).
            stroke: match style.width > 0.0 {
                true => self.paint(&style.stroke, shape, size),
                false => Paint::None,
            },
            stroke_opacity: style.stroke_opacity * style.opacity,
            width: style.width,
            join: style.join,
            cap: style.cap,
            miter: style.miter,
            dashes: style.dashes.clone(),
            dash_offset: style.dash_offset,
        };
        let old = self.written.take();
        let was = old.as_ref();
        // A width of 0 is never read, as there is no stroke; keep the last.
        if new.width == 0.0 {
            new.width = was.map_or(1.0, |o| o.width);
        }
        let changed = |same: fn(&State, &State) -> bool| was.is_none_or(|o| !same(o, &new));
        let turned = was.map_or(at != IDENTITY, |o| o.transform != at);
        if turned {
            self.ops.push(0x01);
            self.matrix(at);
        }
        if changed(|a, b| a.stroke == b.stroke) {
            self.ops.push(0x05);
            self.write_paint(&new.stroke);
        }
        if changed(|a, b| a.even_odd == b.even_odd) {
            self.ops.extend([0x04, u8::from(new.even_odd)]);
        }
        if changed(|a, b| a.miter == b.miter) {
            self.ops.push(0x0C);
            self.put(&[new.miter]);
        }
        if changed(|a, b| a.join == b.join) {
            self.ops.extend([0x08, new.join]);
        }
        if changed(|a, b| a.stroke_opacity == b.stroke_opacity) {
            self.ops.push(0x06);
            self.put(&[new.stroke_opacity]);
        }
        if changed(|a, b| a.fill_opacity == b.fill_opacity) {
            self.ops.push(0x03);
            self.put(&[new.fill_opacity]);
        }
        if changed(|a, b| a.width == b.width) {
            self.ops.push(0x07);
            self.put(&[new.width]);
        }
        if changed(|a, b| a.fill == b.fill) {
            self.ops.push(0x02);
            self.write_paint(&new.fill);
        }
        if changed(|a, b| a.cap == b.cap) {
            self.ops.extend([0x09, new.cap]);
        }
        if was.map_or(!new.dashes.is_empty(), |o| o.dashes != new.dashes) {
            self.ops.push(0x0A);
            self.count(new.dashes.len());
            self.put(&new.dashes);
        }
        if changed(|a, b| a.dash_offset == b.dash_offset) {
            self.ops.push(0x0B);
            self.put(&[new.dash_offset]);
        }
        self.written = Some(new);
    }

    /// A transform (spec 8.1).
    fn matrix(&mut self, m: Matrix) {
        self.ops.push(u8::from(m != IDENTITY));
        if m != IDENTITY {
            self.put(&m);
        }
    }

    fn write_paint(&mut self, paint: &Paint) {
        match paint {
            Paint::None => self.ops.push(0),
            Paint::Solid(c) => {
                self.ops.push(1);
                self.put(c);
            }
            Paint::Current => self.ops.push(5),
            Paint::Gradient {
                spread,
                place,
                stops,
                radial,
                focus,
            } => {
                self.ops.push(match (radial, focus) {
                    (false, _) => 2,
                    (true, None) => 3,
                    (true, Some(_)) => 4,
                });
                self.ops.push(*spread);
                self.matrix(*place);
                self.count(stops.len());
                for (c, _) in stops {
                    self.put(c);
                }
                for (_, offset) in stops {
                    self.put(&[*offset]);
                }
                if let Some(f) = focus {
                    self.put(f);
                }
            }
        }
    }

    fn paint(&mut self, ink: &Ink, shape: &Shape, size: (f64, f64)) -> Paint {
        match ink {
            Ink::None => Paint::None,
            Ink::Color(c) => Paint::Solid(*c),
            Ink::Current => Paint::Current,
            Ink::Server(id, instead) => {
                let server = self.ids.get(id.as_str()).copied();
                match server.filter(|s| s.name.ends_with("Gradient")) {
                    Some(g) => self.gradient(g, shape, size),
                    None => {
                        self.left_out
                            .insert(server.map_or("paint", |s| s.name.as_str()).to_string());
                        match instead {
                            Some(i) => self.paint(i, shape, size),
                            None => Paint::None,
                        }
                    }
                }
            }
        }
    }

    /// A gradient for one shape (spec 8.3, 10.5): placed by a transform, as
    /// its own space goes from 0 to 1.
    fn gradient(&mut self, g: &'a Element, shape: &Shape, size: (f64, f64)) -> Paint {
        // What it doesn't say comes from the one it points to.
        let mut chain = vec![g];
        while let Some(next) = chain
            .last()
            .and_then(|g| g.href())
            .and_then(|id| self.ids.get(id).copied())
        {
            if chain.len() > 8 || !next.name.ends_with("Gradient") {
                break;
            }
            chain.push(next);
        }
        let attr = |name: &str| chain.iter().find_map(|g| g.attr(name));
        let mut stops: Vec<([f64; 4], f64)> = Vec::new();
        let holder = chain
            .iter()
            .find(|g| g.children.iter().any(|c| c.name == "stop"));
        for stop in holder.iter().flat_map(|g| &g.children) {
            if stop.name != "stop" {
                continue;
            }
            let color = self.value(stop, "stop-color");
            let mut c = match color.as_deref().map(str::trim) {
                Some("currentColor") => Some([0.0, 0.0, 0.0, 1.0]),
                Some(t) => svg_color(t),
                None => None,
            }
            .unwrap_or([0.0, 0.0, 0.0, 1.0]);
            if let Some(o) = self
                .value(stop, "stop-opacity")
                .and_then(|o| length(&o, 1.0))
            {
                c[3] *= o.clamp(0.0, 1.0);
            }
            let offset = stop
                .attr("offset")
                .and_then(|o| length(o, 1.0))
                .unwrap_or(0.0);
            // Never before the one before it.
            let least = stops.last().map_or(0.0, |s| s.1);
            stops.push((c, offset.clamp(least, 1.0)));
        }
        let Some(last) = stops.last().map(|s| s.0) else {
            return Paint::None;
        };
        if stops.len() == 1 {
            return Paint::Solid(last);
        }
        let mut place = IDENTITY;
        // Its lengths are parts of the shape's box, or of the drawing.
        let mut whole = size;
        if attr("gradientUnits") != Some("userSpaceOnUse") {
            let Some(b) = bounds(shape).filter(|b| b[2] > b[0] && b[3] > b[1]) else {
                return Paint::None;
            };
            place = [b[2] - b[0], 0.0, 0.0, b[3] - b[1], b[0], b[1]];
            whole = (1.0, 1.0);
        }
        if let Some(t) = attr("gradientTransform") {
            place = times(place, transform(t));
        }
        let diagonal = ((whole.0 * whole.0 + whole.1 * whole.1) / 2.0).sqrt();
        let get = |name: &str, usual: &str, whole: f64| {
            length(attr(name).unwrap_or(usual), whole).unwrap_or(0.0)
        };
        let radial = g.name == "radialGradient";
        let (own, focus) = if radial {
            let (cx, cy) = (get("cx", "50%", whole.0), get("cy", "50%", whole.1));
            let r = get("r", "50%", diagonal);
            if r <= 0.0 {
                return Paint::Solid(last);
            }
            let fx = attr("fx").and_then(|t| length(t, whole.0)).unwrap_or(cx);
            let fy = attr("fy").and_then(|t| length(t, whole.1)).unwrap_or(cy);
            let fr = get("fr", "0", diagonal);
            // Drawing programs write a focus that is off by a rounding.
            let off = |a: f64, b: f64| (a - b).abs() > r * 1e-4;
            let conical = off(fx, cx) || off(fy, cy) || off(fr, 0.0);
            if conical {
                // OpenXTalk draws its colors the other way round (10.5).
                self.left_out.insert("gradient focal point".to_string());
            }
            let focus = conical.then_some([(fx - cx) / r, (fy - cy) / r, fr / r]);
            ([r, 0.0, 0.0, r, cx, cy], focus)
        } else {
            let (x1, y1) = (get("x1", "0%", whole.0), get("y1", "0%", whole.1));
            let (x2, y2) = (get("x2", "100%", whole.0), get("y2", "0%", whole.1));
            let (dx, dy) = (x2 - x1, y2 - y1);
            if dx == 0.0 && dy == 0.0 {
                return Paint::Solid(last);
            }
            ([dx, dy, dy, -dx, x1, y1], None)
        };
        Paint::Gradient {
            spread: match attr("spreadMethod") {
                Some("reflect") => 1,
                Some("repeat") => 2,
                _ => 0,
            },
            place: times(place, own),
            stops,
            radial,
            focus,
        }
    }
}

// ----- shapes ---------------------------------------------------------

/// The element's shape; None for one with nothing to draw.
fn shape_of(e: &Element, name: &str, size: (f64, f64), whole: f64) -> Option<Shape> {
    let of = |name: &str, whole: f64| e.attr(name).and_then(|t| length(t, whole));
    let x = |name: &str| of(name, size.0).unwrap_or(0.0);
    let y = |name: &str| of(name, size.1).unwrap_or(0.0);
    Some(match name {
        "rect" => {
            let (w, h) = (x("width"), y("height"));
            if w <= 0.0 || h <= 0.0 {
                return None;
            }
            // One radius stands for both.
            let (rx, ry) = (of("rx", size.0), of("ry", size.1));
            let (rx, ry) = (rx.or(ry).unwrap_or(0.0), ry.or(rx).unwrap_or(0.0));
            let mut v = vec![x("x"), y("y"), w, h];
            if rx > 0.0 && ry > 0.0 {
                v.extend([rx.min(w / 2.0), ry.min(h / 2.0)]);
                Shape::Plain(0x0E, v)
            } else {
                Shape::Plain(0x0D, v)
            }
        }
        "circle" => {
            let r = of("r", whole).filter(|r| *r > 0.0)?;
            Shape::Plain(0x0F, vec![x("cx"), y("cy"), r])
        }
        "ellipse" => {
            let (rx, ry) = (of("rx", size.0), of("ry", size.1));
            let (rx, ry) = (rx.or(ry)?, ry.or(rx)?);
            if rx <= 0.0 || ry <= 0.0 {
                return None;
            }
            Shape::Plain(0x10, vec![x("cx"), y("cy"), rx, ry])
        }
        "line" => Shape::Plain(0x11, vec![x("x1"), y("y1"), x("x2"), y("y2")]),
        "polyline" | "polygon" => {
            let mut v = numbers(e.attr("points")?);
            v.truncate(v.len() / 2 * 2);
            if v.is_empty() {
                return None;
            }
            Shape::Points(v, name == "polygon")
        }
        _ => {
            let steps = path(e.attr("d")?);
            if steps.is_empty() {
                return None;
            }
            Shape::Path(steps)
        }
    })
}

/// A path's commands, made absolute (spec 9). One with a mistake is drawn
/// up to it, as SVG says.
fn path(d: &str) -> Vec<(u8, Vec<f64>)> {
    let mut out = Vec::new();
    let mut n = Numbers::new(d);
    let (mut x, mut y) = (0.0, 0.0);
    let (mut start_x, mut start_y) = (0.0, 0.0);
    let mut command = 0u8;
    loop {
        n.skip();
        let Some(&b) = n.text.get(n.at) else {
            return out;
        };
        if b.is_ascii_alphabetic() {
            command = b;
            n.at += 1;
        } else if matches!(command, b'z' | b'Z') {
            return out;
        }
        if out.is_empty() && !matches!(command, b'm' | b'M') {
            return out;
        }
        let (ox, oy) = if command.is_ascii_lowercase() {
            (x, y)
        } else {
            (0.0, 0.0)
        };
        // So many points, each moved by where the pen is.
        let mut points = |count: usize| -> Option<Vec<f64>> {
            let mut v = Vec::with_capacity(count * 2);
            for _ in 0..count {
                v.push(n.next()? + ox);
                v.push(n.next()? + oy);
            }
            Some(v)
        };
        let step = match command.to_ascii_uppercase() {
            b'M' => points(1).map(|v| (1, v)),
            b'L' => points(1).map(|v| (2, v)),
            b'C' => points(3).map(|v| (5, v)),
            b'S' => points(2).map(|v| (6, v)),
            b'Q' => points(2).map(|v| (7, v)),
            b'T' => points(1).map(|v| (8, v)),
            b'H' => n.next().map(|v| (3, vec![v + ox])),
            b'V' => n.next().map(|v| (4, vec![v + oy])),
            b'Z' => Some((13, Vec::new())),
            b'A' => arc(&mut n, ox, oy),
            _ => None,
        };
        let Some((code, v)) = step else {
            return out;
        };
        match code {
            3 => x = v[0],
            4 => y = v[0],
            13 => (x, y) = (start_x, start_y),
            _ => (x, y) = (v[v.len() - 2], v[v.len() - 1]),
        }
        if code == 1 {
            (start_x, start_y) = (x, y);
            // More points after a move are lines.
            command = if command == b'm' { b'l' } else { b'L' };
        }
        out.push((code, v));
    }
}

fn arc(n: &mut Numbers, ox: f64, oy: f64) -> Option<(u8, Vec<f64>)> {
    let (rx, ry, turn) = (n.next()?, n.next()?, n.next()?);
    let (large, sweep) = (n.flag()?, n.flag()?);
    let (x, y) = (n.next()? + ox, n.next()? + oy);
    let code = 9 + u8::from(large) + 2 * u8::from(sweep);
    Some((code, vec![rx, ry, turn, x, y]))
}

/// The box around a shape, with no stroke: left, top, right, bottom. A
/// gradient is measured by it. Curves are followed in small steps.
fn bounds(shape: &Shape) -> Option<[f64; 4]> {
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    let mut add = |x: f64, y: f64| {
        b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
    };
    match shape {
        Shape::Plain(op, v) => match op {
            0x0F => {
                add(v[0] - v[2], v[1] - v[2]);
                add(v[0] + v[2], v[1] + v[2]);
            }
            0x10 => {
                add(v[0] - v[2], v[1] - v[3]);
                add(v[0] + v[2], v[1] + v[3]);
            }
            0x11 => {
                add(v[0], v[1]);
                add(v[2], v[3]);
            }
            _ => {
                add(v[0], v[1]);
                add(v[0] + v[2], v[1] + v[3]);
            }
        },
        Shape::Points(v, _) => v.chunks(2).for_each(|p| add(p[0], p[1])),
        Shape::Path(steps) => {
            let (mut x, mut y) = (0.0, 0.0);
            let (mut start_x, mut start_y) = (0.0, 0.0);
            // The last curve's control point, for the smooth ones.
            let mut control: Option<(u8, f64, f64)> = None;
            for (code, v) in steps {
                let mirrored = |kind: u8| match control {
                    Some((k, cx, cy)) if k == kind => (2.0 * x - cx, 2.0 * y - cy),
                    _ => (x, y),
                };
                let mut next = None;
                let (ex, ey) = match code {
                    3 => (v[0], y),
                    4 => (x, v[0]),
                    13 => (start_x, start_y),
                    _ => (v[v.len() - 2], v[v.len() - 1]),
                };
                let cubic = match code {
                    5 => Some((v[0], v[1], v[2], v[3])),
                    6 => {
                        let (a, b) = mirrored(3);
                        Some((a, b, v[0], v[1]))
                    }
                    7 | 8 => {
                        let (qx, qy) = if *code == 7 {
                            (v[0], v[1])
                        } else {
                            mirrored(2)
                        };
                        next = Some((2, qx, qy));
                        // The same curve as a cubic one.
                        let to = |a: f64, q: f64| a + (q - a) * 2.0 / 3.0;
                        Some((to(x, qx), to(y, qy), to(ex, qx), to(ey, qy)))
                    }
                    _ => None,
                };
                if let Some((ax, ay, bx, by)) = cubic {
                    if *code < 7 {
                        next = Some((3, bx, by));
                    }
                    for i in 1..64 {
                        let t = f64::from(i) / 64.0;
                        let u = 1.0 - t;
                        let at = |p: f64, a: f64, b: f64, e: f64| {
                            u * u * u * p
                                + 3.0 * u * u * t * a
                                + 3.0 * u * t * t * b
                                + t * t * t * e
                        };
                        add(at(x, ax, bx, ex), at(y, ay, by, ey));
                    }
                }
                if (9..=12).contains(code) {
                    arc_points(x, y, *code, v, &mut add);
                }
                add(ex, ey);
                (x, y) = (ex, ey);
                if *code == 1 {
                    (start_x, start_y) = (x, y);
                }
                control = next;
            }
        }
    }
    (b[0] <= b[2]).then_some(b)
}

/// Points along an arc, by SVG's own rules for one given by its ends.
fn arc_points(x: f64, y: f64, code: u8, v: &[f64], add: &mut impl FnMut(f64, f64)) {
    let (mut rx, mut ry) = (v[0].abs(), v[1].abs());
    let (ex, ey) = (v[3], v[4]);
    if rx == 0.0 || ry == 0.0 || (x == ex && y == ey) {
        return;
    }
    let (sin, cos) = v[2].to_radians().sin_cos();
    let (dx, dy) = ((x - ex) / 2.0, (y - ey) / 2.0);
    let (px, py) = (cos * dx + sin * dy, cos * dy - sin * dx);
    let reach = (px / rx).powi(2) + (py / ry).powi(2);
    if reach > 1.0 {
        rx *= reach.sqrt();
        ry *= reach.sqrt();
    }
    let flat = (rx * py).powi(2) + (ry * px).powi(2);
    let left = ((rx * ry).powi(2) - flat).max(0.0) / flat;
    let (large, sweep) = ((code - 9) & 1 == 1, (code - 9) & 2 == 2);
    let s = if large == sweep {
        -left.sqrt()
    } else {
        left.sqrt()
    };
    let (cx, cy) = (s * rx * py / ry, -s * ry * px / rx);
    let from = ((py - cy) / ry).atan2((px - cx) / rx);
    let to = ((-py - cy) / ry).atan2((-px - cx) / rx);
    let full = std::f64::consts::TAU;
    let turn = match sweep {
        true => (to - from).rem_euclid(full),
        false => -(from - to).rem_euclid(full),
    };
    let (mx, my) = ((x + ex) / 2.0, (y + ey) / 2.0);
    for i in 1..128 {
        let (sa, ca) = (from + turn * f64::from(i) / 128.0).sin_cos();
        let (ax, ay) = (rx * ca + cx, ry * sa + cy);
        add(cos * ax - sin * ay + mx, sin * ax + cos * ay + my);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawing::to_svg;

    /// A sample's SVG and what OpenXTalk made of it, built in: the
    /// WebAssembly run of these tests has no files to read.
    macro_rules! sample {
        ($name:literal) => {
            (
                $name,
                include_str!(concat!("../../../svgdraw-spec/samples/", $name, ".svg")),
                &include_bytes!(concat!(
                    "../../../svgdraw-spec/samples/compiled/",
                    $name,
                    ".lcd"
                ))[..],
            )
        };
    }

    fn made(svg: &str) -> Compiled {
        from_svg(svg).expect("it compiles")
    }

    /// The drawing as our reader sees it.
    fn seen(svg: &str) -> String {
        let drawn = to_svg(&made(svg).data, "red").expect("it is a drawing");
        assert_eq!(drawn.fault, None);
        drawn.svg
    }

    /// DRW-9: each sample is as OpenXTalk's own compiler makes it: as long,
    /// and the same shapes in the same state. The order of the state's
    /// operations means nothing (spec 10.9), so the bytes may differ.
    #[test]
    fn drw_9_samples_are_as_openxtalk_makes_them() {
        for (svg, text, theirs) in [
            sample!("minimal"),
            sample!("shapes"),
            sample!("paths"),
            sample!("gradients"),
            sample!("clip"),
            sample!("longpoly"),
        ] {
            let ours = made(text);
            // It is there, but OpenXTalk draws one with its colors reversed.
            let told: &[&str] = match svg {
                "gradients" => &["gradient focal point"],
                _ => &[],
            };
            assert_eq!(ours.left_out, told, "{svg}");
            let show = |d: &[u8]| to_svg(d, "red").unwrap().svg;
            let (ours_svg, theirs_svg) = (show(&ours.data), show(theirs));
            for (a, b) in ours_svg.split('<').zip(theirs_svg.split('<')) {
                assert_eq!(a, b, "{svg}");
            }
            assert_eq!(ours_svg.len(), theirs_svg.len(), "{svg}");
            assert_eq!(ours.data.len(), theirs.len(), "{svg}");
        }
    }

    #[test]
    fn drw_9_styles_groups_and_use_are_followed() {
        let svg = seen(
            r##"<?xml version="1.0"?><!DOCTYPE svg [<!ENTITY a "b">]><svg viewBox="0 0 10 10" width="20px" height="20">
<style>/* two */ .a, #b { fill: #00f } rect.a { stroke: rgb(255, 0, 0); stroke-width: 2 }</style>
<defs><g id="g" opacity=".5"><rect class="a" width="1" height="2"/></g></defs>
<use xlink:href="#g" x="3" transform="scale(2)"/>
<g display="none"><rect width="9" height="9"/></g>
<path id="b" d="M1 1h2v-1z" style="fill-rule:evenodd"/></svg>"##,
        );
        assert!(svg.contains("matrix(4 0 0 4 12 0)"), "{svg}");
        assert!(svg.contains("fill=\"#0000ff\" fill-opacity=\"0.5\" stroke=\"#ff0000\" stroke-opacity=\"0.5\" stroke-width=\"2\""), "{svg}");
        assert!(svg.contains("d=\"M1 1 H3 V0 Z\" transform=\"matrix(2 0 0 2 0 0)\" fill=\"#0000ff\" fill-rule=\"evenodd\" stroke=\"none\""), "{svg}");
        assert_eq!(svg.matches("<rect").count(), 1, "{svg}");
        let var = seen(
            "<svg width='9' height='9'><rect width='1' height='1' fill='var(--a, #123456)'/></svg>",
        );
        assert!(var.contains("#123456"), "{var}");
    }

    #[test]
    fn drw_9_a_gradient_follows_a_curves_own_box() {
        // The curve's top is at 2.5, not at its control points' 0.
        let svg = seen(
            r##"<svg width="20" height="20"><linearGradient id="a"><stop offset="0" stop-color="red"/><stop offset="1"/></linearGradient>
<linearGradient id="g" href="#a" x2="0" y2="1"/><path fill="url(#g)" d="M0 10C0 0 10 0 10 10Z"/></svg>"##,
        );
        assert!(
            svg.contains("gradientTransform=\"matrix(0 7.5 10 0 0 2.5)\""),
            "{svg}"
        );
    }

    #[test]
    fn drw_9_clips_nest_and_end() {
        let svg = seen(
            r##"<svg width="20" height="20"><clipPath id="c"><rect width="5" height="5"/></clipPath><clipPath id="d"><circle r="4"/></clipPath>
<g clip-path="url(#c)" transform="translate(1 2)"><rect width="9" height="9" clip-path="url(#d)"/><rect width="8" height="8"/></g><rect width="7" height="7"/></svg>"##,
        );
        let place = "transform=\"matrix(1 0 0 1 1 2)\"";
        assert!(
            svg.contains(&format!("<circle cx=\"0\" cy=\"0\" r=\"4\" {place}/>")),
            "{svg}"
        );
        assert!(svg.contains(&format!("height=\"9\" {place} fill=\"#000000\" stroke=\"none\"/></g><rect x=\"0\" y=\"0\" width=\"8\" height=\"8\" {place}")), "{svg}");
        assert!(
            svg.contains("</g><rect x=\"0\" y=\"0\" width=\"7\" height=\"7\" fill"),
            "{svg}"
        );
    }

    /// DRW-10: what it can't say is named.
    #[test]
    fn drw_10_what_is_left_out_is_named() {
        let c = made(
            r##"<svg width="9" height="9"><title>T</title><text>Hi</text><image href="x.png"/><rect width="1" height="1" filter="url(#f)" fill="url(#p)"/><pattern id="p"/></svg>"##,
        );
        assert_eq!(c.left_out, ["filter", "image", "pattern", "text"]);
    }

    #[test]
    fn drw_9_bad_or_endless_svg_ends() {
        for bad in [
            "",
            "hello",
            "<p/>",
            "<svg",
            "<svg width='0' height='1'/>",
            "<svg><!-- ",
        ] {
            assert!(from_svg(bad).is_err(), "{bad}");
        }
        // One that uses itself, and one that doubles sixty times.
        let own = r##"<svg><g id="a"><use href="#a"/><rect width="1" height="1"/></g></svg>"##;
        assert!(!made(own).left_out.is_empty());
        let mut many = r#"<svg><defs><rect id="g0" width="1" height="1"/>"#.to_string();
        for i in 1..60 {
            let use_ = format!("<use href='#g{}'/>", i - 1);
            many += &format!("<g id='g{i}'>{use_}{use_}</g>");
        }
        many += "</defs><use href='#g30'/></svg>";
        assert!(!made(&many).left_out.is_empty());
        // Never cut inside a character, whatever the text.
        for svg in ["<svg width='é' height='&é;'><path d='Mé'/><rect fill='#é' width='1' height='1'/></svg>", "<svg><g é='1' x=é/></svg>"] {
            let _ = from_svg(svg);
        }
    }
}
