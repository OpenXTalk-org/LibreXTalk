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
use crate::objects::ObjId;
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
    view: Value,
    /// Its pictures given apart (IMG-23), which every view has to name.
    pictures: Vec<(u64, Rc<Bytes>)>,
}

#[derive(Default)]
pub(super) struct KeptViews {
    around: Around,
    views: HashMap<ObjId, Kept>,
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
        make: impl Fn() -> Result<Value, XtError>,
    ) -> Result<Value, XtError> {
        let alone = |o: &crate::objects::Object| stands_alone(o.kind) && o.part.is_none();
        // Only while the screen's view is made: a snapshot or a printed card
        // is described in other circumstances.
        if !self.apart.borrow().is_giving() || !self.world.get(id).is_some_and(alone) {
            return make();
        }
        let stamp = self.world.stamp(id);
        if let Some(kept) = self.kept_views.borrow().views.get(&id) {
            if kept.stamp == stamp {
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
            view: view.clone(),
            pictures,
        };
        self.kept_views.borrow_mut().views.insert(id, kept);
        Ok(view)
    }
}
