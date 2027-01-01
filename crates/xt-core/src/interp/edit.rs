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
    /// With an object tool (TL-3), a press at `from` let go at `to`: a
    /// new control there. The same point is a click.
    /// `path` is every corner of a polygon, or where the mouse went for a
    /// curve (TL-10); empty for a control that is only dragged out.
    Create {
        from: (f64, f64),
        to: (f64, f64),
        path: Vec<(f64, f64)>,
        /// The path's style, `polygon`, `curve`, or `path`: what it was
        /// begun as, though another tool has been chosen since (TL-11).
        style: String,
        /// PEN-1: with the pen tool, the SVG path drawn, in the card's
        /// coordinates; empty otherwise.
        svg: String,
    },
    /// Back to the Pointer (Edit) tool, with what was just made still
    /// selected: Command- or Option-click while drawing a shape (TL-11).
    Pointer,
    /// What was pressed is dragged this far, with all that is selected.
    Move { dx: f64, dy: f64 },
    /// A selected control's handle is dragged this far. The handle is named
    /// for its sides: `nw`, `n`, `ne`, `e`, `se`, `s`, `sw`, `w`.
    Resize {
        control: String,
        handle: String,
        dx: f64,
        dy: f64,
        /// With Option (Alt), an image is cropped or given clear space at
        /// its sides, not scaled (EDM-14).
        crop: bool,
    },
    /// A graphic's point, counted from 1, is dragged to (x, y) (EDM-12).
    /// It doesn't depend on the tool.
    Point {
        control: String,
        index: usize,
        x: f64,
        y: f64,
    },
    /// A graphic's point, counted from 1 as for `Point`, is double-clicked:
    /// straight becomes curved and curved straight (GRC-11).
    Curve { control: String, index: usize },
    /// A graphic's line is Option-double-clicked at (x, y): a point is added
    /// there (GRC-12).
    AddPoint { x: f64, y: f64 },
    /// A gradient's handle dragged while its graphic's editMode is
    /// fillGradient or strokeGradient (GRD-7): `key` is from, to, or via.
    GradientPoint {
        control: String,
        key: String,
        x: f64,
        y: f64,
    },
}

/// A control, and its rect before and after a change.
type Place = (ObjId, [f64; 4], [f64; 4]);

/// A graphic's shape, as the properties to set, in order (EDM-12, GRC-6).
pub(super) type Shape = Vec<(&'static str, String)>;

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
    /// Made with an object tool (TL-3): `undo` sets them aside.
    Created(Vec<ObjId>),
    /// Made, then set aside by `undo`: `redo` puts them back.
    Uncreated(Vec<crate::objects::SetAside>),
    /// A graphic's shape, before and after a handle was dragged: its
    /// points (EDM-12), or its SVG path and rect (GRC-6), in the order
    /// they are set.
    Shape(ObjId, Shape, Shape),
    /// An image's picture file and SVG, before and after a paint tool
    /// painted in it (PNT-8).
    Painted(ObjId, Picture, Picture),
    /// An image cropped or made larger with a handle (EDM-14): its rects,
    /// and its picture before and after.
    Cropped(Place, Picture, Picture),
    /// A graphic's gradient, by its property name, before and after one of
    /// its handles was dragged (GRD-7).
    Gradient(ObjId, String, Value, Value),
}

/// An image's `text` and `svgXML`, as stored, and how it is turned
/// (IMG-19): its `angle` and `xtUnturned`.
pub(super) type Picture = [Option<Value>; 5];

impl Interpreter {
    /// Does the person edit this stack in its window (EDM-1, EDM-2)?
    /// Palettes and dialogs are always used, so the Tools palette works.
    /// The kind of control the tool makes (TL-3), as MetaCard's and
    /// OpenXTalk's object tools do; the paint tools aren't these.
    pub(super) fn object_tool(&self) -> Option<&'static str> {
        Some(match self.tool.as_str() {
            "button tool" => "button",
            "field tool" => "field",
            "scrollbar tool" => "scrollbar",
            "graphic tool" => "graphic",
            "image tool" => "image",
            "player tool" => "player",
            _ => return None,
        })
    }

    /// Does the person draw new controls in this stack's window (TL-3)?
    /// As for edit mode, not in palettes and dialogs, so the Tools palette
    /// still works.
    pub(super) fn is_creating(&self, stack: ObjId) -> bool {
        self.object_tool().is_some()
            && self.world.mode_of(stack) == "toplevel"
            && !self.is_on(stack, "cantModify")
    }

    /// Multiples of the gridSize, unless the grid is off (EDM-7).
    fn grid(&self) -> f64 {
        match self.hints.get("grid").map(String::as_str) {
            Some("false") => 1.0,
            _ => self
                .hints
                .get("gridsize")
                .and_then(|n| n.parse().ok())
                .unwrap_or(2.0),
        }
    }

    /// A new control's template and place, from where the mouse was pressed
    /// to where it was let go (TL-3).
    fn place_new(
        &mut self,
        id: ObjId,
        kind: &str,
        from: (f64, f64),
        to: (f64, f64),
        (path, drawn, svg): (&[(f64, f64)], &str, &str),
    ) -> Result<(), XtError> {
        self.world.apply_template(id);
        // PEN-1: a path drawn with the pen tool keeps its numbers, which are
        // the card's, and the rect is the box around it (its curves too),
        // with half the line on each side, so it is drawn where it was
        // (GRC-3). It reads as a polygon to scripts that know no paths.
        if kind == "graphic" && drawn == "path" && !svg.is_empty() {
            let commands = crate::path::parse(svg)?;
            // The box is left, top, width, and height.
            if let Some([l, t, w, h]) = crate::path::path_box(&commands) {
                let (r, b) = (l + w, t + h);
                let half = self
                    .world
                    .get_prop(id, "lineSize")
                    .ok()
                    .and_then(|n| n.parse::<f64>().ok())
                    .unwrap_or(1.0)
                    / 2.0;
                self.world.set_prop(id, "style", "polygon")?;
                self.world.set_prop(id, "svgPath", svg)?;
                let rect = [
                    (l - half).floor(),
                    (t - half).floor(),
                    (r + half).ceil(),
                    (b + half).ceil(),
                ];
                let text = rect.map(|n| n.to_string()).join(",");
                self.world.set_prop(id, "rect", &text)?;
                return Ok(());
            }
        }
        if path.len() > 1 && matches!(drawn, "polygon" | "curve") {
            self.world.set_prop(id, "style", drawn)?;
        }
        let grid = self.grid();
        let snap = |n: f64| (n / grid).round() * grid;
        let style = self.world.get_prop(id, "style").unwrap_or_default();
        let line = kind == "graphic" && matches!(style.as_str(), "line" | "polygon" | "curve");
        if path.len() > 1 && matches!(style.as_str(), "polygon" | "curve") {
            // TL-10: a polygon's corners keep to the grid. A curve goes where
            // the hand went, in as few points as show it, which can then be
            // moved by their handles.
            let points = match style.as_str() {
                "curve" => crate::path::thinned(path, 1.0),
                _ => path.iter().map(|p| (snap(p.0), snap(p.1))).collect(),
            };
            let lines = points.iter().map(|(x, y)| format!("{x},{y}"));
            let lines = lines.collect::<Vec<_>>().join("\n");
            self.world.set_prop(id, "points", &lines)?;
        } else if from != to && line {
            let points = format!(
                "{},{}\n{},{}",
                snap(from.0),
                snap(from.1),
                snap(to.0),
                snap(to.1)
            );
            self.world.set_prop(id, "points", &points)?;
        } else {
            let rect = if from == to {
                let (w, h) = match kind {
                    "button" => (102.0, 22.0),
                    "field" => (250.0, 56.0),
                    "player" => (155.0, 118.0),
                    _ => (1.0, 1.0),
                };
                if w > 1.0 {
                    let (l, t) = ((from.0 - w / 2.0).round(), (from.1 - h / 2.0).round());
                    [l, t, l + w, t + h]
                } else {
                    [from.0, from.1, from.0 + 1.0, from.1 + 1.0]
                }
            } else {
                [
                    snap(from.0.min(to.0)),
                    snap(from.1.min(to.1)),
                    snap(from.0.max(to.0) + 1.0),
                    snap(from.1.max(to.1) + 1.0),
                ]
            };
            let text = rect.map(|n| n.to_string()).join(",");
            self.world.set_prop(id, "rect", &text)?;
        }
        Ok(())
    }

    /// The control the object tool would make if the mouse were let go at
    /// `to` (TL-8), as in the view, for the page to show while the mouse is
    /// down. It is made and taken back, so it is just what `create_with_tool`
    /// makes, its template and the grid included; nothing is kept or sent.
    /// `None` where none would be made, and for a kind made of parts.
    pub fn create_preview(
        &mut self,
        card: &str,
        from: (f64, f64),
        to: (f64, f64),
        path: (&[(f64, f64)], &str, &str),
        host: &mut dyn Host,
    ) -> Result<Option<Value>, XtError> {
        if !self.can_take_events() {
            return Ok(None);
        }
        let card = self.world.lookup_ref(card)?;
        if self.debug_holds_back(card) {
            return Ok(None);
        }
        let Some(stack) = self.world.stack_of(card) else {
            return Ok(None);
        };
        let Some(kind) = self.object_tool().filter(|_| self.is_creating(stack)) else {
            return Ok(None);
        };
        let object = match kind {
            "button" => ObjKind::Button,
            "field" => ObjKind::Field,
            "scrollbar" => ObjKind::Scrollbar,
            "graphic" => ObjKind::Graphic,
            "image" => ObjKind::Image,
            _ => return Ok(None),
        };
        // A press on a control selects it and makes nothing.
        let on_control = self
            .selectable(stack, card, false)
            .iter()
            .any(|(_, [l, t, r, b])| (*l..*r).contains(&from.0) && (*t..*b).contains(&from.1));
        if on_control {
            return Ok(None);
        }
        let revision = self.world.revision;
        let id = self.world.create(object, "", Some(card));
        let view = self
            .place_new(id, kind, from, to, path)
            .and_then(|()| self.view_of(id, true, &look_of(host)));
        self.world.unmake(id, revision);
        view.map(Some)
    }

    /// Make a control with the object tool (TL-3), as observed in
    /// OXT-Beyond 9.7.1 (2026-12-11). A drag's corners snap to the grid,
    /// the far one a pixel past where the mouse was let go; a line goes from
    /// the press to the release. A click makes a button 102 by 22, a field
    /// 250 by 56, or a player 155 by 118 around it, and anything else 1 by 1
    /// at it. The kind's template comes first, the control gets `newButton`
    /// (and so on), and it is selected; the tool stays.
    fn create_with_tool(
        &mut self,
        card: ObjId,
        from: (f64, f64),
        to: (f64, f64),
        path: (&[(f64, f64)], &str, &str),
    ) -> Result<bool, XtError> {
        let Some(stack) = self.world.stack_of(card) else {
            return Ok(false);
        };
        // A polygon still open when another tool is chosen is kept as far as
        // it got (TL-11), whatever the tool is now.
        let open = (path.0.len() > 1 || !path.2.is_empty())
            && self.world.mode_of(stack) == "toplevel"
            && !self.is_on(stack, "cantModify");
        let kind = match self.object_tool().filter(|_| self.is_creating(stack)) {
            _ if open => "graphic",
            Some(kind) => kind,
            None => return Ok(false),
        };
        // A press on a control selects it and makes nothing, as in
        // OXT-Beyond, where a second click on a new button made no other.
        let hit = self
            .selectable(stack, card, false)
            .into_iter()
            .rev()
            .find(|(_, [l, t, r, b])| (*l..*r).contains(&from.0) && (*t..*b).contains(&from.1));
        if let Some((id, _)) = hit.filter(|_| !open) {
            if self.world.selected != [id] {
                self.world.selected = vec![id];
                self.selection = None;
                if !self.lock_messages {
                    let depth = self.frames.len();
                    self.send_message(card, "selectedObjectChanged", true)?;
                    self.run_in_stack(Some(stack), depth);
                }
            }
            return Ok(false);
        }
        let parent = self.world.ref_string(card);
        let id = match kind {
            "button" => self.create_object(ObjKind::Button, "", parent)?,
            "field" => self.create_object(ObjKind::Field, "", parent)?,
            "scrollbar" => self.create_object(ObjKind::Scrollbar, "", parent)?,
            "graphic" => self.create_object(ObjKind::Graphic, "", parent)?,
            "image" => self.create_object(ObjKind::Image, "", parent)?,
            _ => self.create_part(kind, "", parent, 0)?,
        };
        self.place_new(id, kind, from, to, path)?;
        self.record(Step::Created(vec![id]));
        let mut letters = kind.chars();
        let first = letters.next().map(|c| c.to_ascii_uppercase());
        let message: String = first.into_iter().chain(letters).collect();
        let depth = self.frames.len();
        // Nothing is selected to edit while browsing.
        let select = self.tool != "browse tool";
        if select {
            self.world.selected = vec![id];
            self.selection = None;
        }
        if !self.lock_messages {
            if select {
                self.send_message(card, "selectedObjectChanged", true)?;
            }
            self.send_message(id, &format!("new{message}"), true)?;
        }
        self.run_in_stack(Some(stack), depth);
        Ok(true)
    }

    pub(super) fn is_editing(&self, stack: ObjId) -> bool {
        self.tool == "pointer tool"
            && self.world.mode_of(stack) == "toplevel"
            && !self.is_on(stack, "cantModify")
    }

    pub(super) fn is_on(&self, id: ObjId, property: &str) -> bool {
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

    /// Whether an object is a control: a selected card (SEL-15) isn't
    /// moved or nudged.
    pub(super) fn is_control_id(&self, id: ObjId) -> bool {
        self.world
            .get(id)
            .is_some_and(|o| crate::objects::is_control(o.kind))
    }

    /// DRG-8: does a front script handle this message of a drag that began in
    /// a stack that isn't being edited?
    fn front_hears_drag(&self, message: &str) -> bool {
        let source = self.drag.source.and_then(|id| self.world.stack_of(id));
        source.is_some_and(|s| !self.is_editing(s))
            && self.front_scripts.iter().any(|id| {
                let handler = self.world.get(*id).and_then(|o| o.handlers.get(message));
                handler.is_some_and(|h| !h.private)
            })
    }

    /// Is this message from the person held back, because they are editing
    /// its target and not using it (EDM-3)?
    pub(super) fn edit_holds_back(&self, target: ObjId, message: &str) -> bool {
        let message = message.to_lowercase();
        // While new controls are drawn, the one just made is selected, and
        // these keys act on it, as with the pointer tool (TL-9).
        if let Some(stack) = self.world.stack_of(target).filter(|s| self.is_creating(*s)) {
            let chosen = || {
                // A selected card (SEL-15) isn't something these keys act on.
                let mut all = self
                    .world
                    .selected
                    .iter()
                    .filter(|id| self.is_control_id(**id));
                all.any(|id| self.world.stack_of(*id) == Some(stack))
            };
            return match message.as_str() {
                "undokey" => true,
                "backspacekey" | "deletekey" | "arrowkey" => chosen(),
                _ => false,
            };
        }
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
        // DRG-8: a drag from a stack in use, over one being edited: front
        // scripts hear it, as they watch every stack.
        if message.starts_with("drag") && self.front_hears_drag(&message) {
            return false;
        }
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
        let grid = self.grid();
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
                    .filter(|id| self.is_control_id(*id))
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
                ..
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
            EditEvent::Press { .. }
            | EditEvent::Box { .. }
            | EditEvent::Point { .. }
            | EditEvent::Curve { .. }
            | EditEvent::AddPoint { .. }
            | EditEvent::Pointer
            | EditEvent::GradientPoint { .. }
            | EditEvent::Create { .. } => Vec::new(),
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
        crop: bool,
    ) -> Result<(), XtError> {
        let changed: Vec<Place> = places.into_iter().filter(|p| p.1 != p.2).collect();
        if changed.is_empty() {
            return Ok(());
        }
        let rects: Vec<_> = changed.iter().map(|(id, _, to)| (*id, *to)).collect();
        match (crop, &changed[..]) {
            (true, &[place]) => {
                let before = self.picture_of(place.0);
                self.crop_image(place.0, place.2)?;
                self.put_rects(card, &rects)?;
                let after = self.picture_of(place.0);
                self.record(Step::Cropped(place, before, after));
            }
            _ => {
                self.put_rects(card, &rects)?;
                self.record(Step::Placed(changed.clone()));
            }
        }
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
    pub(super) fn record(&mut self, step: Step) {
        // What undo set aside and redo would bring back is gone for good.
        for step in self.redo_steps.drain(..) {
            if let Step::Uncreated(kept) = step {
                for aside in kept {
                    self.world.end_aside(aside);
                }
            }
        }
        self.undo_steps.push(step);
        if self.undo_steps.len() > UNDO_STEPS {
            if let Step::Deleted(kept) | Step::Uncreated(kept) = self.undo_steps.remove(0) {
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
            Step::Shape(id, before, after) => {
                self.set_shape(id, &before)?;
                Step::Shape(id, before, after)
            }
            Step::Gradient(id, name, before, after) => {
                self.set_gradient(id, &name, before.clone())?;
                Step::Gradient(id, name, before, after)
            }
            Step::Painted(id, before, after) => {
                self.set_picture(id, &before);
                Step::Painted(id, before, after)
            }
            Step::Cropped(place, before, after) => {
                self.set_picture(place.0, &before);
                self.put_rects_where(&[(place.0, place.1)])?;
                Step::Cropped(place, before, after)
            }
            Step::Created(ids) => {
                let before = self.world.selected.clone();
                let kept: Vec<_> = ids
                    .into_iter()
                    .filter_map(|id| self.world.set_aside(id))
                    .collect();
                if self.world.selected != before {
                    self.selected_object_changed()?;
                }
                Step::Uncreated(kept)
            }
            Step::PutBack(_) | Step::Uncreated(_) => return Ok(false),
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
            Step::Shape(id, before, after) => {
                self.set_shape(id, &after)?;
                Step::Shape(id, before, after)
            }
            Step::Gradient(id, name, before, after) => {
                self.set_gradient(id, &name, after.clone())?;
                Step::Gradient(id, name, before, after)
            }
            Step::Painted(id, before, after) => {
                self.set_picture(id, &after);
                Step::Painted(id, before, after)
            }
            Step::Cropped(place, before, after) => {
                self.set_picture(place.0, &after);
                self.put_rects_where(&[(place.0, place.2)])?;
                Step::Cropped(place, before, after)
            }
            Step::Uncreated(kept) => {
                let ids: Vec<ObjId> = kept.iter().map(|a| a.id).collect();
                for aside in kept.into_iter().rev() {
                    self.world.put_back(aside);
                }
                Step::Created(ids)
            }
            Step::Deleted(_) | Step::Created(_) => return Ok(false),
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
        // A path's handles (GRC-6), counted from 1 as points are.
        if let Some((commands, _)) = self.path_fit(id) {
            if index == 0 || index > crate::path::handles(&commands).len() {
                return Ok(false);
            }
        }
        if let Some((before, after)) = self.path_moved(id, index, (x, y))? {
            if after != before {
                self.set_shape(id, &after)?;
                self.record(Step::Shape(id, before, after));
            }
            return Ok(true);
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
            let (before, after) = (vec![("points", before)], vec![("points", after)]);
            self.set_shape(id, &after)?;
            self.record(Step::Shape(id, before, after));
        }
        Ok(true)
    }

    /// Double-click on a graphic's point, counted from 1 (GRC-11), while
    /// its editMode is polygon: a straight point becomes curved, a curved
    /// one straight. A graphic with points keeps them until a point is
    /// curved: then its points are written as a path where they are (the
    /// effective SVGPath), the point is curved there, and the points are
    /// empty, since points can't hold curves. Undo takes it back. Gives
    /// whether the point was there and changed.
    fn curve_point(&mut self, control: &str, index: usize) -> Result<bool, XtError> {
        let id = self.world.lookup_ref(control)?;
        let mode = self.world.get_prop(id, "editmode").unwrap_or_default();
        if !mode.eq_ignore_ascii_case("polygon") || index == 0 {
            return Ok(false);
        }
        let rect = self.world.get_prop(id, "rect")?;
        let (commands, fit, handle, before) = if let Some((commands, fit)) = self.path_fit(id) {
            let before = vec![
                ("svgpath", self.world.get_prop(id, "svgpath")?),
                ("rect", rect),
            ];
            (commands, fit, index - 1, before)
        } else {
            let points = self.world.get_prop(id, "points")?;
            let style = self.world.get_prop(id, "style")?;
            let Some(at) = points
                .lines()
                .filter(|l| !l.trim().is_empty())
                .nth(index - 1)
                .and_then(|l| point_of(l, "point").ok())
            else {
                return Ok(false);
            };
            let d = crate::path::from_points(&points, &style);
            let Some(bounds) = self.rect_of(id) else {
                return Ok(false);
            };
            let Some((commands, fit)) = self.path_fit_for(id, &d, bounds) else {
                return Ok(false);
            };
            // The point's end handle on the path: the one nearest it.
            let near = |h: &crate::path::Handle| {
                let c = fit.to_card(h.at);
                (c.0 - at.0 as f64).powi(2) + (c.1 - at.1 as f64).powi(2)
            };
            let handles = crate::path::handles(&commands);
            let Some(handle) = (0..handles.len())
                .filter(|&i| !handles[i].control)
                .min_by(|&a, &b| near(&handles[a]).total_cmp(&near(&handles[b])))
            else {
                return Ok(false);
            };
            (
                commands,
                fit,
                handle,
                vec![("points", points), ("rect", rect)],
            )
        };
        let Some(changed) = crate::path::toggle_curve(&commands, handle) else {
            return Ok(false);
        };
        self.set_path_shape(id, &fit, &changed, before)
    }

    /// Option-double-click on a graphic's line (GRC-12), at a place on the
    /// card: the topmost graphic whose editMode is polygon and whose line
    /// passes within half its lineSize and 4 pixels gets a point there. A
    /// graphic with points gets one between the two it was clicked between,
    /// and keeps its points; one with a path has the segment split there,
    /// a curve into two of the same shape. Undo takes it back.
    fn add_point(&mut self, card: ObjId, at: (f64, f64)) -> Result<bool, XtError> {
        let mut graphics = Vec::new();
        self.graphics_editing_points(card, &mut graphics);
        for &id in graphics.iter().rev() {
            let line = self.world.get_prop(id, "linesize").unwrap_or_default();
            let reach = line.trim().parse::<f64>().unwrap_or(1.0) / 2.0 + 4.0;
            let rect = self.world.get_prop(id, "rect")?;
            if let Some((commands, fit)) = self.path_fit(id) {
                let measure = |p: (f64, f64)| fit.to_card(p);
                if let Some(changed) = crate::path::add_point(&commands, at, reach, &measure) {
                    let before = vec![
                        ("svgpath", self.world.get_prop(id, "svgpath")?),
                        ("rect", rect),
                    ];
                    return self.set_path_shape(id, &fit, &changed, before);
                }
                continue;
            }
            let before = self.world.get_prop(id, "points")?;
            let closed = self
                .world
                .get_prop(id, "style")?
                .eq_ignore_ascii_case("polygon");
            if let Some(after) = point_added(&before, closed, at, reach) {
                let (before, after) = (vec![("points", before)], vec![("points", after)]);
                self.set_shape(id, &after)?;
                self.record(Step::Shape(id, before, after));
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The graphics on a card whose editMode is polygon, in groups and the
    /// background too, from the bottom up.
    fn graphics_editing_points(&self, holder: ObjId, out: &mut Vec<ObjId>) {
        for &id in self.world.get(holder).map_or(&[][..], |o| &o.children) {
            let Some(object) = self.world.get(id) else {
                continue;
            };
            if object.kind == ObjKind::Graphic {
                let mode = self.world.get_prop(id, "editmode").unwrap_or_default();
                if mode.eq_ignore_ascii_case("polygon") && self.is_on(id, "visible") {
                    out.push(id);
                }
            } else if is_group(object.kind) || object.kind == ObjKind::Background {
                self.graphics_editing_points(id, out);
            }
        }
    }

    /// Give a graphic a path that changed in its own numbers: the rect
    /// follows it at the same scale (as when a handle is dragged, GRC-6),
    /// and undo goes back to `before`.
    fn set_path_shape(
        &mut self,
        id: ObjId,
        fit: &crate::path::Fit,
        changed: &[crate::path::Command],
        before: Shape,
    ) -> Result<bool, XtError> {
        let Some(rect) = fit.rect_for(changed) else {
            return Ok(false);
        };
        let after = vec![
            ("svgpath", crate::path::write(changed)),
            ("rect", rect_text(rect.map(|n| (n * 100.0).round() / 100.0))),
        ];
        self.set_shape(id, &after)?;
        self.record(Step::Shape(id, before, after));
        Ok(true)
    }

    /// A graphic's path and how it sits on the card (GRC-6), if it has one.
    pub(super) fn path_fit(
        &self,
        id: ObjId,
    ) -> Option<(Vec<crate::path::Command>, crate::path::Fit)> {
        let d = self.world.get_prop(id, "svgpath").ok()?;
        self.path_fit_for(id, &d, self.rect_of(id)?)
    }

    /// `path_fit` for path data and a rect the graphic may not have yet.
    fn path_fit_for(
        &self,
        id: ObjId,
        d: &str,
        rect: [f64; 4],
    ) -> Option<(Vec<crate::path::Command>, crate::path::Fit)> {
        let commands = crate::path::parse(d).ok().filter(|c| !c.is_empty())?;
        let number = |p: &str| {
            let v = self.world.get_prop(id, p).unwrap_or_default();
            v.trim().parse::<f64>().ok()
        };
        let placing = crate::path::Placing {
            rect,
            line: number("linesize").unwrap_or(1.0),
            keep_ratio: self.is_on(id, "maintainAspectRatio"),
            flipped: self.is_on(id, "flipped"),
            angle: number("angle").unwrap_or(0.0),
        };
        let fit = crate::path::Fit::new(&commands, &placing)?;
        Some((commands, fit))
    }

    /// A path's handles on the card (GRC-6): where each is, whether it is a
    /// control point, and the handles it is joined to, counted from 1.
    pub(super) fn path_handles(&self, id: ObjId) -> Vec<((f64, f64), bool, Vec<usize>)> {
        self.handles_of(self.path_fit(id))
    }

    fn handles_of(
        &self,
        fitted: Option<(Vec<crate::path::Command>, crate::path::Fit)>,
    ) -> Vec<((f64, f64), bool, Vec<usize>)> {
        let Some((commands, fit)) = fitted else {
            return Vec::new();
        };
        crate::path::handles(&commands)
            .into_iter()
            .map(|h| {
                (
                    fit.to_card(h.at),
                    h.control,
                    h.joined.iter().map(|j| j + 1).collect(),
                )
            })
            .collect()
    }

    /// A path with its handle `index` (from 1) moved to a place on the
    /// card (GRC-6): its SVG path and rect as they are, and as they would
    /// be. The rect follows the path at the same scale, so the rest of the
    /// shape stays where it is. None for a graphic with no path; the same
    /// twice when there is no such handle.
    pub(super) fn path_moved(
        &self,
        id: ObjId,
        index: usize,
        to: (f64, f64),
    ) -> Result<Option<(Shape, Shape)>, XtError> {
        let Some((commands, fit)) = self.path_fit(id) else {
            return Ok(None);
        };
        let before = vec![
            ("svgpath", self.world.get_prop(id, "svgpath")?),
            ("rect", self.world.get_prop(id, "rect")?),
        ];
        let moved = fit
            .from_card(to)
            .zip(index.checked_sub(1))
            .and_then(|(at, i)| crate::path::move_handle(&commands, i, at));
        let Some(moved) = moved else {
            return Ok(Some((before.clone(), before)));
        };
        let Some(rect) = fit.rect_for(&moved) else {
            return Ok(Some((before.clone(), before)));
        };
        let after = vec![
            ("svgpath", crate::path::write(&moved)),
            ("rect", rect_text(rect.map(|n| (n * 100.0).round() / 100.0))),
        ];
        Ok(Some((before, after)))
    }

    /// What dragging a path's handle (from 1) to a place on the card would
    /// make, changing nothing (GRC-6), for the backend to draw while the
    /// handle moves: the SVG path, the rect, the path's box as the view
    /// gives it, and the handles, as the view's `pathHandles` lines.
    pub fn path_preview(
        &self,
        control: &str,
        index: usize,
        to: (f64, f64),
    ) -> Result<Option<[String; 4]>, XtError> {
        let id = self.world.lookup_ref(control)?;
        let mode = self.world.get_prop(id, "editmode").unwrap_or_default();
        if !mode.eq_ignore_ascii_case("polygon") {
            return Ok(None);
        }
        let Some((_, after)) = self.path_moved(id, index, to)? else {
            return Ok(None);
        };
        let (path, rect) = (after[0].1.clone(), after[1].1.clone());
        let numbers: Vec<f64> = rect
            .split(',')
            .filter_map(|n| n.trim().parse().ok())
            .collect();
        let [l, t, r, b] = numbers[..] else {
            return Ok(None);
        };
        let fitted = self.path_fit_for(id, &path, [l, t, r, b]);
        let flipped = self.is_on(id, "flipped");
        let angle = self
            .world
            .get_prop(id, "angle")?
            .trim()
            .parse()
            .unwrap_or(0.0);
        let commands = crate::path::parse(&path)?;
        let path_box = crate::path::turned_box(&commands, flipped, angle)
            .map(|b| b.map(format_number).join(","))
            .unwrap_or_default();
        let handles = handle_lines(&self.handles_of(fitted));
        Ok(Some([path, rect, path_box, handles]))
    }

    /// Set a graphic's shape, in order (the points fit the rect, GRC-2), and
    /// tell the geometry (EDM-9).
    /// Drag a gradient's from, to, or via handle to a point of the card
    /// (GRD-7), while the graphic's editMode names that gradient, as in
    /// OXT. Undo takes it back. Gives whether the gradient changed.
    fn move_gradient_point(
        &mut self,
        control: &str,
        key: &str,
        (x, y): (f64, f64),
    ) -> Result<bool, XtError> {
        let id = self.world.lookup_ref(control)?;
        let name = self
            .world
            .get_prop(id, "editmode")
            .unwrap_or_default()
            .to_lowercase();
        let key = key.to_lowercase();
        if !matches!(name.as_str(), "fillgradient" | "strokegradient")
            || !matches!(key.as_str(), "from" | "to" | "via")
        {
            return Ok(false);
        }
        let before = self.world.get_prop_value(id, &name)?;
        let Value::Array(array) = &before else {
            return Ok(false);
        };
        let point = format!("{},{}", format_number(x.round()), format_number(y.round()));
        if array.get(&key).is_some_and(|v| v.text() == point) {
            return Ok(false);
        }
        let mut moved = (**array).clone();
        moved.set(&key, Value::from(point));
        let after = Value::from(moved);
        self.set_gradient(id, &name, after.clone())?;
        self.record(Step::Gradient(id, name, before, after));
        Ok(true)
    }

    /// Set a graphic's gradient, and tell the card it was edited, as a
    /// changed shape does.
    fn set_gradient(&mut self, id: ObjId, name: &str, value: Value) -> Result<(), XtError> {
        if self.world.get(id).is_none() {
            return Ok(());
        }
        self.world.set_prop_value(id, name, value)?;
        let card = self.world.card_with(id).or(self.world.current_card);
        let moved = self.world.name_form(id, "long id");
        if let (Some(card), Some(moved)) = (card, moved) {
            let depth = self.frames.len();
            self.send_message_args(card, "xtEdited", vec![Value::from(moved)], true)?;
            self.run_in_stack(self.world.stack_of(card), depth);
        }
        Ok(())
    }

    fn set_shape(&mut self, id: ObjId, shape: &Shape) -> Result<(), XtError> {
        if self.world.get(id).is_none() {
            return Ok(());
        }
        for (prop, value) in shape {
            self.world.set_prop(id, prop, value)?;
        }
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
            .filter(|id| self.is_control_id(*id))
            .filter(|id| self.world.stack_of(*id) == stack)
            .filter_map(|id| {
                let [l, t, r, b] = self.rect_of(id)?;
                Some((id, [l, t, r, b], [l + dx, t + dy, r + dx, b + dy]))
            })
            .collect();
        self.place(card, places, None, "", false)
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
        if self.debug_holds_back(card) {
            return Ok(false);
        }
        if let EditEvent::Point {
            control,
            index,
            x,
            y,
        } = &event
        {
            return self.move_point(control, *index, (*x, *y));
        }
        if let EditEvent::Curve { control, index } = &event {
            return self.curve_point(control, *index);
        }
        if let EditEvent::GradientPoint { control, key, x, y } = &event {
            return self.move_gradient_point(control, key, (*x, *y));
        }
        if let EditEvent::AddPoint { x, y } = &event {
            return self.add_point(card, (*x, *y));
        }
        if let EditEvent::Pointer = event {
            let stack = self.world.stack_of(card);
            if !stack.is_some_and(|s| self.is_creating(s)) {
                return Ok(false);
            }
            let depth = self.frames.len();
            self.change_tool("pointer")?;
            self.run_in_stack(stack, depth);
            return Ok(true);
        }
        if let EditEvent::Create {
            from,
            to,
            path,
            style,
            svg,
        } = event
        {
            return self.create_with_tool(card, from, to, (&path, &style, &svg));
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
            let image = dragged.and_then(|id| self.world.get(id));
            let crop = matches!(event, EditEvent::Resize { crop: true, .. })
                && image.is_some_and(|o| o.kind == ObjKind::Image);
            self.place(card, places, dragged, message, crop)?;
            return Ok(found);
        }
        let before = self.world.selected.clone();
        let mut chosen = if extend { before.clone() } else { Vec::new() };
        // SEL-15: a card is selected alone, so a control isn't added to it.
        chosen.retain(|id| self.is_control_id(*id));
        let any = matches!(event, EditEvent::Press { any: true, .. });
        let controls = self.selectable(stack, card, any);
        let found = match event {
            EditEvent::Press { x, y, .. } => {
                let hit = controls
                    .into_iter()
                    .rev()
                    // IMG-4: an image's clear pixels select what is under them.
                    .find(|(id, [l, t, r, b])| {
                        (*l..*r).contains(&x)
                            && (*t..*b).contains(&y)
                            && !self.clear_at(*id, (x.floor() as i64, y.floor() as i64))
                    });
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
            EditEvent::Move { .. }
            | EditEvent::Resize { .. }
            | EditEvent::Point { .. }
            | EditEvent::Curve { .. }
            | EditEvent::AddPoint { .. }
            | EditEvent::Pointer
            | EditEvent::GradientPoint { .. }
            | EditEvent::Create { .. } => false,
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
            // EDT-3: only what is shown, the group's own parts.
            let holder = self.edited_group_on(stack, card).unwrap_or(card);
            self.add_selectable(holder, menubar, any, &mut out);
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

/// A graphic's points with one added where its line passes nearest `at`
/// (GRC-12), within `reach`: between the two points of that line, rounded
/// to whole pixels as the points are. A polygon's line back to its first
/// point counts too. None when no line passes within reach.
fn point_added(points: &str, closed: bool, at: (f64, f64), reach: f64) -> Option<String> {
    let lines: Vec<&str> = points.lines().collect();
    // Each line of the shape: the indexes of its two points, in `lines`.
    let mut segments = Vec::new();
    let mut piece: Vec<usize> = Vec::new();
    let end_piece = |piece: &mut Vec<usize>, segments: &mut Vec<(usize, usize)>| {
        for w in piece.windows(2) {
            segments.push((w[0], w[1]));
        }
        if closed && piece.len() > 2 {
            segments.push((piece[piece.len() - 1], piece[0]));
        }
        piece.clear();
    };
    for (i, line) in lines.iter().enumerate() {
        if line.trim().is_empty() {
            end_piece(&mut piece, &mut segments);
        } else {
            piece.push(i);
        }
    }
    end_piece(&mut piece, &mut segments);
    let place = |i: usize| {
        let (x, y) = point_of(lines[i], "point").ok()?;
        Some((x as f64, y as f64))
    };
    let mut best: Option<(usize, usize, (f64, f64), f64)> = None;
    for (a, b) in segments {
        let (Some(p), Some(q)) = (place(a), place(b)) else {
            continue;
        };
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let length = dx * dx + dy * dy;
        let t = if length == 0.0 {
            0.0
        } else {
            (((at.0 - p.0) * dx + (at.1 - p.1) * dy) / length).clamp(0.0, 1.0)
        };
        let near = (p.0 + dx * t, p.1 + dy * t);
        let d = ((near.0 - at.0).powi(2) + (near.1 - at.1).powi(2)).sqrt();
        if d <= reach && best.is_none_or(|(_, _, _, bd)| d < bd) {
            best = Some((a, b, near, d));
        }
    }
    let (a, b, near, _) = best?;
    let new = format!(
        "{},{}",
        format_number(near.0.round()),
        format_number(near.1.round())
    );
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    // Between the two; the line back to a polygon's start goes at the end
    // of its piece.
    if b == a + 1 {
        out.insert(b, new);
    } else {
        out.insert(a + 1, new);
    }
    Some(out.join("\n"))
}

fn rect_text(rect: [f64; 4]) -> String {
    rect.map(format_number).join(",")
}

/// A path's handles as the view gives them (GRC-6): one line each,
/// "x,y,point" or "x,y,control,joined handles", counted from 1.
pub(super) fn handle_lines(handles: &[((f64, f64), bool, Vec<usize>)]) -> String {
    let round = |n: f64| format_number((n * 100.0).round() / 100.0);
    handles
        .iter()
        .map(|((x, y), control, joined)| {
            let joined: Vec<String> = joined.iter().map(|j| j.to_string()).collect();
            let kind = if *control { "control" } else { "point" };
            format!("{},{},{kind},{}", round(*x), round(*y), joined.join(" "))
        })
        .collect::<Vec<_>>()
        .join("\n")
}
