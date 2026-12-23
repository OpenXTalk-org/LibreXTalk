//! QuickDraw pictures (`PICT`) as pixels (MHC-19), for the pictures old Mac
//! stacks keep in their resource forks.
//!
//! Written from Apple's *Inside Macintosh: Imaging With QuickDraw* (1994),
//! chapter 7 "Pictures" and appendix A "Picture Opcodes", which list every
//! opcode with the size of its data, and *Inside Macintosh: QuickTime*
//! (1993) for the compressed picture opcode; docs only, see CLEANROOM.md.
//!
//! A picture is its size (2 bytes), its frame (a rectangle), and a list of
//! drawing instructions, each an opcode and its data. Version 1 pictures
//! have one-byte opcodes; version 2 ones have two-byte opcodes and keep
//! every instruction at an even offset.
//!
//! What carries pixels is drawn as it is: bitmaps and pixel maps (1, 2, 4,
//! 8, 16, and 32 bits a pixel, packed or not) and QuickTime's JPEG. Lines,
//! rectangles, rounded rectangles, ovals, arcs, polygons, and regions are
//! drawn with the pen's size and the patterns and colors set before them.
//! Text isn't drawn (it needs the Mac's fonts): it, and every other
//! instruction drawn only roughly or not at all, is named in the notes the
//! caller keeps, never skipped without a word.

use std::collections::BTreeSet;
use xt_core::Pixels;

/// A QuickDraw rectangle: top, left, bottom, right.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Rect {
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
}

impl Rect {
    fn width(&self) -> i32 {
        self.right - self.left
    }
    fn height(&self) -> i32 {
        self.bottom - self.top
    }
    fn is_empty(&self) -> bool {
        self.width() <= 0 || self.height() <= 0
    }
}

type Rgb = [u8; 3];
type Pattern = [u8; 8];

const BLACK_PAT: Pattern = [0xFF; 8];
const WHITE_PAT: Pattern = [0; 8];

/// The picture's bytes, read in order.
struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn u8(&mut self) -> Result<u8, String> {
        let v = *self.b.get(self.at).ok_or("it ends early")?;
        self.at += 1;
        Ok(v)
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from(self.u8()?) << 8 | u16::from(self.u8()?))
    }
    fn i16(&mut self) -> Result<i32, String> {
        Ok(i32::from(self.u16()? as i16))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from(self.u16()?) << 16 | u32::from(self.u16()?))
    }
    fn i8(&mut self) -> Result<i32, String> {
        Ok(i32::from(self.u8()? as i8))
    }
    fn take(&mut self, n: usize) -> Result<&[u8], String> {
        let end = self.at.checked_add(n).ok_or("it ends early")?;
        let s = self.b.get(self.at..end).ok_or("it ends early")?;
        self.at = end;
        Ok(s)
    }
    fn skip(&mut self, n: usize) -> Result<(), String> {
        self.take(n).map(|_| ())
    }
    fn rect(&mut self) -> Result<Rect, String> {
        Ok(Rect {
            top: self.i16()?,
            left: self.i16()?,
            bottom: self.i16()?,
            right: self.i16()?,
        })
    }
    /// A point: v then h.
    fn point(&mut self) -> Result<(i32, i32), String> {
        let v = self.i16()?;
        let h = self.i16()?;
        Ok((h, v))
    }
    fn pattern(&mut self) -> Result<Pattern, String> {
        let mut p = [0; 8];
        p.copy_from_slice(self.take(8)?);
        Ok(p)
    }
    fn rgb(&mut self) -> Result<Rgb, String> {
        Ok([
            (self.u16()? >> 8) as u8,
            (self.u16()? >> 8) as u8,
            (self.u16()? >> 8) as u8,
        ])
    }
}

/// The picture being drawn, in its frame's coordinates.
struct Canvas {
    frame: Rect,
    p: Pixels,
}

impl Canvas {
    fn put(&mut self, x: i32, y: i32, rgb: Rgb) {
        let (x, y) = (x - self.frame.left, y - self.frame.top);
        if x < 0 || y < 0 || x >= self.frame.width() || y >= self.frame.height() {
            return;
        }
        let at = (y as usize * self.p.width + x as usize) * 4;
        self.p.rgba[at..at + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
    }
    fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        let (x, y) = (x - self.frame.left, y - self.frame.top);
        if x < 0 || y < 0 || x >= self.frame.width() || y >= self.frame.height() {
            return None;
        }
        let at = (y as usize * self.p.width + x as usize) * 4;
        Some([self.p.rgba[at], self.p.rgba[at + 1], self.p.rgba[at + 2]])
    }
}

/// How a shape is drawn: QuickDraw's five verbs.
#[derive(Clone, Copy, PartialEq)]
enum Verb {
    Frame,
    Paint,
    Erase,
    Invert,
    Fill,
}

fn verb(op: u16) -> Verb {
    match op & 7 {
        0 => Verb::Frame,
        1 => Verb::Paint,
        2 => Verb::Erase,
        3 => Verb::Invert,
        _ => Verb::Fill,
    }
}

/// The drawing state the instructions change.
struct Pen {
    loc: (i32, i32),
    size: (i32, i32),
    pen_pat: Pattern,
    fill_pat: Pattern,
    back_pat: Pattern,
    fore: Rgb,
    back: Rgb,
    oval_size: (i32, i32),
    last_rect: Rect,
    last_rrect: Rect,
    last_oval: Rect,
    last_arc: (Rect, i32, i32),
    last_poly: Vec<(i32, i32)>,
    last_region: Option<Region>,
}

impl Default for Pen {
    fn default() -> Self {
        Pen {
            loc: (0, 0),
            size: (1, 1),
            pen_pat: BLACK_PAT,
            fill_pat: BLACK_PAT,
            back_pat: WHITE_PAT,
            fore: [0, 0, 0],
            back: [255, 255, 255],
            oval_size: (0, 0),
            last_rect: Rect::default(),
            last_rrect: Rect::default(),
            last_oval: Rect::default(),
            last_arc: (Rect::default(), 0, 0),
            last_poly: Vec::new(),
            last_region: None,
        }
    }
}

/// A region: its bounds and, for a non-rectangular one, which pixels of
/// each row are in it.
#[derive(Clone)]
struct Region {
    bounds: Rect,
    rows: Option<Vec<Vec<bool>>>,
}

impl Region {
    fn contains(&self, x: i32, y: i32) -> bool {
        let b = self.bounds;
        if x < b.left || x >= b.right || y < b.top || y >= b.bottom {
            return false;
        }
        match &self.rows {
            None => true,
            Some(rows) => rows[(y - b.top) as usize][(x - b.left) as usize],
        }
    }
}

/// A region from its data: its size, its bounds, then for each row where
/// it changes, the row and the columns where being inside flips, ended by
/// 0x7FFF, and 0x7FFF at the end.
fn region(r: &mut Reader) -> Result<Region, String> {
    let size = usize::from(r.u16()?);
    let bounds = r.rect()?;
    if size < 10 {
        return Err("a region is damaged".to_string());
    }
    if size == 10 || bounds.is_empty() {
        return Ok(Region { bounds, rows: None });
    }
    let data = r.take(size - 10)?;
    let (w, h) = (bounds.width() as usize, bounds.height() as usize);
    if w > 8192 || h > 8192 {
        return Err("a region is too large".to_string());
    }
    let mut words = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| i32::from(i16::from_be_bytes(*b)));
    let mut rows = vec![vec![false; w]; h];
    let mut state = vec![false; w];
    let mut row_y = bounds.top;
    while let Some(y) = words.next() {
        if y == 0x7FFF {
            break;
        }
        // The rows before this one keep the state so far.
        for yy in row_y.max(bounds.top)..y.min(bounds.bottom) {
            rows[(yy - bounds.top) as usize].copy_from_slice(&state);
        }
        row_y = y;
        while let Some(x1) = words.next() {
            if x1 == 0x7FFF {
                break;
            }
            let x2 = words.next().unwrap_or(0x7FFF);
            let x2 = if x2 == 0x7FFF { bounds.right } else { x2 };
            for x in x1.max(bounds.left)..x2.min(bounds.right) {
                let i = (x - bounds.left) as usize;
                state[i] = !state[i];
            }
        }
    }
    for yy in row_y.max(bounds.top)..bounds.bottom {
        rows[(yy - bounds.top) as usize].copy_from_slice(&state);
    }
    Ok(Region {
        bounds,
        rows: Some(rows),
    })
}

/// Whether a pattern's bit is set at a point of the picture.
fn pat_bit(pat: &Pattern, x: i32, y: i32) -> bool {
    pat[y.rem_euclid(8) as usize] & (0x80 >> x.rem_euclid(8)) != 0
}

/// Draw every point of a shape that `inside` says, as the verb says.
fn draw_shape(c: &mut Canvas, pen: &Pen, v: Verb, bounds: Rect, inside: impl Fn(i32, i32) -> bool) {
    for y in bounds.top..bounds.bottom {
        for x in bounds.left..bounds.right {
            if !inside(x, y) {
                continue;
            }
            let pat = match v {
                Verb::Frame | Verb::Paint => &pen.pen_pat,
                Verb::Fill => &pen.fill_pat,
                Verb::Erase => &pen.back_pat,
                Verb::Invert => {
                    if let Some([r, g, b]) = c.get(x, y) {
                        c.put(x, y, [!r, !g, !b]);
                    }
                    continue;
                }
            };
            let color = if pat_bit(pat, x, y) {
                pen.fore
            } else {
                pen.back
            };
            c.put(x, y, color);
        }
    }
}

/// Inside an oval in `r`, by its pixel centers.
fn in_oval(r: Rect, x: i32, y: i32) -> bool {
    let (rx, ry) = (f64::from(r.width()) / 2.0, f64::from(r.height()) / 2.0);
    if rx <= 0.0 || ry <= 0.0 {
        return false;
    }
    let dx = (f64::from(x) + 0.5 - f64::from(r.left) - rx) / rx;
    let dy = (f64::from(y) + 0.5 - f64::from(r.top) - ry) / ry;
    dx * dx + dy * dy <= 1.0
}

/// Inside a rounded rectangle whose corners are ovals of `oval` size.
fn in_rrect(r: Rect, oval: (i32, i32), x: i32, y: i32) -> bool {
    if x < r.left || x >= r.right || y < r.top || y >= r.bottom {
        return false;
    }
    let (ow, oh) = (oval.0.min(r.width()).max(0), oval.1.min(r.height()).max(0));
    if ow == 0 || oh == 0 {
        return true;
    }
    let (hw, hh) = (ow / 2, oh / 2);
    let cx = if x < r.left + hw {
        Some(r.left)
    } else if x >= r.right - hw {
        Some(r.right - ow)
    } else {
        None
    };
    let cy = if y < r.top + hh {
        Some(r.top)
    } else if y >= r.bottom - hh {
        Some(r.bottom - oh)
    } else {
        None
    };
    match (cx, cy) {
        (Some(left), Some(top)) => in_oval(
            Rect {
                top,
                left,
                bottom: top + oh,
                right: left + ow,
            },
            x,
            y,
        ),
        _ => true,
    }
}

/// Inset a rectangle by the pen, for the inside edge of a frame.
fn inset(r: Rect, pen: (i32, i32)) -> Rect {
    Rect {
        top: r.top + pen.1,
        left: r.left + pen.0,
        bottom: r.bottom - pen.1,
        right: r.right - pen.0,
    }
}

/// Whether a point's angle from the center of `r` is in an arc: QuickDraw
/// counts degrees clockwise from twelve o'clock.
fn in_angle(r: Rect, start: i32, arc: i32, x: i32, y: i32) -> bool {
    if arc.abs() >= 360 {
        return true;
    }
    let cx = f64::from(r.left) + f64::from(r.width()) / 2.0;
    let cy = f64::from(r.top) + f64::from(r.height()) / 2.0;
    let dx = f64::from(x) + 0.5 - cx;
    let dy = f64::from(y) + 0.5 - cy;
    let angle = dx.atan2(-dy).to_degrees().rem_euclid(360.0);
    let (from, len) = if arc >= 0 {
        (f64::from(start), f64::from(arc))
    } else {
        (f64::from(start + arc), f64::from(-arc))
    };
    (angle - from).rem_euclid(360.0) <= len
}

/// A line from `a` to `b`, the pen's rectangle hanging below and right of
/// each point on it.
fn line(c: &mut Canvas, pen: &Pen, a: (i32, i32), b: (i32, i32)) {
    let (dx, dy) = ((b.0 - a.0).abs(), -(b.1 - a.1).abs());
    let (sx, sy) = (
        if a.0 < b.0 { 1 } else { -1 },
        if a.1 < b.1 { 1 } else { -1 },
    );
    let (mut x, mut y, mut err) = (a.0, a.1, dx + dy);
    let mut steps = 0;
    loop {
        for py in y..y + pen.size.1 {
            for px in x..x + pen.size.0 {
                let color = if pat_bit(&pen.pen_pat, px, py) {
                    pen.fore
                } else {
                    pen.back
                };
                c.put(px, py, color);
            }
        }
        if (x == b.0 && y == b.1) || steps > 1 << 16 {
            break;
        }
        steps += 1;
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

/// A polygon's data: its size, its bounds, and its points.
fn polygon(r: &mut Reader) -> Result<Vec<(i32, i32)>, String> {
    let size = usize::from(r.u16()?);
    r.rect()?;
    let count = size.saturating_sub(10) / 4;
    (0..count).map(|_| r.point()).collect()
}

/// Inside a polygon, by the even-odd rule at the pixel's center.
fn in_polygon(points: &[(i32, i32)], x: i32, y: i32) -> bool {
    let (px, py) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
    let mut inside = false;
    let n = points.len();
    for i in 0..n {
        let (x1, y1) = (f64::from(points[i].0), f64::from(points[i].1));
        let (x2, y2) = (
            f64::from(points[(i + 1) % n].0),
            f64::from(points[(i + 1) % n].1),
        );
        if (y1 > py) != (y2 > py) && px < x1 + (py - y1) * (x2 - x1) / (y2 - y1) {
            inside = !inside;
        }
    }
    inside
}

fn bounds_of(points: &[(i32, i32)]) -> Rect {
    let xs = points.iter().map(|p| p.0);
    let ys = points.iter().map(|p| p.1);
    Rect {
        left: xs.clone().min().unwrap_or(0),
        right: xs.max().unwrap_or(0) + 1,
        top: ys.clone().min().unwrap_or(0),
        bottom: ys.max().unwrap_or(0) + 1,
    }
}

/// Bytes a row of `width` pixels unpacks to and the rows themselves,
/// from PackBits when rows are 8 bytes or more.
fn unpack_rows(
    r: &mut Reader,
    row_bytes: usize,
    height: usize,
    pack_type: u16,
    pixel_size: u16,
) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(row_bytes * height);
    // Rows under 8 bytes are never packed; nor are pack types 1 and 2
    // (2 drops the unused byte of 32-bit pixels).
    if row_bytes < 8 || pack_type == 1 {
        out.extend_from_slice(r.take(row_bytes * height)?);
        return Ok(out);
    }
    if pack_type == 2 {
        let width = row_bytes / 4;
        for _ in 0..height {
            for rgb in r.take(width * 3)?.as_chunks::<3>().0 {
                out.extend([0, rgb[0], rgb[1], rgb[2]]);
            }
        }
        return Ok(out);
    }
    // 16-bit pixels pack two bytes at a time (pack type 3).
    let unit = if pixel_size == 16 && pack_type != 4 {
        2
    } else {
        1
    };
    for _ in 0..height {
        let count = if row_bytes > 250 {
            usize::from(r.u16()?)
        } else {
            usize::from(r.u8()?)
        };
        let packed = r.take(count)?;
        let start = out.len();
        let mut i = 0;
        while i < packed.len() {
            let n = packed[i] as i8;
            i += 1;
            if n >= 0 {
                let len = (n as usize + 1) * unit;
                let s = packed.get(i..i + len).ok_or("a packed row ends early")?;
                out.extend_from_slice(s);
                i += len;
            } else if n != -128 {
                let s = packed.get(i..i + unit).ok_or("a packed row ends early")?;
                for _ in 0..(1 - i32::from(n)) {
                    out.extend_from_slice(s);
                }
                i += unit;
            }
        }
        // A row that unpacks long or short is cut or padded to its size.
        out.resize(start + row_bytes, 0);
    }
    Ok(out)
}

/// A pixel map's header, after its row bytes and bounds: what is needed
/// to read its pixels.
struct PixMap {
    pack_type: u16,
    pixel_size: u16,
    cmp_count: u16,
}

fn pixmap_header(r: &mut Reader) -> Result<PixMap, String> {
    r.skip(2)?; // version
    let pack_type = r.u16()?;
    r.skip(4 + 4 + 4)?; // pack size, resolutions
    r.skip(2)?; // pixel type
    let pixel_size = r.u16()?;
    let cmp_count = r.u16()?;
    r.skip(2 + 4 + 4 + 4)?; // component size, plane bytes, table, reserved
    Ok(PixMap {
        pack_type,
        pixel_size,
        cmp_count,
    })
}

/// A color table: seed, flags, the count less one, then index and color.
fn color_table(r: &mut Reader) -> Result<Vec<Rgb>, String> {
    r.skip(4)?;
    let flags = r.u16()?;
    let count = usize::from(r.u16()?) + 1;
    let mut colors = vec![[0, 0, 0]; 256];
    for i in 0..count {
        let value = usize::from(r.u16()?);
        let rgb = r.rgb()?;
        // The device flag says the entries are in order, values ignored.
        let at = if flags & 0x8000 != 0 { i } else { value };
        if let Some(c) = colors.get_mut(at) {
            *c = rgb;
        }
    }
    Ok(colors)
}

/// The pixels of a bitmap or pixel map, copied from `src` to `dst`
/// (scaled if they differ), inside `mask` if there is one.
fn copy_bits(
    c: &mut Canvas,
    pen: &Pen,
    src: Rect,
    dst: Rect,
    mode: u16,
    mask: Option<&Region>,
    pixel: impl Fn(i32, i32) -> Option<Rgb>,
) {
    if src.is_empty() || dst.is_empty() || dst.width() > 8192 || dst.height() > 8192 {
        return;
    }
    for y in dst.top..dst.bottom {
        for x in dst.left..dst.right {
            if mask.is_some_and(|m| !m.contains(x, y)) {
                continue;
            }
            let sx = src.left + (x - dst.left) * src.width() / dst.width();
            let sy = src.top + (y - dst.top) * src.height() / dst.height();
            let Some(rgb) = pixel(sx, sy) else { continue };
            // srcOr and transparent draw only what isn't the background.
            if matches!(mode & 0x3F, 1 | 36) && rgb == pen.back {
                continue;
            }
            c.put(x, y, rgb);
        }
    }
}

/// Opcodes 0x90, 0x91, 0x98, 0x99 (bits in a bitmap or a pixel map) and
/// 0x9A, 0x9B (direct pixels).
fn bits(
    r: &mut Reader,
    c: &mut Canvas,
    pen: &Pen,
    op: u16,
    notes: &mut BTreeSet<String>,
) -> Result<(), String> {
    let direct = op >= 0x9A;
    if direct {
        r.skip(4)?; // base address, always 0xFF
    }
    let raw_row = r.u16()?;
    let is_pixmap = direct || raw_row & 0x8000 != 0;
    let row_bytes = usize::from(raw_row & 0x3FFF);
    let bounds = r.rect()?;
    let (pm, colors) = if is_pixmap {
        let pm = pixmap_header(r)?;
        let colors = if direct { Vec::new() } else { color_table(r)? };
        (pm, colors)
    } else {
        (
            PixMap {
                pack_type: 0,
                pixel_size: 1,
                cmp_count: 1,
            },
            vec![pen.back, pen.fore],
        )
    };
    let src = r.rect()?;
    let dst = r.rect()?;
    let mode = r.u16()?;
    let mask = if op & 1 == 1 { Some(region(r)?) } else { None };
    let height = bounds.height().max(0) as usize;
    let width = bounds.width().max(0) as usize;
    if width > 8192 || height > 8192 {
        return Err("a bitmap in it is too large".to_string());
    }
    let pack = if is_pixmap { pm.pack_type } else { 0 };
    // A 32-bit pixel map whose pack type is 0 is packed by component.
    let pack = if pm.pixel_size == 32 && pack == 0 {
        4
    } else {
        pack
    };
    let data = unpack_rows(r, row_bytes, height, pack, pm.pixel_size)?;
    let size = pm.pixel_size;
    let pixel = |x: i32, y: i32| -> Option<Rgb> {
        let (x, y) = (x - bounds.left, y - bounds.top);
        if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
            return None;
        }
        let (x, y) = (x as usize, y as usize);
        let row = &data[y * row_bytes..(y + 1) * row_bytes];
        match size {
            1 | 2 | 4 | 8 => {
                let per = 8 / usize::from(size);
                let byte = *row.get(x / per)?;
                let shift = 8 - usize::from(size) * (x % per + 1);
                let index = usize::from(byte >> shift) & ((1 << size) - 1);
                Some(if is_pixmap {
                    colors[index]
                } else {
                    colors[index.min(1)]
                })
            }
            16 => {
                let v = u16::from_be_bytes([*row.get(x * 2)?, *row.get(x * 2 + 1)?]);
                let five = |s: u16| ((v >> s) & 31) as u8;
                let up = |c: u8| c << 3 | c >> 2;
                Some([up(five(10)), up(five(5)), up(five(0))])
            }
            32 if pack == 4 => {
                // Planes, one a component: alpha (when there are four),
                // red, green, blue.
                let skip = usize::from(pm.cmp_count.saturating_sub(3));
                let plane = |k: usize| row.get((skip + k) * width + x).copied();
                Some([plane(0)?, plane(1)?, plane(2)?])
            }
            32 => Some([
                *row.get(x * 4 + 1)?,
                *row.get(x * 4 + 2)?,
                *row.get(x * 4 + 3)?,
            ]),
            _ => None,
        }
    };
    if !matches!(size, 1 | 2 | 4 | 8 | 16 | 32) {
        notes.insert(format!("pixels of {size} bits"));
        return Ok(());
    }
    copy_bits(c, pen, src, dst, mode, mask.as_ref(), pixel);
    Ok(())
}

/// Opcode 0x8200: a picture compressed by QuickTime. JPEG is drawn; the
/// other codecs are noted.
fn quicktime(data: &[u8], c: &mut Canvas, notes: &mut BTreeSet<String>) -> Result<(), String> {
    let mut r = Reader { b: data, at: 0 };
    r.skip(2)?; // version
    let matrix = r.take(36)?.to_vec();
    let matte_size = r.u32()? as usize;
    r.skip(8 + 2)?; // matte rectangle, mode
    let src = r.rect()?;
    r.skip(4)?; // accuracy
    let mask_size = r.u32()? as usize;
    r.skip(matte_size)?;
    r.skip(mask_size)?;
    // The image description: its size, the codec's four letters, and
    // more that isn't needed; the compressed data follows it.
    let description_at = r.at;
    let description_size = r.u32()? as usize;
    let codec = r.take(4)?.to_vec();
    r.at = description_at;
    r.skip(description_size)?;
    let compressed = &data[r.at..];
    let fixed = |i: usize| {
        i32::from_be_bytes([matrix[i], matrix[i + 1], matrix[i + 2], matrix[i + 3]]) >> 16
    };
    let (tx, ty) = (fixed(24), fixed(28));
    if codec != b"jpeg" {
        notes.insert(format!(
            "a QuickTime picture in \"{}\"",
            String::from_utf8_lossy(&codec)
        ));
        return Ok(());
    }
    let pixels = jpeg_pixels(compressed)?;
    for y in 0..pixels.height {
        for x in 0..pixels.width {
            let at = (y * pixels.width + x) * 4;
            let rgb = [pixels.rgba[at], pixels.rgba[at + 1], pixels.rgba[at + 2]];
            c.put(src.left + tx + x as i32, src.top + ty + y as i32, rgb);
        }
    }
    Ok(())
}

#[cfg(feature = "jpeg")]
fn jpeg_pixels(bytes: &[u8]) -> Result<Pixels, String> {
    crate::jpeg::decode(bytes)
}

#[cfg(not(feature = "jpeg"))]
fn jpeg_pixels(_bytes: &[u8]) -> Result<Pixels, String> {
    Err("its JPEG picture needs the jpeg feature".to_string())
}

/// Where a QuickDraw picture starts in these bytes (IMG-22): after the
/// 512-byte header a `.pict` file begins with, or at the start for a
/// picture with no header (a `PICT` resource, or the clipboard's). It must
/// have a frame that can be drawn and say it is a version 1 or 2 picture,
/// so no other kind of file is taken for one.
pub fn start(bytes: &[u8]) -> Option<usize> {
    [512, 0]
        .into_iter()
        .find(|&at| is_picture(bytes.get(at..).unwrap_or_default()))
}

/// The picture in these bytes: a `.pict` file's, with its header or
/// without, or the data of a Mac file in a wrapper (IMG-22). The data is
/// checked, not the file's type `PICT`: a picture copied from a PC has no
/// type.
pub fn find(bytes: &[u8]) -> Option<std::borrow::Cow<'_, [u8]>> {
    if let Some(at) = start(bytes) {
        return Some(std::borrow::Cow::Borrowed(&bytes[at..]));
    }
    let file = xt_macfile::unwrap_file(bytes)?;
    let at = start(&file.data)?;
    Some(std::borrow::Cow::Owned(file.data[at..].to_vec()))
}

/// The width and height of the picture in these bytes (its frame).
pub fn size(bytes: &[u8]) -> Option<(usize, usize)> {
    let (_, w, h) = frame(&find(bytes)?)?;
    Some((w, h))
}

/// A picture's frame from its first 10 bytes, if it can be drawn.
fn frame(b: &[u8]) -> Option<((i32, i32), usize, usize)> {
    let v = |i: usize| Some(i16::from_be_bytes(b.get(i..i + 2)?.try_into().ok()?) as i32);
    let (top, left, bottom, right) = (v(2)?, v(4)?, v(6)?, v(8)?);
    let (w, h) = (right - left, bottom - top);
    if w <= 0 || h <= 0 || w > 8192 || h > 8192 {
        return None;
    }
    Some(((top, left), w as usize, h as usize))
}

fn is_picture(b: &[u8]) -> bool {
    // Version 1: the opcode 0x11 and version 1. Version 2: the opcode
    // 0x0011 and the version 0x02FF.
    let version = matches!(
        (b.get(10..12), b.get(12..14)),
        (Some([0x11, 0x01]), _) | (Some([0x00, 0x11]), Some([0x02, 0xFF]))
    );
    version && frame(b).is_some()
}

/// A PICT resource's bytes as pixels the size of its frame, and what was
/// drawn only roughly or not at all (MHC-19). An error says why nothing
/// could be drawn.
pub fn decode(bytes: &[u8]) -> Result<(Pixels, Vec<String>), String> {
    let mut r = Reader { b: bytes, at: 0 };
    r.skip(2)?; // the size: wrong past 32 KB, so not trusted
    let frame = r.rect()?;
    if frame.is_empty() || frame.width() > 8192 || frame.height() > 8192 {
        return Err(format!(
            "its frame, {} by {}, is impossible",
            frame.width(),
            frame.height()
        ));
    }
    let v2 = match (bytes.get(10..12), bytes.get(12..14)) {
        (Some([0x11, 0x01]), _) => false,
        (Some([0x00, 0x11]), Some([0x02, 0xFF])) => true,
        _ => return Err("it isn't a version 1 or 2 picture".to_string()),
    };
    let mut c = Canvas {
        frame,
        p: Pixels::new(frame.width() as usize, frame.height() as usize),
    };
    let mut pen = Pen::default();
    let mut notes = BTreeSet::new();
    loop {
        if v2 && r.at % 2 == 1 {
            r.at += 1;
        }
        let op = if v2 { r.u16()? } else { u16::from(r.u8()?) };
        if op == 0x00FF {
            break;
        }
        step(&mut r, &mut c, &mut pen, op, v2, &mut notes)?;
    }
    // Its pieces of text (marked by \u{1}) go in one note, the first few
    // quoted, so a form full of labels makes one line, not dozens.
    let (texts, others): (Vec<String>, Vec<String>) =
        notes.into_iter().partition(|n| n.starts_with('\u{1}'));
    let mut notes: Vec<String> = others
        .into_iter()
        .map(|n| format!("{n} isn't drawn"))
        .collect();
    if !texts.is_empty() {
        let shown: Vec<String> = texts
            .iter()
            .take(3)
            .map(|t| format!("\"{}\"", &t[1..]))
            .collect();
        let more = match texts.len() {
            n if n > 3 => format!(" and {} more", n - 3),
            _ => String::new(),
        };
        notes.push(format!("its text isn't drawn: {}{more}", shown.join(", ")));
    }
    Ok((c.p, notes))
}

/// One instruction.
fn step(
    r: &mut Reader,
    c: &mut Canvas,
    pen: &mut Pen,
    op: u16,
    v2: bool,
    notes: &mut BTreeSet<String>,
) -> Result<(), String> {
    match op {
        0x00 | 0x1C | 0x1E | 0x17..=0x19 => {}
        0x01 => {
            region(r)?; // the clip region: everything is drawn
        }
        0x02 => pen.back_pat = r.pattern()?,
        0x03 | 0x05 | 0x08 | 0x0D | 0x15 | 0x16 => r.skip(2)?,
        0x04 => r.skip(1)?,
        0x06 | 0x0C => r.skip(4)?,
        0x07 => {
            let (h, v) = (r.i16()?, r.i16()?);
            pen.size = (v.max(0), h.max(0));
        }
        0x09 => pen.pen_pat = r.pattern()?,
        0x0A => pen.fill_pat = r.pattern()?,
        0x0B => {
            let (h, w) = (r.i16()?, r.i16()?);
            pen.oval_size = (w, h);
        }
        // Old-style colors, as QuickDraw's eight: black, white, and the
        // rest kept as black or white by their brightness.
        0x0E | 0x0F => {
            let v = r.u32()?;
            let rgb = match v {
                30 => [255, 255, 255],
                33 => [0, 0, 0],
                69 => [255, 255, 0],
                137 => [255, 0, 255],
                205 => [255, 0, 0],
                273 => [0, 255, 255],
                341 => [0, 255, 0],
                409 => [0, 0, 255],
                _ => [0, 0, 0],
            };
            if op == 0x0E {
                pen.fore = rgb;
            } else {
                pen.back = rgb;
            }
        }
        0x10 => r.skip(8)?,
        0x11 => r.skip(if v2 { 2 } else { 1 })?,
        0x12..=0x14 => {
            let pat = pixpat(r)?;
            notes.insert("a color pattern (drawn in black and white)".to_string());
            match op {
                0x12 => pen.back_pat = pat,
                0x13 => pen.pen_pat = pat,
                _ => pen.fill_pat = pat,
            }
        }
        0x1A => pen.fore = r.rgb()?,
        0x1B => pen.back = r.rgb()?,
        0x1D | 0x1F => r.skip(6)?,
        0x20 => {
            let a = r.point()?;
            let b = r.point()?;
            line(c, pen, a, b);
            pen.loc = b;
        }
        0x21 => {
            let b = r.point()?;
            line(c, pen, pen.loc, b);
            pen.loc = b;
        }
        0x22 => {
            let a = r.point()?;
            let (dh, dv) = (r.i8()?, r.i8()?);
            let b = (a.0 + dh, a.1 + dv);
            line(c, pen, a, b);
            pen.loc = b;
        }
        0x23 => {
            let (dh, dv) = (r.i8()?, r.i8()?);
            let b = (pen.loc.0 + dh, pen.loc.1 + dv);
            line(c, pen, pen.loc, b);
            pen.loc = b;
        }
        0x28..=0x2B => {
            // Where the text goes, then its length and characters.
            match op {
                0x28 => r.skip(4)?,
                0x29 | 0x2A => r.skip(1)?,
                _ => r.skip(2)?,
            }
            let n = usize::from(r.u8()?);
            let text = String::from_utf8_lossy(r.take(n)?).to_string();
            let text = text.trim();
            if !text.is_empty() {
                notes.insert(format!("\u{1}{text}"));
            }
        }
        0x24..=0x27 | 0x2C..=0x2F | 0x92..=0x97 | 0x9C..=0x9F | 0xA2..=0xAF => {
            let n = usize::from(r.u16()?);
            r.skip(n)?;
        }
        0x30..=0x3F => {
            let rect = if op < 0x38 { r.rect()? } else { pen.last_rect };
            pen.last_rect = rect;
            let v = verb(op);
            let inner = inset(rect, pen.size);
            draw_shape(c, pen, v, rect, |x, y| {
                v != Verb::Frame
                    || x < inner.left
                    || x >= inner.right
                    || y < inner.top
                    || y >= inner.bottom
            });
        }
        0x40..=0x4F => {
            let rect = if op < 0x48 { r.rect()? } else { pen.last_rrect };
            pen.last_rrect = rect;
            let v = verb(op);
            let oval = pen.oval_size;
            let inner = inset(rect, pen.size);
            let inner_oval = (oval.0 - 2 * pen.size.0, oval.1 - 2 * pen.size.1);
            draw_shape(c, pen, v, rect, |x, y| {
                in_rrect(rect, oval, x, y)
                    && (v != Verb::Frame || !in_rrect(inner, inner_oval, x, y))
            });
        }
        0x50..=0x5F => {
            let rect = if op < 0x58 { r.rect()? } else { pen.last_oval };
            pen.last_oval = rect;
            let v = verb(op);
            let inner = inset(rect, pen.size);
            draw_shape(c, pen, v, rect, |x, y| {
                in_oval(rect, x, y) && (v != Verb::Frame || !in_oval(inner, x, y))
            });
        }
        0x60..=0x6F => {
            let (rect, start, arc) = if op < 0x68 {
                (r.rect()?, r.i16()?, r.i16()?)
            } else {
                let (rect, ..) = pen.last_arc;
                (rect, r.i16()?, r.i16()?)
            };
            pen.last_arc = (rect, start, arc);
            let v = verb(op);
            let inner = inset(rect, pen.size);
            draw_shape(c, pen, v, rect, |x, y| {
                in_oval(rect, x, y)
                    && in_angle(rect, start, arc, x, y)
                    && (v != Verb::Frame || !in_oval(inner, x, y))
            });
        }
        0x70..=0x7F => {
            let points = if op < 0x78 {
                polygon(r)?
            } else {
                pen.last_poly.clone()
            };
            let v = verb(op);
            if v == Verb::Frame {
                for w in points.windows(2) {
                    line(c, pen, w[0], w[1]);
                }
            } else if points.len() > 2 {
                let b = bounds_of(&points);
                draw_shape(c, pen, v, b, |x, y| in_polygon(&points, x, y));
            }
            pen.last_poly = points;
        }
        0x80..=0x8F => {
            let reg = if op < 0x88 {
                region(r)?
            } else {
                match pen.last_region.clone() {
                    Some(reg) => reg,
                    None => return Ok(()),
                }
            };
            let v = verb(op);
            let b = reg.bounds;
            draw_shape(c, pen, v, b, |x, y| {
                reg.contains(x, y)
                    && (v != Verb::Frame
                        || !(reg.contains(x - 1, y)
                            && reg.contains(x + 1, y)
                            && reg.contains(x, y - 1)
                            && reg.contains(x, y + 1)))
            });
            pen.last_region = Some(reg);
        }
        0x90 | 0x91 | 0x98..=0x9B => bits(r, c, pen, op, notes)?,
        0xA0 => r.skip(2)?,
        0xA1 => {
            r.skip(2)?;
            let n = usize::from(r.u16()?);
            r.skip(n)?;
        }
        0xB0..=0xCF => {}
        0xD0..=0xFE => {
            let n = r.u32()? as usize;
            r.skip(n)?;
        }
        0x0C00 => r.skip(24)?,
        0x8200 => {
            let n = r.u32()? as usize;
            let data = r.take(n)?.to_vec();
            if let Err(why) = quicktime(&data, c, notes) {
                notes.insert(format!("a QuickTime picture ({why})"));
            }
        }
        0x8201 => {
            let n = r.u32()? as usize;
            r.skip(n)?;
            notes.insert("an uncompressed QuickTime picture".to_string());
        }
        0x0100..=0x01FF => r.skip(2)?,
        0x0200..=0x7FFF => r.skip(usize::from(op >> 8) * 2)?,
        0x8000..=0x80FF => {}
        0x8100..=0xFFFF => {
            let n = r.u32()? as usize;
            r.skip(n)?;
        }
        _ => {}
    }
    Ok(())
}

/// A pixel pattern: its kind and its black-and-white form, then, for a
/// color one, a pixel map and its pixels, or for a dithered one, a color.
fn pixpat(r: &mut Reader) -> Result<Pattern, String> {
    let kind = r.u16()?;
    let pat = r.pattern()?;
    match kind {
        1 => {
            let raw_row = r.u16()?;
            let row_bytes = usize::from(raw_row & 0x3FFF);
            let bounds = r.rect()?;
            let pm = pixmap_header(r)?;
            color_table(r)?;
            let height = bounds.height().max(0) as usize;
            unpack_rows(r, row_bytes, height, pm.pack_type, pm.pixel_size)?;
        }
        2 => r.skip(6)?,
        _ => {}
    }
    Ok(pat)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A version 2 picture of `w` by `h` with these instructions (each an
    /// opcode word and its data), then the end.
    fn v2(w: i16, h: i16, body: &[u8]) -> Vec<u8> {
        let mut b = vec![0, 0];
        for side in [0i16, 0, h, w] {
            b.extend(side.to_be_bytes());
        }
        b.extend([0x00, 0x11, 0x02, 0xFF, 0x0C, 0x00]);
        b.extend([0; 24]);
        b.extend(body);
        if b.len() % 2 == 1 {
            b.push(0);
        }
        b.extend([0x00, 0xFF]);
        b
    }

    fn px(p: &Pixels, x: usize, y: usize) -> [u8; 4] {
        let at = (y * p.width + x) * 4;
        p.rgba[at..at + 4].try_into().unwrap()
    }
    const BLACK: [u8; 4] = [0, 0, 0, 255];
    const CLEAR: [u8; 4] = [0, 0, 0, 0];

    fn rect(t: i16, l: i16, b: i16, r: i16) -> Vec<u8> {
        [t, l, b, r].iter().flat_map(|v| v.to_be_bytes()).collect()
    }

    /// A version 1 picture of 10 by 10, a black square at the top left,
    /// and a line of text.
    fn v1_with_text() -> Vec<u8> {
        let mut b = vec![0, 0];
        b.extend(rect(0, 0, 10, 10));
        b.extend([0x11, 0x01, 0x31]);
        b.extend(rect(0, 0, 5, 5));
        b.extend([0x28, 0, 8, 0, 2, 2, b'H', b'i']);
        b.push(0xFF);
        b
    }

    #[test]
    fn img_22_a_file_with_its_header_or_without() {
        let picture = v1_with_text();
        let mut file = vec![0u8; 512];
        // Some programs leave their own data in the header.
        file[..4].copy_from_slice(b"MyAp");
        file.extend(&picture);
        assert_eq!(start(&file), Some(512));
        assert_eq!(start(&picture), Some(0));
        assert_eq!(size(&file), Some((10, 10)));
        assert_eq!(crate::formats::kind(&file), Some("pict"));
        assert_eq!(crate::formats::kind(&picture), Some("pict"));
        // A version 2 picture, packed bits, with a header.
        let mut body = vec![0x00, 0x98, 0, 8];
        body.extend(rect(0, 0, 2, 16));
        body.extend(rect(0, 0, 2, 16));
        body.extend(rect(0, 0, 2, 16));
        body.extend([0, 0]);
        body.extend([4, 0x00, 0xFF, 0xFA, 0x00]);
        body.extend([2, 0xF9, 0xAA]);
        let mut file2 = vec![0u8; 512];
        file2.extend(v2(16, 2, &body));
        assert_eq!(crate::formats::size(&file2), Some((16, 2)));
        use xt_core::ImageCodec;
        let p = crate::Codec.decode(&file2).unwrap();
        assert_eq!((p.width, p.height, px(&p, 0, 0)), (16, 2, BLACK));
        let p = crate::Codec.decode(&file).unwrap();
        assert_eq!(px(&p, 1, 1), BLACK);
        // What isn't drawn is told, not dropped.
        assert_eq!(crate::Codec.notes(&file), ["its text isn't drawn: \"Hi\""]);
    }

    #[test]
    fn img_22_a_picture_in_a_mac_file_wrapper() {
        let mut data = vec![0u8; 512];
        data.extend(v1_with_text());
        let wrapped = xt_macfile::to_macbinary(&xt_macfile::MacFile {
            name: b"Square".to_vec(),
            file_type: *b"PICT",
            creator: *b"ttxt",
            data,
            rsrc: Vec::new(),
        });
        assert_eq!(start(&wrapped), None, "not read as a picture itself");
        assert_eq!(crate::formats::kind(&wrapped), Some("pict"));
        assert_eq!(crate::formats::size(&wrapped), Some((10, 10)));
        use xt_core::ImageCodec;
        let p = crate::Codec.decode(&wrapped).unwrap();
        assert_eq!(px(&p, 1, 1), BLACK);
    }

    #[test]
    fn img_22_other_files_are_not_taken_for_pictures() {
        let png = crate::encode_png(&Pixels::new(2, 2));
        assert_eq!(crate::formats::kind(&png), Some("png"));
        // The right version bytes but a frame that can't be drawn.
        let mut b = vec![0, 0];
        b.extend(rect(10, 10, 5, 5));
        b.extend([0x11, 0x01, 0xFF]);
        assert_eq!(start(&b), None);
        // A plausible frame but no version.
        let mut b = vec![0, 0];
        b.extend(rect(0, 0, 10, 10));
        b.extend([0x12, 0x34, 0xFF]);
        assert_eq!(start(&b), None);
        assert_eq!(crate::formats::kind(b"plain text, nothing more"), None);
        assert_eq!(crate::formats::kind(&[0u8; 600]), None);
    }

    #[test]
    fn mhc_19_rectangles_ovals_and_lines() {
        let mut body = vec![0x00, 0x31]; // paintRect
        body.extend(rect(2, 2, 6, 6));
        body.extend([0x00, 0x30]); // frameRect
        body.extend(rect(10, 10, 20, 20));
        body.extend([0x00, 0x51]); // paintOval
        body.extend(rect(0, 30, 10, 40));
        body.extend([0x00, 0x20, 0, 25, 0, 0, 0, 25, 0, 9]); // a line along y 25
        let (p, notes) = decode(&v2(48, 30, &body)).unwrap();
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(
            (px(&p, 3, 3), px(&p, 6, 3), px(&p, 1, 1)),
            (BLACK, CLEAR, CLEAR)
        );
        assert_eq!(
            (px(&p, 10, 15), px(&p, 15, 15), px(&p, 19, 19)),
            (BLACK, CLEAR, BLACK)
        );
        assert_eq!((px(&p, 35, 5), px(&p, 30, 0)), (BLACK, CLEAR));
        assert_eq!(
            (px(&p, 0, 25), px(&p, 9, 25), px(&p, 10, 25)),
            (BLACK, BLACK, CLEAR)
        );
    }

    #[test]
    fn mhc_19_a_packed_bitmap() {
        // PackBitsRect, a bitmap of 16 by 2 (rows of 8 bytes, so packed):
        // row 0 is 0xFF then zeros, row 1 all 0xAA.
        let mut body = vec![0x00, 0x98, 0, 8];
        body.extend(rect(0, 0, 2, 16));
        body.extend(rect(0, 0, 2, 16)); // source
        body.extend(rect(0, 0, 2, 16)); // destination
        body.extend([0, 0]); // srcCopy
        body.extend([4, 0x00, 0xFF, 0xFA, 0x00]); // FF, then 7 zeros
        body.extend([2, 0xF9, 0xAA]); // 8 times AA
        let (p, notes) = decode(&v2(16, 2, &body)).unwrap();
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!((px(&p, 0, 0), px(&p, 7, 0)), (BLACK, BLACK));
        assert_eq!(
            px(&p, 8, 0),
            [255, 255, 255, 255],
            "white, not clear: copied"
        );
        assert_eq!((px(&p, 0, 1), px(&p, 1, 1)), (BLACK, [255, 255, 255, 255]));
    }

    #[test]
    fn mhc_19_direct_pixels() {
        // DirectBitsRect, 2 by 1, 32 bits, rows of 8 bytes packed by
        // component (pack type 4, three components): red then blue.
        let mut body = vec![0x00, 0x9A, 0, 0, 0, 0xFF, 0x80, 8];
        body.extend(rect(0, 0, 1, 2));
        body.extend([0, 0, 0, 4]); // version, pack type 4
        body.extend([0; 12]); // pack size, resolutions
        body.extend([0, 16, 0, 32, 0, 3, 0, 8]); // direct, 32 bits, 3 components of 8
        body.extend([0; 12]);
        body.extend(rect(0, 0, 1, 2));
        body.extend(rect(0, 0, 1, 2));
        body.extend([0, 0]);
        // One row, 8 bytes unpacked: R R G G B B, padded: literal of 6.
        body.extend([7, 5, 0xFF, 0x00, 0x00, 0x00, 0x00, 0xFF]);
        let (p, _) = decode(&v2(2, 1, &body)).unwrap();
        assert_eq!(px(&p, 0, 0), [255, 0, 0, 255]);
        assert_eq!(px(&p, 1, 0), [0, 0, 255, 255]);
    }

    #[test]
    fn mhc_19_version_1_and_what_isnt_drawn() {
        // Version 1: one-byte opcodes. Text is noted, not drawn.
        let mut b = vec![0, 0];
        b.extend(rect(0, 0, 10, 10));
        b.extend([0x11, 0x01, 0x31]);
        b.extend(rect(0, 0, 5, 5));
        b.extend([0x28, 0, 8, 0, 2, 2, b'H', b'i']);
        b.push(0xFF);
        let (p, notes) = decode(&b).unwrap();
        assert_eq!(px(&p, 1, 1), BLACK);
        assert_eq!(notes, ["its text isn't drawn: \"Hi\""]);
        assert!(decode(&[0, 0, 0, 0, 0, 0, 0, 10, 0, 10, 0x12, 0x34]).is_err());
        assert!(decode(&b[..b.len() - 4])
            .unwrap_err()
            .contains("ends early"));
    }
}
