//! The cards visited (HIS-1): what `go back`, `go forth`, `recent card`,
//! and `the recentCards` go by. As in OpenXTalk (observed in OXT-Beyond
//! 9.7.1, 2026-12-25), it is a ring and a place in it, not a web browser's
//! list: past either end it goes on at the other, and a card gone to after
//! `go back` goes in just after the place, with the cards ahead kept.

use crate::objects::ObjId;

/// The most cards kept (HIS-5), of all stacks together. When it is full, a
/// new card takes the place of the one ahead of it, which is the oldest
/// unless the person went back.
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
    /// The card shown now, when `lock recent` kept it out of the list.
    unlisted: Option<ObjId>,
}

impl History {
    fn add(&mut self, card: ObjId) {
        if self.cards.get(self.at) == Some(&card) {
            return;
        }
        if self.cards.is_empty() {
            self.cards.push(card);
            self.at = 0;
            return;
        }
        self.at += 1;
        self.cards.insert(self.at, card);
        if self.cards.len() > MOST {
            let ahead = (self.at + 1) % self.cards.len();
            self.cards.remove(ahead);
            if ahead < self.at {
                self.at -= 1;
            }
        }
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
    /// which keeps `new` out of the list and the place as it was (LCK-6).
    pub fn visit(&mut self, old: Option<ObjId>, new: ObjId, locked: bool) {
        self.leave(old);
        self.unlisted = None;
        if !locked {
            self.add(new);
        } else if self.cards.get(self.at) != Some(&new) {
            self.unlisted = Some(new);
        }
    }

    /// Move in the list, and give the card there. None when nothing was
    /// visited yet. `exists` says whether a card is still there; deleted
    /// ones are taken out first.
    pub fn step(
        &mut self,
        old: Option<ObjId>,
        step: Step,
        count: i64,
        exists: impl Fn(ObjId) -> bool,
    ) -> Option<ObjId> {
        self.leave(old);
        self.unlisted = None;
        let kept_before = self.cards.iter().take(self.at + 1);
        let kept_before = kept_before.filter(|c| exists(**c)).count();
        self.cards.retain(|c| exists(*c));
        self.at = kept_before.saturating_sub(1);
        let last = self.cards.len().checked_sub(1)?;
        let size = self.cards.len() as i64;
        // Whole turns of the ring come back to the same place.
        let count = count.rem_euclid(size);
        self.at = match step {
            Step::Back => (self.at as i64 - count).rem_euclid(size) as usize,
            Step::Forth => (self.at as i64 + count).rem_euclid(size) as usize,
            Step::Start => 0,
            Step::Finish => last,
        };
        Some(self.cards[self.at])
    }

    /// The cards from the place in the list backward, all the way round
    /// (HIS-4). The second is `recent card` (PSH-4).
    pub fn cards(&self) -> impl Iterator<Item = ObjId> + '_ {
        let (to_here, ahead) = self.cards.split_at(self.cards.len().min(self.at + 1));
        to_here.iter().rev().chain(ahead.iter().rev()).copied()
    }
}
