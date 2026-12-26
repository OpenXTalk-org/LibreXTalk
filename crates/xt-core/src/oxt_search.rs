//! OXT-34: a searchField in OpenXTalk's format. OXT has no such control and
//! its combo box can't lose its square box, so the part is saved as a group
//! of controls OXT has: a round rectangle, an SVG icon, a field, a button to
//! clear it, and a list. Small scripts in them do what the page does for a
//! searchField. Opened in libreXTalk, the group is a searchField again.
//!
//! It is black on white, or white on near black in dark mode, by the group's
//! `xtAppearance`: `light`, `dark`, or empty for the system's. The colors are
//! set when the card opens and as the field gets or loses the focus, when
//! the outline is the focusColor. The round rectangle is in a group of its
//! own, as OXT tells groups, and no other controls, that their card opens;
//! the person's script stays alone in the outer group.

use crate::objects::PartNode;
use crate::value::Value;

/// The part this is for, in lowercase.
pub(crate) const KIND: &str = "searchfield";

/// The group's custom property with the list the field finds things in: a
/// button's `text`, which a group doesn't have.
const ITEMS: &str = "xtitems";

/// A cross in a disc, our own drawing.
const CLEAR_PATH: &str = "M12,2 A10,10 0 1,1 12,22 A10,10 0 1,1 12,2 Z M8.5,7 L7,8.5 L10.5,12 L7,15.5 L8.5,17 L12,13.5 L15.5,17 L17,15.5 L13.5,12 L17,8.5 L15.5,7 L12,10.5 Z";

/// The person's script is the group's: `textChanged`, `openField`, and
/// `closeField` go up to it, and `menuPick` is sent to it.
const TEXT_SCRIPT: &str = r#"on textChanged
   local tGroup, tItem, tFound
   put the long id of the owner of me into tGroup
   set the label of tGroup to the text of me
   if the text of me is not empty then
      repeat for each line tItem in the xtItems of tGroup
         if tItem contains the text of me then put tItem & return after tFound
      end repeat
      delete the last char of tFound
   end if
   xtShowList tFound
   pass textChanged
end textChanged

command xtShowList pItems
   local tGroup
   put the long id of the owner of me into tGroup
   set the visible of widget "xtClear" of tGroup to (the text of me is not empty)
   put pItems into field "xtList" of tGroup
   if pItems is not empty then set the hilitedLine of field "xtList" of tGroup to 1
   set the visible of field "xtList" of tGroup to (pItems is not empty)
end xtShowList

command xtPick pItem
   put pItem into me
   set the label of the owner of me to pItem
   xtShowList empty
   dispatch "menuPick" to the owner of me with pItem
end xtPick

on returnInField
   local tGroup
   put the long id of the owner of me into tGroup
   if the visible of field "xtList" of tGroup then
      xtPick the hilitedText of field "xtList" of tGroup
   else
      pass returnInField
   end if
end returnInField

on arrowKey pKey
   local tGroup, tLine
   put the long id of the owner of me into tGroup
   if pKey is not among the items of "up,down" then pass arrowKey
   if not the visible of field "xtList" of tGroup then
      if pKey is "down" then xtShowList the xtItems of tGroup
      exit arrowKey
   end if
   put the hilitedLine of field "xtList" of tGroup into tLine
   if pKey is "down" then add 1 to tLine
   else subtract 1 from tLine
   put max(1, min(tLine, the number of lines of field "xtList" of tGroup)) into tLine
   set the hilitedLine of field "xtList" of tGroup to tLine
end arrowKey

on escapeKey
   xtShowList empty
end escapeKey

on openField
   xtLookWith true
   pass openField
end openField

on closeField
   xtLookWith false
   pass closeField
end closeField

on exitField
   xtLookWith false
   pass exitField
end exitField

command xtLookWith pFocused
   local tGroup
   put the long id of the owner of me into tGroup
   dispatch "xtLook" to group "xtBack" of tGroup with pFocused
end xtLookWith"#;

/// The inner group's: the colors, by the outer group's `xtAppearance`.
const LOOK_SCRIPT: &str = r#"on preOpenControl
   xtLook false
   pass preOpenControl
end preOpenControl

on xtLook pFocused
   local tGroup, tMode, tBack, tInk, tLine
   put the long id of the owner of me into tGroup
   put the xtAppearance of tGroup into tMode
   if tMode is empty then put the systemAppearance into tMode
   if tMode is "dark" then
      put "22,22,22" into tBack
      put "255,255,255" into tInk
      put "110,110,110" into tLine
   else
      put "255,255,255" into tBack
      put "0,0,0" into tInk
      put "170,170,170" into tLine
   end if
   if pFocused is true then put the effective focusColor of field "xtText" of tGroup into tLine
   lock screen
   set the backgroundColor of graphic "xtGround" of me to tBack
   set the foregroundColor of graphic "xtGround" of me to tLine
   if pFocused is true then set the lineSize of graphic "xtGround" of me to 2
   else set the lineSize of graphic "xtGround" of me to 1
   set the foregroundColor of field "xtText" of tGroup to tInk
   set the foregroundColor of widget "xtClear" of tGroup to tInk
   if there is a widget "xtIcon" of tGroup then set the foregroundColor of widget "xtIcon" of tGroup to tInk
   set the backgroundColor of field "xtList" of tGroup to tBack
   set the foregroundColor of field "xtList" of tGroup to tInk
   unlock screen
end xtLook"#;

const CLEAR_SCRIPT: &str = r#"on mouseUp
   local tGroup
   put the long id of the owner of me into tGroup
   put empty into field "xtText" of tGroup
   dispatch "textChanged" to field "xtText" of tGroup
   focus on field "xtText" of tGroup
end mouseUp"#;

const LIST_SCRIPT: &str = r#"on mouseUp
   dispatch "xtPick" to field "xtText" of the owner of me with the hilitedText of me
end mouseUp"#;

/// Take a property out of a node, if it has it.
fn take(node: &mut PartNode, name: &str) -> Option<Value> {
    let at = node.props.iter().position(|(k, _)| k == name)?;
    Some(node.props.remove(at).1)
}

fn put(node: &mut PartNode, name: &str, value: impl Into<Value>) {
    node.props.push((name.to_string(), value.into()));
}

/// The searchField's node, still a button, as a group. `icon` is its
/// `iconPath`, its own or the part's, `rect` its rect (a node leaves out one
/// that is the default), and `last_id` the highest id in use, which the new
/// controls go on from.
pub(crate) fn to_group(node: &mut PartNode, icon: &str, rect: &str, last_id: &mut i64) {
    let rect: Vec<i64> = rect
        .split(',')
        .filter_map(|n| n.trim().parse().ok())
        .collect();
    let [l, t, r, b] = rect[..] else {
        return; // Every button has a rect.
    };
    for name in [
        "style",
        "menumode",
        "showborder",
        "opaque",
        "threed",
        "margins",
    ] {
        take(node, name);
    }
    if let Some(items) = take(node, "text") {
        put(node, ITEMS, items);
    }
    let label = node.props.iter().find(|(k, _)| k == "label");
    let label = label.map(|(_, v)| v.text().to_string()).unwrap_or_default();
    node.kind = "group".to_string();
    take(node, "rect");
    put(node, "rect", [l, t, r, b].map(|n| n.to_string()).join(","));
    put(node, "margins", "0");

    let mut child =
        |kind: &str, name: &str, rect: [i64; 4], props: &[(&str, &str)], script: &str| {
            *last_id += 1;
            let mut made = PartNode {
                kind: kind.to_string(),
                id: *last_id,
                script: script.to_string(),
                ..PartNode::default()
            };
            put(&mut made, "name", name);
            put(&mut made, "rect", rect.map(|n| n.to_string()).join(","));
            for (key, value) in props {
                put(&mut made, key, *value);
            }
            made.props.sort_by(|a, b| a.0.cmp(&b.0));
            node.children.push(made);
        };
    let middle = (t + b) / 2;
    let has_icon = !icon.trim().is_empty();
    let start = if has_icon { l + 24 } else { l + 8 };
    let round = (b - t).to_string();
    child(
        "group",
        "xtBack",
        [l, t, r, b],
        &[("margins", "0")],
        LOOK_SCRIPT,
    );
    child(
        "graphic",
        "xtGround",
        [l, t, r, b],
        &[
            ("style", "roundRect"),
            ("roundradius", &round),
            ("linesize", "1"),
            ("filled", "true"),
        ],
        "",
    );
    let drawn = |path| {
        [
            ("svgpath", path),
            ("linesize", "0"),
            ("maintainaspectratio", "true"),
        ]
    };
    if has_icon {
        let at = [l + 8, middle - 7, l + 22, middle + 7];
        child("graphic", "xtIcon", at, &drawn(icon), "");
    }
    child(
        "field",
        "xtText",
        [start, middle - 9, r - 22, middle + 11],
        &[
            ("text", &label),
            ("showborder", "false"),
            ("opaque", "false"),
            ("threed", "false"),
            ("showfocusborder", "false"),
            ("dontwrap", "true"),
            ("autotab", "true"),
            ("margins", "3"),
        ],
        TEXT_SCRIPT,
    );
    let shown = if label.is_empty() { "false" } else { "true" };
    let mut clear = drawn(CLEAR_PATH).to_vec();
    clear.push(("visible", shown));
    child(
        "graphic",
        "xtClear",
        [r - 20, middle - 6, r - 8, middle + 6],
        &clear,
        CLEAR_SCRIPT,
    );
    child(
        "field",
        "xtList",
        [l, b + 2, r, b + 82],
        &[
            ("visible", "false"),
            ("locktext", "true"),
            ("listbehavior", "true"),
            ("dontwrap", "true"),
            ("vscrollbar", "true"),
        ],
        LIST_SCRIPT,
    );
    // The round rectangle, made second, goes in the inner group.
    let ground = node.children.remove(1);
    node.children[0].children.push(ground);
}

/// A group `to_group` made, as the searchField's button again. The round
/// rectangle has its rect, as the group may have been saved with its list
/// showing.
pub(crate) fn from_group(node: &mut PartNode) {
    let is_ground = |c: &&PartNode| {
        c.props
            .iter()
            .any(|(k, v)| k == "name" && v.text() == "xtGround")
    };
    let rect = node
        .children
        .iter()
        .flat_map(|c| &c.children)
        .find(is_ground)
        .and_then(|c| c.props.iter().find(|(k, _)| k == "rect"))
        .map(|(_, v)| v.clone());
    node.children.clear();
    for name in ["showborder", "opaque", "threed", "margins"] {
        take(node, name);
    }
    if let Some(rect) = rect {
        take(node, "rect");
        put(node, "rect", rect);
    }
    if let Some(items) = take(node, ITEMS) {
        put(node, "text", items);
    }
    node.kind = "button".to_string();
    put(node, "style", "menu");
    put(node, "menumode", "comboBox");
}
