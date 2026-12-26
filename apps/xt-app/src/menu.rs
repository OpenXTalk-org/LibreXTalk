//! Menus as plain data (STA-6), as the page describes them. The toolkit
//! turns them into real ones.

use xt_core::Value;

use crate::json::{field, list};

#[derive(Debug, PartialEq)]
pub struct Menu {
    pub title: String,
    pub enabled: bool,
    /// An Edit menu for the objects being edited (MNU-34): the system's own
    /// Copy, Paste, and so on are for text.
    pub objects: bool,
    pub items: Vec<Item>,
    /// Which item (from 0) a popped up menu opens over: the one an option
    /// menu is set to (MNU-45).
    pub over: Option<usize>,
}

#[derive(Debug, PartialEq)]
pub struct Item {
    /// The menu button's reference and the item's line, as `chosen` reads.
    pub id: String,
    pub label: String,
    pub enabled: bool,
    /// None: the item has no check mark.
    pub checked: Option<bool>,
    pub separator: bool,
    /// The letter typed with Command or Control.
    pub shortcut: String,
    /// The keys held with it (MNU-41): `command`, `control`, `option`,
    /// `shift`; Command alone when the page doesn't say.
    pub modifiers: Vec<String>,
    /// The items of its submenu.
    pub items: Vec<Item>,
}

/// Read the page's menus: `{ref, title, enabled, items}`.
pub fn read(menus: &[&Value]) -> Vec<Menu> {
    menus
        .iter()
        .map(|menu| Menu {
            title: field(menu, "title").to_string(),
            enabled: field(menu, "enabled") == "true",
            objects: field(menu, "objects") == "true",
            items: tree(
                field(menu, "ref"),
                &list(menu.as_array().and_then(|a| a.get("items"))),
            ),
            // The page counts from 1.
            over: field(menu, "over")
                .parse::<usize>()
                .ok()
                .and_then(|n| n.checked_sub(1)),
        })
        .collect()
}

/// The page sends a flat list where each item has a depth, as the engine's
/// view does (MNU-1): the deeper items right after one are its submenu.
fn tree(menu: &str, flat: &[&Value]) -> Vec<Item> {
    let depth = |v: &Value| field(v, "depth").parse::<usize>().unwrap_or(0);
    let mut items = Vec::new();
    let mut i = 0;
    while i < flat.len() {
        let v = flat[i];
        let rest = &flat[i + 1..];
        let inside = rest.iter().take_while(|n| depth(n) > depth(v)).count();
        items.push(Item {
            // A reference has no line breaks, so one divides the two.
            id: format!("{menu}\n{}", field(v, "line")),
            label: field(v, "label").to_string(),
            enabled: field(v, "enabled") == "true",
            checked: field(v, "checked").parse().ok(),
            separator: field(v, "separator") == "true",
            shortcut: field(v, "shortcut").to_string(),
            modifiers: {
                let held = list(v.as_array().and_then(|a| a.get("modifiers")));
                let held: Vec<String> = held.iter().map(|m| m.text().to_string()).collect();
                // A character with none is Command's; a named key alone,
                // as `F5`, has none (MNU-42).
                let named = field(v, "shortcut").chars().count() > 1;
                if held.is_empty() && !named {
                    vec!["command".to_string()]
                } else {
                    held
                }
            },
            items: tree(menu, &rest[..inside]),
        });
        i += 1 + inside;
    }
    items
}

/// An item's menu button and line.
#[cfg(any(test, not(target_os = "windows")))]
pub fn chosen(id: &str) -> Option<(&str, &str)> {
    id.split_once('\n')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_items_become_submenus() {
        let json = r#"[{"ref":"button id 4","title":"File","enabled":true,"items":[
            {"label":"Open","depth":0,"enabled":true,"checked":null,"shortcut":"O","modifiers":["command","shift"],"line":1},
            {"label":"Recent","depth":0,"enabled":true,"line":2},
            {"label":"One","depth":1,"enabled":true,"checked":true,"line":3},
            {"label":"Two","depth":1,"enabled":false,"checked":false,"line":4},
            {"label":"","depth":0,"separator":true,"line":5},
            {"label":"Help","depth":0,"enabled":true,"shortcut":"F1","modifiers":[],"line":6}
        ]}]"#;
        let value = xt_core::json::from_json(json).unwrap();
        let menus = read(&list(Some(&value)));
        assert_eq!((menus[0].title.as_str(), menus[0].enabled), ("File", true));
        assert!(!menus[0].objects);
        let items = &menus[0].items;
        let labels: Vec<&str> = items.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(labels, ["Open", "Recent", "", "Help"]);
        // MNU-42: a named key alone keeps no modifiers.
        assert!(items[3].modifiers.is_empty());
        assert_eq!((items[0].checked, items[0].shortcut.as_str()), (None, "O"));
        assert_eq!(items[0].modifiers, ["command", "shift"]);
        assert_eq!(items[1].modifiers, ["command"]);
        assert_eq!(items[1].items.len(), 2);
        assert_eq!(items[1].items[0].checked, Some(true));
        assert_eq!(chosen(&items[1].items[0].id), Some(("button id 4", "3")));
        assert!(!items[1].items[1].enabled);
        assert!(items[2].separator);
    }
}
