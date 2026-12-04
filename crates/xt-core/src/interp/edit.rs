//! Edit mode (EDM, docs/design/edit-mode.md): changing a stack with the
//! mouse while the pointer tool is chosen. The backend reports presses and
//! drags; what they do is decided here, so every backend edits alike.

use super::*;
use crate::objects::is_group;

/// A press or a dragged box, in card coordinates.
#[derive(Clone, Copy, Debug)]
pub enum EditEvent {
    Press { x: f64, y: f64 },
    Box { rect: [f64; 4] },
}

impl Interpreter {
    /// Does the person edit this stack in its window (EDM-1, EDM-2)?
    /// Palettes and dialogs are always used, so the Tools palette works.
    pub(super) fn is_editing(&self, stack: ObjId) -> bool {
        self.tool == "pointer tool"
            && self.world.mode_of(stack) == "toplevel"
            && !self.is_on(stack, "cantModify")
    }

    fn is_on(&self, id: ObjId, property: &str) -> bool {
        let value = self.world.get_prop(id, property);
        value.is_ok_and(|v| v.eq_ignore_ascii_case("true"))
    }

    /// Can't this be selected with the mouse (EDM-3)? Its own `cantSelect`
    /// says so, or that of its group or card. It then acts as in Browse.
    pub(super) fn cant_select(&self, id: ObjId) -> bool {
        let card = self.world.card_with(id);
        let mut at = Some(id);
        while let Some(object) = at {
            if self.is_on(object, "cantSelect") {
                return true;
            }
            at = self.world.get(object).and_then(|o| o.parent);
        }
        card.is_some_and(|c| self.is_on(c, "cantSelect"))
    }

    /// Is this message from the person held back, because they are editing
    /// its target and not using it (EDM-3)?
    pub(super) fn edit_holds_back(&self, target: ObjId, message: &str) -> bool {
        let message = message.to_lowercase();
        let from_person = ["mouse", "key", "rawkey", "drag"]
            .iter()
            .any(|start| message.starts_with(start))
            || message.ends_with("key")
            || matches!(
                message.as_str(),
                "openfield"
                    | "closefield"
                    | "exitfield"
                    | "returninfield"
                    | "enterinfield"
                    | "linkclicked"
            );
        from_person
            && self
                .world
                .stack_of(target)
                .is_some_and(|s| self.is_editing(s))
            && !self.cant_select(target)
    }

    /// The person pressed or dragged a box on a card they edit (EDM-4).
    /// `extend` (Shift) adds to the selection or takes out of it. Gives
    /// whether something was there; if not, a drag makes a box.
    pub fn edit_event(
        &mut self,
        card: &str,
        event: EditEvent,
        extend: bool,
    ) -> Result<bool, XtError> {
        if !self.can_take_events() {
            return Err(XtError::new("A script is still running"));
        }
        let card = self.world.lookup_ref(card)?;
        let stack = self.world.stack_of(card).ok_or_else(object_gone)?;
        // A script may have chosen Browse since the press.
        if !self.is_editing(stack) {
            return Ok(false);
        }
        let before = self.world.selected.clone();
        let mut chosen = if extend { before.clone() } else { Vec::new() };
        let controls = self.selectable(stack, card);
        let found = match event {
            EditEvent::Press { x, y } => {
                let hit = controls
                    .into_iter()
                    .rev()
                    .find(|(_, [l, t, r, b])| (*l..*r).contains(&x) && (*t..*b).contains(&y));
                match hit {
                    Some((id, _)) if extend && before.contains(&id) => {
                        chosen.retain(|c| *c != id);
                    }
                    // The others stay selected, to be moved together.
                    Some((id, _)) if before.contains(&id) => chosen = before.clone(),
                    Some((id, _)) => chosen.push(id),
                    None => {}
                }
                hit.is_some()
            }
            EditEvent::Box { rect } => {
                let [left, top, right, bottom] = rect;
                let surround = self.hints.get("selectionmode").map(String::as_str);
                let surround = surround == Some("surround");
                for (id, [l, t, r, b]) in controls {
                    let inside = if surround {
                        l >= left && t >= top && r <= right && b <= bottom
                    } else {
                        l < right && r > left && t < bottom && b > top
                    };
                    if inside && !chosen.contains(&id) {
                        chosen.push(id);
                    }
                }
                !chosen.is_empty()
            }
        };
        if chosen != before {
            self.selection = None;
            self.world.selected = chosen;
            if !self.lock_messages {
                let depth = self.frames.len();
                self.send_message(card, "selectedObjectChanged", true)?;
                self.run_in_stack(Some(stack), depth);
            }
        }
        Ok(found)
    }

    /// What the mouse can select on a card, back to front, with each one's
    /// rect. A group counts as one unless `the selectGroupedControls`.
    fn selectable(&self, stack: ObjId, card: ObjId) -> Vec<(ObjId, [f64; 4])> {
        let mut out = Vec::new();
        if !self.is_on(card, "cantSelect") {
            let menubar = self.menubar_of(stack, card);
            self.add_selectable(card, menubar, &mut out);
        }
        out
    }

    fn add_selectable(
        &self,
        holder: ObjId,
        menubar: Option<ObjId>,
        out: &mut Vec<(ObjId, [f64; 4])>,
    ) {
        let inside_groups = self.hints.get("selectgroupedcontrols");
        let inside_groups = inside_groups.is_some_and(|v| v == "true");
        for &id in self.world.get(holder).map_or(&[][..], |o| &o.children) {
            let Some(object) = self.world.get(id) else {
                continue;
            };
            // The menubar is drawn above the card, not on it (MNU-4).
            if Some(id) == menubar || !self.is_on(id, "visible") || self.is_on(id, "cantSelect") {
                continue;
            }
            // A background isn't a box of its own: its controls are.
            if object.kind == ObjKind::Background
                || (inside_groups && is_group(object.kind) && object.part.is_none())
            {
                self.add_selectable(id, menubar, out);
                continue;
            }
            let rect = self.world.get_prop(id, "rect").unwrap_or_default();
            let sides: Vec<f64> = rect.split(',').flat_map(|n| n.trim().parse()).collect();
            if let Ok(sides) = <[f64; 4]>::try_from(sides) {
                out.push((id, sides));
            }
        }
    }
}
