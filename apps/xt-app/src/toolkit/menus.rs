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

fn fill(submenu: &Submenu, items: &[Item]) -> muda::Result<()> {
    for item in items {
        let label = plain(&item.label);
        let id = item.id.as_str();
        // Command on macOS, Control elsewhere (MNU-13). A key the system
        // can't show is left out.
        let keys: Option<Accelerator> = match item.shortcut.as_str() {
            "" => None,
            key => format!("CmdOrCtrl+{key}").parse().ok(),
        };
        let made: Box<dyn IsMenuItem> = if item.separator {
            Box::new(PredefinedMenuItem::separator())
        } else if !item.items.is_empty() {
            let inner = Submenu::new(label, item.enabled);
            fill(&inner, &item.items)?;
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
        &PredefinedMenuItem::select_all(None),
    ])?;
    Ok(menu)
}

fn build(menus: &[Menu]) -> muda::Result<muda::Menu> {
    let bar = muda::Menu::new();
    for menu in menus {
        let submenu = Submenu::new(plain(&menu.title), menu.enabled);
        fill(&submenu, &menu.items)?;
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
}

impl MenuBar {
    #[cfg(target_os = "macos")]
    pub fn show(&mut self, menus: &[Menu], _: &Window) -> muda::Result<()> {
        let bar = build(menus)?;
        bar.init_for_nsapp();
        self.shown = Some(bar);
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
