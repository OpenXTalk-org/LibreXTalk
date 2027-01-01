//! Pictures given to the backend apart from the view (IMG-23).
//!
//! A view is text, so a picture inside it is a base64 `data:` address, made
//! again for every redraw, and a third larger than the picture. A backend that can
//! keep pictures itself asks for the larger ones apart: the view then has
//! only `picture:7`, and the backend reads picture 7's bytes once.

use std::rc::Rc;

use super::Interpreter;
use crate::value::{Array, Bytes, Value};

/// How a picture given apart is written in the view, before its number.
const ADDRESS: &str = "picture:";

/// The pictures of the last view, by number.
#[derive(Default)]
pub(super) struct Apart {
    /// Pictures of at least this many bytes are given apart; `None` for a
    /// backend that hasn't asked, which gets every picture as `data:`.
    from: Option<usize>,
    /// True only while a view for the screen is made. Everything else a
    /// backend is given (a snapshot's parts, a control to measure) and
    /// everything that is saved has `data:` addresses, which need nothing
    /// from outside them.
    giving: bool,
    /// The numbers given so far. One is never used again, so a backend can
    /// never take a new picture for an old one.
    count: u64,
    /// The view before this one, to find pictures that haven't changed.
    before: Vec<(u64, Rc<Bytes>)>,
    /// The view being made, or the last one made. Holding a picture here
    /// copies nothing: it is the image's own data, shared.
    now: Vec<(u64, Rc<Bytes>)>,
    /// Those given since `start_log`, for a description that is kept.
    log: Vec<(u64, Rc<Bytes>)>,
}

impl Apart {
    /// This picture's address, or `None` if it goes in the view itself.
    fn give(&mut self, bytes: &Rc<Bytes>) -> Option<String> {
        let from = self.from.filter(|_| self.giving)?;
        let data = bytes.as_bytes();
        if data.len() < from || !kept_apart(data) {
            return None;
        }
        // The same data (nearly always the very same `Rc`, so nothing is
        // read), else equal data, has the number it had.
        let same = |(_, p): &&(u64, Rc<Bytes>)| Rc::ptr_eq(p, bytes);
        let equal = |(_, p): &&(u64, Rc<Bytes>)| p == bytes;
        let known = (self.now.iter().find(same))
            .or_else(|| self.before.iter().find(same))
            .or_else(|| self.now.iter().find(equal))
            .or_else(|| self.before.iter().find(equal))
            .map(|(n, _)| *n);
        let number = known.unwrap_or_else(|| {
            self.count += 1;
            self.count
        });
        if !self.now.iter().any(|(n, _)| *n == number) {
            self.now.push((number, bytes.clone()));
        }
        self.log.push((number, bytes.clone()));
        Some(format!("{ADDRESS}{number}"))
    }

    pub(super) fn from(&self) -> Option<usize> {
        self.from
    }

    pub(super) fn is_giving(&self) -> bool {
        self.giving
    }

    pub(super) fn start_log(&mut self) {
        self.log.clear();
    }

    pub(super) fn take_log(&mut self) -> Vec<(u64, Rc<Bytes>)> {
        std::mem::take(&mut self.log)
    }

    /// Give the pictures of a kept description (BKD-6) by their numbers.
    pub(super) fn give_again(&mut self, pictures: &[(u64, Rc<Bytes>)]) {
        for (number, bytes) in pictures {
            if !self.now.iter().any(|(n, _)| n == number) {
                self.now.push((*number, bytes.clone()));
            }
        }
    }
}

/// SVG stays in the view: the page reads its text to draw it as pixels
/// (DRW-4), and the engine compares it with what was drawn.
fn kept_apart(data: &[u8]) -> bool {
    crate::base64::image_type(data).is_some_and(|kind| kind != "image/svg+xml")
}

impl Interpreter {
    /// Give the backend pictures of at least `from` bytes apart from the
    /// view (IMG-23): `picture:7`, whose bytes `picture_apart` gives. The
    /// view's `pictures` lists each address in it, with the picture's type.
    pub fn set_pictures_apart(&mut self, from: usize) {
        self.apart.get_mut().from = Some(from);
    }

    /// The bytes of a picture in the last view (IMG-23), until the next one.
    pub fn picture_apart(&self, number: u64) -> Option<Rc<Bytes>> {
        let apart = self.apart.borrow();
        let found = apart.now.iter().find(|(n, _)| *n == number)?;
        Some(found.1.clone())
    }

    /// Make a view for the screen with `make`, its pictures apart.
    pub(super) fn with_pictures_apart<T>(&self, make: impl FnOnce() -> T) -> T {
        {
            let mut apart = self.apart.borrow_mut();
            apart.giving = true;
            apart.before = std::mem::take(&mut apart.now);
        }
        let made = make();
        let mut apart = self.apart.borrow_mut();
        apart.giving = false;
        // Pictures no longer shown are let go of here.
        apart.before.clear();
        made
    }

    /// A picture's address in the view: apart, or as `data:` (BIN-9).
    pub(super) fn picture_address(&self, bytes: &Rc<Bytes>) -> Option<String> {
        let apart = self.apart.borrow_mut().give(bytes);
        apart.or_else(|| super::data_url(bytes.as_bytes()))
    }

    /// The addresses and types of the pictures given apart, if any.
    pub(super) fn pictures_given(&self) -> Option<Array> {
        let apart = self.apart.borrow();
        let mut list = Array::new();
        for (number, bytes) in &apart.now {
            let kind = crate::base64::image_type(bytes.as_bytes()).unwrap_or_default();
            list.set(&format!("{ADDRESS}{number}"), Value::from(kind));
        }
        (!list.is_empty()).then_some(list)
    }
}
