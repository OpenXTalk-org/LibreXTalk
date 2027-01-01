//! Painting in images with the paint tools, and an image's pixels as
//! `the imageData`, `the alphaData`, and `the maskData` (CLAUDE.md 5.20,
//! PNT-1 to PNT-12). What each tool paints is in `crate::paint`; this is
//! where it meets the objects: which image is painted, its settings, the
//! picture kept as a file, and undo.

use super::edit::{Picture, Step};
use super::*;
use crate::paint::{ImageCodec, Pixels, Playing, Settings, Tool};

/// The most pixels `crop` and `rotate` make an image of: a slip in a script
/// shouldn't ask for all the computer's memory.
/// What undo keeps of an image (`Picture`), in its order.
const PICTURE: [&str; 5] = ["text", "svgxml", "angle", "xtunturned", "filename"];
const MOST_PIXELS: f64 = 64_000_000.0;

impl Interpreter {
    /// Let the engine read and write picture files (IMG-1): `xt-image`'s
    /// `register` calls this. Without a codec, images show but can't be
    /// painted in, and their pixels can't be read.
    pub fn set_image_codec(&mut self, codec: Box<dyn ImageCodec>) {
        self.codec = Some(codec);
    }

    /// A stroke the person painted on the page (PNT-8): the mouse's path,
    /// in card coordinates. Gives whether it painted.
    pub fn paint_stroke(
        &mut self,
        card: &str,
        path: &[(f64, f64)],
        tool: Option<&str>,
        host: &mut dyn Host,
    ) -> Result<bool, XtError> {
        if !self.can_take_events() {
            return Err(XtError::new("A script is still running"));
        }
        let target = self.world.lookup_ref(card)?;
        if self.debug_holds_back(target) {
            return Ok(false);
        }
        // A polygon still open when another tool is chosen is painted with
        // the tool it was begun with (TL-11).
        if let Some(tool) = tool.filter(|t| *t == "polygon tool" && *t != self.tool) {
            let now = std::mem::replace(&mut self.tool, tool.to_string());
            let painted = self.paint_stroke(card, path, None, host);
            self.tool = now;
            return painted;
        }
        let card = self.world.lookup_ref(card)?;
        let Some(stack) = self.world.stack_of(card) else {
            return Ok(false);
        };
        // The stroke shown while the mouse was down is the one kept: the
        // same image and the same spray (PNT-15).
        let seed = self.paint_preview.take().map(|p| p.seed);
        if !self.is_painting(stack) {
            return Ok(false);
        }
        self.paint_with_tool(card, path, seed, true, host)
    }

    /// What the stroke so far would paint (PNT-15), for the page to show
    /// while the mouse is down: nothing is kept, and nothing is sent. The
    /// first call of a stroke takes the image's pixels; each one after
    /// paints the whole path again on them, so a shape follows the mouse
    /// and a freehand stroke grows, and answers only the part of the
    /// picture that changed since the last. `None` when nothing would be
    /// painted (no paint tool, no codec, a picture that can't be read).
    pub fn paint_preview(
        &mut self,
        card: &str,
        path: &[(f64, f64)],
    ) -> Result<Option<PreviewFrame>, XtError> {
        let (Some(tool), Some(&start)) = (self.paint_tool(), path.first()) else {
            return Ok(None);
        };
        if self.codec.is_none() || !self.can_take_events() {
            return Ok(None);
        }
        let card_id = self.world.lookup_ref(card)?;
        let Some(stack) = self.world.stack_of(card_id) else {
            return Ok(None);
        };
        if !self.is_painting(stack) {
            return Ok(None);
        }
        // The select tool shows what it moves (PNT-21); while it chooses,
        // the page draws the box by itself.
        let moving = tool.chooses();
        let chosen = self
            .paint_selection()
            .filter(|_| moving && self.in_selection(card_id, start));
        if moving && chosen.is_none() {
            return Ok(None);
        }
        let moved = chosen.map(|s| s.with_piece_at(s.moved(path)));
        let chosen = chosen.map(|s| s.image);
        // A new stroke: a press somewhere else, or on another card.
        let fresh = self
            .paint_preview
            .as_ref()
            .is_none_or(|p| p.card != card_id || p.start != start);
        if fresh {
            let at = (start.0.floor() as i64, start.1.floor() as i64);
            let image = chosen.or_else(|| self.paintable_at(card_id, at));
            let (rect, base) = match image {
                Some(id) => {
                    let [l, t, r, b] = self.rect_of(id).unwrap_or_default();
                    let Ok(pixels) = self.image_pixels(id) else {
                        self.paint_preview = None;
                        return Ok(None);
                    };
                    ([l, t, r - l, b - t], pixels)
                }
                None if tool == Tool::Bucket => return Ok(None),
                // A new image as large as the card, as the stroke will make.
                None => {
                    let [w, h] = self.stack_size(stack)?;
                    let (w, h) = (
                        w.parse::<f64>().unwrap_or(0.0),
                        h.parse::<f64>().unwrap_or(0.0),
                    );
                    (
                        [0.0, 0.0, w, h],
                        Pixels::new(w.max(0.0) as usize, h.max(0.0) as usize),
                    )
                }
            };
            let last = base.clone();
            self.paint_preview = Some(PaintPreview {
                card: card_id,
                start,
                image,
                rect,
                base,
                last,
                seed: self.next_random() | 1,
            });
        }
        let settings = {
            let p = self.paint_preview.as_ref().expect("made above");
            self.paint_settings(p.image)
        };
        let Some(p) = self.paint_preview.as_mut() else {
            return Ok(None);
        };
        let [left, top, _, _] = p.rect;
        let local: Vec<(f64, f64)> = path.iter().map(|&(x, y)| (x - left, y - top)).collect();
        let pixels = match moved {
            Some(moved) => moved,
            None => {
                let mut pixels = p.base.clone();
                let mut random = xorshift(p.seed);
                crate::paint::paint(&mut pixels, tool, &local, &settings, &mut random);
                pixels
            }
        };
        // Only what changed since the last frame crosses to the page; on
        // the first, the whole picture, so the page has all of it.
        let changed = if fresh {
            Some([0, 0, pixels.width, pixels.height])
        } else {
            changed_box(&p.last, &pixels)
        };
        let mut rgba = Vec::new();
        if let Some([x, y, w, h]) = changed {
            for row in y..y + h {
                let i = (row * pixels.width + x) * 4;
                rgba.extend_from_slice(&pixels.rgba[i..i + w * 4]);
            }
        }
        p.last = pixels;
        let image = p.image.and_then(|id| self.world.ref_string(id));
        let p = self.paint_preview.as_ref().expect("still there");
        Ok(Some(PreviewFrame {
            image,
            rect: p.rect,
            width: p.base.width,
            height: p.base.height,
            changed: changed.unwrap_or([0, 0, 0, 0]),
            rgba,
        }))
    }

    /// The image on top at a point of those whose `enablePainting` is true
    /// (PNT-1), if there is one. A button or field over it doesn't hide it
    /// (PNT-17), and its transparent pixels are where new paint goes, so
    /// they aren't seen through.
    fn paintable_at(&self, holder: ObjId, at: (i64, i64)) -> Option<ObjId> {
        let is = |id: ObjId, name: &str| self.world.get_prop(id, name).is_ok_and(|v| v != "false");
        let children = &self.world.get(holder)?.children;
        // Drawn from the first to the last, so the last one is on top.
        children.iter().rev().copied().find_map(|id| {
            let kind = self.world.get(id)?.kind;
            match kind {
                ObjKind::Image if is(id, "visible") && is(id, "enablePainting") => {
                    let [l, t, r, b] = self.rect_of(id)?;
                    let (x, y) = (at.0 as f64, at.1 as f64);
                    (x >= l && x < r && y >= t && y < b).then_some(id)
                }
                ObjKind::Group | ObjKind::Background if is(id, "visible") => {
                    self.paintable_at(id, at)
                }
                _ => None,
            }
        })
    }

    /// The paint tool chosen, if one that paints is (PNT-8).
    pub(super) fn paint_tool(&self) -> Option<Tool> {
        Tool::named(&self.tool)
    }

    /// Does the mouse paint in this stack's window (PNT-8)? As for the
    /// object tools: not in palettes and dialogs, and not when it can't be
    /// changed.
    pub(super) fn is_painting(&self, stack: ObjId) -> bool {
        self.paint_tool().is_some()
            && self.world.mode_of(stack) == "toplevel"
            && self
                .world
                .get_prop(stack, "cantModify")
                .map_or(true, |v| v != "true")
    }

    /// A stroke with the paint tool (PNT-8), along the mouse's path in card
    /// coordinates. It paints in the image under the press whose
    /// `enablePainting` is true (PNT-1); with none there, in a new image as
    /// large as the card, as OpenXTalk makes one (observed in OXT-Beyond,
    /// 2026-12-11), or, when `fit`, as large as the new paint (PNT-17): the
    /// person's own strokes, so that one image doesn't cover the card and
    /// take every stroke after it. What goes wrong is a warning, not an error, so a
    /// HyperCard stack that drags with a paint tool keeps running.
    pub(super) fn paint_with_tool(
        &mut self,
        card: ObjId,
        path: &[(f64, f64)],
        seed: Option<u64>,
        fit: bool,
        host: &mut dyn Host,
    ) -> Result<bool, XtError> {
        let (Some(tool), Some(&start)) = (self.paint_tool(), path.first()) else {
            return Ok(false);
        };
        if self.codec.is_none() {
            self.warn(
                "Painting needs the picture codec, which this program leaves out".to_string(),
                host,
            );
            return Ok(false);
        }
        if tool.chooses() {
            return self.select_paint(card, path, host);
        }
        let at = (start.0.floor() as i64, start.1.floor() as i64);
        let (image, made) = match self.paintable_at(card, at) {
            Some(id) => (id, false),
            // The bucket would fill the empty card, and its image would
            // take every stroke after it (PNT-18).
            None if fit && tool == Tool::Bucket => return Ok(false),
            None if fit => return self.paint_new_image(card, tool, path, seed),
            None => {
                let Some(stack) = self.world.stack_of(card) else {
                    return Ok(false);
                };
                let [w, h] = self.stack_size(stack)?;
                let parent = self.world.ref_string(card);
                let id = self.create_object(ObjKind::Image, "", parent)?;
                self.world.set_prop(id, "rect", &format!("0,0,{w},{h}"))?;
                (id, true)
            }
        };
        let mut pixels = match self.image_pixels(image) {
            Ok(p) => p,
            Err(e) => {
                if made {
                    let _ = self.world.set_aside(image);
                }
                self.warn(e.to_string(), host);
                return Ok(false);
            }
        };
        let [left, top, _, _] = self.rect_of(image).unwrap_or_default();
        let local: Vec<(f64, f64)> = path.iter().map(|&(x, y)| (x - left, y - top)).collect();
        let settings = self.paint_settings(Some(image));
        let seed = seed.unwrap_or_else(|| self.next_random() | 1);
        let mut random = xorshift(seed);
        crate::paint::paint(&mut pixels, tool, &local, &settings, &mut random);
        let before = self.picture_of(image);
        self.store_pixels(image, &pixels);
        let after = self.picture_of(image);
        // A new image goes away with `undo`; one painted in gets its
        // picture back (EDM-10).
        if made {
            self.record(Step::Created(vec![image]));
        } else {
            self.record(Step::Painted(image, before, after));
        }
        Ok(true)
    }

    /// What the select tool chose (PNT-21), while it still holds: the tool
    /// is the same, and nothing else changed the image's picture or size.
    fn paint_selection(&self) -> Option<&PaintSelection> {
        let s = self.selected_paint.as_ref()?;
        let bytes = |v: &Option<Value>| v.as_ref().map(|v| v.bytes().into_owned());
        let [l, t, r, b] = self.rect_of(s.image)?;
        let same = self.paint_tool().is_some_and(Tool::chooses)
            && ((r - l) as usize, (b - t) as usize) == (s.base.width, s.base.height)
            && bytes(&self.picture_of(s.image)[0]) == bytes(&s.picture);
        same.then_some(s)
    }

    /// The image it is in (SEL-19).
    pub(super) fn selected_image(&self) -> Option<ObjId> {
        Some(self.paint_selection()?.image)
    }

    /// Its box on the card: left, top, right, bottom.
    fn selection_box(&self) -> Option<[f64; 4]> {
        let s = self.paint_selection()?;
        let [left, top, _, _] = self.rect_of(s.image)?;
        let (x, y) = (left + s.at.0 as f64, top + s.at.1 as f64);
        Some([x, y, x + s.piece.width as f64, y + s.piece.height as f64])
    }

    /// The same, as the view gives it for a stack's window.
    pub(super) fn selection_rect(&self, stack: ObjId) -> Option<String> {
        let image = self.paint_selection()?.image;
        if self.world.stack_of(image) != Some(stack) {
            return None;
        }
        self.selection_box()
            .map(|[l, t, r, b]| format!("{l},{t},{r},{b}"))
    }

    /// The lasso's outline for that window, in pixels from the selection
    /// box's top left (PNT-28); `None` for the select tool's box.
    pub(super) fn selection_outline(&self, stack: ObjId) -> Option<String> {
        self.selection_rect(stack)?;
        self.paint_selection()?.outline.clone()
    }

    fn in_selection(&self, card: ObjId, (x, y): (f64, f64)) -> bool {
        let here = |s: &PaintSelection| self.world.stack_of(s.image) == self.world.stack_of(card);
        self.paint_selection().is_some_and(here)
            && self
                .selection_box()
                .is_some_and(|[l, t, r, b]| x >= l && x < r && y >= t && y < b)
    }

    /// A drag with the select tool (PNT-21): from inside what is chosen it
    /// moves it, and from anywhere else it chooses a box of the image there.
    /// The lasso (PNT-22) chooses what it is drawn around.
    /// A press alone, or one where there is no image, chooses nothing.
    fn select_paint(
        &mut self,
        card: ObjId,
        path: &[(f64, f64)],
        host: &mut dyn Host,
    ) -> Result<bool, XtError> {
        let (Some(&start), Some(&end)) = (path.first(), path.last()) else {
            return Ok(false);
        };
        if self.in_selection(card, start) {
            let at = self.paint_selection().map(|s| s.moved(path));
            return self.change_selection(|s| {
                let Some(at) = at.filter(|at| *at != s.at) else {
                    return false;
                };
                s.at = at;
                true
            });
        }
        self.selected_paint = None;
        let at = (start.0.floor() as i64, start.1.floor() as i64);
        let Some(image) = self.paintable_at(card, at) else {
            return Ok(false);
        };
        let pixels = match self.image_pixels(image) {
            Ok(p) => p,
            Err(e) => {
                self.warn(e.to_string(), host);
                return Ok(false);
            }
        };
        let [left, top, _, _] = self.rect_of(image).unwrap_or_default();
        // From one mouse place to the other, as far as the image goes.
        let side = |a: f64, b: f64, from: f64, most: usize| {
            let place = |v: f64| (v - from).round().clamp(0.0, most as f64) as usize;
            (place(a.min(b)), place(a.max(b)))
        };
        let lasso = self.paint_tool() == Some(Tool::Lasso);
        let (from, to) = if lasso {
            path.iter().fold((start, start), |(a, b), p| {
                ((a.0.min(p.0), a.1.min(p.1)), (b.0.max(p.0), b.1.max(p.1)))
            })
        } else {
            (start, end)
        };
        let (x1, x2) = side(from.0, to.0, left, pixels.width);
        let (y1, y2) = side(from.1, to.1, top, pixels.height);
        if x1 == x2 || y1 == y2 {
            return Ok(false);
        }
        // What the lasso goes around, closed from its end to its start.
        let inside = lasso.then(|| {
            let mut shape = Pixels::new(x2 - x1, y2 - y1);
            let here = |p: &(f64, f64)| (p.0 - left - x1 as f64, p.1 - top - y1 as f64);
            let corners: Vec<(f64, f64)> = path.iter().map(here).collect();
            crate::paint::fill_polygon(&mut shape, &corners, [255; 4]);
            shape
        });
        // As in HyperCard, the lasso then snaps inward: blank space that no
        // unbroken line of paint closes in is left out, so the selection
        // hugs what is drawn. With the Option key it keeps the whole shape
        // drawn, blank space too (PNT-28; Vaughan, "Using HyperCard", 1988,
        // pp. 233-234; Goodman, "The Complete HyperCard 2.0 Handbook",
        // pp. 201-202).
        let mask = inside.map(|mut shape| {
            if !self.modifiers.option {
                let blank = |x: usize, y: usize| crate::paint::is_blank(pixels.get(x1 + x, y1 + y));
                crate::paint::snap_inward(&mut shape, blank);
            }
            shape
        });
        // A lasso that closes in only blank space chooses nothing.
        let (x1, y1, mask) = match mask {
            Some(m) => match crate::paint::opaque_bounds(&m) {
                Some([mx1, my1, mx2, my2]) => {
                    (x1 + mx1, y1 + my1, Some(m.cropped(mx1, my1, mx2, my2)))
                }
                None => return Ok(false),
            },
            None => (x1, y1, None),
        };
        let (x2, y2) = match &mask {
            Some(m) => (x1 + m.width, y1 + m.height),
            None => (x2, y2),
        };
        let mut base = pixels;
        let mut piece = Pixels::new(x2 - x1, y2 - y1);
        for y in y1..y2 {
            for x in x1..x2 {
                if mask.as_ref().is_some_and(|s| s.get(x - x1, y - y1)[3] == 0) {
                    continue;
                }
                piece.set(x - x1, y - y1, base.get(x, y));
                base.set(x, y, [0; 4]);
            }
        }
        self.selected_paint = Some(PaintSelection {
            image,
            picture: self.picture_of(image)[0].clone(),
            base,
            piece,
            at: (x1 as i64, y1 as i64),
            outline: mask.as_ref().and_then(crate::paint::mask_outline),
            mask,
        });
        Ok(true)
    }

    /// Change the chosen piece, and keep the image with it so; `undo` takes
    /// it back. `change` says whether there is anything to keep.
    fn change_selection(
        &mut self,
        change: impl FnOnce(&mut PaintSelection) -> bool,
    ) -> Result<bool, XtError> {
        if self.paint_selection().is_none() {
            return Ok(false);
        }
        let Some(mut s) = self.selected_paint.take() else {
            return Ok(false);
        };
        let changed = change(&mut s);
        if changed {
            let before = self.picture_of(s.image);
            self.store_pixels(s.image, &s.with_piece_at(s.at));
            let after = self.picture_of(s.image);
            s.picture = after[0].clone();
            self.record(Step::Painted(s.image, before, after));
        }
        self.selected_paint = Some(s);
        Ok(changed)
    }

    /// `flip` and `rotate` with no image named turn what the select tool
    /// chose, about its center. Gives whether there was anything.
    pub(super) fn turn_selection(&mut self, how: &str) -> Result<bool, XtError> {
        let degrees = how.trim().parse::<f64>().ok().filter(|d| d.is_finite());
        self.change_selection(|s| {
            let old = &s.piece;
            let new = match (how, degrees) {
                ("horizontal" | "vertical", _) => old.flipped(how == "horizontal"),
                (_, Some(degrees)) => old.turned(degrees, old.turned_size(degrees)),
                _ => return false,
            };
            let shift = |old: usize, new: usize| (old as i64 - new as i64).div_euclid(2);
            s.at.0 += shift(old.width, new.width);
            s.at.1 += shift(old.height, new.height);
            s.piece = new;
            // The lasso's shape turns with what it holds (PNT-28).
            if let Some(mask) = s.mask.take() {
                let turned = match (how, degrees) {
                    ("horizontal" | "vertical", _) => mask.flipped(how == "horizontal"),
                    (_, Some(degrees)) => mask.turned(degrees, mask.turned_size(degrees)),
                    _ => mask,
                };
                s.outline = crate::paint::mask_outline(&turned);
                s.mask = Some(turned);
            }
            true
        })
    }

    /// The Delete key clears what the select tool chose (PNT-21). Gives
    /// whether there was anything.
    pub(super) fn clear_selection(&mut self, card: ObjId) -> Result<bool, XtError> {
        let Some(stack) = self.world.stack_of(card) else {
            return Ok(false);
        };
        if !self.is_painting(stack) || self.selection_rect(stack).is_none() {
            return Ok(false);
        }
        self.change_selection(|s| {
            s.piece = Pixels::new(s.piece.width, s.piece.height);
            true
        })?;
        self.selected_paint = None;
        Ok(true)
    }

    /// A stroke pressed where there is no image (PNT-17, maintainer,
    /// 2026-12-19): it is painted on clear pixels as large as the card, as
    /// it showed while the mouse was down, and then kept in a new image that
    /// fits the paint, with a margin on every side. No paint, such as the
    /// eraser's, makes no image.
    fn paint_new_image(
        &mut self,
        card: ObjId,
        tool: Tool,
        path: &[(f64, f64)],
        seed: Option<u64>,
    ) -> Result<bool, XtError> {
        const MARGIN: usize = 4;
        let Some(stack) = self.world.stack_of(card) else {
            return Ok(false);
        };
        let [w, h] = self.stack_size(stack)?;
        let side = |v: &str| v.parse::<f64>().unwrap_or(0.0).max(0.0) as usize;
        let clear = Pixels::new(side(&w), side(&h));
        let mut painted = clear.clone();
        let settings = self.paint_settings(None);
        let seed = seed.unwrap_or_else(|| self.next_random() | 1);
        crate::paint::paint(&mut painted, tool, path, &settings, &mut xorshift(seed));
        let Some([x, y, w, h]) = changed_box(&clear, &painted) else {
            return Ok(false);
        };
        let mut pixels = Pixels::new(w + 2 * MARGIN, h + 2 * MARGIN);
        for row in 0..h {
            for col in 0..w {
                pixels.set(col + MARGIN, row + MARGIN, painted.get(x + col, y + row));
            }
        }
        let parent = self.world.ref_string(card);
        let image = self.create_object(ObjKind::Image, "", parent)?;
        let (left, top) = (x as i64 - MARGIN as i64, y as i64 - MARGIN as i64);
        let (right, bottom) = (left + pixels.width as i64, top + pixels.height as i64);
        self.world
            .set_prop(image, "rect", &format!("{left},{top},{right},{bottom}"))?;
        self.store_pixels(image, &pixels);
        self.record(Step::Created(vec![image]));
        Ok(true)
    }

    /// The picture a brush, an eraser, or a spray is (PNT-23), as its file
    /// and its middle, counted from 1: one of the pack's, 1 to 36, or the
    /// image with that id. An image whose hotSpot is still 1,1 has its own
    /// middle there.
    fn brush_picture(&self, owner: ObjId, number: i64) -> Option<(Vec<u8>, String)> {
        if let Some(p) = self.pictures.get(PictureKind::Brush, number) {
            return Some((p.bytes.clone(), p.spot.clone()));
        }
        // Ids start at 1 here, so the brushes' numbers are never images.
        let image = Some(number).filter(|n| *n > 36)?;
        let image = self.image_by_id(owner, image)?;
        let bytes = self
            .world
            .get(image)?
            .props
            .get("text")?
            .bytes()
            .into_owned();
        let mut spot = self.world.get_prop(image, "hotspot").ok()?;
        if spot == "1,1" {
            let (w, h) = crate::turned::size_in_file(&bytes)?;
            spot = format!("{},{}", (w / 2.0).ceil(), (h / 2.0).ceil());
        }
        Some((bytes, spot))
    }

    /// The `brush`, `eraser`, or `spray` as set, and its default.
    fn brush_number(&self, setting: &str) -> (i64, i64) {
        let number = |text: &str| text.trim().parse::<f64>().unwrap_or(0.0) as i64;
        let usual = number(paint_setting(setting).map_or("", |s| s.1));
        let set = self.hints.get(setting).map(|v| number(v));
        (set.unwrap_or(usual), usual)
    }

    /// The pixels a brush covers around the mouse: all that aren't clear,
    /// whatever their color, as in OpenXTalk. Images larger than 256 pixels
    /// aren't brushes, which keeps painting quick.
    fn brush_pixels(&self, owner: ObjId, number: i64) -> Option<Vec<(i64, i64)>> {
        let (bytes, spot) = self.brush_picture(owner, number)?;
        let picture = self.codec.as_ref()?.frame(&bytes, 0).ok()?;
        if picture.width > 256 || picture.height > 256 {
            return None;
        }
        let (x, y) = spot.split_once(',')?;
        let (x, y): (i64, i64) = (x.parse().ok()?, y.parse().ok()?);
        let covered: Vec<(i64, i64)> = (0..picture.height as i64)
            .flat_map(|py| (0..picture.width as i64).map(move |px| (px, py)))
            .filter(|&(px, py)| picture.get(px as usize, py as usize)[3] >= 128)
            .map(|(px, py)| (px + 1 - x, py + 1 - y))
            .collect();
        (!covered.is_empty()).then_some(covered)
    }

    /// A tonal brush's pixels and how much each covers (PNT-29): an image
    /// with that id, by its alpha, or by its grays when it has no part-clear
    /// pixel (white paints nothing, black all); else libreXTalk's own tonal
    /// brushes, 210001 to 210012. MetaCard's 1 to 36 are never tonal.
    fn brush_tones(&self, owner: ObjId, number: i64) -> Option<Vec<(i64, i64, f32)>> {
        if number <= 36 {
            return None;
        }
        if let Some((bytes, spot)) = self.brush_picture(owner, number) {
            let picture = self.codec.as_ref()?.frame(&bytes, 0).ok()?;
            if picture.width > 256 || picture.height > 256 {
                return None;
            }
            let (x, y) = spot.split_once(',')?;
            let (sx, sy): (i64, i64) = (x.parse().ok()?, y.parse().ok()?);
            let pixels: Vec<[u8; 4]> = (0..picture.height)
                .flat_map(|py| (0..picture.width).map(move |px| (px, py)))
                .map(|(px, py)| picture.get(px, py))
                .collect();
            let by_alpha = pixels.iter().any(|c| c[3] > 0 && c[3] < 255);
            let tones: Vec<(i64, i64, f32)> = pixels
                .iter()
                .enumerate()
                .filter_map(|(i, c)| {
                    let alpha = c[3] as f32 / 255.0;
                    let dark = 1.0
                        - (0.299 * c[0] as f32 + 0.587 * c[1] as f32 + 0.114 * c[2] as f32) / 255.0;
                    let cover = if by_alpha { alpha } else { alpha * dark };
                    let (px, py) = ((i % picture.width) as i64, (i / picture.width) as i64);
                    (cover > 0.0).then_some((px + 1 - sx, py + 1 - sy, cover))
                })
                .collect();
            return (!tones.is_empty()).then_some(tones);
        }
        crate::tonal::brush(number).map(|t| t.offsets())
    }

    /// Brush `number` as SVG (PNT-32): its pixels in `color` (any color
    /// the engine reads; black if empty), each as covered as the brush
    /// covers it, in a box as large as the brush.
    pub(super) fn brush_svg(&self, number: i64, color: &str) -> Option<String> {
        let owner = self.world.current_card?;
        let tones = match self.brush_tones(owner, number) {
            Some(t) => t,
            None => self
                .brush_pixels(owner, number)
                .or_else(|| {
                    (1..=36)
                        .contains(&number)
                        .then(|| crate::paint::own_brush_offsets(number))
                })?
                .into_iter()
                .map(|(x, y)| (x, y, 1.0))
                .collect(),
        };
        let left = tones.iter().map(|t| t.0).min()?;
        let top = tones.iter().map(|t| t.1).min()?;
        let w = tones.iter().map(|t| t.0).max()? - left + 1;
        let h = tones.iter().map(|t| t.1).max()? - top + 1;
        let fill = match crate::color::parse(color).ok().flatten() {
            Some(c) => {
                let ch = |v: f64| crate::color::Color::channel(v, 255);
                format!("rgb({},{},{})", ch(c.r), ch(c.g), ch(c.b))
            }
            None => "black".to_string(),
        };
        // One path for each of 16 steps of cover, so a picture of 32 by 32
        // stays small.
        let mut steps: Vec<String> = vec![String::new(); 16];
        for &(x, y, c) in &tones {
            let step = ((c * 15.0).round() as usize).min(15);
            if c > 0.0 {
                steps[step.max(1)].push_str(&format!("M{} {}h1v1h-1z", x - left, y - top));
            }
        }
        let mut svg = format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {w} {h}' shape-rendering='crispEdges'>");
        for (i, d) in steps.iter().enumerate().filter(|(_, d)| !d.is_empty()) {
            svg.push_str(&format!(
                "<path fill='{fill}' fill-opacity='{:.2}' d='{d}'/>",
                i as f64 / 15.0
            ));
        }
        svg.push_str("</svg>");
        Some(svg)
    }

    /// The pixels of pattern `number` (PNT-30, as PAT-5 finds it): an
    /// image of the stack with that id, MetaCard's pattern by number, or
    /// another stack's image.
    fn pattern_pixels(&self, owner: ObjId, number: i64) -> Option<Pixels> {
        let stack = self.world.stack_of(owner);
        let own = self.world.find_by_id(ObjKind::Image, number, stack);
        if let (None, Some(picture)) = (own, self.pictures.get(PictureKind::Pattern, number)) {
            return self.codec.as_ref()?.frame(&picture.bytes, 0).ok();
        }
        let image = own.or_else(|| self.image_by_id(owner, number))?;
        self.image_pixels(image).ok()
    }

    /// The brush or eraser in use as a cursor for the backend (PNT-23), as
    /// MetaCard shows it, so the person sees what a stroke covers. The
    /// spray can, the paint bucket, and the browse tool's hand are named
    /// instead, and the backend draws them from OXTide's icons (TL-15,
    /// maintainer 2026-12-22); the hand only on the development page, as a
    /// standalone keeps the arrow OpenXTalk shows.
    pub(super) fn tool_cursor(&self, card: ObjId) -> Option<Value> {
        if self.tool == "browse tool" {
            return Some(Value::from("browse"));
        }
        let setting = match Tool::named(&self.tool)? {
            Tool::Brush => "brush",
            Tool::Eraser => "eraser",
            Tool::Spray => return Some(Value::from("spray")),
            Tool::Bucket => return Some(Value::from("bucket")),
            _ => return None,
        };
        let (number, usual) = self.brush_number(setting);
        let (bytes, spot) = self
            .brush_picture(card, number)
            .or_else(|| self.brush_picture(card, usual))?;
        let mut picture = Array::new();
        picture.set("src", Value::from(data_url(&bytes)?));
        picture.set("hotSpot", Value::from(spot));
        Some(Value::from(picture))
    }

    /// The settings a stroke is painted with (PNT-4 to PNT-7): HyperCard's
    /// global ones, and the image's own `drawCentered`, `brushMultiples`,
    /// and `brushMirrors`. Draw Centered and Draw Multiple are on when
    /// either the image's or the global one is.
    fn paint_settings(&self, image: Option<ObjId>) -> Settings {
        let global = |name: &str| {
            let written = paint_setting(name).map_or("", |s| s.1);
            self.hints
                .get(&name.to_lowercase())
                .cloned()
                .unwrap_or_else(|| written.to_string())
        };
        // A stroke that will make a new image has none of its own yet.
        let own = |name: &str| {
            image
                .and_then(|id| self.world.get_prop(id, name).ok())
                .unwrap_or_default()
        };
        let color = |name: &str| {
            let c = crate::color::parse(&global(name)).ok().flatten();
            c.map_or([0, 0, 0, 255], |c| {
                let ch = |v: f64| crate::color::Color::channel(v, 255) as u8;
                [ch(c.r), ch(c.g), ch(c.b), 255]
            })
        };
        let num = |name: &str| global(name).trim().parse::<f64>().unwrap_or(0.0);
        let on = |text: String| text.eq_ignore_ascii_case("true");
        let owner = image.or(self.world.current_card);
        // One that is neither a brush nor an image paints as the tool's
        // default one.
        let shape = |name: &str| {
            let (number, usual) = self.brush_number(name);
            self.brush_pixels(owner?, number)
                .or_else(|| self.brush_pixels(owner?, usual))
        };
        let own_set = |name: &str| match self.brush_number(name) {
            (n @ 1..=36, _) => n,
            (_, usual) => usual,
        };
        let tones = |name: &str| self.brush_tones(owner?, self.brush_number(name).0);
        let pattern = |name: &str| {
            let n = global(name).trim().parse::<f64>().ok()?;
            self.pattern_pixels(owner?, n as i64)
        };
        // PNT-31: Shift turns a line to the nearest of `the slices` angles.
        let slices = self.modifiers.shift.then(|| num("slices").max(2.0) as u32);
        Settings {
            shapes: [shape("brush"), shape("eraser"), shape("spray")],
            tones: [tones("brush"), tones("eraser"), tones("spray")],
            brush_pattern: pattern("brushPattern"),
            pen_pattern: pattern("penPattern"),
            slices,
            pen: color("penColor"),
            brush_color: color("brushColor"),
            line_size: num("lineSize") as i64,
            brush: own_set("brush"),
            eraser: own_set("eraser"),
            spray: own_set("spray"),
            filled: on(global("filled")),
            poly_sides: num("polySides") as usize,
            round_radius: num("roundRadius"),
            centered: on(own("drawCentered")) || on(global("centered")),
            multiple: on(own("brushMultiples")) || on(global("multiple")),
            multi_space: num("multiSpace"),
            mirrors: own("brushMirrors").trim().parse().unwrap_or(0),
            hardness: (num("brushHardness") / 100.0).clamp(0.0, 1.0),
            spacing: num("brushSpacing").clamp(1.0, 200.0),
            opacity: (num("brushOpacity") / 100.0).clamp(0.0, 1.0),
        }
    }

    /// The image's picture as it is shown: decoded from its file, at the
    /// size of its rect (IMG-3). An empty image is transparent pixels.
    pub(super) fn image_pixels(&self, image: ObjId) -> Result<Pixels, XtError> {
        self.pixels_at(image, None)
    }

    /// The same at a frame counted from 0 (IMG-20), not the one it is at.
    fn pixels_at(&self, image: ObjId, frame: Option<usize>) -> Result<Pixels, XtError> {
        let [l, t, r, b] = self.rect_of(image).unwrap_or_default();
        let (w, h) = ((r - l).max(0.0) as usize, (b - t).max(0.0) as usize);
        let props = &self
            .world
            .get(image)
            .ok_or_else(|| XtError::new("No such image"))?
            .props;
        let bytes = props
            .get("text")
            .map(|v| v.bytes().into_owned())
            .unwrap_or_default();
        if bytes.is_empty() {
            let svg = props.get("svgxml").is_some_and(|v| !v.text().is_empty());
            if svg {
                return Err(XtError::new(
                    "This image's SVG hasn't been drawn as pixels yet, so it can't be painted in or read",
                ));
            }
            return Ok(Pixels::new(w, h));
        }
        if crate::drawing::is_drawing(&bytes) {
            return Err(XtError::new(
                "A drawing's pixels can't be read or painted in yet",
            ));
        }
        let codec = self.codec.as_ref().ok_or_else(|| {
            XtError::new("Reading pixels needs the picture codec, which this program leaves out")
        })?;
        // A moving picture's pixels are those of the frame it is at.
        let at = frame.unwrap_or_else(|| self.playing(image).map_or(0, |p| p.from));
        let picture = codec.frame(&bytes, at).map_err(XtError::new)?;
        let quality = self.resize_quality(image);
        Ok(match self.world.turn_of(image) {
            Some(turn) if w > 0 && h > 0 => turn.show(&picture, (w, h), &quality),
            _ => picture.scaled(w, h, &quality),
        })
    }

    /// `crop` (IMG-9) and a handle dragged with Option (EDM-14): give an
    /// image a new rect without scaling its picture. Pixels outside it are
    /// cut off; where it is larger there are clear ones to paint on.
    pub(super) fn crop_image(&mut self, image: ObjId, rect: [f64; 4]) -> Result<(), XtError> {
        let to = rect.map(f64::round);
        let (w, h) = (to[2] - to[0], to[3] - to[1]);
        // Not `w < 1.0 || ...`: this way "nan" is refused too.
        if !(w >= 1.0 && h >= 1.0 && w * h <= MOST_PIXELS) {
            return Err(XtError::new(format!(
                "crop: an image can't be {w} by {h} pixels"
            )));
        }
        let from = self.rect_of(image).unwrap_or_default();
        if let Some(old) = self.own_pixels(image, "crop")? {
            let mut new = Pixels::new(w as usize, h as usize);
            let (dx, dy) = ((to[0] - from[0]) as i64, (to[1] - from[1]) as i64);
            for y in 0..new.height {
                for x in 0..new.width {
                    let (ox, oy) = (x as i64 + dx, y as i64 + dy);
                    if (0..old.width as i64).contains(&ox) && (0..old.height as i64).contains(&oy) {
                        new.set(x, y, old.get(ox as usize, oy as usize));
                    }
                }
            }
            self.store_pixels(image, &new);
        }
        let [l, t, r, b] = to;
        self.world
            .set_prop(image, "rect", &format!("{l},{t},{r},{b}"))?;
        Ok(())
    }

    /// The pixels `crop`, `flip`, and `rotate` change; `None` for an image
    /// with no picture, which has nothing to change. One that only shows a
    /// file has no pixels of its own.
    fn own_pixels(&self, image: ObjId, command: &str) -> Result<Option<Pixels>, XtError> {
        let has = |name: &str| {
            let value = self.world.get(image).and_then(|o| o.props.get(name));
            value.is_some_and(|v| !v.bytes().is_empty())
        };
        if has("text") || has("svgxml") {
            return self.image_pixels(image).map(Some);
        }
        if has("filename") {
            return Err(XtError::new(format!(
                "{command}: this image shows a file; use embed to keep its picture in the stack first"
            )));
        }
        Ok(None)
    }

    /// `flip <image> horizontal|vertical` (IMG-10).
    pub(super) fn flip_image(&mut self, image: ObjId, side_to_side: bool) -> Result<(), XtError> {
        if let Some(old) = self.own_pixels(image, "flip")? {
            self.store_pixels(image, &old.flipped(side_to_side));
        }
        Ok(())
    }

    /// `rotate <image> by <degrees>` (IMG-11), counterclockwise: the image
    /// grows around its center to hold the turned picture, or, when its
    /// location is locked, keeps its rect and cuts it off.
    pub(super) fn rotate_image(&mut self, image: ObjId, degrees: f64) -> Result<(), XtError> {
        let Some(old) = self.own_pixels(image, "rotate")? else {
            return Ok(());
        };
        if self.is_on(image, "lockLocation") {
            let turned = old.turned(degrees, (old.width, old.height));
            self.store_pixels(image, &turned);
            return Ok(());
        }
        let (w, h) = old.turned_size(degrees);
        if w as f64 * h as f64 > MOST_PIXELS {
            return Err(XtError::new(format!(
                "rotate: an image can't be {w} by {h} pixels"
            )));
        }
        let [l, t, r, b] = self.rect_of(image).unwrap_or_default();
        let left = ((l + r - w as f64) / 2.0).round();
        let top = ((t + b - h as f64) / 2.0).round();
        let (right, bottom) = (left + w as f64, top + h as f64);
        self.store_pixels(image, &old.turned(degrees, (w, h)));
        self.world
            .set_prop(image, "rect", &format!("{left},{top},{right},{bottom}"))?;
        Ok(())
    }

    /// Keep painted pixels as the image's picture: a PNG, the smallest
    /// form that keeps them (IMG-2). Its SVG, if it had one, no longer
    /// matches, so it goes (PNT-3).
    pub(super) fn store_pixels(&mut self, image: ObjId, pixels: &Pixels) {
        let Some(codec) = self.codec.as_ref() else {
            return;
        };
        let png = codec.encode_png(pixels);
        if let Some(obj) = self.world.get_mut(image) {
            obj.props.insert("text".to_string(), Value::from(png));
            obj.props.remove("svgxml");
            // MED-6: painted pixels are embedded, so it is linked no more.
            obj.props.remove("filename");
            // The pixels are those shown, so they are turned already.
            obj.forget_turn();
        }
    }

    /// The image's picture file, SVG, angle, and link (MED-6), for undo.
    pub(super) fn picture_of(&self, image: ObjId) -> Picture {
        let props = self.world.get(image).map(|o| &o.props);
        PICTURE.map(|key| props.and_then(|p| p.get(key).cloned()))
    }

    pub(super) fn set_picture(&mut self, image: ObjId, picture: &Picture) {
        if let Some(obj) = self.world.get_mut(image) {
            for (key, value) in PICTURE.iter().zip(picture) {
                match value {
                    Some(v) => obj.props.insert(key.to_string(), v.clone()),
                    None => obj.props.remove(*key),
                };
            }
        }
    }

    /// `the imageData`, `the alphaData`, or `the maskData` of an image
    /// (IMG-3), as OpenXTalk gives them: 4 bytes a pixel, a zero byte and
    /// then red, green, and blue; 1 byte a pixel of alpha; or 1 byte a
    /// pixel, 255 where it isn't fully transparent and 0 where it is.
    pub(super) fn pixel_data(&self, image: ObjId, name: &str) -> Result<Value, XtError> {
        Ok(data_of(&self.image_pixels(image)?, name))
    }

    /// An image's `resizeQuality` (IMG-16): `normal`, `good`, or `best`.
    pub(super) fn resize_quality(&self, image: ObjId) -> String {
        let set = self.world.get_prop(image, "resizequality");
        set.ok()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "normal".to_string())
    }

    /// The `paintCompression` of an image (IMG-17): its picture's format,
    /// and `rle` for an empty one, as OpenXTalk says.
    pub(super) fn paint_compression(&self, image: ObjId) -> &'static str {
        let [text, svg, ..] = self.picture_of(image);
        let full = |v: Option<Value>| v.filter(|v| !v.bytes().is_empty());
        let Some(text) = full(text) else {
            return if full(svg).is_some() { "svg" } else { "rle" };
        };
        let mime = crate::base64::image_type(&text.bytes()).unwrap_or_default();
        match mime.strip_prefix("image/") {
            Some("svg+xml") => "svg",
            Some(kind) => kind,
            None => "rle",
        }
    }

    /// How an image's picture plays (IMG-15), if it has more than one frame.
    fn playing(&self, image: ObjId) -> Option<Playing> {
        let props = &self.world.get(image)?.props;
        let codec = self.codec.as_ref()?;
        let (delays, _) = codec.frames(&props.get("text")?.bytes())?;
        if delays.len() < 2 {
            return None;
        }
        let number = |key: &str| props.get(key).and_then(|v| v.text().parse::<i64>().ok());
        let from = number("currentframe").unwrap_or(1);
        let text = |key: &str| props.get(key).map(|v| v.text().to_string());
        let rate = text("playrate").and_then(|r| r.parse().ok());
        let delays = paced(
            delays,
            &text("framedurations").unwrap_or_default(),
            rate.unwrap_or(1.0),
        );
        Some(Playing {
            from: from.clamp(1, delays.len() as i64) as usize - 1,
            delays,
            // Until a script sets it, any GIF goes on, whatever its file
            // says, as in OpenXTalk (observed in OXT-Beyond, 2026-12-19).
            repeat: number("repeatcount").unwrap_or(-1),
            palindrome: props
                .get("palindromeframes")
                .is_some_and(|v| v.text().eq_ignore_ascii_case("true")),
        })
    }

    /// The frame an image is at now, from 0. The page plays the picture by
    /// itself, so this is worked out from the time.
    fn frame_now(&mut self, image: ObjId, playing: &Playing, host: &mut dyn Host) -> usize {
        let now = host.now();
        let since = *self.playing_since.entry(image).or_insert(now);
        playing.at(now.saturating_sub(since).as_millis() as u64)
    }

    /// `the frameCount`, `the currentFrame`, and `the repeatCount` of an
    /// image (IMG-15).
    pub(super) fn frame_prop(&mut self, image: ObjId, name: &str, host: &mut dyn Host) -> i64 {
        let playing = self.playing(image);
        match (name, playing) {
            ("framecount", playing) => playing.map_or(0, |p| p.delays.len() as i64),
            ("currentframe", Some(p)) => self.frame_now(image, &p, host) as i64 + 1,
            ("currentframe", None) => 1,
            (_, Some(p)) => p.repeat,
            (_, None) => {
                let set = self.world.get_prop(image, "repeatcount");
                set.ok().and_then(|v| v.parse().ok()).unwrap_or(0)
            }
        }
    }

    /// Set how an image's moving picture plays (IMG-15). It goes on from the
    /// frame it is at, or the one given.
    pub(super) fn set_frame_prop(
        &mut self,
        image: ObjId,
        name: &str,
        value: &str,
        host: &mut dyn Host,
    ) -> Result<(), XtError> {
        if name == "framecount" {
            return Err(XtError::new(
                "The frameCount can't be set: it is how many frames the picture has",
            ));
        }
        let playing = self.playing(image);
        let now = playing.as_ref().map(|p| self.frame_now(image, p, host) + 1);
        let mut frame = now.map(|n| n as i64);
        if name == "palindromeframes" {
            self.world.set_prop(image, name, value)?;
        } else {
            let number = value.trim().parse::<f64>().ok().filter(|n| n.is_finite());
            let number = number.ok_or_else(|| {
                let word = if name == "currentframe" {
                    "currentFrame"
                } else {
                    "repeatCount"
                };
                XtError::new(format!("The {word} is a whole number, not \"{value}\""))
            })?;
            let number = number.round() as i64;
            if name == "currentframe" {
                // Past either end is that end, as in OpenXTalk. Without a
                // moving picture, nothing happens.
                let Some(p) = &playing else {
                    return Ok(());
                };
                frame = Some(number.clamp(1, p.delays.len() as i64));
            } else {
                self.world.set_prop(image, name, &number.to_string())?;
            }
        }
        if let Some(frame) = frame {
            self.world
                .set_prop(image, "currentframe", &frame.to_string())?;
            self.playing_since.insert(image, host.now());
        }
        Ok(())
    }

    /// A picture no browser draws (a QuickDraw picture, BMP, or the
    /// portable formats) as a PNG to show (IMG-22): the image keeps its own
    /// bytes, as IMG-1 says. Made once per picture: the view is asked for
    /// often.
    pub(super) fn shown_as_png(&self, image: ObjId, bytes: &[u8]) -> Option<Rc<Bytes>> {
        use std::hash::{Hash, Hasher};
        let codec = self.codec.as_ref()?;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        bytes.hash(&mut hasher);
        let key = hasher.finish();
        if let Some((made, src)) = self.shown_png.borrow().get(&image) {
            if *made == key {
                return src.clone();
            }
        }
        let src = codec
            .decode(bytes)
            .ok()
            .map(|p| Rc::new(Bytes::new(codec.encode_png(&p))));
        self.shown_png
            .borrow_mut()
            .insert(image, (key, src.clone()));
        src
    }

    /// TWO-1: an image's picture as `painter` shows it, which is the image or
    /// a button it is the icon of: where the image's `followColors` is true
    /// and the picture is only pure black and white, black in the painter's
    /// foreColor and white in its backColor. `None` shows it as it is.
    pub(super) fn in_colors_of(
        &self,
        painter: ObjId,
        image: ObjId,
        picture: &Rc<Bytes>,
        look: &Look,
    ) -> Option<Rc<Bytes>> {
        use std::hash::{Hash, Hasher};
        let follows = self.world.get(image)?.props.get("followcolors")?;
        if !follows.text().eq_ignore_ascii_case("true") {
            return None;
        }
        let color = |id: ObjId, prop: &str| {
            let text = self.color_for(id, prop, look).ok()?;
            crate::color::parse(&text).ok().flatten()
        };
        let fore = color(painter, "forecolor")?;
        // Inside a button whose face isn't drawn, white is what is under it:
        // the card's color, not the face's.
        let face = self.world.inherited_color(painter, "backcolor").ok()?;
        let clear = self.world.get_prop(painter, "opaque").ok()? == "false";
        let under = self.world.get(painter)?.parent;
        let paper = match under {
            Some(owner) if painter != image && clear && face.is_none() => owner,
            _ => painter,
        };
        let back = color(paper, "backcolor")?;
        let (fore, back) = (fore.to_hex(), back.to_hex());
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (picture.as_bytes(), &fore, &back).hash(&mut hasher);
        let key = hasher.finish();
        if let Some((made, src)) = self.two_color.borrow().get(&(painter, image)) {
            if *made == key {
                return src.clone();
            }
        }
        let src = self
            .in_two_colors(picture.as_bytes(), &fore, &back)
            .map(|b| Rc::new(Bytes::new(b)));
        self.two_color
            .borrow_mut()
            .insert((painter, image), (key, src.clone()));
        src
    }

    fn in_two_colors(&self, picture: &[u8], fore: &str, back: &str) -> Option<Vec<u8>> {
        if crate::svg::root(picture).is_some() {
            let text = std::str::from_utf8(picture).ok()?;
            return crate::two_color::svg(text, fore, back).map(String::into_bytes);
        }
        let codec = self.codec.as_ref()?;
        // A moving picture would stand still.
        if codec.frames(picture).is_some_and(|f| f.0.len() > 1) {
            return None;
        }
        let parts = |hex: &str| -> [u8; 4] {
            let at = |i: usize| {
                hex.get(i..i + 2)
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
            };
            [1, 3, 5, 7].map(|i| at(i).unwrap_or(255))
        };
        let pixels = codec.decode(picture).ok()?;
        let drawn = crate::two_color::pixels(&pixels, parts(fore), parts(back))?;
        Some(codec.encode_png(&drawn))
    }

    /// TWO-3: does this picture have only pure black and white?
    pub(super) fn is_line_art(&self, picture: &[u8]) -> bool {
        self.in_two_colors(picture, "#000000", "#FFFFFF").is_some()
    }

    /// An image's moving picture as a script has it play (IMG-15): the frame
    /// it stands still at, or the file written again so that the page plays
    /// it so. `None` when the file does already.
    pub(super) fn replayed_picture(&self, image: ObjId, bytes: &[u8]) -> Option<Rc<Bytes>> {
        use std::hash::{Hash, Hasher};
        // Most pictures don't move: no reading for them.
        if !bytes.starts_with(b"GIF8") {
            return None;
        }
        let playing = self.playing(image)?;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (bytes, &playing).hash(&mut hasher);
        let key = hasher.finish();
        if let Some((made, src)) = self.replayed.borrow().get(&image) {
            if *made == key {
                return src.clone();
            }
        }
        let codec = self.codec.as_ref()?;
        let (delays, forever) = codec.frames(bytes)?;
        let as_made = forever && delays == playing.delays;
        let file = if playing.repeat == 0 {
            let still = codec.frame(bytes, playing.from).ok();
            still.map(|p| codec.encode_png(&p))
        } else if playing.repeat < 0 && as_made && playing.from == 0 && !playing.palindrome {
            None
        } else {
            let repeats = (playing.repeat > 0).then(|| playing.repeat.min(0xFFFF) as u16);
            codec.replay(bytes, &playing.order(), repeats, &playing.delays)
        };
        let src = file.map(|f| Rc::new(Bytes::new(f)));
        self.replayed.borrow_mut().insert(image, (key, src.clone()));
        src
    }

    /// `the frameDurations` of an image (IMG-21), as OXT-Beyond's Dictionary
    /// has them: the milliseconds each frame shows, one a line, without the
    /// playRate; empty for a picture that doesn't move.
    pub(super) fn frame_durations(&self, image: ObjId) -> String {
        let props = self.world.get(image).map(|o| &o.props);
        let get = |key: &str| props.and_then(|p| p.get(key));
        let file = get("text")
            .zip(self.codec.as_ref())
            .and_then(|(text, codec)| codec.frames(&text.bytes()))
            .map(|(delays, _)| delays)
            .filter(|d| d.len() > 1)
            .unwrap_or_default();
        let set = get("framedurations").map(|v| v.text().to_string());
        let set = set.unwrap_or_default();
        let mut set = set.lines();
        let lines = file.iter().map(|&delay| {
            let own = set.next().filter(|l| !l.is_empty());
            own.map_or_else(|| (u32::from(delay) * 10).to_string(), str::to_string)
        });
        lines.collect::<Vec<_>>().join("\n")
    }

    /// Set `the frameDurations` or `the playRate` of an image (IMG-21). It
    /// goes on from the frame it is at.
    pub(super) fn set_pace(
        &mut self,
        image: ObjId,
        name: &str,
        value: &str,
        host: &mut dyn Host,
    ) -> Result<(), XtError> {
        let number = |text: &str| text.trim().parse::<f64>().ok().filter(|n| n.is_finite());
        let kept = if name == "playrate" {
            let rate = number(value).filter(|n| *n > 0.0);
            rate.ok_or_else(|| {
                XtError::new(format!(
                    "The playRate of an image is a number above 0, not \"{value}\". Set its repeatCount to 0 to stop it"
                ))
            })?
            .to_string()
        } else {
            let mut lines = Vec::new();
            for line in value.lines().map(str::trim) {
                let time = match line {
                    "" => String::new(),
                    _ => number(line)
                        .filter(|n| *n >= 0.0)
                        .map(|n| n.round().to_string())
                        .ok_or_else(|| {
                            XtError::new(format!(
                                "The frameDurations are milliseconds, 0 or more, one a line, not \"{line}\""
                            ))
                        })?,
                };
                lines.push(time);
            }
            lines.join("\n")
        };
        let now = self.playing(image).map(|p| self.frame_now(image, &p, host));
        self.world.set_prop(image, name, &kept)?;
        if let Some(frame) = now {
            self.world
                .set_prop(image, "currentframe", &(frame + 1).to_string())?;
            self.playing_since.insert(image, host.now());
        }
        Ok(())
    }

    /// How many frames an image's picture has, 1 for one that doesn't move
    /// and 0 for none, and whether `number`, from 1, is one of them.
    fn frame_number(&self, image: ObjId, number: &str) -> Result<(usize, Option<usize>), XtError> {
        let [text, svg, ..] = self.picture_of(image);
        let full = |v: &Option<Value>| v.as_ref().is_some_and(|v| !v.bytes().is_empty());
        let count = match self.playing(image) {
            Some(p) => p.delays.len(),
            None => usize::from(full(&text) || full(&svg)),
        };
        let n = number.trim().parse::<f64>().ok().filter(|n| n.is_finite());
        let n = n.ok_or_else(|| {
            XtError::new(format!("A frame has a number, from 1, not \"{number}\""))
        })?;
        // From the end, as -1 is the last line of a text.
        let n = n.round() as i64;
        let n = if n < 0 { count as i64 + n + 1 } else { n };
        let index = usize::try_from(n - 1).ok().filter(|i| *i < count);
        Ok((count, index))
    }

    /// `the text` or `the imageData` (`alphaData`, `maskData`) `of frame 3 of
    /// image "Car"` (IMG-20): the whole picture as it looks at that frame, as
    /// a file of its own or as pixels at the size it is shown. `None` when
    /// there is no such frame.
    pub(super) fn frame_data(
        &self,
        image: ObjId,
        number: &str,
        name: &str,
    ) -> Result<Option<Value>, XtError> {
        let (count, Some(index)) = self.frame_number(image, number)? else {
            return Ok(None);
        };
        if name != "text" {
            return Ok(Some(data_of(&self.pixels_at(image, Some(index))?, name)));
        }
        let [text, ..] = self.picture_of(image);
        let text = text.unwrap_or_default();
        if count < 2 {
            return Ok(Some(text));
        }
        let codec = self.codec.as_ref();
        let file = codec.map(|c| c.frame_file(&text.bytes(), index));
        file.transpose()
            .map(|f| f.map(Value::from))
            .map_err(XtError::new)
    }

    /// Set the same (IMG-20): only that frame changes, and the picture still
    /// moves. A file of another size is fitted to the picture's.
    pub(super) fn set_frame_data(
        &mut self,
        image: ObjId,
        number: &str,
        name: &str,
        value: &Value,
    ) -> Result<(), XtError> {
        let (count, index) = self.frame_number(image, number)?;
        let Some(index) = index else {
            return Err(XtError::new(match count {
                0 => "This image has no picture kept in the stack, so it has no frames to change"
                    .to_string(),
                1 => format!(
                    "There is no frame {}: this image's picture has only one",
                    number.trim()
                ),
                n => format!(
                    "There is no frame {}: this image's picture has {n}",
                    number.trim()
                ),
            }));
        };
        if count < 2 {
            return match name {
                "text" => self.world.set_prop_value(image, "text", value.clone()),
                _ => self.set_pixel_data(image, name, value),
            };
        }
        if name != "text" && self.world.turn_of(image).is_some() {
            return Err(XtError::new(
                "The pixels of one frame can't be set while the image is turned: set its angle to 0 first",
            ));
        }
        let before = self.picture_of(image);
        let file = before[0].clone().unwrap_or_default();
        let codec = self
            .codec
            .as_ref()
            .ok_or_else(|| XtError::new("Changing a frame needs the picture codec"))?;
        let old = codec.frame(&file.bytes(), index).map_err(XtError::new)?;
        let pixels = if name == "text" {
            codec
                .decode(&value.bytes())
                .map_err(|e| XtError::new(format!("The text of a frame is a picture file. {e}")))?
        } else {
            let mut p = self.pixels_at(image, Some(index))?;
            put_data(&mut p, name, &value.bytes(), false);
            p
        };
        let pixels = if (pixels.width, pixels.height) == (old.width, old.height) {
            pixels
        } else {
            pixels.scaled(old.width, old.height, &self.resize_quality(image))
        };
        let made = codec.with_frame(&file.bytes(), index, &pixels);
        let made = made.map_err(XtError::new)?;
        let [_, _, angle, unturned, _] = before.clone();
        self.set_picture(
            image,
            &[Some(Value::from(made)), None, angle, unturned, None],
        );
        // As for its colors: undo is the person's, while they edit.
        let stack = self.world.stack_of(image);
        if stack.is_some_and(|s| self.is_editing(s)) {
            let after = self.picture_of(image);
            self.record(Step::Painted(image, before, after));
        }
        Ok(())
    }

    /// `the colors` of an image (IMG-14): its picture's table of colors, one
    /// a line; empty for a photo, which has none.
    pub(super) fn image_colors(&self, image: ObjId) -> String {
        let [text, ..] = self.picture_of(image);
        let colors = text
            .zip(self.codec.as_ref())
            .and_then(|(text, codec)| codec.colors(&text.bytes()));
        let lines = colors.unwrap_or_default();
        let lines = lines.iter().map(|[r, g, b]| format!("{r},{g},{b}"));
        lines.collect::<Vec<_>>().join("\n")
    }

    /// Set `the colors` of an image: each line takes the place of the color
    /// with that number, wherever the picture has it. An empty line, and
    /// those past the end of the list, leave a color as it is.
    pub(super) fn set_image_colors(&mut self, image: ObjId, list: &str) -> Result<(), XtError> {
        let mut colors = Vec::new();
        for line in list.lines() {
            let part = |v| crate::color::Color::channel(v, 255) as u8;
            let color = crate::color::parse(line)?;
            colors.push(color.map(|c| [part(c.r), part(c.g), part(c.b)]));
        }
        let before = self.picture_of(image);
        let file = before[0].as_ref().zip(self.codec.as_ref());
        let file = file.and_then(|(text, codec)| codec.with_colors(&text.bytes(), &colors));
        let Some(file) = file else {
            return Err(XtError::new(
                "This image's picture has no table of colors to change: a GIF has one, and a PNG of 256 colors or fewer. Export it as PNG with optimized palette to make one",
            ));
        };
        let [_, _, angle, unturned, _] = before.clone();
        self.set_picture(
            image,
            &[Some(Value::from(file)), None, angle, unturned, None],
        );
        // While the person edits the stack, as with a swatch list, undo
        // takes it back; a script that cycles colors leaves undo alone.
        let stack = self.world.stack_of(image);
        if stack.is_some_and(|s| self.is_editing(s)) {
            let after = self.picture_of(image);
            self.record(Step::Painted(image, before, after));
        }
        Ok(())
    }

    /// Set `the imageData`, `the alphaData`, or `the maskData` (IMG-3).
    /// Data too short leaves the pixels past its end as they were; data
    /// too long is cut off. Setting the imageData keeps the alpha, but an
    /// image with no picture yet becomes solid, all of it, as in OpenXTalk
    /// (observed in OXT-Beyond, 2026-12-11 and 2026-12-19).
    pub(super) fn set_pixel_data(
        &mut self,
        image: ObjId,
        name: &str,
        value: &Value,
    ) -> Result<(), XtError> {
        let mut p = self.image_pixels(image)?;
        let data = value.bytes();
        let [text, ..] = self.picture_of(image);
        let is_new = text.is_none_or(|t| t.bytes().is_empty());
        put_data(&mut p, name, &data, is_new);
        if self.codec.is_none() {
            return Err(XtError::new(
                "Setting pixels needs the picture codec, which this program leaves out",
            ));
        }
        self.store_pixels(image, &p);
        Ok(())
    }
}

/// How long each frame shows, in hundredths of a second: as its file says,
/// or as `the frameDurations` do, at `the playRate` (IMG-21). Browsers show
/// a frame of a hundredth or less for a tenth of a second, so a changed time
/// is at least two, and a file's own 0 is sped up from that tenth.
fn paced(file: Vec<u16>, durations: &str, rate: f64) -> Vec<u16> {
    let mut set = durations.lines();
    let pace = |delay: u16| {
        let own: Option<f64> = set.next().and_then(|l| l.parse().ok());
        if own.is_none() && rate == 1.0 {
            return delay;
        }
        let time = own.unwrap_or(f64::from(delay) * 10.0);
        let time = if time <= 10.0 && own.is_none() {
            100.0
        } else {
            time
        };
        if time == 0.0 {
            return 0;
        }
        (time / rate / 10.0).round().clamp(2.0, 65535.0) as u16
    };
    file.into_iter().map(pace).collect()
}

/// Pixels as `the imageData`, `the alphaData`, or `the maskData` gives them.
fn data_of(p: &Pixels, name: &str) -> Value {
    let bytes: Vec<u8> = match name {
        "imagedata" => p
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|c| [0, c[0], c[1], c[2]])
            .collect(),
        "alphadata" => p.rgba.as_chunks::<4>().0.iter().map(|c| c[3]).collect(),
        _ => p
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| if c[3] > 0 { 255 } else { 0 })
            .collect(),
    };
    Value::from(bytes)
}

/// Change pixels as setting `the imageData`, `the alphaData`, or `the
/// maskData` does (IMG-3); a new picture becomes solid.
fn put_data(p: &mut Pixels, name: &str, data: &[u8], is_new: bool) {
    match name {
        "imagedata" => {
            if is_new {
                for px in p.rgba.as_chunks_mut::<4>().0 {
                    px[3] = 255;
                }
            }
            for (px, src) in p
                .rgba
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(data.as_chunks::<4>().0)
            {
                px[..3].copy_from_slice(&src[1..4]);
            }
        }
        "alphadata" => {
            for (px, &a) in p.rgba.as_chunks_mut::<4>().0.iter_mut().zip(data.iter()) {
                px[3] = a;
            }
        }
        _ => {
            for (px, &m) in p.rgba.as_chunks_mut::<4>().0.iter_mut().zip(data.iter()) {
                px[3] = if m == 0 { 0 } else { 255 };
            }
        }
    }
}

/// A stroke the page shows while the mouse is down (PNT-15).
pub(crate) struct PaintPreview {
    card: ObjId,
    /// Where the press was, in card coordinates: a press elsewhere starts
    /// another stroke.
    start: (f64, f64),
    /// The image painted in; `None` for the new one the stroke will make.
    image: Option<ObjId>,
    /// Its left, top, width, and height on the card.
    rect: [f64; 4],
    /// Its pixels at the press, and as the last frame showed them.
    base: Pixels,
    last: Pixels,
    /// The spray's random numbers, the same on release as on the screen.
    seed: u64,
}

/// What the select tool chose (PNT-21): a piece of an image, kept apart from
/// the rest, so that it can be moved again without taking what it was put
/// on with it.
pub(crate) struct PaintSelection {
    image: ObjId,
    /// The image's picture with the piece in place. When the image has
    /// another, something else changed it, and this no longer holds.
    picture: Option<Value>,
    /// The image without the piece.
    base: Pixels,
    piece: Pixels,
    /// Where the piece's top left corner is in the image.
    at: (i64, i64),
    /// What the lasso took, the piece's size, opaque where chosen (PNT-28);
    /// `None` for the select tool's box. Flips and turns turn it too.
    mask: Option<Pixels>,
    /// The mask's outline as an SVG path in the piece's own pixels, worked
    /// out once when the mask changes, for the marching ants (PNT-28).
    outline: Option<String>,
}

impl PaintSelection {
    /// Where the piece goes when the mouse takes this path from inside it.
    fn moved(&self, path: &[(f64, f64)]) -> (i64, i64) {
        let (Some(a), Some(b)) = (path.first(), path.last()) else {
            return self.at;
        };
        let by = |a: f64, b: f64| (b - a).round() as i64;
        (self.at.0 + by(a.0, b.0), self.at.1 + by(a.1, b.1))
    }

    /// The image with the piece there. What is beneath its clear pixels
    /// shows through.
    fn with_piece_at(&self, at: (i64, i64)) -> Pixels {
        let mut all = self.base.clone();
        for y in 0..self.piece.height {
            for x in 0..self.piece.width {
                let px = self.piece.get(x, y);
                if px[3] > 0 {
                    all.put(at.0 + x as i64, at.1 + y as i64, px);
                }
            }
        }
        all
    }
}

/// What a stroke so far paints (PNT-15): the image (`None` for a new one),
/// its rect on the card (left, top, width, height), its size in pixels,
/// and the box of it that changed (x, y, width, height) with that box's
/// pixels, 4 bytes each, a row at a time.
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewFrame {
    pub image: Option<String>,
    pub rect: [f64; 4],
    pub width: usize,
    pub height: usize,
    pub changed: [usize; 4],
    pub rgba: Vec<u8>,
}

/// The numbers the spray scatters its dots by: a xorshift from a seed, so
/// a stroke painted again with the same seed has the same dots.
fn xorshift(mut seed: u64) -> impl FnMut() -> u64 {
    move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    }
}

/// The smallest box holding every pixel that differs between two pictures
/// of the same size: x, y, width, height. `None` when none does.
fn changed_box(a: &Pixels, b: &Pixels) -> Option<[usize; 4]> {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    let row_bytes = a.width * 4;
    for y in 0..a.height {
        let (ra, rb) = (
            &a.rgba[y * row_bytes..][..row_bytes],
            &b.rgba[y * row_bytes..][..row_bytes],
        );
        if ra == rb {
            continue;
        }
        let first = (0..a.width).find(|&x| ra[x * 4..x * 4 + 4] != rb[x * 4..x * 4 + 4])?;
        let last = (0..a.width)
            .rev()
            .find(|&x| ra[x * 4..x * 4 + 4] != rb[x * 4..x * 4 + 4])?;
        x0 = x0.min(first);
        x1 = x1.max(last);
        y0 = y0.min(y);
        y1 = y1.max(y);
    }
    (x0 != usize::MAX).then(|| [x0, y0, x1 - x0 + 1, y1 - y0 + 1])
}
