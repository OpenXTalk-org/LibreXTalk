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

/// Points along an elliptical arc, close enough together for its box.
fn arc_points(from: Pt, radii: Pt, rotation: f64, flags: (bool, bool), to: Pt) -> Vec<Pt> {
    const STEPS: usize = 64;
    let Some(arc) = Arc::new(from, radii, rotation, flags, to) else {
        return Vec::new();
    };
    (1..STEPS)
        .map(|i| arc.at(arc.start + arc.span * i as f64 / STEPS as f64, 0.0))
        .collect()
}

/// An elliptical arc by its center and angles.
struct Arc {
    center: Pt,
    radii: Pt,
    /// The sine and cosine of how far it is turned.
    turn: Pt,
    start: f64,
    span: f64,
}

impl Arc {
    /// The place at an angle, and `along` times the curve's direction there
    /// further on.
    fn at(&self, angle: f64, along: f64) -> Pt {
        let (sin, cos) = angle.sin_cos();
        let x = self.radii.0 * (cos - along * sin);
        let y = self.radii.1 * (sin + along * cos);
        let (turn_sin, turn_cos) = self.turn;
        (
            turn_cos * x - turn_sin * y + self.center.0,
            turn_sin * x + turn_cos * y + self.center.1,
        )
    }

    /// The arc as curves of at most a quarter turn: two control points and
    /// an end for each. The length of the handles is the usual one for a
    /// circle's part.
    fn curves(&self) -> Vec<[Pt; 3]> {
        let parts = (self.span.abs() / std::f64::consts::FRAC_PI_2)
            .ceil()
            .max(1.0);
        let step = self.span / parts;
        let handle = 4.0 / 3.0 * (step / 4.0).tan();
        (0..parts as usize)
            .map(|i| {
                let a = self.start + step * i as f64;
                let b = a + step;
                [self.at(a, handle), self.at(b, -handle), self.at(b, 0.0)]
            })
            .collect()
    }

    /// From its ends, as the SVG specification says (its appendix on
    /// implementation notes, "Conversion from endpoint to center
    /// parameterization"). None for a straight line.
    fn new(
        from: Pt,
        radii: Pt,
        rotation: f64,
        (large, sweep): (bool, bool),
        to: Pt,
    ) -> Option<Arc> {
        let (mut rx, mut ry) = (radii.0.abs(), radii.1.abs());
        if rx == 0.0 || ry == 0.0 || from == to {
            // A straight line, as SVG draws it.
            return None;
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
        Some(Arc {
            center: (cx, cy),
            radii: (rx, ry),
            turn: (sin, cos),
            start,
            span,
        })
    }
}

/// The same path with every place moved by `to`, such as `Fit::to_card`,
/// which may turn and stretch it. Only `M`, `L`, `C`, `Q`, and `Z` are left:
/// an arc stretched sideways isn't one SVG can write, but its curves are.
pub fn mapped(commands: &[Command], to: impl Fn(Pt) -> Pt) -> Vec<Command> {
    let mut out = Vec::new();
    let mut add = |letter: char, points: &[Pt]| {
        let args = points.iter().flat_map(|p| {
            let (x, y) = to(*p);
            [(x * 100.0).round() / 100.0, (y * 100.0).round() / 100.0]
        });
        out.push(Command {
            letter,
            args: args.collect(),
        });
    };
    let (mut pen, mut began): (Pt, Pt) = ((0.0, 0.0), (0.0, 0.0));
    // The last curve's control point, which S and T mirror.
    let mut control: Option<(char, Pt)> = None;
    for c in commands {
        let upper = c.letter.to_ascii_uppercase();
        let base = if c.letter.is_ascii_lowercase() {
            pen
        } else {
            (0.0, 0.0)
        };
        let a = &c.args;
        let pt = |i: usize| (a[i] + base.0, a[i + 1] + base.1);
        let mirror = |kind: char| match control {
            Some((k, p)) if k == kind => (2.0 * pen.0 - p.0, 2.0 * pen.1 - p.1),
            _ => pen,
        };
        let mut next = None;
        pen = match upper {
            'M' => {
                began = pt(0);
                add('M', &[began]);
                began
            }
            'L' => {
                add('L', &[pt(0)]);
                pt(0)
            }
            'H' => {
                let p = (a[0] + base.0, pen.1);
                add('L', &[p]);
                p
            }
            'V' => {
                let p = (pen.0, a[0] + base.1);
                add('L', &[p]);
                p
            }
            'C' => {
                add('C', &[pt(0), pt(2), pt(4)]);
                next = Some(('C', pt(2)));
                pt(4)
            }
            'S' => {
                add('C', &[mirror('C'), pt(0), pt(2)]);
                next = Some(('C', pt(0)));
                pt(2)
            }
            'Q' => {
                add('Q', &[pt(0), pt(2)]);
                next = Some(('Q', pt(0)));
                pt(2)
            }
            'T' => {
                let m = mirror('Q');
                add('Q', &[m, pt(0)]);
                next = Some(('Q', m));
                pt(0)
            }
            'A' => {
                let end = pt(5);
                let flags = (a[3] != 0.0, a[4] != 0.0);
                match Arc::new(pen, (a[0], a[1]), a[2], flags, end) {
                    Some(arc) => arc.curves().iter().for_each(|c| add('C', c)),
                    None => add('L', &[end]),
                }
                end
            }
            _ => {
                add('Z', &[]);
                began
            }
        };
        control = next;
    }
    out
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

// ----- handles on a path (GRC-6) ---------------------------------------------

/// A handle on a path, in its own numbers: an end of a segment (a point),
/// or a curve's control point, which is joined by a handlebar to the
/// points it belongs to (their places in the list of handles).
#[derive(Clone, Debug, PartialEq)]
pub struct Handle {
    pub at: (f64, f64),
    pub control: bool,
    pub joined: Vec<usize>,
}

/// A command with its places worked out: where each of its pairs of
/// numbers is, whether it was written relative or not. `rest` holds an
/// arc's radii, turn, and flags, which aren't places.
#[derive(Clone, Debug, PartialEq)]
struct Placed {
    letter: char,
    pairs: Vec<Pt>,
    rest: Vec<f64>,
}

/// Every command's places (GRC-6), as SVG works them out: a lowercase
/// command's numbers are from where the pen is; H and V keep the pen's
/// other number; Z takes the pen back to where its piece started.
fn place_all(commands: &[Command]) -> Vec<Placed> {
    let mut out = Vec::new();
    let mut pen: Pt = (0.0, 0.0);
    let mut start: Pt = (0.0, 0.0);
    for Command { letter, args } in commands {
        let base = if letter.is_ascii_lowercase() {
            pen
        } else {
            (0.0, 0.0)
        };
        let at = |i: usize| (base.0 + args[i], base.1 + args[i + 1]);
        let (pairs, rest) = match letter.to_ascii_uppercase() {
            'M' | 'L' | 'T' => (vec![at(0)], vec![]),
            'H' => (vec![(base.0 + args[0], pen.1)], vec![]),
            'V' => (vec![(pen.0, base.1 + args[0])], vec![]),
            'C' => (vec![at(0), at(2), at(4)], vec![]),
            'S' | 'Q' => (vec![at(0), at(2)], vec![]),
            'A' => (vec![at(5)], args[..5].to_vec()),
            _ => (vec![], vec![]),
        };
        match pairs.last() {
            Some(end) => pen = *end,
            None => pen = start,
        }
        if letter.eq_ignore_ascii_case(&'m') {
            start = pen;
        }
        out.push(Placed {
            letter: *letter,
            pairs,
            rest,
        });
    }
    out
}

/// Which pair of which command each handle is, in order: a command's
/// control points, then its end.
fn handle_slots(placed: &[Placed]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (i, p) in placed.iter().enumerate() {
        for k in 0..p.pairs.len() {
            out.push((i, k));
        }
    }
    out
}

/// The handles of a path (GRC-6): an end for each segment, and a curve's
/// control points, joined to the ends they belong to. A cubic curve (C)
/// has two, the first joined to where it starts, the second to where it
/// ends; S has its second only (its first mirrors the curve before); a
/// quadratic one (Q) has one, joined to both ends; T and arcs have only
/// their ends.
pub fn handles(commands: &[Command]) -> Vec<Handle> {
    let placed = place_all(commands);
    let slots = handle_slots(&placed);
    let index_of = |cmd: usize, pair: usize| slots.iter().position(|s| *s == (cmd, pair));
    let mut out = Vec::new();
    // The handle the next segment starts from, and where a piece started.
    let mut from: Option<usize> = None;
    let mut piece_start: Option<usize> = None;
    for (i, p) in placed.iter().enumerate() {
        let upper = p.letter.to_ascii_uppercase();
        if upper == 'Z' {
            from = piece_start;
            continue;
        }
        let end = index_of(i, p.pairs.len() - 1);
        for (k, at) in p.pairs.iter().enumerate() {
            let is_end = k == p.pairs.len() - 1;
            let joined: Vec<usize> = match (upper, k) {
                _ if is_end => vec![],
                ('C', 0) => from.into_iter().collect(),
                ('C', _) | ('S', _) => end.into_iter().collect(),
                ('Q', _) => from.into_iter().chain(end).collect(),
                _ => vec![],
            };
            out.push(Handle {
                at: *at,
                control: !is_end,
                joined,
            });
        }
        if upper == 'M' {
            piece_start = end;
        }
        from = end;
    }
    out
}

/// Move a path's handle, counted from 0 as `handles` lists them, to a
/// place in the path's own numbers (GRC-6), and give the path written
/// again: every command keeps its letter, so relative ones stay relative,
/// and everything else stays where it was. Moving an end takes the
/// control points joined only to it along: the curve's own handlebars.
/// None when there is no such handle.
pub fn move_handle(commands: &[Command], index: usize, to: Pt) -> Option<Vec<Command>> {
    let before = place_all(commands);
    let slots = handle_slots(&before);
    let (cmd, pair) = *slots.get(index)?;
    let mut after = before.clone();
    let old = before[cmd].pairs[pair];
    let (dx, dy) = (to.0 - old.0, to.1 - old.1);
    after[cmd].pairs[pair] = to;
    let is_end = pair == before[cmd].pairs.len() - 1;
    if is_end {
        let shift = |p: &mut Pt| *p = (p.0 + dx, p.1 + dy);
        // Its own curve's second control point.
        match before[cmd].letter.to_ascii_uppercase() {
            'C' => shift(&mut after[cmd].pairs[1]),
            'S' => shift(&mut after[cmd].pairs[0]),
            _ => {}
        }
        // The next curve's first control point, if it starts here.
        if let Some(next) = after.get_mut(cmd + 1) {
            if next.letter.eq_ignore_ascii_case(&'c') {
                shift(&mut next.pairs[0]);
            }
        }
    }
    Some(write_again(commands, &before, &after))
}

/// Commands for `after`'s places, with `commands`' letters: a command whose
/// places, and for a relative one where the pen was, didn't change keeps
/// its numbers as they were written.
fn write_again(commands: &[Command], before: &[Placed], after: &[Placed]) -> Vec<Command> {
    let round = |n: f64| (n * 1000.0).round() / 1000.0;
    let mut out = Vec::new();
    let (mut pen_before, mut pen, mut start) = ((0.0, 0.0), (0.0, 0.0), (0.0, 0.0));
    let mut start_before = (0.0, 0.0);
    for (i, (b, a)) in before.iter().zip(after).enumerate() {
        let relative = a.letter.is_ascii_lowercase();
        let same = b.pairs == a.pairs && (!relative || pen == pen_before);
        let mut command = commands[i].clone();
        if !same {
            let base = if relative { pen } else { (0.0, 0.0) };
            let rel = |p: &Pt| [round(p.0 - base.0), round(p.1 - base.1)];
            let end = a.pairs.last().copied().unwrap_or(start);
            command = match a.letter.to_ascii_uppercase() {
                // A straight line across or down that no longer is one
                // becomes a line.
                'H' if end.1 != pen.1 => line(relative, rel(&end)),
                'V' if end.0 != pen.0 => line(relative, rel(&end)),
                'H' => Command {
                    letter: a.letter,
                    args: vec![rel(&end)[0]],
                },
                'V' => Command {
                    letter: a.letter,
                    args: vec![rel(&end)[1]],
                },
                'A' => {
                    let mut args = a.rest.clone();
                    args.extend(rel(&end));
                    Command {
                        letter: a.letter,
                        args,
                    }
                }
                _ => Command {
                    letter: a.letter,
                    args: a.pairs.iter().flat_map(rel).collect(),
                },
            };
        }
        out.push(command);
        // Where the pen is next, before and after.
        let next = |p: &Placed, s: Pt| p.pairs.last().copied().unwrap_or(s);
        pen_before = next(b, start_before);
        pen = next(a, start);
        if a.letter.eq_ignore_ascii_case(&'m') {
            start = pen;
            start_before = pen_before;
        }
    }
    out
}

fn line(relative: bool, args: [f64; 2]) -> Command {
    Command {
        letter: if relative { 'l' } else { 'L' },
        args: args.to_vec(),
    }
}

/// Path data for commands, as `parse` reads it: each command's letter and
/// its numbers, with spaces between.
pub fn write(commands: &[Command]) -> String {
    commands
        .iter()
        .map(|c| {
            let numbers: Vec<String> = c
                .args
                .iter()
                .map(|n| crate::interp::format_number(*n))
                .collect();
            if numbers.is_empty() {
                c.letter.to_string()
            } else {
                format!("{}{}", c.letter, numbers.join(" "))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A point in a path's own numbers turned as `turned_box` turns it (GRC-9),
/// and back.
pub fn turn(p: Pt, flipped: bool, angle: f64) -> Pt {
    let (sin, cos) = angle.to_radians().sin_cos();
    let y = if flipped { -p.1 } else { p.1 };
    (p.0 * cos - y * sin, p.0 * sin + y * cos)
}

pub fn unturn(p: Pt, flipped: bool, angle: f64) -> Pt {
    let (sin, cos) = angle.to_radians().sin_cos();
    let (x, y) = (p.0 * cos + p.1 * sin, -p.0 * sin + p.1 * cos);
    (x, if flipped { -y } else { y })
}

/// Where a path's own numbers are on the card (GRC-3, GRC-8, GRC-9), as
/// the backend draws it: turned, then its box fitted into the graphic's
/// rect less half the line, stretched or, keeping its shape, in the middle.
#[derive(Clone, Debug)]
pub struct Fit {
    flipped: bool,
    angle: f64,
    /// The turned path's box's top left.
    origin: Pt,
    scale: Pt,
    /// Where that top left is on the card.
    offset: Pt,
    /// Half the line: the room left around the path in the rect.
    half: f64,
}

/// How a graphic's settings fit its path: `rect` on the card, its line's
/// width, whether it keeps its shape, and how it is turned.
pub struct Placing {
    pub rect: [f64; 4],
    pub line: f64,
    pub keep_ratio: bool,
    pub flipped: bool,
    pub angle: f64,
}

impl Fit {
    pub fn new(commands: &[Command], placing: &Placing) -> Option<Fit> {
        let [bx, by, bw, bh] = turned_box(commands, placing.flipped, placing.angle)?;
        // A box with no width or height counts as 1, as the backend's does.
        let (bw, bh) = (
            if bw == 0.0 { 1.0 } else { bw },
            if bh == 0.0 { 1.0 } else { bh },
        );
        let [l, t, r, b] = placing.rect;
        let half = (placing.line.max(0.0) / 2.0).ceil();
        let (w, h) = ((r - l - 2.0 * half).max(0.0), (b - t - 2.0 * half).max(0.0));
        let (scale, offset) = if placing.keep_ratio {
            let s = (w / bw).min(h / bh);
            (
                (s, s),
                (l + half + (w - s * bw) / 2.0, t + half + (h - s * bh) / 2.0),
            )
        } else {
            ((w / bw, h / bh), (l + half, t + half))
        };
        Some(Fit {
            flipped: placing.flipped,
            angle: placing.angle,
            origin: (bx, by),
            scale,
            offset,
            half,
        })
    }

    /// A place in the path's numbers, on the card.
    pub fn to_card(&self, p: Pt) -> Pt {
        let (x, y) = turn(p, self.flipped, self.angle);
        (
            self.offset.0 + (x - self.origin.0) * self.scale.0,
            self.offset.1 + (y - self.origin.1) * self.scale.1,
        )
    }

    /// A place on the card, in the path's numbers. None when the path is
    /// drawn with no width or height, so the card has no place for it.
    pub fn from_card(&self, p: Pt) -> Option<Pt> {
        if self.scale.0 == 0.0 || self.scale.1 == 0.0 {
            return None;
        }
        let turned = (
            (p.0 - self.offset.0) / self.scale.0 + self.origin.0,
            (p.1 - self.offset.1) / self.scale.1 + self.origin.1,
        );
        Some(unturn(turned, self.flipped, self.angle))
    }

    /// The rect that draws `commands` at this fit's scale, with its box's
    /// top left where this fit puts it (GRC-6): after a handle moves, the
    /// rest of the shape stays where it was on the card.
    pub fn rect_for(&self, commands: &[Command]) -> Option<[f64; 4]> {
        let [bx, by, bw, bh] = turned_box(commands, self.flipped, self.angle)?;
        let left = self.offset.0 + (bx - self.origin.0) * self.scale.0 - self.half;
        let top = self.offset.1 + (by - self.origin.1) * self.scale.1 - self.half;
        Some([
            left,
            top,
            left + bw * self.scale.0 + 2.0 * self.half,
            top + bh * self.scale.1 + 2.0 * self.half,
        ])
    }
}

// ----- curving and adding points (GRC-11, GRC-12) ---------------------------

/// Where the pen is before each command: at the end of the one before, or,
/// after a Z, where its piece started.
fn pens_of(placed: &[Placed]) -> Vec<Pt> {
    let mut out = Vec::new();
    let (mut pen, mut start): (Pt, Pt) = ((0.0, 0.0), (0.0, 0.0));
    for p in placed {
        out.push(pen);
        pen = p.pairs.last().copied().unwrap_or(start);
        if p.letter.eq_ignore_ascii_case(&'m') {
            start = pen;
        }
    }
    out
}

/// A straight segment's letters, and a cubic curve's.
fn is_straight(letter: char) -> bool {
    matches!(letter.to_ascii_uppercase(), 'L' | 'H' | 'V')
}

fn is_cubic(letter: char) -> bool {
    letter.eq_ignore_ascii_case(&'c')
}

/// `letter`'s case, for a command of kind `upper`: a relative command
/// stays relative.
fn in_case_of(letter: char, upper: char) -> char {
    if letter.is_ascii_lowercase() {
        upper.to_ascii_lowercase()
    } else {
        upper
    }
}

/// A segment next to a point: a command of the path, or the line a Z
/// draws back to where its piece started, which a new command placed just
/// before the Z can take over.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Command(usize),
    Closing(usize),
}

/// The commands and places, with a command placed before index `at`: in
/// `before` it is a point where the pen already is, so the pens of what
/// follows are worked out as they were, and `write_again` writes it out.
fn insert_placed(
    commands: &mut Vec<Command>,
    before: &mut Vec<Placed>,
    after: &mut Vec<Placed>,
    at: usize,
    new: Placed,
    pen: Pt,
) {
    commands.insert(
        at,
        Command {
            letter: new.letter,
            args: vec![],
        },
    );
    before.insert(
        at,
        Placed {
            letter: new.letter,
            pairs: vec![pen],
            rest: vec![],
        },
    );
    after.insert(at, new);
}

/// Switch a path's point between straight and curved (GRC-11): `index` is
/// an end handle, counted from 0 as `handles` lists them. A straight point
/// gets two control points along the line from the point before it to the
/// one after, a sixth of that line's length each side, so the curve passes
/// through it smoothly; its segments become cubic curves (C), each in its
/// own case. A curved point's control points go back onto it, and a curve
/// whose control points are both on its own ends becomes a line again.
/// None for a control point, a point with no segment next to it, or one
/// next to an S, Q, T, or arc segment, which aren't changed.
pub fn toggle_curve(commands: &[Command], index: usize) -> Option<Vec<Command>> {
    let before = place_all(commands);
    let slots = handle_slots(&before);
    let (cmd, pair) = *slots.get(index)?;
    if pair + 1 != before[cmd].pairs.len() {
        return None;
    }
    let pens = pens_of(&before);
    let upper = |i: usize| before[i].letter.to_ascii_uppercase();
    let p = before[cmd].pairs[pair];
    // The piece the point is in: its M, its start, and its Z if it closes.
    let first = (0..=cmd).rev().find(|&i| upper(i) == 'M')?;
    let start = before[first].pairs[0];
    let end = (cmd + 1..before.len())
        .find(|&i| upper(i) == 'M')
        .unwrap_or(before.len());
    let closing = (cmd + 1..end).find(|&i| upper(i) == 'Z');
    let last = closing.map(|z| z - 1);
    // A closed piece's start is one point, written twice when the piece's
    // last segment ends there: its M, and that segment's end.
    let at_start = cmd == first || (Some(cmd) == last && p == start && closing.is_some());
    let incoming = if cmd != first {
        Some(Side::Command(cmd))
    } else {
        match (closing, last) {
            (Some(_), Some(l)) if l > first && before[l].pairs.last() == Some(&start) => {
                Some(Side::Command(l))
            }
            (Some(z), _) => Some(Side::Closing(z)),
            _ => None,
        }
    };
    let outgoing = if at_start && closing.is_some() && cmd != first {
        // The last segment's end, at the piece's start: the next segment
        // is the piece's first.
        (first + 1 < end).then_some(Side::Command(first + 1))
    } else {
        match before.get(cmd + 1).map(|n| n.letter.to_ascii_uppercase()) {
            Some('Z') if p != start => closing.map(Side::Closing),
            Some(l) if l != 'M' && l != 'Z' => Some(Side::Command(cmd + 1)),
            _ => None,
        }
    };
    if incoming.is_none() && outgoing.is_none() {
        return None;
    }
    // Only straight segments and cubic curves are changed.
    for side in [incoming, outgoing].into_iter().flatten() {
        if let Side::Command(i) = side {
            if !is_straight(before[i].letter) && !is_cubic(before[i].letter) {
                return None;
            }
        }
    }
    // Where the segments next to it start and end.
    let from = incoming.map(|s| match s {
        Side::Command(i) => pens[i],
        Side::Closing(z) => pens[z],
    });
    let to = outgoing.map(|s| match s {
        Side::Command(i) => *before[i].pairs.last().unwrap_or(&start),
        Side::Closing(_) => start,
    });
    let curved = [incoming, outgoing].iter().any(|side| match side {
        Some(Side::Command(i)) if is_cubic(before[*i].letter) => {
            let pairs = &before[*i].pairs;
            if Some(*side) == Some(incoming) {
                pairs[1] != p
            } else {
                pairs[0] != p
            }
        }
        _ => false,
    });
    let mut commands = commands.to_vec();
    let mut before = before;
    let mut after = before.clone();
    if curved {
        // Straight again: the control points go back onto the point, and a
        // curve with both on its own ends is a line.
        if let Some(Side::Command(i)) = incoming {
            if is_cubic(after[i].letter) {
                after[i].pairs[1] = p;
            }
        }
        if let Some(Side::Command(i)) = outgoing {
            if is_cubic(after[i].letter) {
                after[i].pairs[0] = p;
            }
        }
        for side in [incoming, outgoing].into_iter().flatten() {
            if let Side::Command(i) = side {
                let a = &after[i];
                let pen = pens[i];
                if is_cubic(a.letter) && a.pairs[0] == pen && a.pairs[1] == a.pairs[2] {
                    let end = a.pairs[2];
                    after[i] = Placed {
                        letter: in_case_of(a.letter, 'L'),
                        pairs: vec![end],
                        rest: vec![],
                    };
                }
            }
        }
        return Some(write_again(&commands, &before, &after));
    }
    // Curved: a sixth of the line from the point before to the point after.
    let d = match (from, to) {
        (Some(a), Some(b)) => ((b.0 - a.0) / 6.0, (b.1 - a.1) / 6.0),
        (Some(a), None) => ((p.0 - a.0) / 3.0, (p.1 - a.1) / 3.0),
        (None, Some(b)) => ((b.0 - p.0) / 3.0, (b.1 - p.1) / 3.0),
        (None, None) => return None,
    };
    let back = (p.0 - d.0, p.1 - d.1);
    let ahead = (p.0 + d.0, p.1 + d.1);
    let cubic = |letter: char, pairs: Vec<Pt>| Placed {
        letter: in_case_of(letter, 'C'),
        pairs,
        rest: vec![],
    };
    // The outgoing side first: a new command before a Z moves the indexes
    // after it, never those before.
    match outgoing {
        Some(Side::Command(i)) if is_cubic(after[i].letter) => after[i].pairs[0] = ahead,
        Some(Side::Command(i)) => {
            let b = *after[i].pairs.last()?;
            after[i] = cubic(after[i].letter, vec![ahead, b, b]);
        }
        Some(Side::Closing(z)) => {
            let made = cubic(before[z].letter, vec![ahead, start, start]);
            insert_placed(&mut commands, &mut before, &mut after, z, made, pens[z]);
        }
        None => {}
    }
    match incoming {
        Some(Side::Command(i)) if is_cubic(after[i].letter) => after[i].pairs[1] = back,
        Some(Side::Command(i)) => {
            let a = pens[i];
            let end = *after[i].pairs.last()?;
            after[i] = cubic(after[i].letter, vec![a, back, end]);
        }
        Some(Side::Closing(z)) => {
            // The point is the piece's start: the closing line, from the
            // last point, becomes a curve into it.
            let at = if matches!(outgoing, Some(Side::Closing(_))) {
                z + 1
            } else {
                z
            };
            let made = cubic(before[at].letter, vec![pens[at], back, start]);
            let pen = pens_of(&before)[at];
            insert_placed(&mut commands, &mut before, &mut after, at, made, pen);
        }
        None => {}
    }
    Some(write_again(&commands, &before, &after))
}

/// The point at `t` (0 to 1) along a segment from `a`: a straight one to
/// its end, or a cubic curve through its control points.
fn along(a: Pt, seg: &Placed, t: f64) -> Pt {
    let lerp = |p: Pt, q: Pt, t: f64| (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
    if is_cubic(seg.letter) {
        let [c1, c2, b] = [seg.pairs[0], seg.pairs[1], seg.pairs[2]];
        let (ab, bc, cd) = (lerp(a, c1, t), lerp(c1, c2, t), lerp(c2, b, t));
        let (abc, bcd) = (lerp(ab, bc, t), lerp(bc, cd, t));
        lerp(abc, bcd, t)
    } else {
        lerp(a, *seg.pairs.last().unwrap_or(&a), t)
    }
}

/// Add a point to a path where its line passes nearest `near` (GRC-12),
/// within `reach`, both measured by `measure` (the card's pixels, for a
/// path drawn on a card): the segment there is split in two, a straight
/// one into two lines, a cubic curve into two curves of the same shape.
/// The new point keeps the letters' cases. None when no straight segment
/// or cubic curve passes within reach (S, Q, T, and arc segments aren't
/// split).
pub fn add_point(
    commands: &[Command],
    near: Pt,
    reach: f64,
    measure: &dyn Fn(Pt) -> Pt,
) -> Option<Vec<Command>> {
    let mut before = place_all(commands);
    let pens = pens_of(&before);
    // Every segment: a command, or the line a Z draws back.
    let mut segments: Vec<(Side, Pt, Placed)> = Vec::new();
    let mut start: Pt = (0.0, 0.0);
    for (i, p) in before.iter().enumerate() {
        let upper = p.letter.to_ascii_uppercase();
        if upper == 'M' {
            start = p.pairs[0];
        } else if upper == 'Z' {
            if pens[i] != start {
                let line = Placed {
                    letter: 'L',
                    pairs: vec![start],
                    rest: vec![],
                };
                segments.push((Side::Closing(i), pens[i], line));
            }
        } else if is_straight(p.letter) || is_cubic(p.letter) {
            segments.push((Side::Command(i), pens[i], p.clone()));
        }
    }
    let distance = |q: Pt| {
        let m = measure(q);
        ((m.0 - near.0).powi(2) + (m.1 - near.1).powi(2)).sqrt()
    };
    // The nearest place: sampled, then narrowed down around the best.
    let mut best: Option<(usize, f64, f64)> = None;
    for (k, (_, a, seg)) in segments.iter().enumerate() {
        for step in 1..64 {
            let t = f64::from(step) / 64.0;
            let d = distance(along(*a, seg, t));
            if best.is_none_or(|(_, _, bd)| d < bd) {
                best = Some((k, t, d));
            }
        }
    }
    let (k, mut t, _) = best?;
    let (side, a, seg) = segments[k].clone();
    let mut width = 1.0 / 64.0;
    for _ in 0..30 {
        let (lo, hi) = ((t - width).max(0.001), (t + width).min(0.999));
        let (d1, d2) = (distance(along(a, &seg, lo)), distance(along(a, &seg, hi)));
        t = if d1 < d2 {
            (lo + t) / 2.0
        } else {
            (t + hi) / 2.0
        };
        width /= 2.0;
    }
    if distance(along(a, &seg, t)) > reach {
        return None;
    }
    let mut commands = commands.to_vec();
    let mut after = before.clone();
    let round = |p: Pt| {
        (
            (p.0 * 1000.0).round() / 1000.0,
            (p.1 * 1000.0).round() / 1000.0,
        )
    };
    let lerp = |p: Pt, q: Pt| (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
    match side {
        Side::Closing(z) => {
            // A line to the new point, before the Z draws the rest.
            let q = round(along(a, &seg, t));
            let made = Placed {
                letter: in_case_of(before[z].letter, 'L'),
                pairs: vec![q],
                rest: vec![],
            };
            insert_placed(&mut commands, &mut before, &mut after, z, made, pens[z]);
        }
        Side::Command(i) if is_cubic(seg.letter) => {
            // De Casteljau's split: two curves along the same line.
            let [c1, c2, b] = [seg.pairs[0], seg.pairs[1], seg.pairs[2]];
            let (ab, bc, cd) = (lerp(a, c1), lerp(c1, c2), lerp(c2, b));
            let (abc, bcd) = (lerp(ab, bc), lerp(bc, cd));
            let q = round(lerp(abc, bcd));
            after[i].pairs = vec![round(bcd), round(cd), b];
            let made = Placed {
                letter: seg.letter,
                pairs: vec![round(ab), round(abc), q],
                rest: vec![],
            };
            insert_placed(&mut commands, &mut before, &mut after, i, made, a);
        }
        Side::Command(i) => {
            let q = round(along(a, &seg, t));
            let made = Placed {
                letter: in_case_of(seg.letter, 'L'),
                pairs: vec![q],
                rest: vec![],
            };
            insert_placed(&mut commands, &mut before, &mut after, i, made, a);
        }
    }
    Some(write_again(&commands, &before, &after))
}
/// The fewest of these points that stay within `most` pixels of the line
/// they draw (Ramer, Douglas, and Peucker's method): for a curve drawn by
/// hand (TL-10), which has a point for every move of the mouse.
pub(crate) fn thinned(points: &[(f64, f64)], most: f64) -> Vec<(f64, f64)> {
    let mut keep = vec![false; points.len()];
    let Some(last) = points.len().checked_sub(1) else {
        return Vec::new();
    };
    (keep[0], keep[last]) = (true, true);
    // A list rather than a function that calls itself: a long line would
    // take a deep stack.
    let mut parts = vec![(0, last)];
    while let Some((a, b)) = parts.pop() {
        let away = |p: &(f64, f64)| {
            let (ax, ay) = points[a];
            let (dx, dy) = (points[b].0 - ax, points[b].1 - ay);
            let (px, py) = (p.0 - ax, p.1 - ay);
            let length = dx * dx + dy * dy;
            let along = if length == 0.0 {
                0.0
            } else {
                ((px * dx + py * dy) / length).clamp(0.0, 1.0)
            };
            (px - along * dx).hypot(py - along * dy)
        };
        let farthest = (a + 1..b)
            .map(|i| (i, away(&points[i])))
            .max_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((i, far)) = farthest {
            if far > most {
                keep[i] = true;
                parts.extend([(a, i), (i, b)]);
            }
        }
    }
    let kept = points.iter().zip(keep).filter(|(_, k)| *k);
    kept.map(|(p, _)| *p).collect()
}
