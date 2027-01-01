//! Graphics and images as an SVG picture (CPY-10), for drawing programs to
//! paste. Shapes are written as plain paths in card coordinates, with no
//! transforms or markers, which not every program reads. They are drawn as
//! the page draws them (`describePart` and `shapePath` in `web/backend.mjs`).

use super::*;

/// What is drawn, and the box around it.
#[derive(Default)]
struct Picture {
    body: String,
    bounds: Option<[f64; 4]>,
}

impl Picture {
    fn cover(&mut self, r: [f64; 4]) {
        let b = self.bounds.unwrap_or(r);
        self.bounds = Some([
            b[0].min(r[0]),
            b[1].min(r[1]),
            b[2].max(r[2]),
            b[3].max(r[3]),
        ]);
    }
}

/// At most two decimals, as the page draws.
fn num(n: f64) -> String {
    format_number((n * 100.0).round() / 100.0)
}

/// `fill` or `stroke` with a color, as SVG: alpha goes apart.
fn paint(what: &str, color: &str) -> String {
    match crate::color::parse(color).ok().flatten() {
        Some(c) => {
            let hex = c.to_hex();
            let mut out = format!(" {what}=\"{}\"", &hex[..7]);
            if hex.len() > 7 {
                out += &format!(" {what}-opacity=\"{}\"", num(c.a));
            }
            out
        }
        None => format!(" {what}=\"none\""),
    }
}

impl Interpreter {
    /// The graphics and images among some objects, in groups too, as an SVG
    /// picture. None when there are none to draw.
    pub(super) fn svg_of(&self, objects: &[ObjId], host: &mut dyn Host) -> Option<String> {
        let look = look_of(host);
        let mut picture = Picture::default();
        for &id in objects {
            self.draw_svg(id, &look, &mut picture);
        }
        let [l, t, r, b] = picture.bounds?;
        let (w, h) = (num(r - l), num(b - t));
        let view = format!("{} {} {w} {h}", num(l), num(t));
        Some(format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"{view}\">\n{}</svg>\n",
            picture.body
        ))
    }

    fn draw_svg(&self, id: ObjId, look: &Look, picture: &mut Picture) {
        let Some(object) = self.world.get(id) else {
            return;
        };
        if self
            .world
            .get_prop(id, "visible")
            .is_ok_and(|v| v == "false")
        {
            return;
        }
        // PRT-19: how see-through it is, and its ink, around all of it.
        let before = std::mem::take(&mut picture.body);
        self.draw_kind(id, object, look, picture);
        let drawn = std::mem::replace(&mut picture.body, before);
        let text = |p: &str| self.world.get_prop(id, p).unwrap_or_default();
        let blend: f64 = text("blendlevel").parse().unwrap_or(0.0);
        let mix = crate::inks::css(&text("ink"));
        // GRC-34: whole pixels, no smooth edges.
        let jagged = text("antialiased") == "false";
        if drawn.is_empty() || (blend == 0.0 && mix.is_none() && !jagged) {
            picture.body += &drawn;
            return;
        }
        picture.body += "<g";
        if jagged {
            picture.body += " shape-rendering=\"crispEdges\"";
        }
        if blend != 0.0 {
            picture.body += &format!(" opacity=\"{}\"", num(1.0 - blend / 100.0));
        }
        if let Some(mix) = mix {
            picture.body += &format!(" style=\"mix-blend-mode:{mix}\"");
        }
        picture.body += &format!(">\n{drawn}</g>\n");
    }

    fn draw_kind(
        &self,
        id: ObjId,
        object: &crate::objects::Object,
        look: &Look,
        picture: &mut Picture,
    ) {
        match object.kind {
            ObjKind::Graphic => self.draw_graphic(id, look, picture),
            ObjKind::Image => {
                if let (Some(src), Some([l, t, r, b])) = (self.image_src(id), self.rect_of(id)) {
                    picture.body += &format!(
                        "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\" href=\"{src}\"/>\n",
                        num(l),
                        num(t),
                        num(r - l),
                        num(b - t)
                    );
                    picture.cover([l, t, r, b]);
                }
            }
            // A group in the picture too, so it stays together.
            ObjKind::Group => {
                let before = std::mem::take(&mut picture.body);
                for &child in &object.children {
                    self.draw_svg(child, look, picture);
                }
                let inside = std::mem::replace(&mut picture.body, before);
                if !inside.is_empty() {
                    picture.body += &format!("<g>\n{inside}</g>\n");
                }
            }
            _ => {}
        }
    }

    fn draw_graphic(&self, id: ObjId, look: &Look, picture: &mut Picture) {
        let Some([l, t, r, b]) = self.rect_of(id) else {
            return;
        };
        let text = |p: &str| self.world.get_prop(id, p).unwrap_or_default();
        let number = |p: &str, default: f64| text(p).trim().parse().unwrap_or(default);
        let line: f64 = number("linesize", 1.0);
        let half = line.max(0.0) / 2.0;
        let stroke = self.color_for(id, "forecolor", look).unwrap_or_default();
        // Only a backColor of its own fills it.
        // PAT-3: or a pattern of its own.
        let own = !text("backpattern").is_empty();
        let number_of = self.world.get(id).map_or(0, |o| o.id);
        let mut tile = |slot: usize, name: &str| {
            let (src, w, h) = self.pattern_tile(id, slot)?;
            let (w, h) = (num(w), num(h));
            picture.body += &format!(
                "<pattern id=\"p{}{name}\" patternUnits=\"userSpaceOnUse\" x=\"{}\" y=\"{}\" width=\"{w}\" height=\"{h}\"><image width=\"{w}\" height=\"{h}\" href=\"{src}\"/></pattern>\n",
                number_of, num(l), num(t)
            );
            Some(format!("url(#p{}{name})", number_of))
        };
        let fill_tile = if own { tile(1, "fill") } else { None };
        let line_tile = tile(0, "line");
        let fill = match text("backcolor") {
            _ if fill_tile.is_some() => "gray".to_string(),
            c if c.is_empty() => String::new(),
            _ => self.color_for(id, "backcolor", look).unwrap_or_default(),
        };
        let style = text("style").to_lowercase();
        let (w, h) = (r - l, b - t);
        // The middle, and how far the line's middle is from it.
        let (cx, cy) = (l + w / 2.0, t + h / 2.0);
        let (rx, ry) = ((w / 2.0 - half).max(0.0), (h / 2.0 - half).max(0.0));
        let mut filled = true;
        let mut fill_with = fill.clone();
        let mut rule = "";
        let mut heads = String::new();
        let element = if let Some((commands, fit)) = self.path_fit(id) {
            // With no line, a path is filled with the foreColor (GRC-8).
            if fill.is_empty() && line <= 0.0 {
                fill_with = stroke.clone();
            }
            if text("fillrule").eq_ignore_ascii_case("evenodd") {
                rule = " fill-rule=\"evenodd\"";
            }
            let on_card = crate::path::mapped(&commands, |p| fit.to_card(p));
            format!("path d=\"{}\"", crate::path::write(&on_card))
        } else {
            match style.as_str() {
                "line" | "polygon" | "curve" => {
                    filled = style == "polygon";
                    let d = crate::path::from_points(&text("points"), &style);
                    if d.is_empty() {
                        return;
                    }
                    if let Ok(commands) = crate::path::parse(&d) {
                        // GRC-17: how far the point and the back corners are
                        // from the line's end, as the page draws them.
                        let size = number("arrowsize", 3.0);
                        let tip = (size + 2.0 + line * (1.0 + size / 8.0)).floor();
                        for (on, start) in [("startarrow", true), ("endarrow", false)] {
                            if self.is_on(id, on) && line > 0.0 {
                                let fill = paint("fill", &stroke);
                                if let Some((head, around)) =
                                    arrow_head(&commands, start, tip, &fill)
                                {
                                    heads += &head;
                                    picture.cover(around);
                                }
                            }
                        }
                    }
                    format!("path d=\"{d}\"")
                }
                "regular" => {
                    let sides = number("polysides", 4.0).round().max(3.0);
                    let corner = |i: usize| {
                        let turn = number("angle", 0.0).to_radians();
                        let a = turn + std::f64::consts::TAU * i as f64 / sides;
                        format!("{} {}", num(cx + rx * a.cos()), num(cy + ry * a.sin()))
                    };
                    let corners: Vec<_> = (0..sides as usize).map(corner).collect();
                    format!("path d=\"M{} Z\"", corners.join(" L"))
                }
                "oval" if number("arcangle", 360.0) < 360.0 => {
                    // Counterclockwise from its angle (GRC-10).
                    let (start, arc) = (number("angle", 0.0), number("arcangle", 360.0).max(0.0));
                    let at = |deg: f64| {
                        let (sin, cos) = deg.to_radians().sin_cos();
                        format!("{} {}", num(cx + rx * cos), num(cy - ry * sin))
                    };
                    let large = u8::from(arc > 180.0);
                    let curve = format!("A{} {} 0 {large} 0 {}", num(rx), num(ry), at(start + arc));
                    if fill.is_empty() {
                        format!("path d=\"M{} {curve}\"", at(start))
                    } else {
                        let middle = format!("{} {}", num(cx), num(cy));
                        format!("path d=\"M{middle} L{} {curve} Z\"", at(start))
                    }
                }
                "oval" => format!(
                    "ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"",
                    num(cx),
                    num(cy),
                    num(rx),
                    num(ry)
                ),
                _ => {
                    let mut e = format!(
                        "rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"",
                        num(l + half),
                        num(t + half),
                        num(2.0 * rx),
                        num(2.0 * ry)
                    );
                    if style == "roundrect" {
                        let radius = (number("roundradius", 15.0) - half).max(0.0);
                        e += &format!(" rx=\"{}\"", num(radius));
                    }
                    e
                }
            }
        };
        let fill_with = if filled { fill_with } else { String::new() };
        let with = |what: &str, tile: &Option<String>, color: &str| match tile {
            Some(url) if !color.is_empty() => format!(" {what}=\"{url}\""),
            _ => paint(what, color),
        };
        let filling = if fill.is_empty() {
            &line_tile
        } else {
            &fill_tile
        };
        picture.body += &format!("<{element}{}{rule}", with("fill", filling, &fill_with));
        if line > 0.0 {
            picture.body += &format!(
                "{} stroke-width=\"{}\" stroke-linejoin=\"{}\" stroke-linecap=\"{}\"",
                with("stroke", &line_tile, &stroke),
                num(line),
                text("joinstyle"),
                text("capstyle")
            );
            // GRC-31
            if text("joinstyle") == "miter" {
                let limit = text("miterlimit");
                picture.body += &format!(" stroke-miterlimit=\"{limit}\"");
            }
            if !text("dashes").is_empty() {
                let dashes = text("dashes").replace(',', " ");
                picture.body += &format!(" stroke-dasharray=\"{dashes}\"");
            }
        }
        picture.body += "/>\n";
        picture.body += &heads;
        picture.cover([l, t, r, b]);
        if matches!(style.as_str(), "polygon" | "curve") && text("svgpath").is_empty() {
            self.draw_markers(id, look, picture);
        }
    }

    /// A small shape at each of a polygon's or curve's points (GRC-15): its
    /// 0,0 is on the point, as observed in OXT-Beyond (2026-12-20).
    fn draw_markers(&self, id: ObjId, look: &Look, picture: &mut Picture) {
        let text = |p: &str| self.world.get_prop(id, p).unwrap_or_default();
        let places = |p: &str| -> Vec<Option<(f64, f64)>> {
            let text = text(p);
            let place = |line: &str| {
                let (x, y) = line.split_once(',')?;
                Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
            };
            text.lines().map(place).collect()
        };
        let marker = places("markerpoints");
        if !self.is_on(id, "markerdrawn") || marker.is_empty() {
            return;
        }
        let color = |p: &str| self.color_for(id, p, look).unwrap_or_default();
        let fill = match self.is_on(id, "markerfilled") {
            true => paint("fill", &color("bordercolor")),
            false => paint("fill", ""),
        };
        let line: f64 = text("markerlinesize").trim().parse().unwrap_or(1.0);
        let outline = match line > 0.0 {
            true => format!(
                "{} stroke-width=\"{}\"",
                paint("stroke", &color("hilitecolor")),
                num(line)
            ),
            false => String::new(),
        };
        for (x, y) in places("points").into_iter().flatten() {
            let mut d = String::new();
            let mut pen = 'M';
            for place in &marker {
                // A blank line starts another piece.
                let Some((mx, my)) = place else {
                    pen = 'M';
                    continue;
                };
                let (px, py) = (x + mx, y + my);
                d += &format!("{pen}{} {}", num(px), num(py));
                pen = 'L';
                let half = line.max(0.0) / 2.0;
                picture.cover([px - half, py - half, px + half, py + half]);
            }
            picture.body += &format!("<path d=\"{d}\"{fill}{outline}/>\n");
        }
    }
}

/// An arrow's head at an end of a line, a shape of its own: its point `tip`
/// pixels past the line's end (GRC-17). With it, a rect it fits in, whichever
/// way it points, so that the picture isn't cut off at the line's end.
fn arrow_head(
    commands: &[crate::path::Command],
    start: bool,
    tip: f64,
    fill: &str,
) -> Option<(String, [f64; 4])> {
    // Every place on the line, in order; a curve's control points tell its
    // direction at the end.
    let mut points: Vec<(f64, f64)> = commands
        .iter()
        .flat_map(|c| c.args.as_chunks::<2>().0.iter().map(|p| (p[0], p[1])))
        .collect();
    if start {
        points.reverse();
    }
    let end = *points.last()?;
    let before = points.iter().rev().find(|p| **p != end)?;
    let angle = (end.1 - before.1).atan2(end.0 - before.0);
    let (sin, cos) = angle.sin_cos();
    let corner = |x: f64, y: f64| {
        format!(
            "{} {}",
            num(end.0 + x * cos - y * sin),
            num(end.1 + x * sin + y * cos)
        )
    };
    let back = (tip * std::f64::consts::FRAC_1_SQRT_2).floor();
    let corners = [corner(-back, -back), corner(tip, 0.0), corner(-back, back)];
    Some((
        format!("<path d=\"M{} Z\"{fill}/>\n", corners.join(" L")),
        [end.0 - tip, end.1 - tip, end.0 + tip, end.1 + tip],
    ))
}
