//! Edit mode (EDM, docs/design/edit-mode.md): changing a stack with the
//! mouse while the pointer tool is chosen. The backend reports presses and
//! drags; what they do is decided here, so every backend edits alike.

use super::*;
use crate::objects::is_group;

/// What the person does with the mouse, in card coordinates.
#[derive(Clone, Debug)]
pub enum EditEvent {
    Press {
        x: f64,
        y: f64,
        /// Option-click (Alt-click): a control that can't be selected
        /// (`cantSelect`) is selected all the same (EDM-13).
        any: bool,
    },
    /// A box dragged from an empty place.
    Box { rect: [f64; 4] },
    /// What was pressed is dragged this far, with all that is selected.
    Move { dx: f64, dy: f64 },
    /// A selected control's handle is dragged this far. The handle is named
    /// for its sides: `nw`, `n`, `ne`, `e`, `se`, `s`, `sw`, `w`.
    Resize {
        control: String,
        handle: String,
        dx: f64,
        dy: f64,
    },
    /// A graphic's point, counted from 1, is dragged to (x, y) (EDM-12).
    /// It doesn't depend on the tool.
    Point {
        control: String,
        index: usize,
        x: f64,
        y: f64,
    },
}

/// A control, and its rect before and after a change.
type Place = (ObjId, [f64; 4], [f64; 4]);

/// How many steps `undo` can go back (EDM-10). A deleted control is kept
/// until its step falls off the end.
const UNDO_STEPS: usize = 100;

/// A change the person made in edit mode, which `undo` takes back (EDM-10).
#[derive(Debug)]
pub(super) enum Step {
    /// Moved or resized.
    Placed(Vec<Place>),
    /// Deleted, and kept aside.
    Deleted(Vec<crate::objects::SetAside>),
    /// Put back by `undo`: `redo` deletes them again.
    PutBack(Vec<ObjId>),
    /// A graphic's points, before and after a point was dragged.
    Points(ObjId, String, String),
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

    /// Where a drag would put things if it ended now (EDM-5 to EDM-8), for
    /// the backend to show: each control with its rect before and after.
    /// `shift` keeps a resized control's proportions. Nothing changes yet.
    pub fn edit_preview(
        &self,
        card: &str,
        event: &EditEvent,
        shift: bool,
    ) -> Result<Vec<(String, String, String)>, XtError> {
        let card = self.world.lookup_ref(card)?;
        let places = self.places(card, event, shift).into_iter();
        Ok(places
            .filter_map(|(id, from, to)| {
                Some((self.world.ref_string(id)?, rect_text(from), rect_text(to)))
            })
            .collect())
    }

    fn places(&self, card: ObjId, event: &EditEvent, shift: bool) -> Vec<Place> {
        // Multiples of the gridSize, unless the grid is off (EDM-7).
        let grid = match self.hints.get("grid").map(String::as_str) {
            Some("false") => 1.0,
            _ => self
                .hints
                .get("gridsize")
                .and_then(|n| n.parse().ok())
                .unwrap_or(2.0),
        };
        let snap = |n: f64| (n / grid).round() * grid;
        let stack = self.world.stack_of(card);
        match event {
            EditEvent::Move { dx, dy } => {
                let dragged = self.edit_pressed.and_then(|id| self.rect_of(id));
                let Some([left, top, ..]) = dragged else {
                    return Vec::new();
                };
                // The grid counts for what is dragged; the rest keep their
                // distance from it, as in OpenXTalk.
                let (dx, dy) = (snap(left + dx) - left, snap(top + dy) - top);
                let selected = self.world.selected.iter().copied();
                selected
                    .filter(|id| self.world.stack_of(*id) == stack)
                    .filter(|id| !self.is_on(*id, "lockLocation"))
                    .filter_map(|id| {
                        let [l, t, r, b] = self.rect_of(id)?;
                        Some((id, [l, t, r, b], [l + dx, t + dy, r + dx, b + dy]))
                    })
                    .collect()
            }
            EditEvent::Resize {
                control,
                handle,
                dx,
                dy,
            } => {
                let found = self.world.lookup_ref(control).ok();
                let found = found.filter(|id| !self.is_on(*id, "lockLocation"));
                let Some((id, from)) = found.and_then(|id| Some((id, self.rect_of(id)?))) else {
                    return Vec::new();
                };
                let [l, t, r, b] = from;
                let (width, height) = (r - l, b - t);
                let across = handle.contains(['e', 'w']);
                let down = handle.contains(['n', 's']);
                let side = |towards: char| if handle.contains(towards) { -1.0 } else { 1.0 };
                // A side can't go past the one across from it.
                let mut w = (width + dx * side('w')).max(0.0);
                let mut h = (height + dy * side('n')).max(0.0);
                if shift && across && down && width > 0.0 && height > 0.0 {
                    let scale = (w / width).min(h / height);
                    (w, h) = ((width * scale).round(), (height * scale).round());
                } else {
                    (w, h) = (snap(w), snap(h));
                }
                let (w, h) = (
                    if across { w } else { width },
                    if down { h } else { height },
                );
                let (l, r) = if handle.contains('w') {
                    (r - w, r)
                } else {
                    (l, l + w)
                };
                let (t, b) = if handle.contains('n') {
                    (b - h, b)
                } else {
                    (t, t + h)
                };
                vec![(id, from, [l, t, r, b])]
            }
            EditEvent::Press { .. } | EditEvent::Box { .. } | EditEvent::Point { .. } => Vec::new(),
        }
    }

    /// Put controls in their new places. `message` goes to the one the
    /// person dragged, and the rest only move, as in OpenXTalk. Then the
    /// geometry settings take the places as they are now (EDM-9).
    fn place(
        &mut self,
        card: ObjId,
        places: Vec<Place>,
        dragged: Option<ObjId>,
        message: &str,
    ) -> Result<(), XtError> {
        let changed: Vec<Place> = places.into_iter().filter(|p| p.1 != p.2).collect();
        if changed.is_empty() {
            return Ok(());
        }
        let rects: Vec<_> = changed.iter().map(|(id, _, to)| (*id, *to)).collect();
        self.put_rects(card, &rects)?;
        self.record(Step::Placed(changed.clone()));
        let dragged = dragged.filter(|id| changed.iter().any(|p| p.0 == *id));
        if let Some(id) = dragged.filter(|_| !message.is_empty() && !self.lock_messages) {
            let depth = self.frames.len();
            self.send_message(id, message, true)?;
            self.run_in_stack(self.world.stack_of(card), depth);
        }
        Ok(())
    }

    /// Give controls these rects, and tell the geometry (EDM-9).
    fn put_rects(&mut self, card: ObjId, rects: &[(ObjId, [f64; 4])]) -> Result<(), XtError> {
        let mut moved = Vec::new();
        for (id, rect) in rects {
            if self.world.get(*id).is_some() {
                self.world.set_prop(*id, "rect", &rect_text(*rect))?;
                moved.extend(self.world.name_form(*id, "long id"));
            }
        }
        if moved.is_empty() {
            return Ok(());
        }
        // The last one sent runs first: the geometry comes after whatever a
        // handler for moveControl does.
        let depth = self.frames.len();
        let moved = vec![Value::from(moved.join("\n"))];
        self.send_message_args(card, "xtEdited", moved, true)?;
        self.run_in_stack(self.world.stack_of(card), depth);
        Ok(())
    }

    /// Keep a step for `undo`. A new step means there is nothing to redo.
    fn record(&mut self, step: Step) {
        self.redo_steps.clear();
        self.undo_steps.push(step);
        if self.undo_steps.len() > UNDO_STEPS {
            if let Step::Deleted(kept) = self.undo_steps.remove(0) {
                for aside in kept {
                    self.world.end_aside(aside);
                }
            }
        }
    }

    /// Delete or Backspace deletes what is selected (EDM-10): each control
    /// is sent `deleteButton`, `deleteField`, and so on first, then set
    /// aside by the standard library's `xtDeleteSelected`.
    pub(super) fn delete_selected(&mut self, card: ObjId) -> Result<(), XtError> {
        let stack = self.world.stack_of(card);
        let chosen: Vec<ObjId> = self
            .world
            .selected
            .iter()
            .copied()
            .filter(|id| self.world.stack_of(*id) == stack)
            .filter(|id| !self.is_on(*id, "cantDelete"))
            .collect();
        let mut list = Vec::new();
        for id in &chosen {
            // What a chosen group holds goes with it.
            let mut owner = self.world.get(*id).and_then(|o| o.parent);
            let mut inside = false;
            while let Some(o) = owner {
                inside |= chosen.contains(&o);
                owner = self.world.get(o).and_then(|o| o.parent);
            }
            let (Some(obj), Some(reference)) = (self.world.get(*id), self.world.ref_string(*id))
            else {
                continue;
            };
            if inside {
                continue;
            }
            let kind = obj.part.as_deref().unwrap_or(kind_name(obj.kind));
            let mut letters = kind.chars();
            let first = letters.next().map(|c| c.to_ascii_uppercase());
            let message = first.into_iter().chain(letters).collect::<String>();
            list.push(format!("{reference}\tdelete{message}"));
        }
        if list.is_empty() {
            return Ok(());
        }
        let depth = self.frames.len();
        let list = vec![Value::from(list.join("\n"))];
        self.send_message_args(card, "xtDeleteSelected", list, true)?;
        self.run_in_stack(stack, depth);
        Ok(())
    }

    /// `xtSetAside` (EDM-10): only for the standard library. Each line
    /// starts with a control's reference.
    pub(super) fn set_aside_listed(&mut self, list: &str) -> Result<(), XtError> {
        let before = self.world.selected.clone();
        let mut kept = Vec::new();
        for line in list.lines() {
            let reference = line.split('\t').next().unwrap_or_default();
            let found = self.world.lookup_ref(reference).ok();
            if let Some(aside) = found.and_then(|id| self.world.set_aside(id)) {
                kept.push(aside);
            }
        }
        if !kept.is_empty() {
            self.record(Step::Deleted(kept));
        }
        if self.world.selected != before {
            self.selected_object_changed()?;
        }
        Ok(())
    }

    /// `undo` (EDM-10): take back the last step made in edit mode. Gives
    /// whether there was one.
    pub(super) fn undo(&mut self) -> Result<bool, XtError> {
        let Some(step) = self.undo_steps.pop() else {
            return Ok(false);
        };
        let back = match step {
            Step::Placed(places) => {
                let rects: Vec<_> = places.iter().map(|(id, from, _)| (*id, *from)).collect();
                self.put_rects_where(&rects)?;
                Step::Placed(places)
            }
            Step::Deleted(kept) => {
                let ids: Vec<ObjId> = kept.iter().map(|a| a.id).collect();
                // The last set aside first, so each goes back where it was.
                for aside in kept.into_iter().rev() {
                    self.world.put_back(aside);
                }
                Step::PutBack(ids)
            }
            Step::Points(id, before, after) => {
                self.set_points(id, &before)?;
                Step::Points(id, before, after)
            }
            Step::PutBack(_) => return Ok(false),
        };
        self.redo_steps.push(back);
        Ok(true)
    }

    /// `redo` (EDM-10): make again the step `undo` took back.
    pub(super) fn redo(&mut self) -> Result<bool, XtError> {
        let Some(step) = self.redo_steps.pop() else {
            return Ok(false);
        };
        let again = match step {
            Step::Placed(places) => {
                let rects: Vec<_> = places.iter().map(|(id, _, to)| (*id, *to)).collect();
                self.put_rects_where(&rects)?;
                Step::Placed(places)
            }
            Step::PutBack(ids) => {
                let before = self.world.selected.clone();
                let kept = ids.into_iter().filter_map(|id| self.world.set_aside(id));
                let kept: Vec<_> = kept.collect();
                if self.world.selected != before {
                    self.selected_object_changed()?;
                }
                Step::Deleted(kept)
            }
            Step::Points(id, before, after) => {
                self.set_points(id, &after)?;
                Step::Points(id, before, after)
            }
            Step::Deleted(_) => return Ok(false),
        };
        self.undo_steps.push(again);
        Ok(true)
    }

    /// Move a graphic's point, counted from 1, to a place on the card
    /// (EDM-12). Only while its editMode is polygon. Gives whether it was
    /// there.
    fn move_point(
        &mut self,
        control: &str,
        index: usize,
        (x, y): (f64, f64),
    ) -> Result<bool, XtError> {
        let id = self.world.lookup_ref(control)?;
        let mode = self.world.get_prop(id, "editmode").unwrap_or_default();
        if !mode.eq_ignore_ascii_case("polygon") {
            return Ok(false);
        }
        let before = self.world.get_prop(id, "points")?;
        let mut lines: Vec<String> = before.lines().map(str::to_string).collect();
        // Empty lines divide pieces, and aren't points.
        let at = lines
            .iter()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
            .nth(index.saturating_sub(1))
            .map(|(i, _)| i);
        let Some(at) = at.filter(|_| index > 0) else {
            return Ok(false);
        };
        lines[at] = format!("{},{}", format_number(x.round()), format_number(y.round()));
        let after = lines.join("\n");
        if after != before {
            self.set_points(id, &after)?;
            self.record(Step::Points(id, before, after));
        }
        Ok(true)
    }

    /// Set a graphic's points (the rect fits them, GRC-2), and tell the
    /// geometry (EDM-9).
    fn set_points(&mut self, id: ObjId, points: &str) -> Result<(), XtError> {
        if self.world.get(id).is_none() {
            return Ok(());
        }
        self.world.set_prop(id, "points", points)?;
        let card = self.world.card_with(id).or(self.world.current_card);
        let moved = self.world.name_form(id, "long id");
        if let (Some(card), Some(moved)) = (card, moved) {
            let depth = self.frames.len();
            self.send_message_args(card, "xtEdited", vec![Value::from(moved)], true)?;
            self.run_in_stack(self.world.stack_of(card), depth);
        }
        Ok(())
    }

    /// `put_rects` on the card the controls are on.
    fn put_rects_where(&mut self, rects: &[(ObjId, [f64; 4])]) -> Result<(), XtError> {
        let card = rects.iter().find_map(|(id, _)| self.world.card_with(*id));
        match card.or(self.world.current_card) {
            Some(card) => self.put_rects(card, rects),
            None => Ok(()),
        }
    }

    /// An arrow key moves what is selected by a pixel (EDM-7, EDM-8): off
    /// the grid, locked or not, and with no message.
    pub(super) fn nudge(&mut self, card: ObjId, arrow: &str) -> Result<(), XtError> {
        let (dx, dy) = match arrow {
            "left" => (-1.0, 0.0),
            "right" => (1.0, 0.0),
            "up" => (0.0, -1.0),
            "down" => (0.0, 1.0),
            _ => return Ok(()),
        };
        let stack = self.world.stack_of(card);
        let selected = self.world.selected.iter().copied();
        let places = selected
            .filter(|id| self.world.stack_of(*id) == stack)
            .filter_map(|id| {
                let [l, t, r, b] = self.rect_of(id)?;
                Some((id, [l, t, r, b], [l + dx, t + dy, r + dx, b + dy]))
            })
            .collect();
        self.place(card, places, None, "")
    }

    pub(super) fn rect_of(&self, id: ObjId) -> Option<[f64; 4]> {
        let rect = self.world.get_prop(id, "rect").ok()?;
        let sides: Vec<f64> = rect.split(',').flat_map(|n| n.trim().parse()).collect();
        sides.try_into().ok()
    }

    /// The person did something with the mouse on a card they edit (EDM-4 to
    /// EDM-6). `extend` (Shift) adds to the selection or takes out of it, or
    /// keeps a resized control's proportions. Gives whether something was
    /// there; if not, a drag makes a box.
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
        if let EditEvent::Point {
            control,
            index,
            x,
            y,
        } = &event
        {
            return self.move_point(control, *index, (*x, *y));
        }
        let stack = self.world.stack_of(card).ok_or_else(object_gone)?;
        // A script may have chosen Browse since the press.
        if !self.is_editing(stack) {
            return Ok(false);
        }
        if let EditEvent::Move { .. } | EditEvent::Resize { .. } = event {
            let places = self.places(card, &event, extend);
            let (dragged, message) = match &event {
                EditEvent::Resize { control, .. } => {
                    (self.world.lookup_ref(control).ok(), "resizeControl")
                }
                _ => (self.edit_pressed, "moveControl"),
            };
            let found = !places.is_empty();
            self.place(card, places, dragged, message)?;
            return Ok(found);
        }
        let before = self.world.selected.clone();
        let mut chosen = if extend { before.clone() } else { Vec::new() };
        let any = matches!(event, EditEvent::Press { any: true, .. });
        let controls = self.selectable(stack, card, any);
        let found = match event {
            EditEvent::Press { x, y, .. } => {
                let hit = controls
                    .into_iter()
                    .rev()
                    .find(|(_, [l, t, r, b])| (*l..*r).contains(&x) && (*t..*b).contains(&y));
                self.edit_pressed = hit.map(|(id, _)| id);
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
            // Done above.
            EditEvent::Move { .. } | EditEvent::Resize { .. } | EditEvent::Point { .. } => false,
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
    /// The controls a press or a box can select, back to front, with their
    /// rects. With `any` (Option-click, EDM-13), `cantSelect` doesn't keep
    /// a control or a card's controls out.
    fn selectable(&self, stack: ObjId, card: ObjId, any: bool) -> Vec<(ObjId, [f64; 4])> {
        let mut out = Vec::new();
        if any || !self.is_on(card, "cantSelect") {
            let menubar = self.menubar_of(stack, card);
            self.add_selectable(card, menubar, any, &mut out);
        }
        out
    }

    fn add_selectable(
        &self,
        holder: ObjId,
        menubar: Option<ObjId>,
        any: bool,
        out: &mut Vec<(ObjId, [f64; 4])>,
    ) {
        let inside_groups = self.hints.get("selectgroupedcontrols");
        let inside_groups = inside_groups.is_some_and(|v| v == "true");
        for &id in self.world.get(holder).map_or(&[][..], |o| &o.children) {
            let Some(object) = self.world.get(id) else {
                continue;
            };
            // The menubar is drawn above the card, not on it (MNU-4).
            if Some(id) == menubar
                || !self.is_on(id, "visible")
                || (!any && self.is_on(id, "cantSelect"))
            {
                continue;
            }
            // A background isn't a box of its own: its controls are.
            if object.kind == ObjKind::Background
                || (inside_groups && is_group(object.kind) && object.part.is_none())
            {
                self.add_selectable(id, menubar, any, out);
                continue;
            }
            if let Some(rect) = self.rect_of(id) {
                out.push((id, rect));
            }
        }
    }
}

fn rect_text(rect: [f64; 4]) -> String {
    rect.map(format_number).join(",")
}
