//! Turning what [`crate::format`] read into a libreXTalk stack tree, the
//! same [`PartNode`] tree the OpenXTalk import makes (MHC-10 to MHC-13).
//!
//! HC's `hc_importe.c` does this for HC's own objects; this is written for
//! libreXTalk's tree, following its choices.

use crate::format::{Content, Layer, Part, Stak};
use std::collections::HashMap;
use xt_core::{PartNode, Value};

/// Add a property when it has a value.
pub(crate) fn set(node: &mut PartNode, name: &str, value: impl Into<String>) {
    let value = value.into();
    if !value.is_empty() {
        node.props.push((name.to_string(), Value::from(value)));
    }
}

fn set_true(node: &mut PartNode, name: &str, on: bool) {
    if on {
        set(node, name, "true");
    }
}

/// QuickDraw's style bits as HyperTalk's text style words.
pub fn style_words(bits: u8) -> String {
    const WORDS: [&str; 8] = [
        "bold",
        "italic",
        "underline",
        "outline",
        "shadow",
        "condense",
        "extend",
        "group",
    ];
    let words: Vec<&str> = (0..8)
        .filter(|k| bits >> k & 1 == 1)
        .map(|k| WORDS[k])
        .collect();
    if words.is_empty() {
        "plain".to_string()
    } else {
        words.join(",")
    }
}

/// The whole stack (MHC-10). Fresh ids start above `floor` too: above the
/// ids of the stack's icons (MHC-16), so an image made here never takes an
/// icon's number.
pub fn stack(stak: Stak, floor: i64) -> PartNode {
    let mut notes = stak.notes.clone();
    let mut node = PartNode {
        kind: "stack".to_string(),
        // HyperCard stacks have no id; the engine gives one.
        id: 0,
        script: stak.script.clone(),
        imported: true,
        ..PartNode::default()
    };
    // HyperCard's addressing: `field 1` is a card field (OBJ-30).
    set(&mut node, "hcaddressing", "true");
    // And its message path: a handler that goes to another card finds that
    // card's handlers too (DYN-1).
    set(&mut node, "dynamicpaths", "true");
    // VER-6: `the version of this stack`, HyperCard's five items; the fifth,
    // when it was last changed, isn't in the file, so it is left empty.
    let versions: Vec<String> = stak.versions.iter().map(|v| format!("{v:08X}")).collect();
    set(&mut node, "version", format!("{},", versions.join(",")));
    // MHC-23 (maintainer, 2026-12-24): HyperCard had no dark mode, so its
    // stacks open light whatever the system's appearance is.
    set(&mut node, "stackappearance", "light");
    set(
        &mut node,
        "rect",
        format!("0,0,{},{}", stak.width, stak.height),
    );

    // Buttons and fields get fresh ids: in HyperCard a part's id is unique
    // only on its card or background, and libreXTalk's ids are unique in
    // the stack (MHC-11). Each keeps its HyperCard id as `hcID`, which
    // scripts use (OBJ-43). Cards and backgrounds keep theirs.
    let mut next_id = stak
        .cards
        .iter()
        .chain(&stak.backgrounds)
        .map(|layer| i64::from(layer.id))
        .max()
        .unwrap_or(0)
        .max(floor)
        + 1;
    // (background id, part id) → the new id, for the cards' own texts.
    let mut background_parts: HashMap<(i32, i32), i64> = HashMap::new();

    for background in &stak.backgrounds {
        let mut bg = layer_node("background", background);
        // Its picture is at the bottom of the background (MHC-14).
        if let Some(picture) = picture_node(&stak, background, next_id, &mut notes) {
            next_id += 1;
            bg.children.push(picture);
        }
        for part in &background.parts {
            let id = next_id;
            next_id += 1;
            background_parts.insert((background.id, part.id), id);
            let mut control = part_node(part, id, true, &mut notes);
            // A background field's own text is shown only when it is shared;
            // otherwise each card has its own (OBJ-32).
            if part.button || part.shared_text {
                if let Some(text) = text_of(&background.contents, part.id, false) {
                    set(&mut control, "text", text);
                }
            }
            bg.children.push(control);
        }
        orphan_texts(&background.contents, &background.parts, false, &mut notes);
        node.children.push(bg);
    }

    for card in &stak.cards {
        let mut cd = layer_node("card", card);
        set_true(&mut cd, "marked", card.marked);
        // Its picture is above the background and under the card's parts
        // (MHC-14): the background comes first on a card.
        if let Some(picture) = picture_node(&stak, card, next_id, &mut notes) {
            next_id += 1;
            cd.children.push(picture);
        }
        if stak.backgrounds.iter().any(|b| b.id == card.background) {
            cd.background = Some(i64::from(card.background));
        } else {
            notes.push("Some cards name a background the stack doesn't have".to_string());
        }
        for part in &card.parts {
            let mut control = part_node(part, next_id, false, &mut notes);
            next_id += 1;
            let own = card
                .contents
                .iter()
                .find(|c| c.part == part.id && !c.of_background);
            match own {
                // MHC-26: a IIGS button's hilite, kept as a record.
                Some(c) if part.button && c.hilite.is_some() => {
                    set(
                        &mut control,
                        "hilite",
                        if c.hilite == Some(true) {
                            "true"
                        } else {
                            "false"
                        },
                    );
                }
                Some(c) => set(&mut control, "text", c.text.clone()),
                None => {}
            }
            cd.children.push(control);
        }
        orphan_texts(&card.contents, &card.parts, false, &mut notes);
        // The card's own text for its background's fields (OBJ-32).
        for content in card.contents.iter().filter(|c| c.of_background) {
            let button = stak
                .backgrounds
                .iter()
                .find(|b| b.id == card.background)
                .and_then(|b| b.parts.iter().find(|p| p.id == content.part))
                .is_some_and(|p| p.button);
            match background_parts.get(&(card.background, content.part)) {
                // MHC-26: a IIGS background button's hilite on this card.
                Some(id) if button && content.hilite.is_some() => {
                    let on = content.hilite == Some(true);
                    cd.own.push((
                        *id,
                        "hilite".to_string(),
                        Value::from(if on { "true" } else { "false" }),
                    ));
                }
                Some(id) => {
                    cd.own
                        .push((*id, "text".to_string(), Value::from(content.text.clone())))
                }
                None => notes.push("Some text belongs to no button or field".to_string()),
            }
        }
        cd.own.sort_by_key(|(id, _, _)| *id);
        node.children.push(cd);
    }

    let layers = || stak.cards.iter().chain(&stak.backgrounds);
    if layers()
        .flat_map(|l| &l.contents)
        .any(|c| !c.runs.is_empty())
    {
        notes.push("Text styles in fields aren't kept yet; the text is".to_string());
    }
    let mut seen = std::collections::HashSet::new();
    notes.retain(|n| seen.insert(n.clone()));
    node.notes = notes;
    sort_props(&mut node);
    node
}

/// A card or background, without its parts.
fn layer_node(kind: &str, layer: &Layer) -> PartNode {
    let mut node = PartNode {
        kind: kind.to_string(),
        id: i64::from(layer.id),
        script: layer.script.clone(),
        ..PartNode::default()
    };
    set(&mut node, "name", layer.name.clone());
    set_true(&mut node, "dontsearch", layer.dont_search);
    set_true(&mut node, "cantdelete", layer.cant_delete);
    if !layer.show_pict {
        set(&mut node, "showpict", "false");
    }
    node
}

/// MHC-28: the colors of a IIGS layer's picture: its own, else its
/// background's, else the stack's, else the standard 640-mode ones (a
/// background's `background` is 0, so it has none).
pub(crate) fn iigs_palette(stak: &Stak, layer: &Layer) -> [u16; 16] {
    let background = stak
        .backgrounds
        .iter()
        .find(|b| layer.background != 0 && b.id == layer.background);
    layer
        .palette
        .or(background.and_then(|b| b.palette))
        .or(stak.palette)
        .unwrap_or(crate::iigs_paint::STANDARD_640)
}

/// A card's or background's picture as an image (MHC-14). `hcPicture`
/// marks it: it isn't
/// counted among the parts, clicks go through it to what is under it, and
/// the layer's `showPict` shows and hides it, as in HyperCard (decided
/// 2026-12-05, `docs/design/mhc-import.md`).
fn picture_node(stak: &Stak, layer: &Layer, id: i64, notes: &mut Vec<String>) -> Option<PartNode> {
    if layer.bitmap == 0 {
        return None;
    }
    let Some(block) = stak.bitmaps.get(&layer.bitmap) else {
        notes.push("Some cards or backgrounds name a picture the stack doesn't have".to_string());
        return None;
    };
    // MHC-28: a IIGS picture is in 640 mode, in the colors of its own
    // color set, else its background's, else the stack's, else the
    // standard ones (a background's `background` is 0, so it has none).
    let decoded = if stak.iigs {
        crate::iigs_paint::decode(block, &iigs_palette(stak, layer)).map(|picture| {
            if picture.partial_mask {
                notes.push(
                    "Some HyperCard IIGS pictures have masks that are partly set, shown here as opaque"
                        .to_string(),
                );
            }
            picture.pixels
        })
    } else {
        crate::woba::decode(block)
    };
    let pixels = match decoded {
        Ok(p) => p,
        Err(why) => {
            notes.push(format!(
                "The picture of card or background id {} wasn't kept: {why}",
                layer.id
            ));
            return None;
        }
    };
    let mut node = PartNode {
        kind: "image".to_string(),
        id,
        ..PartNode::default()
    };
    set(&mut node, "hcpicture", "true");
    set(
        &mut node,
        "rect",
        format!("0,0,{},{}", pixels.width, pixels.height),
    );
    // Painted at one bit a pixel: drawn bigger, it stays sharp (IMG-16).
    set(&mut node, "resizequality", "normal");
    if !layer.show_pict {
        set(&mut node, "visible", "false");
    }
    node.props.push((
        "text".to_string(),
        Value::from(xt_image::encode_png(&pixels)),
    ));
    sort_props(&mut node);
    Some(node)
}

/// A button or field (MHC-12). Only what differs from HyperCard's defaults
/// for a new part is written.
fn part_node(part: &Part, id: i64, on_background: bool, notes: &mut Vec<String>) -> PartNode {
    let mut node = PartNode {
        kind: if part.button { "button" } else { "field" }.to_string(),
        id,
        script: part.script.clone(),
        ..PartNode::default()
    };
    set(&mut node, "name", part.name.clone());
    // Its HyperCard id, unique only on its card or background, which
    // scripts use with HyperCard's addressing (MHC-11, OBJ-43).
    set(&mut node, "hcid", part.id.to_string());
    let [top, left, bottom, right] = part.rect;
    set(&mut node, "rect", format!("{left},{top},{right},{bottom}"));
    set(&mut node, "style", part.style);
    // PRT-18: HyperCard draws no bevels, and its styles are the flags
    // libreXTalk draws from (a field is drawn from its flags, not its
    // style), as OpenXTalk links them.
    set(&mut node, "threed", "false");
    match part.style.to_lowercase().as_str() {
        "transparent" => {
            set(&mut node, "opaque", "false");
            set(&mut node, "showborder", "false");
        }
        "opaque" => set(&mut node, "showborder", "false"),
        "shadow" => set(&mut node, "shadow", "true"),
        _ => {}
    }
    if !part.visible {
        set(&mut node, "visible", "false");
    }
    // TextEdit's alignment: buttons center by default, fields go left.
    let align = match part.text_align {
        1 => "center",
        -1 => "right",
        _ => "left",
    };
    if align != if part.button { "center" } else { "left" } {
        set(&mut node, "textalign", align);
    }
    if let Some(font) = &part.text_font {
        set(&mut node, "textfont", font.clone());
    }
    if part.text_size > 0 {
        set(&mut node, "textsize", part.text_size.to_string());
    }
    if part.text_style != 0 {
        set(&mut node, "textstyle", style_words(part.text_style));
    }
    if part.button {
        if !part.enabled {
            set(&mut node, "enabled", "false");
        }
        if !part.show_name {
            set(&mut node, "showname", "false");
        }
        set_true(&mut node, "hilite", part.hilite);
        if !part.auto_hilite {
            set(&mut node, "autohilite", "false");
        }
        // Only a background button can have a highlight for each card.
        if on_background && !part.shared_hilite {
            set(&mut node, "sharedhilite", "false");
            notes.push(
                "Background buttons that highlight on each card show the same highlight on every card"
                    .to_string(),
            );
        }
        if part.family != 0 {
            set(&mut node, "family", part.family.to_string());
        }
        // Its icon's number: the stack's ICON resource of that id, made
        // an image with that id in the stack's Icons substack (MHC-16).
        if part.icon != 0 {
            set(&mut node, "icon", part.icon.to_string());
        }
        if part.style == "popup" && part.title_width != 0 {
            set(&mut node, "titlewidth", part.title_width.to_string());
        }
    } else {
        set_true(&mut node, "locktext", part.lock_text);
        set_true(&mut node, "dontwrap", part.dont_wrap);
        set_true(&mut node, "dontsearch", part.dont_search);
        set_true(&mut node, "sharedtext", part.shared_text);
        set_true(&mut node, "autotab", part.auto_tab);
        set_true(&mut node, "showlines", part.show_lines);
        set_true(&mut node, "widemargins", part.wide_margins);
        set_true(&mut node, "autoselect", part.auto_select);
        set_true(&mut node, "multiplelines", part.multiple_lines);
        if part.fixed_line_height {
            set(&mut node, "fixedlineheight", "true");
            if part.text_height > 0 {
                set(&mut node, "textheight", part.text_height.to_string());
            }
        }
        if part.auto_select && part.selected_lines.0 > 0 {
            notes.push("The selected lines of list fields aren't kept".to_string());
        }
    }
    node
}

/// The text of a part on its own layer, if it has any.
fn text_of(contents: &[Content], part: i32, of_background: bool) -> Option<String> {
    contents
        .iter()
        .find(|c| c.part == part && c.of_background == of_background)
        .map(|c| c.text.clone())
}

/// Text for a part the layer doesn't have: real stacks hold some (HC found
/// five in one). Noted, since it can't be kept.
fn orphan_texts(
    contents: &[Content],
    parts: &[Part],
    of_background: bool,
    notes: &mut Vec<String>,
) {
    let orphan = contents
        .iter()
        .filter(|c| c.of_background == of_background)
        .any(|c| !parts.iter().any(|p| p.id == c.part) && !c.text.is_empty());
    if orphan {
        notes.push("Some text belongs to no button or field".to_string());
    }
}

pub(crate) fn sort_props(node: &mut PartNode) {
    node.props.sort_by(|a, b| a.0.cmp(&b.0));
    for child in &mut node.children {
        sort_props(child);
    }
}
