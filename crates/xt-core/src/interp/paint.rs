//! Painting in images with the paint tools, and an image's pixels as
//! `the imageData`, `the alphaData`, and `the maskData` (CLAUDE.md 5.20,
//! PNT-1 to PNT-12). What each tool paints is in `crate::paint`; this is
//! where it meets the objects: which image is painted, its settings, the
//! picture kept as a file, and undo.

use super::edit::Step;
use super::*;
use crate::paint::{ImageCodec, Pixels, Settings, Tool};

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
        host: &mut dyn Host,
    ) -> Result<bool, XtError> {
        if !self.can_take_events() {
            return Err(XtError::new("A script is still running"));
        }
        let card = self.world.lookup_ref(card)?;
        let Some(stack) = self.world.stack_of(card) else {
            return Ok(false);
        };
        if !self.is_painting(stack) {
            return Ok(false);
        }
        self.paint_with_tool(card, path, host)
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
    /// 2026-12-11). What goes wrong is a warning, not an error, so a
    /// HyperCard stack that drags with a paint tool keeps running.
    pub(super) fn paint_with_tool(
        &mut self,
        card: ObjId,
        path: &[(f64, f64)],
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
        let at = (start.0.floor() as i64, start.1.floor() as i64);
        let under = self.part_at(card, at).filter(|id| {
            self.world.get(*id).map(|o| o.kind) == Some(ObjKind::Image)
                && self
                    .world
                    .get_prop(*id, "enablePainting")
                    .map_or(true, |v| v != "false")
        });
        let (image, made) = match under {
            Some(id) => (id, false),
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
        let settings = self.paint_settings(image);
        let mut seed = self.next_random() | 1;
        let mut random = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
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

    /// The settings a stroke is painted with (PNT-4 to PNT-7): HyperCard's
    /// global ones, and the image's own `drawCentered`, `brushMultiples`,
    /// and `brushMirrors`. Draw Centered and Draw Multiple are on when
    /// either the image's or the global one is.
    fn paint_settings(&self, image: ObjId) -> Settings {
        let global = |name: &str| {
            let written = paint_setting(name).map_or("", |s| s.1);
            self.hints
                .get(&name.to_lowercase())
                .cloned()
                .unwrap_or_else(|| written.to_string())
        };
        let own = |name: &str| self.world.get_prop(image, name).unwrap_or_default();
        let color = |name: &str| {
            let c = crate::color::parse(&global(name)).ok().flatten();
            c.map_or([0, 0, 0, 255], |c| {
                let ch = |v: f64| crate::color::Color::channel(v, 255) as u8;
                [ch(c.r), ch(c.g), ch(c.b), 255]
            })
        };
        let num = |name: &str| global(name).trim().parse::<f64>().unwrap_or(0.0);
        let on = |text: String| text.eq_ignore_ascii_case("true");
        Settings {
            pen: color("penColor"),
            brush_color: color("brushColor"),
            line_size: num("lineSize") as i64,
            brush: num("brush") as i64,
            eraser: num("eraser") as i64,
            spray: num("spray") as i64,
            filled: on(global("filled")),
            poly_sides: num("polySides") as usize,
            round_radius: num("roundRadius"),
            centered: on(own("drawCentered")) || on(global("centered")),
            multiple: on(own("brushMultiples")) || on(global("multiple")),
            multi_space: num("multiSpace"),
            mirrors: own("brushMirrors").trim().parse().unwrap_or(0),
        }
    }

    /// The image's picture as it is shown: decoded from its file, at the
    /// size of its rect (IMG-3). An empty image is transparent pixels.
    pub(super) fn image_pixels(&self, image: ObjId) -> Result<Pixels, XtError> {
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
        let picture = codec.decode(&bytes).map_err(XtError::new)?;
        Ok(picture.resized(w, h))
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
        }
    }

    /// The image's picture file and SVG, for undo.
    pub(super) fn picture_of(&self, image: ObjId) -> (Option<Value>, Option<Value>) {
        let props = self.world.get(image).map(|o| &o.props);
        (
            props.and_then(|p| p.get("text").cloned()),
            props.and_then(|p| p.get("svgxml").cloned()),
        )
    }

    pub(super) fn set_picture(
        &mut self,
        image: ObjId,
        (text, svg): &(Option<Value>, Option<Value>),
    ) {
        if let Some(obj) = self.world.get_mut(image) {
            for (key, value) in [("text", text), ("svgxml", svg)] {
                match value {
                    Some(v) => obj.props.insert(key.to_string(), v.clone()),
                    None => obj.props.remove(key),
                };
            }
        }
    }

    /// `the imageData`, `the alphaData`, or `the maskData` of an image
    /// (IMG-3), as OpenXTalk gives them: 4 bytes a pixel, a zero byte and
    /// then red, green, and blue; 1 byte a pixel of alpha; or 1 byte a
    /// pixel, 255 where it isn't fully transparent and 0 where it is.
    pub(super) fn pixel_data(&self, image: ObjId, name: &str) -> Result<Value, XtError> {
        let p = self.image_pixels(image)?;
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
        Ok(Value::from(bytes))
    }

    /// Set `the imageData`, `the alphaData`, or `the maskData` (IMG-3).
    /// Data too short leaves the pixels past its end as they were; data
    /// too long is cut off. Setting the imageData keeps the alpha, as in
    /// OpenXTalk (observed in OXT-Beyond, 2026-12-11).
    pub(super) fn set_pixel_data(
        &mut self,
        image: ObjId,
        name: &str,
        value: &Value,
    ) -> Result<(), XtError> {
        let mut p = self.image_pixels(image)?;
        let data = value.bytes();
        match name {
            "imagedata" => {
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
        if self.codec.is_none() {
            return Err(XtError::new(
                "Setting pixels needs the picture codec, which this program leaves out",
            ));
        }
        self.store_pixels(image, &p);
        Ok(())
    }
}
