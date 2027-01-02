//! A picture shown turned (IMG-19): `the angle` of an image.
//!
//! The picture itself never changes, so turning it step by step blurs
//! nothing. The image's rect is that of the turned picture, and beside its
//! angle the image keeps how large it was unturned, in `xtUnturned`.

use crate::ast::ObjKind;
use crate::objects::{ObjId, Object, World};
use crate::paint::Pixels;
use crate::value::Value;

/// How a turned image shows its picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Turn {
    /// Counterclockwise, in degrees.
    pub angle: f64,
    /// The picture's size before it is turned.
    pub size: (f64, f64),
    /// The box it was turned in, whose middle is the picture's: what doesn't
    /// fit is cut off. A rect of another size stretches box and picture.
    pub room: (f64, f64),
    /// The middle it turns about, which a rect of whole pixels can't always
    /// say: without it, an image turned again and again would wander.
    middle: (f64, f64),
}

/// How large a box a turned picture needs.
fn needs((w, h): (f64, f64), angle: f64) -> (f64, f64) {
    let (sin, cos) = angle.to_radians().sin_cos();
    let side = |n: f64| n.round().max(1.0);
    (
        side((w * cos).abs() + (h * sin).abs()),
        side((w * sin).abs() + (h * cos).abs()),
    )
}

/// The size a JPEG file gives in its frame header, past the other parts.
fn jpeg_size(bytes: &[u8]) -> Option<(f64, f64)> {
    let two = |at: usize| Some(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xFF {
            return None;
        }
        match *bytes.get(at + 1)? {
            // Padding before a marker.
            0xFF => at += 1,
            // The frame headers; C4, C8, and CC are something else.
            kind @ 0xC0..=0xCF if !matches!(kind, 0xC4 | 0xC8 | 0xCC) => {
                return Some((f64::from(two(at + 7)?), f64::from(two(at + 5)?)));
            }
            _ => at += 2 + usize::from(two(at + 2)?),
        }
    }
}

/// The size a PNG, GIF, or JPEG file gives at its start.
pub(crate) fn size_in_file(bytes: &[u8]) -> Option<(f64, f64)> {
    let size = if bytes.starts_with(b"\x89PNG") {
        let four = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
        (f64::from(four(16)?), f64::from(four(20)?))
    } else if bytes.starts_with(b"GIF8") {
        let two = |at: usize| Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
        (f64::from(two(6)?), f64::from(two(8)?))
    } else if bytes.starts_with(b"\xFF\xD8") {
        jpeg_size(bytes)?
    } else {
        return None;
    };
    (size.0 > 0.0 && size.1 > 0.0).then_some(size)
}

impl Turn {
    /// The size unturned, with the stretch its rect has had since: exact at
    /// right angles, and at any angle if both sides were stretched alike.
    fn stretched_size(&self, (w, h): (f64, f64)) -> (f64, f64) {
        let (sx, sy) = (w / self.room.0, h / self.room.1);
        if sx == 1.0 && sy == 1.0 {
            return self.size;
        }
        let (sin, cos) = self.angle.to_radians().sin_cos();
        (
            self.size.0 * (cos * sx).hypot(sin * sy),
            self.size.1 * (sin * sx).hypot(cos * sy),
        )
    }

    /// The picture's pixels as they are shown in a rect of this size.
    pub(crate) fn show(&self, picture: &Pixels, (w, h): (usize, usize), quality: &str) -> Pixels {
        let whole = |n: f64| n.round().max(1.0) as usize;
        let flat = picture.scaled(whole(self.size.0), whole(self.size.1), quality);
        let room = (whole(self.room.0), whole(self.room.1));
        let turned = flat.turned(self.angle, room);
        if room == (w, h) {
            return turned;
        }
        turned.scaled(w, h, quality)
    }

    /// For the page: the angle, the size, and the box.
    pub(crate) fn text(&self) -> String {
        let (Turn { angle, .. }, (w, h), (rw, rh)) = (self, self.size, self.room);
        format!("{angle},{w},{h},{rw},{rh}")
    }
}

impl Object {
    /// Not turned any more: as a new image is.
    pub(crate) fn forget_turn(&mut self) {
        self.props.insert("angle".to_string(), Value::from("0"));
        self.props.insert("xtunturned".to_string(), Value::from(""));
    }
}

impl World {
    fn image_rect(&self, id: ObjId) -> Option<[f64; 4]> {
        let rect = self.get_prop(id, "rect").ok()?;
        let sides: Vec<f64> = rect.split(',').flat_map(|n| n.trim().parse()).collect();
        sides.try_into().ok()
    }

    /// How an image is turned; `None` for one that isn't.
    pub(crate) fn turn_of(&self, id: ObjId) -> Option<Turn> {
        let obj = self.get(id).filter(|o| o.kind == ObjKind::Image)?;
        let angle: f64 = obj.props.get("angle")?.text().trim().parse().ok()?;
        if angle == 0.0 {
            return None;
        }
        let [l, t, r, b] = self.image_rect(id)?;
        let kept = obj.props.get("xtunturned").map(|v| v.text().to_string());
        let kept: Vec<f64> = kept
            .iter()
            .flat_map(|v| v.split(','))
            .flat_map(|n| n.trim().parse())
            .filter(|n: &f64| n.is_finite())
            .collect();
        if let [w, h, rw, rh, x, y] = kept[..] {
            if w > 0.0 && h > 0.0 && rw > 0.0 && rh > 0.0 {
                return Some(Turn {
                    angle,
                    size: (w, h),
                    room: (rw, rh),
                    middle: (x, y),
                });
            }
        }
        // From an OpenXTalk stack, which turns a picture of its own size.
        let file = obj.props.get("text").map(|v| v.bytes().into_owned());
        let rect = ((r - l).max(1.0), (b - t).max(1.0));
        let size = file.and_then(|f| size_in_file(&f)).unwrap_or_else(|| {
            // The largest square that fits, for a file whose size isn't known.
            let (sin, cos) = angle.to_radians().sin_cos();
            let side = rect.0.min(rect.1) / (sin.abs() + cos.abs());
            (side, side)
        });
        Some(Turn {
            angle,
            size,
            room: needs(size, angle),
            middle: ((l + r) / 2.0, (t + b) / 2.0),
        })
    }

    /// The size of an image's picture, however large it is shown (MSR-3): the
    /// rect's for a format that doesn't say.
    pub(crate) fn picture_size(&self, id: ObjId) -> Option<(f64, f64)> {
        let props = &self.get(id)?.props;
        let own = match (props.get("svgxml"), props.get("text")) {
            (Some(svg), _) if !svg.text().trim().is_empty() => {
                crate::drawing_write::svg_size(svg.text())
            }
            (_, Some(text)) => {
                let bytes = text.bytes();
                let four =
                    |at: usize| Some(f32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
                if crate::drawing::is_drawing(&bytes) {
                    four(4)
                        .zip(four(8))
                        .map(|(w, h)| (f64::from(w), f64::from(h)))
                } else {
                    size_in_file(&bytes)
                }
            }
            _ => None,
        };
        own.or_else(|| {
            let [l, t, r, b] = self.image_rect(id)?;
            Some((r - l, b - t))
        })
    }

    /// `set the angle of <image>` (IMG-19): the rect becomes the turned
    /// picture's, about the same middle, unless the image's location is
    /// locked. At 0 the image is as it was, at the size the person gave it
    /// (maintainer, 2026-12-19; OpenXTalk goes back to the picture's own).
    pub(crate) fn turn_image(&mut self, id: ObjId, angle: f64) {
        let Some([l, t, r, b]) = self.image_rect(id) else {
            return;
        };
        let rect = ((r - l).max(1.0), (b - t).max(1.0));
        let now = ((l + r) / 2.0, (t + b) / 2.0);
        let was = self.turn_of(id);
        let size = was.map_or(rect, |w| w.stretched_size(rect));
        let near = |a: f64, b: f64| (a - b).abs() <= 1.0;
        let middle = was
            .map(|w| w.middle)
            .filter(|m| near(m.0, now.0) && near(m.1, now.1))
            .unwrap_or(now);
        let locked = self
            .get_prop(id, "locklocation")
            .is_ok_and(|v| v.eq_ignore_ascii_case("true"));
        let room = if locked { rect } else { needs(size, angle) };
        let Some(obj) = self.get_mut(id) else {
            return;
        };
        if !locked {
            let left = (middle.0 - room.0 / 2.0).round();
            let top = (middle.1 - room.1 / 2.0).round();
            let rect = format!("{left},{top},{},{}", left + room.0, top + room.1);
            obj.props.insert("rect".to_string(), Value::from(rect));
        }
        if angle == 0.0 {
            obj.forget_turn();
            return;
        }
        let angle = crate::interp::format_number(angle);
        obj.props.insert("angle".to_string(), Value::from(angle));
        let kept = [size.0, size.1, room.0, room.1, middle.0, middle.1];
        let kept = kept.map(|n| n.to_string()).join(",");
        obj.props
            .insert("xtunturned".to_string(), Value::from(kept));
    }
}
