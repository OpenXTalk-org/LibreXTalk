//! SVG path data in graphics (GRC-3, docs/design/graphic-paths.md).
//!
//! `the SVGPath` of a graphic is what goes between the quotes of an SVG
//! path's `d="..."`. It keeps its own numbers: the box around it is
//! stretched to fill the graphic's rect, as an SVG `viewBox` is. This module
//! reads path data, as the SVG specification describes it, and works out
//! that box, curves included. The backend draws the path itself.

use crate::error::XtError;

/// One command of a path: its letter, as written (lowercase is relative to
/// where the pen is), and one set of its numbers. A command written with
/// several sets (`L 1 2 3 4`) is read as one command for each.
#[derive(Clone, Debug, PartialEq)]
pub struct Command {
    pub letter: char,
    pub args: Vec<f64>,
}

/// How many numbers a set of each command has.
fn arg_count(letter: char) -> Option<usize> {
    match letter.to_ascii_uppercase() {
        'M' | 'L' | 'T' => Some(2),
        'H' | 'V' => Some(1),
        'S' | 'Q' => Some(4),
        'C' => Some(6),
        'A' => Some(7),
        'Z' => Some(0),
        _ => None,
    }
}

/// Reads path data character by character, remembering where it is, so an
/// error can say where.
struct Reader {
    chars: Vec<char>,
    at: usize,
}

impl Reader {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn skip_spaces(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }

    /// Spaces, then at most one comma, then spaces: what may come between
    /// two numbers.
    fn skip_separator(&mut self) {
        self.skip_spaces();
        if self.peek() == Some(',') {
            self.at += 1;
            self.skip_spaces();
        }
    }

    fn error(&self, what: &str) -> XtError {
        XtError::new(format!(
            "The SVGPath can't be read at character {}: {what}",
            self.at + 1
        ))
    }

    fn starts_number(&self) -> bool {
        self.peek()
            .is_some_and(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '.'))
    }

    /// A number: a sign, digits with a point, and an exponent, as SVG writes
    /// them. `1.5.5` is two numbers, and `1-2` too.
    fn number(&mut self) -> Result<f64, XtError> {
        let start = self.at;
        if matches!(self.peek(), Some('+' | '-')) {
            self.at += 1;
        }
        let mut digits = 0;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.at += 1;
            digits += 1;
        }
        if self.peek() == Some('.') {
            self.at += 1;
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.at += 1;
                digits += 1;
            }
        }
        if digits == 0 {
            self.at = start;
            return Err(self.error("expected a number"));
        }
        // An exponent only if digits follow it: `1e` leaves the `e`.
        if matches!(self.peek(), Some('e' | 'E')) {
            let before = self.at;
            self.at += 1;
            if matches!(self.peek(), Some('+' | '-')) {
                self.at += 1;
            }
            if self.peek().is_some_and(|c| c.is_ascii_digit()) {
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.at += 1;
                }
            } else {
                self.at = before;
            }
        }
        let text: String = self.chars[start..self.at].iter().collect();
        let n: f64 = text.parse().map_err(|_| self.error("expected a number"))?;
        if !n.is_finite() {
            return Err(self.error("the number is too large"));
        }
        Ok(n)
    }

    /// An arc's flag: `0` or `1`, which needs nothing after it.
    fn flag(&mut self) -> Result<f64, XtError> {
        match self.peek() {
            Some('0') => {
                self.at += 1;
                Ok(0.0)
            }
            Some('1') => {
                self.at += 1;
                Ok(1.0)
            }
            _ => Err(self.error("expected 0 or 1")),
        }
    }
}

/// Read path data (GRC-3). Empty text is a path with nothing in it.
pub fn parse(d: &str) -> Result<Vec<Command>, XtError> {
    let mut r = Reader {
        chars: d.chars().collect(),
        at: 0,
    };
    let mut out = Vec::new();
    r.skip_spaces();
    while let Some(c) = r.peek() {
        let Some(count) = arg_count(c) else {
            return Err(r.error(&format!("\"{c}\" isn't a path command")));
        };
        if out.is_empty() && !matches!(c, 'M' | 'm') {
            return Err(r.error("a path starts with M"));
        }
        r.at += 1;
        let mut letter = c;
        if count == 0 {
            out.push(Command {
                letter,
                args: Vec::new(),
            });
            r.skip_spaces();
            continue;
        }
        // One set of numbers at least, then more while numbers follow.
        loop {
            r.skip_spaces();
            let mut args = Vec::with_capacity(count);
            for i in 0..count {
                if i > 0 {
                    r.skip_separator();
                }
                let flag = letter.eq_ignore_ascii_case(&'a') && (i == 3 || i == 4);
                args.push(if flag { r.flag()? } else { r.number()? });
            }
            out.push(Command { letter, args });
            r.skip_separator();
            if !r.starts_number() {
                break;
            }
            // More numbers after a move are lines (SVG).
            letter = match letter {
                'M' => 'L',
                'm' => 'l',
                other => other,
            };
        }
    }
    Ok(out)
}

/// A point.
type Pt = (f64, f64);

/// The places a path reaches once each point is moved by `t`: its points,
/// and where its curves bend furthest out. Their box is the path's box.
/// Moving the control points with the ends moves the whole curve, as long
/// as `t` keeps lines straight (it turns, flips, or scales), so the bends
/// are found after the move: a curve's widest place depends on which way
/// it faces.
fn reached(commands: &[Command], t: &dyn Fn(Pt) -> Pt) -> Vec<Pt> {
    let mut out = Vec::new();
    let mut pen: Pt = (0.0, 0.0);
    let mut start: Pt = (0.0, 0.0);
    // The last control points, for S and T, which reflect them.
    let mut cubic: Option<Pt> = None;
    let mut quad: Option<Pt> = None;
    for Command { letter, args } in commands {
        let base = if letter.is_ascii_lowercase() {
            pen
        } else {
            (0.0, 0.0)
        };
        let at = |i: usize| (base.0 + args[i], base.1 + args[i + 1]);
        let mirror = |c: Option<Pt>| c.map_or(pen, |c| (2.0 * pen.0 - c.0, 2.0 * pen.1 - c.1));
        let (mut next_cubic, mut next_quad) = (None, None);
        match letter.to_ascii_uppercase() {
            'M' => {
                pen = at(0);
                start = pen;
                out.push(t(pen));
            }
            'L' => {
                pen = at(0);
                out.push(t(pen));
            }
            'H' => {
                pen.0 = base.0 + args[0];
                out.push(t(pen));
            }
            'V' => {
                pen.1 = base.1 + args[0];
                out.push(t(pen));
            }
            'C' | 'S' => {
                let (c1, c2, end) = if letter.eq_ignore_ascii_case(&'c') {
                    (at(0), at(2), at(4))
                } else {
                    (mirror(cubic), at(0), at(2))
                };
                out.extend(cubic_extremes(t(pen), t(c1), t(c2), t(end)));
                out.push(t(end));
                next_cubic = Some(c2);
                pen = end;
            }
            'Q' | 'T' => {
                let (c, end) = if letter.eq_ignore_ascii_case(&'q') {
                    (at(0), at(2))
                } else {
                    (mirror(quad), at(0))
                };
                out.extend(quad_extremes(t(pen), t(c), t(end)));
                out.push(t(end));
                next_quad = Some(c);
                pen = end;
            }
            'A' => {
                let end = at(5);
                let flags = (args[3] != 0.0, args[4] != 0.0);
                let along = arc_points(pen, (args[0], args[1]), args[2], flags, end);
                out.extend(along.into_iter().map(t));
                out.push(t(end));
                pen = end;
            }
            'Z' => pen = start,
            _ => {}
        }
        cubic = next_cubic;
        quad = next_quad;
    }
    out
}

/// The box around a path, in its own numbers: left, top, width, height.
/// None for a path with no points.
pub fn path_box(commands: &[Command]) -> Option<[f64; 4]> {
    turned_box(commands, false, 0.0)
}

/// The box around a path turned upside down if `flipped`, then turned
/// clockwise by `angle` degrees about its own (0, 0) (GRC-9), as the SVG
/// Icon widget turns its icon; the backend draws it with the same turn.
pub fn turned_box(commands: &[Command], flipped: bool, angle: f64) -> Option<[f64; 4]> {
    let (sin, cos) = angle.to_radians().sin_cos();
    let flip = if flipped { -1.0 } else { 1.0 };
    let t = move |(x, y): Pt| {
        let y = y * flip;
        (x * cos - y * sin, x * sin + y * cos)
    };
    let points = reached(commands, &t);
    let (first, rest) = points.split_first()?;
    let mut b = [first.0, first.1, first.0, first.1];
    for (x, y) in rest {
        b = [b[0].min(*x), b[1].min(*y), b[2].max(*x), b[3].max(*y)];
    }
    Some([b[0], b[1], b[2] - b[0], b[3] - b[1]])
}

/// Where a cubic Bézier curve turns back on either axis, between its ends.
fn cubic_extremes(p0: Pt, p1: Pt, p2: Pt, p3: Pt) -> Vec<Pt> {
    let along = |t: f64| {
        let u = 1.0 - t;
        let f = |a: f64, b: f64, c: f64, d: f64| {
            u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
        };
        (f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1))
    };
    let mut ts = Vec::new();
    for (a0, a1, a2, a3) in [(p0.0, p1.0, p2.0, p3.0), (p0.1, p1.1, p2.1, p3.1)] {
        // Where the curve's slope on this axis is 0: a quadratic in t.
        let a = a3 - 3.0 * a2 + 3.0 * a1 - a0;
        let b = 2.0 * (a2 - 2.0 * a1 + a0);
        let c = a1 - a0;
        if a.abs() < 1e-12 {
            if b.abs() > 1e-12 {
                ts.push(-c / b);
            }
        } else {
            let disc = b * b - 4.0 * a * c;
            if disc >= 0.0 {
                let root = disc.sqrt();
                ts.push((-b + root) / (2.0 * a));
                ts.push((-b - root) / (2.0 * a));
            }
        }
    }
    ts.into_iter()
        .filter(|t| *t > 0.0 && *t < 1.0)
        .map(along)
        .collect()
}

/// Where a quadratic Bézier curve turns back on either axis.
fn quad_extremes(p0: Pt, p1: Pt, p2: Pt) -> Vec<Pt> {
    let mut out = Vec::new();
    for axis in 0..2 {
        let (a0, a1, a2) = if axis == 0 {
            (p0.0, p1.0, p2.0)
        } else {
            (p0.1, p1.1, p2.1)
        };
        let under = a0 - 2.0 * a1 + a2;
        if under.abs() > 1e-12 {
            let t = (a0 - a1) / under;
            if t > 0.0 && t < 1.0 {
                let u = 1.0 - t;
                let f = |a: f64, b: f64, c: f64| u * u * a + 2.0 * u * t * b + t * t * c;
                out.push((f(p0.0, p1.0, p2.0), f(p0.1, p1.1, p2.1)));
            }
        }
    }
    out
}

/// Points along an elliptical arc, close enough together for its box. The
/// arc is turned into its center and angles as the SVG specification says
/// (its appendix on implementation notes, "Conversion from endpoint to
/// center parameterization").
fn arc_points(from: Pt, radii: Pt, rotation: f64, (large, sweep): (bool, bool), to: Pt) -> Vec<Pt> {
    let (mut rx, mut ry) = (radii.0.abs(), radii.1.abs());
    if rx == 0.0 || ry == 0.0 || from == to {
        // A straight line, as SVG draws it.
        return Vec::new();
    }
    let phi = rotation.to_radians();
    let (sin, cos) = phi.sin_cos();
    let dx = (from.0 - to.0) / 2.0;
    let dy = (from.1 - to.1) / 2.0;
    let x1 = cos * dx + sin * dy;
    let y1 = -sin * dx + cos * dy;
    // Radii too small to reach are made just big enough.
    let grow = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if grow > 1.0 {
        rx *= grow.sqrt();
        ry *= grow.sqrt();
    }
    let num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut k = (num / den).max(0.0).sqrt();
    if large == sweep {
        k = -k;
    }
    let cx1 = k * rx * y1 / ry;
    let cy1 = -k * ry * x1 / rx;
    let cx = cos * cx1 - sin * cy1 + (from.0 + to.0) / 2.0;
    let cy = sin * cx1 + cos * cy1 + (from.1 + to.1) / 2.0;
    let angle = |ux: f64, uy: f64| uy.atan2(ux);
    let start = angle((x1 - cx1) / rx, (y1 - cy1) / ry);
    let end = angle((-x1 - cx1) / rx, (-y1 - cy1) / ry);
    let mut span = end - start;
    let full = 2.0 * std::f64::consts::PI;
    if sweep && span < 0.0 {
        span += full;
    } else if !sweep && span > 0.0 {
        span -= full;
    }
    const STEPS: usize = 64;
    (1..STEPS)
        .map(|i| {
            let a = start + span * i as f64 / STEPS as f64;
            let (x, y) = (rx * a.cos(), ry * a.sin());
            (cos * x - sin * y + cx, sin * x + cos * y + cy)
        })
        .collect()
}

/// Path data drawing what a graphic's points draw (GRC-7), in the same
/// numbers: each piece (pieces are divided by an empty line) starts with
/// `M`; a line joins its points with `L`; a polygon closes with `Z`; a
/// curve passes through them as the page draws it (Catmull-Rom, as `C`
/// segments). Empty when there are no points, or for a style that doesn't
/// use them.
pub fn from_points(points: &str, style: &str) -> String {
    let style = style.trim().to_lowercase();
    if !matches!(style.as_str(), "line" | "polygon" | "curve") {
        return String::new();
    }
    let mut pieces: Vec<Vec<Pt>> = vec![Vec::new()];
    for line in points.lines() {
        let point = line
            .split_once(',')
            .and_then(|(x, y)| Some((x.trim().parse().ok()?, y.trim().parse().ok()?)));
        match point {
            Some(p) => pieces.last_mut().map_or((), |piece| piece.push(p)),
            None if pieces.last().is_some_and(|p| !p.is_empty()) => pieces.push(Vec::new()),
            None => {}
        }
    }
    // Two decimals at most, as the page draws curves.
    let n = |v: f64| crate::interp::format_number((v * 100.0).round() / 100.0);
    let at = |(x, y): Pt| format!("{} {}", n(x), n(y));
    pieces
        .iter()
        .filter(|p| !p.is_empty())
        .map(|pts| {
            let mut d = format!("M{}", at(pts[0]));
            if style == "curve" && pts.len() > 2 {
                for i in 0..pts.len() - 1 {
                    let p0 = pts[i.saturating_sub(1)];
                    let (p1, p2) = (pts[i], pts[i + 1]);
                    let p3 = pts[(i + 2).min(pts.len() - 1)];
                    let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
                    let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
                    d += &format!(" C{} {} {}", at(c1), at(c2), at(p2));
                }
            } else {
                for p in &pts[1..] {
                    d += &format!(" L{}", at(*p));
                }
                if style == "polygon" {
                    d += " Z";
                }
            }
            d
        })
        .collect::<Vec<_>>()
        .join(" ")
}
