//! Menu items: reading a menu button's `text` (MNU-1, CLAUDE.md 5.24).
//!
//! A menu button lists its items in its `text`, one per line, with
//! LiveCode's item markup, as remembered from its documentation (check
//! against OXT's documentation):
//!
//! - a line that is just `-` is a separator;
//! - a leading `(` disables the item (the `(` is not shown; `\\(` is a
//!   plain `(`);
//! - `!c` at the start marks the item checked, `!n` unchecked (a checkbox
//!   item that is off); `!r` gives it a diamond (a chosen radio item) and
//!   `!u` none (a radio item that is off) (MNU-36);
//! - `/X` at the end gives the shortcut X (Command or Control plus X);
//!   `//` is a plain `/`; modifiers may come before the key (MNU-41, as
//!   OXT-Beyond 9.7.1's Dictionary entry `menu` gives them): marks, `^`
//!   Command, `@` Shift, `#` Option, `%` Control (`/^@Z`), or words with a
//!   space before the key (`/command shift Z`); on Windows and Linux
//!   Command is Control;
//! - `&` before a letter marks that letter as the mnemonic (`&&` is a
//!   plain `&`);
//! - each leading tab makes the line one level deeper: a submenu item of
//!   the nearest line above it that is one level shallower.
//!
//! OXT's guide ("Programming a User Interface", Ticks, Dashes & Checks in
//! Menus) puts the `(` and `!` marks before the tabs (MetaCard's menus
//! write `!u` + tab + `none`); they are read before or after them (MNU-36).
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
    /// A radio item (`!r`, `!u`): its mark is a diamond, not a check.
    pub radio: bool,
    /// The shortcut's key, if any: a character, or one of OXT's named keys
    /// (`F5`, `Left`, `PgUp`, MNU-42).
    pub shortcut: Option<String>,
    /// The keys held with it (MNU-41): `command`, `control`, `option`,
    /// `shift`, in that order; `command` alone for a plain `/X`.
    pub modifiers: Vec<&'static str>,
    /// The mnemonic letter, if any.
    pub mnemonic: Option<char>,
    /// The item's line number in the button's text, from 1: what
    /// `the menuHistory` becomes when it is chosen.
    pub line: usize,
    /// The labels from the top level down to this item, joined with `|`:
    /// what `menuPick` receives for a submenu item (`File|Recent|a.txt`).
    pub path: String,
}

/// Parse a menu button's text into its items (MNU-1), each line read as
/// `LineParts` reads it, so the menu and the item commands agree.
pub fn parse_menu(text: &str) -> Vec<MenuItem> {
    let mut items = Vec::new();
    // The labels of the items above, by depth, to build each item's path.
    let mut parents: Vec<String> = Vec::new();
    for (i, raw) in text.split('\n').enumerate() {
        let line = raw.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let parts = LineParts::read(line);
        let mut item = MenuItem {
            depth: parts.depth,
            enabled: !parts.disabled,
            line: i + 1,
            ..MenuItem::default()
        };
        if parts.body.trim() == "-" && parts.shortcut.is_none() {
            item.separator = true;
            item.enabled = false;
            items.push(item);
            continue;
        }
        item.checked = parts.checked;
        item.radio = parts.radio;
        item.shortcut = parts.shortcut;
        item.modifiers = parts.modifiers.clone();
        let (label, mnemonic) = take_mnemonic(&parts.body);
        item.label = label;
        item.mnemonic = mnemonic;
        parents.truncate(item.depth);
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
    /// `!r` or `!u` rather than `!c` or `!n` (MNU-36).
    pub radio: bool,
    /// The label with its `&` and `\\(` markers still in it, and `//` as
    /// written.
    pub body: String,
    pub shortcut: Option<String>,
    /// The keys held with it (MNU-41), as `MenuItem::modifiers`.
    pub modifiers: Vec<&'static str>,
    /// Whether the `(` and `!` marks are written before the tabs, as OXT's
    /// guide has them; a line read with them after its tabs keeps them
    /// there.
    pub marks_first: bool,
}

impl LineParts {
    pub fn read(raw: &str) -> Self {
        let mut rest = raw;
        let mut disabled = false;
        let mut checked = None;
        let mut radio = false;
        // Marks before the tabs, then the tabs, then marks after them.
        let mut marks = |rest: &mut &str| -> bool {
            let mut found = false;
            loop {
                if let Some(r) = rest.strip_prefix('(') {
                    disabled = true;
                    *rest = r;
                } else if let Some((r, c, is_radio)) = [
                    ("!c", true, false),
                    ("!n", false, false),
                    ("!r", true, true),
                    ("!u", false, true),
                ]
                .iter()
                .find_map(|(m, c, is_radio)| rest.strip_prefix(m).map(|r| (r, *c, *is_radio)))
                {
                    checked = Some(c);
                    radio = is_radio;
                    *rest = r;
                } else {
                    return found;
                }
                found = true;
            }
        };
        let before = marks(&mut rest);
        let depth = rest.chars().take_while(|c| *c == '\t').count();
        rest = &rest[depth..];
        let after = marks(&mut rest);
        let mut body = rest.to_string();
        let mut shortcut = None;
        let mut modifiers = Vec::new();
        // `/X` at the end is a shortcut, with any modifiers before the key
        // (MNU-41); a `/` with other text after it is part of the label
        // (`Read/Write`), and `//` is a plain `/`.
        if let Some(at) = body.rfind('/') {
            let doubled = at > 0 && body[..at].ends_with('/');
            if let (Some((key, mods)), false) = (accelerator(&body[at + 1..]), doubled) {
                shortcut = Some(key);
                modifiers = mods;
                body.truncate(at);
            }
        }
        LineParts {
            depth,
            disabled,
            checked,
            radio,
            body,
            shortcut,
            modifiers,
            marks_first: before || !after,
        }
    }

    pub fn write(&self) -> String {
        let mut marks = String::new();
        if self.disabled {
            marks.push('(');
        }
        match (self.checked, self.radio) {
            (Some(true), false) => marks.push_str("!c"),
            (Some(false), false) => marks.push_str("!n"),
            (Some(true), true) => marks.push_str("!r"),
            (Some(false), true) => marks.push_str("!u"),
            (None, _) => {}
        }
        let tabs = "\t".repeat(self.depth);
        let mut out = if self.marks_first {
            marks + &tabs
        } else {
            tabs + &marks
        };
        out.push_str(&self.body);
        if let Some(c) = &self.shortcut {
            out.push('/');
            // Command alone is the plain form for a character, and no
            // modifiers for a named key (MNU-42); others as marks (MNU-41).
            let plain: &[&str] = if named_key(c).is_some() {
                &[]
            } else {
                &["command"]
            };
            if self.modifiers != plain {
                for m in &self.modifiers {
                    out.push(match *m {
                        "command" => '^',
                        "control" => '%',
                        "option" => '#',
                        _ => '@',
                    });
                }
            }
            out.push_str(c);
        }
        out
    }

    /// The label as shown: without `&` markers, `\\(` and `//` as plain
    /// characters.
    pub fn label(&self) -> String {
        take_mnemonic(&self.body).0
    }

    /// Set the label; a `&` in it is written `&&` so it stays a plain `&`.
    pub fn set_label(&mut self, label: &str) {
        self.body = label.replace('&', "&&");
    }
}

/// OXT's named keys (MNU-42, from OXT-Beyond 9.7.1's Dictionary entry
/// `menu`), as they are written back.
const NAMED_KEYS: [&str; 30] = [
    "F1",
    "F2",
    "F3",
    "F4",
    "F5",
    "F6",
    "F7",
    "F8",
    "F9",
    "F10",
    "F11",
    "F12",
    "F13",
    "F14",
    "F15",
    "Left",
    "Up",
    "Right",
    "Down",
    "Backspace",
    "Delete",
    "Tab",
    "Space",
    "Return",
    "Enter",
    "Home",
    "End",
    "Escape",
    "PgUp",
    "PgDown",
];

/// A named key in any case, as OXT writes it; `Insert` too, which Macs
/// don't have.
pub fn named_key(text: &str) -> Option<&'static str> {
    NAMED_KEYS
        .iter()
        .chain(&["Insert"])
        .find(|k| k.eq_ignore_ascii_case(text))
        .copied()
}

/// A shortcut's key: one character, or a named key.
fn key_of(text: &str) -> Option<String> {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if !c.is_whitespace() => Some(c.to_string()),
        _ => named_key(text).map(String::from),
    }
}

/// MNU-41: the key and its modifiers from the text after a menu item's
/// last `/`, in any of OXT's forms; none for text that is no shortcut.
/// MNU-42: a named key alone has no modifiers; a character alone has
/// Command.
fn accelerator(text: &str) -> Option<(String, Vec<&'static str>)> {
    let order = ["command", "control", "option", "shift"];
    let sorted = |found: Vec<&'static str>| -> Vec<&'static str> {
        order
            .iter()
            .copied()
            .filter(|m| found.contains(m))
            .collect()
    };
    if let Some(key) = key_of(text) {
        let alone = if named_key(&key).is_some() {
            vec![]
        } else {
            vec!["command"]
        };
        return Some((key, alone));
    }
    // Marks, then the key with no space between.
    let marks: String = text.chars().take_while(|c| "^@#%".contains(*c)).collect();
    if !marks.is_empty() {
        if let Some(key) = key_of(&text[marks.len()..]) {
            let found = marks
                .chars()
                .map(|m| match m {
                    '^' => "command",
                    '@' => "shift",
                    '#' => "option",
                    _ => "control",
                })
                .collect();
            return Some((key, sorted(found)));
        }
    }
    words(text).map(|(k, f)| (k, sorted(f)))
}

/// `command shift Z`: modifier words, then a space and the key.
fn words(text: &str) -> Option<(String, Vec<&'static str>)> {
    let parts: Vec<&str> = text.split(' ').collect();
    let (key, mods) = parts.split_last()?;
    let key = key_of(key)?;
    if mods.is_empty() {
        return None;
    }
    let mut found = Vec::new();
    for m in mods {
        found.push(match m.to_ascii_lowercase().as_str() {
            "command" | "cmd" => "command",
            "control" | "ctrl" => "control",
            "option" | "opt" | "alt" => "option",
            "shift" => "shift",
            _ => return None,
        });
    }
    Some((key, found))
}

/// Remove `&` mnemonic markers: `&Copy` is `Copy` with mnemonic `C`, and
/// `&&` is a plain `&`; `\\(` is a plain `(` and `//` a plain `/` (MNU-36).
fn take_mnemonic(text: &str) -> (String, Option<char>) {
    let mut out = String::with_capacity(text.len());
    let mut mnemonic = None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if (c == '\\' && chars.peek() == Some(&'(')) || (c == '/' && chars.peek() == Some(&'/')) {
            out.push(chars.next().unwrap_or(c));
        } else if c == '&' {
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

/// Find the item a choice names: a path (`File|Recent|a.txt`), a top-level
/// label (`Copy`), ignoring case, or a line number (`3`). A name goes first
/// (MNU-51): in a menu of sizes, `9` is the item 9, not the ninth.
/// Separators and disabled items can't be chosen.
pub fn find_item<'a>(items: &'a [MenuItem], choice: &str) -> Option<&'a MenuItem> {
    let choice = choice.trim();
    let found = items
        .iter()
        .find(|i| !i.separator && i.path.eq_ignore_ascii_case(choice))
        .or_else(|| {
            items
                .iter()
                .find(|i| i.depth == 0 && !i.separator && i.label.eq_ignore_ascii_case(choice))
        })
        .or_else(|| {
            let n = choice.parse::<usize>().ok()?;
            items.iter().find(|i| i.line == n)
        });
    found.filter(|i| i.enabled && !i.separator)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mnu_51_an_items_name_goes_before_a_line_number() {
        let sizes = parse_menu("8\n9\n(10\n12\n24");
        let line = |choice| find_item(&sizes, choice).map(|i| i.line);
        assert_eq!(line("9"), Some(2));
        assert_eq!(line("24"), Some(5));
        // No item is called 4: the fourth. 10 is disabled, not the tenth.
        assert_eq!(line("4"), Some(4));
        assert_eq!(line("10"), None);
    }

    #[test]
    fn mnu_42_named_keys() {
        // A named key alone has no modifiers; with marks or words, those.
        let items = parse_menu(
            "Help/F1\nBack/^Left\nNext Page/pgdown\nClose/command shift escape\nGo/F\nZoom/F16",
        );
        let keys: Vec<(Option<&str>, Vec<&str>)> = items
            .iter()
            .map(|i| (i.shortcut.as_deref(), i.modifiers.clone()))
            .collect();
        assert_eq!(
            keys,
            vec![
                (Some("F1"), vec![]),
                (Some("Left"), vec!["command"]),
                (Some("PgDown"), vec![]),
                (Some("Escape"), vec!["command", "shift"]),
                (Some("F"), vec!["command"]),
                (None, vec![]),
            ]
        );
        assert_eq!(items[5].label, "Zoom/F16");
        // Written back as OXT writes them.
        assert_eq!(LineParts::read("Help/f1").write(), "Help/F1");
        assert_eq!(LineParts::read("Back/command Left").write(), "Back/^Left");
    }

    #[test]
    fn mnu_41_modifiers_come_before_the_key() {
        let items =
            parse_menu("Redo/^@Z\nFind/command shift F\nNext/%#N\nUndo/Z\nRead/Write\nA/^ Z");
        let keys: Vec<(Option<&str>, Vec<&str>)> = items
            .iter()
            .map(|i| (i.shortcut.as_deref(), i.modifiers.clone()))
            .collect();
        assert_eq!(
            keys,
            vec![
                (Some("Z"), vec!["command", "shift"]),
                (Some("F"), vec!["command", "shift"]),
                (Some("N"), vec!["control", "option"]),
                (Some("Z"), vec!["command"]),
                (None, vec![]),
                (None, vec![]),
            ]
        );
        assert_eq!(items[0].label, "Redo");
        assert_eq!(items[4].label, "Read/Write");
        // Written back as marks; a plain shortcut stays plain.
        assert_eq!(LineParts::read("Find/command shift F").write(), "Find/^@F");
        assert_eq!(LineParts::read("Undo/Z").write(), "Undo/Z");
    }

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
        assert_eq!(items[0].shortcut.as_deref(), Some("C"));
        assert_eq!(items[0].mnemonic, Some('C'));
        assert!(!items[1].enabled);
        assert!(items[2].separator);
        assert_eq!(items[3].checked, Some(true));
        assert_eq!(items[4].checked, Some(false));
        assert_eq!(items[5].shortcut, None);
        assert_eq!(items[6].mnemonic, None);
    }

    #[test]
    fn radio_marks_and_marks_before_tabs_are_read() {
        // MNU-36: as OXT's guide gives them, and as MetaCard's Text and
        // Window menus write them.
        let items = parse_menu("Font\n!u\tnone\n\t-\n!rMessage Box\n\\(Default)\nA//B\nUp//Down/U");
        let seen: Vec<(&str, usize, Option<bool>, bool, bool)> = items
            .iter()
            .map(|i| (i.label.as_str(), i.depth, i.checked, i.radio, i.separator))
            .collect();
        assert_eq!(
            seen,
            vec![
                ("Font", 0, None, false, false),
                ("none", 1, Some(false), true, false),
                ("", 1, None, false, true),
                ("Message Box", 0, Some(true), true, false),
                ("(Default)", 0, None, false, false),
                ("A/B", 0, None, false, false),
                ("Up/Down", 0, None, false, false),
            ]
        );
        assert!(items[4].enabled);
        assert_eq!(items[6].shortcut.as_deref(), Some("U"));
        assert_eq!(items[1].path, "Font|none");
    }

    #[test]
    fn marks_are_written_before_the_tabs_unless_read_after_them() {
        let mut p = LineParts::read("\tSub");
        p.checked = Some(true);
        assert_eq!(p.write(), "!c\tSub");
        let mut p = LineParts::read("!u\tnone");
        p.checked = Some(true);
        assert_eq!(p.write(), "!r\tnone");
    }

    #[test]
    fn a_line_round_trips_through_its_parts() {
        for raw in [
            "\t(!cSave &As/S",
            "(!r\tRadio",
            "\\(x) A//B",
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
