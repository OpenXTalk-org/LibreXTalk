//! AddColor's colors (MHC-22): HyperCard 2.x's Color Tools stored a card's
//! colors in an `HCcd` resource and a background's in an `HCbg`, each
//! numbered as its card or background, and the AddColor external painted
//! them over the black-and-white card. The import turns them into parts
//! libreXTalk draws itself, so a stack shows its colors from the start.
//!
//! The layout is from "AddColor resource format" on hypercard.org, written
//! up by Mister Z (docs only, see CLEANROOM.md): a resource is records one
//! after another, each starting with a byte whose low seven bits are its
//! kind and whose top bit hides it; numbers are big-endian, colors 0 to
//! 65535 a channel.
//!
//! - 1, a button, and 2, a field: its id, a bevel, red, green, blue.
//!   The bevel's depth is its low byte: real stacks (HyperGASP Tour 2.4,
//!   observed 2026-12-24) put other numbers in the high byte, another color
//!   tool's settings perhaps, which aren't read and are noted.
//! - 3, a rectangle: top, left, bottom, right, a bevel, red, green, blue.
//! - 4, a picture: top, left, bottom, right, whether it is transparent,
//!   and its name (a length, then the name), a PICT resource or a file.
//!
//! AddColor drew every color into a picture of its own, background then
//! card, and laid it over the card so that white took the color and black
//! stayed black ("darken only"). The `blendMultiply` ink does the same for
//! each colored part, so:
//!
//! - a button or field gets a colored rectangle just beneath it, which
//!   colors what shows through it, and an opaque one takes the color as
//!   its backColor (its white face is what AddColor colored);
//! - a rectangle or picture is put at the bottom of its card or background,
//!   above its painting and beneath its buttons and fields, so it never
//!   catches their clicks.
//!
//! An opaque picture covered the colors beneath it, so it is drawn with the
//! usual ink; a transparent one darkens, as a color does.
//!
//! A difference, written in the notes: a card's colors are above the
//! background's buttons and fields, so they may catch clicks meant for
//! them.

use crate::build::{set, sort_props};
use crate::macroman;
use std::collections::HashMap;
use xt_core::{PartNode, Pixels, Value};
use xt_macfile::resource::Resource;

/// One AddColor record.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Record {
    pub hidden: bool,
    pub what: What,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum What {
    /// A button (`field` false) or field, by its HyperCard id.
    Part {
        field: bool,
        id: i16,
        bevel: i16,
        rgb: [u16; 3],
    },
    /// A colored rectangle: left, top, right, bottom.
    Rect {
        rect: [i16; 4],
        bevel: i16,
        rgb: [u16; 3],
    },
    /// A picture, by name, in a rectangle.
    Picture {
        rect: [i16; 4],
        transparent: bool,
        name: String,
    },
}

/// Read one resource's records. A record cut short ends the list, and the
/// reason is given back.
pub(crate) fn parse(data: &[u8]) -> (Vec<Record>, Option<String>) {
    let mut out = Vec::new();
    let mut at = 0;
    let u16_at = |p: usize| data.get(p..p + 2).map(|b| u16::from_be_bytes([b[0], b[1]]));
    while at < data.len() {
        let kind = data[at] & 0x7F;
        let hidden = data[at] & 0x80 != 0;
        let need = match kind {
            1 | 2 => 11,
            3 => 17,
            4 => 11 + usize::from(*data.get(at + 10).unwrap_or(&0)),
            _ => return (out, Some(format!("a record of an unknown kind ({kind})"))),
        };
        if at + need > data.len() {
            return (out, Some("a record is cut short".to_string()));
        }
        let n = |i: usize| u16_at(at + 1 + 2 * i).unwrap_or(0);
        let rect = |i: usize| -> [i16; 4] {
            // Stored top, left, bottom, right; kept as left, top, right, bottom.
            let v: Vec<i16> = (i..i + 4).map(|k| n(k) as i16).collect();
            [v[1], v[0], v[3], v[2]]
        };
        let what = match kind {
            1 | 2 => What::Part {
                field: kind == 2,
                id: n(0) as i16,
                bevel: n(1) as i16,
                rgb: [n(2), n(3), n(4)],
            },
            3 => What::Rect {
                rect: rect(0),
                bevel: n(4) as i16,
                rgb: [n(5), n(6), n(7)],
            },
            _ => What::Picture {
                rect: rect(0),
                transparent: data[at + 9] != 0,
                name: macroman::to_text(&data[at + 11..at + need]),
            },
        };
        out.push(Record { hidden, what });
        at += need;
    }
    (out, None)
}

/// A color as libreXTalk writes one: 0 to 255 a channel.
fn color(rgb: [u16; 3]) -> String {
    let [r, g, b] = rgb.map(|c| c >> 8);
    format!("{r},{g},{b}")
}

/// The color mixed toward white (`toward` 255) or black (0), half way:
/// a bevel's lit and shaded edges.
fn shade(rgb: [u16; 3], toward: u16) -> String {
    color(rgb.map(|c| ((u32::from(c) + u32::from(toward) * 257) / 2) as u16))
}

/// A colored rectangle drawn with the darkening ink.
fn color_node(rect: [i16; 4], bevel: i16, rgb: [u16; 3], hidden: bool) -> PartNode {
    // A high byte is something else filling it (a texture, perhaps), drawn
    // without it: its own color alone was only what remained of it, and a
    // whole card of black hides everything (HyperGASP Tour 2.4).
    let unread = bevel & !0xFF != 0;
    let bevel = bevel & 0xFF;
    let mut node = PartNode {
        kind: "graphic".to_string(),
        ..PartNode::default()
    };
    set(&mut node, "name", "AddColor");
    set(&mut node, "style", "rectangle");
    let [l, t, r, b] = rect;
    set(&mut node, "rect", format!("{l},{t},{r},{b}"));
    if !unread {
        set(&mut node, "filled", "true");
        set(&mut node, "opaque", "true");
        set(&mut node, "backcolor", color(rgb));
    }
    set(&mut node, "ink", "blendMultiply");
    if bevel > 0 {
        set(&mut node, "showborder", "true");
        set(&mut node, "threed", "true");
        set(&mut node, "borderwidth", bevel.to_string());
        set(&mut node, "topcolor", shade(rgb, 255));
        set(&mut node, "bottomcolor", shade(rgb, 0));
    } else {
        set(&mut node, "showborder", "false");
        set(&mut node, "linesize", "0");
    }
    if hidden {
        set(&mut node, "visible", "false");
    }
    node
}

/// Where a part's rect is, as left, top, right, bottom.
fn rect_of(node: &PartNode) -> Option<[i16; 4]> {
    let (_, v) = node.props.iter().find(|(k, _)| k == "rect")?;
    let n: Vec<i16> = v
        .text()
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    (n.len() == 4).then(|| [n[0], n[1], n[2], n[3]])
}

fn prop<'a>(node: &'a PartNode, name: &str) -> Option<&'a str> {
    node.props
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.text())
}

/// Color the stack's cards and backgrounds from their AddColor resources
/// (MHC-22). `pictures` are the stack's PICT resources by name, lowercase.
/// Gives back how many resources were used.
pub(crate) fn apply(
    stack: &mut PartNode,
    rsrc: &[Resource],
    pictures: &HashMap<String, Pixels>,
    notes: &mut Vec<String>,
) -> usize {
    let mut next = max_id(stack) + 1;
    let mut used = 0;
    let mut missing_parts = 0;
    let mut files: Vec<String> = Vec::new();
    let mut covering = false;
    let mut extra = false;
    let mut no_layer = 0;
    // The background parts' rects, for the note on clicks.
    let background_parts: HashMap<i64, Vec<[i16; 4]>> = stack
        .children
        .iter()
        .filter(|n| n.kind == "background")
        .map(|bg| {
            let rects = bg
                .children
                .iter()
                .filter(|c| c.kind == "button" || c.kind == "field")
                .filter_map(rect_of)
                .collect();
            (bg.id, rects)
        })
        .collect();
    for r in rsrc {
        let layer_kind = match &r.kind {
            b"HCcd" => "card",
            b"HCbg" => "background",
            _ => continue,
        };
        // Colors left behind by a card or background since deleted.
        let Some(layer) = stack
            .children
            .iter_mut()
            .find(|n| n.kind == layer_kind && n.id == i64::from(r.id))
        else {
            no_layer += 1;
            continue;
        };
        used += 1;
        let (records, broken) = parse(&r.data);
        if let Some(why) = broken {
            notes.push(format!(
                "Some of AddColor's colors for {layer_kind} id {} weren't read: {why}",
                r.id
            ));
        }
        // Rectangles and pictures go above the painting, in their order.
        let mut bottom = layer
            .children
            .iter()
            .take_while(|c| prop(c, "hcpicture") == Some("true"))
            .count();
        let under_bg = layer.background.and_then(|bg| background_parts.get(&bg));
        for rec in records {
            if let What::Part { bevel, .. } | What::Rect { bevel, .. } = &rec.what {
                extra |= bevel & !0xFF != 0;
            }
            let mut node = match &rec.what {
                What::Part {
                    field,
                    id,
                    bevel,
                    rgb,
                } => {
                    let kind = if *field { "field" } else { "button" };
                    let hcid = id.to_string();
                    let Some(at) = layer
                        .children
                        .iter()
                        .position(|c| c.kind == kind && prop(c, "hcid") == Some(&hcid))
                    else {
                        missing_parts += 1;
                        continue;
                    };
                    let part = &mut layer.children[at];
                    let Some(rect) = rect_of(part) else { continue };
                    let opaque = prop(part, "opaque") != Some("false");
                    if opaque && !rec.hidden && bevel & !0xFF == 0 {
                        set(part, "backcolor", color(*rgb));
                        sort_props(part);
                    }
                    let mut node = color_node(rect, *bevel, *rgb, rec.hidden);
                    node.id = next;
                    next += 1;
                    sort_props(&mut node);
                    layer.children.insert(at, node);
                    if at < bottom {
                        bottom += 1;
                    }
                    continue;
                }
                What::Rect { rect, bevel, rgb } => color_node(*rect, *bevel, *rgb, rec.hidden),
                What::Picture {
                    rect,
                    transparent,
                    name,
                } => {
                    let Some(pixels) = pictures.get(&name.to_lowercase()) else {
                        files.push(name.clone());
                        continue;
                    };
                    let mut node = PartNode {
                        kind: "image".to_string(),
                        ..PartNode::default()
                    };
                    set(&mut node, "name", name.clone());
                    let [l, t, r, b] = *rect;
                    set(&mut node, "rect", format!("{l},{t},{r},{b}"));
                    // A transparent one darkens what is under it; an opaque
                    // one covered the colors beneath, so it is drawn as it is.
                    if *transparent {
                        set(&mut node, "ink", "blendMultiply");
                    }
                    if rec.hidden {
                        set(&mut node, "visible", "false");
                    }
                    node.props.push((
                        "text".to_string(),
                        Value::from(xt_image::encode_png(pixels)),
                    ));
                    node
                }
            };
            let rect = match &rec.what {
                What::Rect { rect, .. } | What::Picture { rect, .. } => *rect,
                What::Part { .. } => unreachable!("parts were placed above"),
            };
            if !rec.hidden && under_bg.is_some_and(|parts| parts.iter().any(|p| overlap(*p, rect)))
            {
                covering = true;
            }
            node.id = next;
            next += 1;
            sort_props(&mut node);
            layer.children.insert(bottom, node);
            bottom += 1;
        }
    }
    if no_layer > 0 {
        notes.push(format!(
            "{no_layer} of AddColor's resources are for cards or backgrounds the stack no longer has, and were left out"
        ));
    }
    if extra {
        notes.push(
            "Some of AddColor's colors carry settings beside their bevel that aren't read (another color tool's, a texture perhaps): they are drawn with their bevel only".to_string(),
        );
    }
    if missing_parts > 0 {
        notes.push(format!(
            "{missing_parts} of AddColor's colors name a button or field that isn't there, and were left out"
        ));
    }
    if !files.is_empty() {
        files.sort();
        files.dedup();
        notes.push(format!(
            "AddColor pictures that are files beside the stack, not in it, weren't imported: {}",
            files.join(", ")
        ));
    }
    if covering {
        notes.push(
            "Some of AddColor's colors on cards lie over background buttons or fields, and may catch their clicks".to_string(),
        );
    }
    used
}

fn overlap(a: [i16; 4], b: [i16; 4]) -> bool {
    a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1]
}

/// The highest id among a stack's own cards, backgrounds, and parts.
fn max_id(node: &PartNode) -> i64 {
    node.children
        .iter()
        .filter(|c| c.kind != "stack")
        .map(|c| c.id.max(max_id(c)))
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mhc_22_records_are_read() {
        let mut data = vec![0x01, 0, 5, 0, 2, 0xFF, 0xFF, 0, 0, 0x80, 0x00];
        data.extend([
            0x83, 0, 10, 0, 20, 0, 30, 0, 40, 0, 0, 0, 0, 0xFF, 0xFF, 0, 0,
        ]);
        data.extend([0x04, 0, 1, 0, 2, 0, 3, 0, 4, 1, 3, b'S', b'k', b'y']);
        let (records, broken) = parse(&data);
        assert_eq!(broken, None);
        assert_eq!(
            records,
            [
                Record {
                    hidden: false,
                    what: What::Part {
                        field: false,
                        id: 5,
                        bevel: 2,
                        rgb: [0xFFFF, 0, 0x8000]
                    }
                },
                Record {
                    hidden: true,
                    what: What::Rect {
                        rect: [20, 10, 40, 30],
                        bevel: 0,
                        rgb: [0, 0xFFFF, 0]
                    }
                },
                Record {
                    hidden: false,
                    what: What::Picture {
                        rect: [2, 1, 4, 3],
                        transparent: true,
                        name: "Sky".to_string()
                    }
                },
            ]
        );
        assert_eq!(color([0xFFFF, 0, 0x8000]), "255,0,128");
        // A record cut short ends the list, with a reason.
        let (records, broken) = parse(&data[..15]);
        assert_eq!(records.len(), 1);
        assert!(broken.is_some());
    }
}
