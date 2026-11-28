//! Menu items: reading a menu button's `text` (MNU-1, CLAUDE.md 5.24).
//!
//! A menu button lists its items in its `text`, one per line, with
//! LiveCode's item markup, as remembered from its documentation (check
//! against OXT's documentation):
//!
//! - a line that is just `-` is a separator;
//! - a leading `(` disables the item (the `(` is not shown);
//! - `!c` at the start marks the item checked, `!n` unchecked (a checkbox
//!   item that is off);
//! - `/X` at the end gives the shortcut X (Command or Control plus X);
//! - `&` before a letter marks that letter as the mnemonic (`&&` is a
//!   plain `&`);
//! - each leading tab makes the line one level deeper: a submenu item of
//!   the nearest line above it that is one level shallower.
//!
//! The engine parses the markup once, here, so every backend draws the
//! same menu and the page needs no parser of its own.

/// One line of a menu.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MenuItem {
    /// What the menu shows, without markup.
    pub label: String,
    /// How many tabs the line started with: 0 for the menu itself, 1 for a
    /// submenu of the item above, and so on.
    pub depth: usize,
    pub separator: bool,
    pub enabled: bool,
    /// `Some(true)` checked, `Some(false)` a check item that is off, `None`
    /// an ordinary item.
    pub checked: Option<bool>,
    /// The shortcut letter, if any.
    pub shortcut: Option<char>,
    /// The mnemonic letter, if any.
    pub mnemonic: Option<char>,
    /// The item's line number in the button's text, from 1: what
    /// `the menuHistory` becomes when it is chosen.
    pub line: usize,
    /// The labels from the top level down to this item, joined with `|`:
    /// what `menuPick` receives for a submenu item (`File|Recent|a.txt`).
    pub path: String,
}

/// Parse a menu button's text into its items (MNU-1).
pub fn parse_menu(text: &str) -> Vec<MenuItem> {
    let mut items = Vec::new();
    // The labels of the items above, by depth, to build each item's path.
    let mut parents: Vec<String> = Vec::new();
    for (i, raw) in text.split('\n').enumerate() {
        let line = raw.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let depth = line.chars().take_while(|c| *c == '\t').count();
        let mut rest = &line[depth..];
        let mut item = MenuItem {
            depth,
            enabled: true,
            line: i + 1,
            ..MenuItem::default()
        };
        if rest.trim() == "-" {
            item.separator = true;
            item.enabled = false;
            items.push(item);
            continue;
        }
        if let Some(r) = rest.strip_prefix('(') {
            item.enabled = false;
            rest = r;
        }
        if let Some(r) = rest.strip_prefix("!c") {
            item.checked = Some(true);
            rest = r;
        } else if let Some(r) = rest.strip_prefix("!n") {
            item.checked = Some(false);
            rest = r;
        }
        // `/X` at the end: a shortcut. A `/` with more than one character
        // after it is part of the label (`Read/Write`).
        let mut body = rest.to_string();
        if let Some(at) = body.rfind('/') {
            let after: Vec<char> = body[at + 1..].chars().collect();
            if after.len() == 1 && !after[0].is_whitespace() {
                item.shortcut = Some(after[0]);
                body.truncate(at);
            }
        }
        let (label, mnemonic) = take_mnemonic(&body);
        item.label = label;
        item.mnemonic = mnemonic;
        parents.truncate(depth);
        let mut path: Vec<&str> = parents.iter().map(String::as_str).collect();
        path.push(&item.label);
        item.path = path.join("|");
        parents.push(item.label.clone());
        items.push(item);
    }
    items
}

/// One line of a menu button's text, taken apart so a single property of
/// the item can be changed and the line written back (MNU-10).
#[derive(Debug, Clone, PartialEq)]
pub struct LineParts {
    pub depth: usize,
    pub disabled: bool,
    pub checked: Option<bool>,
    /// The label with its `&` markers still in it.
    pub body: String,
    pub shortcut: Option<char>,
}

impl LineParts {
    pub fn read(raw: &str) -> Self {
        let depth = raw.chars().take_while(|c| *c == '\t').count();
        let mut rest = &raw[depth..];
        let disabled = match rest.strip_prefix('(') {
            Some(r) => {
                rest = r;
                true
            }
            None => false,
        };
        let checked = if let Some(r) = rest.strip_prefix("!c") {
            rest = r;
            Some(true)
        } else if let Some(r) = rest.strip_prefix("!n") {
            rest = r;
            Some(false)
        } else {
            None
        };
        let mut body = rest.to_string();
        let mut shortcut = None;
        if let Some(at) = body.rfind('/') {
            let after: Vec<char> = body[at + 1..].chars().collect();
            if after.len() == 1 && !after[0].is_whitespace() {
                shortcut = Some(after[0]);
                body.truncate(at);
            }
        }
        LineParts {
            depth,
            disabled,
            checked,
            body,
            shortcut,
        }
    }

    pub fn write(&self) -> String {
        let mut out = "\t".repeat(self.depth);
        if self.disabled {
            out.push('(');
        }
        match self.checked {
            Some(true) => out.push_str("!c"),
            Some(false) => out.push_str("!n"),
            None => {}
        }
        out.push_str(&self.body);
        if let Some(c) = self.shortcut {
            out.push('/');
            out.push(c);
        }
        out
    }

    /// The label as shown: without `&` markers.
    pub fn label(&self) -> String {
        take_mnemonic(&self.body).0
    }

    /// Set the label; a `&` in it is written `&&` so it stays a plain `&`.
    pub fn set_label(&mut self, label: &str) {
        self.body = label.replace('&', "&&");
    }
}

/// Remove `&` mnemonic markers: `&Copy` is `Copy` with mnemonic `C`, and
/// `&&` is a plain `&`.
fn take_mnemonic(text: &str) -> (String, Option<char>) {
    let mut out = String::with_capacity(text.len());
    let mut mnemonic = None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '&' {
            match chars.peek() {
                Some('&') => {
                    out.push('&');
                    chars.next();
                }
                Some(&next) if mnemonic.is_none() => mnemonic = Some(next),
                _ => {}
            }
        } else {
            out.push(c);
        }
    }
    (out, mnemonic)
}

/// Find the item a choice names: a line number (`3`), a path
/// (`File|Recent|a.txt`), or a top-level label (`Copy`), ignoring case.
/// Separators and disabled items can't be chosen.
pub fn find_item<'a>(items: &'a [MenuItem], choice: &str) -> Option<&'a MenuItem> {
    let choice = choice.trim();
    let found = if let Ok(n) = choice.parse::<usize>() {
        items.iter().find(|i| i.line == n)
    } else {
        items
            .iter()
            .find(|i| i.path.eq_ignore_ascii_case(choice))
            .or_else(|| {
                items
                    .iter()
                    .find(|i| i.depth == 0 && i.label.eq_ignore_ascii_case(choice))
            })
    };
    found.filter(|i| i.enabled && !i.separator)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup_is_read() {
        let items = parse_menu("&Copy/C\n(Paste/V\n-\n!cRuler\n!nGrid\nRead/Write\nTom && Jerry");
        let labels: Vec<&str> = items.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(
            labels,
            vec![
                "Copy",
                "Paste",
                "",
                "Ruler",
                "Grid",
                "Read/Write",
                "Tom & Jerry"
            ]
        );
        assert_eq!(items[0].shortcut, Some('C'));
        assert_eq!(items[0].mnemonic, Some('C'));
        assert!(!items[1].enabled);
        assert!(items[2].separator);
        assert_eq!(items[3].checked, Some(true));
        assert_eq!(items[4].checked, Some(false));
        assert_eq!(items[5].shortcut, None);
        assert_eq!(items[6].mnemonic, None);
    }

    #[test]
    fn a_line_round_trips_through_its_parts() {
        for raw in [
            "\t(!cSave &As/S",
            "Plain",
            "!nGrid",
            "Read/Write",
            "(Tom && Jerry",
        ] {
            assert_eq!(LineParts::read(raw).write(), raw);
        }
        let mut p = LineParts::read("&Copy/C");
        assert_eq!(p.label(), "Copy");
        p.set_label("Cut & Paste");
        p.shortcut = None;
        p.disabled = true;
        assert_eq!(p.write(), "(Cut && Paste");
    }

    #[test]
    fn tabs_make_submenus_with_paths() {
        let items = parse_menu("New\nRecent\n\ta.txt\n\tb.txt\n\t\tdeep\nQuit");
        let paths: Vec<(&str, usize)> = items.iter().map(|i| (i.path.as_str(), i.depth)).collect();
        assert_eq!(
            paths,
            vec![
                ("New", 0),
                ("Recent", 0),
                ("Recent|a.txt", 1),
                ("Recent|b.txt", 1),
                ("Recent|b.txt|deep", 2),
                ("Quit", 0)
            ]
        );
        assert_eq!(items[2].line, 3);
    }

    #[test]
    fn items_are_found_by_number_path_or_label() {
        let items = parse_menu("New\n(Locked\nRecent\n\ta.txt\n-");
        assert_eq!(
            find_item(&items, "1").map(|i| i.label.as_str()),
            Some("New")
        );
        assert_eq!(find_item(&items, "recent|A.TXT").map(|i| i.line), Some(4));
        assert_eq!(find_item(&items, "new").map(|i| i.line), Some(1));
        assert!(find_item(&items, "Locked").is_none(), "disabled");
        assert!(find_item(&items, "5").is_none(), "separator");
        assert!(
            find_item(&items, "a.txt").is_none(),
            "a submenu item needs its path"
        );
    }
}
