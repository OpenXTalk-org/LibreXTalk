//! The GUI toolkit, behind a small interface (TLK-1).
//!
//! Everything that names a window, menu, dialog, or web-view crate (`tao`,
//! `wry`, `muda`, `rfd`, and GTK under them) is in this folder. The rest of
//! the program uses only what this file declares. To change toolkits, write
//! another `run` and another `Toolkit`, and change the `mod` lines below.

use std::path::PathBuf;
use std::sync::Arc;

use crate::menu::Menu;

mod dialogs;
#[cfg(not(target_os = "windows"))]
mod menus;
mod screens;
mod window;

pub use window::run;

/// Where the toolkit shows a stack's menubar (STA-6): at the top of the
/// `screen` (macOS), at the top of the `window` (Linux), or nowhere, so the
/// page draws it itself (Windows, where muda's menus need `unsafe`).
pub const MENUS: &str = if cfg!(target_os = "macos") {
    "screen"
} else if cfg!(target_os = "windows") {
    ""
} else {
    "window"
};

/// Runs JavaScript in the stack's page. It can be copied and called from any
/// thread, so slow work (reading a file) never holds up the window.
pub type Page = Arc<dyn Fn(String) + Send + Sync>;

/// What a file dialog is for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DialogKind {
    File,
    Files,
    Folder,
    Save,
}

/// A file dialog to show.
#[derive(Debug, PartialEq)]
pub struct Dialog {
    pub kind: DialogKind,
    pub prompt: String,
    /// Where it starts.
    pub folder: Option<PathBuf>,
    /// The suggested name, when saving.
    pub name: Option<String>,
    /// File extensions, without dots; none means any file.
    pub types: Vec<String>,
}

/// One of the computer's screens: left, top, right, and bottom.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    pub rect: [f64; 4],
    /// Without what the system keeps for itself (a menu bar, a dock), if it
    /// tells.
    pub working: Option<[f64; 4]>,
    /// Device pixels to a script's pixel, for `the screenPixelScales`
    /// (WIN-31): 2 on most Retina and HiDPI screens.
    pub scale: f64,
}

/// Where the window's content is, and the screens, the main one first, in the
/// units scripts use (STA-9).
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub x: f64,
    pub y: f64,
    /// How far the title bar and edges reach past the content: left, top,
    /// right, and bottom (WIN-16).
    pub frame: [f64; 4],
    pub screens: Vec<Screen>,
}

/// Called with the paths chosen, or `None` when cancelled.
pub type Chosen = Box<dyn FnOnce(Option<Vec<PathBuf>>) + Send>;

/// What the program can ask of the toolkit.
pub trait Toolkit {
    /// Give the window this title and size its content.
    fn fit(&mut self, title: &str, width: f64, height: f64);
    /// Move the window so its content starts here on the screen.
    fn place(&mut self, x: f64, y: f64);
    /// Where the window is, if the system tells.
    fn placed(&self) -> Option<Placed>;
    /// Show these menus instead of the ones before.
    fn show_menus(&mut self, menus: &[Menu]);
    /// Show a dialog. This returns at once; `chosen` is called later.
    fn show_dialog(&mut self, dialog: Dialog, chosen: Chosen);
}

/// What the toolkit tells the program.
pub trait Events {
    /// The page sent a message.
    fn message(&mut self, body: &str, toolkit: &mut dyn Toolkit, page: &Page);
    /// The window is in another place.
    fn moved(&mut self, placed: Placed, page: &Page);
    /// A menu item was chosen: its `Item::id`. (On Windows the page has the
    /// menus, see `MENUS`.)
    #[cfg(not(target_os = "windows"))]
    fn menu_chosen(&mut self, id: &str, page: &Page);
}
