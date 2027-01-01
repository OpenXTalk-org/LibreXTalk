//! The GUI toolkit, behind a small interface (TLK-1).
//!
//! Everything that names a window, menu, dialog, or web-view crate (`tao`,
//! `wry`, `muda`, `rfd`, and GTK under them) is in this folder. The rest of
//! the program uses only what this file declares. To change toolkits, write
//! another `run` and another `Toolkit`, and change the `mod` lines below.

use std::path::PathBuf;
use std::sync::Arc;

use crate::menu::Menu;

#[cfg(target_os = "macos")]
mod alerts;
#[cfg(target_os = "macos")]
mod children;
mod dialogs;
#[cfg(target_os = "macos")]
mod drag;
#[cfg(target_os = "macos")]
mod memory;
#[cfg(not(target_os = "windows"))]
mod menus;
#[cfg(target_os = "macos")]
mod panel;
#[cfg(target_os = "macos")]
mod pasteboard;
mod screens;
mod window;

pub use dialogs::fatal;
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

/// Whether the toolkit shows `answer` and `ask` as the system's own alerts
/// (STA-20): on macOS. Elsewhere the page draws them, in the front stack's
/// window (STA-17).
pub const ALERTS: bool = cfg!(target_os = "macos");

/// Whether the toolkit opens a stack's context menus and popups as the
/// system's own (MNU-32): on macOS. Elsewhere the page draws them.
pub const POPUPS: bool = cfg!(target_os = "macos");

/// Whether the toolkit reads and writes the system's clipboard (CPY-5): on
/// macOS. Elsewhere the web view does, as a browser.
pub const CLIPBOARD: bool = cfg!(target_os = "macos");

/// Whether the toolkit shows what is dragged in a window of its own
/// (DRG-10): on macOS. Elsewhere the stacks' windows show it.
pub const DRAG_IMAGES: bool = cfg!(target_os = "macos");

/// What to do with the window that follows the pointer in a drag.
#[derive(Debug, PartialEq)]
pub enum DragImage {
    /// Show this picture, of this width and height, beside the pointer.
    Show {
        png: Vec<u8>,
        size: [f64; 2],
    },
    /// The pointer moved; the cursor to show, by its CSS name.
    Follow {
        cursor: String,
    },
    End,
}

/// Kinds of data on the clipboard: each one's name and its bytes.
pub type Kinds = Vec<(String, Vec<u8>)>;

/// Whether the app makes the stacks' system windows itself and sets their
/// kind, place, and size (STA-17): on macOS. Elsewhere `wry` makes them and
/// the page moves them.
pub const WINDOWS: bool = cfg!(target_os = "macos");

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
    /// `answer program` (DLG-10): an `.app` bundle on macOS, a program file
    /// elsewhere.
    Program,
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

/// An `answer` or `ask` to show as the system's alert (STA-20).
#[derive(Debug, PartialEq)]
pub struct Alert {
    pub prompt: String,
    /// The first is the default, as the page's dialog has it (DLG-1).
    pub buttons: Vec<String>,
    /// For `ask`: the text the field starts with.
    pub field: Option<String>,
    /// `error`, `warning`, `information`, `question`, or nothing (DLG-5):
    /// the system shows its own picture for it.
    pub kind: String,
}

/// What the person did in an alert: the button pressed, counted from 0, and
/// for `ask`, the text in the field.
#[derive(Debug, PartialEq)]
pub struct Answered {
    pub button: usize,
    pub text: Option<String>,
}

/// What kind of system window a stack's is (STA-17, BDR-1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WindowKind {
    Normal,
    Palette,
    Modal,
    Backdrop,
    /// A stack shown as a menu (MNU-28): no title bar, above the others.
    Menu,
    /// A stack over the whole screen, the menu bar and Dock too (WIN-53).
    Fullscreen,
}

/// What the page says about one of the stacks' system windows.
#[derive(Debug, PartialEq)]
pub struct StackWindow {
    /// The page's number for it.
    pub seq: u64,
    /// Where the page opened it: left, top, width, height.
    pub asked: [f64; 4],
    pub kind: WindowKind,
    /// For the backdrop: hidden while another program is in front (BDR-2).
    pub hides: bool,
    /// A systemWindow (WIN-54): above every program's windows, also while
    /// another program is in front.
    pub floats: bool,
    pub title: String,
    /// Where its content goes: left, top, width, height.
    pub content: [f64; 4],
    /// Whether the person may resize it (WIN-20).
    pub resizable: bool,
    /// How small and how large its content may be dragged: width and
    /// height, 0 for no limit (WIN-20).
    pub min: [f64; 2],
    pub max: [f64; 2],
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
    /// The same for a palette's window, whose title bar may be slimmer
    /// (STA-30).
    pub palette_frame: [f64; 4],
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
    /// Open a menu at a point of the content of one of the stacks' system
    /// windows, or of the engine's own (`None`), and wait for the person
    /// (MNU-32). A choice comes as one from the menu bar does.
    fn popup_menu(&mut self, menu: &Menu, window: Option<u64>, at: [f64; 2]);
    /// What is on the system's clipboard (CPY-5), by the system's names.
    fn read_clipboard(&self) -> Kinds;
    /// Put these on it, in place of what is there: by the engine's short
    /// names, or the system's own.
    fn write_clipboard(&mut self, kinds: Kinds);
    /// Show a dialog. This returns at once; `chosen` is called later.
    fn show_dialog(&mut self, dialog: Dialog, chosen: Chosen);
    /// Show an alert and wait for the person (STA-20), or `None` if this
    /// toolkit has none, so the page shows its own.
    fn show_alert(&mut self, alert: Alert) -> Option<Answered>;
    /// Ask the person a yes-or-no question in the system's own dialog, which
    /// no script can answer (SHL-2). This returns at once; `done` is called
    /// later, with true for Yes.
    fn confirm(&mut self, title: &str, text: &str, done: Box<dyn FnOnce(bool) + Send>);
    /// Set one of the stacks' system windows as the page says (STA-17).
    /// Only where the app makes them (macOS); elsewhere the page does.
    fn stack_window(&mut self, window: StackWindow);
    /// Show, move, or hide what is dragged (DRG-10).
    fn drag_image(&mut self, what: DragImage);
    /// Close one of the stacks' system windows.
    fn close_stack_window(&mut self, seq: u64);
    /// Show or hide the engine's own window: a standalone whose stacks all
    /// have windows of their own hides it.
    /// Show or hide the engine's own window. With `close_hides`, its close
    /// box hides it instead of ending the program: the IDE's Console, shown
    /// again from its menus (IDE-3).
    fn show_engine_window(&mut self, visible: bool, close_hides: bool);
    /// The engine's own window, which shows the app's stack, covers the whole
    /// screen, or goes back to what it was (WIN-53).
    fn engine_fullscreen(&mut self, on: bool);
    /// Open the system's print dialog for what a window's page shows on
    /// paper (PRN-7): the stack window with this number, or the engine's
    /// own. The page can't on macOS, where `window.print()` does nothing in
    /// a web view.
    fn print(&mut self, window: Option<u64>) -> Result<(), String>;
    /// The page has the person's wish to quit in hand (IDE-4): it may ask
    /// them first, and ends the program itself if they agree.
    fn quit_held(&mut self);
    /// End the program: the standalone's last stack has closed.
    fn quit(&mut self);
}

/// What the toolkit tells the program.
pub trait Events {
    /// The page sent a message.
    fn message(&mut self, body: &str, toolkit: &mut dyn Toolkit, page: &Page);
    /// The window is in another place.
    fn moved(&mut self, placed: Placed, page: &Page);
    /// The person moved or resized one of the stacks' windows: its content
    /// is now at "left,top,width,height".
    #[cfg(target_os = "macos")]
    fn stack_window_moved(&mut self, seq: u64, content: &str, page: &Page);
    /// One of the stacks' windows came to the front.
    #[cfg(target_os = "macos")]
    fn stack_window_focused(&mut self, seq: u64, page: &Page);
    /// The person pressed a stack window's close box.
    #[cfg(target_os = "macos")]
    fn stack_window_close_asked(&mut self, seq: u64, page: &Page);
    /// A menu item was chosen: its `Item::id`. (On Windows the page has the
    /// menus, see `MENUS`.)
    #[cfg(not(target_os = "windows"))]
    fn menu_chosen(&mut self, id: &str, page: &Page);
    /// The person asked to quit (Quit, or the engine window's close box):
    /// the page decides, and says so at once, or the program ends (IDE-4).
    fn quit_asked(&mut self, page: &Page);
}
