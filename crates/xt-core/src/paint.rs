//! Painting in images (CLAUDE.md 5.20, rules PNT-1 to PNT-12): the pixels
//! of a picture, the codec that reads and writes picture files, and what
//! each paint tool paints.
//!
//! The paint tools are hard-edged, as HyperCard's and MacPaint's were: a
//! pixel is painted or it isn't. HyperCard 1.0's Options menu (HyperCard
//! User's Guide, 1987, pp. 172-181) gives Draw Multiple and Draw Centered;
//! MacPaint gave Brush Mirrors. Here they are an image's own
//! `brushMultiples`, `drawCentered`, and `brushMirrors`, with HyperCard's
//! global `the multiple`, `the centered`, and `the multiSpace` working as
//! well. The brush shapes are libreXTalk's own set (PNT-12), since
//! HyperCard's and LiveCode's aren't ours to copy.
//!
//! No I/O and no dependencies: reading and writing files is the codec's job
//! (`xt-image`), registered with `Interpreter::set_image_codec`.

/// A picture's pixels: 4 bytes each, red, green, blue, and alpha, from the
/// top left, a row at a time.
#[derive(Debug, Clone, PartialEq)]
pub struct Pixels {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

impl Pixels {
    /// A picture of this size, every pixel transparent, as a new image is
    /// in OpenXTalk (observed in OXT-Beyond, 2026-12-11).
    pub fn new(width: usize, height: usize) -> Self {
        Pixels {
            width,
            height,
            rgba: vec![0; width * height * 4],
        }
    }

    pub fn get(&self, x: usize, y: usize) -> [u8; 4] {
        let i = (y * self.width + x) * 4;
        [
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        ]
    }

    pub fn set(&mut self, x: usize, y: usize, rgba: [u8; 4]) {
        if x < self.width && y < self.height {
            let i = (y * self.width + x) * 4;
            self.rgba[i..i + 4].copy_from_slice(&rgba);
        }
    }

    /// Paint one pixel, if it is in the picture: anywhere else is outside
    /// the image, and nothing happens there.
    pub(crate) fn put(&mut self, x: i64, y: i64, rgba: [u8; 4]) {
        if x >= 0 && y >= 0 {
            self.set(x as usize, y as usize, rgba);
        }
    }

    /// The part from `x1, y1` up to (not including) `x2, y2`.
    pub(crate) fn cropped(&self, x1: usize, y1: usize, x2: usize, y2: usize) -> Pixels {
        let mut out = Pixels::new(x2 - x1, y2 - y1);
        for y in y1..y2 {
            for x in x1..x2 {
                out.set(x - x1, y - y1, self.get(x, y));
            }
        }
        out
    }

    /// The picture at another size, each pixel taken from the nearest one,
    /// so hard edges stay hard. An image shows its picture at the size of
    /// its rect, and `the imageData` is what it shows (OpenXTalk's
    /// Dictionary, imageData).
    pub fn resized(&self, width: usize, height: usize) -> Pixels {
        if (width, height) == (self.width, self.height) {
            return self.clone();
        }
        let mut out = Pixels::new(width, height);
        if self.width == 0 || self.height == 0 {
            return out;
        }
        for y in 0..height {
            let sy = y * self.height / height;
            for x in 0..width {
                out.set(x, y, self.get(x * self.width / width, sy));
            }
        }
        out
    }

    /// The picture at another size, as an image's `resizeQuality` asks
    /// (IMG-16): `normal` takes the nearest pixel, `good` goes evenly from
    /// each pixel to the next (bilinear), and `best` follows a curve through
    /// four (bicubic, Catmull and Rom's). Made smaller, each pixel is the
    /// average of all it stands for.
    pub fn scaled(&self, width: usize, height: usize, quality: &str) -> Pixels {
        let (reach, weight): (f64, fn(f64) -> f64) = match quality {
            "good" => (1.0, |x| 1.0 - x),
            "best" => (2.0, |x| {
                if x < 1.0 {
                    (1.5 * x - 2.5) * x * x + 1.0
                } else {
                    ((-0.5 * x + 2.5) * x - 4.0) * x + 2.0
                }
            }),
            _ => return self.resized(width, height),
        };
        let mut out = Pixels::new(width, height);
        if (width, height) == (self.width, self.height) {
            return self.clone();
        }
        if width == 0 || height == 0 || self.width == 0 || self.height == 0 {
            return out;
        }
        // For each new place along a side: the first old one it is made
        // from, and how much each from there on counts.
        let places = |old: usize, new: usize| -> Vec<(usize, Vec<f64>)> {
            let step = old as f64 / new as f64;
            let wide = step.max(1.0);
            let place = |i: usize| {
                let center = (i as f64 + 0.5) * step - 0.5;
                let first = (center - reach * wide).ceil() as i64;
                let last = (center + reach * wide).floor() as i64;
                let edge = old as i64 - 1;
                let from = first.clamp(0, edge) as usize;
                let mut weights = vec![0.0; last.clamp(0, edge) as usize - from + 1];
                for j in first..=last {
                    let x = (j as f64 - center).abs() / wide;
                    // Past the edge, the edge again.
                    weights[j.clamp(0, edge) as usize - from] += weight(x.min(reach));
                }
                let all: f64 = weights.iter().sum();
                weights.iter_mut().for_each(|w| *w /= all);
                (from, weights)
            };
            (0..new).map(place).collect()
        };
        // Colors count by how solid they are, so that the colors stored in
        // clear pixels don't show at the edges.
        let old: Vec<[f64; 4]> = self
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|px| {
                let a = f64::from(px[3]);
                let c = |i: usize| f64::from(px[i]) * a / 255.0;
                [c(0), c(1), c(2), a]
            })
            .collect();
        let sum = |weights: &[f64], at: &dyn Fn(usize) -> [f64; 4]| {
            let mut total = [0.0; 4];
            for (i, w) in weights.iter().enumerate() {
                let px = at(i);
                (0..4).for_each(|c| total[c] += px[c] * w);
            }
            total
        };
        // Across first, then down.
        let across = places(self.width, width);
        let mut rows = Vec::with_capacity(width * self.height);
        for y in 0..self.height {
            for (from, weights) in &across {
                rows.push(sum(weights, &|i| old[y * self.width + from + i]));
            }
        }
        for (y, (from, weights)) in places(self.height, height).iter().enumerate() {
            for x in 0..width {
                let px = sum(weights, &|i| rows[(from + i) * width + x]);
                let a = px[3].round().clamp(0.0, 255.0);
                if a > 0.0 {
                    let c = |i: usize| (px[i] * 255.0 / px[3]).round().clamp(0.0, 255.0) as u8;
                    out.set(x, y, [c(0), c(1), c(2), a as u8]);
                }
            }
        }
        out
    }

    /// Mirrored side to side, or top to bottom (IMG-10).
    pub fn flipped(&self, side_to_side: bool) -> Pixels {
        let mut out = Pixels::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let from = if side_to_side {
                    (self.width - 1 - x, y)
                } else {
                    (x, self.height - 1 - y)
                };
                out.set(x, y, self.get(from.0, from.1));
            }
        }
        out
    }

    /// The width and height that hold these pixels turned by an angle.
    pub fn turned_size(&self, degrees: f64) -> (usize, usize) {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let (w, h) = (self.width as f64, self.height as f64);
        let side = |n: f64| n.round().max(1.0) as usize;
        (
            side((w * cos).abs() + (h * sin).abs()),
            side((w * sin).abs() + (h * cos).abs()),
        )
    }

    /// Turned counterclockwise about the center, in a picture of this size
    /// (IMG-11). Each new pixel takes the old one it lands on, so right
    /// angles lose nothing; what comes from outside the picture is clear.
    pub fn turned(&self, degrees: f64, (width, height): (usize, usize)) -> Pixels {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let half = |n: usize| n as f64 / 2.0;
        let mut out = Pixels::new(width, height);
        for y in 0..height {
            for x in 0..width {
                // From the center of the new pixel, turned back.
                let dx = x as f64 + 0.5 - half(width);
                let dy = y as f64 + 0.5 - half(height);
                let sx = (dx * cos - dy * sin + half(self.width)).floor();
                let sy = (dx * sin + dy * cos + half(self.height)).floor();
                if sx >= 0.0 && sy >= 0.0 && sx < self.width as f64 && sy < self.height as f64 {
                    out.set(x, y, self.get(sx as usize, sy as usize));
                }
            }
        }
        out
    }
}

/// Reads and writes picture files. `xt-image` gives one; an engine without
/// one shows its images but can't paint in them or read their pixels.
pub trait ImageCodec {
    /// The pixels of a picture file (PNG, and later GIF, JPEG, WebP).
    fn decode(&self, bytes: &[u8]) -> Result<Pixels, String>;
    /// Pixels as a PNG file, the form painted pictures are kept in, as
    /// OpenXTalk keeps them (its paintCompression is png).
    fn encode_png(&self, pixels: &Pixels) -> Vec<u8>;

    /// What the picture draws only roughly or leaves out, for the host to
    /// be told (IMG-22: a QuickDraw picture's text, for one). Empty for the
    /// formats drawn whole.
    fn notes(&self, _bytes: &[u8]) -> Vec<String> {
        Vec::new()
    }

    /// The picture's table of colors (IMG-14), if it has at most 256.
    fn colors(&self, _bytes: &[u8]) -> Option<Vec<[u8; 3]>> {
        None
    }

    /// The picture file with these colors in its table, each in its place;
    /// `None` leaves one as it is.
    fn with_colors(&self, _bytes: &[u8], _colors: &[Option<[u8; 3]>]) -> Option<Vec<u8>> {
        None
    }

    /// A moving picture's frames (IMG-15): how long each shows, in
    /// hundredths of a second, and whether the file plays forever.
    fn frames(&self, _bytes: &[u8]) -> Option<(Vec<u16>, bool)> {
        None
    }

    /// The whole picture at a frame, counted from 0.
    fn frame(&self, bytes: &[u8], _number: usize) -> Result<Pixels, String> {
        self.decode(bytes)
    }

    /// The moving picture with its frames in this order, played again
    /// `repeats` times after the first, or forever, each frame shown this
    /// many hundredths of a second.
    fn replay(
        &self,
        _bytes: &[u8],
        _order: &[usize],
        _repeats: Option<u16>,
        _delays: &[u16],
    ) -> Option<Vec<u8>> {
        None
    }

    /// One frame of a moving picture, counted from 0, as a file of its own
    /// (IMG-20).
    fn frame_file(&self, _bytes: &[u8], _number: usize) -> Result<Vec<u8>, String> {
        Err("This program can't take a frame out of a moving picture".to_string())
    }

    /// The moving picture with one frame, counted from 0, changed to these
    /// pixels (IMG-20).
    fn with_frame(&self, _bytes: &[u8], _number: usize, _p: &Pixels) -> Result<Vec<u8>, String> {
        Err("This program can't change a frame of a moving picture".to_string())
    }
}

/// How an image plays its moving picture (IMG-15).
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct Playing {
    /// How long each frame shows, in hundredths of a second.
    pub delays: Vec<u16>,
    /// The frame it starts at, or stands still at, from 0.
    pub from: usize,
    /// How often it plays again; 0 stands still, and less goes on forever.
    pub repeat: i64,
    /// Back again after each time forward.
    pub palindrome: bool,
}

impl Playing {
    /// The frames of one time through, in order.
    pub fn order(&self) -> Vec<usize> {
        let count = self.delays.len();
        let mut order: Vec<usize> = (0..count).collect();
        if self.palindrome && count > 2 {
            order.extend((1..count - 1).rev());
        }
        order.rotate_left(self.from.min(count.saturating_sub(1)));
        order
    }

    /// The frame showing this many milliseconds after it started.
    pub fn at(&self, elapsed: u64) -> usize {
        let order = self.order();
        let Some(&last) = order.last() else {
            return 0;
        };
        if self.repeat == 0 {
            return self.from;
        }
        // Browsers show a frame of a hundredth or less for a tenth.
        let lasts = |i: usize| match self.delays[i] {
            0 | 1 => 100,
            n => u64::from(n) * 10,
        };
        let once: u64 = order.iter().map(|&i| lasts(i)).sum();
        if self.repeat > 0 && elapsed / once > self.repeat as u64 {
            return last;
        }
        let mut left = elapsed % once;
        for i in order {
            if left < lasts(i) {
                return i;
            }
            left -= lasts(i);
        }
        last
    }
}

/// The paint tools built so far (PNT-8).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tool {
    Pencil,
    Brush,
    Eraser,
    Spray,
    Bucket,
    Curve,
    Polygon,
    /// Chooses pixels rather than painting (PNT-21).
    Select,
    /// The same, in a shape drawn around them (PNT-22).
    Lasso,
    Line,
    Rectangle,
    RoundRect,
    Oval,
    RegularPolygon,
}

impl Tool {
    /// The tool `the tool` names, as `choose` leaves it.
    pub fn named(tool: &str) -> Option<Tool> {
        Some(match tool {
            "pencil tool" => Tool::Pencil,
            "brush tool" => Tool::Brush,
            "eraser tool" => Tool::Eraser,
            "spray tool" => Tool::Spray,
            "bucket tool" => Tool::Bucket,
            "curve tool" => Tool::Curve,
            "polygon tool" => Tool::Polygon,
            "select tool" => Tool::Select,
            "lasso tool" => Tool::Lasso,
            "line tool" => Tool::Line,
            "rectangle tool" => Tool::Rectangle,
            "rounded rectangle tool" => Tool::RoundRect,
            "oval tool" => Tool::Oval,
            "regular polygon tool" => Tool::RegularPolygon,
            _ => return None,
        })
    }

    /// Does it choose pixels rather than paint (PNT-21, PNT-22)?
    pub fn chooses(self) -> bool {
        matches!(self, Tool::Select | Tool::Lasso)
    }

    /// The pencil, brush, eraser, and spray paint where the mouse goes,
    /// and their strokes are mirrored (PNT-6); the others draw a shape
    /// from where the drag starts, and Draw Multiple repeats it (PNT-5).
    fn is_freehand(self) -> bool {
        matches!(
            self,
            Tool::Pencil | Tool::Brush | Tool::Eraser | Tool::Spray
        )
    }
}

/// What a stroke is painted with: the paint settings (PNT-4) and the
/// image's own (PNT-5 to PNT-7).
#[derive(Debug, Clone)]
pub struct Settings {
    /// Lines, outlines, and the pencil.
    pub pen: [u8; 4],
    /// The brush, the spray, and the inside of filled shapes.
    pub brush_color: [u8; 4],
    pub line_size: i64,
    pub brush: i64,
    pub eraser: i64,
    pub spray: i64,
    /// The pixels the brush, the eraser, and the spray cover around the
    /// mouse, from a picture (PNT-23); `None` uses the number above.
    pub shapes: [Option<Vec<(i64, i64)>>; 3],
    /// A tonal brush, eraser, or spray (PNT-29): each pixel it covers and
    /// how much, from a tonal brush (210001 and up) or an image's alpha or
    /// grays. It takes the place of the shape above.
    pub tones: [Option<Vec<(i64, i64, f32)>>; 3],
    /// The picture the brush, the spray, the bucket, and the inside of
    /// filled shapes paint with, tiled from the picture's top left
    /// (PNT-30); `None` paints the `brush_color`.
    pub brush_pattern: Option<Pixels>,
    /// The same for the pencil, lines, and outlines, in place of the `pen`.
    pub pen_pattern: Option<Pixels>,
    /// With Shift down, the number of angles a line may take (PNT-31,
    /// `the slices`); `None` lets it go anywhere.
    pub slices: Option<u32>,
    pub filled: bool,
    pub poly_sides: usize,
    pub round_radius: f64,
    pub centered: bool,
    pub multiple: bool,
    pub multi_space: f64,
    pub mirrors: usize,
    /// How hard a round brush's or eraser's edge is (PNT-25), 0.0 to 1.0:
    /// 1.0 is the hard, whole-pixel edge; less fades it.
    pub hardness: f64,
    /// The distance between dabs along a stroke, as a percent of the
    /// brush's width (PNT-26): 25 is the usual, 100 has dabs just touching,
    /// 200 leaves gaps.
    pub spacing: f64,
    /// How opaque a whole stroke is (PNT-27), 0.0 to 1.0.
    pub opacity: f64,
}

/// Paint a stroke: the mouse's path, in the picture's own pixels, from
/// where it was pressed to where it was let go. `random` gives the spray's
/// dots.
/// What paint is laid with (PNT-30): a color, or a picture tiled from the
/// image's top left, whose clear pixels leave what is under them.
#[derive(Clone, Copy)]
struct Ink<'a> {
    color: [u8; 4],
    tile: Option<&'a Pixels>,
}

impl Ink<'_> {
    /// The paint at a pixel, or `None` where a pattern is clear.
    fn at(&self, x: i64, y: i64) -> Option<[u8; 4]> {
        let Some(t) = self.tile.filter(|t| t.width > 0 && t.height > 0) else {
            return Some(self.color);
        };
        let c = t.get(
            x.rem_euclid(t.width as i64) as usize,
            y.rem_euclid(t.height as i64) as usize,
        );
        (c[3] > 0).then_some(c)
    }

    /// Lays the paint on one pixel: a pattern's part-clear pixels are
    /// blended over what is there.
    fn put(&self, p: &mut Pixels, x: i64, y: i64) {
        if x < 0 || y < 0 || x as usize >= p.width || y as usize >= p.height {
            return;
        }
        match self.at(x, y) {
            Some(c) if c[3] == 255 => p.put(x, y, c),
            Some(c) => {
                let now = p.get(x as usize, y as usize);
                p.put(
                    x,
                    y,
                    blend_over(now, [c[0], c[1], c[2], 255], c[3] as f64 / 255.0),
                );
            }
            None => {}
        }
    }
}

impl Settings {
    fn brush_ink(&self) -> Ink<'_> {
        Ink {
            color: self.brush_color,
            tile: self.brush_pattern.as_ref(),
        }
    }

    fn pen_ink(&self) -> Ink<'_> {
        Ink {
            color: self.pen,
            tile: self.pen_pattern.as_ref(),
        }
    }
}

pub fn paint(
    p: &mut Pixels,
    tool: Tool,
    path: &[(f64, f64)],
    s: &Settings,
    random: &mut dyn FnMut() -> u64,
) {
    let Some(&first) = path.first() else {
        return;
    };
    // The engine keeps what it chooses (PNT-21).
    if tool.chooses() {
        return;
    }
    // Where it was pressed: moving the mouse on fills nothing more.
    if tool == Tool::Bucket {
        return fill(p, first, s.brush_ink());
    }
    if matches!(tool, Tool::Curve | Tool::Polygon) {
        return curve(p, path, s);
    }
    if tool.is_freehand() {
        let mirrors = mirrors(s.mirrors, (p.width as f64 / 2.0, p.height as f64 / 2.0));
        for m in &mirrors {
            // Each pixel is reflected about its center, so pixel 1 of 8
            // lands on pixel 6.
            let path: Vec<(f64, f64)> = path
                .iter()
                .map(|&(x, y)| {
                    let (x, y) = m.apply((x.floor() + 0.5, y.floor() + 0.5));
                    (x - 0.5, y - 0.5)
                })
                .collect();
            freehand(p, tool, &path, s, random);
        }
        return;
    }
    for end in shape_ends(first, path, s) {
        shape(p, tool, first, end, s);
    }
}

/// The paint bucket (PNT-18): the pixel pressed, and all that touch it
/// side by side in the same color, get `color`. Clear pixels are all one
/// color, whatever is stored in them.
fn fill(p: &mut Pixels, at: (f64, f64), ink: Ink) {
    let (x, y) = (at.0.floor(), at.1.floor());
    if x < 0.0 || y < 0.0 || x >= p.width as f64 || y >= p.height as f64 {
        return;
    }
    let seen = |px: [u8; 4]| if px[3] == 0 { [0; 4] } else { px };
    let (x, y) = (x as usize, y as usize);
    let old = seen(p.get(x, y));
    if ink.tile.is_none() && old == ink.color {
        return;
    }
    // The pixels that touch, found first, then painted, so a pattern that
    // has the old color in it doesn't spread.
    let mut region = vec![false; p.width * p.height];
    region[y * p.width + x] = true;
    let mut to_do = vec![(x, y)];
    while let Some((x, y)) = to_do.pop() {
        // One less than 0 wraps to a number past the edge.
        let beside = [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ];
        for (x, y) in beside {
            if x < p.width && y < p.height && !region[y * p.width + x] && seen(p.get(x, y)) == old {
                region[y * p.width + x] = true;
                to_do.push((x, y));
            }
        }
    }
    for (i, _) in region.iter().enumerate().filter(|(_, r)| **r) {
        ink.put(p, (i % p.width) as i64, (i / p.width) as i64);
    }
}

/// The curve tool (PNT-19): a line `lineSize` thick wherever the mouse
/// goes. When `filled`, its ends are joined and its inside is painted.
/// The polygon tool (PNT-20) is the same from corner to corner.
fn curve(p: &mut Pixels, path: &[(f64, f64)], s: &Settings) {
    if s.filled {
        fill_polygon_with(p, path, s.brush_ink());
    }
    if s.line_size > 0 {
        line(p, path[0], path[0], s.line_size, s.pen_ink());
        for pair in path.windows(2) {
            line(p, pair[0], pair[1], s.line_size, s.pen_ink());
        }
    }
}

/// Where each copy of a shape ends (PNT-5). Without Draw Multiple, one
/// shape, to where the mouse was let go. With it, a shape is left each
/// time the mouse has moved `multiSpace` pixels or more since the last one,
/// as HyperCard's Draw Multiple left copies as the mouse moved, and the
/// last where it was let go.
fn shape_ends(first: (f64, f64), path: &[(f64, f64)], s: &Settings) -> Vec<(f64, f64)> {
    let last = *path.last().unwrap_or(&first);
    if !s.multiple {
        return vec![last];
    }
    let space = s.multi_space.max(1.0);
    let mut ends = Vec::new();
    let mut from = first;
    for &q in &path[1..] {
        if (q.0 - from.0).hypot(q.1 - from.1) >= space {
            ends.push(q);
            from = q;
        }
    }
    if ends.last() != Some(&last) && last != first {
        ends.push(last);
    }
    if ends.is_empty() {
        ends.push(last);
    }
    ends
}

/// One shape from `a`, where the mouse was pressed, to `b` (PNT-7): from
/// its corner, or, with Draw Centered, from its center, as HyperCard drew
/// them. A regular polygon is always drawn from its center, turned to
/// point at the mouse.
fn shape(p: &mut Pixels, tool: Tool, a: (f64, f64), b: (f64, f64), s: &Settings) {
    let from = if s.centered {
        (2.0 * a.0 - b.0, 2.0 * a.1 - b.1)
    } else {
        a
    };
    match tool {
        Tool::Line => {
            let b = match s.slices {
                Some(n) => snapped(from, b, n),
                None => b,
            };
            line(p, from, b, s.line_size.max(1), s.pen_ink())
        }
        Tool::RegularPolygon => {
            let radius = (b.0 - a.0).hypot(b.1 - a.1);
            let turn = (b.1 - a.1).atan2(b.0 - a.0);
            let n = s.poly_sides.max(3);
            let corners: Vec<(f64, f64)> = (0..n)
                .map(|i| {
                    let t = turn + std::f64::consts::TAU * i as f64 / n as f64;
                    (a.0 + radius * t.cos(), a.1 + radius * t.sin())
                })
                .collect();
            if s.filled {
                fill_polygon_with(p, &corners, s.brush_ink());
            }
            if s.line_size > 0 {
                for i in 0..n {
                    line(
                        p,
                        corners[i],
                        corners[(i + 1) % n],
                        s.line_size,
                        s.pen_ink(),
                    );
                }
            }
        }
        _ => {
            // The pixels the drag covers, both ends included.
            let left = from.0.min(b.0).floor();
            let top = from.1.min(b.1).floor();
            let right = from.0.max(b.0).floor() + 1.0;
            let bottom = from.1.max(b.1).floor() + 1.0;
            let box_ = [left, top, right, bottom];
            let inside = |x: f64, y: f64, inset: f64| match tool {
                Tool::Oval => in_oval(box_, x, y, inset),
                Tool::RoundRect => in_round_rect(box_, s.round_radius, x, y, inset),
                _ => in_rect(box_, x, y, inset),
            };
            let line_size = s.line_size.max(0) as f64;
            for y in top as i64..bottom as i64 {
                for x in left as i64..right as i64 {
                    let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
                    if !inside(cx, cy, 0.0) {
                        continue;
                    }
                    if !inside(cx, cy, line_size) {
                        s.pen_ink().put(p, x, y);
                    } else if s.filled {
                        s.brush_ink().put(p, x, y);
                    }
                }
            }
        }
    }
}

fn in_rect([l, t, r, b]: [f64; 4], x: f64, y: f64, inset: f64) -> bool {
    x >= l + inset && x < r - inset && y >= t + inset && y < b - inset
}

fn in_oval([l, t, r, b]: [f64; 4], x: f64, y: f64, inset: f64) -> bool {
    let (rx, ry) = ((r - l) / 2.0 - inset, (b - t) / 2.0 - inset);
    if rx <= 0.0 || ry <= 0.0 {
        return false;
    }
    let (dx, dy) = ((x - (l + r) / 2.0) / rx, (y - (t + b) / 2.0) / ry);
    dx * dx + dy * dy <= 1.0
}

fn in_round_rect([l, t, r, b]: [f64; 4], radius: f64, x: f64, y: f64, inset: f64) -> bool {
    let (l, t, r, b) = (l + inset, t + inset, r - inset, b - inset);
    if r <= l || b <= t {
        return false;
    }
    let radius = (radius - inset).clamp(0.0, ((r - l) / 2.0).min((b - t) / 2.0));
    // The nearest point of the rect inside the corners' circles.
    let nx = x.clamp(l + radius, r - radius);
    let ny = y.clamp(t + radius, b - radius);
    x >= l && x < r && y >= t && y < b && (x - nx).hypot(y - ny) <= radius
}

/// Fill a polygon: each pixel whose center is inside (even-odd).
pub(crate) fn fill_polygon(p: &mut Pixels, corners: &[(f64, f64)], rgba: [u8; 4]) {
    fill_polygon_with(
        p,
        corners,
        Ink {
            color: rgba,
            tile: None,
        },
    );
}

/// The same, with a color or a pattern (PNT-30).
fn fill_polygon_with(p: &mut Pixels, corners: &[(f64, f64)], ink: Ink) {
    // Only rows and columns of the picture, however far the shape goes.
    let (top, bottom) = corners
        .iter()
        .fold((f64::MAX, f64::MIN), |(t, b), c| (t.min(c.1), b.max(c.1)));
    let rows = (top.floor().max(0.0) as usize)..(bottom.ceil().max(0.0) as usize).min(p.height);
    // Where the sides cross each row: a pixel is inside between the first
    // crossing and the second, the third and the fourth, and so on. Row by
    // row, so that a curve of many points is as quick as a triangle.
    let mut crossings: Vec<f64> = Vec::new();
    for y in rows {
        let cy = y as f64 + 0.5;
        crossings.clear();
        let mut from = corners[corners.len() - 1];
        for &to in corners {
            if (to.1 > cy) != (from.1 > cy) {
                crossings.push((from.0 - to.0) * (cy - to.1) / (from.1 - to.1) + to.0);
            }
            from = to;
        }
        crossings.sort_by(f64::total_cmp);
        for pair in crossings.as_chunks::<2>().0 {
            // The pixels whose centers are from the one to before the other.
            let first = (pair[0] - 0.5).ceil().max(0.0) as usize;
            let end = ((pair[1] - 0.5).ceil().max(0.0) as usize).min(p.width);
            for x in first..end {
                ink.put(p, x as i64, y as i64);
            }
        }
    }
}

/// A brush's shape (PNT-12): libreXTalk's own set, for a program with no
/// picture pack, whose brushes come first (PNT-23). Numbered 1 to 35 as the
/// brush settings are. The defaults land on useful ones: the brush (8) is
/// round, 8 pixels across; the eraser (2) is a square, 16 pixels; the
/// spray (34) covers a circle 28 pixels across.
#[derive(Debug, Clone, Copy, PartialEq)]
enum BrushShape {
    Square(i64),
    Round(i64),
    /// A line from bottom left to top right, as a calligraphy pen.
    Slash(i64),
    Backslash(i64),
    Across(i64),
}

/// The diameter of a brush's pixels if they make a round dab, so
/// `brushHardness` can soften it (PNT-25): as wide as tall, with its
/// corners clear, and covering most of that square (a circle covers pi / 4
/// of it; one drawn in pixels, 0.82 to 0.96). A square covers all of it,
/// corners and all; a line or a cross far less. Below 7 pixels a dot is
/// too small to tell, and too small to soften.
fn round_diameter(offsets: &[(i64, i64)]) -> Option<i64> {
    let span = |f: fn(&(i64, i64)) -> i64| {
        let lo = offsets.iter().map(f).min()?;
        let hi = offsets.iter().map(f).max()?;
        Some(hi - lo + 1)
    };
    let (w, h) = (span(|o| o.0)?, span(|o| o.1)?);
    let share = offsets.len() as f64 / (w * h) as f64;
    let left = offsets.iter().map(|o| o.0).min()?;
    let top = offsets.iter().map(|o| o.1).min()?;
    let corner = |x: i64, y: i64| offsets.contains(&(x, y));
    let corners_clear = !corner(left, top) && !corner(left + w - 1, top + h - 1);
    ((w - h).abs() <= 1 && w >= 7 && corners_clear && (0.65..0.99).contains(&share))
        .then_some(w.max(h))
}

/// The pixels of libreXTalk's own brush `n` (1 to 36), for a program
/// with no picture pack, as offsets from the middle (PNT-12).
pub(crate) fn own_brush_offsets(n: i64) -> Vec<(i64, i64)> {
    brush_shape(n).offsets()
}

fn brush_shape(n: i64) -> BrushShape {
    use BrushShape::*;
    const SIZES: [i64; 6] = [4, 8, 12, 16, 24, 32];
    let n = n.clamp(1, 35) as usize;
    match n {
        1..=4 => Square([8, 16, 24, 32][n - 1]),
        5..=12 => Round([2, 4, 6, 8, 12, 16, 24, 32][n - 5]),
        13..=16 => Square([1, 2, 4, 6][n - 13]),
        17..=22 => Slash(SIZES[n - 17]),
        23..=28 => Backslash(SIZES[n - 23]),
        29..=32 => Across([4, 8, 16, 32][n - 29]),
        _ => Round([20, 28, 40][n - 33]),
    }
}

impl BrushShape {
    /// The pixels it covers around a point, as offsets.
    fn offsets(self) -> Vec<(i64, i64)> {
        let span = |size: i64| -(size - 1) / 2..=size / 2;
        match self {
            BrushShape::Square(s) => span(s).flat_map(|y| span(s).map(move |x| (x, y))).collect(),
            BrushShape::Round(d) => {
                let r = d as f64 / 2.0;
                let c = if d % 2 == 0 { 0.0 } else { 0.5 };
                span(d)
                    .flat_map(|y| span(d).map(move |x| (x, y)))
                    .filter(|&(x, y)| {
                        let (dx, dy) = (x as f64 + 0.5 - c, y as f64 + 0.5 - c);
                        dx * dx + dy * dy <= r * r
                    })
                    .collect()
            }
            BrushShape::Slash(n) => span(n).map(|i| (i, -i)).collect(),
            BrushShape::Backslash(n) => span(n).map(|i| (i, i)).collect(),
            BrushShape::Across(n) => span(n).map(|i| (i, 0)).collect(),
        }
    }

    fn size(self) -> i64 {
        match self {
            BrushShape::Square(n)
            | BrushShape::Round(n)
            | BrushShape::Slash(n)
            | BrushShape::Backslash(n)
            | BrushShape::Across(n) => n,
        }
    }
}

/// The pencil, brush, eraser, or spray along one path.
fn freehand(
    p: &mut Pixels,
    tool: Tool,
    path: &[(f64, f64)],
    s: &Settings,
    random: &mut dyn FnMut() -> u64,
) {
    // PNT-27: the stroke is gathered into a mask of how much of each pixel
    // it covers, then laid over the picture once, at `opacity`: a stroke
    // never darkens where its own dabs overlap.
    let mut mask = Mask::new(p.width, p.height);
    let ink = match tool {
        Tool::Pencil => Some(s.pen_ink()),
        Tool::Eraser => None,
        _ => Some(s.brush_ink()),
    };
    let tones = match tool {
        Tool::Brush => s.tones[0].as_ref(),
        Tool::Eraser => s.tones[1].as_ref(),
        Tool::Spray => s.tones[2].as_ref(),
        _ => None,
    };
    if let Some(tones) = tones {
        // PNT-29: a tonal brush is stamped every `brushSpacing` percent of
        // its width, at least a pixel, so its texture shows; a spray's is
        // turned at each place, as its dots are.
        let width = tones
            .iter()
            .map(|t| t.0)
            .max()
            .zip(tones.iter().map(|t| t.0).min());
        let width = width.map_or(1, |(hi, lo)| hi - lo + 1);
        let step = (width as f64 * s.spacing / 100.0).max(1.0);
        let spray = tool == Tool::Spray;
        let mut stamp = |(x, y): (f64, f64)| {
            let (x, y) = (x.floor() as i64, y.floor() as i64);
            let turn = if spray { random() % 4 } else { 0 };
            for &(dx, dy, c) in tones {
                let (dx, dy) = match turn {
                    0 => (dx, dy),
                    1 => (-dy, dx),
                    2 => (-dx, -dy),
                    _ => (dy, -dx),
                };
                mask.cover(x + dx, y + dy, c as f64);
            }
        };
        if spray {
            path.iter().for_each(|&q| stamp(q));
        } else {
            along(path, step, stamp);
        }
        mask.lay_over(p, ink, s.opacity);
        return;
    }
    match tool {
        // A picture of dots (PNT-23), turned one way or another each time, so
        // it leaves no stripes.
        Tool::Spray if s.shapes[2].is_some() => {
            for &(x, y) in path {
                let (x, y) = (x.floor() as i64, y.floor() as i64);
                let turn = random() % 4;
                for &(dx, dy) in s.shapes[2].iter().flatten() {
                    let (dx, dy) = match turn {
                        0 => (dx, dy),
                        1 => (-dy, dx),
                        2 => (-dx, -dy),
                        _ => (dy, -dx),
                    };
                    mask.cover(x + dx, y + dy, 1.0);
                }
            }
        }
        Tool::Spray => {
            // Dots scattered over the spray's area at each place the mouse
            // was, a few at a time, as a spray can's.
            let size = brush_shape(s.spray).size().max(2);
            let r = size as f64 / 2.0;
            for &(x, y) in path {
                for _ in 0..size.max(8) / 4 {
                    let (dx, dy) = loop {
                        let dx = (random() % size as u64) as f64 - r + 0.5;
                        let dy = (random() % size as u64) as f64 - r + 0.5;
                        if dx * dx + dy * dy <= r * r {
                            break (dx, dy);
                        }
                    };
                    mask.cover((x + dx).floor() as i64, (y + dy).floor() as i64, 1.0);
                }
            }
        }
        _ => {
            let (shape, picture) = match tool {
                Tool::Pencil => (BrushShape::Square(1), &None),
                Tool::Brush => (brush_shape(s.brush), &s.shapes[0]),
                _ => (brush_shape(s.eraser), &s.shapes[1]),
            };
            // A round brush or eraser with a soft edge (PNT-25), stamped
            // along the stroke. Its roundness is the picture's, when the
            // brushes come from a picture pack, which numbers them its own way.
            let round = match (shape, picture) {
                (_, Some(offsets)) => round_diameter(offsets),
                (BrushShape::Round(d), None) => Some(d),
                _ => None,
            };
            if let (Some(d), true) = (round, s.hardness < 1.0) {
                soft_stroke(&mut mask, path, d, s.hardness.max(0.0), s.spacing);
            } else {
                let offsets = picture.clone().unwrap_or_else(|| shape.offsets());
                let width = offsets
                    .iter()
                    .map(|o| o.0)
                    .max()
                    .zip(offsets.iter().map(|o| o.0).min())
                    .map_or(1, |(hi, lo)| hi - lo + 1);
                hard_stroke(&mut mask, path, &offsets, width, s.spacing);
            }
        }
    }
    mask.lay_over(p, ink, s.opacity);
}

/// How much of each pixel a stroke covers, 0.0 to 1.0 (PNT-27). A pixel
/// two dabs cover keeps the larger, so overlaps add nothing.
struct Mask {
    width: usize,
    height: usize,
    cover: Vec<f32>,
}

impl Mask {
    fn new(width: usize, height: usize) -> Mask {
        Mask {
            width,
            height,
            cover: vec![0.0; width * height],
        }
    }

    fn cover(&mut self, x: i64, y: i64, c: f64) {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return;
        }
        let i = y as usize * self.width + x as usize;
        self.cover[i] = self.cover[i].max(c as f32);
    }

    /// The stroke laid over the picture once: painted in `color` at
    /// `opacity` of its coverage, or taken away when `color` is `None`. A
    /// whole pixel at full opacity becomes the color exactly, as before.
    fn lay_over(&self, p: &mut Pixels, ink: Option<Ink>, opacity: f64) {
        let opacity = opacity.clamp(0.0, 1.0);
        for (i, &c) in self.cover.iter().enumerate() {
            if c <= 0.0 {
                continue;
            }
            let (x, y) = (i % self.width, i / self.width);
            let mut a = c as f64 * opacity;
            let now = p.get(x, y);
            let next = match ink {
                Some(ink) => {
                    // A pattern's clear pixels leave the picture alone, and
                    // its part-clear ones paint that much (PNT-30).
                    let Some(rgba) = ink.at(x as i64, y as i64) else {
                        continue;
                    };
                    a *= rgba[3] as f64 / 255.0;
                    let rgba = [rgba[0], rgba[1], rgba[2], 255];
                    if a >= 1.0 {
                        rgba
                    } else {
                        blend_over(now, rgba, a)
                    }
                }
                None if a >= 1.0 => [0, 0, 0, 0],
                None => erase_by(now, a),
            };
            p.set(x, y, next);
        }
    }
}

/// A hard brush's pixels along a path (PNT-26). At the usual spacing (25)
/// or less it is stamped at every pixel, as HyperCard's brushes are, so it
/// looks as it always has; past that, every `spacing` percent of its width.
fn hard_stroke(
    mask: &mut Mask,
    path: &[(f64, f64)],
    offsets: &[(i64, i64)],
    width: i64,
    spacing: f64,
) {
    let mut stamp = |x: i64, y: i64| {
        for &(dx, dy) in offsets {
            mask.cover(x + dx, y + dy, 1.0);
        }
    };
    if spacing <= 25.0 {
        let first = path[0];
        stamp(first.0.floor() as i64, first.1.floor() as i64);
        for pair in path.windows(2) {
            for (x, y) in bresenham(pair[0], pair[1]) {
                stamp(x, y);
            }
        }
        return;
    }
    let step = (width as f64 * spacing / 100.0).max(1.0);
    along(path, step, |(x, y)| {
        stamp(x.floor() as i64, y.floor() as i64)
    });
}

/// Places every `step` pixels along a path, its start included.
fn along(path: &[(f64, f64)], step: f64, mut at: impl FnMut((f64, f64))) {
    let mut last = path[0];
    at(last);
    let mut owed = step;
    for &to in &path[1..] {
        let len = ((to.0 - last.0).powi(2) + (to.1 - last.1).powi(2)).sqrt();
        let mut walked = 0.0;
        while len - walked >= owed {
            walked += owed;
            let t = walked / len;
            at((last.0 + (to.0 - last.0) * t, last.1 + (to.1 - last.1) * t));
            owed = step;
        }
        owed -= len - walked;
        last = to;
    }
}

/// How much of a soft dab covers a pixel `dist` from its center (PNT-25):
/// all of it inside `hardness` of the radius, none past the radius, and a
/// straight fade between.
fn soft_coverage(dist: f64, radius: f64, hardness: f64) -> f64 {
    let core = radius * hardness;
    if dist <= core {
        1.0
    } else if dist >= radius {
        0.0
    } else {
        (radius - dist) / (radius - core)
    }
}

/// `src` laid over `dst` with `alpha` of its strength, both unpremultiplied.
fn blend_over(dst: [u8; 4], src: [u8; 4], alpha: f64) -> [u8; 4] {
    let a = alpha * src[3] as f64 / 255.0;
    let da = dst[3] as f64 / 255.0;
    let out = a + da * (1.0 - a);
    if out <= 0.0 {
        return [0, 0, 0, 0];
    }
    let ch = |i: usize| {
        let v = (src[i] as f64 * a + dst[i] as f64 * da * (1.0 - a)) / out;
        v.round().clamp(0.0, 255.0) as u8
    };
    [
        ch(0),
        ch(1),
        ch(2),
        (out * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

/// `dst` with `alpha` of its own opacity taken away, as a soft eraser does.
fn erase_by(dst: [u8; 4], alpha: f64) -> [u8; 4] {
    let a = (dst[3] as f64 * (1.0 - alpha)).round().clamp(0.0, 255.0) as u8;
    if a == 0 {
        [0, 0, 0, 0]
    } else {
        [dst[0], dst[1], dst[2], a]
    }
}

/// One round dab, `diameter` across, centered at `(cx, cy)`, in the mask.
fn soft_dab(mask: &mut Mask, (cx, cy): (f64, f64), diameter: i64, hardness: f64) {
    let r = diameter as f64 / 2.0;
    for y in (cy - r).floor() as i64..=(cy + r).ceil() as i64 {
        for x in (cx - r).floor() as i64..=(cx + r).ceil() as i64 {
            let dist = ((x as f64 + 0.5 - cx).powi(2) + (y as f64 + 0.5 - cy).powi(2)).sqrt();
            let c = soft_coverage(dist, r, hardness);
            if c > 0.0 {
                mask.cover(x, y, c);
            }
        }
    }
}

/// A soft round brush along a path (PNT-25, PNT-26): a dab at the start,
/// then one every `spacing` percent of its width (at least a pixel).
fn soft_stroke(mask: &mut Mask, path: &[(f64, f64)], diameter: i64, hardness: f64, spacing: f64) {
    let step = (diameter as f64 * spacing / 100.0).max(1.0);
    // Dabs sit on pixel centers, where the hard brush's pixels are.
    let at = |(x, y): (f64, f64)| (x.floor() + 0.5, y.floor() + 0.5);
    let centers: Vec<(f64, f64)> = path.iter().map(|&q| at(q)).collect();
    along(&centers, step, |c| soft_dab(mask, c, diameter, hardness));
}

/// A line `size` pixels thick, a square pen's, as HyperCard's lines are;
/// `None` erases.
fn line(p: &mut Pixels, a: (f64, f64), b: (f64, f64), size: i64, ink: Ink) {
    let offsets = BrushShape::Square(size.max(1)).offsets();
    for (x, y) in bresenham(a, b) {
        for &(dx, dy) in &offsets {
            ink.put(p, x + dx, y + dy);
        }
    }
}

/// The end of a line turned to the nearest of `slices` angles about its
/// start (PNT-31): with 16, every 22.5 degrees, as `the slices` says. Its
/// length stays.
fn snapped(a: (f64, f64), b: (f64, f64), slices: u32) -> (f64, f64) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy);
    if len == 0.0 || slices < 2 {
        return b;
    }
    let step = std::f64::consts::TAU / slices as f64;
    let angle = (dy.atan2(dx) / step).round() * step;
    (
        a.0 + (len * angle.cos()).round(),
        a.1 + (len * angle.sin()).round(),
    )
}

/// The pixels from `a` to `b`, both ends included (Bresenham's line).
fn bresenham(a: (f64, f64), b: (f64, f64)) -> Vec<(i64, i64)> {
    let (mut x, mut y) = (a.0.floor() as i64, a.1.floor() as i64);
    let (x1, y1) = (b.0.floor() as i64, b.1.floor() as i64);
    let (dx, dy) = ((x1 - x).abs(), -(y1 - y).abs());
    let (sx, sy) = (if x < x1 { 1 } else { -1 }, if y < y1 { 1 } else { -1 });
    let mut err = dx + dy;
    let mut out = Vec::new();
    loop {
        out.push((x, y));
        if x == x1 && y == y1 {
            return out;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

/// A turn or a reflection about a center point.
struct Mirror {
    center: (f64, f64),
    m: [f64; 4],
}

impl Mirror {
    fn apply(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let (dx, dy) = (x - self.center.0, y - self.center.1);
        let [a, b, c, d] = self.m;
        (
            self.center.0 + a * dx + b * dy,
            self.center.1 + c * dx + d * dy,
        )
    }
}

/// Every copy `brushMirrors` makes (PNT-6): with `n` mirrors, `n` lines
/// through the picture's center, the first straight down and the others
/// evenly turned from it, as a kaleidoscope's. A stroke is painted once
/// for each way the mirrors reflect it, 2n times in all: 1 mirrors left
/// and right; 2 also top and bottom; 4 the diagonals too, as MacPaint's
/// Brush Mirrors could; 8 makes 16 copies. 0 paints the stroke alone.
fn mirrors(n: usize, center: (f64, f64)) -> Vec<Mirror> {
    let mut out = vec![Mirror {
        center,
        m: [1.0, 0.0, 0.0, 1.0],
    }];
    if n == 0 {
        return out;
    }
    let pi = std::f64::consts::PI;
    for k in 0..n {
        // Turned by 2πk/n (the first, by nothing, is already there).
        if k > 0 {
            let t = 2.0 * pi * k as f64 / n as f64;
            let (sin, cos) = t.sin_cos();
            out.push(Mirror {
                center,
                m: [cos, -sin, sin, cos],
            });
        }
        // Reflected in the mirror at angle θ: (cos 2θ, sin 2θ; sin 2θ, -cos 2θ).
        let theta = pi / 2.0 + pi * k as f64 / n as f64;
        let (sin, cos) = (2.0 * theta).sin_cos();
        out.push(Mirror {
            center,
            m: [cos, sin, sin, -cos],
        });
    }
    // Round away floating-point dust, so a reflection lands on whole pixels.
    for m in &mut out {
        for v in &mut m.m {
            *v = (*v * 1e9).round() / 1e9;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        Settings {
            pen: [0, 0, 0, 255],
            brush_color: [255, 0, 0, 255],
            line_size: 1,
            brush: 13,
            eraser: 2,
            spray: 34,
            shapes: [None, None, None],
            tones: [None, None, None],
            brush_pattern: None,
            pen_pattern: None,
            slices: None,
            filled: false,
            poly_sides: 4,
            round_radius: 15.0,
            centered: false,
            multiple: false,
            multi_space: 1.0,
            mirrors: 0,
            hardness: 1.0,
            spacing: 25.0,
            opacity: 1.0,
        }
    }

    /// The picture as rows of `#` (painted) and `.` (clear).
    fn rows(p: &Pixels) -> Vec<String> {
        (0..p.height)
            .map(|y| {
                (0..p.width)
                    .map(|x| if p.get(x, y)[3] > 0 { '#' } else { '.' })
                    .collect()
            })
            .collect()
    }

    fn painted(w: usize, h: usize, tool: Tool, path: &[(f64, f64)], s: &Settings) -> Vec<String> {
        let mut p = Pixels::new(w, h);
        let mut n = 1u64;
        paint(&mut p, tool, path, s, &mut || {
            n = n.wrapping_mul(6364136223846793005).wrapping_add(1);
            n >> 33
        });
        rows(&p)
    }

    #[test]
    fn a_rectangle_is_drawn_from_its_corner_or_its_center() {
        // PNT-7: from (1,1) to (4,3); centered on (3,2), to (5,3).
        let s = settings();
        assert_eq!(
            painted(7, 5, Tool::Rectangle, &[(1.0, 1.0), (4.0, 3.0)], &s),
            [".......", ".####..", ".#..#..", ".####..", "......."]
        );
        let s = Settings {
            centered: true,
            ..settings()
        };
        assert_eq!(
            painted(7, 5, Tool::Rectangle, &[(3.0, 2.0), (5.0, 3.0)], &s),
            [".......", ".#####.", ".#...#.", ".#####.", "......."]
        );
    }

    #[test]
    fn draw_multiple_leaves_a_copy_as_the_mouse_moves() {
        // PNT-5: a line from (0,0), dragged to (6,0) then on to (6,4), with
        // multiSpace 3: copies end at (3,0), (6,0), (6,3), and (6,4).
        let path: Vec<(f64, f64)> = (0..=6)
            .map(|x| (x as f64, 0.0))
            .chain((1..=4).map(|y| (6.0, y as f64)))
            .collect();
        let s = Settings {
            multiple: true,
            multi_space: 3.0,
            ..settings()
        };
        assert_eq!(
            shape_ends((0.0, 0.0), &path, &s),
            [(3.0, 0.0), (6.0, 0.0), (6.0, 3.0), (6.0, 4.0)]
        );
        let s = Settings {
            multiple: false,
            ..s
        };
        assert_eq!(shape_ends((0.0, 0.0), &path, &s), [(6.0, 4.0)]);
        // Rectangles, one for each, all from the same corner.
        let s = Settings {
            multiple: true,
            multi_space: 3.0,
            ..settings()
        };
        let drawn = painted(8, 6, Tool::Rectangle, &path, &s);
        assert_eq!(drawn[0], "#######.");
        assert_eq!(drawn[4], "#######.");
        assert_eq!(drawn[2], "#.....#.", "the sides of the copies 3 and 4 high");
        assert_eq!(
            (drawn[3].as_str(), drawn[4].as_str()),
            ("#######.", "#######."),
            "their bottoms"
        );
    }

    #[test]
    fn a_picture_is_scaled_as_its_quality_asks() {
        // IMG-16: black and white, made twice as wide; then back.
        let mut p = Pixels::new(2, 1);
        p.set(0, 0, [0, 0, 0, 255]);
        p.set(1, 0, [255, 255, 255, 255]);
        let reds = |p: &Pixels| -> Vec<u8> { (0..p.width).map(|x| p.get(x, 0)[0]).collect() };
        assert_eq!(reds(&p.scaled(4, 1, "normal")), [0, 0, 255, 255]);
        assert_eq!(reds(&p.scaled(4, 1, "good")), [0, 64, 191, 255]);
        let best = reds(&p.scaled(4, 1, "best"));
        assert!(
            best[0] == 0 && best[1] < 64 && best[2] > 191 && best[3] == 255,
            "{best:?}"
        );
        for quality in ["good", "best"] {
            assert_eq!(p.scaled(2, 1, quality).rgba, p.rgba);
            // One color stays that color, larger or smaller.
            let mut one = Pixels::new(5, 4);
            (0..20).for_each(|i| one.set(i % 5, i / 5, [10, 20, 30, 255]));
            for (w, h) in [(1, 1), (3, 9), (17, 2)] {
                let made = one.scaled(w, h, quality);
                assert!((0..w * h).all(|i| made.get(i % w, i / w) == [10, 20, 30, 255]));
            }
            // The white stored in a clear pixel doesn't show beside black.
            p.set(1, 0, [255, 255, 255, 0]);
            let half = p.scaled(1, 1, quality);
            assert_eq!(half.get(0, 0), [0, 0, 0, 128]);
            p.set(1, 0, [255, 255, 255, 255]);
        }
    }

    #[test]
    fn a_curve_follows_the_mouse_and_fills_when_filled() {
        // PNT-19: down the left, along the bottom, and up the right; the
        // way back isn't drawn, but a filled one is closed there.
        let path = [(1.0, 0.0), (1.0, 4.0), (5.0, 4.0), (5.0, 0.0)];
        let open = painted(7, 6, Tool::Curve, &path, &settings());
        assert_eq!(
            open,
            [".#...#.", ".#...#.", ".#...#.", ".#...#.", ".#####.", "......."]
        );
        let s = Settings {
            filled: true,
            ..settings()
        };
        let mut p = Pixels::new(7, 6);
        paint(&mut p, Tool::Curve, &path, &s, &mut || 0);
        assert_eq!(p.get(3, 0), s.brush_color);
        assert_eq!(p.get(3, 3), s.brush_color);
        assert_eq!(p.get(1, 2), s.pen);
        assert_eq!(p.get(3, 5)[3], 0);
        // A press alone is a dot, and one that leaves the picture is cut off.
        let dot = painted(3, 2, Tool::Curve, &[(1.0, 1.0)], &settings());
        assert_eq!(dot, ["...", ".#."]);
        let far = [(-9.0, -9.0), (99.0, -9.0), (99.0, 99.0), (-9.0, 99.0)];
        paint(&mut p, Tool::Curve, &far, &s, &mut || 0);
        assert!((0..42).all(|i| p.get(i % 7, i / 7) == s.brush_color));
    }

    #[test]
    fn brush_mirrors_paint_the_stroke_again_reflected() {
        // PNT-6: a dot near the top left of an 8 by 8 picture.
        let s = Settings {
            mirrors: 1,
            ..settings()
        };
        assert_eq!(
            painted(8, 8, Tool::Pencil, &[(1.0, 2.0)], &s)[2],
            ".#....#.",
            "left and right"
        );
        let s = Settings {
            mirrors: 2,
            ..settings()
        };
        let drawn = painted(8, 8, Tool::Pencil, &[(1.0, 2.0)], &s);
        assert_eq!(
            (drawn[2].as_str(), drawn[5].as_str()),
            (".#....#.", ".#....#."),
            "and top and bottom"
        );
        let s = Settings {
            mirrors: 4,
            ..settings()
        };
        let drawn = painted(8, 8, Tool::Pencil, &[(1.0, 2.0)], &s);
        assert_eq!(
            drawn,
            [
                "........", "..#..#..", ".#....#.", "........", "........", ".#....#.", "..#..#..",
                "........"
            ],
            "and the diagonals: 8 dots"
        );
        assert_eq!(mirrors(8, (0.0, 0.0)).len(), 16);
        assert_eq!(mirrors(0, (0.0, 0.0)).len(), 1);
    }

    #[test]
    fn a_brush_is_round_by_its_pixels_whatever_its_number() {
        // PNT-25: a picture pack numbers its brushes its own way, so only a
        // round dab is softened; squares, slashes, and crosses stay hard.
        // Disks as a picture pack draws them (its brushes 5 to 8 are 28, 18,
        // 12, and 7 pixels across).
        for d in [7, 12, 18, 28] {
            let c = (d - 1) as f64 / 2.0;
            let disk: Vec<(i64, i64)> = (0..d)
                .flat_map(|y| (0..d).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    (x as f64 - c).powi(2) + (y as f64 - c).powi(2) <= (d as f64 / 2.0).powi(2)
                })
                .collect();
            assert_eq!(round_diameter(&disk), Some(d), "a disk {d} across");
        }
        for shape in [
            BrushShape::Square(8),
            BrushShape::Slash(16),
            BrushShape::Backslash(16),
            BrushShape::Across(16),
        ] {
            assert_eq!(round_diameter(&shape.offsets()), None, "{shape:?}");
        }
    }

    #[test]
    fn a_soft_brush_fades_its_edge_and_a_hard_one_does_not() {
        // Brush 11 is round, 24 pixels across: pixels 0 to 23 at a click on 12,12.
        let soft = Settings {
            brush: 11,
            hardness: 0.0,
            ..settings()
        };
        let mut p = Pixels::new(30, 30);
        paint(&mut p, Tool::Brush, &[(12.0, 12.0)], &soft, &mut || 0);
        let (middle, near, far) = (p.get(12, 12)[3], p.get(12, 3)[3], p.get(12, 24)[3]);
        assert!(middle > 200, "the middle is nearly whole: {middle}");
        assert!(near > 0 && near < middle, "the edge fades: {near}");
        assert_eq!(far, 0, "nothing past the radius");
        assert_eq!(p.get(12, 12)[..3], [255, 0, 0], "in the brush color");
        // With hardness 1.0 the pixels are whole or clear, as before.
        let hard = Settings {
            hardness: 1.0,
            ..soft.clone()
        };
        let mut p = Pixels::new(30, 30);
        paint(&mut p, Tool::Brush, &[(12.0, 12.0)], &hard, &mut || 0);
        assert!(p.rgba.chunks(4).all(|px| px[3] == 0 || px[3] == 255));
    }

    #[test]
    fn a_soft_eraser_takes_part_of_the_opacity_and_a_stroke_does_not_build_up() {
        let soft = Settings {
            eraser: 11,
            hardness: 0.0,
            ..settings()
        };
        let mut p = Pixels::new(30, 30);
        p.rgba.iter_mut().for_each(|b| *b = 255);
        paint(&mut p, Tool::Eraser, &[(12.0, 12.0)], &soft, &mut || 0);
        let edge = p.get(12, 4)[3];
        assert!(edge > 0 && edge < 255, "partly erased at the edge: {edge}");
        assert_eq!(p.get(12, 12)[3], 0, "gone in the middle");
        assert_eq!(p.get(29, 29), [255, 255, 255, 255], "untouched far away");
        // Dabs every quarter width along a line leave it denser than one dab.
        let brush = Settings {
            brush: 11,
            hardness: 0.0,
            ..settings()
        };
        let (mut one, mut line) = (Pixels::new(60, 30), Pixels::new(60, 30));
        paint(&mut one, Tool::Brush, &[(12.0, 12.0)], &brush, &mut || 0);
        paint(
            &mut line,
            Tool::Brush,
            &[(12.0, 12.0), (40.0, 12.0)],
            &brush,
            &mut || 0,
        );
        // PNT-27: a stroke never darkens where its own dabs overlap.
        assert_eq!(
            line.get(24, 8)[3],
            one.get(12, 8)[3],
            "overlapping dabs add nothing"
        );
        assert!(line.get(40, 12)[3] > 0, "the stroke reaches its end");
    }

    #[test]
    fn opacity_paints_a_stroke_once_at_that_strength() {
        // PNT-27: brush 11 (round, 24 across) at opacity 0.5, hard edge.
        let half = Settings {
            brush: 11,
            opacity: 0.5,
            ..settings()
        };
        let mut p = Pixels::new(80, 80);
        // Across and back over itself, crossing at 40,40.
        paint(
            &mut p,
            Tool::Brush,
            &[(10.0, 40.0), (70.0, 40.0), (40.0, 10.0), (40.0, 70.0)],
            &half,
            &mut || 0,
        );
        let middle = p.get(20, 40)[3];
        assert!((120..=135).contains(&middle), "about half: {middle}");
        assert_eq!(
            p.get(40, 40)[3],
            middle,
            "no darker where it crosses itself"
        );
        assert_eq!(p.get(20, 40)[..3], [255, 0, 0]);
        // At full opacity a hard brush's pixels are the color exactly.
        let mut p = Pixels::new(30, 30);
        paint(
            &mut p,
            Tool::Brush,
            &[(12.0, 12.0)],
            &Settings {
                brush: 11,
                ..settings()
            },
            &mut || 0,
        );
        assert_eq!(p.get(12, 12), [255, 0, 0, 255]);
    }

    #[test]
    fn wide_spacing_leaves_gaps_between_dabs() {
        // PNT-26: brush 11 is 24 across; at 200 the dabs are 48 apart, so
        // the middle of a 0 to 48 stroke is clear, and its ends are painted.
        let wide = Settings {
            brush: 11,
            spacing: 200.0,
            ..settings()
        };
        let mut p = Pixels::new(80, 30);
        paint(
            &mut p,
            Tool::Brush,
            &[(12.0, 12.0), (60.0, 12.0)],
            &wide,
            &mut || 0,
        );
        assert_eq!(p.get(36, 12)[3], 0, "a gap between the dabs");
        assert_eq!(p.get(12, 12)[3], 255);
        assert_eq!(p.get(60, 12)[3], 255);
        // At the usual 25 a hard brush paints every pixel of the way.
        let mut p = Pixels::new(80, 30);
        paint(
            &mut p,
            Tool::Brush,
            &[(12.0, 12.0), (60.0, 12.0)],
            &Settings {
                brush: 11,
                ..settings()
            },
            &mut || 0,
        );
        assert_eq!(p.get(36, 12)[3], 255);
        // A soft brush spaces its dabs the same way.
        let soft = Settings {
            hardness: 0.0,
            ..wide.clone()
        };
        let mut p = Pixels::new(80, 30);
        paint(
            &mut p,
            Tool::Brush,
            &[(12.0, 12.0), (60.0, 12.0)],
            &soft,
            &mut || 0,
        );
        assert_eq!(p.get(36, 12)[3], 0);
    }

    #[test]
    fn a_square_brush_and_the_pencil_stay_hard_whatever_the_hardness() {
        let soft = Settings {
            hardness: 0.0,
            ..settings()
        };
        // Brush 13 is a 1 pixel square.
        let mut p = Pixels::new(5, 5);
        paint(&mut p, Tool::Brush, &[(2.0, 2.0)], &soft, &mut || 0);
        assert_eq!(p.get(2, 2), [255, 0, 0, 255]);
        let mut p = Pixels::new(5, 5);
        paint(&mut p, Tool::Pencil, &[(2.0, 2.0)], &soft, &mut || 0);
        assert_eq!(p.get(2, 2), [0, 0, 0, 255]);
    }

    #[test]
    fn shapes_and_brushes_paint_their_pixels() {
        // An oval 7 by 5, filled red inside a black outline.
        let s = Settings {
            filled: true,
            ..settings()
        };
        let mut p = Pixels::new(7, 5);
        paint(&mut p, Tool::Oval, &[(0.0, 0.0), (6.0, 4.0)], &s, &mut || 0);
        assert_eq!(
            rows(&p),
            [".#####.", "#######", "#######", "#######", ".#####."]
        );
        assert_eq!(p.get(3, 2), [255, 0, 0, 255], "filled with the brush color");
        assert_eq!(p.get(0, 2), [0, 0, 0, 255], "outlined with the pen color");
        // The eraser clears: brush 2 is a 16 pixel square.
        let mut p = Pixels::new(20, 20);
        p.rgba.iter_mut().for_each(|b| *b = 255);
        paint(
            &mut p,
            Tool::Eraser,
            &[(10.0, 10.0)],
            &settings(),
            &mut || 0,
        );
        assert_eq!(p.get(10, 10), [0, 0, 0, 0]);
        assert_eq!(
            (p.get(3, 10)[3], p.get(18, 10)[3]),
            (0, 0),
            "16 pixels, 3 to 18"
        );
        assert_eq!((p.get(2, 10)[3], p.get(19, 10)[3]), (255, 255));
        // A thick line, and a square regular polygon from its center.
        let s = Settings {
            line_size: 3,
            ..settings()
        };
        assert_eq!(
            painted(6, 5, Tool::Line, &[(1.0, 2.0), (4.0, 2.0)], &s)[1..4],
            ["######", "######", "######"]
        );
        let drawn = painted(
            9,
            9,
            Tool::RegularPolygon,
            &[(4.0, 4.0), (8.0, 4.0)],
            &settings(),
        );
        assert_eq!(
            drawn[4], "#.......#",
            "corners left and right of the center"
        );
    }
}

/// Blank for the lasso (PNT-28): clear, or white, as HyperCard's white
/// paper is.
pub(crate) fn is_blank(px: [u8; 4]) -> bool {
    px[3] == 0 || px[..3] == [255, 255, 255]
}

/// The lasso snaps inward (PNT-28): of the pixels `shape` holds (opaque
/// ones), the blank ones that blank space joins to the edge of the shape
/// are let go, so what is left hugs the paint inside, holes closed in by
/// paint included. `blank` says whether a pixel of the shape's box is blank.
pub(crate) fn snap_inward(shape: &mut Pixels, blank: impl Fn(usize, usize) -> bool) {
    let (w, h) = (shape.width, shape.height);
    let held = |s: &Pixels, x: usize, y: usize| s.get(x, y)[3] > 0;
    let mut gone = vec![false; w * h];
    let mut todo: Vec<(usize, usize)> = Vec::new();
    // Where blank space meets the shape's edge: a held pixel beside one the
    // shape doesn't hold, or at the box's edge.
    for y in 0..h {
        for x in 0..w {
            if !held(shape, x, y) || !blank(x, y) {
                continue;
            }
            let edge = x == 0
                || y == 0
                || x + 1 == w
                || y + 1 == h
                || !held(shape, x - 1, y)
                || !held(shape, x + 1, y)
                || !held(shape, x, y - 1)
                || !held(shape, x, y + 1);
            if edge {
                gone[y * w + x] = true;
                todo.push((x, y));
            }
        }
    }
    // Blank space reaches on through blank pixels the shape holds, side by
    // side (not corner to corner, so a diagonal line of paint closes).
    while let Some((x, y)) = todo.pop() {
        let mut next = |nx: usize, ny: usize| {
            let i = ny * w + nx;
            if !gone[i] && held(shape, nx, ny) && blank(nx, ny) {
                gone[i] = true;
                todo.push((nx, ny));
            }
        };
        if x > 0 {
            next(x - 1, y);
        }
        if x + 1 < w {
            next(x + 1, y);
        }
        if y > 0 {
            next(x, y - 1);
        }
        if y + 1 < h {
            next(x, y + 1);
        }
    }
    for y in 0..h {
        for x in 0..w {
            if gone[y * w + x] {
                shape.set(x, y, [0; 4]);
            }
        }
    }
}

/// The box of a picture's opaque pixels: left, top, right, bottom (right
/// and bottom just past them), or `None` when every pixel is clear.
pub(crate) fn opaque_bounds(p: &Pixels) -> Option<[usize; 4]> {
    let mut b: Option<[usize; 4]> = None;
    for y in 0..p.height {
        for x in 0..p.width {
            if p.get(x, y)[3] > 0 {
                let [l, t, r, bo] = b.get_or_insert([x, y, x + 1, y + 1]);
                *l = (*l).min(x);
                *t = (*t).min(y);
                *r = (*r).max(x + 1);
                *bo = (*bo).max(y + 1);
            }
        }
    }
    b
}

/// The most corners an outline may have; past that the selection shows as
/// its box, so a speckled selection can't make a huge drawing (PNT-28).
const MOST_OUTLINE_CORNERS: usize = 20_000;

/// The outline of a mask's opaque pixels as an SVG path, along the edges of
/// the pixels, one closed loop for each edge (holes too), with a corner only
/// where it turns (PNT-28). Clockwise round what is held, as the screen
/// counts (y down). `None` when nothing is held or the outline is too big.
pub(crate) fn mask_outline(mask: &Pixels) -> Option<String> {
    use std::collections::HashMap;
    let (w, h) = (mask.width as i64, mask.height as i64);
    let held = |x: i64, y: i64| {
        x >= 0 && y >= 0 && x < w && y < h && mask.get(x as usize, y as usize)[3] > 0
    };
    // Each pixel edge between held and not held, as a step from one corner
    // to the next with the held pixel on its right.
    let mut steps: HashMap<(i64, i64), Vec<(i64, i64)>> = HashMap::new();
    let mut count = 0usize;
    for y in 0..h {
        for x in 0..w {
            if !held(x, y) {
                continue;
            }
            let mut step = |a: (i64, i64), b: (i64, i64)| {
                steps.entry(a).or_default().push(b);
                count += 1;
            };
            if !held(x, y - 1) {
                step((x, y), (x + 1, y));
            }
            if !held(x + 1, y) {
                step((x + 1, y), (x + 1, y + 1));
            }
            if !held(x, y + 1) {
                step((x + 1, y + 1), (x, y + 1));
            }
            if !held(x - 1, y) {
                step((x, y + 1), (x, y));
            }
        }
    }
    if count == 0 || count > MOST_OUTLINE_CORNERS * 4 {
        return None;
    }
    // Start each loop at its top left corner, so the path is the same
    // whatever order the map gives (and tests can name it).
    let mut starts: Vec<(i64, i64)> = steps.keys().copied().collect();
    starts.sort_by_key(|&(x, y)| (y, x));
    let mut path = String::new();
    let mut corners = 0usize;
    for start in starts {
        while steps.get(&start).is_some_and(|v| !v.is_empty()) {
            let mut points = vec![start];
            let mut at = start;
            let mut dir = (0, 0);
            // Each corner has as many edges out as in, so a walk only ends
            // back at its start; an empty list just stops it.
            while let Some(next) = steps.get_mut(&at).filter(|v| !v.is_empty()).map(|v| {
                // Where two loops touch at a corner, keep to the one
                // turning right, so loops don't cross.
                let pick = v
                    .iter()
                    .position(|&n| ((n.0 - at.0), (n.1 - at.1)) == (-dir.1, dir.0))
                    .unwrap_or(0);
                v.swap_remove(pick)
            }) {
                let d = (next.0 - at.0, next.1 - at.1);
                if d == dir {
                    points.pop();
                }
                points.push(next);
                dir = d;
                at = next;
                if at == start {
                    break;
                }
            }
            // The loop's last corner is its start: drop it, and the start
            // too when the path runs straight through it.
            points.pop();
            if points.len() > 2 {
                let first = points[0];
                let (a, b) = (points[points.len() - 1], points[1]);
                if (first.0 - a.0).signum() == (b.0 - first.0).signum()
                    && (first.1 - a.1).signum() == (b.1 - first.1).signum()
                {
                    points.remove(0);
                }
            }
            corners += points.len();
            if corners > MOST_OUTLINE_CORNERS {
                return None;
            }
            for (i, (x, y)) in points.iter().enumerate() {
                path.push_str(if i == 0 { "M" } else { "L" });
                path.push_str(&format!("{x} {y}"));
            }
            path.push('Z');
        }
    }
    Some(path)
}

#[cfg(test)]
mod lasso_tests {
    use super::*;

    /// A mask from rows of `#` (held) and `.`.
    fn mask(rows: &[&str]) -> Pixels {
        let mut m = Pixels::new(rows[0].len(), rows.len());
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                if c == '#' {
                    m.set(x, y, [255; 4]);
                }
            }
        }
        m
    }

    #[test]
    fn an_l_shapes_outline_turns_only_at_its_corners() {
        // PNT-28: clockwise from the top left, one corner a turn.
        let m = mask(&["#.", "##"]);
        assert_eq!(
            mask_outline(&m).as_deref(),
            Some("M0 0L1 0L1 1L2 1L2 2L0 2Z")
        );
    }

    #[test]
    fn a_ring_has_an_outline_for_its_hole_too() {
        // PNT-28: the outside loop, then the hole's, which runs the other way.
        let m = mask(&["###", "#.#", "###"]);
        assert_eq!(
            mask_outline(&m).as_deref(),
            Some("M0 0L3 0L3 3L0 3ZM1 1L1 2L2 2L2 1Z")
        );
    }

    #[test]
    fn nothing_held_has_no_outline() {
        assert_eq!(mask_outline(&mask(&["..", ".."])), None);
    }

    #[test]
    fn the_lasso_snaps_in_to_the_paint_and_keeps_a_closed_in_hole() {
        // PNT-28: the shape holds the whole box; blank space joined to its
        // edge goes, and the blank middle of the painted ring stays.
        let paint = mask(&[".....", ".###.", ".#.#.", ".###.", "....."]);
        let mut shape = mask(&["#####", "#####", "#####", "#####", "#####"]);
        snap_inward(&mut shape, |x, y| paint.get(x, y)[3] == 0);
        let rows: Vec<String> = (0..5)
            .map(|y| {
                (0..5)
                    .map(|x| if shape.get(x, y)[3] > 0 { '#' } else { '.' })
                    .collect()
            })
            .collect();
        assert_eq!(rows, [".....", ".###.", ".###.", ".###.", "....."]);
    }

    #[test]
    fn white_is_blank_for_the_lasso_as_clear_is() {
        assert!(is_blank([0, 0, 0, 0]));
        assert!(is_blank([255, 255, 255, 255]));
        assert!(!is_blank([0, 0, 0, 255]));
        assert!(!is_blank([255, 255, 254, 255]));
    }
}
