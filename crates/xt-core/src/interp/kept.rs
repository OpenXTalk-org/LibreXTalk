//! Descriptions of controls kept from one view to the next (BKD-6).
//!
//! The backend asks for the whole view after every change, and describing a
//! control takes some 25 microseconds: a card of 1,500 took 37 ms, though a
//! script had changed one button. So a control that hasn't changed, in
//! circumstances that haven't changed, isn't described again.
//!
//! What a description depends on beside the control itself is either an
//! object of another kind (a group, card, stack, or image: the world's `wide`
//! count goes up when any of those changes) or in `Around`. Where this is
//! checked (`debug_assertions`, so in every test), each kept description is
//! also made afresh and compared: something missing from `Around` fails a
//! test.

use std::collections::HashMap;
use std::rc::Rc;

use super::Interpreter;
use crate::ast::ObjKind;
use crate::objects::{ObjId, PassedOn, COLOR_PROPS};
use crate::theme::Look;
use crate::value::{Bytes, Value};
use crate::XtError;

/// What descriptions depend on that isn't an object.
#[derive(Clone, PartialEq, Default)]
struct Around {
    wide: u64,
    look: Option<Look>,
    selection: Option<(ObjId, usize, usize)>,
    selected: Vec<ObjId>,
    grabbed: Option<ObjId>,
    tool: String,
    hints: HashMap<String, String>,
    script_colors: String,
    default_folder: Option<String>,
    pictures_from: Option<usize>,
    stacks: Vec<ObjId>,
    open: Vec<ObjId>,
}

/// One control's description, as it was at `stamp`.
struct Kept {
    stamp: u64,
    /// How often groups had changed color when it was last right, and what
    /// its owner passed on to it then (BKD-14).
    tints: u64,
    passed: Option<Rc<PassedOn>>,
    view: Value,
    /// Its pictures given apart (IMG-23), which every view has to name.
    pictures: Vec<(u64, Rc<Bytes>)>,
}

#[derive(Default)]
pub(super) struct KeptViews {
    around: Around,
    views: HashMap<ObjId, Kept>,
    /// What each owner passes on, worked out once for all its parts, and
    /// the world's `tints` and `wide` it was worked out at.
    passed: HashMap<ObjId, Rc<PassedOn>>,
    passed_at: (u64, u64),
}

/// The kinds with nothing inside them that other objects take their look
/// from. Scripted parts may be made of anything, so they aren't kept.
pub(crate) fn stands_alone(kind: ObjKind) -> bool {
    matches!(
        kind,
        ObjKind::Button | ObjKind::Field | ObjKind::Graphic | ObjKind::Scrollbar
    )
}

impl Interpreter {
    /// Before a view is made: forget everything if something around the
    /// controls changed, and controls that are gone.
    pub(super) fn check_kept_views(&self, look: &Look) {
        let around = Around {
            wide: self.world.wide,
            look: Some(look.clone()),
            selection: self.selection,
            selected: self.world.selected.clone(),
            grabbed: self.grabbed,
            tool: self.tool.clone(),
            hints: self.hints.clone(),
            script_colors: self.script_colors.clone(),
            default_folder: self.default_folder.clone(),
            pictures_from: self.apart.borrow().from(),
            stacks: self.world.stacks.clone(),
            open: self.world.open.clone(),
        };
        let mut kept = self.kept_views.borrow_mut();
        if kept.around != around {
            kept.around = around;
            kept.views.clear();
        }
    }

    /// A control's description for the screen: the kept one if it is still
    /// true, else a new one from `make`.
    pub(super) fn kept_view(
        &self,
        id: ObjId,
        look: &Look,
        make: impl Fn() -> Result<Value, XtError>,
    ) -> Result<Value, XtError> {
        let alone = |o: &crate::objects::Object| stands_alone(o.kind) && o.part.is_none();
        // Only while the screen's view is made: a snapshot or a printed card
        // is described in other circumstances.
        if !self.apart.borrow().is_giving() || !self.world.get(id).is_some_and(alone) {
            return make();
        }
        let stamp = self.world.stamp(id);
        self.color_again(id, stamp, look)?;
        if let Some(kept) = self.kept_views.borrow().views.get(&id) {
            if kept.stamp == stamp && kept.tints == self.world.tints {
                self.apart.borrow_mut().give_again(&kept.pictures);
                #[cfg(debug_assertions)]
                {
                    let text =
                        |v: &Value| crate::json::to_json(v, crate::json::Layout::Minified, None);
                    assert_eq!(text(&kept.view), text(&make()?), "a stale view (BKD-6)");
                }
                return Ok(kept.view.clone());
            }
        }
        self.apart.borrow_mut().start_log();
        let view = make()?;
        let pictures = self.apart.borrow_mut().take_log();
        let kept = Kept {
            stamp,
            tints: self.world.tints,
            passed: self.passed_to(id),
            view: view.clone(),
            pictures,
        };
        self.kept_views.borrow_mut().views.insert(id, kept);
        Ok(view)
    }

    /// What a control takes its colors from, where it has none itself.
    fn passed_to(&self, id: ObjId) -> Option<Rc<PassedOn>> {
        let owner = self.world.get(id)?.parent?;
        let at = (self.world.tints, self.world.wide);
        let mut kept = self.kept_views.borrow_mut();
        if kept.passed_at != at {
            kept.passed_at = at;
            kept.passed.clear();
        }
        let new = || Rc::new(self.world.passes_on(owner));
        Some(kept.passed.entry(owner).or_insert_with(new).clone())
    }

    /// BKD-14: a group changed color since a control was described. Nearly
    /// always that is all there is to it: the control has that color itself,
    /// and its description stands, or its colors are worked out again and
    /// the rest stands. A data grid's row that is chosen colors itself, and
    /// may hold hundreds of controls.
    fn color_again(&self, id: ObjId, stamp: u64, look: &Look) -> Result<(), XtError> {
        let (before, mut view) = match self.kept_views.borrow().views.get(&id) {
            Some(k) if k.stamp == stamp && k.tints != self.world.tints => {
                (k.passed.clone(), k.view.clone())
            }
            _ => return Ok(()),
        };
        let passed = self.passed_to(id);
        let (Some(before), Some(now)) = (&before, &passed) else {
            return Ok(());
        };
        if before != now {
            let Value::Array(item) = &mut view else {
                return Ok(());
            };
            // Patterns go by what is nearer, and an icon may be drawn in the
            // control's colors: then it is all described again.
            let pictures = ["icons", "patterns"];
            if before.patterned || now.patterned || pictures.iter().any(|k| item.get(k).is_some()) {
                return Ok(());
            }
            let colors = self.colors_of(id, look)?;
            let old = item.get("colors");
            let changed = COLOR_PROPS.iter().any(|p| {
                let old = old.and_then(|o| match o {
                    Value::Array(o) => o.get(p),
                    _ => None,
                });
                old.map(|v| v.text()) != colors.get(p).map(|v| v.text())
            });
            if changed {
                Rc::make_mut(item).set("colors", Value::from(colors));
            }
        }
        if let Some(kept) = self.kept_views.borrow_mut().views.get_mut(&id) {
            kept.tints = self.world.tints;
            kept.passed = passed;
            kept.view = view;
        }
        Ok(())
    }
}
