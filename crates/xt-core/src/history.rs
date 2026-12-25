//! The cards visited (HIS-1): what `go back`, `go forth`, `recent card`,
//! and `the recentCards` go by. It works as a web browser's history does: a
//! list, and a place in it that `go back` and `go forth` move.

use crate::objects::ObjId;

/// The most cards kept (HIS-5), of all stacks together; the oldest is
/// dropped first. As in OXT-Beyond 9.7.1 (observed 2026-12-25).
const MOST: usize = 32;

/// Which way `go` moves in the history (HIS-2, HIS-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Back,
    Forth,
    /// The oldest card kept.
    Start,
    /// The newest one.
    Finish,
}

#[derive(Default)]
pub struct History {
    /// Oldest first.
    cards: Vec<ObjId>,
    /// Where in `cards` the person is.
    at: usize,
    /// `recent card` (PSH-4): the card shown before this one.
    recent: Option<ObjId>,
    /// The card shown now, when `lock recent` kept it out of the list.
    unlisted: Option<ObjId>,
}

impl History {
    /// The card at the place in the list, if there is one.
    fn here(&self) -> Option<ObjId> {
        self.cards.get(self.at).copied()
    }

    fn add(&mut self, card: ObjId) {
        if self.here() == Some(card) {
            return;
        }
        // Going somewhere new after `go back` drops what was ahead.
        self.cards.truncate(self.at + 1);
        self.cards.push(card);
        if self.cards.len() > MOST {
            self.cards.remove(0);
        }
        self.at = self.cards.len() - 1;
    }

    /// The card being left goes in the list if it isn't there: the first
    /// card, or one shown some way other than `go`, such as a click on
    /// another stack's window.
    fn leave(&mut self, old: Option<ObjId>) {
        if let Some(old) = old.filter(|o| self.unlisted != Some(*o)) {
            self.add(old);
        }
    }

    /// The card changes from `old` to `new`. `locked`: `the lockRecent`,
    /// which keeps `new` out of the list (LCK-6).
    pub fn visit(&mut self, old: Option<ObjId>, new: ObjId, locked: bool) {
        self.leave(old);
        // From a card kept out of the list, the recent card is the last one
        // in it.
        if let Some(before) = self.here().filter(|c| *c != new) {
            self.recent = Some(before);
        }
        self.unlisted = None;
        if !locked {
            self.add(new);
        } else if self.here() != Some(new) {
            self.unlisted = Some(new);
        }
    }

    /// Move in the list, and give the card there: past either end, it is the
    /// card at that end. None when nothing was visited yet. `exists` says
    /// whether a card is still there; deleted ones are taken out first.
    pub fn step(
        &mut self,
        old: Option<ObjId>,
        step: Step,
        count: i64,
        exists: impl Fn(ObjId) -> bool,
    ) -> Option<ObjId> {
        self.leave(old);
        let kept_before = self.cards.iter().take(self.at + 1);
        let kept_before = kept_before.filter(|c| exists(**c)).count();
        self.cards.retain(|c| exists(*c));
        self.at = kept_before.saturating_sub(1);
        let last = self.cards.len().checked_sub(1)?;
        // From a card kept out of the list, one step back is the last card
        // in it.
        let from = self.at as i64 + i64::from(self.unlisted.is_some());
        let place = match step {
            Step::Back => from.saturating_sub(count),
            Step::Forth => (self.at as i64).saturating_add(count),
            Step::Start => 0,
            Step::Finish => last as i64,
        };
        let before = self.here();
        self.at = place.clamp(0, last as i64) as usize;
        self.unlisted = None;
        if before != self.here() {
            self.recent = before;
        }
        self.here()
    }

    pub fn recent(&self) -> Option<ObjId> {
        self.recent
    }

    /// The cards visited up to the place in the list, newest first (HIS-4).
    pub fn cards(&self) -> impl Iterator<Item = ObjId> + '_ {
        self.cards.iter().take(self.at + 1).rev().copied()
    }
}
