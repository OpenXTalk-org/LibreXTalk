//! The system's menu bar (STA-6): `muda`. On macOS it is the bar at the top
//! of the screen; on Linux, one at the top of the window.

use muda::accelerator::Accelerator;
use muda::{CheckMenuItem, IsMenuItem, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tao::window::Window;

use crate::menu::{Item, Menu};

/// The id of the app menu's Quit, which asks the page first (IDE-4). A
/// stack's items have a newline in theirs, so they never clash.
pub const QUIT: &str = "xt-app-quit";

/// Call `chosen` with an item's id whenever the person chooses one.
pub fn on_choice(chosen: impl Fn(String) + Send + Sync + 'static) {
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| chosen(e.id().0.clone())));
}

/// muda reads `&` as "the next letter is the mnemonic"; here it is just text.
fn plain(label: &str) -> String {
    label.replace('&', "&&")
}

/// In a stack's Edit menu, the items the system does itself on a Mac
/// (MNU-24): AppKit's own Cut, Copy, Paste, Delete (as Clear), and Select
/// All, which act on whatever has the keyboard focus, a field in any
/// window included, with the standard keys. Undo and Redo stay the stack's.
#[cfg(target_os = "macos")]
fn system_edit_item(label: &str) -> Option<PredefinedMenuItem> {
    match label {
        "Cut" => Some(PredefinedMenuItem::cut(None)),
        "Copy" => Some(PredefinedMenuItem::copy(None)),
        "Paste" => Some(PredefinedMenuItem::paste(None)),
        "Clear" | "Delete" => Some(PredefinedMenuItem::delete(Some(label))),
        "Select All" => Some(PredefinedMenuItem::select_all(None)),
        _ => None,
    }
}

#[cfg(not(target_os = "macos"))]
fn system_edit_item(_: &str) -> Option<PredefinedMenuItem> {
    None
}

/// MNU-41: the system's form of a shortcut, as `CmdOrCtrl+Shift+Z`. Off a
/// Mac, Control is the Command key, as in OXT.
fn accelerator(key: &str, modifiers: &[String]) -> String {
    let has = |m: &str| modifiers.iter().any(|x| x == m);
    let mut parts = Vec::new();
    if has("command") || (has("control") && !cfg!(target_os = "macos")) {
        parts.push("CmdOrCtrl");
    }
    if has("control") && cfg!(target_os = "macos") {
        parts.push("Control");
    }
    if has("option") {
        parts.push("Alt");
    }
    if has("shift") {
        parts.push("Shift");
    }
    parts.push(system_key(key));
    parts.join("+")
}

/// MNU-42: OXT's named keys by the names the system's menus take; a
/// character as it is.
fn system_key(key: &str) -> &str {
    match key.to_ascii_lowercase().as_str() {
        "left" => "ArrowLeft",
        "up" => "ArrowUp",
        "right" => "ArrowRight",
        "down" => "ArrowDown",
        "pgup" => "PageUp",
        "pgdown" => "PageDown",
        "return" => "Enter",
        "enter" => "NumpadEnter",
        _ => key,
    }
}

fn fill(submenu: &Submenu, items: &[Item], edit: bool) -> muda::Result<()> {
    for item in items {
        let label = plain(&item.label);
        let id = item.id.as_str();
        // Command on macOS, Control elsewhere (MNU-13), with the keys held
        // with it (MNU-41). A key the system can't show is left out.
        let keys: Option<Accelerator> = match item.shortcut.as_str() {
            "" => None,
            key => accelerator(key, &item.modifiers).parse().ok(),
        };
        let system = edit.then(|| system_edit_item(&item.label)).flatten();
        let made: Box<dyn IsMenuItem> = if item.separator {
            Box::new(PredefinedMenuItem::separator())
        } else if let Some(system) = system {
            Box::new(system)
        } else if !item.items.is_empty() {
            let inner = Submenu::new(label, item.enabled);
            fill(&inner, &item.items, false)?;
            Box::new(inner)
        } else if let Some(on) = item.checked {
            Box::new(CheckMenuItem::with_id(id, label, item.enabled, on, keys))
        } else {
            Box::new(MenuItem::with_id(id, label, item.enabled, keys))
        };
        submenu.append(made.as_ref())?;
    }
    Ok(())
}

/// The Mac's own application menu, which the system names after the app.
#[cfg(target_os = "macos")]
fn app_menu() -> muda::Result<Submenu> {
    let menu = Submenu::new("App", true);
    menu.append_items(&[
        &PredefinedMenuItem::about(None, None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::hide(None),
        &PredefinedMenuItem::hide_others(None),
        &PredefinedMenuItem::show_all(None),
        &PredefinedMenuItem::separator(),
        // Not the system's own Quit, which ends the program at once: this
        // one asks the page, so the IDE can warn of unsaved stacks (IDE-4).
        &MenuItem::with_id(
            QUIT,
            format!("Quit {}", app_name()),
            true,
            "CmdOrCtrl+Q".parse().ok(),
        ),
    ])?;
    Ok(menu)
}

/// The program's name, as its file is named (the app bundle's executable).
#[cfg(target_os = "macos")]
fn app_name() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "libreXTalk".into())
}

/// On a Mac, Command-C and the rest work in a field only through a menu that
/// has them, so a stack without an Edit menu gets the standard one.
#[cfg(target_os = "macos")]
fn edit_menu() -> muda::Result<Submenu> {
    let menu = Submenu::new("Edit", true);
    menu.append_items(&[
        &PredefinedMenuItem::undo(None),
        &PredefinedMenuItem::redo(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::cut(None),
        &PredefinedMenuItem::copy(None),
        &PredefinedMenuItem::paste(None),
        &PredefinedMenuItem::delete(Some("Clear")),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::select_all(None),
    ])?;
    Ok(menu)
}

fn build(menus: &[Menu]) -> muda::Result<muda::Menu> {
    let bar = muda::Menu::new();
    for menu in menus {
        let submenu = Submenu::new(plain(&menu.title), menu.enabled);
        fill(
            &submenu,
            &menu.items,
            plain(&menu.title).eq_ignore_ascii_case("Edit") && !menu.objects,
        )?;
        bar.append(&submenu)?;
    }
    #[cfg(target_os = "macos")]
    {
        let is = |menu: &Menu, name| menu.title.eq_ignore_ascii_case(name);
        if !menus.iter().any(|m| is(m, "Edit")) {
            // After File, where people look for it.
            let place = usize::from(menus.first().is_some_and(|m| is(m, "File")));
            bar.insert(&edit_menu()?, place)?;
        }
        bar.prepend(&app_menu()?)?;
    }
    Ok(bar)
}

/// The menu bar showing now. It is kept because its menus go when it does.
#[derive(Default)]
pub struct MenuBar {
    shown: Option<muda::Menu>,
    /// The last menu popped up, kept for the same reason.
    #[cfg(target_os = "macos")]
    popped: Option<muda::Menu>,
}

impl MenuBar {
    #[cfg(target_os = "macos")]
    pub fn show(&mut self, menus: &[Menu], _: &Window) -> muda::Result<()> {
        let bar = build(menus)?;
        bar.init_for_nsapp();
        self.shown = Some(bar);
        Ok(())
    }

    /// Open a menu at a point of the screen, counted from the top left of
    /// the main one, and wait until it closes (MNU-32). The system keeps it
    /// on the screen, with scroll arrows when it is too long.
    ///
    /// muda opens a menu only through an `unsafe` call, so this makes one
    /// in a menu bar, takes it from there with AppKit's own safe calls, and
    /// puts the bar that was there back, before anything is drawn.
    #[cfg(target_os = "macos")]
    pub fn popup(&mut self, menu: &Menu, [x, y]: [f64; 2]) -> muda::Result<()> {
        use objc2::MainThreadMarker;
        use objc2_app_kit::{NSApplication, NSScreen};
        use objc2_foundation::NSPoint;

        // Always there: the event loop runs on the main thread.
        let Some(main_thread) = MainThreadMarker::new() else {
            return Ok(());
        };
        let submenu = Submenu::new(plain(&menu.title), true);
        fill(&submenu, &menu.items, false)?;
        let bar = muda::Menu::new();
        bar.append(&submenu)?;
        let app = NSApplication::sharedApplication(main_thread);
        let before = app.mainMenu();
        bar.init_for_nsapp();
        let item = app.mainMenu().and_then(|m| m.itemAtIndex(0));
        let opened = item.as_ref().and_then(|i| i.submenu());
        app.setMainMenu(before.as_deref());
        if let Some(item) = item {
            item.setSubmenu(None);
        }
        self.popped = Some(bar);
        // AppKit counts up from the bottom of the main screen.
        let screens = NSScreen::screens(main_thread);
        let height = screens.firstObject().map_or(0.0, |s| s.frame().size.height);
        if let Some(opened) = opened {
            let at = NSPoint::new(x, height - y);
            // An option menu opens with the item it is set to at the point
            // (MNU-45).
            let over = menu.over.and_then(|n| opened.itemAtIndex(n as isize));
            opened.popUpMenuPositioningItem_atLocation_inView(over.as_deref(), at, None);
        }
        Ok(())
    }

    #[cfg(not(target_os = "macos"))]
    pub fn show(&mut self, menus: &[Menu], window: &Window) -> muda::Result<()> {
        use tao::platform::unix::WindowExtUnix;
        if let Some(before) = self.shown.take() {
            before.remove_for_gtk_window(window.gtk_window())?;
        }
        if !menus.is_empty() {
            let bar = build(menus)?;
            bar.init_for_gtk_window(window.gtk_window(), window.default_vbox())?;
            self.shown = Some(bar);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{accelerator, system_edit_item, Accelerator};

    #[test]
    fn mnu_41_shortcuts_with_modifiers_are_the_systems() {
        let held = |m: &[&str]| m.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            accelerator("Z", &held(&["command", "shift"])),
            "CmdOrCtrl+Shift+Z"
        );
        assert_eq!(accelerator("M", &held(&["command"])), "CmdOrCtrl+M");
        for (key, mods) in [
            ("Z", vec!["command", "shift"]),
            ("N", vec!["control", "option"]),
        ] {
            let text = accelerator(key, &held(&mods));
            assert!(text.parse::<Accelerator>().is_ok(), "{text}");
        }
    }

    #[test]
    fn mnu_42_named_keys_are_the_systems() {
        // Every named key, alone and with Command, is one the system takes.
        let held = |m: &[&str]| m.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let named = [
            "F1",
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
            "Insert",
        ];
        for key in named {
            for mods in [&[][..], &["command"][..]] {
                let text = accelerator(key, &held(mods));
                assert!(text.parse::<Accelerator>().is_ok(), "{text}");
            }
        }
        assert_eq!(
            accelerator("PgDown", &held(&["command"])),
            "CmdOrCtrl+PageDown"
        );
    }

    #[test]
    fn the_system_does_the_standard_edit_items_on_a_mac() {
        // MNU-24: AppKit's own Cut, Copy, Paste, Clear, and Select All;
        // Undo and the rest stay the stack's. Elsewhere none are taken.
        let taken: Vec<bool> = [
            "Cut",
            "Copy",
            "Paste",
            "Clear",
            "Delete",
            "Select All",
            "Undo",
            "Deselect All",
        ]
        .iter()
        .map(|label| system_edit_item(label).is_some())
        .collect();
        let mac = cfg!(target_os = "macos");
        assert_eq!(taken, [mac, mac, mac, mac, mac, mac, false, false]);
    }
}
