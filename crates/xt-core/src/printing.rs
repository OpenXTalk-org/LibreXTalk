//! Printing cards (PRN-1 to PRN-4): where each card goes on which page. The
//! host draws the pages and prints them; everything here is in points, 72 to
//! an inch, from the paper's top left corner.
//!
//! The rules are those OpenXTalk's Dictionary gives (read 2026-12-26).

use crate::value::{Array, Value};

/// The global print settings a job starts with, and takes as it goes on.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Setup {
    /// Width and height, already turned for landscape.
    pub paper: [f64; 2],
    /// Left, top, right, bottom.
    pub margins: [f64; 4],
    /// Between columns, between rows.
    pub gutters: [f64; 2],
    pub scale: f64,
    pub rows_first: bool,
}

/// One card on a page: what to draw, and where: left, top, right, bottom.
#[derive(Debug, Clone)]
struct Placed {
    rect: [f64; 4],
    card: Value,
}

/// What `open printing` starts and `close printing` sends (PRN-2), or a
/// `print` of its own.
#[derive(Debug)]
pub(crate) struct Job {
    pages: Vec<Vec<Placed>>,
    /// Where the next card goes on the last page.
    at: [f64; 2],
    /// How far the row (or column) being filled reaches.
    reach: f64,
    /// `print break`: the next card starts a page.
    broken: bool,
    /// `cancel printing`: nothing prints until the job is closed.
    pub cancelled: bool,
    /// `open printing to pdf` (PRN-6): the file, and what it says of itself.
    pub pdf: Option<(String, Value)>,
}

impl Job {
    pub fn new() -> Self {
        Job {
            pages: Vec::new(),
            at: [0.0; 2],
            reach: 0.0,
            broken: true,
            cancelled: false,
            pdf: None,
        }
    }

    /// `print break` (PRN-2). A second one leaves an empty page.
    pub fn page_break(&mut self) {
        if self.broken {
            self.pages.push(Vec::new());
        }
        self.broken = true;
    }

    fn new_page(&mut self, setup: &Setup) {
        self.pages.push(Vec::new());
        self.at = [setup.margins[0], setup.margins[1]];
        self.reach = 0.0;
        self.broken = false;
    }

    fn put(&mut self, rect: [f64; 4], card: Value) {
        if let Some(page) = self.pages.last_mut() {
            page.push(Placed { rect, card });
        }
    }

    /// `print ... into <rect>` (PRN-3): there, on the page being filled.
    pub fn place_into(&mut self, rect: [f64; 4], card: Value, setup: &Setup) {
        if self.broken {
            self.new_page(setup);
        }
        self.put(rect, card);
    }

    /// The next card, `size` in its own pixels, after the ones before it
    /// (PRN-3): across and then down, or down and then across, and on a new
    /// page when there is no more room. One larger than the page starts at
    /// the margins' corner and is cut off at the paper's edge.
    pub fn place(&mut self, size: [f64; 2], card: Value, setup: &Setup) {
        // The way cards go first, and the other way: 0 is across.
        let (along, over) = if setup.rows_first { (0, 1) } else { (1, 0) };
        let size = size.map(|n| n * setup.scale);
        let start = [setup.margins[0], setup.margins[1]];
        let end = [
            setup.paper[0] - setup.margins[2],
            setup.paper[1] - setup.margins[3],
        ];
        if self.broken {
            self.new_page(setup);
        }
        // Half a point of slack, so sizes that just fit do.
        let past = |at: f64, way: usize| at + size[way] > end[way] + 0.5;
        if self.at[along] > start[along] && past(self.at[along], along) {
            self.at[along] = start[along];
            self.at[over] += self.reach + setup.gutters[over];
            self.reach = 0.0;
        }
        if self.at[over] > start[over] && past(self.at[over], over) {
            self.new_page(setup);
        }
        let [x, y] = self.at;
        self.put([x, y, x + size[0], y + size[1]], card);
        self.at[along] += size[along] + setup.gutters[along];
        self.reach = self.reach.max(size[over]);
    }

    /// What the host gets: `pages`, each with its cards, each with the
    /// `rect` it goes in. A job with no cards is one empty page.
    pub fn pages(self) -> Value {
        let mut pages = self.pages;
        if pages.is_empty() {
            pages.push(Vec::new());
        }
        let pages = pages.into_iter().map(|page| {
            let cards = page.into_iter().map(|placed| {
                let mut card = match placed.card {
                    Value::Array(a) => (*a).clone(),
                    _ => Array::new(),
                };
                // A thousandth of a point is finer than any printer.
                let rect = placed
                    .rect
                    .map(|n| ((n * 1000.0).round() / 1000.0).to_string());
                card.set("rect", Value::from(rect.join(",")));
                Value::from(card)
            });
            let mut one = Array::new();
            one.set("cards", Value::from(Array::from_list(cards)));
            Value::from(one)
        });
        Value::from(Array::from_list(pages))
    }
}
