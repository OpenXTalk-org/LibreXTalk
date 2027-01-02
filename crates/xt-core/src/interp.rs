//! The virtual machine.
//!
//! The VM talks to the outside world only through the `Host` trait, so the
//! same engine can sit behind a terminal, a test harness, or a GUI toolkit.
//!
//! Execution is a loop over a stack of frames. Each frame is a running
//! handler: its code, a program counter, its variables, and a value stack.
//! `run` returns `Status::Sleeping` when the script waits, and the host
//! calls `run` again when the time is up.

mod apart;
mod edit;
mod fonts;
mod kept;
mod paint;
mod picture;
mod print;
mod sockets;
pub(crate) use sockets::address_word;

mod debugger;
mod internet;
pub use debugger::{DebugPlace, DebugScope, DebugStep, DebugVariable};

use crate::foreign::{ForeignCall, ForeignFn};
use crate::pictures::PictureKind;
pub(crate) use kept::stands_alone;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use crate::ast::PartDefAst;
use crate::ast::{
    function_key, handler_key, BinOp, ChunkKind, ClipKind, DialogForm, EachWhat, Expr, FilterWhat,
    FindMode, ItemProp, ObjKind, Ordinal, Placement, PropHandler, SortType, Stmt, StmtKind,
    TypeCheck, ValueKind, WaitUnit,
};
pub use crate::ast::{CountUnit, LaunchKind, OpenMode};
use crate::builtins;
use crate::chunk::{self, Selector};
use crate::compile::{
    compile_handler, AmountKind, Handler, MenuOp, ObjShape, Op, SelShape, StreamOp, TargetKind,
};
use crate::error::XtError;
use crate::history::History;
use crate::json;
use crate::menus;
use crate::objects::{kind_name, kind_of_word, ObjId, PartDef, PartNode, World};
use crate::parser::{
    chunk_kind_of, default_plural, ordinal_of, parse_script_hc, parse_script_with,
};
use crate::shell;
use crate::theme::Look;
use crate::topics;
use crate::value::{Array, Bytes, Kind, Mark, Value};
use crate::web::{is_web_scheme, WebNews, WebReply, WebRequest};
pub use edit::EditEvent;
pub use paint::PreviewFrame;

/// The most handlers that may be running at once. This stops a handler that
/// calls itself forever. The VM keeps its own stack, so it is a script error,
/// not a crash.
const MAX_DEPTH: usize = 1000;

/// HND-33: `the recursionLimit` is in bytes of OpenXTalk's stack, 400,000 at
/// first, which libreXTalk counts as its own usual limit: 400 a handler. It
/// can't go under what the library's own handlers need, nor over this.
const DEPTHS: std::ops::RangeInclusive<usize> = 50..=10_000;
const DEPTH_BYTES: usize = 400;

/// SND-11: how long a script that asks for `the sound` while one plays
/// gives the host, so a sound can start and its end be heard.
const SOUND_POLL: Duration = Duration::from_millis(10);

/// A warning for `Host::warn` (WRN-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    /// What looks wrong, in words.
    pub message: String,
    /// The handler that was running (empty for loose statements), or the
    /// handler the warning is about, when it comes from reading a script.
    pub handler: String,
    /// The line within that handler's own script, counted from 1, when
    /// known. (Inside the engine lines count from 0; hosts get the number a
    /// person would read.)
    pub line: Option<usize>,
}

/// One line of `the detailed files` (FLD-3), as remembered from LiveCode's
/// documentation (check against OXT's): eleven items, comma-separated,
/// unknown ones empty.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileInfo {
    /// The name, written URL-encoded (`urlEncode`), so a comma in it can't
    /// split the line.
    pub name: String,
    /// Bytes; none for a folder.
    pub size: Option<u64>,
    /// The resource fork's bytes, where there is one (classic Mac OS).
    pub resource_size: Option<u64>,
    /// Seconds since 1970 (as `the seconds`).
    pub created: Option<u64>,
    pub modified: Option<u64>,
    pub accessed: Option<u64>,
    pub backed_up: Option<u64>,
    pub owner: Option<u32>,
    pub group: Option<u32>,
    /// Unix permission bits, written as three octal digits (`644`).
    pub permissions: Option<u32>,
    /// The classic Mac creator and type, eight characters.
    pub creator_type: Option<String>,
}

impl FileInfo {
    /// The line: name, size, resource fork size, created, modified,
    /// accessed, backed up, owner, group, permissions, creator and type.
    pub fn line(&self) -> String {
        fn n<T: ToString>(v: &Option<T>) -> String {
            v.as_ref().map(|v| v.to_string()).unwrap_or_default()
        }
        [
            url_encode(self.name.as_bytes()),
            n(&self.size),
            n(&self.resource_size),
            n(&self.created),
            n(&self.modified),
            n(&self.accessed),
            n(&self.backed_up),
            n(&self.owner),
            n(&self.group),
            self.permissions
                .map(|p| format!("{:03o}", p & 0o777))
                .unwrap_or_default(),
            self.creator_type.clone().unwrap_or_default(),
        ]
        .join(",")
    }
}

/// `urlEncode` (URL-6): letters, digits, and `-`, `.`, `_`, `*` stay; a
/// space becomes `+`; every other byte `%XX`, as an HTML form sends text.
/// (LiveCode's set of kept characters, as remembered; check.)
pub fn url_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for &b in bytes {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'*' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// `urlDecode` (URL-6): `+` is a space and `%XX` a byte; a `%` without
/// two hex digits stays as it is.
/// OXT-20: what in an exported stack OpenXTalk's format has no place for,
/// as warnings: parts that are neither a player nor a widget, and clips.
fn not_in_oxt(node: &PartNode) -> Vec<String> {
    let mut notes = Vec::new();
    let name = |n: &PartNode| {
        n.props
            .iter()
            .find(|(k, _)| k == "name")
            .map(|(_, v)| v.text().to_string())
            .unwrap_or_default()
    };
    let widget = node.props.iter().any(|(k, _)| k == "widgetkind");
    let player = node
        .part
        .as_deref()
        .is_some_and(|p| p.eq_ignore_ascii_case("player"));
    match node.kind.as_str() {
        "part" if !widget && !player => notes.push(format!(
            "OpenXTalk has no kind for the {} \"{}\", so it isn't in the saved file",
            node.part.as_deref().unwrap_or("part"),
            name(node)
        )),
        "audioclip" | "videoclip" => notes.push(format!(
            "The {} \"{}\" isn't in the saved file: clips aren't saved in OpenXTalk's format yet",
            node.kind,
            name(node)
        )),
        _ => {}
    }
    for child in &node.children {
        notes.extend(not_in_oxt(child));
    }
    notes
}

/// OXT-33: the custom property naming the part a control saved in
/// OpenXTalk's format was.
const OUR_PART: &str = "xtpartkind";

/// OXT-33: a kind only libreXTalk has, by its identifier, so OpenXTalk has
/// no widget for it.
fn is_our_kind(kind: &str) -> bool {
    kind.to_lowercase().starts_with("org.librextalk.")
}

/// OXT-20: a file name that asks for OpenXTalk's stack format, by its
/// extension, ignoring case.
pub fn is_oxt_name(path: &str) -> bool {
    let lower = path.to_lowercase();
    [".livecode", ".oxtstack", ".rev"]
        .iter()
        .any(|e| lower.ends_with(e))
}

pub fn url_decode(text: &[u8]) -> Vec<u8> {
    let hex = |b: u8| (b as char).to_digit(16);
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        match text[i] {
            b'+' => out.push(b' '),
            // Two more bytes are there to read.
            b'%' if i + 2 < text.len() => match (hex(text[i + 1]), hex(text[i + 2])) {
                (Some(h), Some(l)) => {
                    out.push((h * 16 + l) as u8);
                    i += 3;
                    continue;
                }
                _ => out.push(b'%'),
            },
            b => out.push(b),
        }
        i += 1;
    }
    out
}

/// A sound for the host to play (SND-2): a sound file's bytes (WAV, AIFF,
/// MP3, ...; `music::sound_type` tells which), from an audioClip, a
/// videoClip, a file, or the engine's note synthesizer.
#[derive(Debug, Clone, PartialEq)]
pub struct Sound {
    /// What `the sound` reports while it plays.
    pub name: String,
    pub data: Vec<u8>,
    pub looping: bool,
    /// From a videoClip; hosts play its sound for now.
    pub video: bool,
}

/// What the engine needs from whatever is hosting it.
pub trait Host {
    /// A script wrote to the message box, for example `put "Hi"`.
    fn message(&mut self, text: &str);

    /// Called by `Interpreter::run_to_end` when the script waits. A terminal
    /// host really sleeps. A GUI host would schedule a timer and call
    /// `Interpreter::run` again instead of blocking.
    fn sleep(&mut self, duration: Duration) {
        std::thread::sleep(duration);
    }

    /// The `answer` or `ask` that follows at once has a picture (DLG-5):
    /// `error`, `warning`, `information`, or `question`, and its address
    /// (`data:`) if the pictures the engine was given have it. A host
    /// without pictures needn't say anything.
    fn dialog_icon(&mut self, _word: &str, _src: Option<&str>) {}

    /// Show a dialog with buttons and return the index of the chosen one.
    /// The default picks the first button, which suits a headless host.
    fn answer(&mut self, _prompt: &str, _buttons: &[String]) -> Pending<usize> {
        Pending::Ready(0)
    }

    /// Show a list to choose lines from (PCK-1) and return the button
    /// pressed (counting from 0) and the chosen line numbers (from 1). The
    /// default, for a headless host, presses the last button with nothing
    /// chosen.
    fn pick(&mut self, request: &PickRequest) -> Pending<(usize, Vec<usize>)> {
        Pending::Ready((request.buttons.len().saturating_sub(1), Vec::new()))
    }

    /// Ask for a line of text. `None` means the person cancelled.
    /// The default accepts the suggested text.
    fn ask(&mut self, _prompt: &str, default: &str) -> Pending<Option<String>> {
        Pending::Ready(Some(default.to_string()))
    }

    /// The time now, as the time since 1970 (HST-4). The engine asks the
    /// host instead of the operating system, because not every platform has
    /// a clock the engine can read: WebAssembly in a browser gets the time
    /// from the page. The default reads the system clock where there is one.
    fn now(&mut self) -> Duration {
        system_now()
    }

    /// Something in a script is probably a mistake but is not an error, so
    /// the script goes on (WRN-1), such as reading a chunk that does not
    /// exist, which reads as empty (CHK-15), or two handlers with the same
    /// name in one script (HND-20). The default does nothing, so
    /// scripts behave as in other xTalks; a development host can show these
    /// (`xt run --warnings`, the browser console). Warnings never touch
    /// `the result`.
    fn warn(&mut self, warning: &Warning) {
        let _ = warning;
    }

    /// Sound the alert sound `times` times (SND-1). The default does
    /// nothing: a host without sound stays quiet.
    /// Play a sound, stopping any that plays (SND-2). The default plays
    /// nothing, as a host with no speakers would; an error goes in `the
    /// result`.
    fn play(&mut self, sound: &Sound) -> Result<(), XtError> {
        let _ = sound;
        Ok(())
    }

    /// `play stop` (SND-2).
    fn stop_sound(&mut self) {}

    /// `the sound` (SND-2): the name of the sound playing, or `done`.
    fn sound(&mut self) -> String {
        "done".to_string()
    }

    fn beep(&mut self, times: u32) {
        let _ = times;
    }

    /// `flushEvents(kind)` (EVT-24): what the person has done up to now
    /// and no script has heard of yet is not to be told: `mouseDown`,
    /// `mouseUp`, `keyDown`, `keyUp`, `autoKey`, or `all`.
    fn flush_events(&mut self, kind: &str) {
        let _ = kind;
    }

    /// `popup button` (MNU-30): show this button's menu, `items` as the
    /// view describes a menu, at a point of the card, or at the mouse. What is
    /// chosen comes back through `choose_menu_item`, so the script doesn't
    /// wait. A host with no windows shows nothing.
    fn open_menu(&mut self, button: &str, items: &Value, card: &str, at: Option<(f64, f64)>) {
        let _ = (button, items, card, at);
    }

    /// `quit` (QIT-1): end the program, with this exit code, once the
    /// engine has stopped every script. The default has no program to end.
    fn quit(&mut self, code: i32) {
        let _ = code;
    }

    /// The local time zone's offset from UTC, in seconds east (DAT-6), for
    /// `the date`, `the time`, and `convert`. The default is 0 (UTC): the
    /// engine has no time zone of its own.
    fn utc_offset(&mut self) -> i64 {
        0
    }

    /// DAT-9: a moment (seconds since 1970, UTC) as the person's system
    /// writes it, in their own language and order, for `the system date`,
    /// `the long system time`, and `convert ... to system date`. `None`,
    /// the default, uses the English form, as OpenXTalk does on a US
    /// system.
    fn system_date(&mut self, _form: crate::datetime::SystemForm, _utc: i64) -> Option<String> {
        None
    }

    /// Information about the system, for the standard library's
    /// `hostInfo(key)` (LIB-4): for example `appearance` (`light` or
    /// `dark`) and `systemVersion`. `None` when the host doesn't know; the
    /// script then gets empty.
    fn host_info(&mut self, key: &str) -> Option<String> {
        let _ = key;
        None
    }

    /// The system's color for a theme role (THM-3), in light or dark:
    /// `window`, `text`, `controlFace`, `controlText`, `fieldSurface`,
    /// `fieldText`, `selection`, `border`, `bevelLight`, `bevelDark`,
    /// `shadow`, or `focusRing`. Any color form works. `None` (the default)
    /// uses the engine's built-in theme for that role.
    fn system_color(&mut self, role: &str, dark: bool) -> Option<String> {
        let _ = (role, dark);
        None
    }

    /// Can this host show stacks as windows and let the person close them?
    /// Only then does a script that opens a modal stack wait for it to
    /// close (WIN-11); under a terminal it would wait forever.
    fn shows_windows(&self) -> bool {
        false
    }

    /// What kind of program the engine is running in, for `the environment`
    /// (PLT-3): `command line` (the default: the headless engine, with no
    /// GUI backend guaranteed), `development` (the IDE), `standalone
    /// application`, `browser`, or `mobile`. It comes from the host, not
    /// the build, because one engine runs under several hosts.
    fn environment(&self) -> String {
        "command line".to_string()
    }

    /// `the sysError` (SYS-1): the operating system's error number from the
    /// host's last file request, 0 when it worked (errno on Unix,
    /// GetLastError on Windows). A host with no system, as a web page, has
    /// none to give: 0.
    fn sys_error(&self) -> i64 {
        0
    }

    /// The screens, for `the screenRect` and `the screenRects` (WIN-4): each
    /// `left,top,right,bottom` on a line, the main one first, or empty where
    /// there is no screen, as under `xt`. `working` leaves out what the
    /// system keeps for itself, such as a menu bar or a dock. In a web page
    /// the screen is the browser window (or the page's screen area).
    fn screen_rects(&self, working: bool) -> String {
        let _ = working;
        String::new()
    }

    /// How many device pixels each screen has to a script's pixel, for
    /// `the screenPixelScales` (WIN-31): one number a line, in the order of
    /// the screenRects (2 on most Retina and HiDPI screens). The default
    /// says 1 for each screen there is, so nothing where there is none.
    /// The main screen's bits per pixel, for `the screenDepth` (SCN-1): 0
    /// where there is no screen, as LiveCode gives on the command line.
    /// The default says 32, what desktop screens use today, when there is
    /// one.
    fn screen_depth(&self) -> u32 {
        if self.screen_rects(false).trim().is_empty() {
            0
        } else {
            32
        }
    }

    /// `the screenName` and `the screenVendor` (SCN-1): the display's name
    /// and who made the windowing system ("local Mac" and "Mac OS" on a
    /// Mac, the DISPLAY on X11), or empty.
    fn screen_name(&self) -> String {
        String::new()
    }
    fn screen_vendor(&self) -> String {
        String::new()
    }

    fn screen_pixel_scales(&self) -> String {
        self.screen_rects(false)
            .lines()
            .map(|_| "1")
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Show one of the dialog forms of `answer` and `ask`, such as a file
    /// chooser (DLG-1). `None` means the person cancelled. One method serves
    /// every form, so adding a form does not add a method to every host: a
    /// host matches the forms it can show and leaves the rest to this default.
    ///
    /// The default suits a headless host: it accepts the suggested value if
    /// there is one and otherwise cancels, because it cannot ask anyone.
    fn choose(&mut self, request: &DialogRequest) -> Pending<Option<String>> {
        if request.default.is_empty() {
            Pending::Ready(None)
        } else {
            Pending::Ready(Some(request.default.to_string()))
        }
    }

    /// Write a stack to a file (SFM-4). The host picks the file format, for
    /// example from the file name's extension, and does the writing; the
    /// engine only hands over the stack as a tree. The default cannot save.
    fn save_stack(&mut self, path: &str, _stack: &PartNode) -> Pending<Result<(), XtError>> {
        Pending::Ready(Err(XtError::new(format!(
            "This program can't save stacks to files (\"{path}\")"
        ))))
    }

    /// Text a script put on the clipboard (CPY-4), for a host that shares
    /// it with the system's clipboard. The engine keeps its own copy, so
    /// the default does nothing.
    fn copy_text(&mut self, _text: &str) {}

    /// Put these kinds of data on the system's clipboard, in place of what
    /// is there (CPY-5): by their short names (`text`, `html`, `png`, ...),
    /// `objects` for ones copied in the engine, or the system's own names.
    /// The default shares the text alone.
    fn write_clipboard(&mut self, kinds: &[(String, Vec<u8>)]) {
        if let Some((_, text)) = kinds.iter().find(|(name, _)| name == "text") {
            self.copy_text(&String::from_utf8_lossy(text));
        }
    }

    /// What is on the system's clipboard (CPY-5), as `clipboard::read`
    /// reads it: a line for each kind, by the system's name for it. A
    /// `marks` line says the host marks copied objects (CPY-6). None: the
    /// engine's own clipboard is the only one.
    fn read_clipboard(&mut self) -> Option<Pending<Result<Vec<u8>, XtError>>> {
        None
    }

    /// Objects copied in OpenXTalk or LiveCode (CPY-9), for a host that
    /// reads their stack files.
    fn read_objects(&mut self, _data: &[u8]) -> Result<Vec<PartNode>, XtError> {
        Err(XtError::new("This program can't read OpenXTalk's objects"))
    }

    /// The same, the other way (CPY-11): copied objects as OpenXTalk and
    /// LiveCode read them, where `write_clipboard` can give them to other
    /// programs. None where it can't. An object's own custom properties are
    /// together in an array without a name, apart from the engine's.
    fn write_objects(&mut self, _objects: &[PartNode]) -> Option<Vec<u8>> {
        None
    }

    /// Read the stack in a file (SFM-5). The default cannot open files.
    fn open_stack(&mut self, path: &str) -> Pending<Result<PartNode, XtError>> {
        Pending::Ready(Err(XtError::new(format!(
            "This program can't open stack files (\"{path}\")"
        ))))
    }

    /// May a script run this shell command? A script with shell access can
    /// do anything the person running it can, so the default is no. A host
    /// opts in by returning true.
    fn allow_shell(&mut self, _shell: &str, _script: &str) -> bool {
        false
    }

    /// Run a shell command for `shell()` where the engine can't start
    /// processes itself (SHL-1): in WebAssembly the page asks the native app
    /// to. The answer is the exit status, a line break, then what the command
    /// wrote. `None`, as here, means the engine runs it.
    fn run_shell(
        &mut self,
        _shell: &str,
        _command: &str,
    ) -> Option<Pending<Result<String, XtError>>> {
        None
    }

    /// Call code outside the engine (FGN-1), such as a database's. The
    /// engine has checked permission. The default has none.
    fn call_foreign(&mut self, call: &ForeignCall) -> Pending<Result<Value, XtError>> {
        Pending::Ready(Err(XtError::new(format!(
            "{}: this program has no {} library",
            call.name, call.library
        ))))
    }

    /// Read a url (URL-1): `file:` and `binfile:` files, or a web address.
    /// The engine has already checked the user level. The default can't.
    fn read_url(&mut self, url: &str) -> Pending<Result<Vec<u8>, XtError>> {
        Pending::Ready(Err(XtError::new(format!(
            "This program can't read files or web addresses (\"{url}\")"
        ))))
    }

    /// Does this file (or, with `folder`, folder) exist (URL-4)? The engine
    /// has checked permission. The default knows of none. A host may answer
    /// later (VFS-1), with `HostReply::Script` "true" or "false".
    fn path_exists(&mut self, path: &str, folder: bool) -> Pending<bool> {
        let _ = (path, folder);
        Pending::Ready(false)
    }

    /// A socket command (SCK-1). `call.owner` is the object running it,
    /// which gets `socketClosed`, `socketError`, and `socketTimeout` for a
    /// socket it opened; with `call.callback`, the command goes on in the
    /// background and the host later hands in an event (`poll_events`)
    /// sending that message to the owner. Open gives the socket's name,
    /// read the data, the list of open sockets their names one per line;
    /// the others nothing. The engine has checked permission (Network).
    /// The default has no sockets.
    /// The folder relative paths start from until a script sets `the
    /// defaultFolder` (FLD-1): the program's current folder. Empty means
    /// paths are used as written, as in a web page.
    fn current_folder(&mut self) -> String {
        String::new()
    }

    /// The names in a folder, one per line, sorted (FLD-2): its files, or
    /// with `folders` its folders, never `.` or `..`. With `detailed`, each
    /// line is `FileInfo::line` (FLD-3). The default can't list folders.
    fn list_folder(
        &mut self,
        path: &str,
        folders: bool,
        detailed: bool,
    ) -> Pending<Result<Vec<u8>, XtError>> {
        let _ = (path, folders, detailed);
        Pending::Ready(Err(XtError::new("Folders can't be listed here")))
    }

    /// Processes, `launch`, and standard input and output (STR-3 to
    /// STR-5). With a callback, a read goes on in the background and its
    /// data comes back later as a `HostEvent` (STR-6). The default has
    /// none of them.
    fn process(&mut self, call: ProcessCall) -> Result<StreamReply, XtError> {
        let what = match call.request {
            ProcessRequest::ReadStdin { .. } => "Standard input isn't",
            ProcessRequest::WriteStd { .. } => "Standard output isn't",
            ProcessRequest::Launch { .. } => "launch isn't",
            _ => "Processes aren't",
        };
        Err(XtError::new(format!("{what} available here")))
    }

    fn socket(&mut self, call: SocketCall) -> Pending<Result<Vec<u8>, XtError>> {
        let _ = call;
        Pending::Ready(Err(XtError::new("Sockets aren't available here")))
    }

    /// Events from the outside world that have happened since the last
    /// call, each a message for an object (SCK-2): data that arrived for a
    /// `read ... with message`, a new connection, a closed socket. The
    /// engine sends them when nothing else runs, like messages sent `in`
    /// some time. The default has none.
    fn poll_events(&mut self) -> Vec<HostEvent> {
        Vec::new()
    }

    /// Start a request in the background (URL-17). What becomes of it comes
    /// from `poll_web`, or is given to [`Interpreter::web_news`] by a host
    /// that is told of it itself, as a page is; both with this number.
    fn web_start(&mut self, _id: u64, _request: &WebRequest) -> Result<(), XtError> {
        Err(XtError::new(
            "this program can't load web addresses in the background",
        ))
    }

    /// Stop it: nobody wants what it gives any more.
    fn web_stop(&mut self, _id: u64) {}

    fn poll_web(&mut self) -> Vec<(u64, WebNews)> {
        Vec::new()
    }

    /// Will events still come (SCK-2): a read or accept waiting in the
    /// background? While so, a run stays idle instead of finishing, so
    /// `xt run server.xt` keeps serving.
    fn expects_events(&self) -> bool {
        false
    }

    /// How long to wait before asking again for an event the host expects.
    /// Shorter for what people hear: a note 20 ms late sounds late (MID-6).
    fn event_pause(&self) -> Duration {
        Duration::from_millis(20)
    }

    /// Should the engine send `idle` while nothing runs (IDL-1)? Only a
    /// host that keeps running after scripts end (the web page, the native
    /// app) says yes; for `xt run` an `on idle` handler would keep the run
    /// from ever finishing.
    fn sends_idle(&self) -> bool {
        false
    }

    /// The environment variables of the program, each with its value, for
    /// `$NAME` (ENV-1), and the words of the command line that started it,
    /// named `0` (the program), `1`, `2`, ... (ENV-3). Asked once. The
    /// default knows none.
    fn env_vars(&mut self) -> Vec<(String, String)> {
        Vec::new()
    }

    /// A script changed environment variables (ENV-2): all it has changed
    /// so far, for the programs this host starts. Those the engine starts
    /// get them already.
    fn set_env_vars(&mut self, changed: &shell::Environment) {
        let _ = changed;
    }

    /// Make a folder, and the folders above it that are missing (URL-5).
    /// The engine has checked permission. The default can't.
    /// A host may answer later (VFS-1), with `HostReply::Saved`.
    fn create_folder(&mut self, path: &str) -> Pending<Result<(), XtError>> {
        let _ = path;
        Pending::Ready(Err(XtError::new("This program can't make folders")))
    }

    /// Delete a file, or an empty folder (URL-9). The engine has checked
    /// permission. The default can't.
    /// A host may answer later (VFS-1), with `HostReply::Saved`.
    fn delete_path(&mut self, path: &str, folder: bool) -> Pending<Result<(), XtError>> {
        let _ = (path, folder);
        Pending::Ready(Err(XtError::new("This program can't delete files")))
    }

    /// Give a file or folder a new name or place (SYS-2). The engine has
    /// checked permission for both paths. A file already at `to` is written
    /// over, except on Windows, where the rename fails, as in OpenXTalk.
    /// The default can't. A host may answer later, with `HostReply::Saved`.
    fn rename_path(&mut self, from: &str, to: &str) -> Pending<Result<(), XtError>> {
        let _ = (from, to);
        Pending::Ready(Err(XtError::new("This program can't rename files")))
    }

    /// Something about the system a script asks for (SYS-3). The default
    /// knows nothing, so the script gets empty. A host may answer later,
    /// with `HostReply::Script`.
    fn system_fact(&mut self, what: &SystemFact) -> Pending<String> {
        let _ = what;
        Pending::Ready(String::new())
    }

    /// Run JavaScript and give back its value as text (JS-1): the value of
    /// its last expression, a promise awaited, an object as JSON. The
    /// engine has checked the user level. The default has no JavaScript.
    fn run_javascript(&mut self, code: &str) -> Pending<Result<String, XtError>> {
        let _ = code;
        Pending::Ready(Err(XtError::new("JavaScript isn't available here")))
    }

    /// How much room a button's or field's text needs, as `width,height`
    /// (MSR-1). Only what draws the text knows, so the host gets the control
    /// as it is in the view. `None`, the default, lets the engine estimate.
    fn measure(&mut self, control: &Value) -> Pending<Option<String>> {
        let _ = control;
        Pending::Ready(None)
    }

    /// Print these pages (PRN-4), after the person has seen the system's
    /// print dialog. `job` has the `paper`, as `width,height` in points; the
    /// `title`; whether each card has a line around it (`borders`); and
    /// `pages`, each with its `cards`: a request as for `snapshot`, and the
    /// `rect` on the paper it goes in. Gives what `the result` is: empty, or
    /// `Cancel`.
    /// With `pdf` true (PRN-6) there is no dialog: it gives the bytes of a
    /// PDF file instead, with what is in `about` (`Title`, `Author`, ...).
    fn print(&mut self, job: &Value) -> Pending<Result<Vec<u8>, XtError>> {
        let _ = job;
        Pending::Ready(Err(XtError::new(
            "This program doesn't draw stacks, so it can't print",
        )))
    }

    /// Draw an object as a PNG file (SNP-1). `request` has `parts`, as in the
    /// view, and for a whole card its `card` and `stack`; `region`, the part
    /// of the card to draw, as a rect; `size`, as `width,height`; and
    /// `effects`, whether the object's graphic effects show.
    fn snapshot(&mut self, request: &Value) -> Pending<Result<Vec<u8>, XtError>> {
        let _ = request;
        Pending::Ready(Err(XtError::new(
            "This program doesn't draw stacks, so it can't take a snapshot",
        )))
    }

    /// Run JavaScript inside a browser part's page (PRT-11), the part given
    /// by its reference. The default has no browser parts to run it in.
    fn run_javascript_in(&mut self, part: &str, code: &str) -> Pending<Result<String, XtError>> {
        let _ = (part, code);
        Pending::Ready(Err(XtError::new(
            "This program doesn't show browser parts, so it can't run JavaScript in one",
        )))
    }

    /// Write to a `file:` or `binfile:` url, adding to the end when
    /// `append` (URL-2). The default can't.
    fn write_url(&mut self, url: &str, data: &[u8], append: bool) -> Pending<Result<(), XtError>> {
        let _ = (data, append);
        Pending::Ready(Err(XtError::new(format!(
            "This program can't write files (\"{url}\")"
        ))))
    }

    /// The highest user level this host allows (ULV-2), from 1 to 6. A
    /// script may lower `the userLevel` and raise it again, never above
    /// this. The default allows all six; each power still needs the host's
    /// own permission too (a shell needs `allow_shell`).
    fn user_level_ceiling(&self) -> u8 {
        6
    }
}

/// What `Host::system_fact` can be asked (SYS-3 to SYS-9).
#[derive(Debug, Clone, PartialEq)]
pub enum SystemFact {
    /// A path in the system's folder for temporary files where there is no
    /// file yet, another each time.
    TempName,
    /// The bytes free on the disk this folder is on.
    DiskSpace {
        folder: String,
    },
    /// The names of the disks, one a line.
    Volumes,
    /// The model of the computer.
    Machine,
    HostName,
    ProcessId,
    /// The command that started the program.
    CommandName,
    /// What followed it, each but the last with a NUL after it: the one
    /// character an argument can't hold.
    CommandArguments,
    /// Where a program is (ENV-5), looked for in these folders, one a line,
    /// or with none in those of `ApplicationPaths`. Empty if in none.
    ApplicationPath {
        name: String,
        path: String,
        folders: String,
    },
    /// The program that runs the script, itself (ENV-5).
    OwnPath,
    /// The folders of programs (ENV-6), one a line: those of this `$PATH`,
    /// then the ones the system has for applications.
    ApplicationPaths {
        path: String,
    },
}

impl SystemFact {
    /// The name a request to a page has for it.
    pub fn name(&self) -> &'static str {
        match self {
            SystemFact::TempName => "tempName",
            SystemFact::DiskSpace { .. } => "diskSpace",
            SystemFact::Volumes => "volumes",
            SystemFact::Machine => "machine",
            SystemFact::HostName => "hostName",
            SystemFact::ProcessId => "processID",
            SystemFact::CommandName => "commandName",
            SystemFact::CommandArguments => "commandArguments",
            SystemFact::ApplicationPath { .. } => "applicationPath",
            SystemFact::ApplicationPaths { .. } => "applicationPaths",
            SystemFact::OwnPath => "ownPath",
        }
    }

    /// What it is asked about, as one text for a request to a page.
    pub fn about(&self) -> String {
        match self {
            SystemFact::DiskSpace { folder } => folder.clone(),
            SystemFact::ApplicationPath {
                name,
                path,
                folders,
            } => format!("{name}\0{path}\0{folders}"),
            SystemFact::ApplicationPaths { path } => path.clone(),
            _ => String::new(),
        }
    }

    /// The other way round, for a program the page passes a request on to.
    pub fn from_name(name: &str, about: &str) -> Option<Self> {
        let mut parts = about.splitn(3, '\0').map(str::to_string);
        let mut part = || parts.next().unwrap_or_default();
        Some(match name {
            "applicationPath" => SystemFact::ApplicationPath {
                name: part(),
                path: part(),
                folders: part(),
            },
            "applicationPaths" => SystemFact::ApplicationPaths { path: part() },
            "ownPath" => SystemFact::OwnPath,
            "tempName" => SystemFact::TempName,
            "diskSpace" => SystemFact::DiskSpace { folder: part() },
            "volumes" => SystemFact::Volumes,
            "machine" => SystemFact::Machine,
            "hostName" => SystemFact::HostName,
            "processID" => SystemFact::ProcessId,
            "commandName" => SystemFact::CommandName,
            "commandArguments" => SystemFact::CommandArguments,
            _ => return None,
        })
    }
}

/// Is this one of the words for facts about the system (SYS-3)? Its own
/// name comes back, `volumes` for its synonym `drives`, `applicationPath`
/// for `appPath` (ENV-5).
pub(crate) fn system_word(name: &str) -> Option<&'static str> {
    const WORDS: [&str; 10] = [
        "tempname",
        "diskspace",
        "volumes",
        "machine",
        "hostname",
        "processid",
        "openprocessids",
        "commandname",
        "commandarguments",
        "applicationpath",
    ];
    if name.eq_ignore_ascii_case("drives") {
        return Some("volumes");
    }
    if name.eq_ignore_ascii_case("apppath") {
        return Some("applicationpath");
    }
    WORDS.into_iter().find(|w| w.eq_ignore_ascii_case(name))
}

/// The user levels (ULV-1): HyperCard's five, then one for the powers
/// HyperCard never had (the name of level 6 is Provisional).
pub const USER_LEVELS: [&str; 6] = [
    "Browsing",
    "Typing",
    "Painting",
    "Authoring",
    "Scripting",
    "Advanced",
];

/// What needs which user level (ULV-3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Capability {
    /// Tools that change a stack with the mouse (level 4, EDM-11).
    Authoring,
    /// Shell commands: `shell()` and `do ... as <shell>` (level 6).
    Shell,
    /// Files the person didn't choose in a dialog (level 6).
    Files,
    /// Web addresses (level 6).
    Network,
    /// JavaScript in the page (level 6).
    JavaScript,
}

impl Capability {
    fn level(self) -> u8 {
        match self {
            Capability::Authoring => 4,
            Capability::Shell
            | Capability::Files
            | Capability::Network
            | Capability::JavaScript => 6,
        }
    }

    fn what(self) -> &'static str {
        match self {
            Capability::Authoring => "Tools other than Browse",
            Capability::Shell => "Shell commands",
            Capability::Files => "Files the person didn't choose in a dialog",
            Capability::Network => "Web addresses",
            Capability::JavaScript => "JavaScript commands",
        }
    }
}

/// What a script asked the host to show with a dialog form of `answer` or `ask`.
#[derive(Debug)]
pub struct DialogRequest<'a> {
    pub form: DialogForm,
    /// The text shown in the dialog; empty if the script gave none.
    pub prompt: &'a str,
    /// The suggested choice: a file name for `ask file`, a starting folder
    /// for `answer file` and `answer folder`, a color for `answer color`.
    pub default: &'a str,
    /// File types to offer, as written in the script (`of type "txt" or "md"`).
    pub types: &'a [String],
}

/// What a script asked the host to show with `pick` (PCK-1): a list to
/// choose lines from, and buttons; the last button is the one that chooses.
#[derive(Debug)]
pub struct PickRequest<'a> {
    pub prompt: &'a str,
    /// The lines to choose from.
    pub items: &'a [String],
    /// One to six; the last is the default.
    pub buttons: &'a [String],
    /// Whether several lines may be chosen.
    pub multiple: bool,
    /// `at x,y` as the script gave it, or empty.
    pub at: &'a str,
}

/// The modifier keys a backend reports held down (KEY-4).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Modifiers {
    pub shift: bool,
    /// Option on macOS, Alt elsewhere: `the optionKey` and `the altKey`.
    pub option: bool,
    /// Command on macOS, Control elsewhere, as LiveCode maps it.
    pub command: bool,
    pub control: bool,
    pub caps_lock: bool,
}

/// Where a call to `run` stopped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Status {
    /// Everything has run to the end.
    Finished,
    /// The script is waiting. Call `run` again after this long.
    Sleeping(Duration),
    /// The script is waiting for the host to finish something it said it
    /// would answer later, such as a dialog (HST-2). Call
    /// [`Interpreter::reply`] with the answer, then `run` again.
    Waiting,
    /// Nothing is running, but a message sent `in` some time is due after
    /// this long (TMR-2). Call `run` again then; events may come first.
    Idle(Duration),
    /// The script goes on, but it has run for a while without waiting
    /// ([`Interpreter::set_turn`], INT-1). Call `run` again, after
    /// giving whatever else the program does its turn.
    Paused,
    /// A script is paused for the debugger (DBG-3), which is off unless the
    /// host turned it on. Events for the debugger's stacks may come; call
    /// [`Interpreter::debug_go`], then `run`, to go on.
    AtBreakpoint,
}

/// The extensions a file dialog's types allow, or none for every file
/// (DLG-4, DLG-11). One text may have several types, a line each.
/// `"JSON Files|json,txt|JSON"`, LiveCode's: the middle field has them.
/// `"Text Files,*.txt"`, the older filters: they are the patterns, and a
/// line with no pattern says what the next one is.
/// Anything else is an extension, or a classic Mac type the host knows.
/// The dialogs have no menu of types, so one that allows every file
/// decides for the rest: else those files couldn't be chosen at all.
fn file_extensions(types: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for text in types {
        let patterns = !text.contains('|') && text.contains('*');
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let (list, described) = match line.split_once('|') {
                Some((_, rest)) => (rest.split('|').next().unwrap_or(""), true),
                None => (line, patterns),
            };
            if !described {
                out.push(line.to_string());
                continue;
            }
            for one in list.split([',', ';']).map(str::trim) {
                if patterns && !one.contains('*') {
                    continue;
                }
                match one.trim_start_matches("*.").trim_start_matches('.') {
                    "" | "*" => return Vec::new(),
                    extension => out.push(extension.to_string()),
                }
            }
        }
    }
    out
}

/// The cursors a backend draws itself, by name (CUR-2).
const CURSOR_NAMES: [&str; 8] = [
    "none", "watch", "arrow", "cross", "hand", "ibeam", "plus", "help",
];

/// A message to send later (TMR-1).
/// How much a read takes (STR-2), for hosts reading processes and
/// standard input. `take_amount` works out where it ends.
#[derive(Debug, Clone, PartialEq)]
pub enum ReadAmount {
    Bytes(usize),
    /// Characters of UTF-8 text.
    Chars(usize),
    /// Lines, each with its line feed.
    Lines(usize),
    /// Up to and including this text.
    Until(Vec<u8>),
    /// Everything, to the end of the data.
    ToEnd,
}

/// Where a read of `amount` from `buf` ends, if `buf` holds enough; when
/// `at_end` (no more will come), whatever is there is enough (STR-2).
pub fn take_amount(buf: &[u8], amount: &ReadAmount, at_end: bool) -> Option<usize> {
    let found = match amount {
        ReadAmount::Bytes(n) => (buf.len() >= *n).then_some(*n),
        ReadAmount::Chars(n) => {
            // The n-th character starts where the (n+1)-th lead byte is.
            let mut starts = buf
                .iter()
                .enumerate()
                .filter(|(_, b)| (**b & 0xC0) != 0x80)
                .map(|(i, _)| i);
            starts.nth(*n)
        }
        ReadAmount::Lines(n) => buf
            .iter()
            .enumerate()
            .filter(|(_, b)| **b == b'\n')
            .nth(n.saturating_sub(1))
            .map(|(i, _)| i + 1)
            .filter(|_| *n > 0)
            .or((*n == 0).then_some(0)),
        ReadAmount::Until(d) if d.is_empty() => Some(0),
        ReadAmount::Until(d) => buf
            .windows(d.len())
            .position(|w| w == d.as_slice())
            .map(|i| i + d.len()),
        ReadAmount::ToEnd => None,
    };
    found.or(at_end.then_some(buf.len()))
}

/// A process or standard-stream request for the host (STR-3 to STR-5).
#[derive(Debug, Clone, PartialEq)]
pub enum ProcessRequest {
    /// Start `name`, a command line, with pipes for `mode`.
    Open {
        name: String,
        mode: OpenMode,
    },
    Read {
        name: String,
        amount: ReadAmount,
    },
    Write {
        name: String,
        data: Vec<u8>,
    },
    /// Close the pipes to it; it may go on running.
    Close {
        name: String,
    },
    /// Send it a signal: a number or a name such as `TERM` (the default)
    /// or `KILL`.
    Kill {
        name: String,
        signal: String,
    },
    /// Open a program, a document in its program, or a web address.
    Launch {
        what: String,
        kind: LaunchKind,
        with: Option<String>,
    },
    /// The open processes, for `the openProcesses`: names, one a line.
    List,
    /// Their process IDs in the same order, for `the openProcessIDs`
    /// (SYS-8); 0 for one that has ended.
    ListIds,
    ReadStdin {
        amount: ReadAmount,
    },
    /// Standard output, or standard error when `error`.
    WriteStd {
        data: Vec<u8>,
        error: bool,
    },
}

/// A process request, who made it, and the message for a read done in
/// the background (STR-6), sent with the process's name and the data.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessCall {
    pub request: ProcessRequest,
    pub owner: String,
    pub callback: Option<String>,
}

/// What the host gives back: the data read (or the list), and whether
/// the end was reached, for `the result` (`eof`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StreamReply {
    pub data: Vec<u8>,
    pub eof: bool,
}

/// A file opened with `open file` (STR-1): the engine holds its contents,
/// read through the host when it opens and written back when it closes.
#[derive(Debug, Clone)]
struct OpenFile {
    /// As the script wrote it, which later commands name it by.
    name: String,
    /// Where it is: the name from the default folder (FLD-1).
    path: String,
    data: Vec<u8>,
    /// Where the next read or write starts, in bytes.
    pos: usize,
    mode: OpenMode,
    binary: bool,
    /// The text encoding given with `for "UTF-16" text read`; UTF-8 when
    /// there is none.
    encoding: Option<String>,
    /// Changed since it was opened, so closing writes it back.
    dirty: bool,
}

struct Timer {
    id: u64,
    due: Duration,
    target: ObjId,
    message: String,
    args: Vec<Value>,
    /// The message as `send` had it, to run as a statement if nothing
    /// handles it (HND-32); none for the engine's own.
    text: Option<String>,
}

/// A socket command for the host (SCK-1).
#[derive(Debug, Clone, PartialEq)]
pub enum SocketRequest {
    /// Connect to `host:port`; the socket's name is the text as given.
    /// `from` is this side's `host:port`, or empty. The answer is empty, or
    /// what went wrong, which also goes to the owner as `socketError`
    /// (SCK-4); an error only when the host has no sockets at all.
    Open {
        to: String,
        from: String,
        kind: SocketKind,
    },
    /// Make an open one secure from here on (SCK-3); answered as `Open` is.
    Secure {
        socket: String,
        how: SecureOptions,
    },
    Close {
        socket: String,
    },
    Write {
        socket: String,
        data: Vec<u8>,
    },
    /// Up to and including `until`, or `count` bytes, or (with neither)
    /// what has arrived. Without a callback, wait up to `timeout`.
    Read {
        socket: String,
        until: Option<Vec<u8>>,
        count: Option<usize>,
        timeout: Duration,
    },
    /// Listen on a port; each new connection sends the callback with the
    /// new socket's name, or each datagram with its contents too. The
    /// answer is the port, which the system picks for port 0, or what went
    /// wrong.
    Accept {
        port: u16,
        kind: SocketKind,
    },
    /// The address of this side of a socket, or of its `peer` (SCK-5).
    Address {
        socket: String,
        peer: bool,
    },
    /// The addresses of a computer's name, one a line; an error if none.
    Resolve {
        name: String,
    },
    /// The name of the computer with an address; an error if none.
    NameOf {
        address: String,
    },
    /// The open sockets, for `the openSockets`.
    List,
}

/// What kind of socket to open (SCK-1, SCK-3).
#[derive(Debug, Clone, PartialEq)]
pub enum SocketKind {
    Stream,
    Datagram,
    Secure(SecureOptions),
}

/// How a socket is made secure (SCK-3).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SecureOptions {
    /// Is the other side to show that it is who it says?
    pub verify: bool,
    /// The name it must have; empty for the one the socket was opened to.
    pub host: String,
    /// Files or folders of certificates to trust besides the system's.
    pub trusted: Vec<String>,
    /// Files with this side's own certificate and its key; empty for none.
    pub certificate: String,
    pub key: String,
}

/// A socket request, who made it, and what to send when it is done.
#[derive(Debug, Clone, PartialEq)]
pub struct SocketCall {
    pub request: SocketRequest,
    /// The object running the command, as a reference.
    pub owner: String,
    /// `with message <name>`: done in the background.
    pub callback: Option<String>,
}

/// A message the host hands the engine to send (SCK-2).
#[derive(Debug, Clone, PartialEq)]
pub struct HostEvent {
    /// The object, as a reference.
    pub target: String,
    pub message: String,
    pub args: Vec<Value>,
}

/// A host's answer: ready now, or later (HST-1). A host that must wait for a
/// person or for something asynchronous, such as a browser API, answers
/// `Later` and gives the real answer to [`Interpreter::reply`] when it has
/// it. The script pauses meanwhile; nothing blocks.
#[derive(Debug, Clone, PartialEq)]
pub enum Pending<T> {
    Ready(T),
    Later,
}

/// `value.into()` is `Pending::Ready(value)`.
impl<T> From<T> for Pending<T> {
    fn from(value: T) -> Self {
        Pending::Ready(value)
    }
}

/// The answer to a host call that was answered `Later` (HST-3). Each kind
/// of call takes one kind of reply.
#[derive(Debug, Clone, PartialEq)]
pub enum HostReply {
    /// For `answer`: the index of the chosen button.
    Button(usize),
    /// For `ask` and the dialog forms: the reply, or `None` if cancelled.
    Text(Option<String>),
    /// For `pick`: the button pressed and the chosen line numbers (PCK-1).
    Picked(usize, Vec<usize>),
    /// For `save stack`: whether the stack was saved.
    Saved(Result<(), XtError>),
    /// For `open stack`: the stack read from the file.
    Opened(Result<PartNode, XtError>),
    /// For `url ...`: what the file or URL holds (URL-1).
    Read(Result<Vec<u8>, XtError>),
    /// For `do ... as javascript`: the value, as text, or the error (JS-1).
    Script(Result<String, XtError>),
    /// For a call to code outside the engine (FGN-1): what it gave.
    Foreign(Result<Value, XtError>),
}

/// How a clip is to be played (SND-2): kept while a linked one's file is
/// read (MED-5).
struct ClipPlay {
    /// As a movie: `play videoClip`.
    video: bool,
    looping: bool,
    tempo: f64,
    notes: Option<String>,
}

/// What the VM is waiting for, with what it needs to finish the job.
enum Waiting {
    /// A socket command or function, done in another program (SCK-8).
    Socket(sockets::SocketGives),
    Answer {
        labels: Vec<String>,
    },
    /// `pick` (PCK-1): how many buttons and lines it showed, and whether
    /// several lines could be chosen.
    Pick {
        buttons: usize,
        lines: usize,
        multiple: bool,
    },
    /// `ask` and the dialogs; `grants` for the file dialogs, whose
    /// answer becomes a path scripts may use (URL-3).
    Text {
        grants: bool,
    },
    /// A web address (URL-12): whether the script wants what it gave.
    Web {
        wants_value: bool,
    },
    /// Reading a url: `binary` for binfile: (URL-1).
    ReadUrl {
        binary: bool,
        /// A `file:` or `binfile:` url, whose failure goes to the result
        /// (URL-10).
        file: bool,
    },
    /// Writing a url (URL-2).
    WriteUrl {
        file: bool,
    },
    /// `there is [not] a file|folder` (URL-4, VFS-1).
    Exists {
        negate: bool,
    },
    /// `create folder` (URL-5, VFS-1).
    MakeFolder,
    /// `delete file|folder` (URL-9, VFS-1).
    DeletePath,
    /// `rename` (SYS-2).
    RenamePath,
    /// A fact about the system (SYS-3); for the command's arguments, as an
    /// array or, with an index, that one.
    SystemFact {
        list: bool,
        index: Option<String>,
    },
    /// `set the defaultFolder` (FLD-1, VFS-1): to this folder, if it is there.
    DefaultFolder {
        path: String,
    },
    /// Reading a file for `open file` (STR-1).
    OpenFile {
        name: String,
        path: String,
        mode: OpenMode,
        binary: bool,
        encoding: Option<String>,
    },
    /// Writing a file back for `close file` (STR-1).
    CloseFile,
    /// Listing a folder for `the files` or `files(path)` (FLD-2).
    ListFolder,
    /// Reading the system's clipboard (CPY-5), before the op that needs it.
    Clipboard,
    /// Reading a sound file for `play` (SND-2).
    PlayFile {
        name: String,
        looping: bool,
        /// MED-5: for a linked clip, what `play` said of it.
        clip: Option<ClipPlay>,
        /// MED-10: where else that clip's file may be, if it isn't there.
        others: Vec<String>,
    },
    /// Reading a part file for `start using file` (PRT-7).
    UsingFile {
        path: String,
    },
    /// Reading a font file (FNT-8).
    UsingFont {
        path: String,
    },
    /// Running JavaScript (JS-1).
    JavaScript,
    /// A shell command the host runs (SHL-1).
    Shell,
    /// A call to code outside the engine (FGN-1); a function's value goes
    /// into the expression, a command's into `the result`.
    Foreign {
        wants_value: bool,
    },
    /// `do ... as shell` the host runs (SHL-3): the output goes in `it`.
    DoShell,
    /// Measuring a control's text (MSR-1): its width, or its height.
    Measure {
        id: ObjId,
        width: bool,
    },
    MeasureText {
        id: ObjId,
        text: String,
        mode: String,
    },
    /// A field's text as it wraps (TXT-9).
    FormattedText {
        field: ObjId,
    },
    /// Where a character is (SEL-21).
    CharPlace {
        field: ObjId,
        at: usize,
    },
    /// Drawing an object (SNP-1).
    Snapshot,
    /// Drawing the pixel under the pointer (EVT-26).
    MouseColor,
    /// The print dialog (PRN-4), or a PDF for this file (PRN-6).
    Print {
        pdf: Option<String>,
    },
    Save {
        stack: ObjId,
        path: String,
    },
    /// `revert` (RVT-1), as `Open`.
    Revert {
        stack: ObjId,
        path: String,
    },
    Open {
        path: String,
    },
    /// A script that opened a modal stack waits for it to close (WIN-11).
    /// So does one that opened a stack as a menu (MNU-28).
    Modal {
        stack: ObjId,
    },
}

impl Waiting {
    fn describe(&self) -> &'static str {
        match self {
            Waiting::Answer { .. } => "a button choice (HostReply::Button)",
            Waiting::Pick { .. } => "the chosen lines (HostReply::Picked)",
            Waiting::Text { .. } => "a text reply (HostReply::Text)",
            Waiting::ReadUrl { .. } => "what was read (HostReply::Read)",
            Waiting::WriteUrl { .. } => "whether it was written (HostReply::Saved)",
            Waiting::Exists { .. } | Waiting::DefaultFolder { .. } => {
                "whether it is there (HostReply::Script)"
            }
            Waiting::MakeFolder | Waiting::DeletePath | Waiting::RenamePath => {
                "whether it was done (HostReply::Saved)"
            }
            Waiting::Socket(_) => "what the socket command gave (HostReply::Read)",
            Waiting::SystemFact { .. } => "what the system says (HostReply::Script)",
            Waiting::OpenFile { .. } => "the file's contents (HostReply::Read)",
            Waiting::CloseFile => "whether it was written (HostReply::Saved)",
            Waiting::ListFolder => "the folder's names (HostReply::Read)",
            Waiting::Clipboard => "what is on the clipboard (HostReply::Read)",
            Waiting::PlayFile { .. } => "the sound file (HostReply::Read)",
            Waiting::UsingFile { .. } => "the part file (HostReply::Read)",
            Waiting::UsingFont { .. } => "the font file (HostReply::Read)",
            Waiting::JavaScript => "the script's value (HostReply::Script)",
            Waiting::Foreign { .. } | Waiting::Web { .. } => {
                "what the call gave (HostReply::Foreign)"
            }
            Waiting::Shell | Waiting::DoShell => {
                "the command's status and output (HostReply::Script)"
            }
            Waiting::Measure { .. } | Waiting::MeasureText { .. } => "a size (HostReply::Text)",
            Waiting::FormattedText { .. } => "wrapped text (HostReply::Text)",
            Waiting::CharPlace { .. } => "a place (HostReply::Text)",
            Waiting::Snapshot | Waiting::MouseColor => "the picture (HostReply::Read)",
            Waiting::Print { .. } => "the printing's result (HostReply::Read)",
            Waiting::Save { .. } => "a save result (HostReply::Saved)",
            Waiting::Revert { .. } | Waiting::Open { .. } => "an opened stack (HostReply::Opened)",
            Waiting::Modal { .. } => "a modal stack to close (it takes no reply)",
        }
    }

    fn accepts(&self, reply: &HostReply) -> bool {
        matches!(
            (self, reply),
            (Waiting::Answer { .. }, HostReply::Button(_))
                | (Waiting::Pick { .. }, HostReply::Picked(..))
                | (Waiting::Text { .. }, HostReply::Text(_))
                | (Waiting::Measure { .. }, HostReply::Text(_))
                | (Waiting::MeasureText { .. }, HostReply::Text(_))
                | (Waiting::FormattedText { .. }, HostReply::Text(_))
                | (Waiting::CharPlace { .. }, HostReply::Text(_))
                | (Waiting::MouseColor, HostReply::Read(_))
                | (Waiting::ReadUrl { .. }, HostReply::Read(_))
                | (Waiting::WriteUrl { .. }, HostReply::Saved(_))
                | (Waiting::Exists { .. }, HostReply::Script(_))
                | (Waiting::DefaultFolder { .. }, HostReply::Script(_))
                | (Waiting::MakeFolder, HostReply::Saved(_))
                | (Waiting::DeletePath, HostReply::Saved(_))
                | (Waiting::RenamePath, HostReply::Saved(_))
                | (Waiting::SystemFact { .. }, HostReply::Script(_))
                | (Waiting::Socket(_), HostReply::Read(_))
                | (Waiting::OpenFile { .. }, HostReply::Read(_))
                | (Waiting::CloseFile, HostReply::Saved(_))
                | (Waiting::ListFolder, HostReply::Read(_))
                | (Waiting::Snapshot, HostReply::Read(_))
                | (Waiting::Print { .. }, HostReply::Read(_))
                | (Waiting::Clipboard, HostReply::Read(_))
                | (Waiting::PlayFile { .. }, HostReply::Read(_))
                | (Waiting::UsingFile { .. }, HostReply::Read(_))
                | (Waiting::UsingFont { .. }, HostReply::Read(_))
                | (Waiting::JavaScript, HostReply::Script(_))
                | (Waiting::Shell, HostReply::Script(_))
                | (Waiting::Foreign { .. }, HostReply::Foreign(_))
                | (Waiting::Web { .. }, HostReply::Foreign(_))
                | (Waiting::DoShell, HostReply::Script(_))
                | (Waiting::Save { .. }, HostReply::Saved(_))
                | (Waiting::Open { .. }, HostReply::Opened(_))
                | (Waiting::Revert { .. }, HostReply::Opened(_))
        )
    }
}

enum Flow {
    Continue,
    Sleep(Duration),
    Wait,
}

/// A drag in progress (DRG-1): what it carries, and what the handlers
/// decided.
#[derive(Default)]
struct Drag {
    data: Array,
    accept: bool,
    action: String,
    source: Option<ObjId>,
    destination: Option<ObjId>,
    /// `the allowableDragActions` (DRG-4): what the source lets be done
    /// with the data. Empty: copy.
    allowed: String,
    /// Where in a field's text the drop is (DRG-5), in characters.
    drop_at: Option<usize>,
    /// The cursor a script set for this drag (DRG-11): before it was over
    /// anything, which holds for all of it, and over the object it is over
    /// now, which is forgotten when it leaves that.
    cursor: Option<String>,
    cursor_here: Option<String>,
}

impl Drag {
    /// What a drop does until a handler says otherwise: the first action
    /// the source allows.
    fn first_action(&self) -> &str {
        self.allowed
            .split(',')
            .next()
            .filter(|a| !a.is_empty())
            .unwrap_or("copy")
    }
}

/// The system's clipboard, as last looked at (CPY-5, CPY-6).
#[derive(Default)]
struct Clip {
    /// Each kind by the system's name for it, for `the rawClipboardData`.
    raw: Vec<(String, Vec<u8>)>,
    /// Just looked at, for the op that runs next.
    looked: bool,
    /// Emptied or set by a script since: `the rawClipboardData` takes more.
    ours: bool,
    /// The graphics and images among the copied objects, as an SVG picture
    /// for other programs (CPY-10).
    svg: Option<String>,
    /// Changed while locked: handed to the system when unlocked.
    changed: bool,
}

/// One running handler.
struct Frame {
    handler: Rc<Handler>,
    pc: usize,
    locals: HashMap<String, Value>,
    /// Names declared `global` in this handler.
    globals: HashSet<String>,
    stack: Vec<Value>,
    /// True if the caller wants a return value (a function call).
    wants_value: bool,
    /// True for the frame that runs loose statements.
    is_main: bool,
    /// The arguments this handler was called with, for `param(n)`.
    args: Vec<Value>,
    /// Open `try` blocks, innermost last.
    tries: Vec<TryEntry>,
    /// A shell command this handler is waiting for.
    job: Option<shell::Job>,
    /// The object whose script this handler is in, if any (`me`).
    me: Option<ObjId>,
    /// The part definition the running code is in (PRT-5), if any. With
    /// `me`, it says which script the code belongs to (HND-19).
    part: Option<Rc<str>>,
    /// The behavior whose script the running code is in (BHV-3), if it
    /// isn't `me`'s own script: `me` is the object that got the message.
    script_of: Option<ObjId>,
    /// The object the message was first sent to (`the target`).
    target: Option<ObjId>,
    /// For a `getProp` or `setProp` handler: which property of which
    /// object it is for (PRP-5, PRP-6).
    prop_call: Option<PropCall>,
    /// Sent by the engine, not called (WID-2): when it ends, `the result`
    /// is put back as it was when it was sent, whatever the handlers it
    /// called did to it, so an opened stack's notes aren't lost.
    result_before: Option<Value>,
    /// WID-4: an `OnSave` the engine sent this object's definition: what it
    /// returns is the widget's state, for the save in OpenXTalk's format.
    saves_state: Option<ObjId>,
    /// For code run by `do` or `value`: it borrowed the variables of the
    /// frame below, and gives them back when it ends (DO-1, DO-2).
    borrows: bool,
    /// Which running handler lent them: the one just below for `do`, a
    /// paused one further down for `debugDo` (DBG-13).
    lender: usize,
    /// `the numberFormat` for this handler: it starts at the default in
    /// every handler and lasts until the handler ends (NUM-1).
    number_format: NumberFormat,
    /// `the caseSensitive` and `the wholeMatches` for this handler (TXT-4).
    text_rules: TextRules,
    /// The itemDelimiter, lineDelimiter, columnDelimiter and rowDelimiter
    /// for this handler (DLM-3): each handler starts with the defaults, and
    /// what it sets lasts until it ends, as in OpenXTalk.
    delims: chunk::Delims,
    /// Reference parameters (HND-16): (parameter, caller's variable), whose
    /// values are written back into the caller when the handler returns.
    copy_back: Vec<(String, String)>,
    /// The default stack to go back to when the handler ends, and the count
    /// of cards shown when it began (WIN-14).
    default_before: Option<(ObjId, u64)>,
    /// `mark cards where` (MRK-3): the cards still to look at, last first, and
    /// the card to make current again, whichever way this ends.
    marking: Option<(Vec<ObjId>, ObjId)>,
    /// Where on the message path a passed message found this handler. An
    /// object can be there twice, as itself and in the front or back (LIB-8).
    zone: Option<Zone>,
    /// A handler `dispatch` started, or one it was passed on to: passed off
    /// the end of the path, it makes the dispatcher's `it` "passed" (DSP-2).
    dispatched: bool,
    /// Paused in `wait ... with messages` (CTL-14): events may run on top
    /// of this handler until it goes on.
    with_messages: bool,
    /// While debugging (DBG-3): the line last begun, the instruction last
    /// looked at, and whether the code has jumped back since.
    debug_line: usize,
    debug_at: usize,
    debug_back: bool,
}

/// The parts of the message path, in order (LIB-7, LIB-8).
#[derive(Clone, Copy, PartialEq)]
enum Zone {
    Front,
    Objects,
    Libraries,
    Back,
}

/// Where a variable declared outside handlers lives (VAR-2).
enum ScriptLocal {
    /// In an object's script.
    Object(ObjId),
    /// In a part definition: this instance's own value (VAR-5).
    Part(ObjId, Rc<str>),
    /// In a behavior's script (the second): the first object's own value
    /// (BHV-4).
    Behavior(ObjId, ObjId),
    /// In loaded source: a variable of the loose statements (VAR-6).
    Loose,
}

/// The first values of the locals declared outside handlers, where nothing
/// runs that could work them out (VAR-2): by lowercase name.
fn first_values(names: &[(String, Option<Expr>)]) -> Result<HashMap<String, Value>, XtError> {
    let mut values = HashMap::new();
    for (name, init) in names {
        let value = match init {
            None => Value::default(),
            Some(Expr::Literal(text)) => Value::from(text.as_str()),
            Some(_) => {
                return Err(XtError::new(format!(
                    "The script local {name} can only start with a number or quoted text"
                )))
            }
        };
        values.insert(name.to_lowercase(), value);
    }
    Ok(values)
}

/// What a property handler is handling, so `pass` can carry on with it and,
/// once nobody else takes it, read or store the property itself.
#[derive(Clone)]
struct PropCall {
    obj: Option<ObjId>,
    /// The property's name, lowercase.
    prop: String,
    /// `the mySet[key] of ...` (PRP-11): the key, for one element of it.
    key: Option<String>,
    kind: PropHandler,
    /// For `setProp`: the value being set.
    value: Value,
}

/// An open `try` block.
struct TryEntry {
    /// Where the catch block starts.
    catch_at: usize,
    /// How tall the value stack was, so it can be cut back after an error.
    depth: usize,
    /// The variable that receives the error message, or empty.
    var: String,
}

impl Frame {
    fn new(
        handler: Rc<Handler>,
        is_main: bool,
        wants_value: bool,
        locals: HashMap<String, Value>,
    ) -> Self {
        Frame {
            part: handler.part.clone(),
            script_of: None,
            handler,
            pc: 0,
            locals,
            globals: HashSet::new(),
            stack: Vec::new(),
            wants_value,
            is_main,
            args: Vec::new(),
            tries: Vec::new(),
            job: None,
            me: None,
            target: None,
            prop_call: None,
            result_before: None,
            saves_state: None,
            borrows: false,
            lender: 0,
            number_format: NumberFormat::default(),
            text_rules: TextRules::default(),
            delims: chunk::Delims::default(),
            copy_back: Vec::new(),
            default_before: None,
            marking: None,
            zone: None,
            dispatched: false,
            with_messages: false,
            debug_line: 0,
            debug_at: 0,
            debug_back: false,
        }
    }
}

/// A native function in the standard library (LIB-6).
pub type NativeFn = Rc<dyn Fn(&[Value]) -> Result<Value, XtError>>;

/// Pictures the engine made to show in place of images' own, by image, each
/// with a hash of what it was made from; `None` when none could be made.
type MadePictures = HashMap<ObjId, (u64, Option<Rc<Bytes>>)>;

/// The same, for a picture drawn in the colors of the first object.
type PicturesFor = HashMap<(ObjId, ObjId), (u64, Option<Rc<Bytes>>)>;

pub struct Interpreter {
    /// Handlers by lowercase name.
    handlers: HashMap<String, Rc<Handler>>,
    /// The standard library's handlers (5.3): after `handlers` in the
    /// message path, and out of reach of scripts.
    library: HashMap<String, Rc<Handler>>,
    /// Native functions added to the standard library by Rust modules
    /// (LIB-6), by lowercase name, with the name as registered.
    natives: HashMap<String, (String, NativeFn)>,
    /// Functions of libraries outside the engine (FGN-1), by lowercase name,
    /// synonyms included: the library, and the function.
    foreign: HashMap<String, (&'static str, ForeignFn)>,
    /// Reads and writes picture files (IMG-1), when a program gives one.
    codec: Option<Box<dyn crate::paint::ImageCodec>>,
    /// The cards printed since `open printing` (PRN-2).
    print_job: Option<crate::printing::Job>,
    /// Icons, patterns, and cursors the host gave (PIC-1).
    pictures: crate::pictures::Pictures,
    /// When each image's moving picture began to play (IMG-15), as far as
    /// the engine knows: when a script first asked or set how it plays.
    playing_since: HashMap<ObjId, Duration>,
    /// Moving pictures written again as a script has them play (IMG-15), by
    /// image, with a hash of what each was made from: the view is asked for
    /// often.
    replayed: std::cell::RefCell<MadePictures>,
    /// Pictures no browser draws, as the PNGs shown for them (IMG-22), by
    /// image, with a hash of the picture each was made from.
    shown_png: std::cell::RefCell<MadePictures>,
    /// Black-and-white pictures in an object's colors (TWO-1), by the object
    /// they are drawn for and the image, each with a hash of what it was
    /// made from; `None` for a picture that isn't line art.
    two_color: std::cell::RefCell<PicturesFor>,
    /// Pictures the backend reads by themselves (IMG-23).
    apart: std::cell::RefCell<apart::Apart>,
    /// BKD-6
    kept_views: std::cell::RefCell<kept::KeptViews>,
    /// The controls of cards and groups, to find one among them (OBJ-34).
    kept_lists: std::cell::RefCell<KeptLists>,
    /// The images of each stack by name, for icons given by one (BTN-25).
    image_names: std::cell::RefCell<ImageNames>,
    /// The stroke the page is showing while the mouse is down (PNT-15).
    paint_preview: Option<paint::PaintPreview>,
    /// What the select tool chose (PNT-21).
    selected_paint: Option<paint::PaintSelection>,
    /// Messages sent `in` some time, not yet due (TMR-1).
    timers: Vec<Timer>,
    next_timer: u64,
    globals: HashMap<String, Value>,
    /// The host's environment variables are among the globals (ENV-1).
    environment_read: bool,
    /// Those that scripts changed (ENV-2), and the names of the ones changed
    /// since the host was last told.
    environment: shell::Environment,
    environment_changed: Vec<String>,
    /// Each global as it was first declared, by lowercase name, for `the
    /// globals` (LST-1): the variable is found whatever its case.
    global_names: HashMap<String, String>,
    /// Variables of loose statements, kept between loads so the prompt remembers them.
    main_locals: HashMap<String, Value>,
    /// Which of those were declared with `local`, so the handlers of loaded
    /// source share them (VAR-6).
    loose_locals: HashSet<String>,
    frames: Vec<Frame>,
    /// Warnings found while compiling scripts (HND-20), kept until the next
    /// time there is a host to hand them to: `load` and `set_property` have
    /// none.
    script_warnings: Vec<Warning>,
    /// `the result`
    result: Value,
    /// `the itemDelimiter`
    /// The delimiters' defaults (DLM-1), for when no handler runs; each
    /// handler has its own (DLM-3).
    default_delims: chunk::Delims,
    /// `the twelveHourTime` (DAT-1): 3:05 PM, or 15:05 when false.
    twelve_hour: bool,
    /// `the idleRate` (IDL-2): milliseconds between `idle` messages.
    idle_rate: u64,
    /// How many handlers may be running at once (HND-33).
    max_depth: usize,
    /// INT-1: `run` gives the host a turn after this many instructions; 0
    /// for never. And how many have run since the last one.
    turn_length: u32,
    turn_used: u32,
    /// INT-2: the person asked to stop the script, and it may be stopped:
    /// it ends when `run` is called next.
    stop_asked: bool,
    /// Breakpoints and the paused script; `None` while debugging is off
    /// (DBG-2). Boxed, as it is large and nearly always absent.
    debug: Option<Box<debugger::Debugger>>,
    debug_wait: Option<Duration>,
    /// What `load url` is loading and has loaded (URL-17).
    internet: internet::Internet,
    /// INT-3: they asked, and it may not (`the interrupt`), until every
    /// handler has finished.
    interrupted: bool,
    /// The running script has read `the interrupt`.
    asks_interrupt: bool,
    /// `the allowInterrupts`.
    allow_interrupts: bool,
    /// `the scriptTextFont` and `the scriptTextSize` (IDE-7): how scripts
    /// look wherever they are edited.
    script_text_font: String,
    script_text_size: String,
    /// What was chosen from a stack shown as a menu (MNU-28), until the
    /// script that opened it goes on.
    menu_choice: Option<(ObjId, String)>,
    /// `the menuButton` (MNU-31): the name of the button that opened the
    /// last stack menu.
    menu_button: String,
    /// Who wants to hear of which changes (PUB-1).
    topics: topics::Topics,
    /// Goes up with each script set, for the topic `scripts`.
    script_count: u64,
    /// `event_passed`'s answer, kept while subscribers are told.
    passed_kept: Option<String>,
    /// `the xtScriptColors` (IDE-8), a color set's text; empty for the
    /// standard one.
    script_colors: String,
    /// The person's own snippets (IDE-9), over the standard ones.
    snippets: String,
    /// When the last `idle` was sent, by the host's clock (IDL-1).
    last_idle: Duration,
    /// Standard properties already warned about as unbuilt (WRN-2).
    warned_props: HashSet<String>,
    /// Stacks just created or opened with no place of their own, to be
    /// placed on the screen before the next step runs (WIN-38).
    to_place: Vec<ObjId>,
    /// The stack looked for by name in the file the stackFiles gives for it
    /// (STF-1), while that file is read: it may be a substack there.
    wanted_stack: Option<String>,
    /// The stack being reverted (RVT-1), its file, and what was read there.
    reverting: Option<(ObjId, String, PartNode)>,
    /// WID-4: a save in OpenXTalk's format under way, for this stack: what
    /// its stand-ins' `OnSave` handlers returned, by object.
    stand_in_states: Option<(ObjId, HashMap<ObjId, Value>)>,
    /// `the lockScreen` (SCR-1): released when the script finishes.
    /// How many locks of the screen wait for their unlock (LCK-4): a handler
    /// that locks and unlocks leaves its caller's lock on.
    lock_screen: u32,
    /// Files opened with `open file`, in the order opened (STR-1).
    files: Vec<OpenFile>,
    /// `the defaultFolder` once a script has set it (FLD-1); until then,
    /// the host's current folder.
    default_folder: Option<String>,
    /// PLY-12: the videoClip `play` started last, for `the movie`; it is
    /// playing while the host's sound still has its name.
    movie: Option<String>,
    /// A wait a function call started (`files(path)` in a web page): the
    /// call op returns it (FLD-2).
    call_wait: Option<Flow>,
    /// `lock messages` (LCK-1): the engine's own system messages aren't
    /// sent until the script ends or it is unlocked.
    lock_messages: bool,
    /// `the userLevel` as set (ULV-1); what counts is this or the host's
    /// ceiling, whichever is lower.
    user_level: u8,
    /// Files and folders the person chose in a dialog, which scripts may
    /// then read and write (URL-3).
    granted: Vec<String>,
    /// Looking for an object for `there is a` (OBJ-20).
    probing: bool,
    /// Stacks in use as libraries (LIB-7), in the order they were added.
    using: Vec<ObjId>,
    /// Scripts put before and after everything else on the path (LIB-8).
    /// What `copy` and `cut` put aside for `paste` (CPY-3).
    copied: Vec<crate::objects::Copied>,
    /// The clipboard's data other than objects (CPY-4): `text` so far, as
    /// in LiveCode's `the clipboardData`.
    clipboard_data: Array,
    clip: Clip,
    /// What the message box holds: the last value put without a container,
    /// or into `msg` (MSG-1).
    message_box: String,
    front_scripts: Vec<ObjId>,
    back_scripts: Vec<ObjId>,
    /// `the tool` (TL-1): the pointer tool edits (EDM-1), the object tools
    /// draw new controls (TL-3), and the others are only remembered.
    tool: String,
    /// While a `click at` or `drag` holds keys down: the frame depth of the
    /// script that clicked, and the keys held before (EVT-7).
    held_keys: Option<(usize, Modifiers)>,
    /// Whether the busy ball was set since `cursors` was last asked for, and
    /// how far it had turned then (CUR-6).
    busy_set: bool,
    busy_shown: i64,
    /// How far `the cursor`'s busy ball has turned, 0 to 7 (CUR-2).
    busy_turn: i64,
    /// `the cursor`, `the lockCursor` (CUR-1), and other settings.
    hints: HashMap<String, String>,
    /// The drag in progress (DRG-1).
    drag: Drag,
    /// Part files loaded with `start using file` or carried by an opened
    /// stack (PRT-7, PRT-8): lowercase file name -> (name, source).
    part_files: HashMap<String, (String, Rc<str>)>,
    /// Font files in use (FNT-8).
    fonts: fonts::Fonts,
    /// Each mainstack as it was when it was opened, saved, or made, for
    /// `the xtChanged` (IDE-4): what it would save now is compared with it.
    saved_trees: HashMap<ObjId, PartNode>,
    /// State for `any`, a simple xorshift generator.
    rng: u64,
    /// `the centuryCutoff` (DAT-12).
    century_cutoff: i64,
    /// What `randomBytes` and `uuid` are made from (RND-1), once one is used.
    random_seed: Option<Vec<u8>>,
    /// The stacks, cards, and controls.
    pub(crate) world: World,
    /// A host call answered `Later`, and the reply once the host gives it.
    /// Host calls answered `Later`, and modal stacks being waited for, with
    /// the frame depth each began at, innermost last (HST-2, WIN-11). A
    /// wait is checked only when the frames are back at its depth, so a
    /// modal stack's own handlers (and their dialogs) run above it.
    waits: Vec<(usize, Waiting)>,
    /// A window close the person asked for, waiting on `closeStackRequest`
    /// (WIN-9): closed once the queued handlers finish, if the message was
    /// passed all the way along or nobody took it.
    pending_close: Option<ObjId>,
    /// WIN-45: closed stacks whose destroyStack is true, removed from
    /// memory with their stack file once no handler is running.
    to_purge: Vec<ObjId>,
    /// The last message a `pass` sent past the end of the message path.
    passed_out: Option<String>,
    /// The last event a backend sent (EVT-1): its name, and whether a
    /// handler was found for it, so the backend can ask afterwards whether
    /// it was passed (to do the default action, such as typing a key).
    last_event: Option<(String, bool)>,
    /// Where the pointer is and was last clicked, card-relative, and
    /// whether its button is down (EVT-2), as the backend reports them.
    mouse_loc: (i64, i64),
    click_loc: (i64, i64),
    /// The stack last clicked in (EVT-14).
    click_stack: Option<ObjId>,
    mouse_down: bool,
    /// The mouse button held (EVT-16): 1, 2 the middle, 3 the right, or 0.
    held_button: u8,
    /// The modifier keys held down, and the codes of every key held down
    /// (KEY-4), as the backend reports them.
    modifiers: Modifiers,
    keys_down: Vec<u32>,
    /// The pointer on the screen, and the part or card under it (EVT-4).
    screen_mouse_loc: (i64, i64),
    mouse_over: Option<ObjId>,
    /// A click since the running event began (`the mouseClick`, EVT-4).
    mouse_clicked: bool,
    /// What the person pressed last in edit mode, to drag (EDM-5).
    edit_pressed: Option<ObjId>,
    /// The menubar shown when the front window has none (MNU-16).
    default_menubar: Option<ObjId>,
    /// The fonts each font named for its use stands for, by use (FNT-5).
    pseudo_fonts: Array,
    /// What `undo` and `redo` take back and make again (EDM-10).
    undo_steps: Vec<edit::Step>,
    redo_steps: Vec<edit::Step>,
    /// Where the last click landed in a field's text: the field and the
    /// character, counted from 0 (EVT-5).
    click_char: Option<(ObjId, usize)>,
    /// EVT-19: the field and character under the pointer, from the page.
    mouse_char: Option<(ObjId, usize)>,
    /// EVT-20: the control with the keyboard focus, from the page or `focus`.
    focused: Option<ObjId>,
    /// EVT-21: the control `grab` made follow the pointer, until the button
    /// is let go.
    grabbed: Option<ObjId>,
    /// The selected text (SEL-1): a field and a range of characters,
    /// counted from 0, the end not included. Kept from the backend and set
    /// by `select` and `find`; `selection_seq` counts the times a script
    /// set it, so the backend knows to show it.
    selection: Option<(ObjId, usize, usize)>,
    /// The list field last clicked (LFD-3): `the selectedText` and the rest,
    /// with no `of`, give its chosen lines when no text is selected.
    list_focus: Option<ObjId>,
    /// The stacks whose background is being edited (EDT-2), each with the
    /// group `start editing` named, if it named one. Never saved.
    edited: HashMap<ObjId, Option<ObjId>>,
    selection_seq: u64,
    /// What the last `find` found (FND-1): field and range, for
    /// `the foundText` and to go on from there.
    found: Option<(ObjId, usize, usize)>,
    /// A visual effect waiting for the next card change (VFX-2), and the
    /// last one to draw, numbered so a backend draws each once (VFX-3).
    pending_effect: Option<String>,
    /// VFX-16: the rect of the card the next effect plays in, and the last.
    effect_rect: Option<String>,
    transition_rect: Option<String>,
    /// The cards visited (HIS-1), kept as each card change happens, with
    /// HyperCard's `recent card` (PSH-4).
    history: History,
    /// The object whose handler locked error dialogs (LCK-8): it gets
    /// `errorDialog`. None when loose statements did.
    error_locker: Option<ObjId>,
    /// An `errorDialog` handler was started and handlers still run: an
    /// error now goes to the host, or it could go on for ever.
    in_error_dialog: bool,
    /// The menu bars as they were when `lock menus` ran (LCK-7), by stack,
    /// with the defaultMenubar's under None. Empty when not locked.
    held_menus: HashMap<Option<ObjId>, Value>,
    /// The program is starting (STU-1): the next stack opened is its first,
    /// and its first card gets `startup` before `preOpenStack`.
    starting_up: bool,
    transition: Option<(String, u64)>,
    reply: Option<HostReply>,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {
    /// An engine with the xTalk Standard Library (LIB-1).
    pub fn new() -> Self {
        let mut interp = Self::with_library(crate::stdlib::load(), crate::stdlib::kinds());
        // The library's scripted kinds, such as player and browser (PRT-11).
        let defs = interp
            .build_parts(&crate::stdlib::scripted_parts(), None)
            .unwrap_or_else(|e| panic!("standard library parts: {}", e.message));
        for def in defs {
            interp.world.parts.insert(def.name.to_lowercase(), def);
        }
        interp.remember_first_stack();
        // MED-1, MED-2: what `import audioClip` and `import videoClip` need
        // of a sound or movie file; the rest is xTalk (stdlib/media.xt).
        interp.register_native("xtSoundKind", |args| {
            let bytes = args.first().map(|v| v.bytes()).unwrap_or_default();
            Ok(Value::from(crate::sound_file::kind(&bytes).unwrap_or("")))
        });
        interp.register_native("xtSoundAsWav", |args| {
            let bytes = args.first().map(|v| v.bytes()).unwrap_or_default();
            crate::sound_file::to_wav(&bytes)
                .map(Value::from)
                .map_err(XtError::new)
        });
        interp
    }

    /// The engine's own first stack starts with nothing to lose (IDE-4).
    fn remember_first_stack(&mut self) {
        for stack in self.world.stacks.clone() {
            self.remember_saved(stack);
        }
    }

    /// An engine without the standard library: only the core language and
    /// the native built-ins (reducibility, 5.2).
    pub fn bare() -> Self {
        let mut interp =
            Self::with_library(HashMap::new(), crate::objects::KindRegistry::default());
        interp.remember_first_stack();
        interp
    }

    fn with_library(
        library: HashMap<String, Rc<Handler>>,
        kinds: crate::objects::KindRegistry,
    ) -> Self {
        // The kinds come first (PRT-10), so the first stack has its
        // properties. Then one stack holding one background and one card.
        let mut world = World::default();
        world.kinds = kinds;
        let stack = world.create_stack("Untitled");
        if let Some(card) = world.first_card(stack) {
            world.show(card);
        }
        Interpreter {
            world,
            handlers: HashMap::new(),
            library,
            natives: HashMap::new(),
            foreign: HashMap::new(),
            codec: None,
            print_job: None,
            pictures: Default::default(),
            playing_since: HashMap::new(),
            replayed: Default::default(),
            shown_png: Default::default(),
            two_color: Default::default(),
            apart: Default::default(),
            kept_views: Default::default(),
            image_names: Default::default(),
            kept_lists: Default::default(),
            paint_preview: None,
            selected_paint: None,
            timers: Vec::new(),
            next_timer: 1,
            globals: HashMap::new(),
            environment_read: false,
            environment: Default::default(),
            environment_changed: Vec::new(),
            global_names: HashMap::new(),
            main_locals: HashMap::new(),
            loose_locals: HashSet::new(),
            script_warnings: Vec::new(),
            frames: Vec::new(),
            result: Value::default(),
            default_delims: chunk::Delims::default(),
            twelve_hour: true,
            idle_rate: 200,
            max_depth: MAX_DEPTH,
            turn_length: 0,
            turn_used: 0,
            stop_asked: false,
            debug: None,
            debug_wait: None,
            internet: Default::default(),
            interrupted: false,
            asks_interrupt: false,
            allow_interrupts: true,
            script_text_font: "Menlo".to_string(),
            script_text_size: "12".to_string(),
            menu_choice: None,
            menu_button: String::new(),
            topics: topics::Topics::default(),
            script_count: 0,
            passed_kept: None,
            script_colors: String::new(),
            snippets: String::new(),
            last_idle: Duration::ZERO,
            warned_props: HashSet::new(),
            to_place: Vec::new(),
            wanted_stack: None,
            reverting: None,
            stand_in_states: None,
            lock_screen: 0,
            busy_set: false,
            busy_shown: 0,
            busy_turn: 0,
            files: Vec::new(),
            default_folder: None,
            movie: None,
            call_wait: None,
            lock_messages: false,
            user_level: 6,
            granted: Vec::new(),
            probing: false,
            using: Vec::new(),
            copied: Vec::new(),
            clipboard_data: Array::new(),
            clip: Clip::default(),
            message_box: String::new(),
            front_scripts: Vec::new(),
            back_scripts: Vec::new(),
            tool: "browse tool".to_string(),
            held_keys: None,
            hints: HashMap::new(),
            drag: Drag::default(),
            part_files: HashMap::new(),
            fonts: fonts::Fonts::default(),
            saved_trees: HashMap::new(),
            // Seeded from the host's clock on the first `run`.
            rng: 0,
            century_cutoff: crate::datetime::CENTURY_CUTOFF,
            random_seed: None,
            waits: Vec::new(),
            pending_close: None,
            to_purge: Vec::new(),
            passed_out: None,
            last_event: None,
            mouse_loc: (0, 0),
            click_loc: (0, 0),
            click_stack: None,
            mouse_down: false,
            held_button: 0,
            modifiers: Modifiers::default(),
            keys_down: Vec::new(),
            screen_mouse_loc: (0, 0),
            mouse_over: None,
            mouse_clicked: false,
            edit_pressed: None,
            default_menubar: None,
            pseudo_fonts: Array::new(),
            undo_steps: Vec::new(),
            redo_steps: Vec::new(),
            click_char: None,
            mouse_char: None,
            focused: None,
            grabbed: None,
            selection: None,
            edited: HashMap::new(),
            selection_seq: 0,
            found: None,
            pending_effect: None,
            effect_rect: None,
            transition_rect: None,
            history: History::default(),
            error_locker: None,
            in_error_dialog: false,
            held_menus: HashMap::new(),
            starting_up: false,
            list_focus: None,
            transition: None,
            reply: None,
        }
    }

    /// Parse and compile source text. Handler definitions are remembered.
    /// Loose statements are queued to run on the next call to `run`.
    pub fn load(&mut self, src: &str) -> Result<(), XtError> {
        if self.is_paused() {
            return Err(XtError::new(
                "A script is paused: use debugDo in the Message Box, or Continue in the Debugger",
            ));
        }
        if !self.frames.is_empty() {
            return Err(XtError::new("A script is still running"));
        }
        let script = parse_script_with(src, &self.part_names())?;
        // Part definitions in loaded source are seen everywhere (PRT-1).
        let defs = self.build_parts(&script.parts, None)?;
        for def in defs {
            self.world.parts.insert(def.name.to_lowercase(), def);
        }
        // Backwards, so the first of two with the same name stays (HND-20).
        for def in script.handlers.iter().rev() {
            let mut handler = compile_handler(&def.name, &def.params, &def.body);
            handler.private = def.private;
            handler.keyed = def.keyed;
            self.handlers.insert(def.key(), Rc::new(handler));
        }
        self.check_duplicates(&script, "this script");
        for stmt in &script.main {
            if let StmtKind::Local(names) = &stmt.kind {
                self.loose_locals
                    .extend(names.iter().map(|(name, _)| name.to_lowercase()));
            }
        }
        if !script.main.is_empty() {
            let handler = compile_handler("<main>", &[], &script.main);
            let locals = std::mem::take(&mut self.main_locals);
            self.frames
                .push(Frame::new(Rc::new(handler), true, false, locals));
        }
        Ok(())
    }

    /// Run until the script finishes or waits.
    pub fn run(&mut self, host: &mut dyn Host) -> Result<Status, XtError> {
        if self.rng == 0 {
            self.rng = seed(host.now());
        }
        // Once before, for the scripts read since the last run, and once
        // after, for those this run read (`set the script`, `go stack`).
        self.send_script_warnings(host);
        let outcome = self.run_inner(host);
        self.send_script_warnings(host);
        if outcome.is_err() {
            self.abort();
            self.unlock_clipboard(host);
            // No handler is running now either: the locks and the cursor
            // end here (CUR-4), or a script that failed after `set the
            // cursor to watch` left it spinning until another script ran.
            self.drop_locks();
            self.free_cursor();
        }
        outcome
    }

    /// INT-1: have `run` stop with [`Status::Paused`] after this many
    /// instructions without a wait, so that a host that can do only one
    /// thing at a time (a web page) sees a key pressed meanwhile. 0, as at
    /// first, for never.
    pub fn set_turn(&mut self, instructions: u32) {
        self.turn_length = instructions;
    }

    /// The person asked to stop the running script: Command-period, or
    /// Control-period or Control-Break elsewhere (INT-2). If it may be
    /// stopped it ends at the next `run`, every handler of it, and no `try`
    /// catches that; what it asked the host is answered first. Answers
    /// whether it will. If the allowInterrupts is false, or a stack one of
    /// its handlers is in has cantAbort true, `the interrupt` becomes true
    /// instead (INT-3).
    pub fn interrupt(&mut self) -> bool {
        // A script parked on a modal stack ends with the stack.
        if self.debug_stop() {
            return true;
        }
        if self.frames.is_empty() || self.is_waiting_for_modal() {
            return false;
        }
        if !self.may_stop() {
            self.interrupted = true;
            return false;
        }
        self.stop_asked = true;
        true
    }

    /// May the person stop what is running (INT-3)?
    fn may_stop(&self) -> bool {
        let mut stacks = self
            .frames
            .iter()
            .filter(|f| !f.handler.trusted)
            .filter_map(|f| self.world.stack_of(f.me?));
        self.allow_interrupts && !stacks.any(|stack| self.is_true_prop(stack, "cantabort"))
    }

    /// After [`Status::Paused`]: does a key pressed now matter to the
    /// script? Not when it can't be stopped, unless it has asked for `the
    /// interrupt` (INT-3, maintainer, 2026-12-26), so such a script needn't
    /// wait for the host to look.
    pub fn heeds_interrupts(&self) -> bool {
        self.asks_interrupt || self.may_stop()
    }

    /// Run until the script finishes, asking the host to sleep during waits.
    /// This suits a host that answers everything at once. A host that
    /// answers `Later` must call `run` and `reply` itself instead.
    pub fn run_to_end(&mut self, host: &mut dyn Host) -> Result<(), XtError> {
        loop {
            match self.run(host)? {
                Status::Finished => return Ok(()),
                // Messages sent `in` some time keep the run going until
                // they have all been sent (TMR-2).
                Status::Sleeping(duration) | Status::Idle(duration) => host.sleep(duration),
                Status::Paused => {}
                Status::AtBreakpoint => {
                    self.set_debugging(false);
                    self.abort();
                    return Err(XtError::new(
                        "A script paused for the debugger, which run_to_end can't wait for; use run and debug_go",
                    ));
                }
                Status::Waiting => {
                    self.abort();
                    return Err(XtError::new(
                        "The host will answer later, but run_to_end can't wait for it; use run and reply",
                    ));
                }
            }
        }
    }

    /// Give the answer to a host call that was answered `Later` (HST-3).
    /// Then call `run` to carry on. It is an error to reply when nothing is
    /// waiting, to reply twice, or to give the wrong kind of reply.
    pub fn reply(&mut self, reply: HostReply) -> Result<(), XtError> {
        let Some((_, waiting)) = self.waits.last() else {
            return Err(XtError::new("Nothing is waiting for a reply"));
        };
        if self.reply.is_some() {
            return Err(XtError::new("A reply has already been given"));
        }
        if !waiting.accepts(&reply) {
            return Err(XtError::new(format!(
                "The script is waiting for {}",
                waiting.describe()
            )));
        }
        self.reply = Some(reply);
        Ok(())
    }

    /// Is the script waiting for a reply from the host?
    pub fn is_waiting(&self) -> bool {
        !self.waits.is_empty() && self.reply.is_none()
    }

    /// Is the script parked until a modal stack closes (WIN-11)? Then the
    /// host keeps taking events (clicks, menus, window actions) for it.
    pub fn is_waiting_for_modal(&self) -> bool {
        matches!(self.waits.last(), Some((depth, Waiting::Modal { .. })) if *depth == self.frames.len())
    }

    /// Is the running script paused in `wait ... with messages` (CTL-14)?
    /// Then events may run before it goes on, so a host that can should
    /// handle them meanwhile rather than sleep.
    pub fn is_waiting_with_messages(&self) -> bool {
        self.frames.last().is_some_and(|f| f.with_messages)
    }

    /// May an event from the host run now? Yes when nothing is running,
    /// when the only thing running is a script parked on a modal stack, or
    /// one paused in `wait ... with messages` (CTL-14).
    fn can_take_events(&self) -> bool {
        self.frames.is_empty()
            || self.is_waiting_for_modal()
            || self.is_paused()
            || self.frames.last().is_some_and(|f| f.with_messages)
    }

    /// Load and run source text from start to finish.
    pub fn run_source(&mut self, src: &str, host: &mut dyn Host) -> Result<(), XtError> {
        self.load(src)?;
        self.run_to_end(host)
    }

    /// The value of a variable of the loose statements (the prompt's
    /// variables), or a global. `None` if it was never set.
    pub fn variable(&self, name: &str) -> Option<Value> {
        let key = name.to_lowercase();
        self.main_locals
            .get(&key)
            .or_else(|| self.globals.get(&key))
            .cloned()
    }

    /// Set a variable of the loose statements, for a host that hands a
    /// script data, such as an array built from JSON (VAL-15). Refused
    /// while a script is running, because the loose statements' variables
    /// then belong to its running frame.
    pub fn set_variable(&mut self, name: &str, value: impl Into<Value>) -> Result<(), XtError> {
        if !self.frames.is_empty() {
            return Err(XtError::new("A script is still running"));
        }
        if is_constant(name) {
            return Err(XtError::new(format!(
                "{name} is a constant and can't be set"
            )));
        }
        self.main_locals.insert(name.to_lowercase(), value.into());
        Ok(())
    }

    /// Variables as (name, value) pairs, sorted by name. Loop counters are hidden.
    pub fn variables(&self) -> Vec<(String, String)> {
        let mut list: Vec<(String, String)> = self
            .main_locals
            .iter()
            .chain(self.globals.iter())
            .filter(|(name, _)| !name.starts_with(['#', '$']))
            .map(|(k, v)| (k.clone(), describe_value(v)))
            .collect();
        list.sort();
        list
    }

    // ----- the run loop ----------------------------------------------------

    fn run_inner(&mut self, host: &mut dyn Host) -> Result<Status, XtError> {
        self.turn_used = 0;
        if !self.environment_read {
            self.read_environment(host);
        }
        if self.stop_asked && !self.is_waiting() {
            self.stop_asked = false;
            self.abort();
        }
        loop {
            if !self.to_place.is_empty() {
                self.place_new_stacks(host);
            }
            // ENV-2: before anything that could start a program.
            if !self.environment_changed.is_empty() {
                self.tell_environment(host);
            }
            // DBG-2: one test for each instruction while debugging is off.
            if self.debug.is_some() && self.debug_turn()?.is_some() && self.is_paused() {
                match self.paused_turn(host)? {
                    Some(status) => return Ok(status),
                    None => continue,
                }
            }
            let (op, line) = match self.frames.last() {
                None => {
                    // A close request waits for its handlers to finish:
                    // passing `closeStackRequest` on lets the window close.
                    if let Some(stack) = self.pending_close.take() {
                        let passed = self.passed_out.take().as_deref() == Some("closestackrequest");
                        if passed {
                            self.close_window(stack);
                            continue;
                        }
                    }
                    // WIN-45: with every handler done, closed stacks whose
                    // destroyStack is true leave memory.
                    if !self.to_purge.is_empty() {
                        self.purge_closed_stacks();
                    }
                    // Whoever subscribes to what this script changed is told
                    // now (PUB-2), before anything else runs or is drawn.
                    if self.tell_next()? {
                        continue;
                    }
                    self.in_error_dialog = false;
                    (self.stop_asked, self.interrupted) = (false, false);
                    self.asks_interrupt = false;
                    // The locks end with the last handler, also while
                    // messages sent `in` some time are still to come.
                    if self.end_locks()? {
                        continue;
                    }
                    // CUR-1: with no handler running, the cursor is what
                    // the pointer is over again, unless it is locked.
                    self.free_cursor();
                    self.take_host_events(host);
                    // Then any message sent `in` some time that is due.
                    if let Some(i) = self.earliest_timer() {
                        let now = host.now();
                        if self.timers[i].due > now {
                            return Ok(Status::Idle(self.timers[i].due - now));
                        }
                        let timer = self.timers.remove(i);
                        if self.world.get(timer.target).is_some() {
                            self.send_timer(timer)?;
                        }
                        continue;
                    }
                    // IDL-1: `idle` to the current card while nothing runs,
                    // every idleRate milliseconds, and only if something on
                    // its message path handles it (no message flooding).
                    if let Some(wait) = self.idle_turn(host)? {
                        // Just sent: run its handler now.
                        if wait.is_zero() {
                            continue;
                        }
                        let until_timer = self
                            .earliest_timer()
                            .map(|i| self.timers[i].due.saturating_sub(host.now()));
                        return Ok(Status::Idle(until_timer.map_or(wait, |t| t.min(wait))));
                    }
                    // The host still expects events (SCK-2): look again soon.
                    if host.expects_events() {
                        return Ok(Status::Idle(host.event_pause()));
                    }
                    // An effect no card change used is dropped.
                    self.unlock_clipboard(host);
                    self.pending_effect = None;
                    return Ok(Status::Finished);
                }
                Some(frame) => match frame.handler.code.get(frame.pc) {
                    Some(op) => (op.clone(), frame.handler.lines[frame.pc]),
                    None => {
                        return Err(XtError::new("Internal error: ran off the end of a handler"));
                    }
                },
            };
            // Handlers in an object's script have their own line numbers, which
            // mean nothing to the source being run, so they get none.
            // So do the standard library's handlers.
            let attach_line = !self
                .frames
                .last()
                .is_some_and(|f| f.me.is_some() || f.handler.trusted || f.borrows);
            // Move on before running the op, so jumps and waits resume correctly.
            // A handler that goes on is no longer taking events (CTL-14).
            let frame = self.frame_mut();
            frame.pc += 1;
            frame.with_messages = false;
            let thrown = matches!(op, Op::Throw);
            match self.step(op, host) {
                Ok(Flow::Continue) => {
                    self.turn_used += 1;
                    if self.turn_used == self.turn_length {
                        return Ok(Status::Paused);
                    }
                }
                Ok(Flow::Sleep(duration)) => return Ok(Status::Sleeping(duration)),
                Ok(Flow::Wait) => return Ok(Status::Waiting),
                Err(err) => {
                    if self.try_catch(&err) || self.send_error_dialog(&err, thrown, host)? {
                        continue;
                    }
                    return Err(if attach_line {
                        err.with_line(line)
                    } else {
                        err
                    });
                }
            }
        }
    }

    /// Run one instruction. When it is about a control as it is on a card
    /// that isn't shown (`put field "Notes" of card 3`, OBJ-32), that card's
    /// texts are brought in for just this instruction.
    fn step(&mut self, op: Op, host: &mut dyn Host) -> Result<Flow, XtError> {
        let op = match self.named_by_variable(op) {
            Some(op) => op,
            None => return Ok(Flow::Continue),
        };
        if let Some(flow) = self.step_chunk_ref(&op, host)? {
            return Ok(flow);
        }
        let Some(card) = self.card_meant(&op) else {
            return self.step_op(op, host);
        };
        let shown = self.world.bring_in(card);
        let flow = self.step_op(op, host);
        if let Some(shown) = shown {
            self.world.bring_in(shown);
        }
        flow
    }

    /// Is the instruction about to run one that a host call answers? Then it
    /// has already taken its operands from the stack.
    fn resuming(&self) -> bool {
        let depth = self.frames.len();
        self.waits.last().is_some_and(|(d, _)| *d == depth)
    }

    /// PRP-15: `set the pProp of tField to 24`, with a property's name in
    /// the variable `pProp`, is about that property, as in OpenXTalk
    /// (observed in OXT-Beyond 9.7.1, 2026-12-26). A name that is a property
    /// of the engine's, or of the object's kind, is always that property.
    /// `None`: the variable is empty and there was nothing to do.
    fn named_by_variable(&mut self, op: Op) -> Option<Op> {
        let (name, depth) = match &op {
            Op::GetProp(n) | Op::SetObjProp(n) | Op::SetPropKey(n) => (n, 1),
            Op::GetPropKey(n) => (n, 2),
            _ => return Some(op),
        };
        if self.resuming() {
            return Some(op);
        }
        let (effective, word) = match name.strip_prefix("effective ") {
            Some(rest) => ("effective ", rest),
            None => ("", name.as_str()),
        };
        let Some(value) = self.lookup_var(&word.to_lowercase()) else {
            return Some(op);
        };
        let named = value.text().trim().to_lowercase();
        let stack = &self.frames.last()?.stack;
        let reference = stack.iter().rev().nth(depth - 1);
        let object = reference.and_then(|r| self.world.lookup_ref(r.text()).ok());
        let word = word.to_lowercase();
        if value.as_array().is_some()
            || object.is_some_and(|id| !self.world.is_custom_prop(id, &word))
            || crate::objects::property_names().contains(&word)
        {
            return Some(op);
        }
        if named.is_empty() {
            // Observed: setting it does nothing, with no error.
            let (operands, reads) = match op {
                Op::GetProp(_) => (1, true),
                Op::GetPropKey(_) => (2, true),
                Op::SetObjProp(_) => (2, false),
                _ => (3, false),
            };
            let stack = &mut self.frame_mut().stack;
            stack.truncate(stack.len().saturating_sub(operands));
            if reads {
                self.push(Value::default());
            }
            return None;
        }
        let name = format!("{effective}{named}");
        Some(match op {
            Op::GetProp(_) => Op::GetProp(name),
            Op::SetObjProp(_) => Op::SetObjProp(name),
            Op::GetPropKey(_) => Op::GetPropKey(name),
            _ => Op::SetPropKey(name),
        })
    }

    /// STY-11: a reference can name a chunk of a field, as in `put "char 1
    /// to 5 of" && the long id of field 1 into tRef`. The style properties
    /// of `tRef` are then the chunk's, and `select tRef` selects it.
    /// STY-12: `the textStyle["bold"] of` a chunk or an object is whether
    /// it has that one style. `None`: the instruction isn't about these.
    fn step_chunk_ref(&mut self, op: &Op, host: &mut dyn Host) -> Result<Option<Flow>, XtError> {
        let (name, depth) = match op {
            Op::GetProp(n) | Op::SetObjProp(n) | Op::SetPropKey(n) => (n.as_str(), 1),
            Op::GetPropKey(n) => (n.as_str(), 2),
            Op::SelectObjects(1) => ("", 1),
            _ => return Ok(None),
        };
        if self.resuming() {
            return Ok(None);
        }
        let (effective, plain) = match name.strip_prefix("effective ") {
            Some(rest) => (true, rest),
            None => (false, name),
        };
        let key = crate::objects::canonical_prop(&plain.to_lowercase());
        let stack = &self.frame_mut().stack;
        let Some(reference) = stack.iter().rev().nth(depth - 1) else {
            return Ok(None);
        };
        let reference = reference.text().to_string();
        let chunk = match chunk_reference(&reference) {
            Some((path, of)) => self
                .world
                .lookup_ref(of)
                .ok()
                .filter(|id| self.world.get(*id).map(|o| o.kind) == Some(ObjKind::Field))
                .map(|field| (field, path)),
            None => None,
        };
        let one_style = key == "textstyle" && matches!(op, Op::GetPropKey(_) | Op::SetPropKey(_));
        let Some((field, path)) = chunk else {
            if !one_style {
                return Ok(None);
            }
            return self.one_style_of_object(op, &reference, host).map(Some);
        };
        let text = self.world.get_prop(field, "text")?;
        let rand = self.next_random();
        let range = chunk::char_range(&text, &path, self.delims(), rand);
        if let Op::SelectObjects(_) = op {
            self.pop()?;
            let Some((a, b)) = range else {
                return Err(XtError::new(
                    "select: that chunk of the field does not exist",
                ));
            };
            self.select_text(field, a, b, None)?;
            return Ok(Some(Flow::Continue));
        }
        let keyed = matches!(op, Op::GetPropKey(_) | Op::SetPropKey(_));
        let styled = crate::styles::is_attribute(&key) || crate::styles::is_form(&key);
        if keyed && !one_style || !styled {
            // `the pProp of line 2 of field "List"`: not a style, so the
            // line's text names the object, as in `the rect of line 2 of
            // field "List"`.
            let named: String = match range {
                Some((a, b)) => text.chars().skip(a).take(b - a).collect(),
                None => String::new(),
            };
            let stack = &mut self.frame_mut().stack;
            let at = stack.len() - depth;
            stack[at] = Value::from(named);
            return self.step_op(op.clone(), host).map(Some);
        }
        let whole = matches!(
            path.last(),
            Some((ChunkKind::Line | ChunkKind::Paragraph, _))
        );
        let key = line_setting(whole, key);
        match op {
            Op::GetProp(_) => {
                self.pop()?;
                let key = if effective {
                    format!("effective {key}")
                } else {
                    key
                };
                let value = match range {
                    Some((a, b)) => self.chunk_prop(field, a, b, &key, host)?,
                    None => String::new(),
                };
                self.push(value);
            }
            Op::SetObjProp(_) => {
                self.pop()?;
                let value = self.pop()?;
                if let Some((a, b)) = range {
                    self.set_chunk_prop(field, a, b, &key, &value)?;
                }
            }
            Op::GetPropKey(_) => {
                let style = one_style_name(&self.pop()?)?;
                self.pop()?;
                let value = match range {
                    Some((a, b)) => self.effective_chunk_style(field, a, b, &key, host)?,
                    None => String::new(),
                };
                self.push(style_state(&value, &style));
            }
            _ => {
                self.pop()?;
                let style = one_style_name(&self.pop()?)?;
                let on = to_bool(&self.pop()?)?;
                let Some((a, b)) = range else {
                    return Ok(Some(Flow::Continue));
                };
                // Each run keeps its other styles. One with none of its own
                // starts from its field's.
                let runs = self.world.get(field).map(|o| o.styles.clone());
                let mut from = 0;
                for (count, _) in runs.unwrap_or_default().pieces(text.chars().count()) {
                    let (start, end) = (from.max(a), (from + count).min(b));
                    from += count;
                    if start < end {
                        let old = self.effective_chunk_style(field, start, end, &key, host)?;
                        let new = with_style(&old, &style, on);
                        self.world.set_chunk_style(field, start, end, &key, &new)?;
                    }
                }
            }
        }
        Ok(Some(Flow::Continue))
    }

    /// STY-12 for a whole object: its own textStyle gains or loses one
    /// style. Text in a field without a style of its own follows it.
    fn one_style_of_object(
        &mut self,
        op: &Op,
        reference: &str,
        host: &mut dyn Host,
    ) -> Result<Flow, XtError> {
        let id = self.world.lookup_ref(reference)?;
        let now = self.effective_prop(id, "textstyle", host)?;
        if let Op::GetPropKey(_) = op {
            let style = one_style_name(&self.pop()?)?;
            self.pop()?;
            self.push(style_state(&now, &style));
            return Ok(Flow::Continue);
        }
        let reference = self.pop_value()?;
        let style = one_style_name(&self.pop()?)?;
        let on = to_bool(&self.pop()?)?;
        self.push(with_style(&now, &style, on));
        self.push(reference);
        self.step_op(Op::SetObjProp("textstyle".to_string()), host)
    }

    /// A style property, or the htmlText and the like, of characters `a` to
    /// `b` of a field (STY-3, STY-4).
    fn chunk_prop(
        &self,
        field: ObjId,
        a: usize,
        b: usize,
        name: &str,
        host: &mut dyn Host,
    ) -> Result<String, XtError> {
        if crate::styles::is_form(name) {
            return self.world.form_of(field, name, Some((a, b)));
        }
        match name.strip_prefix("effective ") {
            Some(key) => self.effective_chunk_style(field, a, b, key, host),
            None => self.world.chunk_style(field, a, b, name),
        }
    }

    /// Set one (STY-3, STY-4).
    fn set_chunk_prop(
        &mut self,
        field: ObjId,
        a: usize,
        b: usize,
        name: &str,
        value: &str,
    ) -> Result<(), XtError> {
        if !crate::styles::is_form(name) {
            return self.world.set_chunk_style(field, a, b, name, value);
        }
        // The chunk's text and styles replaced by the html's.
        let text = self.world.get_prop(field, "text")?;
        let (piece, piece_runs) = crate::styles::from_form(name, value)?;
        let before: String = text.chars().take(a).collect();
        let after: String = text.chars().skip(b).collect();
        let runs = self
            .world
            .get(field)
            .map(|o| o.styles.clone())
            .unwrap_or_default();
        let joined = crate::styles::Runs::join(&[
            (&before, runs.slice(&text, 0, a)),
            (&piece, piece_runs),
            (&after, runs.slice(&text, b, usize::MAX)),
        ]);
        self.world
            .set_styled(field, &format!("{before}{piece}{after}"), joined)
    }

    /// The card named by the reference an instruction is about to use.
    fn card_meant(&self, op: &Op) -> Option<ObjId> {
        // How far down the reference can be: a chunk's numbers are above it.
        let depth = match op {
            Op::ObjValue
            | Op::ObjText
            | Op::GetProp(_)
            | Op::SetObjProp(_)
            | Op::PutObject(_)
            | Op::MeasureText
            | Op::Snapshot(_) => 1,
            Op::ChunkProp { steps, .. } | Op::SetChunkProp { steps, .. } => 1 + 2 * steps.len(),
            _ => return None,
        };
        let stack = &self.frames.last()?.stack;
        let reference = stack
            .iter()
            .rev()
            .take(depth)
            .find(|v| v.text().contains(" id "))?;
        self.world.card_of_ref(reference.text())
    }

    fn step_op(&mut self, op: Op, host: &mut dyn Host) -> Result<Flow, XtError> {
        // While a host call is outstanding, the op that made it is the one
        // that comes back here each time `run` is called (HST-2).
        if self
            .waits
            .last()
            .is_some_and(|(depth, _)| *depth == self.frames.len())
        {
            return self.resume_waiting(host);
        }
        if looks_at_clipboard(&op) {
            if let Some(flow) = self.look_at_clipboard(host) {
                return Ok(flow);
            }
        }
        // Keys a `click at` or `drag` held down come back up once its
        // handlers have returned to the script that clicked (EVT-7).
        if let Some((depth, saved)) = self.held_keys {
            if self.frames.len() <= depth {
                self.modifiers = saved;
                self.held_keys = None;
            }
        }
        match op {
            Op::Push(s) => self.push(s),
            Op::PushNothing => self.push(Value::nothing()),
            Op::Load(name) => {
                // The whole value, so an array survives `put a into b`.
                let v = self.read_value(&name);
                self.push(v);
            }
            Op::The(name) => match name.to_lowercase().as_str() {
                "result" => {
                    let v = self.result.clone();
                    self.push(v);
                }
                "itemdelimiter" => self.push(self.delims().item.clone()),
                "linedelimiter" => self.push(self.delims().line.clone()),
                "columndelimiter" => self.push(self.delims().column.clone()),
                "rowdelimiter" => self.push(self.delims().row.clone()),
                "twelvehourtime" => self.push(bool_text(self.twelve_hour)),
                // IDL-2: milliseconds; the idleTicks is the same in ticks
                // (sixtieths of a second), as in LiveCode.
                "idlerate" => self.push(self.idle_rate.to_string()),
                // INT-3
                "allowinterrupts" => self.push(bool_text(self.allow_interrupts)),
                "interrupt" => {
                    self.asks_interrupt = true;
                    self.push(bool_text(self.interrupted));
                }
                "centurycutoff" => self.push(self.century_cutoff.to_string()),
                // RND-3: where the random numbers have got to, as a 32-bit
                // number, as OpenXTalk's is.
                "randomseed" => self.push((self.rng as i32).to_string()),
                "scripttextfont" => self.push(self.script_text_font.clone()),
                "scripttextsize" => self.push(self.script_text_size.clone()),
                "xtsnippets" => self.push(self.all_snippets()),
                "xtscriptcolors" => {
                    // The standard set's text when none is chosen, so it
                    // can be a start for a set of one's own.
                    let text = match self.script_colors.as_str() {
                        "" => crate::script_colors::STANDARD.trim_end().to_string(),
                        chosen => chosen.to_string(),
                    };
                    self.push(text);
                }
                "idleticks" => self.push(((self.idle_rate * 60 + 500) / 1000).to_string()),
                // LOG-1: the handler `log` calls.
                "logmessage" => {
                    let v = self.hints.get("logmessage").cloned();
                    self.push(v.unwrap_or_else(|| "log".to_string()));
                }
                "lockscreen" => self.push(bool_text(self.lock_screen > 0)),
                "lockmessages" => self.push(bool_text(self.lock_messages)),
                "lockmoves" | "lockrecent" | "lockmenus" | "lockcolormap" | "lockclipboard"
                | "lockerrordialogs" => {
                    let v = self
                        .hints
                        .get(name.as_str())
                        .cloned()
                        .unwrap_or_else(|| "false".to_string());
                    self.push(v);
                }
                "tool" => {
                    let v = self.tool.clone();
                    self.push(v);
                }
                // FNT-5: every use, with its fonts or empty.
                "pseudofonts" => {
                    let v = Value::from(self.pseudo_fonts_view(true));
                    self.push(v);
                }
                // MNU-16: its long id, as in LiveCode.
                "defaultmenubar" => {
                    let group = self.default_menubar;
                    let v = group.and_then(|g| self.world.name_form(g, "long id"));
                    self.push(v.unwrap_or_default());
                }
                // SBK-7: until a script sets one, the bank the host plays
                // with; SBK-13: with no file, `internal`, never empty.
                "defaultsoundbank" => {
                    let set = self.hints.get("defaultsoundbank").cloned();
                    let found = || {
                        host.host_info("defaultSoundBank")
                            .filter(|b| !b.is_empty())
                            .unwrap_or_else(|| crate::foreign::INTERNAL_BANK.to_string())
                    };
                    self.push(set.filter(|b| !b.is_empty()).unwrap_or_else(found));
                }
                // ENV-6: what a script set, else the host's.
                "applicationpaths" => match self.hints.get("applicationpaths") {
                    Some(set) if !set.is_empty() => self.push(set.clone()),
                    _ => {
                        if let Some(flow) = self.system_fact("applicationpaths", None, host) {
                            return Ok(flow);
                        }
                    }
                },
                // The paint tools' settings (PNT-4) and the IDE's (SET-5),
                // remembered.
                "editbackground" => {
                    // With no stack, as HyperCard wrote it: this one (EDT-2).
                    let stack = self.world.current_stack;
                    self.push(boolean(stack.is_some_and(|s| self.edited.contains_key(&s))));
                }
                n if paint_setting(n).is_some() => {
                    let v = self.hints.get(n).cloned();
                    let first = paint_setting(n).map_or("", |s| s.1);
                    self.push(v.unwrap_or_else(|| first.to_string()));
                }
                // The kinds registered by an identifier (PRT-14), one a
                // line: libreXTalk's loaded extensions, as OpenXTalk lists
                // its widgets and libraries.
                // What the engine knows and holds (LST-1), one per line,
                // sorted, as an IDE's script editor and stack list read them.
                // The same of the running handler (LST-2), as OpenXTalk has
                // them: its parameters, its variables, the script locals it
                // sees, and, for `the variableNames`, its globals; a line
                // for each, by commas.
                "localnames" | "variablenames" => {
                    let lines = self.variable_names();
                    let count = if name == "localnames" { 3 } else { 4 };
                    self.push(lines[..count].join("\n"));
                }
                "constantnames" => {
                    let mut names = crate::names::constants().to_vec();
                    names.sort_unstable();
                    self.push(names.join("\n"));
                }
                "commandnames" | "functionnames" | "propertynames" => {
                    let mut names: Vec<String> = match name.as_str() {
                        "commandnames" => crate::names::commands()
                            .iter()
                            .copied()
                            .chain(crate::names::documented("command"))
                            .map(|n| n.to_lowercase())
                            .collect(),
                        "functionnames" => crate::names::builtin_functions()
                            .iter()
                            // Inner names (`long microseconds`) have a space.
                            .filter(|n| !n.contains(' '))
                            .chain(crate::names::engine_functions())
                            .chain(crate::parser::CALL_FORMS)
                            .copied()
                            .chain(crate::names::documented("function"))
                            .chain(NAMED_OBJECTS.iter().copied())
                            .map(|n| n.to_string())
                            // Their other names, as OXT-Beyond lists them (SYN-1).
                            .chain(crate::builtins::synonym_names().map(|(s, _)| s.to_string()))
                            .chain(self.native_functions())
                            // The library's own functions, leaving out its
                            // helpers (`xt...`, the Message Box's).
                            .chain(
                                self.library
                                    .iter()
                                    .filter(|(k, h)| k.starts_with("function ") && !h.private)
                                    .map(|(_, h)| h.name.clone())
                                    .filter(|n| {
                                        let l = n.to_lowercase();
                                        !l.starts_with("xt") && !l.starts_with("messagebox")
                                    }),
                            )
                            .collect(),
                        // LST-4: the player's too, and those said without an
                        // object, which the dictionary may have as functions.
                        _ => crate::names::properties()
                            .into_iter()
                            .chain(
                                crate::stdlib::scripted_parts()
                                    .into_iter()
                                    .filter(|p| p.name.eq_ignore_ascii_case("player"))
                                    .flat_map(|p| p.props.into_iter().map(|d| d.name)),
                            )
                            .chain(GLOBAL_PROPERTIES.iter().map(|n| n.to_string()))
                            .chain(crate::names::documented("property").map(str::to_string))
                            .collect(),
                    };
                    names.sort_by_key(|n| n.to_lowercase());
                    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
                    self.push(names.join("\n"));
                }
                // The global variables declared so far, by commas, as in
                // LiveCode.
                "globals" | "globalnames" => {
                    let mut names: Vec<&String> = self.global_names.values().collect();
                    names.sort_by_key(|n| n.to_lowercase());
                    let names: Vec<&str> = names.iter().map(|n| n.as_str()).collect();
                    self.push(names.join(","));
                }
                // Every stack in memory that is no other stack's substack,
                // in the order they were made or loaded.
                "mainstacks" => {
                    let names: Vec<String> = self
                        .world
                        .stacks
                        .iter()
                        .filter(|s| self.world.mainstack(**s) == **s)
                        .filter_map(|s| self.world.name_form(*s, "short name"))
                        .collect();
                    self.push(names.join("\n"));
                }
                // LST-3: the file of every stack in memory, a line for each,
                // substacks with their main stack's; empty for one never
                // saved, as OpenXTalk's dictionary describes.
                "stacks" => {
                    let files: Vec<String> = self
                        .world
                        .stacks
                        .iter()
                        .map(|s| self.world.mainstack(*s))
                        .map(|m| self.world.files.get(&m).cloned().unwrap_or_default())
                        .collect();
                    self.push(files.join("\n"));
                }
                // The open stacks' windows, front to back.
                "windows" => {
                    let names: Vec<String> = self
                        .world
                        .open
                        .iter()
                        .filter_map(|s| self.world.name_form(*s, "short name"))
                        .collect();
                    self.push(names.join("\n"));
                }
                // The group in use as the menu bar: the top stack's own,
                // else the default menubar (MNU-16); empty when there is
                // none.
                "menubar" => {
                    let own = self.world.top_stack().and_then(|s| {
                        let card = self.world.shown_card(s)?;
                        self.menubar_of(s, card)
                    });
                    let group = own.or(self
                        .default_menubar
                        .filter(|g| self.world.get(*g).is_some()));
                    let text = group
                        .and_then(|g| self.world.name_form(g, "long name"))
                        .unwrap_or_default();
                    self.push(text);
                }
                // PKG-11, PKG-16: the loaded packages are the libraries in
                // use that carry an `xtPackageId` (stdlib/packages.xt sets
                // it); the loadedExtensions also lists the part kinds.
                "loadedextensions" | "loadedpackages" => {
                    let mut ids: Vec<String> = self
                        .using
                        .iter()
                        .filter_map(|&s| self.world.get_prop(s, "xtpackageid").ok())
                        .filter(|id| !id.is_empty())
                        .collect();
                    if name == "loadedextensions" {
                        ids.extend(
                            self.world
                                .parts
                                .values()
                                .flat_map(|d| d.props.iter())
                                .filter(|p| p.name == "widgetkind" && !p.default.is_empty())
                                .map(|p| p.default.clone()),
                        );
                    }
                    // PLY-17: this extension's commands are ours where the
                    // system has the player, and scripts look for it here.
                    if name == "loadedextensions"
                        && host.host_info("midiPlayer").as_deref() == Some("AVMIDIPlayer")
                    {
                        ids.push("org.openxtalk.avmidiplay.paulmcclernan".to_string());
                    }
                    ids.sort();
                    ids.dedup();
                    self.push(ids.join("\n"));
                }
                // What dragged controls snap to (EDM-7).
                "grid" | "gridsize" => {
                    let first = if name == "grid" { "true" } else { "2" };
                    let v = self.hints.get(name.as_str()).cloned();
                    self.push(v.unwrap_or_else(|| first.to_string()));
                }
                // How the mouse selects in edit mode (EDM-4).
                "selectgroupedcontrols" | "selectionmode" => {
                    let first = if name == "selectionmode" {
                        "intersect"
                    } else {
                        "false"
                    };
                    let v = self.hints.get(name.as_str()).cloned();
                    self.push(v.unwrap_or_else(|| first.to_string()));
                }
                // Drag and drop (DRG-1).
                "dragdata" | "fulldragdata" => {
                    let v = Value::from(self.drag.data.clone());
                    self.push(v);
                }
                // The same by the system's names (DRG-7).
                "rawdragdata" => self.push(crate::clipboard::raw_names(&self.drag.data)),
                "acceptdrop" => self.push(bool_text(self.drag.accept)),
                "dragaction" => {
                    let v = self.drag.action.clone();
                    self.push(v);
                }
                "allowabledragactions" => {
                    let v = match self.drag.allowed.as_str() {
                        "" => "copy".to_string(),
                        allowed => allowed.to_string(),
                    };
                    self.push(v);
                }
                // DRG-4: the image dragged along, and how far to drag first.
                "dragimage" | "dragimageoffset" => {
                    let v = self.hints.get(name.as_str()).cloned();
                    self.push(v.unwrap_or_default());
                }
                "dragdelta" => {
                    let v = self.hints.get("dragdelta").cloned();
                    self.push(v.unwrap_or_else(|| "4".to_string()));
                }
                // DRG-5: `char 4 to 3 of field id 5 of ...`, an insertion
                // point, as `the selectedChunk` gives one.
                "dropchunk" => {
                    let field = self.drag.destination.and_then(|f| self.world.ref_string(f));
                    let v = match (self.drag.drop_at, field) {
                        (Some(at), Some(field)) => format!("char {} to {at} of {field}", at + 1),
                        _ => String::new(),
                    };
                    self.push(v);
                }
                "dragsource" | "dragdestination" => {
                    let id = if name == "dragsource" {
                        self.drag.source
                    } else {
                        self.drag.destination
                    };
                    let v = id
                        .and_then(|i| self.world.ref_string(i))
                        .unwrap_or_default();
                    self.push(v);
                }
                // UI hints with no effect here yet, remembered (SET-3).
                // SND-2: the sound playing, or `done`.
                "sound" => {
                    let s = host.sound();
                    let playing = s != "done";
                    self.push(s);
                    // SND-11: a script that asks while a sound plays gives
                    // the host a moment, so a loop waiting for it to end
                    // (`repeat while the sound is not "done"`, as the
                    // maintainer's Monty Python Sounds 1 does) sees it end:
                    // the page starts sounds, and hears they've ended,
                    // only between the engine's runs.
                    if playing {
                        return Ok(Flow::Sleep(SOUND_POLL));
                    }
                }
                // PLY-12: `the movie` (`the movies`, MetaCard and LiveCode
                // 1.0): the videoClip playing, or `done`.
                "movie" | "movies" => {
                    let s = host.sound();
                    let v = match &self.movie {
                        Some(m) if s != "done" && s.eq_ignore_ascii_case(m) => m.clone(),
                        _ => "done".to_string(),
                    };
                    let playing = v != "done";
                    self.push(v);
                    // SND-11, as for `the sound`.
                    if playing {
                        return Ok(Flow::Sleep(SOUND_POLL));
                    }
                }
                // The default folder and what it holds (FLD-1, FLD-2).
                // `the folder` and `the directory`: OXT's synonyms (its
                // Dictionary, checked 2026-12-16).
                "defaultfolder" | "directory" | "folder" => {
                    let v = self.default_folder(host);
                    self.push(v);
                }
                "files" | "folders" | "detailedfiles" | "detailedfolders" => {
                    let path = self.default_folder(host);
                    let folders = name.ends_with("folders");
                    let detailed = name.starts_with("detailed");
                    if let Some(flow) = self.list_folder(&path, folders, detailed, host)? {
                        return Ok(flow);
                    }
                }
                // The open files and processes, one per line (STR-1, STR-3).
                "openfiles" => {
                    let names: Vec<&str> = self.files.iter().map(|f| f.name.as_str()).collect();
                    self.push(names.join("\n"));
                }
                "openprocesses" => {
                    let list = self.process_list(ProcessRequest::List, host);
                    self.push(list);
                }
                word if system_word(word).is_some() => {
                    if let Some(flow) = self.system_fact(word, None, host) {
                        return Ok(flow);
                    }
                }
                // The open sockets, one per line (SCK-1).
                "opensockets" => {
                    if let Some(flow) = self.open_sockets(host)? {
                        return Ok(flow);
                    }
                }
                // How long a read waits, in milliseconds (SCK-1).
                "sockettimeoutinterval" => {
                    let v = self
                        .hints
                        .get("sockettimeoutinterval")
                        .cloned()
                        .unwrap_or_else(|| "10000".to_string());
                    self.push(v);
                }
                // Sent with each web request (URL-14).
                word @ ("httpheaders" | "sslcertificates") => {
                    let v = self.hints.get(word).cloned();
                    self.push(v.unwrap_or_default());
                }
                "cursor" | "lockcursor" => {
                    let v = self.hints.get(name.as_str()).cloned().unwrap_or_else(|| {
                        if name == "cursor" {
                            "arrow".to_string()
                        } else {
                            "false".to_string()
                        }
                    });
                    self.push(v);
                }
                "frontscripts" | "backscripts" => {
                    let scripts = if name == "frontscripts" {
                        &self.front_scripts
                    } else {
                        &self.back_scripts
                    };
                    let ids: Vec<String> = scripts
                        .iter()
                        .rev()
                        .filter_map(|s| self.world.name_form(*s, "long id"))
                        .collect();
                    self.push(ids.join("\n"));
                }
                "clipboard" => {
                    // What `paste` would put on the card (CPY-3), or text
                    // (CPY-4), as in LiveCode.
                    self.push(if !self.copied.is_empty() {
                        "objects"
                    } else if !self.clipboard_text().is_empty() {
                        "text"
                    } else if self.clipboard_data.get("image").is_some() {
                        "image"
                    } else {
                        "empty"
                    });
                }
                "messagebox" => {
                    let v = self.message_box.clone();
                    self.push(v);
                }
                "rawclipboarddata" => {
                    self.require_clipboard_lock()?;
                    let mut all = Array::new();
                    for (name, data) in &self.clip.raw {
                        all.set(name, Value::from(data.clone()));
                    }
                    self.push(all);
                }
                "clipboarddata" | "fullclipboarddata" => {
                    let v = Value::from(self.clipboard_data.clone());
                    self.push(v);
                }
                "breakpoints" | "debugcontext" | "tracestack" | "tracereturn" | "traceabort" => {
                    let v = self.debug_property(name.as_str());
                    self.push(v);
                }
                "executioncontexts" => {
                    let contexts = self.execution_contexts();
                    self.push(contexts);
                }
                "stacksinuse" => {
                    let names: Vec<String> = self
                        .using
                        .iter()
                        .map(|s| self.world.get_prop(*s, "name").unwrap_or_default())
                        .collect();
                    self.push(names.join("\n"));
                }
                "fontfilesinuse" => self.push(self.font_files_in_use()),
                "userlevel" => {
                    let v = self.effective_level(host);
                    self.push(v.to_string());
                }
                // Where the pointer is and was clicked (EVT-2).
                "mouseloc" => self.push(format!("{},{}", self.mouse_loc.0, self.mouse_loc.1)),
                "mouseh" => self.push(self.mouse_loc.0.to_string()),
                "mousev" => self.push(self.mouse_loc.1.to_string()),
                "clickloc" => self.push(format!("{},{}", self.click_loc.0, self.click_loc.1)),
                "clickh" => self.push(self.click_loc.0.to_string()),
                "clickv" => self.push(self.click_loc.1.to_string()),
                "mouse" => self.push(if self.mouse_down { "down" } else { "up" }),
                // The modifier keys (KEY-4): down or up.
                "shiftkey" | "optionkey" | "altkey" | "commandkey" | "controlkey"
                | "capslockkey" => {
                    let m = &self.modifiers;
                    let down = match name.as_str() {
                        "shiftkey" => m.shift,
                        "optionkey" | "altkey" => m.option,
                        "commandkey" => m.command,
                        "controlkey" => m.control,
                        _ => m.caps_lock,
                    };
                    self.push(if down { "down" } else { "up" });
                }
                "keysdown" => {
                    let codes: Vec<String> = self.keys_down.iter().map(u32::to_string).collect();
                    self.push(codes.join(","));
                }
                // The pointer on the screen, and what is under it (EVT-4).
                "menubutton" | "menuobject" => self.push(self.menu_button.clone()),
                "screenmouseloc" => self.push(format!(
                    "{},{}",
                    self.screen_mouse_loc.0, self.screen_mouse_loc.1
                )),
                "mousecontrol" => {
                    let v = self
                        .mouse_over
                        .filter(|id| {
                            self.world
                                .get(*id)
                                .is_some_and(|o| crate::objects::is_control(o.kind))
                        })
                        .and_then(|id| self.world.ref_string(id))
                        .unwrap_or_default();
                    self.push(v);
                }
                "mousestack" => {
                    let v = self
                        .mouse_over
                        .and_then(|id| self.world.stack_of(id))
                        .map(|s| self.world.get_prop(s, "name").unwrap_or_default())
                        .unwrap_or_default();
                    self.push(v);
                }
                // EVT-14: the long name of the stack last clicked in, as
                // OpenXTalk's dictionary describes; empty before any click.
                "clickstack" => {
                    let v = self
                        .click_stack
                        .and_then(|s| self.world.name_form(s, "long name"))
                        .unwrap_or_default();
                    self.push(v);
                }
                "mouseclick" => {
                    let v = std::mem::take(&mut self.mouse_clicked);
                    self.push(bool_text(v));
                }
                // Where the last click landed in a field's text (EVT-5).
                "clickline" | "clicktext" | "clickchunk" | "clickcharchunk" | "clickfield"
                | "clickchar" => {
                    let v = self.describe_click(&name["click".len()..]);
                    self.push(v);
                }
                // EVT-20: the control with the focus, else the field with
                // the text selection, else the current card, as in OpenXTalk.
                "focusedobject" => {
                    let alive = |id: ObjId| self.world.get(id).is_some();
                    let v = self
                        .focused
                        .filter(|f| alive(*f))
                        .or(self.selection.map(|(f, _, _)| f).filter(|f| alive(*f)))
                        .or(self.world.current_card)
                        .and_then(|id| self.world.name_form(id, "long id"))
                        .unwrap_or_default();
                    self.push(v);
                }
                // EVT-19: the same, where the pointer is now.
                "mouseline" | "mousetext" | "mousechunk" | "mousecharchunk" | "mousechar" => {
                    let v = self.describe_char_at(self.mouse_char, &name["mouse".len()..]);
                    self.push(v);
                }
                "selectedtext" | "selectedchunk" | "selectedline" | "selectedfield" => {
                    let what = &name["selected".len()..];
                    // A list field's chosen lines, when no text is selected
                    // (LFD-3).
                    let listed = match (self.selection, self.list_focus) {
                        (None, Some(field)) => self.list_selection(field, what),
                        _ => None,
                    };
                    let v = listed.unwrap_or_else(|| self.describe_range(self.selection, what));
                    self.push(v);
                }
                // SEL-19: the image the select tool or the lasso chose
                // something in, as OpenXTalk's dictionary describes.
                "selectedimage" => {
                    let image = self.selected_image();
                    let text = image.map(|id| format!("image {}", self.world.number_of(id)));
                    self.push(text.unwrap_or_default());
                }
                // SEL-8: one reference a line.
                "selectedobject" | "selectedobjects" => {
                    let refs: Vec<String> = self
                        .world
                        .selected
                        .iter()
                        .filter_map(|id| self.world.ref_string(*id))
                        .collect();
                    self.push(refs.join("\n"));
                }
                // SEL-21: where the text selected, or found, begins.
                "selectedloc" | "foundloc" => {
                    let range = match name.as_str() {
                        "selectedloc" => self.selection,
                        _ => self.found,
                    };
                    let Some((field, at, _)) = range else {
                        self.push("");
                        return Ok(Flow::Continue);
                    };
                    let mut control = self.view_of(field, false, &look_of(host))?;
                    if let Value::Array(a) = &mut control {
                        Rc::make_mut(a).set("measurechar", Value::from(at.to_string()));
                    }
                    match host.measure(&control) {
                        Pending::Ready(place) => {
                            let value = self.char_place(field, at, place);
                            self.push(value);
                        }
                        Pending::Later => {
                            return Ok(self.wait_for(Waiting::CharPlace { field, at }))
                        }
                    }
                }
                // EVT-26: a picture of the one pixel under the pointer, which
                // is empty when the pointer isn't on the card.
                "mousecolor" => {
                    let (x, y) = self.mouse_loc;
                    let card = self.world.current_card.ok_or_else(object_gone)?;
                    let stack = self.world.stack_of(card).ok_or_else(object_gone)?;
                    let size = self.stack_size(stack)?;
                    let side = |s: &str| s.parse::<f64>().unwrap_or(0.0);
                    let [w, h] = [side(&size[0]), side(&size[1])];
                    if x < 0 || y < 0 || x as f64 >= w || y as f64 >= h {
                        self.push("");
                        return Ok(Flow::Continue);
                    }
                    let rect = format!("{x},{y},{},{}", x + 1, y + 1);
                    let request = self.snapshot_request(card, &rect, "", true, &look_of(host))?;
                    match host.snapshot(&request) {
                        Pending::Ready(png) => {
                            let value = self.first_pixel(&png?)?;
                            self.push(value);
                        }
                        Pending::Later => return Ok(self.wait_for(Waiting::MouseColor)),
                    }
                }
                "foundtext" | "foundchunk" | "foundline" | "foundfield" => {
                    let what = &name["found".len()..];
                    let v = self.describe_range(self.found, what);
                    self.push(v);
                }
                "numberformat" => {
                    let v = self.frame_mut().number_format.pattern().to_string();
                    self.push(v);
                }
                "casesensitive" => {
                    let v = self.frame_mut().text_rules.case_sensitive;
                    self.push(bool_text(v));
                }
                "convertoctals" => {
                    let v = self.frame_mut().text_rules.octals;
                    self.push(bool_text(v));
                }
                "usesystemdate" => {
                    let v = self.frame_mut().text_rules.system_date;
                    self.push(bool_text(v));
                }
                "wholematches" => {
                    let v = self.frame_mut().text_rules.whole_matches;
                    self.push(bool_text(v));
                }
                // The build's own version and name (VER-1, VER-2); a script
                // in a stack with a compatibleVersion sees that (VER-4).
                "version" => {
                    let v = self.compatible_version().unwrap_or_else(own_version);
                    self.push(v);
                }
                "xionversion" => self.push(own_version()),
                // VER-5: HyperCard's 8-digit form of the same version.
                "longversion" => {
                    let v = self.compatible_version().unwrap_or_else(own_version);
                    self.push(long_version(&v));
                }
                "xionname" => self.push("libreXTalk"),
                "platform" => self.push(platform()),
                "processor" => self.push(processor()),
                "environment" => {
                    let v = host.environment();
                    self.push(v);
                }
                // SYS-1: the system's own error number for the host's last
                // file request, as MetaCard and OpenXTalk have it.
                "syserror" => {
                    let v = host.sys_error();
                    self.push(Value::from(v.to_string()));
                }
                "screenrects" | "workingscreenrects" => {
                    let v = host.screen_rects(name.starts_with("working"));
                    self.push(v);
                }
                // WIN-34: where windows go, as MetaCard and LiveCode name
                // it: what a script set, or the main screen's working area.
                "windowboundingrect" => {
                    let v = match self.hints.get("windowboundingrect") {
                        Some(set) => set.clone(),
                        None => {
                            let working = host.screen_rects(true);
                            working.lines().next().unwrap_or_default().to_string()
                        }
                    };
                    self.push(v);
                }
                // WIN-31: each screen's, and the main screen's.
                // The main screen's color (SCN-1), as LiveCode reports it.
                "screendepth" => self.push(host.screen_depth().to_string()),
                "screencolors" => {
                    let depth = host.screen_depth().min(63);
                    self.push((1u64 << depth).to_string());
                }
                "screentype" => {
                    let kind = match host.screen_depth() {
                        0 => "",
                        1 => "StaticGray",
                        2..=8 => "PseudoColor",
                        9..=16 => "TrueColor",
                        _ => "DirectColor",
                    };
                    self.push(kind.to_string());
                }
                "screenname" => self.push(host.screen_name()),
                "screenvendor" => self.push(host.screen_vendor()),
                "screenpixelscales" => {
                    let v = host.screen_pixel_scales();
                    self.push(v);
                }
                "screenpixelscale" => {
                    let all = host.screen_pixel_scales();
                    self.push(all.lines().next().unwrap_or_default().to_string());
                }
                "screenrect" | "workingscreenrect" => {
                    let all = host.screen_rects(name.starts_with("working"));
                    self.push(all.lines().next().unwrap_or_default().to_string());
                }
                // The main screen's center (WIN-4).
                "screenloc" => {
                    let all = host.screen_rects(false);
                    let sides: Vec<i64> = all
                        .lines()
                        .next()
                        .unwrap_or_default()
                        .split(',')
                        .filter_map(|n| n.trim().parse().ok())
                        .collect();
                    self.push(match sides[..] {
                        [l, t, r, b] => format!("{},{}", (l + r) / 2, (t + b) / 2),
                        _ => String::new(),
                    });
                }
                "colornames" => self.push(crate::color::names()),
                "pendingmessages" => {
                    let v = self.pending_messages(host.now());
                    self.push(v);
                }
                "recentcards" | "recentnames" | "backlist" => {
                    let v = self.recent_cards(&name, None);
                    self.push(v);
                }
                // The objects moving without waiting (MOV-2): those with a
                // step of the standard library's move still to come.
                "movingcontrols" => {
                    let mut ids: Vec<String> = Vec::new();
                    for t in &self.timers {
                        if t.message.eq_ignore_ascii_case("xtMoveStep") {
                            if let Some(id) = self.world.name_form(t.target, "long id") {
                                if !ids.contains(&id) {
                                    ids.push(id);
                                }
                            }
                        }
                    }
                    self.push(ids.join("\n"));
                }
                "menus" => {
                    // The menus of the topStack's menubar, one per line.
                    let names: Vec<String> = self
                        .menu_buttons()
                        .into_iter()
                        .map(|b| self.world.get_prop(b, "name").unwrap_or_default())
                        .collect();
                    self.push(names.join("\n"));
                }
                "topstack" => {
                    let top = self.world.top_stack();
                    let text = top.map(|s| self.world.stack_text(s));
                    self.push(text.unwrap_or_default());
                }
                "defaultstack" => {
                    let stack = self.world.current_stack;
                    let text = stack.map(|s| self.world.stack_text(s));
                    self.push(text.unwrap_or_default());
                }
                "openstacks" => {
                    // Their names, one per line, front to back, as in LiveCode.
                    let names: Vec<String> = self
                        .world
                        .open
                        .iter()
                        .map(|s| self.world.get_prop(*s, "name").unwrap_or_default())
                        .collect();
                    self.push(names.join("\n"));
                }
                _ => return Err(XtError::new(format!("Unknown property 'the {name}'"))),
            },
            Op::SetProp(name) => {
                let value = self.pop_value()?;
                let base = self
                    .frames
                    .last()
                    .and_then(|f| f.me)
                    .or(self.world.current_card);
                let key = handler_key(&name, Some(PropHandler::Set));
                let found = match base {
                    Some(start) => self.find_handler(start, &key, None),
                    None => self.loose_or_library(&key),
                };
                if let Some(word) = delimiter_word(&name) {
                    // DLM-1: any text but empty, as the itemDelimiter.
                    let v = value.into_text();
                    if v.is_empty() {
                        return Err(XtError::new(format!("The {word} can't be empty")));
                    }
                    match name.as_str() {
                        "itemdelimiter" => self.frame_mut().delims.item = v,
                        "linedelimiter" => self.frame_mut().delims.line = v,
                        "columndelimiter" => self.frame_mut().delims.column = v,
                        _ => self.frame_mut().delims.row = v,
                    }
                } else if name == "userlevel" {
                    self.set_user_level(value.text(), host)?;
                } else if name == "defaultstack" {
                    // By name, or any reference (WIN-14).
                    let text = value.text().trim();
                    let is_stack =
                        |id: &ObjId| self.world.get(*id).map(|o| o.kind) == Some(ObjKind::Stack);
                    let stack = self
                        .world
                        .first_named(&self.world.stacks, text)
                        .or_else(|| self.world.lookup_ref(text).ok().filter(is_stack))
                        .ok_or_else(|| XtError::new(format!("There is no stack \"{text}\"")))?;
                    self.world.set_default(stack);
                } else if name == "acceptdrop" {
                    // The same as setting the dragAction (DRG-3).
                    self.drag.accept = to_bool(value.text())?;
                    if self.drag.accept && matches!(self.drag.action.as_str(), "" | "none") {
                        self.drag.action = self.drag.first_action().to_string();
                    }
                } else if name == "dragaction" {
                    let v = value.text().trim().to_lowercase();
                    if !matches!(v.as_str(), "copy" | "move" | "link" | "none") {
                        return Err(XtError::new(format!(
                            "The dragAction is copy, move, link, or none, not \"{v}\""
                        )));
                    }
                    self.drag.accept = v != "none";
                    self.drag.action = v;
                } else if name == "allowabledragactions" {
                    let list = value.text().to_lowercase().replace([' ', '\n'], "");
                    if let Some(other) = list
                        .split(',')
                        .find(|a| !matches!(*a, "copy" | "move" | "link" | "none" | ""))
                    {
                        return Err(XtError::new(format!(
                            "The allowableDragActions are copy, move, and link, not \"{other}\""
                        )));
                    }
                    self.drag.allowed = list;
                    self.drag.action = self.drag.first_action().to_string();
                } else if name == "dragdelta" {
                    let n = value.text().trim().to_string();
                    if n.parse::<u32>().map_or(true, |n| n == 0) {
                        return Err(XtError::new(format!(
                            "The dragDelta is a number of pixels, 1 or more, not \"{n}\""
                        )));
                    }
                    self.hints.insert(name.clone(), n);
                } else if name == "dragimage" || name == "dragimageoffset" {
                    self.hints
                        .insert(name.clone(), value.text().trim().to_string());
                } else if name == "rawclipboarddata" {
                    self.require_clipboard_lock()?;
                    if !value.text().is_empty() || value.is_array() {
                        return Err(XtError::new(
                            "The rawClipboardData can only be set to empty, or one key at a time",
                        ));
                    }
                    self.empty_clipboard();
                    self.clipboard_changed(host);
                } else if name == "fullclipboarddata"
                    && value.text().is_empty()
                    && !value.is_array()
                {
                    self.empty_clipboard();
                    self.clipboard_changed(host);
                } else if name == "clipboarddata" || name == "fullclipboarddata" {
                    // A whole array, or text for its `text` (CPY-4).
                    match value {
                        Value::Array(a) => {
                            self.empty_clipboard();
                            self.clipboard_data = (*a).clone();
                            self.clipboard_changed(host);
                        }
                        other => self.set_clipboard("text", other, host)?,
                    }
                } else if name == "rawdragdata" {
                    if !value.text().is_empty() || value.is_array() {
                        return Err(XtError::new(
                            "The rawDragData can only be set to empty, or one key at a time",
                        ));
                    }
                    self.drag.data = Array::new();
                } else if (name == "fulldragdata" || name == "dragdata")
                    && value.text().is_empty()
                    && !value.is_array()
                {
                    self.drag.data = Array::new();
                } else if name == "dragdata" || name == "fulldragdata" {
                    self.drag.data = match value {
                        Value::Array(a) => (*a).clone(),
                        other => {
                            let mut a = Array::new();
                            a.set("text", other);
                            a
                        }
                    };
                } else if matches!(
                    name.as_str(),
                    "breakpoints" | "debugcontext" | "tracestack" | "tracereturn" | "traceabort"
                ) {
                    self.set_debug_property(&name, value.text())?;
                } else if name == "sockettimeoutinterval" {
                    let ms = value.text().trim();
                    if ms.parse::<f64>().map_or(true, |n| n < 0.0) {
                        return Err(XtError::new(format!(
                            "the socketTimeoutInterval is milliseconds, not \"{ms}\""
                        )));
                    }
                    self.hints.insert(name.clone(), ms.to_string());
                } else if name == "httpheaders" || name == "sslcertificates" {
                    self.hints.insert(name.clone(), value.text().to_string());
                } else if name == "cursor" || name == "lockcursor" {
                    // CUR-2: each time, the ball turns a little.
                    if name == "cursor" {
                        let cursor = value.text().trim().to_lowercase();
                        if cursor == "busy" {
                            self.busy_turn = (self.busy_turn + 1) % 8;
                            self.busy_set = true;
                        } else if !cursor.is_empty()
                            && cursor.parse::<i64>().is_err()
                            && !CURSOR_NAMES.contains(&cursor.as_str())
                            && self.warned_props.insert(format!("cursor {cursor}"))
                        {
                            // CUR-7: silence would look like a cursor that
                            // can't be set at all.
                            self.warn(
                                format!(
                                    "There is no cursor \"{cursor}\": use {}, busy, or the id of an image",
                                    CURSOR_NAMES.join(", ")
                                ),
                                host,
                            );
                        }
                    }
                    // DRG-11: during a drag it stays, though the handler
                    // that set it ends. Empty: the action's cursor again.
                    if name == "cursor" {
                        let set = Some(value.text().trim().to_string());
                        let set = set.filter(|c| !c.is_empty());
                        if self.drag.destination.is_some() {
                            self.drag.cursor_here = set;
                        } else if self.drag.source.is_some() {
                            self.drag.cursor = set;
                        }
                    }
                    self.hints
                        .insert(name.clone(), value.text().trim().to_string());
                } else if name == "logmessage" {
                    self.hints
                        .insert(name.clone(), value.text().trim().to_string());
                } else if name == "lockmessages"
                    || matches!(
                        name.as_str(),
                        "lockscreen"
                            | "lockmoves"
                            | "lockrecent"
                            | "lockmenus"
                            | "lockcolormap"
                            | "lockclipboard"
                            | "lockerrordialogs"
                    )
                {
                    // LCK-1, LCK-2: true or false.
                    let on = match value.text().trim().to_lowercase().as_str() {
                        "true" => true,
                        "false" => false,
                        other => {
                            return Err(XtError::new(format!(
                                "The {name} is true or false, not \"{other}\""
                            )))
                        }
                    };
                    if name == "lockscreen" {
                        // LCK-3: as `lock screen` and `unlock screen`.
                        self.screen_lock(on);
                    } else {
                        self.set_lock(&name["lock".len()..], on, host)?;
                    }
                } else if name == "tool" {
                    self.choose_tool(value.text(), host)?;
                } else if name == "pseudofonts" {
                    // FNT-5: an array of uses and their fonts; empty for
                    // the system's own for each.
                    let mut fonts = Array::new();
                    if let Some(given) = value.as_array() {
                        for (key, v) in given.iter() {
                            fonts.set(pseudo_font_use(key)?, Value::from(v.text().trim()));
                        }
                    } else if !value.text().trim().is_empty() {
                        return Err(XtError::new(
                            "The pseudoFonts is an array: set the pseudoFonts[\"Menu\"] to a list of fonts",
                        ));
                    }
                    self.pseudo_fonts = fonts;
                } else if name == "defaultmenubar" {
                    // MNU-16: a group, or empty for none.
                    let text = value.text().trim().to_string();
                    self.default_menubar = if text.is_empty() {
                        None
                    } else {
                        // MNU-35: a group's name alone, as MetaCard's IDE
                        // gives it, names a group of the current stack or
                        // of any other.
                        let group = match self.world.lookup_ref(&text) {
                            Ok(group) => group,
                            Err(e) => self.group_named(&text).ok_or(e)?,
                        };
                        let kind = self.world.get(group).map(|o| o.kind);
                        if !kind.is_some_and(crate::objects::is_group) {
                            return Err(XtError::new(format!(
                                "The defaultMenubar must be a group, not \"{text}\""
                            )));
                        }
                        Some(group)
                    };
                } else if let Some((written, _, check)) = paint_setting(&name) {
                    let v = value.text().trim().to_string();
                    let v = check_paint_setting(written, check, &v)?;
                    if name == "recursionlimit" {
                        let depth = v.parse().unwrap_or(usize::MAX) / DEPTH_BYTES;
                        self.max_depth = depth.clamp(*DEPTHS.start(), *DEPTHS.end());
                    }
                    if name == "editbackground" {
                        if let Some(stack) = self.world.current_stack {
                            self.edit_background(stack, &v)?;
                        }
                    // SET-6: checked, and then kept true, as in OXT.
                    } else if name != "usermodify" {
                        self.hints.insert(name.clone(), v);
                    }
                } else if name == "windowboundingrect" {
                    // WIN-34: four whole numbers, or empty for the screen's
                    // working area again.
                    let text = value.text().trim().to_string();
                    if text.is_empty() {
                        self.hints.remove("windowboundingrect");
                    } else {
                        let numbers: Vec<i64> = text
                            .split(',')
                            .filter_map(|n| n.trim().parse::<f64>().ok())
                            .map(|n| n.round() as i64)
                            .collect();
                        if numbers.len() != 4 || text.split(',').count() != 4 {
                            return Err(XtError::new(format!(
                                "The windowBoundingRect is a rectangle, like 0,25,1024,768, not \"{text}\""
                            )));
                        }
                        let rect: Vec<String> = numbers.iter().map(i64::to_string).collect();
                        self.hints.insert(name.clone(), rect.join(","));
                    }
                } else if name == "gridsize" {
                    let size = value.text().trim().parse::<u32>().ok();
                    let size = size.filter(|n| *n > 0).ok_or_else(|| {
                        XtError::new(format!(
                            "The gridSize is a whole number above 0, not \"{}\"",
                            value.text()
                        ))
                    })?;
                    self.hints.insert(name.clone(), size.to_string());
                } else if matches!(
                    name.as_str(),
                    "grid" | "selectgroupedcontrols" | "selectionmode"
                ) {
                    let choices = if name == "selectionmode" {
                        ["intersect", "surround"]
                    } else {
                        ["true", "false"]
                    };
                    let new = value.text().trim().to_lowercase();
                    if !choices.contains(&new.as_str()) {
                        return Err(XtError::new(format!(
                            "The {name} is {} or {}, not \"{new}\"",
                            choices[0], choices[1]
                        )));
                    }
                    self.hints.insert(name.clone(), new);
                } else if matches!(
                    name.as_str(),
                    "casesensitive" | "wholematches" | "convertoctals" | "usesystemdate"
                ) {
                    let on = match value.text().trim().to_lowercase().as_str() {
                        "true" => true,
                        "false" => false,
                        other => {
                            return Err(XtError::new(format!(
                                "The {name} is true or false, not \"{other}\""
                            )))
                        }
                    };
                    let rules = &mut self.frame_mut().text_rules;
                    match name.as_str() {
                        "casesensitive" => rules.case_sensitive = on,
                        "wholematches" => rules.whole_matches = on,
                        "convertoctals" => rules.octals = on,
                        _ => rules.system_date = on,
                    }
                } else if name == "defaultfolder" || name == "directory" || name == "folder" {
                    // FLD-1: only to a folder that is there; otherwise `the
                    // result` says so and it stays as it was, as in
                    // LiveCode.
                    let path = self.resolve_path(value.text().trim(), host);
                    self.require_url("file", &path, host)?;
                    // FLD-4: `..` and `.` worked out first, so `set the folder
                    // to ".."` gives the parent's own path, also in hosts
                    // whose file stores don't know `..` (the web page's).
                    let path = normal_path(&path).unwrap_or(path);
                    match host.path_exists(&path, true) {
                        Pending::Ready(there) => self.set_default_folder(path, there),
                        Pending::Later => return Ok(self.wait_for(Waiting::DefaultFolder { path })),
                    }
                } else if name == "numberformat" {
                    self.frame_mut().number_format = NumberFormat::parse(value.text().trim())?;
                } else if name == "scripttextfont" {
                    self.script_text_font = value.text().trim().to_string();
                    self.script_text_changed()?;
                } else if name == "scripttextsize" {
                    self.script_text_size = script_text_size(value.text())?;
                    self.script_text_changed()?;
                } else if name == "xtsnippets" {
                    crate::completion::parse_snippets(value.text())?;
                    self.snippets = value.text().trim().to_string();
                } else if name == "xtscriptcolors" {
                    crate::script_colors::ColorSet::parse(value.text())?;
                    self.script_colors = value.text().trim().to_string();
                } else if name == "randomseed" || name == "centurycutoff" {
                    let n = to_number(value.text())
                        .ok()
                        .filter(|n| n.fract() == 0.0 && n.abs() < 9e15)
                        .ok_or_else(|| {
                            XtError::new(format!(
                                "The {name} is a whole number, not \"{}\"",
                                value.text()
                            ))
                        })? as i64;
                    if name == "centurycutoff" {
                        self.century_cutoff = n;
                    } else {
                        // Spread over 64 bits, so that seeds near each other
                        // begin unlike each other; never 0, which stays 0.
                        self.rng = splitmix(n as u64).max(1);
                    }
                } else if name == "idlerate" || name == "idleticks" {
                    let n: f64 = value.text().trim().parse().map_err(|_| {
                        XtError::new(format!("The {name} is a number, not \"{}\"", value.text()))
                    })?;
                    let ms = if name == "idleticks" {
                        n * 1000.0 / 60.0
                    } else {
                        n
                    };
                    // At least 1 ms between idles, so they can't take every turn.
                    self.idle_rate = ms.round().max(1.0) as u64;
                } else if name == "allowinterrupts" {
                    self.allow_interrupts = match value.text().trim().to_lowercase().as_str() {
                        "true" => true,
                        "false" => false,
                        other => {
                            return Err(XtError::new(format!(
                                "The allowInterrupts is true or false, not \"{other}\""
                            )))
                        }
                    };
                } else if name == "twelvehourtime" {
                    self.twelve_hour = match value.text().trim().to_lowercase().as_str() {
                        "true" => true,
                        "false" => false,
                        other => {
                            return Err(XtError::new(format!(
                                "The twelveHourTime is true or false, not \"{other}\""
                            )))
                        }
                    };
                } else if let Some((owner, handler)) = found {
                    // `set the NAME to v` with no object: a `setProp NAME`
                    // handler on the message path or in the standard
                    // library takes it (PRP-7).
                    let call = PropCall {
                        obj: None,
                        prop: name.clone(),
                        key: None,
                        kind: PropHandler::Set,
                        value,
                    };
                    self.push_prop_frame(handler, owner, call)?;
                } else {
                    return Err(XtError::new(format!(
                        "Can't set 'the {name}': only the itemDelimiter can be set so far"
                    )));
                }
            }
            Op::Chunk { kind, shape } => {
                let selector = self.pop_selector(shape)?;
                let text = self.pop()?;
                let rand = self.next_random();
                let (out, warning) = chunk::read(&text, kind, self.delims(), &selector, rand);
                if let Some(message) = warning {
                    self.warn(message, host);
                }
                self.push(out);
            }
            Op::ChunkProp { name, steps } => {
                let name = chunk_setting(&steps, name);
                let value = match self.field_chunk(&steps, &name)? {
                    Some((field, a, b)) => self.chunk_prop(field, a, b, &name, host)?,
                    None => String::new(),
                };
                self.push(value);
            }
            Op::SetChunkProp { name, steps } => {
                let name = chunk_setting(&steps, name);
                let chunk = self.field_chunk(&steps, &name)?;
                let value = self.pop()?;
                if let Some((field, a, b)) = chunk {
                    self.set_chunk_prop(field, a, b, &name, &value)?;
                }
            }
            Op::Count(kind) => {
                let text = self.pop()?;
                let n = chunk::count(&text, kind, self.delims());
                self.push(Value::typed(n.to_string(), Kind::Integer));
            }
            Op::PutChunk {
                name,
                steps,
                placement,
            } => {
                // The last step's operands are on top of the stack.
                let mut selectors = Vec::with_capacity(steps.len());
                for (_, shape) in steps.iter().rev() {
                    selectors.push(self.pop_selector(*shape)?);
                }
                selectors.reverse();
                let value = self.pop()?;
                let base = self.stored(&name);
                let rand = self.next_random();
                let path: Vec<(ChunkKind, Selector)> =
                    steps.iter().map(|(kind, _)| *kind).zip(selectors).collect();
                let updated = chunk::put(&base, &path, placement, &value, self.delims(), rand)?;
                self.write_var(&name, updated);
            }
            Op::Store(name) => {
                let v = self.pop_value()?;
                self.write_var(&name, v);
            }
            Op::StoreBefore(name) => {
                let v = self.pop()?;
                let old = self.stored(&name);
                self.write_var(&name, format!("{v}{old}"));
            }
            Op::StoreAfter(name) => {
                let v = self.pop()?;
                let old = self.stored(&name);
                self.write_var(&name, format!("{old}{v}"));
            }
            Op::LoadElement { name, depth } => {
                let keys = self.pop_keys(depth)?;
                if keys.is_empty() {
                    // A name known to be a variable: what an arithmetic
                    // command changes (OPR-7), or one that a line above puts
                    // something into (VAL-20). Never set, it is empty.
                    let value = self
                        .lookup_var(&name.to_lowercase())
                        .or_else(|| constant(&name).map(Value::from));
                    self.push(value.unwrap_or_default());
                } else {
                    let base = self.read_value(&name);
                    let found = element_at(&base, &keys).cloned().unwrap_or_default();
                    self.push(found);
                }
            }
            Op::StoreElement {
                name,
                depth,
                placement,
            } => {
                let keys = self.pop_keys(depth)?;
                let value = self.pop_value()?;
                // Take the value out of the variable, so the array has one
                // owner and `Rc::make_mut` changes it in place, not a copy.
                let mut current = self.take_var(&name);
                store_at(&mut current, &keys, value, placement);
                self.write_var(&name, current);
            }
            Op::DeleteVar { name, depth } => {
                let keys = self.pop_keys(depth)?;
                if keys.is_empty() {
                    self.take_var(&name);
                } else if self.lookup_var(&name.to_lowercase()).is_some() {
                    let mut current = self.take_var(&name);
                    remove_at(&mut current, &keys);
                    self.write_var(&name, current);
                }
            }
            Op::MakeArray { count } => {
                let mut pairs = Vec::with_capacity(count);
                for _ in 0..count {
                    let value = self.pop_value()?;
                    let key = self.pop()?;
                    pairs.push((key, value));
                }
                let mut array = Array::new();
                for (key, value) in pairs.into_iter().rev() {
                    array.set(&key, value);
                }
                // `{...}` is a dictionary, even with keys 1 to n (ARR-15).
                array.set_mark(Mark::Dictionary);
                self.push(array);
            }
            Op::ElementOf(shape) => {
                let sel = self.pop_selector(shape)?;
                let value = self.pop_value()?;
                let empty = Array::new();
                let array = value.as_array().unwrap_or(&empty);
                let n = array.len();
                let (a, b) = self.position_span(&sel, n);
                // A position that isn't there gives empty, as a chunk does;
                // a range gives a sequence (ARR-17).
                let got = if matches!(shape, SelShape::Range) {
                    let items = (a.max(1)..=b.min(n as i64))
                        .filter_map(|p| array.at_position(p as usize).cloned());
                    let mut list = Array::from_list(items);
                    list.set_mark(Mark::Sequence);
                    Value::from(list)
                } else {
                    usize::try_from(a)
                        .ok()
                        .and_then(|p| array.at_position(p))
                        .cloned()
                        .unwrap_or_default()
                };
                self.push(got);
            }
            Op::PutElement {
                shape,
                placement,
                var,
            } => {
                let sel = self.pop_selector(shape)?;
                let mut array = self.take_list(var.as_deref())?;
                let value = self.pop_value()?;
                let (a, b) = self.position_span(&sel, array.len());
                // After the last element of an empty list is its start.
                let empty_end =
                    placement == Placement::After && array.is_empty() && (a, b) == (0, 0);
                let done = if empty_end {
                    array.splice(1, 0, Some(value))
                } else if a < 1 || b < a {
                    Err("There is no element in that position to put into".to_string())
                } else {
                    let (a, b) = (a as usize, b as usize);
                    match placement {
                        Placement::Into => array.splice(a, b, Some(value)),
                        Placement::Before => array.splice(a, a - 1, Some(value)),
                        Placement::After => array.splice(b + 1, b, Some(value)),
                    }
                };
                // Back where it was, changed or not, before any error.
                self.give_list(var.as_deref(), array);
                done.map_err(XtError::new)?;
            }
            Op::DeleteElement { shape, var } => {
                let sel = self.pop_selector(shape)?;
                let mut array = self.take_list(var.as_deref())?;
                let n = array.len();
                let (a, b) = self.position_span(&sel, n);
                let b = b.min(n as i64);
                // Deleting what isn't there changes nothing.
                let done = if a >= 1 && b >= a {
                    array.splice(a as usize, b as usize, None)
                } else {
                    Ok(())
                };
                self.give_list(var.as_deref(), array);
                done.map_err(XtError::new)?;
            }
            Op::MakeList { count } => {
                let mut items = Vec::with_capacity(count);
                for _ in 0..count {
                    items.push(self.pop_value()?);
                }
                items.reverse();
                // `[...]` is a sequence (ARR-15).
                let mut array = Array::from_list(items);
                array.set_mark(Mark::Sequence);
                self.push(array);
            }
            Op::Split { secondary, as_set } => {
                let second = if secondary { Some(self.pop()?) } else { None };
                let primary = self.pop()?;
                let text = self.pop()?;
                let mut array = split_text(&text, &primary, second.as_deref())?;
                // `as set` (ARR-12): the pieces become keys, each `true`.
                if as_set {
                    let mut set = Array::new();
                    for (_, piece) in array.iter() {
                        set.set(piece.text(), Value::from("true"));
                    }
                    array = set;
                }
                self.push(array);
            }
            Op::SplitTable { column } => {
                let text = self.pop()?;
                let kind = if column {
                    ChunkKind::Column
                } else {
                    ChunkKind::Row
                };
                let pieces = chunk::pieces(&text, kind, self.delims());
                self.push(Array::from_list(pieces.into_iter().map(Value::from)));
            }
            Op::CombineTable { column } => {
                let value = self.pop_value()?;
                let combined = match value.as_array() {
                    Some(array) => Value::from(combine_table(array, column, self.delims())?),
                    None => value,
                };
                self.push(combined);
            }
            Op::Combine { secondary } => {
                let second = if secondary { Some(self.pop()?) } else { None };
                let primary = self.pop()?;
                let value = self.pop_value()?;
                let combined = match value.as_array() {
                    Some(array) => Value::from(combine_array(array, &primary, second.as_deref())?),
                    None => value,
                };
                self.push(combined);
            }
            Op::Subscribe { with_message } => {
                let message = match with_message {
                    true => Some(self.pop()?),
                    false => None,
                };
                let topics = self.pop()?;
                let who = self.pop()?;
                let who = self.world.lookup_ref(&who)?;
                let around = topics::Around {
                    tool: &self.tool,
                    scripts: self.script_count,
                    text: self.selection,
                };
                for topic in topics.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                    match &message {
                        Some(m) => self.topics.subscribe(who, topic, m, &self.world, &around),
                        None => self.topics.unsubscribe(who, topic),
                    }
                }
            }
            Op::PopupButton => {
                let at = self.pop()?;
                let text = self.pop()?;
                let button = self.world.lookup_ref(&text)?;
                if self.world.get(button).map(|o| o.kind) != Some(ObjKind::Button) {
                    return Err(XtError::new("Only a button or a stack can be a popup menu"));
                }
                let at = match at.trim() {
                    "" => None,
                    point => {
                        let mut n = point.split(',').map(|n| n.trim().parse::<f64>().ok());
                        match (n.next().flatten(), n.next().flatten(), n.next()) {
                            (Some(x), Some(y), None) => Some((x, y)),
                            _ => {
                                return Err(XtError::new(format!(
                                    "A menu opens at a point, such as 40,60, not \"{point}\""
                                )))
                            }
                        }
                    }
                };
                let items = menu_view(&self.world.get_prop(button, "text")?);
                let card = self.current_card_or_err()?;
                let name = |id| self.world.ref_string(id).unwrap_or_default();
                host.open_menu(&name(button), &items, &name(card), at);
            }
            Op::Publish => {
                let value = self.pop_value()?;
                let topic = self.pop()?;
                let topic = topic.trim();
                if topics::ENGINE_TOPICS
                    .iter()
                    .any(|t| t.eq_ignore_ascii_case(topic))
                {
                    return Err(XtError::new(format!(
                        "The engine publishes \"{topic}\" itself: use another name"
                    )));
                }
                self.topics.publish(topic, value);
            }
            Op::SetStackMode(mode) => {
                let text = self.pop()?;
                let id = self.world.lookup_ref(&text)?;
                let stack = self
                    .world
                    .stack_of(id)
                    .filter(|_| {
                        matches!(
                            self.world.get(id).map(|o| o.kind),
                            Some(ObjKind::Stack | ObjKind::Card)
                        )
                    })
                    .ok_or_else(|| {
                        XtError::new("Only a stack (or one of its cards) can have a mode")
                    })?;
                self.world.set_mode(stack, &mode);
                // Known before the menu's own opening messages run (MNU-31).
                if crate::objects::is_menu_mode(&mode) {
                    self.menu_button = self.world.get_prop(stack, "xtmenubutton")?;
                }
                self.push(text);
            }
            Op::WaitModal => {
                // After `modal stack ...` has opened it: park this script
                // until the modal stack closes (WIN-11).
                if host.shows_windows() {
                    if let Some(stack) = self.world.current_stack {
                        if waits_to_close(self.world.mode_of(stack)) {
                            return Ok(self.wait_for(Waiting::Modal { stack }));
                        }
                    }
                }
            }
            Op::PlaceMenu => {
                self.result = Value::default();
                self.menu_choice = None;
                if let Some(stack) = self.world.current_stack {
                    self.send_message(stack, "xtPlaceMenu", true)?;
                }
            }
            Op::CloseStack => {
                let text = self.pop()?;
                let id = self.world.lookup_ref(&text)?;
                if self.world.get(id).map(|o| o.kind) != Some(ObjKind::Stack) {
                    return Err(XtError::new("Only a stack can be closed"));
                }
                self.close_window(id);
            }
            Op::Menu(op) => self.menu_op(op)?,
            Op::ClickAt(keys) => {
                let loc = self.pop()?;
                let at = point_of(&loc, "click at")?;
                self.click_at(at, &keys)?;
            }
            Op::Drag(keys) => {
                let to = self.pop()?;
                let from = self.pop()?;
                let from = point_of(&from, "drag from")?;
                let to = point_of(&to, "drag to")?;
                self.drag(from, to, &keys, host)?;
            }
            Op::Warn(message) => self.warn(message, host),
            Op::MenuThere { has_item, negate } => {
                let item = if has_item { Some(self.pop()?) } else { None };
                let name = self.pop()?;
                // Only the menubar's menus count, not any button (MNU-19).
                let menu = self.world.first_named(&self.menu_buttons(), &name);
                let found = match (menu, item) {
                    (Some(m), Some(i)) => self.menu_line_any(m, &i).is_ok(),
                    (found, None) => found.is_some(),
                    (None, Some(_)) => false,
                };
                self.push(bool_text(found != negate));
            }
            Op::MenuText => {
                let name = self.pop()?;
                let menu = self.menu_named(&name)?;
                let text = self.world.get_prop(menu, "text")?;
                self.push(text);
            }
            Op::ToJson { pretty } => {
                let value = self.pop_value()?;
                let layout = if pretty {
                    json::Layout::Prettified
                } else {
                    json::Layout::Minified
                };
                self.push(json::to_json(&value, layout, None));
            }
            Op::Keys => {
                let value = self.pop_value()?;
                let keys: Vec<&str> = value
                    .as_array()
                    .map(|a| a.keys().collect())
                    .unwrap_or_default();
                self.push(keys.join("\n"));
            }
            Op::ElementCount => {
                let value = self.pop_value()?;
                let n = value.as_array().map_or(0, |a| a.len());
                self.push(Value::typed(n.to_string(), Kind::Integer));
            }
            Op::PathScript { front, insert } => {
                let text = self.pop()?;
                let id = self.world.lookup_ref(&text)?;
                let scripts = if front {
                    &mut self.front_scripts
                } else {
                    &mut self.back_scripts
                };
                scripts.retain(|s| *s != id);
                if insert {
                    scripts.push(id);
                }
            }
            Op::EditGroup { has_target, start } => {
                let group = if has_target {
                    let text = self.pop()?;
                    let id = self.world.lookup_ref(&text)?;
                    if !self
                        .world
                        .get(id)
                        .is_some_and(|o| crate::objects::is_group(o.kind))
                    {
                        return Err(XtError::new("Only a group or a background can be edited"));
                    }
                    Some(id)
                } else {
                    None
                };
                let stack = match group {
                    Some(g) => self.world.stack_of(g),
                    None => self.world.current_stack,
                };
                if let Some(stack) = stack {
                    if start {
                        self.edited.insert(stack, group);
                        self.drop_unseen_selection(stack);
                    } else {
                        self.edited.remove(&stack);
                    }
                }
            }
            // DBG-3: the run loop pauses before it while debugging.
            Op::Breakpoint => {}
            Op::UsingStack { start } => {
                let text = self.pop()?;
                let id = self.world.lookup_ref(&text)?;
                if self.world.get(id).map(|o| o.kind) != Some(ObjKind::Stack) {
                    return Err(XtError::new("start using needs a stack"));
                }
                let was = self.using.contains(&id);
                self.using.retain(|s| *s != id);
                // `libraryStack` and `releaseStack`, as LiveCode sends.
                if start {
                    self.using.push(id);
                    if !was {
                        self.send_message(id, "libraryStack", true)?;
                    }
                } else if was {
                    self.send_message(id, "releaseStack", true)?;
                }
            }
            Op::Choose(tool) => self.choose_tool(&tool, host)?,
            Op::ChooseValue => {
                // "browse", "browse tool", "Pointer": the words before `tool`.
                let name = self.pop()?.trim().to_lowercase();
                let name = name
                    .strip_suffix(" tool")
                    .unwrap_or(&name)
                    .trim()
                    .to_string();
                self.choose_tool(&format!("{name} tool"), host)?;
            }
            Op::StartStop { start } => {
                let text = self.pop()?;
                let id = self.world.lookup_ref(&text)?;
                if !self.world.is_part(id, "player") {
                    return Err(XtError::new(format!(
                        "Only a player can be started or stopped, not {}",
                        self.world.name_form(id, "name").unwrap_or_default()
                    )));
                }
                self.world
                    .set_prop(id, "paused", if start { "false" } else { "true" })?;
                // playStarted or playStopped, as LiveCode sends (PRT-11).
                let message = if start { "playStarted" } else { "playStopped" };
                self.send_message(id, message, true)?;
            }
            Op::UsingFile { start } => {
                let path = self.pop()?;
                let path = path.trim().to_string();
                if !start {
                    self.stop_using(&path);
                } else {
                    // A path, or a `file:` url (PRT-7).
                    let url = if path.to_lowercase().starts_with("file:") {
                        path.clone()
                    } else {
                        format!("file:{path}")
                    };
                    let url = self.resolve_url(&url, host)?;
                    let (scheme, file) = url_parts(&url)?;
                    self.require_url(scheme, file, host)?;
                    match host.read_url(&url) {
                        Pending::Ready(read) => self.finish_using(&path, read?)?,
                        Pending::Later => return Ok(self.wait_for(Waiting::UsingFile { path })),
                    }
                }
            }
            Op::UsingFont { start, globally } => {
                let path = self.pop()?;
                let path = path.trim().to_string();
                let url = match path.to_lowercase().starts_with("file:") {
                    true => path,
                    false => format!("file:{path}"),
                };
                let url = self.resolve_url(&url, host)?;
                let (scheme, file) = url_parts(&url)?;
                let path = file.to_string();
                if !start {
                    self.stop_font(&path);
                } else {
                    self.require_url(scheme, file, host)?;
                    if globally {
                        self.warn(
                            "The font is loaded for this program only: libreXTalk can't give one to other programs".into(),
                            host,
                        );
                    }
                    match host.read_url(&url) {
                        Pending::Ready(read) => self.finish_font(path, read),
                        Pending::Later => return Ok(self.wait_for(Waiting::UsingFont { path })),
                    }
                }
            }
            Op::TheKey(name) => {
                let key = self.pop()?;
                let data = if name.eq_ignore_ascii_case("rawclipboarddata") {
                    self.require_clipboard_lock()?;
                    let mut kinds = self.clip.raw.iter();
                    let found = kinds.find(|(n, _)| n.eq_ignore_ascii_case(&key));
                    let v = found.map(|(_, data)| Value::from(data.clone()));
                    self.push(v.unwrap_or_default());
                    return Ok(Flow::Continue);
                } else if name.eq_ignore_ascii_case("pseudofonts") {
                    let found = self.pseudo_fonts.get(pseudo_font_use(&key)?).cloned();
                    self.push(found.unwrap_or_default());
                    return Ok(Flow::Continue);
                } else if is_drag_data(&name) {
                    &self.drag.data
                } else if name.eq_ignore_ascii_case("rawdragdata") {
                    // Either system's name for it finds it.
                    let mut raw = crate::clipboard::raw_names(&self.drag.data);
                    let wanted = crate::clipboard::mime_name(&key);
                    let v = raw.remove(&wanted.to_lowercase()).unwrap_or_default();
                    self.push(v);
                    return Ok(Flow::Continue);
                } else if is_clipboard_data(&name) {
                    &self.clipboard_data
                } else {
                    return Err(XtError::new(format!("the {name} has no keys")));
                };
                // CPY-14: `unicode` is the text, as UTF-16.
                let v = match (key.to_lowercase().as_str(), data.get("text")) {
                    ("unicode", Some(text)) => {
                        Value::from(crate::base64::text_encode(text.text(), "utf-16")?)
                    }
                    (key, _) => data.get(key).cloned().unwrap_or_default(),
                };
                self.push(v);
            }
            Op::SetTheKey(name) => {
                let mut key = self.pop()?;
                let mut value = self.pop_value()?;
                if key.eq_ignore_ascii_case("unicode")
                    && (is_clipboard_data(&name) || is_drag_data(&name))
                    && !matches!(value, Value::Array(_))
                {
                    key = "text".to_string();
                    value = Value::from(crate::base64::text_decode(&value.bytes(), "utf-16")?);
                }
                if name.eq_ignore_ascii_case("clipboarddata") {
                    self.set_clipboard(&key, value, host)?;
                } else if name.eq_ignore_ascii_case("fullclipboarddata") {
                    // Beside the kinds there (CPY-6).
                    self.copied.clear();
                    self.clipboard_data.set(&key.to_lowercase(), value);
                    self.clipboard_changed(host);
                } else if name.eq_ignore_ascii_case("rawclipboarddata") {
                    self.require_clipboard_lock()?;
                    if !self.clip.ours {
                        return Err(XtError::new(
                            "Empty the clipboard first: set the rawClipboardData to empty",
                        ));
                    }
                    self.clip.raw.retain(|(n, _)| !n.eq_ignore_ascii_case(&key));
                    self.clip.raw.push((key, value.bytes().into_owned()));
                    self.clipboard_data = crate::clipboard::by_kind(&self.clip.raw);
                    self.clipboard_changed(host);
                } else if is_drag_data(&name) {
                    self.drag.data.set(&key.to_lowercase(), value);
                } else if name.eq_ignore_ascii_case("rawdragdata") {
                    let short = crate::clipboard::short_kinds(&key, &value);
                    for (kind, value) in short.iter() {
                        self.drag.data.set(kind, value.clone());
                    }
                } else if name.eq_ignore_ascii_case("pseudofonts") {
                    let fonts = Value::from(value.text().trim());
                    self.pseudo_fonts.set(pseudo_font_use(&key)?, fonts);
                } else {
                    return Err(XtError::new(format!("the {name} has no keys")));
                }
            }
            Op::GetPropKey(name) => {
                let key = self.pop()?;
                let text = self.pop()?;
                let id = self.world.lookup_ref(&text)?;
                // A getProp handler for the set answers (PRP-11).
                if let Some((owner, handler)) = self.prop_handler(id, &name, PropHandler::Get) {
                    let call = PropCall {
                        obj: Some(id),
                        prop: crate::objects::canonical_prop(&name),
                        key: Some(key),
                        kind: PropHandler::Get,
                        value: Value::default(),
                    };
                    self.push_prop_frame(handler, owner, call)?;
                    return Ok(Flow::Continue);
                }
                // PRP-16: `the customKeys["uSet"]` is that set's; with an
                // empty key, that of the properties in none.
                let sets = crate::objects::canonical_prop(&name.to_lowercase());
                if matches!(sets.as_str(), "customkeys" | "customproperties") {
                    let values = if key.trim().is_empty() {
                        self.world.custom_properties_in_no_set(id)?
                    } else {
                        self.world.prop_set(id, key.trim())
                    };
                    self.push(if sets == "customkeys" {
                        let keys: Vec<&str> = values.keys().collect();
                        Value::from(keys.join("\n"))
                    } else {
                        Value::from(values)
                    });
                    return Ok(Flow::Continue);
                }
                let v = match self.world.get_prop_value(id, &name)? {
                    Value::Array(a) => a.get(&key).cloned().unwrap_or_default(),
                    _ => Value::default(),
                };
                self.push(v);
            }
            Op::SetPropKey(name) => {
                let text = self.pop()?;
                let key = self.pop()?;
                let value = self.pop_value()?;
                let id = self.world.lookup_ref(&text)?;
                // A setProp handler for the set decides (PRP-11).
                if let Some((owner, handler)) = self.prop_handler(id, &name, PropHandler::Set) {
                    let call = PropCall {
                        obj: Some(id),
                        prop: crate::objects::canonical_prop(&name),
                        key: Some(key),
                        kind: PropHandler::Set,
                        value,
                    };
                    self.push_prop_frame(handler, owner, call)?;
                    return Ok(Flow::Continue);
                }
                // PRP-16: `set the customProperties["uSet"]` and customKeys.
                let sets = crate::objects::canonical_prop(&name.to_lowercase());
                if sets == "customkeys" {
                    let keys: Vec<String> = value.text().lines().map(str::to_string).collect();
                    self.world.set_keys_of(id, key.trim(), &keys, None)?;
                    return Ok(Flow::Continue);
                }
                if sets == "customproperties" {
                    let given = match &value {
                        Value::Array(a) => (**a).clone(),
                        v if v.text().is_empty() => Array::new(),
                        _ => {
                            return Err(XtError::new(
                                "The customProperties of an object can only be set to an array",
                            ))
                        }
                    };
                    let keys: Vec<String> = given.keys().map(str::to_string).collect();
                    self.world
                        .set_keys_of(id, key.trim(), &keys, Some(&given))?;
                    return Ok(Flow::Continue);
                }
                if self.world.makes_set(id, &name) {
                    let mut set = self.world.prop_set(id, &name);
                    set.set(&key, value);
                    self.world.store_set(id, &name, set)?;
                    return Ok(Flow::Continue);
                }
                let mut array = match self.world.get_prop_value(id, &name)? {
                    Value::Array(a) => (*a).clone(),
                    _ => Array::new(),
                };
                array.set(&key, value);
                self.world.set_prop_value(id, &name, Value::from(array))?;
            }
            Op::Socket {
                kind,
                has_until,
                has_count,
                has_message,
            } => {
                if let Some(flow) = self.socket_op(kind, has_until, has_count, has_message, host)? {
                    return Ok(flow);
                }
            }
            Op::Stream(op) => {
                if let Some(flow) = self.stream_op(op, host)? {
                    return Ok(flow);
                }
            }
            Op::CreateFolder => {
                let path = self.pop()?;
                let path = self.resolve_path(&path, host);
                self.require_url("file", &path, host)?;
                match host.create_folder(&path) {
                    Pending::Ready(done) => self.folder_made(done, host),
                    Pending::Later => return Ok(self.wait_for(Waiting::MakeFolder)),
                }
            }
            Op::RenamePath => {
                let to = self.pop()?;
                let from = self.pop()?;
                // An empty path names nothing; it isn't the default folder.
                if from.is_empty() || to.is_empty() {
                    let e = XtError::new("Can't rename: a path is empty");
                    self.path_renamed(Err(e), host);
                } else {
                    let from = self.resolve_path(&from, host);
                    let to = self.resolve_path(&to, host);
                    self.require_url("file", &from, host)?;
                    self.require_url("file", &to, host)?;
                    match host.rename_path(&from, &to) {
                        Pending::Ready(done) => self.path_renamed(done, host),
                        Pending::Later => return Ok(self.wait_for(Waiting::RenamePath)),
                    }
                }
            }
            Op::PostUrl => {
                let url = self.pop()?;
                let data = self.pop_value()?.bytes().into_owned();
                let (scheme, path) = url_parts(&url)?;
                if !is_web_scheme(scheme) {
                    return Err(XtError::new(format!(
                        "post sends to a web address, and \"{url}\" isn't one"
                    )));
                }
                self.require_url(scheme, path, host)?;
                return self.web_request("POST", url, data, true, host);
            }
            Op::DeleteUrl => {
                let url = self.pop()?;
                let url = self.resolve_url(&url, host)?;
                let (scheme, path) = url_parts(&url)?;
                self.require_url(scheme, path, host)?;
                if is_web_scheme(scheme) {
                    return self.web_request("DELETE", url, Vec::new(), false, host);
                }
                match host.delete_path(path, false) {
                    Pending::Ready(done) => self.path_deleted(done, host),
                    Pending::Later => return Ok(self.wait_for(Waiting::DeletePath)),
                }
            }
            Op::DeletePath { folder } => {
                let path = self.pop()?;
                let path = self.resolve_path(&path, host);
                self.require_url("file", &path, host)?;
                // URL-9: as in MetaCard and LiveCode, a file that can't be
                // deleted leaves the reason in the result; the script goes on.
                // URL-10: in OpenXTalk's words, a folder's too.
                match host.delete_path(&path, folder) {
                    Pending::Ready(done) => self.path_deleted(done, host),
                    Pending::Later => return Ok(self.wait_for(Waiting::DeletePath)),
                }
            }
            Op::PathExists { folder, negate } => {
                let path = self.pop()?;
                let path = self.resolve_path(&path, host);
                self.require_url("file", &path, host)?;
                match host.path_exists(&path, folder) {
                    Pending::Ready(exists) => self.push(boolean(exists != negate)),
                    Pending::Later => return Ok(self.wait_for(Waiting::Exists { negate })),
                }
            }
            Op::Within { negate } => {
                let rect = self.pop()?;
                let point = self.pop()?;
                let nums = |t: &str, n: usize| -> Result<Vec<f64>, XtError> {
                    let v: Vec<f64> = t
                        .split(',')
                        .map(|p| to_number(p.trim()))
                        .collect::<Result<_, _>>()?;
                    if v.len() == n {
                        Ok(v)
                    } else {
                        Err(XtError::new(format!(
                            "Expected {n} numbers but found \"{t}\""
                        )))
                    }
                };
                let (p, r) = (nums(&point, 2)?, nums(&rect, 4)?);
                // Left and top edges are in, right and bottom out.
                let inside = p[0] >= r[0] && p[0] < r[2] && p[1] >= r[1] && p[1] < r[3];
                self.push(boolean(inside != negate));
            }
            Op::Among { kind, negate } => {
                let haystack = self.pop()?;
                let needle = self.pop()?;
                let case = self.frame_mut().text_rules.case_sensitive;
                let want = folded(&needle, case).into_owned();
                let is = |p: &str| *folded(p, case) == *want;
                let found = match kind {
                    // The pieces as chunks see them (CHK-18, CHK-21, DLM-1).
                    ChunkKind::Word
                    | ChunkKind::Item
                    | ChunkKind::Line
                    | ChunkKind::Row
                    | ChunkKind::Cell
                    | ChunkKind::Column => chunk::pieces(&haystack, kind, self.delims())
                        .iter()
                        .any(|p| is(p)),
                    _ => haystack.chars().any(|c| is(&c.to_string())),
                };
                self.push(boolean(found != negate));
            }
            Op::Probe(on) => self.probing = on,
            Op::Exists { negate } => {
                let text = self.pop()?;
                let found = !text.is_empty() && self.world.lookup_ref(&text).is_ok();
                self.push(boolean(found != negate));
            }
            Op::ReadUrl => {
                let url = self.pop()?;
                let url = self.resolve_url(&url, host)?;
                let (scheme, path) = url_parts(&url)?;
                self.require_url(scheme, path, host)?;
                if is_web_scheme(scheme) {
                    // URL-17: here already, by `load url`.
                    self.take_web_news(host);
                    if let Some(body) = self.cached_url(&url) {
                        self.result = Value::default();
                        self.push(whole_url_value(body, true));
                        return Ok(Flow::Continue);
                    }
                    return self.web_request("GET", url, Vec::new(), true, host);
                }
                let binary = scheme != "file";
                let file = is_file_scheme(scheme);
                match host.read_url(&url) {
                    Pending::Ready(read) => self.url_read(read, binary, file, host)?,
                    Pending::Later => return Ok(self.wait_for(Waiting::ReadUrl { binary, file })),
                }
            }
            Op::WriteUrl { append } => {
                let url = self.pop()?;
                let url = self.resolve_url(&url, host)?;
                let value = self.pop_value()?;
                let (scheme, path) = url_parts(&url)?;
                self.require_url(scheme, path, host)?;
                if is_web_scheme(scheme) {
                    if append {
                        return Err(XtError::new(
                            "Only put ... into works with a web address, not after",
                        ));
                    }
                    let data = value.bytes().into_owned();
                    return self.web_request("PUT", url, data, false, host);
                }
                // file: is text, written as UTF-8; binfile: is bytes.
                let bytes = if scheme == "file" && !value.is_data() {
                    value.text().as_bytes().to_vec()
                } else {
                    value.bytes().into_owned()
                };
                let file = is_file_scheme(scheme);
                match host.write_url(&url, &bytes, append) {
                    Pending::Ready(done) => self.url_written(done, file, host)?,
                    Pending::Later => return Ok(self.wait_for(Waiting::WriteUrl { file })),
                }
            }
            Op::DoJavaScript { in_object } => {
                if in_object {
                    // In a browser part's own sandboxed page (PRT-11): it
                    // reaches only that page, so no user level is needed.
                    let text = self.pop()?;
                    let code = self.pop()?;
                    let id = self.world.lookup_ref(&text)?;
                    if !self.world.is_part(id, "browser") {
                        return Err(XtError::new(format!(
                            "do ... as javascript in needs a browser part, not {}",
                            self.world.name_form(id, "name").unwrap_or_default()
                        )));
                    }
                    let reference = self.world.ref_string(id).unwrap_or_default();
                    match host.run_javascript_in(&reference, &code) {
                        Pending::Ready(value) => self.result = Value::from(value?),
                        Pending::Later => return Ok(self.wait_for(Waiting::JavaScript)),
                    }
                } else {
                    let code = self.pop()?;
                    self.require(Capability::JavaScript, host)?;
                    // The value of the code goes in the result, as in LiveCode.
                    match host.run_javascript(&code) {
                        Pending::Ready(value) => self.result = Value::from(value?),
                        Pending::Later => return Ok(self.wait_for(Waiting::JavaScript)),
                    }
                }
            }
            Op::Now(format) => {
                // DAT-14
                let format = match self.frame_mut().text_rules.system_date {
                    true => format.of_system(),
                    false => format,
                };
                let now = host.now().as_secs() as i64;
                let shown = self.show_date(now, format, host);
                self.push(shown);
            }
            Op::Convert(formats) => {
                let text = self.pop()?;
                let now = host.now().as_secs() as i64;
                let offset = host.utc_offset();
                match crate::datetime::parse_with_cutoff(&text, offset, now, self.century_cutoff) {
                    Some(at) => {
                        let shown: Vec<String> = formats
                            .iter()
                            .map(|f| self.show_date(at, *f, host))
                            .collect();
                        self.result = Value::default();
                        self.push(shown.join(" "));
                    }
                    None => {
                        // Not a date: the container keeps its text (DAT-2).
                        self.result = Value::from("invalid date");
                        self.push(text);
                    }
                }
            }
            Op::Replace => {
                let new = self.pop()?;
                let old = self.pop()?;
                let text = self.pop()?;
                let case = self.frame_mut().text_rules.case_sensitive;
                self.push(replace_text(&text, &old, &new, case));
            }
            Op::SortSplit { kind, pieces } => {
                let text = self.pop()?;
                let mut list: Vec<Value> = chunk::pieces(&text, kind, self.delims())
                    .into_iter()
                    .map(Value::from)
                    .collect();
                // TXT-10, as OXT-Beyond sorts: the delimiter after the last
                // line stays there, so a script can go on adding lines; the
                // empty item after a last comma is sorted like any other.
                let delimiter = self.delims().of(kind).unwrap_or("\n").to_string();
                let ended = !delimiter.is_empty() && text.ends_with(&delimiter);
                if ended && kind == ChunkKind::Item {
                    list.push(Value::default());
                }
                self.write_var(&pieces, Array::from_list(list));
                let end = if ended && kind == ChunkKind::Line {
                    delimiter
                } else {
                    String::new()
                };
                self.push(end);
            }
            Op::SortKey { keys } => {
                let key = self.pop()?;
                let mut list = self.take_var(&keys);
                if !list.is_array() {
                    list = Value::from(Array::new());
                }
                if let Value::Array(a) = &mut list {
                    let next = a.len() + 1;
                    Rc::make_mut(a).set(&next.to_string(), Value::from(key));
                }
                self.write_var(&keys, list);
            }
            Op::SortJoin {
                kind,
                pieces,
                keys,
                descending,
                by,
            } => {
                let texts = |v: Value| -> Vec<String> {
                    v.as_array()
                        .map(|a| a.iter().map(|(_, v)| v.text().to_string()).collect())
                        .unwrap_or_default()
                };
                let items = texts(self.take_var(&pieces));
                let sort_keys = match &keys {
                    Some(k) => texts(self.take_var(k)),
                    None => items.clone(),
                };
                let case = self.frame_mut().text_rules.case_sensitive;
                let sorted =
                    sort_pieces(items, &sort_keys, by, descending, case, self.century_cutoff)?;
                let delimiter = self.delims().of(kind).unwrap_or("\n").to_string();
                let end = self.pop()?;
                self.push(sorted.join(&delimiter) + &end);
            }
            Op::IsType { check, negate } => {
                let value = self.pop_value()?;
                let passes = match check {
                    TypeCheck::Sequence | TypeCheck::Dictionary | TypeCheck::NumericSequence => {
                        array_passes(check, &value)
                    }
                    _ => passes_type(check, value.text()),
                };
                self.push(boolean(passes != negate));
            }
            Op::IsStrictly { kind, negate } => {
                let value = self.pop_value()?;
                self.push(boolean(is_strictly(&value, kind) != negate));
            }
            Op::As(kind) => {
                let value = self.pop_value()?;
                self.push(convert_as(value, kind)?);
            }
            Op::IsArray { negate } => {
                let value = self.pop_value()?;
                self.push(boolean(value.is_array() != negate));
            }
            Op::EachStart {
                array,
                keys,
                index,
                what,
            } => {
                let source = self.read_value(&array);
                let list: Vec<Value> = match (what, source.as_array()) {
                    // The pieces of the text, taken once, so changing the
                    // text inside the loop does not change the walk (CTL-8).
                    (EachWhat::Chunk(kind), _) => chunk::pieces(source.text(), kind, self.delims())
                        .into_iter()
                        .map(Value::from)
                        .collect(),
                    (_, Some(a)) => a.keys().map(Value::from).collect(),
                    (_, None) => Vec::new(),
                };
                self.write_var(&keys, Array::from_list(list));
                self.write_var(&index, "0");
            }
            Op::EachNext {
                array,
                keys,
                index,
                var,
                what,
            } => {
                let i = to_index(&self.stored(&index))? + 1;
                let key = match self.read_value(&keys).as_array() {
                    Some(list) => list.get(&i.to_string()).map(|k| k.text().to_string()),
                    None => None,
                };
                match key {
                    Some(key) => {
                        let item = match what {
                            EachWhat::Key | EachWhat::Chunk(_) => Value::from(key),
                            EachWhat::Element => self
                                .read_value(&array)
                                .as_array()
                                .and_then(|a| a.get(&key).cloned())
                                .unwrap_or_default(),
                        };
                        self.write_var(&var, item);
                        self.write_var(&index, i.to_string());
                        self.push(bool_text(true));
                    }
                    None => self.push(bool_text(false)),
                }
            }
            Op::Local(name) => {
                let value = self.pop_value()?;
                let key = name.to_lowercase();
                let frame = self.frame_mut();
                frame.globals.remove(&key);
                frame.locals.entry(key).or_insert(value);
            }
            Op::Global(name) => {
                let key = name.to_lowercase();
                self.frame_mut().globals.insert(key.clone());
                self.global_names
                    .entry(key.clone())
                    .or_insert_with(|| name.to_string());
                // Never set: strictly nothing (TYP-3).
                self.globals.entry(key).or_insert_with(Value::nothing);
            }
            Op::DeleteChunk { name, steps } => {
                let mut selectors = Vec::with_capacity(steps.len());
                for (_, shape) in steps.iter().rev() {
                    selectors.push(self.pop_selector(*shape)?);
                }
                selectors.reverse();
                let base = self.stored(&name);
                let rand = self.next_random();
                let path: Vec<(ChunkKind, Selector)> =
                    steps.iter().map(|(kind, _)| *kind).zip(selectors).collect();
                let updated = chunk::delete(&base, &path, self.delims(), rand);
                self.write_var(&name, updated);
            }
            Op::TryBegin { catch_at, var } => {
                let frame = self.frame_mut();
                let depth = frame.stack.len();
                frame.tries.push(TryEntry {
                    catch_at,
                    depth,
                    var,
                });
            }
            Op::TryEnd => {
                self.frame_mut().tries.pop();
            }
            Op::Throw => {
                let message = self.pop()?;
                return Err(XtError::new(message));
            }
            Op::DialogIcon(icon) => {
                let picture = self.pictures.get(PictureKind::Icon, icon.number());
                let src = picture.and_then(|p| data_url(&p.bytes));
                host.dialog_icon(icon.word(), src.as_deref());
            }
            Op::Answer { buttons } => {
                let mut labels = Vec::with_capacity(buttons);
                for _ in 0..buttons {
                    labels.push(self.pop()?);
                }
                labels.reverse();
                let prompt = self.pop()?;
                if labels.is_empty() {
                    labels.push("OK".to_string());
                }
                match host.answer(&prompt, &labels) {
                    Pending::Ready(choice) => self.finish_answer(&labels, choice),
                    Pending::Later => return Ok(self.wait_for(Waiting::Answer { labels })),
                }
            }
            Op::Pick {
                multiple,
                buttons,
                has_at,
            } => {
                let at = if has_at { self.pop()? } else { String::new() };
                let mut labels = Vec::with_capacity(buttons);
                for _ in 0..buttons {
                    labels.push(self.pop()?);
                }
                labels.reverse();
                let list = self.pop()?;
                let prompt = self.pop()?;
                // MediaTalk's page doesn't say; Cancel and OK, so a person
                // can always decline (PCK-2).
                if labels.is_empty() {
                    labels = vec!["Cancel".to_string(), "OK".to_string()];
                }
                // MediaTalk allows three; six, stacked as macOS stacks them
                // (maintainer, 2026-12-10, PCK-4).
                if labels.len() > 6 {
                    return Err(XtError::new(
                        "pick shows at most six buttons: with \"Cancel\" or \"OK\"",
                    ));
                }
                let items: Vec<String> = if list.is_empty() {
                    Vec::new()
                } else {
                    list.strip_suffix('\n')
                        .unwrap_or(&list)
                        .split('\n')
                        .map(String::from)
                        .collect()
                };
                let request = PickRequest {
                    prompt: &prompt,
                    items: &items,
                    buttons: &labels,
                    multiple,
                    at: &at,
                };
                let count = labels.len();
                match host.pick(&request) {
                    Pending::Ready((button, chosen)) => {
                        self.finish_pick(count, items.len(), multiple, button, chosen)
                    }
                    Pending::Later => {
                        return Ok(self.wait_for(Waiting::Pick {
                            buttons: count,
                            lines: items.len(),
                            multiple,
                        }))
                    }
                }
            }
            Op::Ask { has_default } => {
                let default = if has_default {
                    self.pop()?
                } else {
                    String::new()
                };
                let prompt = self.pop()?;
                match host.ask(&prompt, &default) {
                    Pending::Ready(reply) => self.finish_text(reply),
                    Pending::Later => return Ok(self.wait_for(Waiting::Text { grants: false })),
                }
            }
            Op::Dialog {
                form,
                has_prompt,
                has_default,
                types,
            } => {
                let mut filters = Vec::with_capacity(types);
                for _ in 0..types {
                    filters.push(self.pop()?);
                }
                filters.reverse();
                let filters = file_extensions(&filters);
                let default = if has_default {
                    self.pop()?
                } else {
                    String::new()
                };
                let prompt = if has_prompt {
                    self.pop()?
                } else {
                    String::new()
                };
                let request = DialogRequest {
                    form,
                    prompt: &prompt,
                    default: &default,
                    types: &filters,
                };
                // Like `ask`: the choice goes in `it`; a cancel leaves `it`
                // empty and sets `the result` to Cancel (DLG-2).
                // A file or folder the person chooses may then be read and
                // written by the script (URL-3).
                let grants = matches!(
                    form,
                    DialogForm::AnswerFile
                        | DialogForm::AnswerFiles
                        | DialogForm::AskFile
                        | DialogForm::AnswerFolder
                );
                match host.choose(&request) {
                    Pending::Ready(choice) => {
                        if grants {
                            self.grant(choice.as_deref());
                        }
                        self.finish_text(choice)
                    }
                    Pending::Later => return Ok(self.wait_for(Waiting::Text { grants })),
                }
            }
            Op::SaveStack { has_path } => {
                let path = if has_path { Some(self.pop()?) } else { None };
                let text = self.pop()?;
                let given = (text.clone(), path.clone());
                let id = self.world.lookup_ref(&text)?;
                if self.world.get(id).map(|o| o.kind) != Some(ObjKind::Stack) {
                    return Err(XtError::new("Only a stack can be saved"));
                }
                // A substack is saved in its mainstack's file (SUB-3).
                let id = self.world.mainstack(id);
                let path = match path {
                    Some(p) if !p.is_empty() => {
                        // S-3, URL-8: writing a new file needs leave to write files,
                        // as `put ... into url` does (USR-3), or a stack at a
                        // restricted level could overwrite another stack.
                        let path = self.resolve_path(&p, host);
                        self.require_url("file", &path, host)?;
                        path
                    }
                    Some(_) => return Err(XtError::new("The file name to save to is empty")),
                    None => self.world.files.get(&id).cloned().ok_or_else(|| {
                        XtError::new(
                            "This stack has no file yet. Save it with: save this stack as \"name.xtstack.html\"",
                        )
                    })?,
                };
                // WID-4: before a save in OpenXTalk's format, each stand-in
                // whose definition handles OnSave gives its widget's state;
                // this op runs again once those handlers have.
                let states = if is_oxt_name(&path) {
                    match self.stand_in_states.take().filter(|(s, _)| *s == id) {
                        Some((_, states)) => Some(states),
                        None => {
                            let ask = self.stand_ins_saving(id);
                            if !ask.is_empty() {
                                self.push(given.0);
                                if let Some(p) = given.1 {
                                    self.push(p);
                                }
                                self.frame_mut().pc -= 1;
                                self.stand_in_states = Some((id, HashMap::new()));
                                for obj in ask {
                                    let depth = self.frames.len();
                                    self.send_to_definition(obj, "OnSave", Vec::new())?;
                                    if let Some(frame) = self.frames.get_mut(depth) {
                                        frame.saves_state = Some(obj);
                                    }
                                }
                                return Ok(Flow::Continue);
                            }
                            Some(HashMap::new())
                        }
                    }
                } else {
                    None
                };
                self.stamp_version(id, host)?;
                let mut tree = self.export_with_part_files(id)?;
                // OXT-20: OpenXTalk's files keep an object's custom
                // properties apart from the engine's, so a save in its
                // format gets them apart, as a copy does (CPY-11); and
                // stand-ins go back as the widgets they stand in for.
                if let Some(states) = states {
                    let kind_only = self.as_widgets(id, &mut tree, &states);
                    self.world.custom_apart(&mut tree);
                    for note in kind_only.into_iter().chain(not_in_oxt(&tree)) {
                        self.warn(note, host);
                    }
                }
                match host.save_stack(&path, &tree) {
                    Pending::Ready(done) => {
                        if let Err(e) = &done {
                            // SFM-10: not silent, though the script goes on.
                            self.warn(format!("The stack wasn't saved: {}", e.message), host);
                        }
                        self.finish_save(id, path, done)?
                    }
                    Pending::Later => return Ok(self.wait_for(Waiting::Save { stack: id, path })),
                }
            }
            Op::OpenStack => {
                let name = self.pop()?;
                // STF-1: a name the stackFiles gives a file for.
                let listed = self.stack_file_of(&name, host);
                self.wanted_stack = listed.is_some().then(|| name.to_string());
                let path = match listed {
                    Some(path) => path,
                    None => self.resolve_path(&name, host),
                };
                // A stack opened from this file already is not read twice,
                // and a stack already in memory is found by its name, a
                // substack included, as in LiveCode (SFM-7).
                let open = self
                    .world
                    .files
                    .iter()
                    .find(|(_, file)| **file == path)
                    .map(|(id, _)| *id)
                    .or_else(|| {
                        let stacks = self.world.stacks.clone();
                        self.world.first_named(&stacks, &name)
                    });
                match open {
                    Some(id) => {
                        let text = self.world.ref_string(id).unwrap_or_default();
                        self.push(text);
                    }
                    None => {
                        // S-3, URL-8: reading a stack file needs leave to read files.
                        self.require_url("file", &path, host)?;
                        match host.open_stack(&path) {
                            Pending::Ready(tree) => self.finish_open(path, tree)?,
                            Pending::Later => return Ok(self.wait_for(Waiting::Open { path })),
                        }
                    }
                }
            }
            Op::DoShell { shell } => {
                // The first time through, start the command. After that, keep
                // coming back to this op until the command is done.
                if self.frame_mut().job.is_none() {
                    let script = self.pop()?;
                    self.require(Capability::Shell, host)?;
                    if !host.allow_shell(&shell, &script) {
                        return Err(XtError::new("The host does not allow shell commands"));
                    }
                    // SHL-3: a host that runs it itself (the native app).
                    if let Some(pending) = host.run_shell(&shell, &script) {
                        match pending {
                            Pending::Ready(done) => self.finish_do_shell(done)?,
                            Pending::Later => return Ok(self.wait_for(Waiting::DoShell)),
                        }
                        return Ok(Flow::Continue);
                    }
                    let job = shell::spawn(&shell, &script, &self.environment)?;
                    self.frame_mut().job = Some(job);
                }
                let polled = match self.frame_mut().job.as_mut() {
                    Some(job) => job.poll(),
                    None => None,
                };
                match polled {
                    None => {
                        self.frame_mut().pc -= 1;
                        return Ok(Flow::Sleep(Duration::from_millis(16)));
                    }
                    Some(result) => {
                        self.frame_mut().job = None;
                        let output = result?;
                        self.write_var("it", output.stdout);
                        self.result = output.status.to_string().into();
                    }
                }
            }
            Op::TemplateRef(kind) => {
                let id = self.world.template(kind);
                let text = self.world.ref_string(id).ok_or_else(object_gone)?;
                self.push(text);
            }
            Op::ResetTemplate(kind) => self.world.reset_template(kind),
            Op::MeasureText => {
                let reference = self.pop()?;
                let mode = self.pop()?.trim().to_lowercase();
                let text = self.pop()?;
                if !matches!(mode.as_str(), "" | "width" | "size") {
                    return Err(XtError::new(format!(
                        "measureText gives the width or the size, not \"{mode}\""
                    )));
                }
                let id = self.world.lookup_ref(&reference)?;
                // The page measures the text alone in the control's font:
                // the control's view, with the text to measure in it.
                let mut control = self.view_of(id, false, &look_of(host))?;
                if let Value::Array(a) = &mut control {
                    Rc::make_mut(a).set("measuretext", Value::from(text.clone()));
                }
                match host.measure(&control) {
                    Pending::Ready(size) => {
                        let value = self.text_measure(id, &text, &mode, size);
                        self.push(value);
                    }
                    Pending::Later => {
                        return Ok(self.wait_for(Waiting::MeasureText { id, text, mode }))
                    }
                }
            }
            Op::Snapshot(effects) => {
                let reference = self.pop()?;
                let size = self.pop()?;
                let rect = self.pop()?;
                let id = self.world.lookup_ref(&reference)?;
                let request = self.snapshot_request(id, &rect, &size, effects, &look_of(host))?;
                match host.snapshot(&request) {
                    Pending::Ready(png) => self.push(png?),
                    Pending::Later => return Ok(self.wait_for(Waiting::Snapshot)),
                }
            }
            Op::MeRef => {
                let me = self.frames.last().and_then(|f| f.me).ok_or_else(|| {
                    XtError::new("'me' can only be used inside an object's script")
                })?;
                let text = self.world.ref_string(me).ok_or_else(object_gone)?;
                self.push(text);
            }
            Op::TargetRef => {
                let target = self
                    .frames
                    .last()
                    .and_then(|f| f.target)
                    .ok_or_else(|| XtError::new("There is no target here"))?;
                let text = self.world.ref_string(target).ok_or_else(object_gone)?;
                self.push(text);
            }
            Op::RangeFieldRef(selected) => {
                // A list field's chosen lines count as its selection (LFD-3).
                let field = match selected {
                    true => self.selection.map(|(f, _, _)| f).or(self.list_focus),
                    false => self.found.map(|(f, _, _)| f),
                };
                let field = field.ok_or_else(|| {
                    XtError::new(match selected {
                        true => "No text is selected in a field",
                        false => "Nothing has been found in a field",
                    })
                })?;
                let text = self.world.ref_string(field).ok_or_else(object_gone)?;
                self.push(text);
            }
            Op::ThisRef(kind) => {
                let id = match kind {
                    ObjKind::Card => self.world.current_card,
                    ObjKind::Stack => self.world.current_stack,
                    ObjKind::Background => self
                        .world
                        .current_card
                        .and_then(|c| self.world.this_background(c)),
                    _ => None,
                };
                let id = id.ok_or_else(|| match kind {
                    ObjKind::Background => XtError::new("This card has no background"),
                    _ => XtError::new(format!("There is no current {}", kind_name(kind))),
                })?;
                let text = self.world.ref_string(id).unwrap_or_default();
                self.push(text);
            }
            Op::ThisOfRef(kind) => {
                // The card (or its background) that the stack holding the
                // object shows (OBJ-27).
                let owner = self.pop()?;
                let owner = self.world.lookup_ref(&owner)?;
                let card = self
                    .world
                    .stack_of(owner)
                    .and_then(|s| self.world.shown_card(s));
                let id = match kind {
                    ObjKind::Background => card.and_then(|c| self.world.this_background(c)),
                    _ => card,
                };
                let id = id.ok_or_else(|| {
                    XtError::new(format!("There is no current {} there", kind_name(kind)))
                })?;
                let text = self.world.ref_string(id).unwrap_or_default();
                self.push(text);
            }
            Op::FindObj {
                kind,
                shape,
                has_of,
                part,
                layer,
            } => {
                let operand = match shape {
                    ObjShape::At | ObjShape::Id => Some(self.pop()?),
                    _ => None,
                };
                let container = if has_of { Some(self.pop()?) } else { None };
                let on = container
                    .as_ref()
                    .and_then(|c| self.world.lookup_ref(c).ok())
                    .filter(|c| self.world.get(*c).map(|o| o.kind) == Some(ObjKind::Card));
                // SFM-9: a stack named by the path of a stack file that isn't
                // in memory yet is read from it, as in MetaCard and LiveCode
                // (`the uPrefs of stack "/path/Prefs.rev"`). The reference
                // the reading pushes is then looked up again, by this op.
                let mut operand = operand;
                let path_to_read = match (&operand, kind, shape, has_of) {
                    (Some(text), ObjKind::Stack, ObjShape::At, false)
                        if text.contains(['/', '\\']) && part.is_none() =>
                    {
                        let stacks = self.world.stacks.clone();
                        let path = self.resolve_path(text, host);
                        let from_file = self
                            .world
                            .files
                            .iter()
                            .find(|(_, f)| **f == path)
                            .and_then(|(id, _)| self.world.ref_string(*id));
                        let named = self.world.first_named(&stacks, text).is_some()
                            || self.world.lookup_ref(text).is_ok();
                        if let (false, Some(reference)) = (named, &from_file) {
                            // Read from that file already: that stack.
                            operand = Some(reference.clone());
                        }
                        let known = named || from_file.is_some();
                        // VFS-1: a host that answers later is asked to open it,
                        // and says itself if there is no such file.
                        let mut there = || match host.path_exists(&path, false) {
                            Pending::Ready(there) => there,
                            Pending::Later => true,
                        };
                        (!known && there()).then_some(path)
                    }
                    // STF-1: or by its name, when the stackFiles gives its file.
                    (Some(text), ObjKind::Stack, ObjShape::At, false) if part.is_none() => {
                        let path = self.stack_file_of(text, host);
                        self.wanted_stack = path.is_some().then(|| text.to_string());
                        path
                    }
                    _ => None,
                };
                if let Some(path) = path_to_read {
                    self.require_url("file", &path, host)?;
                    self.frame_mut().pc -= 1;
                    match host.open_stack(&path) {
                        Pending::Ready(tree) => match self.finish_open(path, tree) {
                            Ok(()) => {}
                            // Not a stack after all: no such stack.
                            Err(_) if self.probing => {
                                self.frame_mut().pc += 1;
                                self.push(String::new());
                            }
                            Err(e) => return Err(e),
                        },
                        Pending::Later => return Ok(self.wait_for(Waiting::Open { path })),
                    }
                    return Ok(Flow::Continue);
                }
                let found =
                    self.find_object(kind, shape, operand, container, part.as_deref(), layer);
                // While probing (`there is a ...`), a missing object is an
                // empty reference instead of an error (OBJ-20).
                let text = match found {
                    Ok(id) => match on.filter(|card| self.world.is_put_away(id, *card)) {
                        Some(card) => self.world.ref_on_card(id, card),
                        None => self.world.ref_string(id),
                    }
                    .unwrap_or_default(),
                    Err(_) if self.probing => String::new(),
                    Err(e) => return Err(e),
                };
                self.push(text);
            }
            Op::ObjValue => {
                let text = self.pop()?;
                let id = self.world.lookup_ref(&text)?;
                if self.require_text(id).is_ok() {
                    let value = self.world.get_prop(id, "text")?;
                    self.push(value);
                } else {
                    self.push(text);
                }
            }
            Op::ObjText => {
                let text = self.pop()?;
                let id = self.world.lookup_ref(&text)?;
                self.require_text(id)?;
                let value = self.world.get_prop(id, "text")?;
                self.push(value);
            }
            Op::GetProp(name) => {
                let text = self.pop()?;
                let id = self.world.lookup_ref(&text)?;
                // HIS-4: only this stack's.
                if matches!(
                    name.to_lowercase().as_str(),
                    "recentcards" | "recentnames" | "backlist"
                ) && self.world.get(id).is_some_and(|o| o.kind == ObjKind::Stack)
                {
                    let v = self.recent_cards(&name, Some(id));
                    self.push(v);
                    return Ok(Flow::Continue);
                }
                // `the screen of <stack>` (SCN-3): the line of the
                // screenRects its window's center is on.
                if name.eq_ignore_ascii_case("screen")
                    && self.world.get(id).is_some_and(|o| o.kind == ObjKind::Stack)
                {
                    let v = self.screen_of(id, host);
                    self.push(v);
                    return Ok(Flow::Continue);
                }
                // The selection when it is in this field, else empty (SEL-4).
                if let Some(what) = ["text", "chunk", "line"]
                    .into_iter()
                    .find(|w| name.eq_ignore_ascii_case(&format!("selected{w}")))
                {
                    // A menu button's is its last chosen item (SEL-10), as
                    // in LiveCode and OpenXTalk: `line 2 of button id 5`,
                    // and its text.
                    if self
                        .world
                        .get(id)
                        .is_some_and(|o| o.kind == ObjKind::Button)
                    {
                        let n: usize = self
                            .world
                            .get_prop(id, "menuhistory")
                            .ok()
                            .and_then(|h| h.trim().parse().ok())
                            .unwrap_or(0);
                        let items = self.world.get_prop(id, "text").unwrap_or_default();
                        let item = items.lines().nth(n.wrapping_sub(1)).map(str::to_string);
                        let v = match (what, item) {
                            (_, None) => String::new(),
                            ("text", Some(item)) => item,
                            (_, Some(_)) => {
                                let name = self
                                    .world
                                    .name_form(id, "abbreviated id")
                                    .unwrap_or_default();
                                format!("line {n} of {name}")
                            }
                        };
                        self.push(v);
                        return Ok(Flow::Continue);
                    }
                    let mine = self.selection.filter(|s| s.0 == id);
                    // A list field's chosen lines (LFD-3).
                    let v = self
                        .list_selection(id, what)
                        .unwrap_or_else(|| self.describe_range(mine, what));
                    self.push(v);
                    return Ok(Flow::Continue);
                }
                let width = name.eq_ignore_ascii_case("formattedwidth");
                if (width || name.eq_ignore_ascii_case("formattedheight"))
                    && self
                        .world
                        .get(id)
                        .is_some_and(|o| matches!(o.kind, ObjKind::Button | ObjKind::Field))
                {
                    let control = self.view_of(id, false, &look_of(host))?;
                    match host.measure(&control) {
                        Pending::Ready(size) => {
                            let value = self.formatted_size(id, width, size);
                            self.push(value);
                        }
                        Pending::Later => return Ok(self.wait_for(Waiting::Measure { id, width })),
                    }
                } else if name.eq_ignore_ascii_case("formattedtext")
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Field)
                {
                    let mut control = self.view_of(id, false, &look_of(host))?;
                    if let Value::Array(a) = &mut control {
                        Rc::make_mut(a).set("measurelines", Value::from("true"));
                    }
                    match host.measure(&control) {
                        Pending::Ready(text) => {
                            let value = self.wrapped_text(id, text);
                            self.push(value);
                        }
                        Pending::Later => {
                            return Ok(self.wait_for(Waiting::FormattedText { field: id }))
                        }
                    }
                } else if name.eq_ignore_ascii_case("properties") {
                    let mut array = self.world.properties(id)?;
                    // SCL-8: where it shows, as each reads.
                    if self.world.scrolled_by(id) != (0.0, 0.0) {
                        for key in ["rect", "points"] {
                            if array.get(key).is_some() {
                                array.set(key, self.world.shown_prop_value(id, key)?);
                            }
                        }
                    }
                    self.push(array);
                } else if crate::objects::canonical_prop(&name.to_lowercase()) == "customproperties"
                {
                    // PRP-14: the custom properties alone, as an array.
                    let array = self.world.custom_properties(id)?;
                    self.push(array);
                } else if crate::objects::canonical_prop(&name.to_lowercase()) == "customkeys" {
                    // PRP-14: their names, one a line.
                    let keys: Vec<String> = self
                        .world
                        .custom_properties(id)?
                        .iter()
                        .map(|(k, _)| k.to_string())
                        .collect();
                    self.push(Value::from(keys.join("\n")));
                } else if name == "xtchanged"
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Stack)
                {
                    let changed = self.stack_changed(id);
                    self.push(Value::from(if changed { "true" } else { "false" }));
                } else if matches!(name.as_str(), "imagedata" | "alphadata" | "maskdata")
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                {
                    // IMG-3: the pixels as shown, read from the picture.
                    let v = self.pixel_data(id, &name)?;
                    self.push(v);
                } else if name == "colors"
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                {
                    let v = self.image_colors(id);
                    self.push(v);
                } else if name == "framedurations"
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                {
                    let v = self.frame_durations(id);
                    self.push(Value::from(v));
                } else if matches!(name.as_str(), "framecount" | "currentframe" | "repeatcount")
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                {
                    let v = self.frame_prop(id, &name, host);
                    self.push(Value::from(v.to_string()));
                } else if matches!(name.as_str(), "resizequality" | "paintcompression")
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                {
                    let v = if name == "resizequality" {
                        self.resize_quality(id)
                    } else {
                        self.paint_compression(id).to_string()
                    };
                    self.push(Value::from(v));
                } else if name == crate::compile::OWNER_REF {
                    let owner = self.world.get(id).and_then(|o| o.parent);
                    let v = owner
                        .and_then(|o| self.world.ref_string(o))
                        .unwrap_or_default();
                    self.push(v);
                } else if let Some(form) = name
                    .strip_suffix(" owner")
                    .filter(|f| matches!(*f, "short" | "long" | "abbreviated"))
                {
                    // SYN-7: `the long owner of me` is its owner's long name,
                    // `short` its short name, as in OpenXTalk (observed
                    // 2026-12-23).
                    let owner = self.world.get(id).and_then(|o| o.parent);
                    let v = owner
                        .and_then(|o| self.world.name_form(o, &format!("{form} name")))
                        .unwrap_or_default();
                    self.push(v);
                } else if matches!(
                    name.as_str(),
                    "name"
                        | "short name"
                        | "long name"
                        | "abbreviated name"
                        | "short id"
                        | "long id"
                        | "abbreviated id"
                ) {
                    // `the name of button 1` is `button "OK"` (NAM-1).
                    let v = self.world.name_form(id, &name).unwrap_or_default();
                    self.push(v);
                } else if let Some(prop) = name.strip_prefix("effective ") {
                    let value = if prop == "stackappearance" {
                        self.effective_appearance(id, host)
                    } else if prop == "svgpath" {
                        // GRC-7: its path, or one made from its points.
                        let own = self.world.get_prop(id, "svgpath")?;
                        if own.trim().is_empty() {
                            let points = self.world.get_prop(id, "points")?;
                            let style = self.world.get_prop(id, "style")?;
                            crate::path::from_points(&points, &style)
                        } else {
                            own
                        }
                    } else if prop == "filename" {
                        // PKG-5: the file of the object's stack, else of
                        // its main stack, as in OpenXTalk (a substack and
                        // a control have none of their own). A library
                        // finds its own folder this way.
                        let mut stack = self.world.stack_of(id);
                        let mut file = String::new();
                        while let Some(s) = stack {
                            file = self.world.get_prop(s, "filename")?;
                            if !file.is_empty() {
                                break;
                            }
                            stack = self.world.get(s).and_then(|o| o.parent).filter(|p| {
                                self.world.get(*p).map(|o| o.kind) == Some(ObjKind::Stack)
                            });
                        }
                        file
                    } else if crate::objects::is_rect_key(prop) {
                        self.effective_rect(id, prop, host)?
                    } else if let Some(pattern) = self.world.inherited_pattern(id, prop) {
                        pattern
                    } else if prop == "colors" {
                        // CLR-6: the eight colors used, set or inherited.
                        let mut lines = Vec::new();
                        for color in crate::objects::COLOR_PROPS {
                            lines.push(self.effective_color(id, color, host)?);
                        }
                        lines.join("\n")
                    } else {
                        self.effective_prop(id, prop, host)?
                    };
                    self.push(value);
                } else if self.is_edit_background(id, &name) {
                    self.push(boolean(self.edited.contains_key(&id)));
                } else if let Some((owner, handler)) =
                    self.prop_handler(id, &name, PropHandler::Get)
                {
                    // A getProp handler answers (PRP-5): its return value
                    // is the property.
                    let call = PropCall {
                        obj: Some(id),
                        prop: crate::objects::canonical_prop(&name),
                        key: None,
                        kind: PropHandler::Get,
                        value: Value::default(),
                    };
                    self.push_prop_frame(handler, owner, call)?;
                } else {
                    self.only_lines_have(id, &name)?;
                    let mut value = self.world.shown_prop_value(id, &name)?;
                    if name == "style" && value.text() == "menu" && self.has_popup_style(id) {
                        value = Value::from("popup".to_string());
                    }
                    self.push(value);
                }
            }
            Op::SetObjProp(name) => {
                let text = self.pop()?;
                let mut value = self.pop_value()?;
                let id = self.world.lookup_ref(&text)?;
                self.warn_if_unbuilt(id, &name, host);
                self.only_lines_have(id, &name)?;
                // So a style read from one button can be set on another.
                if name == "style"
                    && value.text().eq_ignore_ascii_case("popup")
                    && self.has_popup_style(id)
                {
                    value = Value::from("menu".to_string());
                }
                if self.is_edit_background(id, &name) {
                    self.edit_background(id, value.text())?;
                } else if name.eq_ignore_ascii_case("custompropertyset") {
                    self.world.choose_prop_set(id, value.text())?;
                } else if name.eq_ignore_ascii_case("custompropertysets") {
                    self.world.set_prop_sets(id, value.text())?;
                } else if crate::objects::canonical_prop(&name.to_lowercase()) == "customproperties"
                {
                    // PRP-14: exactly these custom properties.
                    let Some(array) = value.as_array() else {
                        return Err(XtError::new(
                            "The customProperties of an object can only be set to an array",
                        ));
                    };
                    let keys: Vec<String> = array.iter().map(|(k, _)| k.to_string()).collect();
                    self.world.set_custom_properties(id, &keys, Some(array))?;
                } else if crate::objects::canonical_prop(&name.to_lowercase()) == "customkeys" {
                    // PRP-14: keep those listed, drop the rest.
                    let keys: Vec<String> = value.text().lines().map(str::to_string).collect();
                    self.world.set_custom_properties(id, &keys, None)?;
                } else if crate::objects::canonical_prop(&name.to_lowercase()) == "behavior" {
                    // BHV-1: a button or a stack, kept as its long id;
                    // empty takes it away.
                    let stored = self.behavior_ref(id, value.text())?;
                    self.world.set_prop(id, "behavior", &stored)?;
                } else if name.eq_ignore_ascii_case("properties") {
                    // Set each property in the array (PRP-2). The id can't
                    // change, so it is skipped, which lets the array from
                    // `the properties of` be set back as it is.
                    let Some(array) = value.as_array() else {
                        return Err(XtError::new(
                            "The properties of an object can only be set to an array",
                        ));
                    };
                    // An image's pixels are drawn from its SVG again (DRW-4).
                    let svg = array.get("svgXML").is_some_and(|v| !v.text().is_empty());
                    let svg = svg && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image);
                    for (key, item) in array.iter() {
                        if key.eq_ignore_ascii_case("id")
                            || (svg && key.eq_ignore_ascii_case("text"))
                        {
                            continue;
                        }
                        if key.eq_ignore_ascii_case("script") {
                            self.set_script_value(id, item)?;
                        } else {
                            self.world.set_shown_prop_value(id, key, item.clone())?;
                        }
                    }
                } else if name == "script" {
                    self.set_script_value(id, &value)?;
                } else if name == "currentcard" {
                    // OBJ-41: as `go`, with closeCard and openCard, for the
                    // messages the next op sends. A card the stack doesn't
                    // have changes nothing, with no error, as in LiveCode.
                    let card = self.card_in_stack(id, value.text())?;
                    let messages = match card {
                        Some(card) => self.go_to(card)?,
                        None => String::new(),
                    };
                    self.push(messages);
                } else if matches!(name.as_str(), "imagedata" | "alphadata" | "maskdata")
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                {
                    self.set_pixel_data(id, &name, &value)?;
                } else if name == "colors"
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                {
                    self.set_image_colors(id, value.text())?;
                } else if matches!(
                    name.as_str(),
                    "framecount" | "currentframe" | "repeatcount" | "palindromeframes"
                ) && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                {
                    self.set_frame_prop(id, &name, value.text(), host)?;
                } else if matches!(name.as_str(), "framedurations" | "playrate")
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                {
                    self.set_pace(id, &name, value.text(), host)?;
                } else if name == "resizequality"
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                {
                    // Any other word changes nothing, as OpenXTalk's
                    // Dictionary says.
                    let quality = value.text().trim().to_lowercase();
                    if matches!(quality.as_str(), "normal" | "good" | "best") {
                        self.world.set_prop(id, &name, &quality)?;
                    }
                } else if name == "centerrect"
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                {
                    let given = value.text().trim().to_string();
                    let sides: Option<Vec<i64>> =
                        given.split(',').map(|n| n.trim().parse().ok()).collect();
                    let rect = match sides.as_deref() {
                        Some([l, t, r, b]) => format!("{l},{t},{r},{b}"),
                        _ if given.is_empty() => given,
                        _ => {
                            return Err(XtError::new(format!(
                                "The centerRect is empty or left,top,right,bottom, in whole pixels, not \"{given}\""
                            )))
                        }
                    };
                    self.world.set_prop(id, &name, &rect)?;
                } else if name == "paintcompression"
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                {
                    return Err(XtError::new(
                        "The paintCompression of an image can't be set: it is its picture's format. Export it in another format instead",
                    ));
                } else if name == "brushmirrors"
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image)
                    && !value.text().trim().parse::<u8>().is_ok_and(|n| n <= 8)
                {
                    // PNT-6: how many mirrors, 0 to 8.
                    return Err(XtError::new(format!(
                        "The brushMirrors is a whole number from 0 to 8, not \"{}\"",
                        value.text()
                    )));
                } else if matches!(name.as_str(), "scripttextfont" | "scripttextsize")
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Stack)
                {
                    // IDE-7: a stack's own, over the global one; empty
                    // goes back to the global one.
                    let text = value.text().trim();
                    let text = if name == "scripttextsize" && !text.is_empty() {
                        script_text_size(text)?
                    } else {
                        text.to_string()
                    };
                    self.world.set_prop(id, &name, &text)?;
                    self.script_text_changed()?;
                } else if name == "xtscriptcolors"
                    && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Stack)
                {
                    // IDE-8: a stack's own color set, checked as it is set.
                    crate::script_colors::ColorSet::parse(value.text())?;
                    self.world.set_prop(id, &name, value.text().trim())?;
                } else if name == "menuhistory" && self.is_menu_button(id) {
                    // As in LiveCode, setting the menuHistory chooses that
                    // item: the label follows, and `menuPick` is sent (MNU-12).
                    self.set_menu_history(id, value.text())?;
                } else if let Some((owner, handler)) =
                    self.prop_handler(id, &name, PropHandler::Set)
                {
                    // A setProp handler decides (PRP-6): the property is
                    // stored only if the handler passes the message.
                    let call = PropCall {
                        obj: Some(id),
                        prop: crate::objects::canonical_prop(&name),
                        key: None,
                        kind: PropHandler::Set,
                        value,
                    };
                    self.push_prop_frame(handler, owner, call)?;
                } else if matches!(name.as_str(), "scroll" | "vscroll" | "hscroll")
                    && matches!(
                        self.world.get(id).map(|o| o.kind),
                        Some(ObjKind::Field | ObjKind::Group | ObjKind::Background)
                    )
                {
                    let before = self.world.field_scroll(id);
                    self.world.set_prop_value(id, &name, value)?;
                    if self.world.field_scroll(id) != before && !self.lock_messages {
                        self.send_message(id, "scrollbarDrag", true)?;
                    }
                } else if name == "selected" {
                    let before = self.world.selected.clone();
                    self.world.set_prop_value(id, &name, value)?;
                    if self.world.selected != before {
                        self.selected_object_changed()?;
                    }
                } else if self.world.get(id).map(|o| o.kind) == Some(ObjKind::Stack) {
                    let old = self.stack_size(id)?;
                    self.world.set_prop_value(id, &name, value)?;
                    if matches!(
                        name.to_lowercase().as_str(),
                        "fullscreen" | "fullscreenmode"
                    ) {
                        self.fit_fullscreen(id, host)?;
                    }
                    self.stack_resized(id, old)?;
                } else if let Some(image) = self.icon_by_name(id, &name, value.text()) {
                    self.world.set_prop_value(id, &name, Value::from(image))?;
                } else {
                    self.world.set_shown_prop_value(id, &name, value)?;
                }
            }
            Op::Print(what) => {
                if let Some(waiting) = self.print_cards(what, host)? {
                    return Ok(self.wait_for(waiting));
                }
            }
            Op::Printing(verb) => {
                if let Some(waiting) = self.printing(verb, host)? {
                    return Ok(self.wait_for(waiting));
                }
            }
            Op::PrintToPdf => self.open_pdf(host)?,
            Op::MarkAll(on) => {
                let stack = self.container_for(ObjKind::Card, None)?;
                for card in self.numbered(stack, ObjKind::Card, None) {
                    self.world.set_prop(card, "marked", &bool_text(on))?;
                }
            }
            Op::MarkStart => {
                let stack = self.container_for(ObjKind::Card, None)?;
                let mut cards = self.numbered(stack, ObjKind::Card, None);
                cards.reverse();
                let back = self.current_card_or_err()?;
                self.frame_mut().marking = Some((cards, back));
            }
            Op::MarkNext => {
                let next = self.frame_mut().marking.as_mut().and_then(|m| m.0.pop());
                match next {
                    Some(card) => self.world.visit(card),
                    None => {
                        let marking = self.frame_mut().marking.take();
                        self.end_marking(marking);
                    }
                }
                self.push(bool_text(next.is_some()));
            }
            Op::MarkThis(on) => {
                let card = self.current_card_or_err()?;
                self.world.set_prop(card, "marked", &bool_text(on))?;
            }
            Op::MarkFinding { on, mode, in_field } => {
                let only = if in_field {
                    let reference = self.pop()?;
                    let f = self.world.lookup_ref(&reference)?;
                    self.require_field(f)?;
                    Some(f)
                } else {
                    None
                };
                let text = self.pop()?.to_lowercase();
                // `find`'s usual way wants each word, anywhere on the card.
                let needles: Vec<Vec<char>> = if mode == FindMode::WordStart {
                    text.split_whitespace()
                        .map(|w| w.chars().collect())
                        .collect()
                } else {
                    vec![text.chars().collect()]
                };
                let stack = self.container_for(ObjKind::Card, None)?;
                for card in self.numbered(stack, ObjKind::Card, None) {
                    if self.card_has(card, &needles, mode, only) {
                        self.world.set_prop(card, "marked", &bool_text(on))?;
                    }
                }
            }
            Op::CountObjs {
                kind,
                has_of,
                part,
                layer,
            } => {
                let container = if has_of { Some(self.pop()?) } else { None };
                let n = if kind == ObjKind::Stack {
                    self.world.stacks.len()
                } else {
                    let parent = self.container_for(kind, container)?;
                    let layer = self.layer_meant(kind, parent, layer);
                    let mut list = self.numbered(parent, kind, layer);
                    if let Some(p) = &part {
                        list.retain(|c| self.world.is_part(*c, p));
                    }
                    list.len()
                };
                self.push(Value::typed(n.to_string(), Kind::Integer));
            }
            Op::CreateObj {
                kind,
                has_name,
                has_parent,
                part,
                widget,
            } => {
                let widget_kind = if widget { Some(self.pop()?) } else { None };
                let parent = if has_parent { Some(self.pop()?) } else { None };
                let name = if has_name { self.pop()? } else { String::new() };
                // A widget kind with a stand-in makes an instance of it, as
                // opening a stack does (WID-3, OXT-9).
                let part = match widget_kind.as_deref().and_then(|k| self.stand_in_for(k)) {
                    Some(def) => Some(def.name.clone()),
                    None => part,
                };
                let created = match &part {
                    Some(p) => self.create_part(p, &name, parent, 0)?,
                    None => self.create_object(kind, &name, parent)?,
                };
                // What the kind's template set (TPL-3).
                self.world.apply_template(created);
                // One with none keeps its kind, for scripts and for saving.
                if let (None, Some(k)) = (&part, &widget_kind) {
                    self.world.set_prop(created, "widgetkind", k)?;
                }
                let text = self.world.name_form(created, "long id");
                self.write_var("it", text.unwrap_or_default());
                // After `it` is set, which a new handler's frame would take:
                // each new instance, and the instances it contains, set
                // themselves up (WID-2).
                if part.is_some() {
                    for obj in self.world_tree(created).into_iter().rev() {
                        self.send_to_definition(obj, "OnCreate", Vec::new())?;
                    }
                }
            }
            // LYR-1
            Op::Relayer { place, layer } => {
                let target = self.pop()?;
                let control = self.pop()?;
                let id = self.world.lookup_ref(&control)?;
                let target = if layer {
                    self.world.at_layer(id, &target)?
                } else {
                    self.world.lookup_ref(&target)?
                };
                self.world.relayer(id, place, target)?;
            }
            // `place` and `remove` (OBJ-33)
            Op::PlaceGroup { on } => {
                let card = self.pop()?;
                let card = self.world.lookup_ref(&card)?;
                let group = self.pop()?;
                let group = self.world.lookup_ref(&group)?;
                let kind = |id| self.world.get(id).map(|o| o.kind);
                if !kind(group).is_some_and(crate::objects::is_group)
                    || kind(card) != Some(ObjKind::Card)
                {
                    return Err(XtError::new(
                        "Only a group can be placed on a card or removed",
                    ));
                }
                if self.world.stack_of(group) != self.world.stack_of(card) {
                    return Err(XtError::new(
                        "The group and the card must be in the same stack",
                    ));
                }
                self.world.set_shared(group, true)?;
                if on {
                    self.world.place(group, card, true);
                } else {
                    self.world.unplace(group, card);
                }
            }
            Op::DeleteObj => {
                let text = self.pop()?;
                // Several lines, as the selectedObjects gives them (SEL-8):
                // all are found before any is deleted.
                let refs: Vec<&str> = if text.contains('\n') {
                    text.lines().filter(|l| !l.trim().is_empty()).collect()
                } else {
                    vec![&text]
                };
                let mut ids = Vec::with_capacity(refs.len());
                for r in refs {
                    ids.push(self.world.lookup_ref(r)?);
                }
                for id in ids {
                    // A group deleted before it takes its parts with it.
                    if self.world.get(id).is_some() {
                        self.delete_object(id)?;
                    }
                }
            }
            Op::GoTo => {
                let text = self.pop()?;
                let id = self.world.lookup_ref(&text)?;
                let messages = self.go_to(id)?;
                self.push(messages);
            }
            Op::Logging => {
                let on = self.hints.get("logmessage").is_none_or(|m| !m.is_empty());
                self.push(bool_text(on));
            }
            Op::ClearSelected => self.clear_selected()?,
            Op::Compact => {
                let text = self.pop()?;
                self.stack_ref(&text)?;
            }
            Op::RevertRead => {
                let text = self.pop()?;
                let stack = self.stack_ref(&text)?;
                let main = self.world.mainstack(stack);
                let Some(path) = self.world.files.get(&main).cloned() else {
                    // OXT-Beyond throws such a stack away; here it stays.
                    self.result = "The stack has never been saved".into();
                    self.frame_mut().pc += REVERT_OPS;
                    return Ok(Flow::Continue);
                };
                self.require_url("file", &path, host)?;
                match host.open_stack(&path) {
                    Pending::Ready(tree) => self.finish_revert_read(stack, path, tree)?,
                    Pending::Later => {
                        return Ok(self.wait_for(Waiting::Revert { stack, path }));
                    }
                }
            }
            Op::RevertSwap => {
                let text = self.swap_reverted()?;
                self.push(text);
            }
            Op::Seek { relative } => {
                let name = self.pop()?;
                let n = to_number(&self.pop()?)?.trunc() as i64;
                let i = self
                    .file_index(&name)
                    .ok_or_else(|| XtError::new(format!("The file \"{name}\" isn't open")))?;
                let file = &mut self.files[i];
                let len = file.data.len() as i64;
                // Observed: below 0 is counted from the end.
                let at = match (relative, n < 0) {
                    (true, _) => file.pos as i64 + n,
                    (false, true) => len + n,
                    (false, false) => n,
                };
                file.pos = at.clamp(0, len) as usize;
            }
            Op::GoHistory(step) => {
                // HIS-2: the messages are for the next op, as `GoTo`'s.
                let count = to_number(&self.pop()?)? as i64;
                let world = &self.world;
                let card = self
                    .history
                    .step(world.current_card, step, count, |c| world.get(c).is_some());
                let messages = match card {
                    Some(card) => self.change_card(card)?,
                    None => String::new(),
                };
                self.push(messages);
            }
            Op::SendOpening => {
                let messages = self.pop()?;
                if let Some((first, rest)) = messages.split_once('\n') {
                    // Each handler runs before the next message is sent, so
                    // come back to this op for the rest.
                    if !rest.is_empty() {
                        self.push(rest.to_string());
                        self.frame_mut().pc -= 1;
                    }
                    let mut parts = first.split('\t');
                    let mut next = || parts.next().unwrap_or("");
                    let (name, card, background) = (next(), next(), next());
                    // GO-5: the close messages have run; now the card
                    // changes, and a queued visual effect plays, whether or
                    // not messages are locked. A card a closeCard handler
                    // deleted isn't gone to.
                    if name == SWITCH {
                        if let Ok(card) = self.world.lookup_ref(card) {
                            self.world.show(card);
                            if let Some(effect) = self.pending_effect.take() {
                                self.show_effect(effect);
                            }
                        }
                        return Ok(Flow::Continue);
                    }
                    // Locked messages aren't sent (LCK-1), nor are those of a
                    // card that a handler before this one deleted.
                    if let (false, Ok(card)) = (self.lock_messages, self.world.lookup_ref(card)) {
                        let args = match background {
                            "" => Vec::new(),
                            id => vec![Value::from(id)],
                        };
                        self.send_message_args(card, name, args, true)?;
                    }
                }
            }
            Op::Send => {
                let text = self.pop()?;
                let message = self.pop()?;
                let id = self.world.lookup_ref(&text)?;
                let (name, args) = split_message(&message)?;
                self.send_or_run(id, &name, args, &message)?;
            }
            Op::CallHandler => {
                // CAL-1, as OXT-Beyond 9.7.1 runs `call` (observed
                // 2026-12-11): `me` is the object called, `the target` the
                // caller's, the default stack unchanged, the handler's
                // value in the result, and an error when none is there.
                let text = self.pop()?;
                let message = self.pop()?;
                let caller = self.frames.last().and_then(|f| f.me);
                let id = if text.is_empty() {
                    caller
                        .or(self.world.current_card)
                        .ok_or_else(|| XtError::new("There is no current card"))?
                } else {
                    self.world.lookup_ref(&text)?
                };
                let (name, args) = split_message(&message)?;
                let target = self.frames.last().and_then(|f| f.target).or(caller);
                match self.find_handler(id, &name, None) {
                    Some((owner, handler)) => {
                        self.push_handler_frame(handler, args, owner, target, false)?;
                    }
                    None => {
                        return Err(XtError::new(format!(
                            "There is no handler for \"{name}\" to call"
                        )))
                    }
                }
            }
            Op::Dispatch { function, args } => {
                let text = self.pop()?;
                let mut values = Vec::with_capacity(args);
                for _ in 0..args {
                    values.push(self.pop_value()?);
                }
                values.reverse();
                let mut message = self.pop()?;
                // DSP-3: what it returns is in `the result`.
                if function {
                    message = function_key(&message);
                }
                let id = if text.is_empty() {
                    self.frames
                        .last()
                        .and_then(|f| f.me)
                        .or(self.world.current_card)
                        .ok_or_else(|| XtError::new("There is no current card"))?
                } else {
                    self.world.lookup_ref(&text)?
                };
                // DSP-1, DSP-2: "handled", or "unhandled" when no handler
                // is on the path; a handler that passes it off the end of
                // the path makes it "passed", as in LiveCode.
                let handled = self.find_handler(id, &message, None).is_some();
                self.write_var(
                    "it",
                    if handled { "handled" } else { "unhandled" }.to_string(),
                );
                if handled {
                    let depth = self.frames.len();
                    self.send_in_stack(id, &message, values, true)?;
                    if self.frames.len() > depth {
                        self.frame_mut().dispatched = true;
                    }
                }
            }
            Op::SendLater(unit) => {
                let amount = to_number(&self.pop()?)?;
                let text = self.pop()?;
                let message = self.pop()?;
                let target = self.world.lookup_ref(&text)?;
                let (name, args) = split_message(&message)?;
                let seconds = (unit_seconds(unit, amount)).clamp(0.0, 1.0e9);
                let id = self.next_timer;
                self.next_timer += 1;
                self.timers.push(Timer {
                    id,
                    due: host.now() + Duration::from_secs_f64(seconds),
                    target,
                    message: name,
                    args,
                    text: Some(message),
                });
                // The message's id, for `cancel` (TMR-3).
                self.result = Value::from(id.to_string());
            }
            Op::DebugDo => {
                let text = self.pop()?;
                let handler = self.do_handler(&text)?;
                self.debug_do(handler)?;
            }
            Op::DoScript => {
                let text = self.pop()?;
                let handler = self.do_handler(&text)?;
                self.push_borrowing_frame(handler, false)?;
            }
            Op::SelectObjects(count) => {
                let objects = self.pop_objects(count)?;
                // SEL-15: a card can be selected too, alone, as in OXT
                // (observed in OXT-Beyond 9.7.1, 2026-12-24: `select this
                // card` gives no error, and the selectedObjects is the card).
                let control = |id: &ObjId| matches!(self.world.get(*id), Some(o) if crate::objects::is_control(o.kind));
                let card =
                    |id: &ObjId| matches!(self.world.get(*id), Some(o) if o.kind == ObjKind::Card);
                let only_a_card = objects.len() == 1 && card(&objects[0]);
                if let Some(id) = objects
                    .iter()
                    .find(|id| !control(id))
                    .filter(|_| !only_a_card)
                {
                    return Err(XtError::new(format!(
                        "Only controls, or one card, can be selected, not {}",
                        self.world.name_form(*id, "name").unwrap_or_default()
                    )));
                }
                self.selection = None;
                self.selection_seq += 1;
                self.select_objects(objects)?;
            }
            Op::Group(count) => {
                let objects = match count {
                    0 => self.world.selected.clone(),
                    _ => self.pop_objects(count)?,
                };
                let group = self.world.group(&objects)?;
                let text = self.world.name_form(group, "long id");
                self.write_var("it", text.unwrap_or_default());
                if count == 0 {
                    self.select_objects(vec![group])?;
                }
            }
            Op::Ungroup { given } => {
                let groups = if given {
                    self.pop_objects(1)?
                } else {
                    self.world.selected.clone()
                };
                let mut parts = Vec::new();
                for group in groups {
                    parts.extend(self.world.ungroup(group)?);
                }
                if !given {
                    self.select_objects(parts)?;
                }
            }
            Op::CloneObj { invisible, named } => {
                let name = if named { Some(self.pop()?) } else { None };
                let reference = self.pop()?;
                let id = self.world.lookup_ref(&reference)?;
                let clone = self.clone_object(id)?;
                if let Some(name) = name {
                    self.world.set_prop(clone, "name", &name)?;
                }
                if invisible {
                    self.world.set_prop(clone, "visible", "false")?;
                }
                let text = self.world.name_form(clone, "long id");
                self.write_var("it", text.unwrap_or_default());
                // A card or a stack is shown, as a new one is.
                let shown = match self.world.get(clone).map(|o| o.kind) {
                    Some(ObjKind::Card) => true,
                    Some(ObjKind::Stack) => !invisible,
                    _ => false,
                };
                let messages = if shown {
                    self.go_to(clone)?
                } else {
                    String::new()
                };
                self.push(messages);
            }
            Op::CopyObj { count, to, cut } => {
                let to = if to { Some(self.pop()?) } else { None };
                let objects = match count {
                    0 => self.world.selected.clone(),
                    _ => self.pop_objects(count)?,
                };
                if objects.is_empty() {
                    // CPY-7: else the text selected in a field.
                    let Some((field, a, b)) = self.selection.filter(|(_, a, b)| a < b) else {
                        return Err(XtError::new("Nothing is selected to copy"));
                    };
                    let text = self.world.get_prop(field, "text")?;
                    let chosen: String = text.chars().skip(a).take(b - a).collect();
                    self.set_clipboard("text", Value::from(chosen), host)?;
                    if cut {
                        self.replace_selection("", Placement::Into)?;
                    }
                    return Ok(Flow::Continue);
                }
                let mut copied = Vec::new();
                for &id in &objects {
                    copied.push(self.world.copied(id)?);
                }
                if let Some(to) = to {
                    let to = self.world.lookup_ref(&to)?;
                    let mut made = Vec::new();
                    for c in &copied {
                        let id = self.add_copy(c, to)?;
                        made.extend(self.world.name_form(id, "long id"));
                    }
                    self.write_var("it", made.join("\n"));
                } else {
                    let svg = self.svg_of(&objects, host);
                    for id in objects {
                        // A group cut before it takes its controls with it.
                        if cut && self.world.get(id).is_some() {
                            self.delete_object(id)?;
                        }
                    }
                    self.copied = copied;
                    // Copied objects replace any text, as a clipboard holds
                    // one thing (CPY-4).
                    self.clipboard_data = Array::new();
                    self.clip.svg = svg;
                    self.clipboard_changed(host);
                }
            }
            // CPY-7: text goes where the insertion point is, in place of
            // what is selected.
            Op::Paste if self.copied.is_empty() => {
                let text = self.clipboard_text();
                if !text.is_empty() {
                    self.replace_selection(&text, Placement::Into)?;
                }
                self.push(String::new());
            }
            Op::Paste => {
                let (mut controls, mut messages) = (Vec::new(), String::new());
                let mut pasted = Vec::new();
                for c in self.copied.clone() {
                    let place = if c.is_card() {
                        self.world.current_stack
                    } else {
                        self.edited_group().or(self.world.current_card)
                    };
                    let place = place.ok_or_else(|| XtError::new("There is no current card"))?;
                    let id = self.add_copy(&c, place)?;
                    pasted.push(id);
                    if c.is_card() {
                        messages = self.go_to(id)?;
                    } else {
                        controls.push(id);
                    }
                }
                self.push(messages);
                if !controls.is_empty() {
                    self.select_objects(controls)?;
                }
                self.load_stand_ins(pasted)?;
            }
            Op::Select(what) => {
                let Some((kind, has_to, point)) = what else {
                    // `select empty`, `focus on nothing`: nothing has the
                    // focus (EVT-20).
                    self.focused = None;
                    self.selection = None;
                    self.selection_seq += 1;
                    self.select_objects(Vec::new())?;
                    return Ok(Flow::Continue);
                };
                let reference = self.pop()?;
                let field = self.world.lookup_ref(&reference)?;
                let one_line = kind == Some(ChunkKind::Line) && !has_to && point.is_none();
                if one_line && self.world.get(field).map(|o| o.kind) == Some(ObjKind::Button) {
                    let line = self.pop()?;
                    self.select_button_line(field, line.trim())?;
                    return Ok(Flow::Continue);
                }
                self.require_field(field)?;
                let text = self.world.get_prop(field, "text")?;
                let (a, b) = match kind {
                    None => (0, text.chars().count()),
                    Some(kind) => {
                        let to = if has_to { Some(self.pop()?) } else { None };
                        let from = self.pop()?;
                        // SEL-22: `select line empty of field 1`, how
                        // HyperCard stacks let go of a list's line.
                        if one_line && from.trim().is_empty() {
                            if self.is_list_field(field) {
                                self.world.set_prop(field, "hilitedline", "")?;
                            }
                            self.selection = None;
                            self.selection_seq += 1;
                            return Ok(Flow::Continue);
                        }
                        let from = to_index(&from)?;
                        // A list shows its line by its hilitedLine, as a
                        // click sets it (LFD-4).
                        if one_line && from > 0 && self.is_list_field(field) {
                            self.world
                                .set_prop(field, "hilitedline", &from.to_string())?;
                        }
                        let to = match to {
                            Some(t) => to_index(&t)?,
                            None => from,
                        };
                        // Half of a character can't be selected (CHK-28).
                        if kind == ChunkKind::CodeUnit {
                            let units = [(kind, Selector::Range(from, to))];
                            let found = chunk::char_range(&text, &units, self.delims(), 0);
                            let Some((a, b)) = found else {
                                return Err(XtError::new(
                                    "select: that chunk of the field does not exist",
                                ));
                            };
                            self.select_text(field, a, b, point)?;
                            return Ok(Flow::Continue);
                        }
                        let spans = chunk::spans(&text, kind, self.delims());
                        // A negative number counts from the end (CHK-12).
                        let n = spans.len() as i64;
                        let pick = |i: i64| {
                            let i = if i < 0 { n + i + 1 } else { i };
                            spans.get((i - 1).max(0) as usize).copied()
                        };
                        let (Some(s), Some(e)) = (pick(from), pick(to)) else {
                            return Err(XtError::new(
                                "select: that chunk of the field does not exist",
                            ));
                        };
                        // Byte offsets to character offsets.
                        (text[..s.0].chars().count(), text[..e.1].chars().count())
                    }
                };
                self.select_text(field, a, b, point)?;
            }
            Op::SelectChunk { steps, point } => {
                // `select last line of button 1` (SEL-23). An ordinal has
                // no operand, so the object is on top of the stack.
                if let ([(ChunkKind::Line, SelShape::Ordinal(o))], None) = (&steps[..], point) {
                    let reference = self.pop()?;
                    let object = self.world.lookup_ref(&reference)?;
                    if self.world.get(object).map(|o| o.kind) == Some(ObjKind::Button) {
                        let text = self.world.get_prop(object, "text")?;
                        let lines = text.lines().count();
                        let (line, _) = self.position_span(&Selector::Ordinal(*o), lines);
                        self.select_button_line(object, &line.to_string())?;
                        return Ok(Flow::Continue);
                    }
                    self.push(reference);
                }
                let Some((field, a, b)) = self.field_chunk(&steps, "")? else {
                    return Err(XtError::new(
                        "select: that chunk of the field does not exist",
                    ));
                };
                self.select_text(field, a, b, point)?;
            }
            Op::PutSelection(placement) => {
                // The selected characters of a field are replaced (or the
                // text goes before or after them), and the insertion point
                // ends up after the new text, as when typing (SEL-6). With
                // nothing selected, nothing happens.
                let value = self.pop()?;
                self.replace_selection(&value, placement)?;
            }
            Op::Grab => {
                let reference = self.pop()?;
                let obj = self.world.lookup_ref(&reference)?;
                if !self
                    .world
                    .get(obj)
                    .is_some_and(|o| crate::objects::is_control(o.kind))
                {
                    return Err(XtError::new("grab: only a control can be grabbed"));
                }
                // Only while the button is down, as a mouseDown handler has it.
                if self.mouse_down {
                    self.grabbed = Some(obj);
                }
            }
            Op::Focus => {
                let reference = self.pop()?;
                let obj = self.world.lookup_ref(&reference)?;
                // EVT-20: the focusedObject, for any control.
                if self
                    .world
                    .get(obj)
                    .is_some_and(|o| crate::objects::is_control(o.kind))
                {
                    self.focused = Some(obj);
                }
                if self
                    .world
                    .get(obj)
                    .is_some_and(|o| o.kind == ObjKind::Field)
                {
                    let end = self.world.get_prop(obj, "text")?.chars().count();
                    self.selection = Some((obj, end, end));
                    self.selection_seq += 1;
                }
            }
            Op::Find { mode, in_field } => {
                let only = if in_field {
                    let reference = self.pop()?;
                    let f = self.world.lookup_ref(&reference)?;
                    self.require_field(f)?;
                    Some(f)
                } else {
                    None
                };
                let text = self.pop()?;
                match self.find_text(&text, mode, only) {
                    Some((card, field, a, b)) => {
                        self.found = Some((field, a, b));
                        self.selection = Some((field, a, b));
                        self.selection_seq += 1;
                        self.result = Value::default();
                        // Go to the card it is on, as `go` does.
                        let messages = if self.world.current_card == Some(card) {
                            String::new()
                        } else {
                            self.go_to(card)?
                        };
                        self.push(messages);
                    }
                    None => {
                        self.found = None;
                        self.result = Value::from("not found");
                        self.push(String::new());
                    }
                }
            }
            Op::VisualEffect(effect) => self.queue_effect(effect),
            Op::ComputedEffect { words, now } => {
                let name = self.pop()?;
                // One libreXTalk doesn't know plays as plain, as an unknown
                // quoted one does (TOL-9), and the host gets a warning.
                let effect = match crate::effects::parse(&format!("{name} {words}")) {
                    Ok(effect) => effect,
                    Err(e) => {
                        self.warn_file(e.message, host);
                        "plain".to_string()
                    }
                };
                if now {
                    self.show_effect(effect);
                } else {
                    self.queue_effect(effect);
                }
            }
            Op::ShowEffect(effect) => self.show_effect(effect),
            Op::PlayStop => host.stop_sound(),
            Op::Play {
                kind,
                looping,
                has_tempo,
                has_notes,
            } => {
                if let Some(flow) = self.play(kind, looping, has_tempo, has_notes, host)? {
                    return Ok(flow);
                }
            }
            Op::Quit(coded) => {
                // QIT-1: every running script stops, and the host ends the
                // program if it can (a web page can't close itself).
                let code = if coded {
                    let v = self.pop()?;
                    let text = v.trim();
                    match text.parse::<i32>() {
                        Ok(n) => n,
                        Err(_) if text.is_empty() => 0,
                        Err(_) => {
                            return Err(XtError::new(format!(
                                "quit takes a whole number as its exit code, not \"{text}\""
                            )))
                        }
                    }
                } else {
                    0
                };
                host.quit(code);
                self.abort();
            }
            Op::Beep(counted) => {
                let times = if counted {
                    to_number(&self.pop()?)?.clamp(0.0, 100.0) as u32
                } else {
                    1
                };
                host.beep(times);
            }
            Op::LockScreen(on) => self.screen_lock(on),
            // VFX-16: the effect at the unlock plays in this rect only.
            Op::LockScreenIn => {
                let rect = self.pop()?;
                let rect = rect.trim();
                let sides = crate::objects::parse_rect(rect).ok_or_else(|| {
                    XtError::new(format!("\"{rect}\" isn't a rect: left,top,right,bottom"))
                })?;
                self.screen_lock(true);
                self.effect_rect = Some(sides.map(|n| n.to_string()).join(","));
            }
            Op::LockScreenFor => {
                let text = self.pop()?;
                let id = self.world.lookup_ref(&text)?;
                self.screen_lock(true);
                let kind = self.world.get(id).map(|o| o.kind);
                if !matches!(kind, Some(ObjKind::Stack | ObjKind::Card)) {
                    let rect = self.world.shown_prop_value(id, "rect").ok();
                    self.effect_rect = rect.map(|r| r.text().to_string());
                }
            }
            Op::Lock(what, on) => {
                self.set_lock(&what, on, host)?;
            }
            Op::Filter(what, keep, regex) => {
                let pattern = self.pop()?;
                let whole = self.pop_value()?;
                let case = self.frame_mut().text_rules.case_sensitive;
                // REX-4: unlike `matchText`, it follows the caseSensitive,
                // as in OpenXTalk (OXT-Beyond 9.7.1, 2026-12-25).
                let regex = match regex {
                    true => Some(crate::functions::pattern(&pattern, !case)?),
                    false => None,
                };
                let mut passed = Vec::new();
                for piece in self.filter_pieces(what, &whole) {
                    let matches = match &regex {
                        Some(regex) => {
                            let chars: Vec<char> = piece.text().chars().collect();
                            let found = regex.find(&chars, 0, false);
                            found.map_err(crate::functions::bad_pattern)?.is_some()
                        }
                        None => wildcard_match(&pattern, piece.text(), case),
                    };
                    passed.push(matches == keep);
                }
                let left = self.filtered(what, &whole, &passed);
                self.push(left);
            }
            Op::FilterSplit {
                what,
                whole,
                pieces,
            } => {
                let value = self.pop_value()?;
                let list = Array::from_list(self.filter_pieces(what, &value));
                self.write_var(&whole, value);
                self.write_var(&pieces, list);
            }
            Op::FilterJoin {
                what,
                whole,
                pieces,
                passed,
            } => {
                self.take_var(&pieces);
                let mut answers = Vec::new();
                if let Some(list) = self.take_var(&passed).as_array() {
                    for (_, answer) in list.iter() {
                        answers.push(to_bool(answer.text())?);
                    }
                }
                let whole = self.take_var(&whole);
                let left = self.filtered(what, &whole, &answers);
                self.push(left);
            }
            Op::BinaryDecode(vars) => {
                let data = self.pop_value()?;
                let formats = self.pop()?;
                let (values, filled) = crate::binfmt::decode(&formats, &data.bytes(), vars.len())?;
                for (name, value) in vars.iter().zip(values) {
                    if let Some(v) = value {
                        if is_constant(name) {
                            return Err(XtError::new(format!(
                                "binaryDecode can't put a value into the constant {name}"
                            )));
                        }
                        self.write_var(name, v);
                    }
                }
                self.push(filled.to_string());
            }
            Op::Match { places, vars } => {
                let pattern = self.pop()?;
                let text: Vec<char> = self.pop()?.chars().collect();
                let regex = crate::functions::pattern(&pattern, false)?;
                let found = regex
                    .find(&text, 0, false)
                    .map_err(crate::functions::bad_pattern)?;
                self.push(Value::typed(found.is_some().to_string(), Kind::Boolean));
                // REX-2: with no match the variables keep their values.
                // With one, those of a group that took no part, or of no
                // group, are made empty.
                if let Some(found) = found {
                    let mut values = Vec::new();
                    for group in 1..=vars.len() {
                        let place = found.get(group).copied().flatten();
                        match (places, place) {
                            (true, Some((a, b))) => {
                                values.extend([(a + 1).to_string(), b.to_string()]);
                            }
                            (true, None) => values.extend([String::new(), String::new()]),
                            (false, Some((a, b))) => values.push(text[a..b].iter().collect()),
                            (false, None) => values.push(String::new()),
                        }
                    }
                    for (name, value) in vars.iter().zip(values) {
                        if is_constant(name) {
                            return Err(XtError::new(format!(
                                "What was matched can't be put into the constant {name}"
                            )));
                        }
                        self.write_var(name, value);
                    }
                }
            }
            Op::Cancel => {
                let id = self.pop()?;
                // Cancelling a message already sent, or never sent, is fine.
                self.timers.retain(|t| t.id.to_string() != id.trim());
            }
            Op::Pass(name) => self.pass_message(&name)?,
            Op::PutObject(placement) => 'put: {
                let mut text = self.pop()?;
                let picture = self.pop_value()?;
                // IMG-22: `put url "binfile:sunset.pict" into image 1`, as
                // OpenXTalk scripts load pictures: the file's bytes become
                // the image's picture, kept whole.
                if chunk_of_field(&text).is_none() {
                    if let Ok(id) = self.world.lookup_ref(&text) {
                        if self.world.get(id).map(|o| o.kind) == Some(ObjKind::Image) {
                            if placement != Placement::Into {
                                return Err(XtError::new(
                                    "A picture can only be put into an image, not before or after it",
                                ));
                            }
                            self.world.set_prop_value(id, "text", picture)?;
                            break 'put;
                        }
                    }
                }
                let mut value = picture.into_text();
                let mut placement = placement;
                // `put "x" into the clickLine`: a line or characters of a
                // field, as `the clickLine` names them (EVT-6).
                if let Some((kind, sel, field)) = chunk_of_field(&text) {
                    let id = self.world.lookup_ref(&field)?;
                    self.require_text(id)?;
                    let old = self.world.get_prop(id, "text")?;
                    // The field's own line, as the clickLine counts it.
                    let field_delims = chunk::Delims::default();
                    value = chunk::put(&old, &[(kind, sel)], placement, &value, &field_delims, 0)?;
                    placement = Placement::Into;
                    text = field;
                }
                let id = self.world.lookup_ref(&text)?;
                self.require_text(id)?;
                let old = self.world.get_prop(id, "text")?;
                let updated = match placement {
                    Placement::Into => value,
                    Placement::Before => format!("{value}{old}"),
                    Placement::After => format!("{old}{value}"),
                };
                self.world.set_prop(id, "text", &updated)?;
            }
            Op::Neg => {
                let mut v = self.pop()?;
                // As in arithmetic, empty counts as 0 (OPR-7).
                if v.is_empty() {
                    v = "0".to_string();
                    self.warn(
                        "Empty is used as a number here, so it counts as 0".to_string(),
                        host,
                    );
                }
                if self.frame_mut().text_rules.octals {
                    v = octal(&v).unwrap_or(v);
                }
                let n = to_number(&v)?;
                self.push(Value::typed(format_number(-n), Kind::Real));
            }
            Op::Not => {
                let v = self.pop()?;
                let b = self.condition(&v, host)?;
                self.push(boolean(!b));
            }
            Op::Bin(op) => {
                let right = self.pop_value()?;
                let left = self.pop_value()?;
                // An array that holds something isn't empty, and equals only
                // an array of the same (VAL-19), though as text it is empty.
                if matches!(op, BinOp::Eq | BinOp::Ne) {
                    let holds = |v: &Value| v.as_array().is_some_and(|a| !a.is_empty());
                    if holds(&left) || holds(&right) {
                        let same = match (left.as_array(), right.as_array()) {
                            (Some(a), Some(b)) => a == b,
                            _ => false,
                        };
                        let answer = bool_str(same == (op == BinOp::Eq));
                        self.push(Value::typed(answer, Kind::Boolean));
                        return Ok(Flow::Continue);
                    }
                }
                // BIN-12: data joined to data is data, so `arrayEncode` and the
                // like still know it as bytes.
                if op == BinOp::Concat && left.is_data() && right.is_data() {
                    let mut bytes = left.bytes().into_owned();
                    bytes.extend_from_slice(&right.bytes());
                    self.push(Value::from(bytes));
                    return Ok(Flow::Continue);
                }
                let (mut left, mut right) = (left.into_text(), right.into_text());
                // Empty counts as 0 in arithmetic, as in OpenXTalk and
                // LiveCode (OPR-7): `item 3 of tRect - 5` with no rect goes
                // on. A development host hears of it, as of a missing chunk.
                if is_arithmetic(op) {
                    for side in [&mut left, &mut right] {
                        if side.is_empty() {
                            *side = "0".to_string();
                            self.warn(
                                "Empty is used as a number here, so it counts as 0".to_string(),
                                host,
                            );
                        }
                    }
                }
                // VAL-21: what is joined stays as it is.
                let joins = matches!(op, BinOp::Concat | BinOp::ConcatSpace);
                if self.frame_mut().text_rules.octals && !joins {
                    for side in [&mut left, &mut right] {
                        if let Some(n) = octal(side) {
                            *side = n;
                        }
                    }
                }
                let frame = self.frame_mut();
                let v = binary(op, &left, &right, &frame.number_format, frame.text_rules)?;
                // How the result was made, for `is strictly` (TYP-3).
                self.push(match op {
                    BinOp::Concat | BinOp::ConcatSpace => Value::from(v),
                    op if is_arithmetic(op) => Value::typed(v, Kind::Real),
                    _ => Value::typed(v, Kind::Boolean),
                });
            }
            Op::Message => {
                let v = self.pop()?;
                host.message(&v);
                // The message box holds what was put last (MSG-1).
                self.message_box = v;
                // Where windows are shown, the message box stack shows it
                // too (MSG-3): the library's handler, through the message
                // path of the current card, so a stack can change it.
                if host.shows_windows() {
                    if let Some(card) = self.world.current_card {
                        self.send_message_args(card, "messageBoxShowValue", Vec::new(), true)?;
                    }
                }
            }
            Op::Jump(target) => self.frame_mut().pc = target,
            Op::JumpIfFalse(target) => {
                let v = self.pop()?;
                if !self.condition(&v, host)? {
                    self.frame_mut().pc = target;
                }
            }
            Op::Call {
                name,
                argc,
                value,
                refs,
            } => {
                let depth = self.frames.len();
                // LOG-1: `log` calls the handler the logMessage names.
                let logs = !value && name.eq_ignore_ascii_case("log");
                let name = match self.hints.get("logmessage") {
                    Some(to) if logs => to.clone(),
                    _ => name,
                };
                self.call(&name, argc, value, host)?;
                if let Some(flow) = self.call_wait.take() {
                    return Ok(flow);
                }
                if let Some(refs) = refs {
                    self.note_references(depth, &refs);
                }
            }
            Op::Return => self.do_return()?,
            Op::ReturnFor { error } => self.do_return_for(error)?,
            Op::ExitToTop => self.abort(),
            Op::Wait(unit) => {
                let v = self.pop()?;
                let n = to_number(&v)?;
                let seconds = unit_seconds(unit, n);
                if seconds > 0.0 {
                    let capped = seconds.min(1.0e9);
                    return Ok(Flow::Sleep(Duration::from_secs_f64(capped)));
                }
            }
            Op::Yield { messages } => {
                let mut pause = Duration::from_millis(16);
                if messages {
                    self.frame_mut().with_messages = true;
                    // A message sent `in` some time that is due runs now,
                    // and the condition is looked at again after it.
                    match self.timer_while_waiting(host)? {
                        None => return Ok(Flow::Continue),
                        Some(next) => pause = pause.min(next),
                    }
                }
                return Ok(Flow::Sleep(pause));
            }
            Op::Deadline(unit) => {
                let n = to_number(&self.pop()?)?;
                let seconds = unit_seconds(unit, n).clamp(0.0, 1.0e9);
                let deadline = host.now().as_secs_f64() + seconds;
                self.push(Value::from(deadline.to_string()));
            }
            Op::WaitDeadline => {
                let deadline = self
                    .frames
                    .last()
                    .and_then(|f| f.stack.last())
                    .map(|v| v.text().parse::<f64>().unwrap_or(0.0))
                    .unwrap_or(0.0);
                let left = deadline - host.now().as_secs_f64();
                // Under a millisecond counts as done: the deadline is an
                // f64 of the clock, so what's left can be too small to
                // sleep (it rounds to nothing), and a clock that moves
                // only when the host sleeps would never get there.
                if left < 0.001 {
                    self.pop()?;
                } else {
                    // Here again when the handler goes on: events that ran
                    // meanwhile don't shorten or end the wait.
                    let frame = self.frame_mut();
                    frame.pc -= 1;
                    frame.with_messages = true;
                    // Messages sent `in` some time run meanwhile too, such
                    // as the steps of a move without waiting.
                    let pause = match self.timer_while_waiting(host)? {
                        None => return Ok(Flow::Continue),
                        Some(next) => next.min(Duration::from_secs_f64(left)),
                    };
                    return Ok(Flow::Sleep(pause));
                }
            }
        }
        Ok(Flow::Continue)
    }

    /// What the host has for us (SCK-2, URL-17), as messages due at once.
    fn take_host_events(&mut self, host: &mut dyn Host) {
        self.take_web_news(host);
        for event in host.poll_events() {
            self.host_event(event);
        }
    }

    /// An event from a host that is told of it, as a page is, rather than
    /// asked with `poll_events` (SCK-2, MID-6). It is sent by a later `run`,
    /// when nothing else runs, in the order they came. One for an object
    /// that is gone is dropped.
    pub fn host_event(&mut self, event: HostEvent) {
        if let Ok(target) = self.world.lookup_ref(&event.target) {
            let id = self.next_timer;
            self.next_timer += 1;
            self.timers.push(Timer {
                id,
                due: Duration::ZERO,
                target,
                message: event.message,
                args: event.args,
                text: None,
            });
        }
    }

    /// In `wait ... with messages` (CTL-14): send the earliest message sent
    /// `in` some time, if it is due, on top of the waiting handler, and
    /// answer `None`; else how long until one is due (a long time if none).
    fn timer_while_waiting(&mut self, host: &mut dyn Host) -> Result<Option<Duration>, XtError> {
        self.take_host_events(host);
        // The host still expects some: look again soon, as when idle.
        let longest = match host.expects_events() {
            true => host.event_pause(),
            false => Duration::from_secs(3600),
        };
        let Some(i) = self.earliest_timer() else {
            return Ok(Some(longest));
        };
        let now = host.now();
        if self.timers[i].due > now {
            return Ok(Some(longest.min(self.timers[i].due - now)));
        }
        let timer = self.timers.remove(i);
        if self.world.get(timer.target).is_some() {
            self.send_timer(timer)?;
        }
        Ok(None)
    }

    // ----- frames and calls ------------------------------------------------

    fn frame_mut(&mut self) -> &mut Frame {
        self.frames.last_mut().expect("a handler is running")
    }

    /// Push a value. Text converts on its own (`impl Into<Value>`), so most
    /// ops can keep pushing a `String`.
    fn push(&mut self, value: impl Into<Value>) {
        self.frame_mut().stack.push(value.into());
    }

    /// Pop a value as text: what almost every op works on. An array becomes
    /// empty text (VAL-12).
    fn pop(&mut self) -> Result<String, XtError> {
        Ok(self.pop_value()?.into_text())
    }

    /// Pop a whole value, array or text, for the few ops that pass values
    /// along unchanged: storing, calling, and returning.
    fn pop_value(&mut self) -> Result<Value, XtError> {
        self.frame_mut()
            .stack
            .pop()
            .ok_or_else(|| XtError::new("Internal error: the value stack is empty"))
    }

    /// Find the innermost open `try`, anywhere on the stack of handlers. If
    /// there is one, unwind to it, store the message, and jump to its catch
    /// block. Returns false if no `try` is open.
    fn try_catch(&mut self, err: &XtError) -> bool {
        let index = self.frames.iter().rposition(|f| !f.tries.is_empty());
        // Not in a script paused below the debugger's own handlers.
        let Some(index) = index.filter(|i| *i >= self.debug_floor()) else {
            return false;
        };
        while self.frames.len() > index + 1 {
            self.pop_frame();
        }
        let entry = match self.frames[index].tries.pop() {
            Some(entry) => entry,
            None => return false,
        };
        let marking = self.frames[index].marking.take();
        self.end_marking(marking);
        let frame = &mut self.frames[index];
        frame.stack.truncate(entry.depth);
        frame.pc = entry.catch_at;
        if !entry.var.is_empty() {
            self.write_var(&entry.var, err.message.clone());
        }
        true
    }

    /// What `filter` tests, one by one (FLT-1, FLT-2): the lines or items
    /// of a text, or an array's keys or elements. Text has no keys.
    ///
    /// Unlike the chunks (CHK-18), a delimiter at the very end has an empty
    /// piece after it, so it stays when that piece passes, as in OpenXTalk:
    /// `filter items of "a,b," with "*"` leaves `a,b,` (OXT-Beyond 9.7.1,
    /// 2026-12-25).
    fn filter_pieces(&self, what: FilterWhat, whole: &Value) -> Vec<Value> {
        match (what, whole.as_array()) {
            (FilterWhat::Chunk(_), _) if whole.text().is_empty() => Vec::new(),
            (FilterWhat::Chunk(kind), _) => whole
                .text()
                .split(self.delims().of(kind).unwrap_or("\n"))
                .map(Value::from)
                .collect(),
            (FilterWhat::Keys, Some(a)) => a.keys().map(Value::from).collect(),
            (FilterWhat::Elements, Some(a)) => a.iter().map(|(_, v)| v.clone()).collect(),
            (_, None) => Vec::new(),
        }
    }

    /// What `filter` leaves of `whole`: the pieces whose answer is true.
    fn filtered(&self, what: FilterWhat, whole: &Value, passed: &[bool]) -> Value {
        if let FilterWhat::Chunk(kind) = what {
            let delim = self.delims().of(kind).unwrap_or("\n").to_string();
            let pieces = whole.text().split(delim.as_str()).enumerate();
            let kept: Vec<&str> = pieces
                .filter(|(i, _)| passed.get(*i) == Some(&true))
                .map(|(_, piece)| piece)
                .collect();
            return Value::from(kept.join(&delim));
        }
        let mut left = Array::new();
        if let Some(a) = whole.as_array() {
            for (_, (key, value)) in a
                .iter()
                .enumerate()
                .filter(|(i, _)| passed.get(*i) == Some(&true))
            {
                left.set(key, value.clone());
            }
        }
        Value::from(left)
    }

    /// Pop the operands a selector needs and build it.
    /// Pop the operands of a chunk of a field (STY-3): the field and the
    /// character range the chunk covers, if it exists.
    fn field_chunk(
        &mut self,
        steps: &[(ChunkKind, SelShape)],
        name: &str,
    ) -> Result<Option<(ObjId, usize, usize)>, XtError> {
        // No steps: the selection (STY-9). With nothing selected there is
        // nothing to read or change, but the line the caret is in (PAR-2).
        if steps.is_empty() {
            let line = crate::styles::is_line_attribute(name);
            return Ok(self.selection.filter(|(_, a, b)| a < b || line));
        }
        let mut selectors = Vec::with_capacity(steps.len());
        for (_, shape) in steps.iter().rev() {
            selectors.push(self.pop_selector(*shape)?);
        }
        selectors.reverse();
        let reference = self.pop()?;
        let field = self.world.lookup_ref(&reference)?;
        if self.world.get(field).map(|o| o.kind) != Some(ObjKind::Field) {
            return Err(XtError::new("Only the text of a field has styles"));
        }
        let text = self.world.get_prop(field, "text")?;
        let path: Vec<(ChunkKind, Selector)> =
            steps.iter().map(|(kind, _)| *kind).zip(selectors).collect();
        let rand = self.next_random();
        Ok(chunk::char_range(&text, &path, self.delims(), rand).map(|(a, b)| (field, a, b)))
    }

    /// Select characters `a` to `b` of a field, or only the place before
    /// (`Some(false)`) or after (`Some(true)`) them (SEL-1).
    fn select_text(
        &mut self,
        field: ObjId,
        a: usize,
        b: usize,
        point: Option<bool>,
    ) -> Result<(), XtError> {
        let (a, b) = match point {
            Some(false) => (a, a),
            Some(true) => (b, b),
            None => (a, b),
        };
        self.selection = Some((field, a, b));
        self.selection_seq += 1;
        // Selecting text lets go of the objects (SEL-8).
        self.select_objects(Vec::new())
    }

    fn pop_selector(&mut self, shape: SelShape) -> Result<Selector, XtError> {
        Ok(match shape {
            SelShape::Ordinal(o) => Selector::Ordinal(o),
            SelShape::At => {
                let i = to_index(&self.pop()?)?;
                Selector::Index(i)
            }
            SelShape::Range => {
                let last = to_index(&self.pop()?)?;
                let first = to_index(&self.pop()?)?;
                Selector::Range(first, last)
            }
        })
    }

    /// The first and last positions a selection names among `n` elements
    /// (ARR-17), counted from 1; negative numbers count from the end, and
    /// the ordinals mean what they do for chunks (CHK-4).
    fn position_span(&mut self, sel: &Selector, n: usize) -> (i64, i64) {
        let n = n as i64;
        let from_end = |p: i64| if p < 0 { n + 1 + p } else { p };
        match sel {
            Selector::Index(i) => (from_end(*i), from_end(*i)),
            Selector::Range(a, b) => (from_end(*a), from_end(*b)),
            Selector::Ordinal(o) => {
                let p = match o {
                    Ordinal::Nth(k) => *k as i64,
                    Ordinal::Last => n,
                    Ordinal::Middle if n == 0 => 0,
                    Ordinal::Middle => n / 2 + 1,
                    Ordinal::Any if n == 0 => 0,
                    Ordinal::Any => (self.next_random() % n as u64) as i64 + 1,
                };
                (p, p)
            }
        }
    }

    /// The list to change by position (ARR-17): taken out of the variable
    /// `var`, so it has one owner and changes in place, or popped. Empty,
    /// or a variable never set, starts a list; text is refused and left as
    /// it is.
    fn take_list(&mut self, var: Option<&str>) -> Result<Array, XtError> {
        let is_text = |v: &Value| !v.is_array() && (v.is_data() || !v.text().is_empty());
        let value = match var {
            Some(name) => {
                if self
                    .lookup_var(&name.to_lowercase())
                    .is_some_and(|v| is_text(&v))
                {
                    return Err(not_a_list());
                }
                self.take_var(name)
            }
            None => {
                let value = self.pop_value()?;
                if is_text(&value) {
                    return Err(not_a_list());
                }
                value
            }
        };
        Ok(match value {
            Value::Array(a) => Rc::unwrap_or_clone(a),
            _ => Array::new(),
        })
    }

    /// Put a list changed by position back: into `var`, or on the stack.
    fn give_list(&mut self, var: Option<&str>, array: Array) {
        match var {
            Some(name) => self.write_var(name, Value::from(array)),
            None => self.push(array),
        }
    }

    /// A moment in a date format (DAT-1), the system forms from the host
    /// when it has them (DAT-9).
    fn show_date(&self, utc: i64, format: crate::datetime::Format, host: &mut dyn Host) -> String {
        if let crate::datetime::Format::System(form) = format {
            if let Some(text) = host.system_date(form, utc) {
                return text;
            }
        }
        crate::datetime::format(utc, host.utc_offset(), format, self.twelve_hour)
    }

    fn next_random(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    fn call(
        &mut self,
        name: &str,
        argc: usize,
        wants_value: bool,
        host: &mut dyn Host,
    ) -> Result<(), XtError> {
        // Arguments keep their whole value, so an array can be passed.
        let mut args = Vec::with_capacity(argc);
        for _ in 0..argc {
            args.push(self.pop_value()?);
        }
        args.reverse();

        // A message starts at the object whose script is running. From loose
        // statements it starts at the current card, like the message box does.
        let me = self.frames.last().and_then(|f| f.me);
        let base = me.or(self.world.current_card);
        let dynamic = me.map(|me| self.dynamic_path(me)).unwrap_or_default();
        // A function call finds only functions, and a command only commands
        // (HND-21).
        let find = |key: &str| match base {
            Some(start) => self
                .find_handler_from(start, key, None, &dynamic)
                .map(|(owner, handler, _)| (owner, handler)),
            None => self.loose_or_library(key),
        };
        let key = if wants_value {
            function_key(name)
        } else {
            name.to_lowercase()
        };
        let found = self.own_private(&key).or_else(|| find(&key));
        // `the NAME` with no handler NAME: a `getProp NAME` handler (PRP-7).
        if found.is_none() && wants_value && args.is_empty() {
            let key = handler_key(name, Some(PropHandler::Get));
            if let Some((owner, handler)) = find(&key) {
                let call = PropCall {
                    obj: None,
                    prop: name.to_lowercase(),
                    key: None,
                    kind: PropHandler::Get,
                    value: Value::default(),
                };
                return self.push_prop_frame(handler, owner, call);
            }
        }
        match found {
            Some((owner, handler)) => {
                self.push_handler_frame(handler, args, owner, base, wants_value)
            }
            None => {
                // `JSONToArray` and `ArrayToJSON` take and give whole
                // values, so they are not among the text-only built-ins.
                // A native standard-library function (LIB-6).
                if let Some((_, function)) = self.natives.get(&name.to_lowercase()) {
                    let function = Rc::clone(function);
                    let value = function(&args)?;
                    if wants_value {
                        self.push(value);
                    } else {
                        self.result = value;
                    }
                    return Ok(());
                }
                // The Internet library's words (URL-17 to URL-20).
                if internet::has(name, wants_value) {
                    return self.internet_call(name, &args, wants_value, host);
                }
                // A library outside the engine (FGN-1).
                if let Some((library, function)) = self.foreign.get(&name.to_lowercase()) {
                    let (library, function) = (*library, *function);
                    return self.call_foreign(library, function, args, wants_value, host);
                }
                if wants_value {
                    if let Some(value) = json_function(name, &args)? {
                        self.push(value);
                        return Ok(());
                    }
                    if let Some(value) = binary_function(name, &args)? {
                        self.push(value);
                        return Ok(());
                    }
                }
                if wants_value {
                    let frame = self.frames.last();
                    let format = frame.map(|f| f.number_format.clone()).unwrap_or_default();
                    if let Some(value) = crate::functions::call(name, &args, &format)? {
                        self.push(value);
                        return Ok(());
                    }
                    match name.to_lowercase().as_str() {
                        "randombytes" => return self.push_random_bytes(&args, host),
                        "uuid" => return self.push_uuid(&args, host),
                        "merge" => return self.merge(&args),
                        MERGE_PIECE => return self.merge_piece(&args),
                        _ => {}
                    }
                }
                // `value(tExpression)` evaluates xTalk text in the current
                // handler's variables (DO-2).
                if wants_value && name.eq_ignore_ascii_case("value") {
                    if args.is_empty() || args.len() > 2 {
                        return Err(XtError::new(format!(
                            "value expects 1 or 2 argument(s) but got {}",
                            args.len()
                        )));
                    }
                    // `value(expr, object)`: evaluated as if in that
                    // object's script, with `me` the object (DO-3).
                    let context = match args.get(1) {
                        Some(r) => Some(self.world.lookup_ref(r.text())?),
                        None => None,
                    };
                    let source = format!("return {}", args[0].text());
                    let bad = |m: &str| XtError::new(format!("value can't evaluate that: {m}"));
                    let script = parse_script_with(&source, &self.part_names())
                        .map_err(|e| bad(&e.message))?;
                    let single_return = script.handlers.is_empty()
                        && script.main.len() == 1
                        && matches!(script.main[0].kind, StmtKind::Return(Some(_)));
                    if !single_return {
                        return Err(bad("it is not one expression"));
                    }
                    let handler = compile_handler("<value>", &[], &script.main);
                    self.push_borrowing_frame(handler, true)?;
                    if let Some(obj) = context {
                        self.frame_mut().me = Some(obj);
                        self.frame_mut().part = None;
                        self.frame_mut().script_of = None;
                    }
                    return Ok(());
                }
                // `controlAtLoc(point)`, `controlAtScreenLoc(point)`,
                // `globalLoc(point)`, `localLoc(point)` (WIN-39).
                if wants_value {
                    if let Some(value) = self.location_function(name, &args)? {
                        self.push(value);
                        return Ok(());
                    }
                    if let Some(value) = self.font_function(name, &args) {
                        self.push(value);
                        return Ok(());
                    }
                    if let Some(value) = self.pack_function(name, &args)? {
                        self.push(value);
                        return Ok(());
                    }
                }
                // `shell(command)` runs a command and waits for it.
                // `files(path)` and `folders(path)` (FLD-2), as LiveCode 8
                // has them; with no path, the default folder.
                if wants_value
                    && (name.eq_ignore_ascii_case("files") || name.eq_ignore_ascii_case("folders"))
                {
                    let path = match args.first() {
                        Some(p) if !p.text().trim().is_empty() => {
                            self.resolve_path(p.text().trim(), host)
                        }
                        _ => self.default_folder(host),
                    };
                    let folders = name.eq_ignore_ascii_case("folders");
                    self.call_wait = self.list_folder(&path, folders, false, host)?;
                    return Ok(());
                }
                // `volumes()`, `commandArguments(2)` (SYS-3): after the
                // handlers, so a script's own function of the name is used.
                if let Some(word) = system_word(name).filter(|_| wants_value) {
                    let finds = word == "applicationpath";
                    let most = usize::from(finds || word == "commandarguments");
                    if args.len() > most {
                        return Err(XtError::new(format!(
                            "{name} expects {most} argument(s) but got {}",
                            args.len()
                        )));
                    }
                    // ENV-5: it tells which files there are, as `there is a
                    // file` does.
                    if finds {
                        self.require(Capability::Files, host)?;
                    }
                    let index = args.first().map(|v| v.text().trim().to_string());
                    self.call_wait = self.system_fact(word, index, host);
                    return Ok(());
                }
                if let Some(word) = address_word(name).filter(|_| wants_value) {
                    self.call_wait = self.address(word, args.as_slice(), host)?;
                    return Ok(());
                }
                // EVT-24
                if wants_value && name.eq_ignore_ascii_case("flushevents") {
                    let [kind] = args.as_slice() else {
                        return Err(XtError::new(format!(
                            "flushEvents expects 1 argument(s) but got {}",
                            args.len()
                        )));
                    };
                    host.flush_events(kind.text().trim());
                    self.push("");
                    return Ok(());
                }
                if wants_value && name.eq_ignore_ascii_case("shell") {
                    if args.len() != 1 {
                        return Err(XtError::new(format!(
                            "shell expects 1 argument(s) but got {}",
                            args.len()
                        )));
                    }
                    let command = args[0].text();
                    self.require(Capability::Shell, host)?;
                    if !host.allow_shell("shell", command) {
                        return Err(XtError::new("The host does not allow shell commands"));
                    }
                    // SHL-1: a host that runs it itself (the native app).
                    if let Some(pending) = host.run_shell("shell", command) {
                        match pending {
                            Pending::Ready(done) => self.finish_shell(done),
                            Pending::Later => self.call_wait = Some(self.wait_for(Waiting::Shell)),
                        }
                        return Ok(());
                    }
                    let output = shell::run_blocking("shell", command, &self.environment)?;
                    self.result = output.status.to_string().into();
                    self.push(output.stdout);
                    return Ok(());
                }
                // PNT-32: `brushSVG(n, color)`, a brush's picture as SVG, for
                // palettes that show the brushes: MetaCard's 1 to 36, the
                // tonal ones, or an image's, in the color (black if none),
                // each pixel as covered as the brush covers it.
                if wants_value && name.eq_ignore_ascii_case("brushsvg") {
                    let number = args
                        .first()
                        .and_then(|v| v.text().trim().parse::<f64>().ok())
                        .unwrap_or(0.0) as i64;
                    let color = args
                        .get(1)
                        .map(|v| v.text().to_string())
                        .unwrap_or_default();
                    let svg = self.brush_svg(number, &color).unwrap_or_default();
                    self.push(svg);
                    return Ok(());
                }
                // `hostInfo(key)`: only the standard library may ask the
                // host (LIB-4); anyone else gets a clear error.
                if wants_value && name.eq_ignore_ascii_case("hostinfo") {
                    if !self.frames.last().is_some_and(|f| f.handler.trusted) {
                        return Err(XtError::new(
                            "hostInfo() can only be used by the standard library",
                        ));
                    }
                    let key = args
                        .first()
                        .map(|v| v.text().to_string())
                        .unwrap_or_default();
                    let value = host.host_info(&key).unwrap_or_default();
                    self.push(value);
                    return Ok(());
                }
                // `xtWarn text` (WIN-41): the standard library warns of what
                // it did to the person's work. Without a handler and line:
                // they would be the library's, not the person's.
                if !wants_value
                    && name.eq_ignore_ascii_case("xtwarn")
                    && self.frames.last().is_some_and(|f| f.handler.trusted)
                {
                    host.warn(&Warning {
                        message: args
                            .first()
                            .map(|v| v.text().to_string())
                            .unwrap_or_default(),
                        handler: String::new(),
                        line: None,
                    });
                    return Ok(());
                }
                // EVT-16: `mouse(3)`, whether that button is down; 1 is the
                // main one, as in `the mouse`.
                if wants_value && name.eq_ignore_ascii_case("mouse") {
                    let button = match args.first().map(|v| v.text().trim().to_string()) {
                        None => 1,
                        Some(n) => n.parse::<u8>().map_err(|_| {
                            XtError::new(format!(
                                "mouse needs a button's number (1, 2, or 3), not \"{n}\""
                            ))
                        })?,
                    };
                    let down = match button {
                        1 => self.mouse_down,
                        n => n > 0 && self.held_button == n,
                    };
                    self.push(if down { "down" } else { "up" });
                    return Ok(());
                }
                // `undo` and `redo` (EDM-10), when no script handles them.
                if !wants_value && name.eq_ignore_ascii_case("undo") {
                    self.undo()?;
                    return Ok(());
                }
                if !wants_value && name.eq_ignore_ascii_case("redo") {
                    self.redo()?;
                    return Ok(());
                }
                if !wants_value && name.eq_ignore_ascii_case("xtSetAside") {
                    if !self.frames.last().is_some_and(|f| f.handler.trusted) {
                        return Err(XtError::new(
                            "xtSetAside can only be used by the standard library",
                        ));
                    }
                    let list = args
                        .first()
                        .map(|v| v.text().to_string())
                        .unwrap_or_default();
                    return self.set_aside_listed(&list);
                }
                // For `resolve image` (IMG-8), in the standard library.
                if wants_value
                    && name.eq_ignore_ascii_case("xtFindImage")
                    && self.frames.last().is_some_and(|f| f.handler.trusted)
                {
                    let text = |i: usize| args.get(i).map(|v| v.text().to_string());
                    let owner = self.world.lookup_ref(&text(0).unwrap_or_default())?;
                    let image = text(1).unwrap_or_default();
                    let found = if text(2).as_deref() == Some("true") {
                        let id = image.trim().parse().ok();
                        id.and_then(|n| self.image_by_id(owner, n))
                    } else {
                        self.image_by_name(owner, &image)
                    };
                    let found = found.and_then(|id| self.world.ref_string(id));
                    self.push(found.unwrap_or_default());
                    return Ok(());
                }
                // For `flip` and `rotate` (IMG-10, IMG-11).
                if wants_value
                    && name.eq_ignore_ascii_case("xtTurnPixels")
                    && self.frames.last().is_some_and(|f| f.handler.trusted)
                {
                    let text = |i: usize| args.get(i).map(|v| v.text().to_string());
                    let how = text(1).unwrap_or_default();
                    // No image: what the select tool chose (PNT-21).
                    if text(0).is_none_or(|t| t.is_empty()) {
                        let turned = self.turn_selection(&how)?;
                        self.push(bool_text(turned));
                        return Ok(());
                    }
                    let image = self.world.lookup_ref(&text(0).unwrap_or_default())?;
                    match how.as_str() {
                        "horizontal" | "vertical" => self.flip_image(image, how == "horizontal")?,
                        _ => {
                            let degrees = how.trim().parse::<f64>().ok();
                            let degrees = degrees.filter(|d| d.is_finite()).ok_or_else(|| {
                                XtError::new(format!(
                                    "rotate: \"{how}\" is not a number of degrees"
                                ))
                            })?;
                            self.rotate_image(image, degrees)?;
                        }
                    }
                    self.push(String::new());
                    return Ok(());
                }
                // For `the text of frame 3 of image "Car"` (IMG-20), in the
                // standard library; with a value, it is set.
                if wants_value
                    && name.eq_ignore_ascii_case("xtFrameOf")
                    && self.frames.last().is_some_and(|f| f.handler.trusted)
                {
                    let text = |i: usize| args.get(i).map(|v| v.text().to_string());
                    let image = self.world.lookup_ref(&text(0).unwrap_or_default())?;
                    let (number, what) = (text(1).unwrap_or_default(), text(2).unwrap_or_default());
                    let what = what.to_lowercase();
                    if let Some(value) = args.get(3) {
                        self.set_frame_data(image, &number, &what, value)?;
                        self.push(String::new());
                        return Ok(());
                    }
                    let found = self.frame_data(image, &number, &what)?;
                    if found.is_none() {
                        self.warn(
                            format!(
                                "There is no frame {number} in that image, so it reads as empty"
                            ),
                            host,
                        );
                    }
                    self.push(found.unwrap_or_default());
                    return Ok(());
                }
                // For `export` of a turned image (IMG-19): what it shows.
                if wants_value
                    && name.eq_ignore_ascii_case("xtShownPicture")
                    && self.frames.last().is_some_and(|f| f.handler.trusted)
                {
                    let image = args.first().map(|v| v.text().to_string());
                    let image = self.world.lookup_ref(&image.unwrap_or_default())?;
                    let pixels = self.image_pixels(image)?;
                    let png = self.codec.as_ref().map(|c| c.encode_png(&pixels));
                    self.push(Value::from(png.unwrap_or_default()));
                    return Ok(());
                }
                // For `crop` (IMG-9), which the library's handler reads.
                if wants_value
                    && name.eq_ignore_ascii_case("xtCropPixels")
                    && self.frames.last().is_some_and(|f| f.handler.trusted)
                {
                    let text = |i: usize| args.get(i).map(|v| v.text().to_string());
                    let image = self.world.lookup_ref(&text(0).unwrap_or_default())?;
                    let rect = text(1).unwrap_or_default();
                    let sides: Result<Vec<f64>, _> =
                        rect.split(',').map(|n| n.trim().parse::<f64>()).collect();
                    let sides = sides.ok().and_then(|s| <[f64; 4]>::try_from(s).ok());
                    let sides = sides.ok_or_else(|| {
                        XtError::new(format!("crop: \"{rect}\" is not left,top,right,bottom"))
                    })?;
                    self.crop_image(image, sides)?;
                    self.push(String::new());
                    return Ok(());
                }
                // No handler of that name: try the built-in functions.
                if wants_value && builtins::is_builtin(name) {
                    let rand = self.next_random();
                    // Built-in functions work on text.
                    let (handler_name, handler_args, in_function) = match self.frames.last() {
                        Some(f) => (f.handler.name.clone(), texts(&f.args), f.wants_value),
                        None => (String::new(), Vec::new(), false),
                    };
                    let mut args = texts(&args);
                    // VAL-21: the functions of numbers.
                    if self.frame_mut().text_rules.octals
                        && builtins::kind(name) == Some(Kind::Real)
                    {
                        for arg in &mut args {
                            if let Some(n) = octal(arg) {
                                *arg = n;
                            }
                        }
                    }
                    let number_format = self
                        .frames
                        .last()
                        .map(|f| f.number_format.clone())
                        .unwrap_or_default();
                    let text_rules = self.frames.last().map(|f| f.text_rules).unwrap_or_default();
                    let ctx = builtins::CallContext {
                        handler_name: &handler_name,
                        args: &handler_args,
                        in_function,
                        rand,
                        now: host.now(),
                        delims: self.delims(),
                        number_format: &number_format,
                        text_rules,
                    };
                    let value = builtins::call(name, &args, &ctx)?;
                    match builtins::kind(name) {
                        Some(kind) => self.push(Value::typed(value, kind)),
                        None => self.push(value),
                    }
                    return Ok(());
                }
                // A handler of the other kind is probably what was meant.
                let hint = if wants_value && find(name).is_some() {
                    format!(": {name} is a command, not a function")
                } else if !wants_value && find(&function_key(name)).is_some() {
                    format!(": {name} is a function, so call it as {name}()")
                } else {
                    String::new()
                };
                Err(XtError::new(format!("Can't understand \"{name}\"{hint}")))
            }
        }
    }

    /// Start running a handler. `me` is the object whose script holds it, and
    /// `target` is the object the message went to.
    fn push_handler_frame(
        &mut self,
        handler: Rc<Handler>,
        args: Vec<Value>,
        me: Option<ObjId>,
        target: Option<ObjId>,
        wants_value: bool,
    ) -> Result<(), XtError> {
        if self.frames.len() >= self.max_depth {
            return Err(XtError::new(format!(
                "Too many nested handler calls. Is '{}' calling itself forever?",
                handler.name
            )));
        }
        let mut frame = Frame::new(Rc::clone(&handler), false, wants_value, HashMap::new());
        // Missing arguments are empty and extra ones are ignored (spec HND-4).
        // A reference parameter's `@` is not part of its name (HND-16).
        for (i, param) in handler.params.iter().enumerate() {
            frame.locals.insert(
                param.trim_start_matches('@').to_lowercase(),
                args.get(i).cloned().unwrap_or_default(),
            );
        }
        frame.args = args;
        frame.me = me;
        frame.target = target;
        frame.script_of = self.behavior_holding(me, &handler);
        self.frames.push(frame);
        Ok(())
    }

    /// BHV-1: what `set the behavior of obj to text` keeps: empty, or the
    /// long id of the button or stack `text` names. Anything else, or a
    /// behavior that would lead back to the object, is an error.
    fn behavior_ref(&self, obj: ObjId, text: &str) -> Result<String, XtError> {
        let text = text.trim();
        if text.is_empty() {
            return Ok(String::new());
        }
        let b = self.world.lookup_ref(text)?;
        let kind = self.world.get(b).map(|o| o.kind);
        if !matches!(kind, Some(ObjKind::Button | ObjKind::Stack)) {
            return Err(XtError::new(format!(
                "A behavior is a button or a stack, not {text}"
            )));
        }
        if b == obj || self.world.behavior_chain(b).contains(&obj) {
            return Err(XtError::new(
                "That behavior would lead back to the object itself",
            ));
        }
        self.world
            .name_form(b, "long id")
            .ok_or_else(|| XtError::new(format!("No such object: {text}")))
    }

    /// BHV-3: when `handler` runs for `me` but is in one of its behaviors'
    /// scripts, not its own, that behavior; it says where the handler's
    /// private handlers and script locals are.
    fn behavior_holding(&self, me: Option<ObjId>, handler: &Rc<Handler>) -> Option<ObjId> {
        let me = me?;
        if handler.part.is_some() || handler.trusted {
            return None;
        }
        let own = self.world.get(me)?.handlers.values();
        if own.into_iter().any(|h| Rc::ptr_eq(h, handler)) {
            return None;
        }
        self.world.behavior_chain(me).into_iter().find(|&b| {
            self.world
                .get(b)
                .is_some_and(|o| o.handlers.values().any(|h| Rc::ptr_eq(h, handler)))
        })
    }

    /// The private handler `key` of the script the running code is in
    /// (HND-19). Only calls look here: `send`, `dispatch`, and the engine's
    /// own messages never find a private handler, even one's own.
    fn own_private(&self, key: &str) -> Option<(Option<ObjId>, Rc<Handler>)> {
        let frame = self.frames.last()?;
        let handlers = match (frame.me, &frame.part) {
            // The standard library is one script, whatever object it runs
            // for.
            (_, None) if frame.handler.trusted => &self.library,
            // A behavior's handler calls its own script's (BHV-3).
            (Some(_), None) if frame.script_of.is_some() => {
                &self.world.get(frame.script_of?)?.handlers
            }
            (Some(_), Some(part)) => &self.world.parts.get(&**part)?.handlers,
            (Some(me), None) => &self.world.get(me)?.handlers,
            (None, _) => &self.handlers,
        };
        let handler = handlers.get(key).filter(|h| h.private)?;
        Some((frame.me, Rc::clone(handler)))
    }

    /// Look for a handler along the path from `start`, then among the
    /// engine-level handlers. Private handlers are skipped (HND-19). With `after`, the search begins after that object.
    fn find_handler(
        &self,
        start: ObjId,
        name: &str,
        after: Option<ObjId>,
    ) -> Option<(Option<ObjId>, Rc<Handler>)> {
        self.find_handler_from(start, name, after.map(|a| (a, usize::MAX, None)), &[])
            .map(|(owner, handler, _)| (owner, handler))
    }

    /// DYN-1: in a stack whose dynamicPaths is true, as one imported from
    /// HyperCard, a handler that went to another card also finds the
    /// handlers of the card it is on now: that card, its backgrounds, and
    /// its stack come after the objects of its own path. What is on both
    /// is only on the first, so `pass` never goes round.
    fn dynamic_path(&self, start: ObjId) -> Vec<ObjId> {
        let on = self.world.stack_of(start).is_some_and(|s| {
            self.world
                .get_prop(s, "dynamicpaths")
                .is_ok_and(|v| v == "true")
        });
        let Some(card) = self.world.current_card.filter(|_| on) else {
            return Vec::new();
        };
        let own = self.world.path(start);
        if own.contains(&card) {
            return Vec::new();
        }
        let mut path = self.world.path(card);
        path.retain(|o| !own.contains(o));
        path
    }

    /// The message path with part definitions (PRT-5): at each object, its
    /// own script (stop 0), then its part definition (stop 1), then the
    /// definitions that one extends (2, 3, ...), with `me` the object for
    /// all of them. Front scripts come before the objects, and libraries and
    /// back scripts after them, the latest first in each (LIB-7, LIB-8).
    /// `after` is (object, first stop to look at there, where on the path),
    /// for `pass`; what comes before it is skipped.
    fn find_handler_from(
        &self,
        start: ObjId,
        name: &str,
        after: Option<(ObjId, usize, Option<Zone>)>,
        dynamic: &[ObjId],
    ) -> Option<(Option<ObjId>, Rc<Handler>, Option<Zone>)> {
        self.find_handler_named(start, name, after, dynamic)
            .or_else(|| {
                // A LiveCode name with no handler of its own goes to ours (LCN-1).
                let ours = compat_name(name)?;
                self.find_handler_named(start, ours, after, dynamic)
            })
    }

    fn find_handler_named(
        &self,
        start: ObjId,
        name: &str,
        after: Option<(ObjId, usize, Option<Zone>)>,
        dynamic: &[ObjId],
    ) -> Option<(Option<ObjId>, Rc<Handler>, Option<Zone>)> {
        let lname = name.to_lowercase();
        // The handler in one table, unless it is private.
        let public = |table: Option<&HashMap<String, Rc<Handler>>>| {
            table?.get(&lname).filter(|h| !h.private).cloned()
        };
        let latest_first = |scripts: &[ObjId]| scripts.iter().rev().copied().collect();
        let path: Vec<(Zone, ObjId)> = [
            (Zone::Front, latest_first(&self.front_scripts)),
            (Zone::Objects, self.world.path(start)),
            (Zone::Objects, dynamic.to_vec()),
            (Zone::Libraries, latest_first(&self.using)),
            (Zone::Back, latest_first(&self.back_scripts)),
        ]
        .into_iter()
        .flat_map(|(zone, objects): (Zone, Vec<ObjId>)| objects.into_iter().map(move |o| (zone, o)))
        .collect();
        let (from, first_stop) = match after {
            Some((a, stop, zone)) => path
                .iter()
                .position(|(z, o)| *o == a && zone.is_none_or(|zone| zone == *z))
                .map(|at| (at, stop))
                // It left the path as it ran: go on after the objects.
                .unwrap_or_else(|| {
                    let before = path
                        .iter()
                        .take_while(|(z, _)| matches!(z, Zone::Front | Zone::Objects));
                    (before.count(), 0)
                }),
            None => (0, 0),
        };
        for (n, &(zone, obj)) in path.iter().enumerate().skip(from) {
            let first = if n == from { first_stop } else { 0 };
            if first == 0 {
                if let Some(handler) = public(self.world.get(obj).map(|o| &o.handlers)) {
                    return Some((Some(obj), handler, Some(zone)));
                }
            }
            // BHV-2: then its behaviors (stops 1, 2, ...), with `me` still
            // the object; then its part definitions.
            let behaviors = self.world.behavior_chain(obj);
            for (j, &b) in behaviors.iter().enumerate() {
                if j + 1 >= first {
                    if let Some(handler) = public(self.world.get(b).map(|o| &o.handlers)) {
                        return Some((Some(obj), handler, Some(zone)));
                    }
                }
            }
            let nb = behaviors.len();
            for (k, def) in self.world.part_chain(obj).iter().enumerate() {
                if k + 1 + nb >= first {
                    if let Some(handler) = public(Some(&def.handlers)) {
                        return Some((Some(obj), handler, Some(zone)));
                    }
                }
            }
        }
        self.loose_or_library(&lname)
            .map(|(owner, handler)| (owner, handler, None))
    }

    /// Where a running handler sits on its object's stops (PRT-5): the
    /// first stop after it, so `pass` goes on from there.
    fn stop_after(&self, obj: ObjId, key: &str, handler: &Rc<Handler>) -> usize {
        let key = key.to_lowercase();
        let own = self.world.get(obj).and_then(|o| o.handlers.get(&key));
        if own.is_some_and(|h| Rc::ptr_eq(h, handler)) {
            return 1;
        }
        let behaviors = self.world.behavior_chain(obj);
        for (j, &b) in behaviors.iter().enumerate() {
            let theirs = self.world.get(b).and_then(|o| o.handlers.get(&key));
            if theirs.is_some_and(|h| Rc::ptr_eq(h, handler)) {
                return j + 2;
            }
        }
        let nb = behaviors.len();
        for (k, def) in self.world.part_chain(obj).iter().enumerate() {
            if def
                .handlers
                .get(&key)
                .is_some_and(|h| Rc::ptr_eq(h, handler))
            {
                return k + 2 + nb;
            }
        }
        usize::MAX
    }

    /// The scripted kinds, as (name, plural), for the parser (PRT-2).
    fn part_names(&self) -> Vec<(String, String)> {
        self.world
            .parts
            .values()
            .map(|d| (d.name.clone(), d.plural.clone()))
            .collect()
    }

    /// Check and compile part definitions (PRT-1, PRT-3). A definition may
    /// extend a built-in control kind, a registered kind, or one defined
    /// earlier in the same script.
    fn build_parts(
        &self,
        defs: &[PartDefAst],
        source: Option<ObjId>,
    ) -> Result<Vec<Rc<PartDef>>, XtError> {
        self.build_parts_from(defs, source, None)
    }

    /// `build_parts`, for definitions from a part file (PRT-7).
    fn build_parts_from(
        &self,
        defs: &[PartDefAst],
        source: Option<ObjId>,
        file: Option<&str>,
    ) -> Result<Vec<Rc<PartDef>>, XtError> {
        let mut built: Vec<Rc<PartDef>> = Vec::new();
        for def in defs {
            let fail = |m: String| XtError::new(m).with_line(def.line);
            let plural = def
                .plural
                .clone()
                .unwrap_or_else(|| default_plural(&def.name));
            for word in [&def.name, &plural] {
                if kind_of_word(word).is_some() {
                    return Err(fail(format!(
                        "{word} is a built-in kind of object; a part definition needs another name"
                    )));
                }
            }
            if !def.synonyms.is_empty() || !def.plural_synonyms.is_empty() {
                return Err(fail(
                    "Synonyms are only for the standard kinds so far; give the part one name and one plural".to_string(),
                ));
            }
            let lower = def.name.to_lowercase();
            if built.iter().any(|d| d.name.eq_ignore_ascii_case(&def.name)) {
                return Err(fail(format!("The part {} is defined twice", def.name)));
            }
            if let Some(other) = self.world.parts.get(&lower) {
                if other.source.is_some() && other.source != source {
                    return Err(fail(format!(
                        "There is already a part named {} (defined in another object's script)",
                        def.name
                    )));
                }
                if let Some(theirs) = &other.file {
                    if file.is_none_or(|f| !same_file(f, theirs)) {
                        return Err(fail(format!(
                            "There is already a part named {} (from the part file {theirs})",
                            def.name
                        )));
                    }
                }
            }
            let (base, extends) = match kind_of_word(&def.extends) {
                Some((kind, false)) if crate::objects::is_control(kind) => (kind, None),
                Some(_) => {
                    return Err(fail(format!(
                        "A part can extend a control (group, button, field, scrollbar, image, graphic, or part), not {}",
                        def.extends
                    )))
                }
                None => {
                    let wanted = def.extends.to_lowercase();
                    let found = built
                        .iter()
                        .find(|d| d.name.to_lowercase() == wanted)
                        .cloned()
                        .or_else(|| self.world.parts.get(&wanted).cloned());
                    match found {
                        Some(d) if d.name.to_lowercase() != lower => (d.base, Some(wanted)),
                        _ => {
                            return Err(fail(format!(
                                "The part {} extends {}, which is no kind of object defined so far",
                                def.name, def.extends
                            )))
                        }
                    }
                }
            };
            for decl in &def.props {
                if !crate::objects::PROP_TYPES.contains(&decl.ty.as_str()) {
                    return Err(fail(format!(
                        "{} isn't a property type; use {}",
                        decl.ty,
                        crate::objects::PROP_TYPES.join(", ")
                    )));
                }
                if self.world.kinds.is_builtin(base, &decl.name) {
                    return Err(fail(format!(
                        "Every {} already has a {} property",
                        kind_name(base),
                        decl.name
                    )));
                }
                crate::objects::check_type(decl, &Value::from(decl.default.as_str()))
                    .map_err(|e| fail(format!("The default of {}: {}", decl.name, e.message)))?;
            }
            if !def.contains.is_empty() && base != ObjKind::Group {
                return Err(fail(format!(
                    "Only a part that extends group can contain parts, and {} extends {}",
                    def.name,
                    kind_name(base)
                )));
            }
            let mut handlers = HashMap::new();
            // Backwards, so the first of two stays (HND-20).
            for h in def.handlers.iter().rev() {
                let mut handler = compile_handler(&h.name, &h.params, &h.body);
                handler.private = h.private;
                handler.keyed = h.keyed;
                handler.part = Some(Rc::from(lower.as_str()));
                handlers.insert(h.key(), Rc::new(handler));
            }
            built.push(Rc::new(PartDef {
                name: def.name.clone(),
                plural,
                base,
                extends,
                props: def.props.clone(),
                messages: def.messages.clone(),
                contains: def.contains.clone(),
                handlers,
                locals: first_values(&def.locals).map_err(|e| fail(e.message))?,
                source,
                file: file.map(file_name),
            }));
        }
        Ok(built)
    }

    /// Load a part file's definitions (PRT-7): only `part ... end part`
    /// blocks, seen by every stack. Loading a file again replaces what it
    /// defined before.
    fn load_part_file(&mut self, path: &str, text: &str) -> Result<(), XtError> {
        let name = file_name(path);
        let script = parse_script_with(text, &self.part_names()).map_err(|e| {
            XtError::new(format!("The part file {name} has an error: {}", e.message))
                .with_line(e.line.unwrap_or(0))
        })?;
        if !script.main.is_empty() || !script.handlers.is_empty() {
            return Err(XtError::new(format!(
                "The part file {name} must hold only part definitions (part ... end part)"
            )));
        }
        if script.parts.is_empty() {
            return Err(XtError::new(format!(
                "The part file {name} defines no parts"
            )));
        }
        let defs = self.build_parts_from(&script.parts, None, Some(&name))?;
        self.world
            .parts
            .retain(|_, d| !d.file.as_deref().is_some_and(|f| same_file(f, &name)));
        for def in defs {
            self.world.parts.insert(def.name.to_lowercase(), def);
        }
        self.check_duplicates(&script, &format!("the part file {name}"));
        self.part_files
            .insert(name.to_lowercase(), (name, Rc::from(text)));
        Ok(())
    }

    /// `start using file` read the file: load it (PRT-7).
    fn finish_using(&mut self, path: &str, bytes: Vec<u8>) -> Result<(), XtError> {
        let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
        self.load_part_file(path, &text)?;
        self.result = Value::default();
        Ok(())
    }

    /// `stop using file` (PRT-7): its kinds are gone; instances keep
    /// everything and become ordinary objects of their base kind until the
    /// file is loaded again.
    fn stop_using(&mut self, path: &str) {
        let name = file_name(path);
        self.world
            .parts
            .retain(|_, d| !d.file.as_deref().is_some_and(|f| same_file(f, &name)));
        self.part_files.remove(&name.to_lowercase());
    }

    /// A stack as a tree, with copies of the part files its instances use
    /// (PRT-8), so it opens where those files are not.
    fn export_with_part_files(&self, stack: ObjId) -> Result<PartNode, XtError> {
        let mut tree = self.world.export(stack)?;
        let mut files: Vec<(String, String)> = Vec::new();
        // The substacks' parts too, since they are saved in this file.
        let mut todo = vec![stack];
        todo.extend(self.world.substacks(stack));
        while let Some(obj) = todo.pop() {
            if let Some(o) = self.world.get(obj) {
                todo.extend(o.children.iter().copied());
            }
            for def in self.world.part_chain(obj) {
                let Some(f) = &def.file else { continue };
                if files.iter().any(|(n, _)| same_file(n, f)) {
                    continue;
                }
                if let Some((n, text)) = self.part_files.get(&f.to_lowercase()) {
                    files.push((n.clone(), text.to_string()));
                }
            }
        }
        files.sort();
        tree.part_files = files;
        Ok(tree)
    }

    /// `create Counter "c1"` (PRT-2, PRT-4): an object of the kind the
    /// definition extends, marked as a Counter, with the parts its
    /// definitions contain (those of the kinds it extends first), placed
    /// relative to its top left.
    fn create_part(
        &mut self,
        part: &str,
        name: &str,
        parent: Option<String>,
        depth: usize,
    ) -> Result<ObjId, XtError> {
        let def = self
            .world
            .parts
            .get(&part.to_lowercase())
            .cloned()
            .ok_or_else(|| XtError::new(format!("There is no part definition named {part}")))?;
        if depth > 8 {
            return Err(XtError::new(format!(
                "The part {} contains parts that contain it again",
                def.name
            )));
        }
        let created = self.create_object(def.base, name, parent)?;
        if let Some(o) = self.world.get_mut(created) {
            o.part = Some(def.name.clone());
        }
        let here = self.world.ref_string(created).unwrap_or_default();
        let rect = self.world.get_prop(created, "rect")?;
        let origin: Vec<f64> = rect
            .split(',')
            .filter_map(|n| n.trim().parse().ok())
            .collect();
        let (left, top) = (
            origin.first().copied().unwrap_or(0.0),
            origin.get(1).copied().unwrap_or(0.0),
        );
        let chain = self.world.part_chain(created);
        for owner in chain.iter().rev() {
            for child in &owner.contains {
                let made = match kind_of_word(&child.kind) {
                    Some((kind, false)) if crate::objects::is_control(kind) => {
                        self.create_object(kind, &child.name, Some(here.clone()))?
                    }
                    Some(_) => {
                        return Err(XtError::new(format!(
                            "A part can contain controls, not a {}",
                            child.kind
                        )))
                    }
                    None => {
                        self.create_part(&child.kind, &child.name, Some(here.clone()), depth + 1)?
                    }
                };
                if child.at.is_some() || child.size.is_some() {
                    let current = self.world.get_prop(made, "rect")?;
                    let r: Vec<f64> = current
                        .split(',')
                        .filter_map(|n| n.trim().parse().ok())
                        .collect();
                    let (w0, h0) = match r.as_slice() {
                        [l, t, rr, b] => (rr - l, b - t),
                        _ => (100.0, 24.0),
                    };
                    let (x, y) = child.at.unwrap_or((0.0, 0.0));
                    let (w, h) = child.size.unwrap_or((w0, h0));
                    let rect = format!(
                        "{},{},{},{}",
                        format_number(left + x),
                        format_number(top + y),
                        format_number(left + x + w),
                        format_number(top + y + h)
                    );
                    self.world.set_prop(made, "rect", &rect)?;
                }
                for (prop, value) in &child.with {
                    if prop == "script" {
                        self.set_script(made, value)?;
                    } else {
                        self.world
                            .set_prop_value(made, prop, Value::from(value.as_str()))?;
                    }
                }
            }
        }
        Ok(created)
    }

    /// The getProp or setProp handler for a custom property of `obj`, if
    /// one is on its message path (PRP-5, PRP-6). Built-in properties never
    /// go to handlers, and neither does a property whose own handler is
    /// already running for this object, so a handler can read and set the
    /// property it handles without calling itself again.
    fn prop_handler(
        &self,
        obj: ObjId,
        prop: &str,
        kind: PropHandler,
    ) -> Option<(Option<ObjId>, Rc<Handler>)> {
        // A built-in property's other names (`highlight` for `hilite`)
        // reach the handler for its own name.
        let prop = crate::objects::canonical_prop(prop);
        let prop = prop.as_str();
        let custom = self.world.is_custom_prop(obj, prop);
        // `lock messages` stops getProp and setProp for custom properties
        // (PRP-12), as in LiveCode and OpenXTalk, so a script can read and
        // set one without its handlers. A part definition's handlers for
        // its own declared properties still run: they are the property. So
        // do its getProp and setProp handlers (an SVG icon's iconPath): to a
        // script they are the part's own properties, as a widget's are
        // (PRP-13).
        // A built-in property goes only to the object's part definitions
        // (PRT-13), and only an instance has those.
        if !custom && self.world.get(obj).is_none_or(|o| o.part.is_none()) {
            return None;
        }
        let running = self.frames.iter().any(|f| {
            f.prop_call
                .as_ref()
                .is_some_and(|c| c.obj == Some(obj) && c.kind == kind && c.prop == prop)
        });
        if running {
            return None;
        }
        let key = handler_key(prop, Some(kind));
        if custom && self.lock_messages {
            self.definition_handler(obj, &key, 1)
        } else if custom {
            self.find_handler(obj, &key, None)
        } else {
            self.definition_handler(obj, &key, 1)
        }
    }

    /// WID-4: the stand-in widgets in a stack and its substacks, for a save
    /// in OpenXTalk's format: each an instance of a definition whose
    /// `widgetKind` names a widget kind.
    fn stand_ins_in(&self, stack: ObjId) -> Vec<(ObjId, String)> {
        let mut found = Vec::new();
        for obj in self.world_tree(stack) {
            let kind = self.world.part_chain(obj).iter().find_map(|d| {
                d.props
                    .iter()
                    .find(|p| p.name == "widgetkind" && !p.default.is_empty())
                    .map(|p| p.default.clone())
            });
            if let Some(kind) = kind {
                found.push((obj, kind));
            }
        }
        found
    }

    /// The stand-ins whose definitions handle `OnSave` (WID-4).
    fn stand_ins_saving(&self, stack: ObjId) -> Vec<ObjId> {
        self.stand_ins_in(stack)
            .into_iter()
            .map(|(obj, _)| obj)
            .filter(|&obj| self.definition_handler(obj, "OnSave", 1).is_some())
            .collect()
    }

    /// WID-4: each stand-in in an exported stack becomes the widget it
    /// stands in for: its kind, the state its OnSave gave (or none), and
    /// none of its definition's own properties or parts, which the state
    /// holds.
    fn as_widgets(
        &self,
        stack: ObjId,
        tree: &mut PartNode,
        states: &HashMap<ObjId, Value>,
    ) -> Vec<String> {
        let mut notes = Vec::new();
        let id_of = |obj: ObjId| self.world.get(obj).map(|o| o.id).unwrap_or(0);
        let mut by_id: HashMap<(i64, i64), (String, Value, Vec<String>)> = HashMap::new();
        // OXT-33: libreXTalk's own parts, by their ids as above.
        // With each, its iconPath and rect, for a searchField (OXT-34).
        let mut ours: HashMap<(i64, i64), [String; 2]> = HashMap::new();
        for (obj, kind) in self.stand_ins_in(stack) {
            let Some(o) = self.world.get(obj) else {
                continue;
            };
            // A bare `part` has no control in OXT to be saved as.
            if is_our_kind(&kind) && o.kind != ObjKind::Part {
                let part = o.part.clone().unwrap_or_default();
                let group = part.eq_ignore_ascii_case(crate::oxt_search::KIND);
                notes.push(format!(
                    "The {} \"{}\" is saved as a {}, as OpenXTalk has no such part; opened in libreXTalk it is one again",
                    part,
                    self.world.get_prop(obj, "name").unwrap_or_default(),
                    if group { "group" } else { crate::objects::kind_name(o.kind) }
                ));
                let look = ["iconpath", "rect"]
                    .map(|name| self.world.get_prop(obj, name).unwrap_or_default());
                ours.insert(
                    (self.world.stack_of(obj).map(id_of).unwrap_or(0), o.id),
                    look,
                );
                continue;
            }
            // The SVG icon's widget is made by the stack file's writer from
            // its path, as a copy's is (CPY-11), unless an OnSave says.
            if kind.eq_ignore_ascii_case("com.livecode.widget.svgpath")
                && !states.contains_key(&obj)
            {
                continue;
            }
            let home = self.world.stack_of(obj).map(id_of).unwrap_or(0);
            let declared = self
                .world
                .part_chain(obj)
                .iter()
                .flat_map(|d| d.props.iter().map(|p| p.name.clone()))
                .collect();
            let state = states.get(&obj).cloned().unwrap_or_default();
            // WRN: what OXT's widget would have saved isn't known.
            if !states.contains_key(&obj) {
                let part = self
                    .world
                    .get(obj)
                    .and_then(|o| o.part.clone())
                    .unwrap_or_default();
                let note = format!(
                    "The {part} \"{}\" is saved as OpenXTalk's {kind} widget with its kind alone: its {part} definition has no OnSave",
                    self.world.get_prop(obj, "name").unwrap_or_default()
                );
                notes.push(note);
            }
            by_id.insert((home, id_of(obj)), (kind, state, declared));
        }
        fn walk(
            node: &mut PartNode,
            home: i64,
            by_id: &HashMap<(i64, i64), (String, Value, Vec<String>)>,
            ours: &HashMap<(i64, i64), [String; 2]>,
            last_id: &mut i64,
        ) {
            let home = if node.kind == "stack" { node.id } else { home };
            if let Some([icon, rect]) = ours.get(&(home, node.id)) {
                // Its settings, and which part it is, are kept as custom
                // properties (`custom_apart`), which OXT keeps too.
                node.props
                    .retain(|(k, _)| k != "widgetkind" && k != "widgetstate");
                let part = node.part.take().unwrap_or_default();
                if part.eq_ignore_ascii_case(crate::oxt_search::KIND) {
                    crate::oxt_search::to_group(node, icon, rect, last_id);
                }
                node.props.push((OUR_PART.to_string(), Value::from(part)));
                return;
            }
            if let Some((kind, state, declared)) = by_id.get(&(home, node.id)) {
                node.kind = "part".to_string();
                node.part = None;
                node.children.clear();
                node.props
                    .retain(|(k, _)| !declared.contains(k) && k != "widgetstate");
                node.props
                    .push(("widgetkind".to_string(), Value::from(kind.as_str())));
                node.props.push(("widgetstate".to_string(), state.clone()));
                return;
            }
            for child in &mut node.children {
                walk(child, home, by_id, ours, last_id);
            }
        }
        fn highest(node: &PartNode) -> i64 {
            node.children.iter().map(highest).fold(node.id, i64::max)
        }
        let mut last_id = highest(tree);
        walk(tree, tree.id, &by_id, &ours, &mut last_id);
        notes
    }

    /// An object and everything inside it, the object first.
    fn world_tree(&self, id: ObjId) -> Vec<ObjId> {
        let mut out = vec![id];
        let mut at = 0;
        while at < out.len() {
            if let Some(obj) = self.world.get(out[at]) {
                out.extend(obj.children.iter().copied());
            }
            at += 1;
        }
        out
    }

    /// Send a message only to an instance's part definitions, as LiveCode
    /// Builder sends a widget's `OnCreate` and `OnLoad` to the widget alone
    /// (WID-2): the instance's own script and its owners don't get it.
    fn send_to_definition(
        &mut self,
        obj: ObjId,
        name: &str,
        args: Vec<Value>,
    ) -> Result<(), XtError> {
        if let Some((me, handler)) = self.definition_handler(obj, name, 1) {
            let depth = self.frames.len();
            self.push_handler_frame(handler, args, me, Some(obj), false)?;
            let before = self.result.clone();
            self.frame_mut().result_before = Some(before);
            self.run_in_stack(self.world.stack_of(obj), depth);
        }
        Ok(())
    }

    /// The handler for `key` in an object's part definitions (PRT-13),
    /// from `first_stop` on (1 is its own definition, 2 the one that
    /// extends, as `stop_after` counts). `me` is the object.
    fn definition_handler(
        &self,
        obj: ObjId,
        key: &str,
        first_stop: usize,
    ) -> Option<(Option<ObjId>, Rc<Handler>)> {
        let key = key.to_lowercase();
        self.world
            .part_chain(obj)
            .iter()
            .enumerate()
            .filter(|(k, _)| k + 1 >= first_stop)
            .find_map(|(_, def)| def.handlers.get(&key).filter(|h| !h.private).cloned())
            .map(|handler| (Some(obj), handler))
    }

    /// Run a property handler: `me` is the object holding it, `the target`
    /// the object whose property it is. A getProp handler is a function
    /// call (its return value is the property); a setProp handler gets the
    /// new value as its parameter.
    fn push_prop_frame(
        &mut self,
        handler: Rc<Handler>,
        owner: Option<ObjId>,
        call: PropCall,
    ) -> Result<(), XtError> {
        // A key (PRP-11) comes first: `getProp mySet[pKey]` and LiveCode's
        // plain `getProp mySet pKey` both get it; `setProp mySet[pKey]
        // pValue` gets the key, then the value; a plain setProp, the value.
        let key = call.key.clone().map(Value::from);
        let (args, wants_value) = match (call.kind, key) {
            (PropHandler::Get, None) => (Vec::new(), true),
            (PropHandler::Get, Some(k)) => (vec![k], true),
            // With no key in the script, a bracketed one is empty (observed in
            // OXT-Beyond, 2027-01-01).
            (PropHandler::Set, k) if handler.keyed => {
                (vec![k.unwrap_or_default(), call.value.clone()], false)
            }
            (PropHandler::Set, _) => (vec![call.value.clone()], false),
        };
        let depth = self.frames.len();
        self.push_handler_frame(handler, args, owner, call.obj, wants_value)?;
        let stack = call.obj.and_then(|o| self.world.stack_of(o));
        self.frame_mut().prop_call = Some(call);
        self.run_in_stack(stack, depth);
        Ok(())
    }

    /// After the objects: the handlers a script loaded, then the standard
    /// library (LIB-2). Either way the handler has no `me`.
    fn loose_or_library(&self, name: &str) -> Option<(Option<ObjId>, Rc<Handler>)> {
        let lname = name.to_lowercase();
        self.handlers
            .get(&lname)
            .filter(|h| !h.private)
            .or_else(|| self.library.get(&lname).filter(|h| !h.private))
            .map(|h| (None, Rc::clone(h)))
    }

    /// The program is starting (STU-1), as a standalone or a stack run from
    /// the command line: the next stack opened gets `startup`, sent to the
    /// card it opens on before `preOpenStack`, as in LiveCode. Stacks opened
    /// after it never do.
    pub fn start_up(&mut self) {
        self.starting_up = true;
    }

    /// Which screen a stack is on (SCN-3): the line of the screenRects that
    /// holds its window's center, else the screen nearest it; empty where
    /// there are no screens.
    fn screen_of(&self, stack: ObjId, host: &dyn Host) -> String {
        let rects: Vec<Vec<f64>> = host
            .screen_rects(false)
            .lines()
            .map(|l| l.split(',').filter_map(|n| n.trim().parse().ok()).collect())
            .filter(|r: &Vec<f64>| r.len() == 4)
            .collect();
        if rects.is_empty() {
            return String::new();
        }
        let rect: Vec<f64> = self
            .world
            .get_prop(stack, "rect")
            .unwrap_or_default()
            .split(',')
            .filter_map(|n| n.trim().parse().ok())
            .collect();
        let (x, y) = match rect[..] {
            [l, t, r, b] => ((l + r) / 2.0, (t + b) / 2.0),
            _ => return "1".to_string(),
        };
        // How far the point is outside a screen: 0 inside it.
        let away = |r: &[f64]| {
            let dx = (r[0] - x).max(0.0).max(x - r[2]);
            let dy = (r[1] - y).max(0.0).max(y - r[3]);
            dx * dx + dy * dy
        };
        let best = (0..rects.len())
            .min_by(|a, b| away(&rects[*a]).total_cmp(&away(&rects[*b])))
            .unwrap_or(0);
        (best + 1).to_string()
    }

    /// The names of the standard library's handlers, sorted (LIB-1).
    /// The standard library's handlers scripts can call, by name: its
    /// `private` helpers (HND-19) are left out, since only the library
    /// itself calls them (their comments document them, maintainer
    /// 2026-12-18).
    pub fn library_handlers(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .library
            .values()
            .filter(|h| !h.private)
            .map(|h| h.name.clone())
            .collect();
        names.sort_by_key(|n| n.to_lowercase());
        names
    }

    /// Add a native function to the standard library (LIB-6): a Rust
    /// module, such as compression, that scripts call like any function.
    /// It is found after the message path, the loaded handlers, and the
    /// library's xTalk handlers, and before the built-in functions, so a
    /// script's own handler of the same name still wins. Registering a name
    /// again replaces it. The function gets the arguments as whole values.
    pub fn register_native(
        &mut self,
        name: &str,
        function: impl Fn(&[Value]) -> Result<Value, XtError> + 'static,
    ) {
        self.natives
            .insert(name.to_lowercase(), (name.to_string(), Rc::new(function)));
    }

    /// Another name for a native function (LIB-6), such as the one another
    /// xTalk has for it. Nothing happens when there is no such function.
    pub fn register_native_synonym(&mut self, synonym: &str, name: &str) {
        if let Some((_, function)) = self.natives.get(&name.to_lowercase()) {
            let function = Rc::clone(function);
            self.natives
                .insert(synonym.to_lowercase(), (synonym.to_string(), function));
        }
    }

    /// Add a library outside the engine (FGN-1), which the host answers
    /// for (`Host::call_foreign`). Its functions are found where the native
    /// ones are, so a script's own handler of the same name still wins.
    pub fn register_foreign(&mut self, library: &'static str, functions: &[ForeignFn]) {
        for function in functions {
            for name in [function.name, function.synonym] {
                self.foreign
                    .insert(name.to_lowercase(), (library, *function));
            }
        }
    }

    /// Hand a call to the host with all it needs, as values (FGN-1).
    fn call_foreign(
        &mut self,
        library: &'static str,
        function: ForeignFn,
        mut args: Vec<Value>,
        wants_value: bool,
        host: &mut dyn Host,
    ) -> Result<(), XtError> {
        if function.files {
            self.require(Capability::Files, host)?;
        }
        if let Some(path) = function.path.and_then(|n| args.get_mut(n)) {
            // `:memory:` and `file:...` aren't plain paths.
            let given = path.text().to_string();
            if !given.is_empty() && !given.starts_with(':') && !given.starts_with("file:") {
                *path = self.resolve_path(&given, host).into();
            }
        }
        if let Some(first) = function.variables.filter(|n| *n < args.len()) {
            let names = args.split_off(first);
            args.extend(self.named_values(&names));
        }
        let call = ForeignCall {
            library,
            name: function.name,
            args,
        };
        match host.call_foreign(&call) {
            Pending::Ready(done) => self.finish_foreign(done, wants_value)?,
            Pending::Later => {
                self.call_wait = Some(self.wait_for(Waiting::Foreign { wants_value }));
            }
        }
        Ok(())
    }

    fn finish_foreign(
        &mut self,
        done: Result<Value, XtError>,
        wants_value: bool,
    ) -> Result<(), XtError> {
        let value = done?;
        if wants_value {
            self.push(value);
        } else {
            self.result = value;
        }
        Ok(())
    }

    /// The values of variables given by name (FGN-3), as OpenXTalk's
    /// database commands take them: `"tName"`, an element `"tData[id]"`, or
    /// one array whose elements 1, 2, 3... are the values. `*b` before a
    /// name, or before an element's key, gives its bytes as binary data;
    /// without it, data that is UTF-8 (from `textEncode`) is text.
    fn named_values(&self, names: &[Value]) -> Vec<Value> {
        let as_data = |value: Value| Value::Data(Rc::new(Bytes::new(value.bytes().into_owned())));
        let as_text = |value: Value| match &value {
            Value::Data(bytes) => match std::str::from_utf8(bytes.as_bytes()) {
                Ok(text) => Value::from(text),
                Err(_) => value,
            },
            _ => value,
        };
        let mut values = Vec::new();
        for given in names {
            let given = given.text().trim();
            let (binary, name) = match given.strip_prefix("*b") {
                Some(name) => (true, name),
                None => (false, given),
            };
            let (variable, key) = match name.strip_suffix(']').and_then(|n| n.split_once('[')) {
                Some((variable, key)) => (variable, Some(key.trim_matches('"'))),
                None => (name, None),
            };
            let whole = self.lookup_var(&variable.trim().to_lowercase());
            let value = match (whole, key) {
                (Some(value), Some(key)) => value.as_array().and_then(|a| a.get(key)).cloned(),
                (Some(value), None) if names.len() == 1 && value.is_array() => {
                    let array = value.as_array().cloned().unwrap_or_default();
                    for n in 1..=array.len() {
                        let plain = array.get(&n.to_string()).cloned().map(as_text);
                        let marked = array.get(&format!("*b{n}")).cloned().map(as_data);
                        values.push(marked.or(plain).unwrap_or_else(Value::nothing));
                    }
                    continue;
                }
                (value, _) => value,
            };
            values.push(match value {
                Some(value) if binary => as_data(value),
                Some(value) => as_text(value),
                None => Value::nothing(),
            });
        }
        values
    }

    /// The names of the registered native functions, and of those outside
    /// the engine, sorted (LIB-6, FGN-1).
    pub fn native_functions(&self) -> Vec<String> {
        let mut names: Vec<String> = self.natives.values().map(|(n, _)| n.clone()).collect();
        names.extend(
            self.foreign
                .values()
                .flat_map(|(_, f)| [f.name, f.synonym])
                .map(String::from),
        );
        names.sort_by_key(|n| n.to_lowercase());
        names.dedup();
        names
    }

    /// Pop references to objects, in the order they were written. One may
    /// have several lines, as the selectedObjects gives them.
    fn pop_objects(&mut self, count: usize) -> Result<Vec<ObjId>, XtError> {
        let mut objects = Vec::new();
        for _ in 0..count {
            let reference = self.pop()?;
            if reference.trim().is_empty() {
                // The same error as for any other missing object.
                self.world.lookup_ref(&reference)?;
            }
            for line in reference.lines().rev().filter(|l| !l.trim().is_empty()) {
                let id = self.world.lookup_ref(line)?;
                if !objects.contains(&id) {
                    objects.push(id);
                }
            }
        }
        objects.reverse();
        Ok(objects)
    }

    /// Put a copy of an object on a card, in a group, or in a stack (CPY-2).
    fn add_copy(
        &mut self,
        copied: &crate::objects::Copied,
        place: ObjId,
    ) -> Result<ObjId, XtError> {
        let (id, scripts) = self.world.add_copy(copied, place)?;
        for (object, text) in scripts {
            // A script that doesn't run is kept as text, as in an imported
            // stack (OXT-6, OXT-15): the original was like that too.
            if self.set_script(object, &text).is_err() {
                let _ = self.set_script(object, &handlers_only(&text));
                if let Some(o) = self.world.get_mut(object) {
                    o.props.insert("script".to_string(), Value::from(text));
                }
            }
        }
        Ok(id)
    }

    /// What pasted widgets' stand-ins take up (WID-3): each its saved
    /// state. Their handlers run next, so this comes last in its step.
    fn load_stand_ins(&mut self, mut inside: Vec<ObjId>) -> Result<(), XtError> {
        while let Some(object) = inside.pop() {
            let Some(o) = self.world.get_mut(object) else {
                continue;
            };
            inside.extend(o.children.iter().copied());
            let state = o.part.is_some().then(|| o.props.remove("widgetstate"));
            if let Some(state) = state.flatten() {
                self.send_to_definition(object, "OnLoad", vec![state])?;
            }
        }
        Ok(())
    }

    /// `clone` (CPY-1). A control's copy is 32 pixels down and to the right.
    fn clone_object(&mut self, id: ObjId) -> Result<ObjId, XtError> {
        let (kind, parent) = match self.world.get(id) {
            Some(o) => (o.kind, o.parent),
            None => return Err(object_gone()),
        };
        if kind == ObjKind::Stack {
            let mut tree = self.world.export(id)?;
            tree.children
                .retain(|c| !c.kind.eq_ignore_ascii_case("stack"));
            let clone = self.add_stack(&tree)?;
            let name = self.world.get_prop(id, "name")?;
            self.world
                .set_prop(clone, "name", &format!("Copy of {name}"))?;
            return Ok(clone);
        }
        let copied = self.world.copied(id)?;
        if copied.is_card() {
            return self.add_copy(&copied, parent.ok_or_else(object_gone)?);
        }
        let in_group = parent.filter(|p| {
            self.world
                .get(*p)
                .is_some_and(|o| crate::objects::is_group(o.kind))
        });
        let place = in_group
            .or(self.world.current_card)
            .ok_or_else(|| XtError::new("There is no current card"))?;
        let clone = self.add_copy(&copied, place)?;
        for side in ["left", "top"] {
            let at = self.world.get_prop(clone, side)?.parse().unwrap_or(0.0);
            self.world
                .set_prop(clone, side, &format_number(at + 32.0))?;
        }
        Ok(clone)
    }

    /// Choose a tool (TL-1) by name, with or without the word `tool`. The
    /// object whose script chose a different one gets `newTool` (EDM-1).
    fn choose_tool(&mut self, tool: &str, host: &mut dyn Host) -> Result<(), XtError> {
        let tool = tool.trim().to_lowercase();
        let name = tool.strip_suffix(" tool").unwrap_or(&tool);
        // HyperCard's other names for some tools, given OpenXTalk's names,
        // as `the tool` reports them there (observed in OXT-Beyond,
        // 2026-12-11).
        let name = match name {
            "round rect" | "roundrect" | "round rectangle" => "rounded rectangle",
            "reg polygon" => "regular polygon",
            "spray can" => "spray",
            other => other,
        };
        let full = format!("{name} tool");
        if self.tool == full {
            // What a script selected while browsing (EDM-15).
            return match name {
                "browse" => self.select_nothing(),
                _ => Ok(()),
            };
        }
        if name != "browse" {
            self.require(Capability::Authoring, host)?;
        }
        self.change_tool(name)
    }

    /// `choose_tool` once it is allowed: `name` is without the word `tool`.
    fn change_tool(&mut self, name: &str) -> Result<(), XtError> {
        // What was selected to edit isn't any more. Browse selects nothing,
        // whichever tool was in use: a drawing tool leaves what it drew
        // selected (EDM-15).
        if name == "browse" {
            self.select_nothing()?;
        } else if self.tool == "pointer tool" {
            self.select_objects(Vec::new())?;
        }
        self.tool = format!("{name} tool");
        // Statements outside any object's script count as the card's. Found
        // first: the message below runs on top of the script's own frame.
        let me = self.frames.last().and_then(|f| f.me);
        // The IDE shows the tool in use (TL-7).
        if let Some(card) = self.world.current_card {
            self.send_message(card, "xtToolChanged", true)?;
        }
        match me.or(self.world.current_card) {
            Some(id) if !self.lock_messages => {
                self.send_message_args(id, "newTool", vec![Value::from(name.to_string())], true)
            }
            _ => Ok(()),
        }
    }

    /// EDM-15 (maintainer, 2026-12-26): no object is selected, nor any part
    /// of a picture. A graphic's editMode is its own, and stays until it is
    /// set to none: its handles work in Browse too (EDM-12, GRD-7).
    fn select_nothing(&mut self) -> Result<(), XtError> {
        self.selected_paint = None;
        self.select_objects(Vec::new())
    }

    /// Select these objects and no others (SEL-8).
    fn select_objects(&mut self, objects: Vec<ObjId>) -> Result<(), XtError> {
        if self.world.selected == objects {
            return Ok(());
        }
        self.world.selected = objects;
        self.selected_object_changed()
    }

    /// Tell the current card, as LiveCode does (SEL-8).
    fn selected_object_changed(&mut self) -> Result<(), XtError> {
        match self.world.current_card {
            Some(card) if !self.lock_messages => {
                self.send_message(card, "selectedObjectChanged", true)
            }
            _ => Ok(()),
        }
    }

    /// Send the next message a change calls for (PUB-2), if any: one at a
    /// time, as each handler ends before the next starts.
    fn tell_next(&mut self) -> Result<bool, XtError> {
        // What the event's own handlers passed on is the host's to ask
        // about, not what a subscriber's does.
        if self.topics.is_telling() {
            self.passed_out = self.passed_kept.take();
        }
        let around = topics::Around {
            tool: &self.tool,
            scripts: self.script_count,
            text: self.selection,
        };
        let Some((who, message, args)) = self.topics.next(&self.world, &around) else {
            return Ok(false);
        };
        self.passed_kept = self.passed_out.take();
        self.send_in_stack(who, &message, args, false)?;
        Ok(true)
    }

    /// Send a message to an object and wait for the handler. A message nobody
    /// handles is an error, unless it is a system message or `quiet` is set.
    fn send_message(&mut self, target: ObjId, name: &str, quiet: bool) -> Result<(), XtError> {
        self.send_message_args(target, name, Vec::new(), quiet)
    }

    /// `send_message` with arguments, as `menuPick` needs its item.
    fn send_message_args(
        &mut self,
        target: ObjId,
        name: &str,
        args: Vec<Value>,
        quiet: bool,
    ) -> Result<(), XtError> {
        match self.find_handler(target, name, None) {
            Some((owner, handler)) => {
                self.push_handler_frame(handler, args, owner, Some(target), false)
            }
            None => {
                if quiet || is_system_message(name) {
                    Ok(())
                } else {
                    Err(XtError::new(format!("Can't understand \"{name}\"")))
                }
            }
        }
    }

    /// `pass`: end this handler and send the message on to the objects after
    /// the one whose script holds it.
    fn pass_message(&mut self, name: &str) -> Result<(), XtError> {
        let Some(frame) = self.pop_frame() else {
            return Ok(());
        };
        let Frame {
            me,
            target,
            args,
            wants_value,
            is_main,
            locals,
            prop_call,
            handler: passing,
            default_before,
            zone,
            dispatched,
            ..
        } = frame;
        let in_stack = default_before.is_some();
        if is_main {
            self.main_locals = locals;
        }
        // A property handler passes on to the next handler for the same
        // property (PRP-5, PRP-6).
        let key = match &prop_call {
            Some(call) => handler_key(name, Some(call.kind)),
            // A function passes to the next function (HND-21).
            None if wants_value => function_key(name),
            None => name.to_string(),
        };
        // A built-in property's handler passes only to the definitions an
        // instance's kind extends, never to its owners' scripts, which
        // don't see built-in properties (PRT-13), as in LiveCode.
        let builtin = prop_call
            .as_ref()
            .and_then(|c| c.obj.map(|o| !self.world.is_custom_prop(o, &c.prop)))
            .unwrap_or(false);
        if let (true, Some(owner), Some(target)) = (builtin, me, target) {
            let stop = self.stop_after(owner, &key, &passing);
            if let Some((new_owner, handler)) = self.definition_handler(target, &key, stop) {
                let depth = self.frames.len();
                self.push_handler_frame(handler, args, new_owner, Some(target), wants_value)?;
                if in_stack {
                    self.run_in_stack(self.world.stack_of(target), depth);
                }
                self.frame_mut().prop_call = prop_call;
                self.frame_mut().zone = zone;
                self.frame_mut().dispatched = dispatched;
                return Ok(());
            }
        }
        if let (false, Some(owner), Some(target)) = (builtin, me, target) {
            // Go on from the stop after this handler: an instance's own
            // script passes to its part definition (PRT-5).
            let stop = self.stop_after(owner, &key, &passing);
            // DYN-1: a handler found on the dynamic path passes along it.
            let mut dynamic = self.dynamic_path(target);
            if !dynamic.contains(&owner) {
                dynamic.clear();
            }
            if let Some((new_owner, handler, zone)) =
                self.find_handler_from(target, &key, Some((owner, stop, zone)), &dynamic)
            {
                let depth = self.frames.len();
                self.push_handler_frame(handler, args, new_owner, Some(target), wants_value)?;
                if in_stack {
                    self.run_in_stack(self.world.stack_of(target), depth);
                }
                self.frame_mut().prop_call = prop_call;
                self.frame_mut().zone = zone;
                self.frame_mut().dispatched = dispatched;
                return Ok(());
            }
        }
        // Nobody else takes it: the engine reads or stores the property.
        if let Some(call) = prop_call {
            // One key of a property set (PRP-11): that element alone.
            if let (Some(key), Some(obj)) = (&call.key, call.obj) {
                let mut array = match self.world.get_prop_value(obj, &call.prop)? {
                    Value::Array(a) => (*a).clone(),
                    _ => Array::new(),
                };
                match call.kind {
                    PropHandler::Get => {
                        let value = array.get(key).cloned().unwrap_or_default();
                        if let Some(caller) = self.frames.last_mut() {
                            caller.stack.push(value);
                        }
                    }
                    PropHandler::Set => {
                        array.set(key, call.value);
                        self.world
                            .set_prop_value(obj, &call.prop, Value::from(array))?;
                    }
                }
                return Ok(());
            }
            match (call.kind, call.obj) {
                (PropHandler::Get, Some(obj)) => {
                    let value = self.world.shown_prop_value(obj, &call.prop)?;
                    if let Some(caller) = self.frames.last_mut() {
                        caller.stack.push(value);
                    }
                }
                (PropHandler::Set, Some(obj)) => {
                    self.world
                        .set_shown_prop_value(obj, &call.prop, call.value)?;
                }
                // A property with no object has nothing to fall back on.
                (PropHandler::Get, None) => {
                    if let Some(caller) = self.frames.last_mut() {
                        caller.stack.push(Value::default());
                    }
                }
                (PropHandler::Set, None) => {}
            }
            return Ok(());
        }
        // Nobody else handles it. A function that passed has no value.
        self.passed_out = Some(name.to_lowercase());
        // The frame below is the one that dispatched it (DSP-2).
        if dispatched {
            self.write_var("it", "passed".to_string());
        }
        if wants_value {
            if let Some(caller) = self.frames.last_mut() {
                caller.stack.push(Value::default());
            }
        }
        Ok(())
    }

    // ----- objects ---------------------------------------------------------

    /// Where to look for objects of `kind`: the container named, or else the
    /// current stack (for cards, backgrounds, and clips) or the current card.
    fn container_for(&self, kind: ObjKind, container: Option<String>) -> Result<ObjId, XtError> {
        if let Some(text) = container {
            let owner = self.world.lookup_ref(&text)?;
            return Ok(self.card_for_control(kind, owner));
        }
        let default = match kind {
            ObjKind::Background | ObjKind::Card | ObjKind::AudioClip | ObjKind::VideoClip => {
                self.world.current_stack
            }
            _ => self.world.current_card,
        };
        default.ok_or_else(|| XtError::new("There is no current card"))
    }

    /// A control asked of a stack is on that stack's current card (OBJ-25),
    /// as in LiveCode: `button 1 of stack "Tools"`. Anything else, or any
    /// other owner, is the owner as given.
    fn card_for_control(&self, kind: ObjKind, owner: ObjId) -> ObjId {
        let is_stack = self
            .world
            .get(owner)
            .is_some_and(|o| o.kind == ObjKind::Stack);
        let control = !matches!(
            kind,
            ObjKind::Stack
                | ObjKind::Background
                | ObjKind::Card
                | ObjKind::AudioClip
                | ObjKind::VideoClip
        );
        if is_stack && control {
            self.world.shown_card(owner).unwrap_or(owner)
        } else {
            owner
        }
    }

    /// Which layer of a card a reference to a control means, if only one:
    /// the one written (`bg field 1`, OBJ-30), or else, in a stack whose
    /// `HCAddressing` is true, the background for a field and the card for
    /// any other control, as in HyperCard (OBJ-31).
    fn layer_meant(
        &self,
        kind: ObjKind,
        parent: ObjId,
        written: Option<ObjKind>,
    ) -> Option<ObjKind> {
        let on_card = self.world.get(parent).map(|o| o.kind) == Some(ObjKind::Card);
        if !on_card || !crate::objects::is_control(kind) {
            return None;
        }
        written.or_else(|| match kind {
            _ if !self.world.hc_addressing(parent) => None,
            // `control 1` is any control.
            ObjKind::Part => None,
            ObjKind::Field => Some(ObjKind::Background),
            _ => Some(ObjKind::Card),
        })
    }

    /// `numbered`, kept until what is where changes: a script that goes
    /// through a group's hundreds of controls asks for it for each.
    fn kept_numbered(
        &self,
        parent: ObjId,
        kind: ObjKind,
        layer: Option<ObjKind>,
    ) -> Rc<Vec<ObjId>> {
        let mut kept = self.kept_lists.borrow_mut();
        if kept.wide != self.world.wide {
            kept.wide = self.world.wide;
            kept.lists.clear();
        }
        let new = || KeptList {
            list: Rc::new(self.numbered(parent, kind, layer)),
            asked: 0,
            names: HashMap::new(),
        };
        let found = kept.lists.entry((parent, kind, layer)).or_insert_with(new);
        found.list.clone()
    }

    /// The first object in `list` with this name. In one that is kept, the
    /// names are written down at the fourth question, as few lists are asked
    /// more than once before something changes.
    fn first_numbered(&self, key: Option<ListKey>, list: &[ObjId], name: &str) -> Option<ObjId> {
        let plain = || self.world.first_named(list, name);
        let mut kept = self.kept_lists.borrow_mut();
        let Some(found) = key.and_then(|k| kept.lists.get_mut(&k)) else {
            return plain();
        };
        found.asked += 1;
        if found.asked < 4 {
            return plain();
        }
        if found.names.is_empty() {
            for &id in list {
                let own = self.world.get(id).and_then(|o| o.props.get("name"));
                let own = own.map(|n| n.text().to_ascii_lowercase());
                found.names.entry(own.unwrap_or_default()).or_insert(id);
            }
        }
        let first = found.names.get(&name.to_ascii_lowercase()).copied();
        debug_assert_eq!(first, plain(), "a stale list of names");
        first
    }

    /// The objects that numbers and counts mean, in order (OBJ-34).
    fn numbered(&self, parent: ObjId, kind: ObjKind, layer: Option<ObjKind>) -> Vec<ObjId> {
        let in_stack = self.world.get(parent).map(|o| o.kind) == Some(ObjKind::Stack);
        match kind {
            ObjKind::Background if in_stack => self.world.stack_groups(parent),
            // `card 2 of background 1`: of the cards that show it (OBJ-36).
            ObjKind::Card if !in_stack => {
                let stack = self.world.stack_of(parent);
                let mut cards =
                    stack.map_or_else(Vec::new, |s| self.world.children_of_kind(s, ObjKind::Card));
                let shows = |c: &ObjId| {
                    self.world
                        .get(*c)
                        .is_some_and(|o| o.children.contains(&parent))
                };
                cards.retain(shows);
                cards
            }
            _ if crate::objects::is_control(kind) => self.world.controls(parent, kind, layer),
            _ => self.world.children_of_kind(parent, kind),
        }
    }

    /// The objects that hold the controls of a card's layer.
    fn layer_holders(&self, parent: ObjId, layer: Option<ObjKind>) -> Vec<ObjId> {
        match layer {
            Some(ObjKind::Background) => self.world.backgrounds(parent),
            _ => vec![parent],
        }
    }

    /// In a stack with HyperCard's addressing, the control with the kept
    /// HyperCard id `n` (OBJ-43) on the card meant, in the layer meant:
    /// `card button id 7`, `bg field id 3`, and `field id 3` (a background
    /// field, OBJ-31). A part's HyperCard id is unique only on its card or
    /// background, so it is looked for there, never in the whole stack.
    fn find_kept_id(
        &self,
        kind: ObjKind,
        n: i64,
        container: &Option<String>,
        layer: Option<ObjKind>,
        part: Option<&str>,
    ) -> Option<ObjId> {
        if !crate::objects::is_control(kind) {
            return None;
        }
        let parent = self.container_for(kind, container.clone()).ok()?;
        if !self.world.hc_addressing(parent) {
            return None;
        }
        let layer = self.layer_meant(kind, parent, layer);
        self.numbered(parent, kind, layer).into_iter().find(|c| {
            self.world.kept_id(*c) == Some(n) && part.is_none_or(|p| self.world.is_part(*c, p))
        })
    }

    /// Put text in place of a field's selection, or before or after it
    /// (SEL-6); with nothing selected, nothing happens.
    fn replace_selection(&mut self, value: &str, placement: Placement) -> Result<(), XtError> {
        let Some((field, a, b)) = self.selection else {
            return Ok(());
        };
        let text = self.world.get_prop(field, "text")?;
        let at = |n: usize| text.char_indices().nth(n).map_or(text.len(), |(i, _)| i);
        let (start, end) = match placement {
            Placement::Into => (a, b),
            Placement::Before => (a, a),
            Placement::After => (b, b),
        };
        let new = format!("{}{}{}", &text[..at(start)], value, &text[at(end)..]);
        self.world.set_prop(field, "text", &new)?;
        let caret = start + value.chars().count();
        self.selection = Some((field, caret, caret));
        self.selection_seq += 1;
        Ok(())
    }

    /// Before an op that reads the clipboard (CPY-5): what is on the
    /// system's, if the host shares it. Locked, it stays as it was then.
    fn look_at_clipboard(&mut self, host: &mut dyn Host) -> Option<Flow> {
        if std::mem::take(&mut self.clip.looked) || self.clipboard_locked() {
            return None;
        }
        match host.read_clipboard()? {
            Pending::Ready(read) => {
                self.take_in_clipboard(read, host);
                None
            }
            Pending::Later => Some(self.wait_for(Waiting::Clipboard)),
        }
    }

    /// What the host read from the system's clipboard. If it couldn't (a
    /// browser may refuse), the engine's own copy stands.
    fn take_in_clipboard(&mut self, read: Result<Vec<u8>, XtError>, host: &mut dyn Host) {
        let read = read.and_then(|r| crate::clipboard::read(&String::from_utf8_lossy(&r)));
        let Ok(mut raw) = read else { return };
        let marks = raw.iter().any(|(name, _)| name == "marks");
        let marked = raw
            .iter()
            .any(|(name, _)| name == crate::clipboard::OBJECTS);
        // CPY-6: objects copied here stay until something else is copied,
        // which only a host that marks them can tell.
        if !self.copied.is_empty() && (marked || !marks) {
            return;
        }
        self.copied.clear();
        self.clip.svg = None;
        raw.retain(|(name, _)| name != "marks" && name != crate::clipboard::OBJECTS);
        // CPY-9: objects copied in OpenXTalk or LiveCode.
        if let Some((_, data)) = raw.iter().find(|(n, _)| n == crate::clipboard::OXT_OBJECTS) {
            match host.read_objects(data) {
                Ok(mut objects) => {
                    // A widget with a stand-in is one here too (WID-3). Its
                    // saved state stays with it until it is pasted.
                    for object in &mut objects {
                        let (mut states, mut notes) = (Vec::new(), Vec::new());
                        self.stand_in_widgets(object, &mut states, &mut notes);
                        for (id, state) in states {
                            object.put_inside(id, "widgetstate", state);
                        }
                        if !notes.is_empty() {
                            object.notes.retain(|n| {
                                !n.starts_with("A widget (") || !n.contains(") became a plain part")
                            });
                        }
                    }
                    for note in objects.iter().flat_map(|o| &o.notes) {
                        self.warn(format!("Copied objects: {note}"), host);
                    }
                    let objects = objects.into_iter();
                    self.copied = objects
                        .map(crate::objects::Copied::from_elsewhere)
                        .collect();
                }
                Err(e) => self.warn(
                    format!("The objects on the clipboard can't be read: {}", e.message),
                    host,
                ),
            }
        }
        let mut kinds = crate::clipboard::by_kind(&raw);
        // Kinds the system can't hold stay beside the text they came with.
        let text = |a: &Array| a.get("text").map(|v| v.text().to_string());
        if text(&kinds).is_some() && text(&kinds) == text(&self.clipboard_data) {
            for (kind, value) in self.clipboard_data.iter() {
                if kinds.get(kind).is_none() {
                    kinds.set(kind, value.clone());
                }
            }
        }
        self.clipboard_data = kinds;
        self.clip.raw = raw;
        self.clip.ours = false;
    }

    /// `unlock the clipboard`, or the script ended or stopped at an error
    /// while it was locked: what changed goes to the system's now.
    fn unlock_clipboard(&mut self, host: &mut dyn Host) {
        self.hints.remove("lockclipboard");
        if self.clip.changed {
            self.clipboard_changed(host);
        }
    }

    fn clipboard_locked(&self) -> bool {
        self.hints.get("lockclipboard").is_some_and(|v| v == "true")
    }

    /// `the rawClipboardData` needs the clipboard locked, so that it can't
    /// change between two looks at it (CPY-6).
    fn require_clipboard_lock(&self) -> Result<(), XtError> {
        if self.clipboard_locked() {
            return Ok(());
        }
        Err(XtError::new(
            "Use the rawClipboardData between `lock the clipboard` and `unlock the clipboard`",
        ))
    }

    fn empty_clipboard(&mut self) {
        self.copied.clear();
        self.clipboard_data = Array::new();
        self.clip.raw.clear();
        self.clip.svg = None;
        self.clip.ours = true;
    }

    /// A script changed the clipboard: the system's gets it, or when it is
    /// unlocked (CPY-6).
    fn clipboard_changed(&mut self, host: &mut dyn Host) {
        self.clip.changed = self.clipboard_locked();
        if self.clip.changed {
            return;
        }
        let mut kinds: Vec<(String, Vec<u8>)> = Vec::new();
        if !self.copied.is_empty() {
            kinds.push(("objects".to_string(), Vec::new()));
            // CPY-11: for OpenXTalk, and other copies of libreXTalk.
            let objects = self.world.for_elsewhere(&self.copied);
            if let Some(data) = host.write_objects(&objects) {
                kinds.push((crate::clipboard::OXT_OBJECTS.to_string(), data));
            }
            // CPY-10: for drawing programs, as a picture, and as text for
            // those that read SVG from that.
            for kind in ["svg", "text"] {
                if let Some(svg) = &self.clip.svg {
                    kinds.push((kind.to_string(), svg.as_bytes().to_vec()));
                }
            }
        }
        for (kind, value) in self.clipboard_data.iter() {
            let data = match kind {
                "text" | "html" | "svg" | "files" => value.text().as_bytes().to_vec(),
                _ => value.bytes().into_owned(),
            };
            let kind = match kind {
                "image" => crate::clipboard::picture_kind(&data).unwrap_or(kind),
                _ => kind,
            };
            if crate::clipboard::is_kind(kind) && !kinds.iter().any(|(k, _)| k == kind) {
                kinds.push((kind.to_string(), data));
            }
        }
        for (name, data) in &self.clip.raw {
            if !crate::clipboard::is_known_name(name) {
                kinds.push((name.clone(), data.clone()));
            }
        }
        host.write_clipboard(&kinds);
    }

    /// The clipboard's text (CPY-4).
    fn clipboard_text(&self) -> String {
        self.clipboard_data
            .get("text")
            .map(|v| v.text().to_string())
            .unwrap_or_default()
    }

    /// `set the clipboardData["text"] to x`, and `put x into the clipboard`
    /// (CPY-4): the clipboard now holds that, not copied objects, and the
    /// host may put text on the system's clipboard too.
    fn set_clipboard(
        &mut self,
        key: &str,
        value: Value,
        host: &mut dyn Host,
    ) -> Result<(), XtError> {
        let key = key.to_lowercase();
        if matches!(value, Value::Array(_)) {
            return Err(XtError::new(format!(
                "The clipboardData[\"{key}\"] can't be an array"
            )));
        }
        self.empty_clipboard();
        self.clipboard_data.set(&key, value);
        self.clipboard_changed(host);
        Ok(())
    }

    /// Whether the object is a button in a stack with HyperCard's addressing,
    /// where the style `menu` is called `popup` (OBJ-31).
    fn has_popup_style(&self, id: ObjId) -> bool {
        self.world
            .get(id)
            .is_some_and(|o| o.kind == ObjKind::Button)
            && self.world.hc_addressing(id)
    }

    fn find_object(
        &mut self,
        kind: ObjKind,
        shape: ObjShape,
        operand: Option<String>,
        container: Option<String>,
        part: Option<&str>,
        mut layer: Option<ObjKind>,
    ) -> Result<ObjId, XtError> {
        // What the error messages call it: `button`, or `Counter`.
        let mut called = part.unwrap_or(kind_name(kind)).to_string();
        if let (ObjShape::Id, Some(text)) = (shape, &operand) {
            let n = to_number(text)?.trunc() as i64;
            // Ids are numbered per stack: look in the container's stack, as
            // in `button id 3 of stack "Demo"`, or else the current stack.
            let stack = match &container {
                Some(c) => {
                    let c = self.world.lookup_ref(c)?;
                    self.world.stack_of(c)
                }
                None => self.world.current_stack,
            };
            // A kept HyperCard id first (OBJ-43), on the layer meant.
            if let Some(found) = self.find_kept_id(kind, n, &container, layer, part) {
                return Ok(found);
            }
            return self
                .world
                .find_by_id(kind, n, stack)
                .filter(|id| part.is_none_or(|p| self.world.is_part(*id, p)))
                .ok_or_else(|| XtError::new(format!("There is no {called} id {n}")));
        }

        let mut kept = None;
        let (list, holders) = if kind == ObjKind::Stack {
            // `stack "Resources" of stack "Main"` (SUB-4): only its
            // substacks, as other stacks may have one of the same name.
            let list = match &container {
                Some(c) => {
                    let c = self.world.lookup_ref(c)?;
                    let home = self.world.stack_of(c).ok_or_else(object_gone)?;
                    self.world.substacks(self.world.mainstack(home))
                }
                None => self.world.stacks.clone(),
            };
            (Rc::new(list), Vec::new())
        } else {
            let parent = self.container_for(kind, container)?;
            layer = self.layer_meant(kind, parent, layer);
            if let Some(l) = layer {
                called = format!("{} {called}", kind_name(l));
            }
            let holders = self.layer_holders(parent, layer);
            let mut list = self.kept_numbered(parent, kind, layer);
            if let Some(p) = part {
                Rc::make_mut(&mut list).retain(|c| self.world.is_part(*c, p));
            }
            kept = part.is_none().then_some((parent, kind, layer));
            (list, holders)
        };
        let n = list.len();
        let mut describe = String::new();
        let picked: Option<ObjId> = match shape {
            ObjShape::At => {
                let text = operand.unwrap_or_default();
                if let Some(number) = parse_num(&text) {
                    let i = number.trunc() as i64;
                    describe = text;
                    if i >= 1 && (i as usize) <= n {
                        Some(list[(i - 1) as usize])
                    } else {
                        None
                    }
                } else {
                    describe = format!("\"{text}\"");
                    // The first in layer order, as in OpenXTalk (OBJ-34), and
                    // then inside scripted kinds too (OBJ-17).
                    self.first_numbered(kept, &list, &text)
                        .or_else(|| {
                            // A card control isn't on the background (OBJ-30).
                            let background = layer != Some(ObjKind::Card);
                            holders.iter().find_map(|p| {
                                self.world
                                    .find_named_within_part(*p, kind, &text, part, background)
                            })
                        })
                        // `stack (the topStack)`: the text is a reference (NAM-2).
                        .or_else(|| {
                            let id = self.world.lookup_ref(&text).ok()?;
                            let found = self.world.get(id)?.kind;
                            (found == kind && part.is_none()).then_some(id)
                        })
                }
            }
            ObjShape::Ordinal(ordinal) => {
                let index = match ordinal {
                    Ordinal::Nth(k) => k,
                    Ordinal::Last => n,
                    Ordinal::Middle => n / 2 + 1,
                    Ordinal::Any => {
                        if n == 0 {
                            0
                        } else {
                            (self.next_random() % n as u64) as usize + 1
                        }
                    }
                };
                describe = "in that position".to_string();
                if n > 0 && index >= 1 && index <= n {
                    Some(list[index - 1])
                } else {
                    None
                }
            }
            // PSH-4: `recent card`, the card shown before this one.
            ObjShape::Recent => {
                if kind != ObjKind::Card {
                    return Err(XtError::new("Only a card can be the recent one"));
                }
                return self
                    .history
                    .cards()
                    .filter(|c| self.world.get(*c).is_some())
                    .nth(1)
                    .ok_or_else(|| XtError::new("There is no recent card"));
            }
            ObjShape::Next | ObjShape::Prev => {
                let current = match kind {
                    ObjKind::Card => self.world.current_card,
                    ObjKind::Stack => self.world.current_stack,
                    ObjKind::Background => self
                        .world
                        .current_card
                        .and_then(|c| self.world.this_background(c)),
                    _ => {
                        return Err(XtError::new(
                            "Only stacks, backgrounds, and cards can be next or previous",
                        ))
                    }
                };
                describe = "there".to_string();
                // From a card that isn't marked, the next one after it (MRK-1).
                if let Some(here) = current.filter(|c| part.is_some() && !list.contains(c)) {
                    let stack = self.world.stack_of(here).unwrap_or(here);
                    let all = self.numbered(stack, kind, None);
                    let place = |c: &ObjId| all.iter().position(|x| x == c);
                    let before = list.iter().filter(|c| place(c) < place(&here)).count();
                    return match (shape, n) {
                        (_, 0) => Err(XtError::new(format!("There is no {called} {describe}"))),
                        (ObjShape::Next, _) => Ok(list[before % n]),
                        _ => Ok(list[(before + n - 1) % n]),
                    };
                }
                match current.and_then(|c| list.iter().position(|x| *x == c)) {
                    Some(pos) if n > 0 => {
                        let index = if matches!(shape, ObjShape::Next) {
                            (pos + 1) % n
                        } else {
                            (pos + n - 1) % n
                        };
                        Some(list[index])
                    }
                    _ => None,
                }
            }
            ObjShape::Id => None,
        };
        picked.ok_or_else(|| XtError::new(format!("There is no {called} {describe}")))
    }

    /// Fields and buttons hold text: a button's is its menu's items, so
    /// `put "Cut" into line 1 of button "Edit"` works (BTN-3).
    fn require_text(&self, id: ObjId) -> Result<(), XtError> {
        match self.world.get(id) {
            Some(o) if o.kind == ObjKind::Button => Ok(()),
            _ => self.require_field(id),
        }
    }

    fn require_field(&self, id: ObjId) -> Result<(), XtError> {
        match self.world.get(id) {
            Some(o) if o.kind == ObjKind::Field => Ok(()),
            Some(o) => Err(XtError::new(format!(
                "You can only put text into a field, not a {}",
                kind_name(o.kind)
            ))),
            None => Err(object_gone()),
        }
    }

    /// EDT-2: the editBackground of a stack, by any of its names.
    fn is_edit_background(&self, id: ObjId, name: &str) -> bool {
        matches!(
            name.to_lowercase().as_str(),
            "editbackground" | "editbkgnd" | "editbg"
        ) && self.world.get(id).map(|o| o.kind) == Some(ObjKind::Stack)
    }

    /// EDT-3: what was selected and isn't in the group being edited isn't
    /// shown any more, so Delete mustn't reach it.
    fn drop_unseen_selection(&mut self, stack: ObjId) {
        let card = self.world.shown_card(stack);
        let Some(group) = card.and_then(|card| self.edited_group_on(stack, card)) else {
            return;
        };
        let world = &self.world;
        let inside = |id: &ObjId| {
            let mut at = world.get(*id).and_then(|o| o.parent);
            while let Some(up) = at {
                if up == group {
                    return true;
                }
                at = world.get(up).and_then(|o| o.parent);
            }
            world.stack_of(*id) != Some(stack)
        };
        let kept: Vec<ObjId> = world.selected.iter().copied().filter(inside).collect();
        self.world.selected = kept;
    }

    fn edit_background(&mut self, stack: ObjId, value: &str) -> Result<(), XtError> {
        if to_bool(value)? {
            // A group `start editing` named stays the one edited.
            self.edited.entry(stack).or_insert(None);
            self.drop_unseen_selection(stack);
        } else {
            self.edited.remove(&stack);
        }
        Ok(())
    }

    /// EDT-2: where a new part of the current card goes instead, while its
    /// stack's background is edited: the group `start editing` named, if it
    /// is on this card, or else the card's first background, or its first
    /// group. None means the card, also when it has neither.
    fn edited_group(&self) -> Option<ObjId> {
        self.edited_group_on(self.world.current_stack?, self.world.current_card?)
    }

    /// The same for any stack and the card it shows. EDT-3: what is drawn
    /// and can be selected there is then only what is in this group.
    fn edited_group_on(&self, stack: ObjId, card: ObjId) -> Option<ObjId> {
        let chosen = self.edited.get(&stack)?;
        if let Some(group) = *chosen {
            // It may be in another group, which is on the card.
            let mut at = Some(group);
            while let Some(id) = at {
                if self.world.get(card)?.children.contains(&id) {
                    return Some(group);
                }
                at = self.world.get(id)?.parent;
            }
            return None;
        }
        let first = |kind| self.world.children_of_kind(card, kind).first().copied();
        first(ObjKind::Background).or_else(|| first(ObjKind::Group))
    }

    fn create_object(
        &mut self,
        kind: ObjKind,
        name: &str,
        parent_ref: Option<String>,
    ) -> Result<ObjId, XtError> {
        match kind {
            ObjKind::Stack => {
                let stack = self.world.create_stack(name);
                if let Some(card) = self.world.first_card(stack) {
                    self.world.show(card);
                }
                self.to_place.push(stack);
                // A new, untouched stack has nothing to lose (IDE-4).
                self.remember_saved(stack);
                Ok(stack)
            }
            ObjKind::Card | ObjKind::Background | ObjKind::AudioClip | ObjKind::VideoClip => {
                let stack = match parent_ref {
                    Some(text) => self.world.lookup_ref(&text)?,
                    None => self
                        .world
                        .current_stack
                        .ok_or_else(|| XtError::new("There is no current stack"))?,
                };
                if self.world.get(stack).map(|o| o.kind) != Some(ObjKind::Stack) {
                    return Err(XtError::new(format!(
                        "{} can only be made in a stack",
                        with_article(kind_name(kind))
                    )));
                }
                // A new card gets the backgrounds of the card its stack shows.
                let shown = self.world.shown_card(stack);
                let created = self.world.create(kind, name, Some(stack));
                if kind == ObjKind::Card {
                    for background in shown.map(|c| self.world.backgrounds(c)).unwrap_or_default() {
                        self.world.place(background, created, false);
                    }
                    if Some(stack) == self.world.current_stack {
                        let locked = self.locked("recent");
                        self.history.visit(shown, created, locked);
                        self.world.show(created);
                    }
                } else if kind == ObjKind::Background {
                    // And a new background goes on that card (OBJ-33).
                    if let Some(card) = shown {
                        self.world.place(created, card, false);
                    }
                }
                Ok(created)
            }
            _ => {
                let parent = match parent_ref {
                    Some(text) => self.world.lookup_ref(&text)?,
                    None => self
                        .edited_group()
                        .or(self.world.current_card)
                        .ok_or_else(|| XtError::new("There is no current card"))?,
                };
                let parent_kind = self.world.get(parent).map(|o| o.kind);
                if !matches!(
                    parent_kind,
                    Some(ObjKind::Card | ObjKind::Background | ObjKind::Group)
                ) {
                    return Err(XtError::new(
                        "A control can only be made on a card, a background, or a group",
                    ));
                }
                let created = self.world.create(kind, name, Some(parent));
                self.world.fit_groups(Some(parent)); // GRP-6
                Ok(created)
            }
        }
    }

    fn delete_object(&mut self, id: ObjId) -> Result<(), XtError> {
        let (kind, parent) = match self.world.get(id) {
            Some(o) => (o.kind, o.parent),
            None => return Err(object_gone()),
        };
        match kind {
            ObjKind::Stack => {
                if self.world.stacks.len() <= 1 {
                    return Err(XtError::new("Can't delete the last stack"));
                }
                let was_current = self.world.current_stack == Some(id);
                self.world.delete(id);
                if was_current {
                    // The stack in front now, or else any stack in memory.
                    let next = self
                        .world
                        .open
                        .first()
                        .or(self.world.stacks.first())
                        .copied();
                    self.world.current_stack = None;
                    self.world.current_card = None;
                    if let Some(card) = next.and_then(|s| self.world.shown_card(s)) {
                        self.world.show(card);
                    }
                }
            }
            ObjKind::Card => {
                let stack = parent.ok_or_else(object_gone)?;
                let cards = self.world.children_of_kind(stack, ObjKind::Card);
                if cards.len() <= 1 {
                    return Err(XtError::new("Can't delete the last card of a stack"));
                }
                let was_current = self.world.current_card == Some(id);
                let position = cards.iter().position(|c| *c == id).unwrap_or(0);
                self.world.delete(id);
                if was_current {
                    let remaining = self.world.children_of_kind(stack, ObjKind::Card);
                    let index = position.min(remaining.len().saturating_sub(1));
                    self.world.current_card = None;
                    if let Some(&card) = remaining.get(index) {
                        self.world.show(card);
                    }
                }
            }
            _ => self.world.delete(id),
        }
        Ok(())
    }

    /// A card of a stack, by its number, its name, or a reference such as
    /// `card id 1002` (OBJ-41). None when the stack has no such card.
    fn card_in_stack(&self, stack: ObjId, which: &str) -> Result<Option<ObjId>, XtError> {
        if self.world.get(stack).map(|o| o.kind) != Some(ObjKind::Stack) {
            return Err(XtError::new("The currentCard is a property of a stack"));
        }
        let which = which.trim();
        let cards = self.numbered(stack, ObjKind::Card, None);
        if let Ok(n) = which.parse::<usize>() {
            return Ok(n.checked_sub(1).and_then(|i| cards.get(i)).copied());
        }
        if let Some(card) = self.world.first_named(&cards, which) {
            return Ok(Some(card));
        }
        // `card id 1002`, as the currentCard reads for a card with no
        // name; only one in this stack.
        let found = self.world.lookup_ref(which).ok();
        Ok(found.filter(|c| cards.contains(c)))
    }

    /// Make `id` (a card, or a stack's first card) the current card. Returns
    /// the messages to send for `Op::SendOpening`, each on a line: its name,
    /// the card that gets it (WIN-12), and the id of the background it is
    /// about, if any (WIN-13), divided by tabs.
    ///
    /// A stack that opens gets messages of its own. One that was open and
    /// only comes to the front gets none, as in LiveCode.
    fn go_to(&mut self, id: ObjId) -> Result<String, XtError> {
        let new_card = self.card_to_show(id)?;
        let old = self.world.current_card;
        if old != Some(new_card) {
            let locked = self.locked("recent");
            self.history.visit(old, new_card, locked);
        }
        let opens = self.world.stack_of(new_card);
        let opens = opens.filter(|s| !self.world.open.contains(s));
        let messages = self.change_card(new_card)?;
        // LCK-6: opening a palette or a dialog unlocks recent, as OpenXTalk's
        // dictionary says.
        if opens.is_some_and(|s| matches!(self.world.mode_of(s), "palette" | "modeless" | "modal"))
        {
            self.hints.remove("lockrecent");
        }
        Ok(messages)
    }

    /// The card that `go` shows for a card, a stack, or a background.
    fn card_to_show(&self, id: ObjId) -> Result<ObjId, XtError> {
        let kind = self.world.get(id).map(|o| o.kind).ok_or_else(object_gone)?;
        Ok(match kind {
            ObjKind::Card => id,
            // A stack opens on the card it showed last (WIN-1).
            ObjKind::Stack => self
                .world
                .shown_card(id)
                .ok_or_else(|| XtError::new("That stack has no cards"))?,
            // A background: a card that shows it, as in HyperCard (OBJ-36).
            kind if crate::objects::is_group(kind) => self
                .world
                .card_with(id)
                .ok_or_else(|| XtError::new("No card has that background"))?,
            _ => return Err(XtError::new("You can only go to a card or a stack")),
        })
    }

    /// `go_to` for a card, leaving the history as it is: `go back` moves in
    /// it rather than adding to it (HIS-2).
    fn change_card(&mut self, new_card: ObjId) -> Result<String, XtError> {
        let old = self.world.current_card;
        // The card the stack shows already, if its window is open.
        let before = self
            .world
            .stack_of(new_card)
            .filter(|stack| self.world.open.contains(stack))
            .and_then(|stack| self.world.shown_card(stack));
        // Showing it also opens its stack and brings it to the front. With
        // a card to leave, that waits until its closeCard has run, so the
        // card is still `this card` there, as in OXT-Beyond 9.7.1 (GO-5,
        // observed 2026-12-24): the line `SWITCH` sends below does it.
        let leaving = before.is_some_and(|b| b != new_card) && old != Some(new_card);
        if !leaving {
            self.world.show(new_card);
        }
        if old == Some(new_card) && before.is_some() {
            return Ok(String::new());
        }
        // A queued visual effect plays on this change (VFX-2).
        if !leaving {
            if let Some(effect) = self.pending_effect.take() {
                self.show_effect(effect);
            }
        }
        if before == Some(new_card) {
            return Ok(String::new());
        }
        let opens = before.is_none();
        let left = before
            .map(|c| self.world.backgrounds(c))
            .unwrap_or_default();
        let entered = self.world.backgrounds(new_card);
        // The ids of the backgrounds in one list and not in the other.
        let only_in = |these: &[ObjId], those: &[ObjId]| -> Vec<i64> {
            let these = these.iter().filter(|b| !those.contains(b));
            these
                .filter_map(|b| self.world.get(*b))
                .map(|o| o.id)
                .collect()
        };
        let (closing, opening) = (only_in(&left, &entered), only_in(&entered, &left));
        // EVT-29: closeControl, preOpenControl, and openControl, for groups.
        let left_groups = before.map(|old| self.group_messages(old, "closeControl", new_card));
        let pre_groups =
            self.group_messages(new_card, "preOpenControl", before.unwrap_or(new_card));
        let open_groups = self.group_messages(new_card, "openControl", before.unwrap_or(new_card));
        let starts = opens && std::mem::take(&mut self.starting_up);
        let is_background = |id: &ObjId| self.kind_is_background(*id);
        let mut messages = String::new();
        let mut add = |name: &str, card: ObjId, background: Option<i64>| {
            let reference = self.world.ref_string(card).unwrap_or_default();
            let background = background.map(|id| id.to_string()).unwrap_or_default();
            messages.push_str(&format!("{name}\t{reference}\t{background}\n"));
        };
        if let Some(old) = before {
            let groups = left_groups.unwrap_or_default();
            for (_, group) in groups.iter().filter(|(top, _)| !is_background(top)) {
                add("closeControl", *group, None);
            }
            add("closeCard", old, None);
            for (_, group) in groups.iter().filter(|(top, _)| is_background(top)) {
                add("closeControl", *group, None);
            }
            for id in closing {
                add("closeBackground", old, Some(id));
            }
        }
        if leaving {
            add(SWITCH, new_card, None);
        }
        // STU-1: the program's first stack hears `startup` first.
        if starts {
            add("startup", new_card, None);
        }
        for prefix in ["preOpen", "open"] {
            if opens {
                add(&format!("{prefix}Stack"), new_card, None);
            }
            for id in &opening {
                add(&format!("{prefix}Background"), new_card, Some(*id));
            }
            let groups = if prefix == "preOpen" {
                &pre_groups
            } else {
                &open_groups
            };
            for (_, group) in groups.iter().filter(|(top, _)| is_background(top)) {
                add(&format!("{prefix}Control"), *group, None);
            }
            add(&format!("{prefix}Card"), new_card, None);
            for (_, group) in groups.iter().filter(|(top, _)| !is_background(top)) {
                add(&format!("{prefix}Control"), *group, None);
            }
        }
        Ok(messages)
    }

    /// EVT-29: the groups of a card that hear `message` as it opens or
    /// closes, each with the group of the card it is in: front to back, a
    /// group before those in it. A background only when it isn't on `other`,
    /// the card left or gone to, if that is another. A message goes up the
    /// message path, so a group in one that handles it gets its own only if
    /// it is a scripted part, which has to hear it to work.
    fn group_messages(&self, card: ObjId, message: &str, other: ObjId) -> Vec<(ObjId, ObjId)> {
        let shared = match other == card {
            true => Vec::new(),
            false => self.world.backgrounds(other),
        };
        let key = message.to_lowercase();
        let mut out = Vec::new();
        let groups = |id: ObjId| -> Vec<ObjId> {
            let children = self.world.get(id).map(|o| o.children.as_slice());
            let children = children.unwrap_or_default().iter().rev().copied();
            children
                .filter(|c| {
                    let kind = self.world.get(*c).map(|o| o.kind);
                    kind.is_some_and(crate::objects::is_group)
                })
                .collect()
        };
        // What is still to look at: a group, and whether one it is in
        // handles the message.
        for top in groups(card) {
            if shared.contains(&top) {
                continue;
            }
            let mut todo = vec![(top, false)];
            while let Some((group, handled)) = todo.pop() {
                let Some(object) = self.world.get(group) else {
                    continue;
                };
                let own = object.handlers.contains_key(&key)
                    || self.definition_handler(group, &key, 1).is_some();
                let hears = match handled {
                    true => own && object.part.is_some(),
                    // By the card, the stack, or a library; not by a
                    // background, which hears of itself.
                    false => {
                        let found = || self.find_handler(group, message, None);
                        let elsewhere = |owner: Option<ObjId>| {
                            !owner.is_some_and(|o| self.kind_is_background(o))
                        };
                        own || (group == top && found().is_some_and(|(o, _)| elsewhere(o)))
                    }
                };
                if hears {
                    out.push((top, group));
                }
                let inside = groups(group).into_iter().rev();
                todo.extend(inside.map(|g| (g, handled || own)));
            }
        }
        out
    }

    // ----- host calls that finish now or later (HST-1 to HST-3) -------------

    /// Start waiting: stay on the current op so it comes back when `run` is
    /// called again.
    fn wait_for(&mut self, waiting: Waiting) -> Flow {
        self.waits.push((self.frames.len(), waiting));
        self.frame_mut().pc -= 1;
        Flow::Wait
    }

    /// Back at the op that is waiting: finish it if the host has replied,
    /// or keep waiting.
    fn resume_waiting(&mut self, host: &mut dyn Host) -> Result<Flow, XtError> {
        // A modal stack is waited for until it closes or stops being modal.
        if let Some((_, Waiting::Modal { stack })) = self.waits.last() {
            let stack = *stack;
            let still_modal =
                self.world.open.contains(&stack) && waits_to_close(self.world.mode_of(stack));
            if still_modal {
                self.frame_mut().pc -= 1;
                // An event may have run meanwhile: tell of what it changed.
                return Ok(match self.tell_next()? {
                    true => Flow::Continue,
                    false => Flow::Wait,
                });
            }
            self.waits.pop();
            // What was chosen from a stack shown as a menu (MNU-28).
            if let Some((_, choice)) = self.menu_choice.take_if(|(from, _)| *from == stack) {
                self.result = Value::from(choice);
            }
            return Ok(Flow::Continue);
        }
        let Some(reply) = self.reply.take() else {
            self.frame_mut().pc -= 1;
            return Ok(Flow::Wait);
        };
        let Some((_, waiting)) = self.waits.pop() else {
            return Ok(Flow::Continue);
        };
        match (waiting, reply) {
            (Waiting::Answer { labels }, HostReply::Button(choice)) => {
                self.finish_answer(&labels, choice)
            }
            (
                Waiting::Pick {
                    buttons,
                    lines,
                    multiple,
                },
                HostReply::Picked(button, chosen),
            ) => self.finish_pick(buttons, lines, multiple, button, chosen),
            (Waiting::Text { grants }, HostReply::Text(text)) => {
                if grants {
                    self.grant(text.as_deref());
                }
                self.finish_text(text)
            }
            (Waiting::Measure { id, width }, HostReply::Text(size)) => {
                let value = self.formatted_size(id, width, size);
                self.push(value);
            }
            (Waiting::MeasureText { id, text, mode }, HostReply::Text(size)) => {
                let value = self.text_measure(id, &text, &mode, size);
                self.push(value);
            }
            (Waiting::FormattedText { field }, HostReply::Text(text)) => {
                let value = self.wrapped_text(field, text);
                self.push(value);
            }
            (Waiting::CharPlace { field, at }, HostReply::Text(place)) => {
                let value = self.char_place(field, at, place);
                self.push(value);
            }
            (Waiting::Snapshot, HostReply::Read(png)) => self.push(png?),
            (Waiting::MouseColor, HostReply::Read(png)) => {
                let value = self.first_pixel(&png?)?;
                self.push(value);
            }
            // The PDF is made; writing it may be another wait.
            (Waiting::Print { pdf }, HostReply::Read(done)) => {
                if let Some(waiting) = self.printed(done, pdf, host)? {
                    return Ok(self.wait_for(waiting));
                }
            }
            (Waiting::ReadUrl { binary, file }, HostReply::Read(read)) => {
                self.url_read(read, binary, file, host)?;
            }
            (Waiting::WriteUrl { file }, HostReply::Saved(done)) => {
                self.url_written(done, file, host)?;
            }
            (Waiting::Exists { negate }, HostReply::Script(said)) => {
                self.push(boolean(answered_yes(said) != negate));
            }
            (Waiting::DefaultFolder { path }, HostReply::Script(said)) => {
                self.set_default_folder(path, answered_yes(said));
            }
            (Waiting::MakeFolder, HostReply::Saved(done)) => self.folder_made(done, host),
            (Waiting::DeletePath, HostReply::Saved(done)) => self.path_deleted(done, host),
            (Waiting::RenamePath, HostReply::Saved(done)) => self.path_renamed(done, host),
            (Waiting::Socket(gives), HostReply::Read(done)) => self.socket_done(gives, done)?,
            (Waiting::SystemFact { list, index }, HostReply::Script(said)) => {
                self.finish_fact(list, index, said.unwrap_or_default());
            }
            (
                Waiting::OpenFile {
                    name,
                    path,
                    mode,
                    binary,
                    encoding,
                },
                HostReply::Read(read),
            ) => {
                self.finish_open_file((name, path), mode, binary, encoding, read);
            }
            (Waiting::ListFolder, HostReply::Read(read)) => self.finish_list(read),
            // The op that asked runs now, with the clipboard as it is.
            (Waiting::Clipboard, HostReply::Read(read)) => {
                self.take_in_clipboard(read, host);
                self.clip.looked = true;
                self.frame_mut().pc -= 1;
            }
            (Waiting::Shell, HostReply::Script(done)) => self.finish_shell(done),
            (Waiting::Web { wants_value }, HostReply::Foreign(done)) => {
                self.web_answered(done, wants_value);
            }
            (Waiting::Foreign { wants_value }, HostReply::Foreign(done)) => {
                self.finish_foreign(done, wants_value)?;
            }
            (Waiting::DoShell, HostReply::Script(done)) => self.finish_do_shell(done)?,
            (
                Waiting::PlayFile {
                    name,
                    looping,
                    clip,
                    others,
                },
                HostReply::Read(read),
            ) => match (read, clip) {
                (Err(_), Some(clip)) if !others.is_empty() => {
                    let flow = self.read_clip(name, clip, others, host)?;
                    return Ok(flow.unwrap_or(Flow::Continue));
                }
                (Ok(data), Some(clip)) => self.play_clip(name, data, clip, host)?,
                (Ok(data), None) => self.start_sound(
                    Sound {
                        name,
                        data,
                        looping,
                        video: false,
                    },
                    host,
                )?,
                (Err(e), _) => self.result = Value::from(e.message),
            },
            (Waiting::CloseFile, HostReply::Saved(done)) => {
                self.result = Value::from(done.err().map(|e| e.message).unwrap_or_default());
            }
            (Waiting::UsingFile { path }, HostReply::Read(read)) => {
                self.finish_using(&path, read?)?;
            }
            (Waiting::UsingFont { path }, HostReply::Read(read)) => self.finish_font(path, read),
            (Waiting::JavaScript, HostReply::Script(value)) => {
                self.result = Value::from(value?);
            }
            (Waiting::Save { stack, path }, HostReply::Saved(done)) => {
                self.finish_save(stack, path, done)?
            }
            (Waiting::Revert { stack, path }, HostReply::Opened(tree)) => {
                self.finish_revert_read(stack, path, tree)?;
            }
            (Waiting::Open { path }, HostReply::Opened(tree)) => self.finish_open(path, tree)?,
            // `reply` only accepts the matching kind.
            _ => return Err(XtError::new("Internal error: the wrong kind of reply")),
        }
        Ok(Flow::Continue)
    }

    /// The half of a measured `width,height` that was asked for (MSR-1). With
    /// no measure, as under `xt`, where nothing is drawn, an estimate: letters
    /// half as wide as their size, on lines a third taller than it.
    /// The compatibleVersion of the stack whose script runs (VER-4), from
    /// its mainstack, if it has one.
    /// VER-7 (maintainer, 2026-12-24): as a stack is saved, its version gets
    /// HyperCard's five items. The version that made it stays, or is this
    /// one for a stack made here; every save writes the whole file, as
    /// compacting did in HyperCard, so the next three are this version; and
    /// the fifth is when, in `the seconds`.
    fn stamp_version(&mut self, stack: ObjId, host: &mut dyn Host) -> Result<(), XtError> {
        let ours = long_version(&own_version());
        let made = match self.world.get_prop(stack, "version") {
            // A stack imported with its versions keeps who made it, even
            // when its file didn't say (empty).
            Ok(old) if !old.is_empty() => old.split(',').next().unwrap_or_default().to_string(),
            _ => ours.clone(),
        };
        let now = host.now().as_secs();
        let value = format!("{made},{ours},{ours},{ours},{now}");
        self.world.set_prop(stack, "version", &value)
    }

    fn compatible_version(&self) -> Option<String> {
        let me = self.frames.last().and_then(|f| f.me)?;
        let stack = self.world.stack_of(me)?;
        let main = self.world.mainstack(stack);
        let v = self.world.get_prop(main, "compatibleversion").ok()?;
        let v = v.trim();
        (!v.is_empty()).then(|| v.to_string())
    }

    /// `measureText` (MSR-2): the width, or `width,height` for "size", of
    /// text in a control's font, as the page measured it; without a page,
    /// an estimate from the text size, as `formatted_size` makes.
    fn text_measure(&self, id: ObjId, text: &str, mode: &str, measured: Option<String>) -> Value {
        let (w, h) = match measured.as_deref().and_then(|s| s.split_once(',')) {
            Some((w, h)) => (w.trim().to_string(), h.trim().to_string()),
            None => {
                let size = self
                    .world
                    .get_prop(id, "textsize")
                    .ok()
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|s| *s > 0.0)
                    .unwrap_or(12.0);
                let lines: Vec<&str> = text.split('\n').collect();
                let widest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
                let w = (widest as f64 * size / 2.0).ceil();
                let h = (lines.len() as f64 * size * 4.0 / 3.0).ceil();
                (w.to_string(), h.to_string())
            }
        };
        Value::from(if mode == "size" {
            format!("{w},{h}")
        } else {
            w
        })
    }

    /// What `if`, `while`, `and`, `or`, and `not` read. Empty, as a global no
    /// script has set yet is, counts as false, as in OpenXTalk (TOL-13); a
    /// development host hears of it, as of empty used as a number (OPR-7).
    fn condition(&mut self, text: &str, host: &mut dyn Host) -> Result<bool, XtError> {
        if text.is_empty() {
            self.warn(
                "Empty is used as true or false here, so it counts as false".to_string(),
                host,
            );
            return Ok(false);
        }
        to_bool(text)
    }

    fn formatted_size(&self, id: ObjId, width: bool, measured: Option<String>) -> Value {
        if let Some((w, h)) = measured.as_deref().and_then(|s| s.split_once(',')) {
            return Value::from(if width { w } else { h });
        }
        let prop = |name: &str| self.world.get_prop(id, name).unwrap_or_default();
        let number = |name: &str| prop(name).parse::<f64>().ok();
        let size = number("textsize").filter(|s| *s > 0.0).unwrap_or(12.0);
        let is_field = self.world.get(id).is_some_and(|o| o.kind == ObjKind::Field);
        let mut text = prop(if is_field { "text" } else { "label" });
        if text.is_empty() && !is_field {
            text = prop("name");
        }
        // Around the text: its margins and border.
        let [left, top, right, bottom] = self.world.text_room(id);
        let edges = left + right;
        let field_room = (number("width").unwrap_or(0.0) - edges).max(size);
        let room = if is_field && prop("dontwrap") != "true" {
            field_room
        } else {
            f64::INFINITY
        };
        // Each line's own settings take room too (PAR-5).
        let settings = self.world.get(id).map(|o| &o.styles).filter(|_| is_field);
        let first = number("firstindent").unwrap_or(0.0);
        let (mut widest, mut lines, mut space) = (0.0_f64, 0.0, 0.0);
        for (n, line) in text.split('\n').enumerate() {
            let line_settings = settings.map(|s| s.line(n)).unwrap_or_default();
            // PAR-12: a hidden line takes no room, one that doesn't wrap has
            // one row, and a border and padding stand around the text.
            if line_settings.contains_key("hidden") {
                continue;
            }
            let of = |key: &str| line_settings.get(key).and_then(|v| v.parse::<f64>().ok());
            let mut sides = of("leftindent").unwrap_or(0.0) + of("rightindent").unwrap_or(0.0);
            // A list's levels (PAR-9).
            if let Some(depth) = of("listdepth") {
                sides += depth * of("listindent").unwrap_or(crate::styles::LIST_INDENT as f64);
            }
            let around = of("borderwidth").unwrap_or(0.0) + of("padding").unwrap_or(0.0);
            sides += 2.0 * around;
            space += 2.0 * around;
            let room = match line_settings.get("dontwrap").map(String::as_str) {
                Some("true") => f64::INFINITY,
                Some(_) => field_room,
                None => room,
            };
            let room = (room - sides).max(size);
            let long = line.chars().count() as f64 * size / 2.0
                + of("firstindent").unwrap_or(if is_field { first } else { 0.0 });
            widest = widest.max(long.min(room) + sides);
            lines += (long / room).ceil().max(1.0);
            space += of("spaceabove").unwrap_or(0.0) + of("spacebelow").unwrap_or(0.0);
        }
        let needed = if width {
            widest + edges
        } else {
            lines * (size * 4.0 / 3.0) + space + top + bottom
        };
        Value::from(needed.ceil().to_string())
    }

    fn finish_answer(&mut self, labels: &[String], choice: usize) {
        let picked = labels[choice.min(labels.len() - 1)].clone();
        self.write_var("it", picked);
    }

    /// `pick` (PCK-2): the last button gives the chosen line numbers, by
    /// commas, in order; the one before it gives 0, the one before that -1,
    /// and so on (PCK-4): with three, as MediaTalk has it, the second gives
    /// 0 and the first -1. Numbers past the list are dropped, and a single
    /// choice keeps only the first.
    fn finish_pick(
        &mut self,
        buttons: usize,
        lines: usize,
        multiple: bool,
        button: usize,
        mut chosen: Vec<usize>,
    ) {
        let last = buttons.saturating_sub(1);
        let value = if button >= last {
            chosen.retain(|n| (1..=lines).contains(n));
            chosen.sort_unstable();
            chosen.dedup();
            if !multiple {
                chosen.truncate(1);
            }
            chosen
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(",")
        } else {
            (button as i64 - (last as i64 - 1)).to_string()
        };
        self.write_var("it", value);
    }

    /// `ask` and the dialog forms: the reply goes in `it`; a cancel leaves
    /// `it` empty and sets `the result` to Cancel.
    fn finish_text(&mut self, reply: Option<String>) {
        match reply {
            Some(text) => {
                self.write_var("it", text);
                self.result = Value::default();
            }
            None => {
                self.write_var("it", String::new());
                self.result = "Cancel".into();
            }
        }
    }

    fn finish_save(
        &mut self,
        stack: ObjId,
        path: String,
        done: Result<(), XtError>,
    ) -> Result<(), XtError> {
        // SFM-10: a stack that can't be saved leaves the reason in `the
        // result`, as MetaCard's and LiveCode's scripts check it, rather
        // than stop the script.
        if let Err(e) = done {
            self.result = Value::from(e.message);
            return Ok(());
        }
        self.result = Value::default();
        if self.world.get(stack).is_some() {
            self.world.files.insert(stack, path);
            self.remember_saved(stack);
        }
        Ok(())
    }

    /// Keep a stack's mainstack as it is now: saved, opened, or just made,
    /// it has no changes (IDE-4).
    fn remember_saved(&mut self, stack: ObjId) {
        let main = self.world.mainstack(stack);
        if let Ok(tree) = self.world.export(main) {
            self.saved_trees.insert(main, unchanged_form(tree));
        }
    }

    /// `the xtChanged of stack` (IDE-4): whether its mainstack would save
    /// differently from when it was opened, saved, or made. Where its
    /// window is and which card it shows don't count: they change as it is
    /// used, not made.
    fn stack_changed(&self, stack: ObjId) -> bool {
        let main = self.world.mainstack(stack);
        let Ok(now) = self.world.export(main) else {
            return false;
        };
        self.saved_trees.get(&main) != Some(&unchanged_form(now))
    }

    /// RVT-1: the file of the stack to revert was read. Pushes the stack
    /// to close, or, when it can't be, says why in the result; one that
    /// isn't open is replaced at once, and stays closed.
    fn finish_revert_read(
        &mut self,
        stack: ObjId,
        path: String,
        tree: Result<PartNode, XtError>,
    ) -> Result<(), XtError> {
        match tree {
            Err(e) => {
                self.result = Value::from(e.message);
                self.frame_mut().pc += REVERT_OPS;
            }
            Ok(tree) => {
                self.result = Value::default();
                self.reverting = Some((stack, path, tree));
                if self.world.open.contains(&stack) {
                    let text = self.world.ref_string(stack).ok_or_else(object_gone)?;
                    self.push(text);
                } else {
                    self.swap_reverted()?;
                    self.frame_mut().pc += REVERT_OPS;
                }
            }
        }
        Ok(())
    }

    /// RVT-1: the stack read from the file takes the old one's place, with
    /// its substacks. Gives the reference of the one that was reverted.
    fn swap_reverted(&mut self) -> Result<String, XtError> {
        let (stack, path, tree) = self.reverting.take().ok_or_else(object_gone)?;
        let name = self.world.get_prop(stack, "name").unwrap_or_default();
        let main = self.world.mainstack(stack);
        // The new one first: it may be the only stack in memory.
        self.finish_open(path, Ok(tree))?;
        let new = self.pop()?;
        let new = self.stack_ref(&new)?;
        self.delete_object(main)?;
        let mut file = vec![new];
        file.extend(self.world.substacks(new));
        // Deleting the stack in front may have shown one of these in its
        // place; `go` opens it, with its messages.
        for shown in &file {
            if self.world.open.contains(shown) {
                self.world.close(*shown);
            }
        }
        let same = self.world.first_named(&file, &name).unwrap_or(new);
        self.world.ref_string(same).ok_or_else(object_gone)
    }

    /// `clear` (SEL-20): the selected objects, or the selected text.
    fn clear_selected(&mut self) -> Result<(), XtError> {
        if self.world.selected.is_empty() {
            return self.replace_selection("", Placement::Into);
        }
        for id in self.world.selected.clone() {
            // One in a group already deleted is gone.
            if self.world.get(id).is_some() {
                self.delete_object(id)?;
            }
        }
        Ok(())
    }

    fn finish_open(
        &mut self,
        path: String,
        tree: Result<PartNode, XtError>,
    ) -> Result<(), XtError> {
        let wanted = self.wanted_stack.take();
        let mut tree = tree?;
        // A stack whose file holds no name takes the file's (SFM-8), as a
        // HyperCard stack does: its name is its file name.
        if !tree.props.iter().any(|(k, _)| k == "name") {
            let file = path.rsplit(['/', '\\']).next().unwrap_or(&path);
            let cut = file.len().saturating_sub(5);
            let name = match file.get(cut..) {
                Some(end) if end.eq_ignore_ascii_case(".stak") => &file[..cut],
                _ => file,
            };
            if !name.is_empty() {
                tree.props.push(("name".to_string(), Value::from(name)));
                tree.props.sort_by(|a, b| a.0.cmp(&b.0));
            }
        }
        // The frame of the script that opens it: adding the stack may put
        // its widgets' stand-ins' OnLoad handlers above it, to run first
        // (WID-3), and the stack's reference is this script's, not theirs.
        let opener = self.frames.len();
        let stack = self.add_stack(&tree)?;
        self.world.files.insert(stack, path);
        // WIN-38: a stack saved without a place of its own gets one.
        if !tree.props.iter().any(|(k, _)| k == "rect") {
            self.to_place.push(stack);
        }
        self.remember_saved(stack);
        // STF-1: a file without the stack it was listed for gives no
        // reference, only the name, which is then not found.
        let named = match &wanted {
            Some(name) => self.world.first_named(&self.world.stacks, name),
            None => Some(stack),
        };
        let text = named
            .and_then(|id| self.world.ref_string(id))
            .or(wanted)
            .unwrap_or_default();
        match opener.checked_sub(1).and_then(|i| self.frames.get_mut(i)) {
            Some(frame) => frame.stack.push(Value::from(text)),
            None => self.push(text),
        }
        Ok(())
    }

    /// A stack as a tree of plain data, for a host or a tool that saves
    /// stacks itself (SFM-1). `reference` is a stack reference such as
    /// `stack id 1`.
    pub fn export_stack(&self, reference: &str) -> Result<PartNode, XtError> {
        let id = self.world.lookup_ref(reference)?;
        if self.world.get(id).map(|o| o.kind) != Some(ObjKind::Stack) {
            return Err(XtError::new("Only a stack can be exported"));
        }
        self.export_with_part_files(id)
    }

    /// A stack as `export_stack` gives it, with each object's own custom
    /// properties apart from the engine's, as another program's stack file
    /// keeps them (OXT-20).
    pub fn export_stack_apart(&self, reference: &str) -> Result<PartNode, XtError> {
        let mut tree = self.export_stack(reference)?;
        self.world.custom_apart(&mut tree);
        Ok(tree)
    }

    /// Add the stack in a tree to the engine without going to it, and
    /// return its reference (SFM-2).
    pub fn import_stack(&mut self, tree: &PartNode) -> Result<String, XtError> {
        let stack = self.add_stack(tree)?;
        // Handed over whole, as from a file: nothing to lose yet (IDE-4).
        self.remember_saved(stack);
        Ok(self.world.ref_string(stack).unwrap_or_default())
    }

    /// Build a stack from a tree and compile its scripts. If any script has
    /// an error, the whole stack is removed again, so a stack is either
    /// opened completely or not at all.
    fn add_stack(&mut self, tree: &PartNode) -> Result<ObjId, XtError> {
        // The part files the stack carries (PRT-8), before its scripts are
        // read, so they can use those kinds. A file loaded already wins;
        // if the stack's copy differs, the result says so.
        // What an import from another program couldn't keep (OXT-4).
        let mut notes = tree.notes.clone();
        for (name, source) in &tree.part_files {
            match self.part_files.get(&name.to_lowercase()) {
                Some((_, loaded)) => {
                    if loaded.as_ref() != source.as_str() {
                        notes.push(format!(
                            "Using the loaded part file {name}, not the different copy saved in the stack"
                        ));
                    }
                }
                None => self.load_part_file(name, source)?,
            }
        }
        // LiveCode widgets with a stand-in become its instances (WID-3).
        let mut tree = tree.clone();
        let mut loads = Vec::new();
        self.stand_in_widgets(&mut tree, &mut loads, &mut notes);
        self.pictures.add_hypercard_icons(&mut tree, &mut notes);
        let tree = &tree;
        self.world.import_notes = tree.imported.then(Vec::new);
        let imported = self.world.import_stack(tree);
        notes.extend(self.world.import_notes.take().unwrap_or_default());
        let (stack, scripts) = imported?;
        for (id, text) in scripts {
            if let Err(e) = self.set_script(id, &text) {
                // OXT-6, OXT-18: a script that doesn't compile never stops a
                // stack opening, whether it was imported or saved by
                // libreXTalk (a saved copy of an imported stack keeps its
                // scripts as they were), as OpenXTalk opens any stack.
                {
                    // OpenXTalk ignores lines outside the handlers, so a
                    // script that has some still runs (OXT-15).
                    let mut ran = self.set_script(id, &handlers_only(&text)).is_ok();
                    let which = self.world.name_form(id, "name").unwrap_or_default();
                    // OXT-19: a handler that doesn't compile is commented
                    // out, with why, so the rest of the script runs.
                    let mut kept = text.clone();
                    if !ran {
                        let (fixed, out) = self.comment_out_failing(id, &text);
                        if !out.is_empty() {
                            ran = true;
                            kept = fixed;
                            for (name, why) in out {
                                notes.push(format!(
                                    "The handler {name} of {which}'s script doesn't compile in libreXTalk, so it was commented out ({why})"
                                ));
                            }
                        }
                    }
                    // OXT-6: keep the text, note why it doesn't run yet.
                    if let Some(obj) = self.world.get_mut(id) {
                        obj.props
                            .insert("script".to_string(), Value::from(kept.as_str()));
                    }
                    if ran && kept != text {
                        continue;
                    }
                    if ran {
                        notes.push(format!(
                            "Lines outside the handlers of {which}'s script are ignored, as in OpenXTalk"
                        ));
                        continue;
                    }
                    notes.push(format!(
                        "The script of {which} doesn't run in libreXTalk yet; its text was kept ({})",
                        e.message.trim_start_matches("The script has an error ")
                    ));
                }
            }
        }
        if !notes.is_empty() {
            self.result = Value::from(notes.join("\n"));
        }
        // Each stand-in takes up what its widget saved (WID-3), after the
        // notes, which its handler keeps.
        for (id, state) in loads {
            if let Some(obj) = self.world.find_by_id(ObjKind::Part, id, Some(stack)) {
                self.send_to_definition(obj, "OnLoad", vec![state])?;
            }
        }
        Ok(stack)
    }

    /// The definition standing in for a LiveCode widget kind (WID-3): the
    /// one whose `widgetKind` property's default is that kind.
    fn stand_in_for(&self, widget_kind: &str) -> Option<Rc<PartDef>> {
        let mut found: Vec<&Rc<PartDef>> = self
            .world
            .parts
            .values()
            .filter(|d| {
                d.props.iter().any(|p| {
                    p.name.eq_ignore_ascii_case("widgetkind")
                        && p.default.eq_ignore_ascii_case(widget_kind)
                })
            })
            .collect();
        // The same answer every time, whatever order the registry keeps.
        found.sort_by(|a, b| a.name.cmp(&b.name));
        found.first().map(|d| Rc::clone(d))
    }

    /// Turn the widgets in a tree that have a stand-in into its instances
    /// (WID-3): the base kind, the definition's name, and the saved state
    /// taken out, to be given to `OnLoad` once the stack is built.
    fn stand_in_widgets(
        &self,
        node: &mut PartNode,
        loads: &mut Vec<(i64, Value)>,
        notes: &mut Vec<String>,
    ) {
        // OXT-33: one of libreXTalk's own parts, saved as the control it
        // extends. Left alone if there is no such part here.
        if node.part.is_none() {
            if let Some(at) = node.props.iter().position(|(k, _)| k == OUR_PART) {
                let name = node.props[at].1.text().to_lowercase();
                let known = self.world.parts.contains_key(&name);
                if known && name == crate::oxt_search::KIND && node.kind == "group" {
                    crate::oxt_search::from_group(node);
                }
                let base = |d: &PartDef| crate::objects::kind_name(d.base) == node.kind;
                if let Some(def) = self.world.parts.get(&name).filter(|d| base(d)) {
                    node.part = Some(def.name.clone());
                    node.props.retain(|(k, _)| k != OUR_PART);
                }
            }
        }
        if node.kind == "part" && node.part.is_none() {
            let kind = node
                .props
                .iter()
                .find(|(k, _)| k == "widgetkind")
                .map(|(_, v)| v.text().to_string());
            if let Some(def) = kind.as_deref().and_then(|k| self.stand_in_for(k)) {
                let kind = kind.unwrap_or_default();
                node.kind = crate::objects::kind_name(def.base).to_string();
                node.part = Some(def.name.clone());
                let state = node
                    .props
                    .iter()
                    .position(|(k, _)| k == "widgetstate")
                    .map(|at| node.props.remove(at).1)
                    .unwrap_or_default();
                loads.push((node.id, state));
                // The importer's note said it would be a plain part.
                let plain = format!("A widget ({kind}) became a plain part");
                notes.retain(|n| !n.starts_with(&plain));
                let note = format!(
                    "A widget ({kind}) is drawn by libreXTalk's {} stand-in",
                    def.name
                );
                if !notes.contains(&note) {
                    notes.push(note);
                }
            }
        }
        for child in &mut node.children {
            self.stand_in_widgets(child, loads, notes);
        }
    }

    /// Set an object's script from a value (PRP-4). A script is plain text
    /// only: an array (or, once it exists, binary data) is an error, never
    /// quietly turned into empty text, which would wipe the script.
    fn set_script_value(&mut self, id: ObjId, value: &Value) -> Result<(), XtError> {
        match value {
            Value::Text(text) | Value::Typed(text, _) => self.set_script(id, text),
            Value::Array(_) => Err(XtError::new(
                "The script of an object must be plain text, not an array",
            )),
            Value::Data(_) => Err(XtError::new(
                "The script of an object must be plain text, not binary data",
            )),
        }
    }

    /// OXT-19: comment out, one at a time, the handlers of a script that
    /// don't compile, until the rest does. Gives the new text and each
    /// handler commented out with its error; nothing if the error isn't in
    /// a handler, or the rest still doesn't compile.
    fn comment_out_failing(&mut self, id: ObjId, text: &str) -> (String, Vec<(String, String)>) {
        let mut text = text.to_string();
        let mut out = Vec::new();
        // Each round comments out one handler, so this ends.
        for _ in 0..text.lines().count() {
            // The parser's own error has the line, which `set_script`'s
            // message only names in its text.
            let source = handlers_only(&text);
            let hc = self.world.hc_addressing(id);
            let e = match parse_script_hc(&source, &self.part_names(), hc) {
                Ok(_) => match self.set_script(id, &source) {
                    Ok(()) => return (text, out),
                    Err(_) => break,
                },
                Err(e) => e,
            };
            let Some((first, last, name)) = e.line.and_then(|l| handler_around(&text, l)) else {
                break;
            };
            let why = e.message.clone();
            text = comment_lines(&text, first, last, &why);
            out.push((name, why));
        }
        (text, Vec::new())
    }

    /// Compile a script and install its handlers on an object.
    fn set_script(&mut self, id: ObjId, text: &str) -> Result<(), XtError> {
        // HCW-1: a HyperCard stack's scripts may name variables with chunk
        // words.
        let hc = self.world.hc_addressing(id);
        let script = parse_script_hc(text, &self.part_names(), hc).map_err(|e| {
            let place = e
                .line
                .map(|l| format!(" (script line {})", l + 1))
                .unwrap_or_default();
            XtError::new(format!("The script has an error{place}: {}", e.message))
        })?;
        // Outside its handlers, an object's script may only declare
        // script locals, with literal first values (VAR-2), and constants
        // (CST-1), which the parser has already put in place.
        // A `global` there declares its names for the handlers below (VAR-4).
        let mut script_locals = HashMap::new();
        let mut script_globals = Vec::new();
        for stmt in &script.main {
            if matches!(stmt.kind, StmtKind::Nothing) {
                continue;
            }
            if let StmtKind::Global(names) = &stmt.kind {
                script_globals.push((stmt.line, names));
                continue;
            }
            let StmtKind::Local(names) = &stmt.kind else {
                // Where, so a statement left outside its handler (often by
                // a line the handler couldn't read) can be found.
                return Err(XtError::new(format!(
                    "The script has an error (script line {}): an object's script can only contain handlers, local and global declarations, and constants",
                    stmt.line + 1
                )));
            };
            script_locals.extend(first_values(names)?);
        }
        // Part definitions in an object's script (PRT-1): they replace the
        // ones this object's script made before.
        let defs = self.build_parts(&script.parts, Some(id)).map_err(|e| {
            let place = e
                .line
                .map(|l| format!(" (script line {})", l + 1))
                .unwrap_or_default();
            XtError::new(format!("The script has an error{place}: {}", e.message))
        })?;
        self.world.parts.retain(|_, d| d.source != Some(id));
        for def in defs {
            self.world.parts.insert(def.name.to_lowercase(), def);
        }
        let mut table = HashMap::new();
        // Backwards, so the first of two with the same name stays (HND-20).
        for def in script.handlers.iter().rev() {
            // The script's globals are declared first, so the handler's own
            // `local` of the same name still hides one; so does a parameter.
            let names: Vec<String> = script_globals
                .iter()
                .filter(|(line, _)| *line <= def.line)
                .flat_map(|(_, names)| names.iter())
                .filter(|n| !def.params.iter().any(|p| p.eq_ignore_ascii_case(n)))
                .cloned()
                .collect();
            let mut handler = if names.is_empty() {
                compile_handler(&def.name, &def.params, &def.body)
            } else {
                let mut body = vec![Stmt {
                    line: def.line,
                    kind: StmtKind::Global(names),
                }];
                body.extend(def.body.iter().cloned());
                compile_handler(&def.name, &def.params, &body)
            };
            handler.private = def.private;
            handler.keyed = def.keyed;
            table.insert(def.key(), Rc::new(handler));
        }
        let which = self.world.name_form(id, "name").unwrap_or_default();
        self.check_duplicates(&script, &format!("the script of {which}"));
        match self.world.get_mut(id) {
            Some(obj) => {
                obj.handlers = table;
                obj.script_locals = script_locals;
                obj.props.insert("script".to_string(), Value::from(text));
                self.script_count += 1;
                Ok(())
            }
            None => Err(object_gone()),
        }
    }

    // ----- for toolkit backends (5.18, R2) --------------------------------

    /// Send `message` to the object at `reference`, as a click or another
    /// event from a toolkit backend does (BKD-1): `send_event("button id 3
    /// of stack id 1", "mouseUp")`. The handler runs on the next `run`,
    /// like any script, so it can show dialogs and wait. A message nobody
    /// handles is ignored, as for system messages. Refused while a script
    /// is running: the backend sends the event once the script is done.
    pub fn send_event(&mut self, reference: &str, message: &str) -> Result<(), XtError> {
        self.send_event_with(reference, message, Vec::new())
    }

    /// Does a click on this object choose it from a stack shown as a menu,
    /// or from one torn off as a palette (MNU-28, MNU-29)? A button that
    /// opens a menu of its own, a field, or a scrollbar is used in place.
    fn is_menu_item(&self, target: ObjId) -> bool {
        let Some(stack) = self.world.stack_of(target) else {
            return false;
        };
        let prop = |id, name| self.world.get_prop(id, name).unwrap_or_default();
        let shown = crate::objects::is_menu_mode(self.world.mode_of(stack))
            || (self.world.mode_of(stack) == "palette" && !prop(stack, "xtmenuopener").is_empty());
        shown
            && match self.world.get(target).map(|o| o.kind) {
                Some(ObjKind::Button) => !prop(target, "style").eq_ignore_ascii_case("menu"),
                Some(ObjKind::Image | ObjKind::Graphic) => true,
                _ => false,
            }
    }

    /// An item of a stack shown as a menu was clicked (MNU-28): the menu
    /// closes (one torn off stays), the item gets `mouseUp`, and then the
    /// button whose menu it is hears of the choice (`xtMenuPicked`).
    fn choose_from_stack(&mut self, item: ObjId) -> Result<(), XtError> {
        let Some(stack) = self.world.stack_of(item) else {
            return Ok(());
        };
        let label = match self.world.get_prop(item, "label").unwrap_or_default() {
            label if label.is_empty() => self.world.get_prop(item, "name").unwrap_or_default(),
            label => label,
        };
        let opener = self
            .world
            .get_prop(stack, "xtmenuopener")
            .ok()
            .filter(|o| !o.is_empty())
            .and_then(|o| self.world.lookup_ref(&o).ok());
        // Frames run last-pushed first, and each in the front stack, so an
        // item's script works on what the person was working on.
        let depth = self.frames.len();
        if let Some(opener) = opener {
            let picked = vec![Value::from(label.as_str())];
            self.send_message_args(opener, "xtMenuPicked", picked, true)?;
        }
        self.send_message_args(item, "mouseUp", vec![Value::from("1")], true)?;
        if crate::objects::is_menu_mode(self.world.mode_of(stack)) {
            self.close_window(stack);
            self.menu_choice = Some((stack, label));
        }
        self.run_in_stack(self.world.top_stack(), depth);
        Ok(())
    }

    /// Would anything hear `message` sent to the object at `reference`
    /// (EVT-12)? True when a handler for it is on the message path (front
    /// scripts, the object and its owners, part definitions, libraries,
    /// back scripts, the standard library), or edit mode takes the event.
    /// A double-click's message counts as heard when the plain one is,
    /// as it arrives as that one (EVT-9). A backend asks before sending a
    /// frequent message, so one nobody handles costs nothing: no handler
    /// run and no redraw. Changes nothing; an unknown reference answers
    /// true, so the send itself reports it.
    pub fn heard(&self, reference: &str, message: &str) -> bool {
        let Ok(target) = self.world.lookup_ref(reference) else {
            // Deleted while the pointer was on it: nothing is left to tell.
            return !["mouseleave", "mousewithin", "dragleave"]
                .contains(&message.to_lowercase().as_str());
        };
        let held_back = self.edit_holds_back(target, message);
        // DRG-8: a drag does nothing in a stack being edited.
        if held_back && message.to_lowercase().starts_with("drag") {
            return false;
        }
        if held_back || self.find_handler(target, message, None).is_some() {
            return true;
        }
        // An item of a stack shown as a menu needs no handler (MNU-28).
        if ["mouseup", "mousedoubleup"].contains(&message.to_lowercase().as_str())
            && self.is_menu_item(target)
        {
            return true;
        }
        // A button's first click makes it visited (BTN-19).
        if ["mouseup", "mousedoubleup"].contains(&message.to_lowercase().as_str())
            && self.world.get(target).map(|o| o.kind) == Some(ObjKind::Button)
            && self
                .world
                .get_prop(target, "visited")
                .is_ok_and(|v| v == "false")
        {
            return true;
        }
        match message.to_lowercase().as_str() {
            // PUB-7: a palette that follows the text selection is told
            // after this runs, even where nothing handles it.
            "selectionchanged" => self.topics.wanted("textSelection"),
            "mousedoubledown" => self.find_handler(target, "mouseDown", None).is_some(),
            "mousedoubleup" => self.find_handler(target, "mouseUp", None).is_some(),
            _ => false,
        }
    }

    /// Send an event with parameters, such as `keyDown` with its key
    /// (EVT-1). Afterwards, once `run` has finished, `event_passed` tells
    /// whether the backend should do the default action.
    pub fn send_event_with(
        &mut self,
        reference: &str,
        message: &str,
        args: Vec<String>,
    ) -> Result<(), XtError> {
        if !self.can_take_events() {
            return Err(XtError::new("A script is still running"));
        }
        let target = self.world.lookup_ref(reference)?;
        // DBG-4: as if a handler had taken it, so the backend does nothing.
        if self.debug_holds_back(target) {
            self.passed_out = None;
            self.last_event = Some((message.to_lowercase(), true));
            return Ok(());
        }
        // A double-click's second press and release (EVT-9) that nothing on
        // the message path handles arrive as a plain mouseDown and mouseUp,
        // so a HyperCard stack, which has no double messages, loses no click.
        let message = match message.to_lowercase().as_str() {
            "mousedoubledown" if self.find_handler(target, message, None).is_none() => "mouseDown",
            "mousedoubleup" if self.find_handler(target, message, None).is_none() => "mouseUp",
            _ => message,
        };
        // PNT-21: while the select tool has chosen something.
        if matches!(
            message.to_lowercase().as_str(),
            "backspacekey" | "deletekey"
        ) && self.clear_selection(target)?
        {
            return Ok(());
        }
        let held_back = self.edit_holds_back(target, message);
        let found = !held_back && self.find_handler(target, message, None).is_some();
        // BTN-19: a button clicked, not one being edited, is visited.
        if !held_back
            && message.eq_ignore_ascii_case("mouseup")
            && self.world.get(target).map(|o| o.kind) == Some(ObjKind::Button)
        {
            self.world.set_visited(target, true);
        }
        // `the mouseClick` counts clicks after the event's own (EVT-4).
        self.mouse_clicked = false;
        self.passed_out = None;
        self.last_event = Some((message.to_lowercase(), found));
        if held_back {
            match message.to_lowercase().as_str() {
                "arrowkey" => {
                    let arrow = args.first().map(|a| a.to_lowercase()).unwrap_or_default();
                    return self.nudge(target, &arrow);
                }
                // EDM-10
                "backspacekey" | "deletekey" => return self.delete_selected(target),
                "undokey" => return self.undo().map(|_| ()),
                _ => {}
            }
            return Ok(());
        }
        let args = args.into_iter().map(Value::from).collect();
        // `this card` in an event's handler is the one in front (WIN-14);
        // a palette in front, such as the message box, isn't (WIN-19). But a
        // click in a palette runs in the palette, so its own scripts' `this
        // card` is its card, as a palette made in OpenXTalk expects (WIN-37).
        let depth = self.frames.len();
        if message.eq_ignore_ascii_case("mouseUp") && self.is_menu_item(target) {
            return self.choose_from_stack(target);
        }
        let palette = self
            .world
            .stack_of(target)
            .filter(|&s| self.world.mode_of(s) == "palette");
        self.send_message_args(target, message, args, true)?;
        self.run_in_stack(palette.or(self.world.top_stack()), depth);
        Ok(())
    }

    /// Was the last event left to the backend (EVT-1)? True when no
    /// handler took it, or the handlers passed it off the end of the path:
    /// then the backend does the default (types the key, adds the line).
    /// A drag arrives over an object (DRG-2): its data by type (`text`,
    /// `files` one per line, `html`), its destination, and, from inside
    /// the stack, its source. The drop is not accepted until a `dragEnter`
    /// handler sets `the acceptDrop` (or, for a field, a text drop). Files
    /// in the drag count as chosen by the person (URL-3).
    pub fn set_drag(&mut self, data: Array, destination: Option<&str>, source: Option<&str>) {
        let field = destination
            .and_then(|r| self.world.lookup_ref(r).ok())
            .is_some_and(|id| self.world.get(id).is_some_and(|o| o.kind == ObjKind::Field));
        if let Some(files) = data.get("files") {
            for line in files.text().lines() {
                self.grant(Some(line));
            }
        }
        let new_drag = self.drag.destination.is_none() && self.drag.source.is_none();
        let dest = destination.and_then(|r| self.world.lookup_ref(r).ok());
        let same_place = !new_drag && dest == self.drag.destination;
        if !same_place {
            self.drag.cursor_here = None;
        }
        self.drag.destination = dest;
        self.drag.source = source.and_then(|r| self.world.lookup_ref(r).ok());
        self.drag.data = data;
        if new_drag {
            self.drag.action = "copy".to_string();
        }
        // Over the same object (the data arriving at the drop), what the
        // handlers decided stands. Elsewhere, a field takes dropped text
        // unless a handler says otherwise.
        if !same_place {
            self.drag.accept = field && self.drag.data.get("text").is_some();
        }
    }

    /// The mouse went down on a control a drag may start from (DRG-3): what
    /// an earlier drag left is forgotten, so that data set from here on, in
    /// `mouseDown` or `dragStart`, starts one.
    pub fn press_before_drag(&mut self, source: &str) {
        self.drag = Drag {
            source: self.world.lookup_ref(source).ok(),
            action: "copy".to_string(),
            ..Drag::default()
        };
    }

    /// Has a handler given the drag something to carry (DRG-3)?
    pub fn drag_offered(&self) -> bool {
        self.drag.source.is_some() && !self.drag.data.is_empty()
    }

    /// The drag's text (or its first file), to show beside the pointer, and
    /// `the dragImage`.
    pub fn drag_looks(&self) -> (String, String) {
        let text = ["text", "files"].iter().find_map(|k| self.drag.data.get(k));
        let text = text.map(|v| v.text().to_string()).unwrap_or_default();
        let image = self.hints.get("dragimage").cloned();
        (text, image.unwrap_or_default())
    }

    /// `the dragDelta` (DRG-4): how far the mouse moves before a drag.
    pub fn drag_delta(&self) -> u32 {
        let set = self.hints.get("dragdelta").and_then(|n| n.parse().ok());
        set.unwrap_or(4)
    }

    /// `the doubleClickInterval` and `the doubleClickDelta` (EVT-30): the
    /// milliseconds and the pixels between two clicks that make one
    /// double-click.
    pub fn double_click(&self) -> (u32, u32) {
        let set = |name: &str| self.hints.get(name).and_then(|n| n.parse().ok());
        (
            set("doubleclickinterval").unwrap_or(500),
            set("doubleclickdelta").unwrap_or(4),
        )
    }

    /// A drag from inside a stack is over another object now, or over none
    /// (DRG-3), and `at` a place in its text.
    pub fn drag_over(&mut self, destination: Option<&str>, at: Option<usize>) {
        let dest = destination.and_then(|r| self.world.lookup_ref(r).ok());
        self.drag.drop_at = at;
        if dest == self.drag.destination {
            return;
        }
        self.drag.destination = dest;
        self.drag.cursor_here = None;
        // An unlocked field takes text unless a handler says otherwise.
        let takes = dest.is_some_and(|id| {
            self.world.get(id).is_some_and(|o| o.kind == ObjKind::Field)
                && self
                    .world
                    .get_prop(id, "locktext")
                    .is_ok_and(|v| v != "true")
        });
        self.drag.accept = takes && self.drag.data.get("text").is_some();
        self.drag.action = self.drag.first_action().to_string();
    }

    /// Nothing took the drop (DRG-3): `the dragAction` is none in `dragEnd`.
    pub fn refuse_drag(&mut self) {
        self.drag.accept = false;
        self.drag.action = "none".to_string();
        self.drag.drop_at = None;
    }

    /// Whether the drop is accepted, and the drag action (DRG-2).
    pub fn drag_state(&self) -> (bool, String) {
        let action = if self.drag.action.is_empty() {
            "copy".to_string()
        } else {
            self.drag.action.clone()
        };
        (self.drag.accept, action)
    }

    /// The cursor to show instead of the drag action's (DRG-11), as the
    /// view's `cursor`: one a script set for this drag, or one it keeps with
    /// the `lockCursor`.
    pub fn drag_cursor(&self) -> Option<Value> {
        let locked = self.hints.get("lockcursor");
        let locked = locked.is_some_and(|v| v.eq_ignore_ascii_case("true"));
        let kept = self.hints.get("cursor").filter(|_| locked);
        let drag = &self.drag;
        let cursor = drag
            .cursor_here
            .as_ref()
            .or(drag.cursor.as_ref())
            .or(kept)?;
        let stack = self.world.stack_of(drag.source.or(drag.destination)?)?;
        self.cursor_view(self.world.shown_card(stack)?, cursor)
    }

    /// The drag is over: forget it (DRG-2).
    pub fn end_drag(&mut self) {
        self.drag = Drag::default();
    }

    /// The short names of the mainstacks in memory whose `xtChanged` is
    /// true (IDE-4), for a host that must decide at once, without running
    /// a script, whether to warn before the page or program ends.
    pub fn changed_stacks(&self) -> Vec<String> {
        self.world
            .stacks
            .iter()
            .filter(|&&id| self.world.mainstack(id) == id && self.stack_changed(id))
            .filter_map(|&id| self.world.name_form(id, "short name"))
            .collect()
    }

    pub fn event_passed(&self) -> bool {
        match &self.last_event {
            Some((name, found)) => !found || self.passed_out.as_deref() == Some(name.as_str()),
            None => true,
        }
    }

    /// Where the pointer is, card-relative, and whether its button is down
    /// (EVT-2). A backend reports this as the pointer moves.
    pub fn set_pointer(&mut self, x: i64, y: i64, down: bool) {
        self.mouse_loc = (x, y);
        self.mouse_down = down;
        // EVT-21: letting go ends a grab.
        if !down {
            self.grabbed = None;
        }
    }

    /// Which mouse button is held (EVT-16), for `mouse(3)`; 0 for none.
    pub fn set_held_button(&mut self, button: u8) {
        self.held_button = button;
    }

    /// Where the last click was, card-relative (EVT-2). It also counts
    /// for `the mouseClick` and forgets the last click in a field's text
    /// until `set_click_char` says where it landed (EVT-4, EVT-5).
    pub fn set_click(&mut self, x: i64, y: i64) {
        self.click_loc = (x, y);
        self.mouse_clicked = true;
        // EVT-14: the stack under the pointer, else the one shown in front.
        self.click_stack = self
            .mouse_over
            .and_then(|id| self.world.stack_of(id))
            .or_else(|| {
                self.current_card_or_err()
                    .ok()
                    .and_then(|c| self.world.stack_of(c))
            });
        self.click_char = None;
    }

    /// The modifier keys held down and the codes of the keys held down
    /// (KEY-4). A backend maps the platform's keys: `command` is the
    /// Command key on macOS and Control elsewhere, as in LiveCode.
    pub fn set_keys(&mut self, modifiers: Modifiers, keys_down: Vec<u32>) {
        self.modifiers = modifiers;
        self.keys_down = keys_down;
    }

    /// Where the pointer is on the screen, and the part or card under it,
    /// if any (EVT-4).
    pub fn set_screen_pointer(&mut self, x: i64, y: i64, over: Option<&str>) {
        self.screen_mouse_loc = (x, y);
        self.mouse_over = over
            .filter(|r| !r.is_empty())
            .and_then(|r| self.world.lookup_ref(r).ok());
    }

    /// The last click landed in a field's text, before character `index`
    /// (counted from 0) (EVT-5).
    pub fn set_click_char(&mut self, reference: &str, index: usize) -> Result<(), XtError> {
        let field = self.world.lookup_ref(reference)?;
        self.require_field(field)?;
        self.click_char = Some((field, index));
        Ok(())
    }

    /// `the clickLine` and the rest (EVT-5), as LiveCode reports them, as
    /// remembered: the line clicked, the word clicked (its text, or `char a
    /// to b of field n`), the character clicked, or the field. Empty when
    /// the last click wasn't in a field's text, or for the word when it
    /// fell between words.
    fn describe_click(&self, what: &str) -> String {
        self.describe_char_at(self.click_char, what)
    }

    /// The control that took the keyboard focus on the page, or none for an
    /// empty reference (EVT-20).
    pub fn set_focused(&mut self, reference: &str) {
        self.focused = Some(reference)
            .filter(|r| !r.is_empty())
            .and_then(|r| self.world.lookup_ref(r).ok());
    }

    /// The field and character under the pointer (EVT-19), or none when
    /// it isn't over a field's text.
    pub fn set_mouse_char(&mut self, reference: Option<&str>, index: Option<usize>) {
        self.mouse_char = match (reference, index) {
            (Some(r), Some(i)) => self
                .world
                .lookup_ref(r)
                .ok()
                .filter(|f| self.world.get(*f).is_some_and(|o| o.kind == ObjKind::Field))
                .map(|f| (f, i)),
            _ => None,
        };
    }

    /// EVT-5, EVT-19: a place in a field's text described as the click
    /// functions and the mouse functions report it.
    fn describe_char_at(&self, at: Option<(ObjId, usize)>, what: &str) -> String {
        let Some((field, index)) = at else {
            return String::new();
        };
        let text = self.world.get_prop(field, "text").unwrap_or_default();
        let chars: Vec<char> = text.chars().collect();
        let index = index.min(chars.len());
        let name = self.field_name(field);
        // The word holding the click, in characters.
        let word = || -> Option<(usize, usize)> {
            let is_word = |c: char| !c.is_whitespace();
            let mut start = index;
            if start == chars.len() || !is_word(chars[start]) {
                if start > 0 && is_word(chars[start - 1]) {
                    start -= 1;
                } else {
                    return None;
                }
            }
            let mut a = start;
            while a > 0 && is_word(chars[a - 1]) {
                a -= 1;
            }
            let mut b = start + 1;
            while b < chars.len() && is_word(chars[b]) {
                b += 1;
            }
            Some((a, b))
        };
        match what {
            "line" => {
                let line = chars[..index].iter().filter(|c| **c == '\n').count() + 1;
                format!("line {line} of {name}")
            }
            "text" => word()
                .map(|(a, b)| chars[a..b].iter().collect())
                .unwrap_or_default(),
            "chunk" => word()
                .map(|(a, b)| format!("char {} to {b} of {name}", a + 1))
                .unwrap_or_default(),
            "charchunk" => {
                let c = index.min(chars.len().saturating_sub(1)) + 1;
                format!("char {c} to {c} of {name}")
            }
            // The character itself (EVT-19): `the mouseChar`, `the clickChar`.
            "char" => chars.get(index).map(|c| c.to_string()).unwrap_or_default(),
            _ => name,
        }
    }

    /// The person selected text in a field (SEL-2): characters `start` to
    /// `end`, counted from 0, `end` not included (an insertion point when
    /// they are equal).
    pub fn set_field_scroll(&mut self, reference: &str, x: f64, y: f64) -> Result<(), XtError> {
        let id = self.world.lookup_ref(reference)?;
        // SCL-3: a group scrolls too.
        if !matches!(
            self.world.get(id).map(|o| o.kind),
            Some(ObjKind::Group | ObjKind::Background)
        ) {
            self.require_field(id)?;
        }
        self.world.person_scrolled(id, x, y);
        Ok(())
    }

    /// Whether a page that has shown the script's selection number `seq`
    /// has shown the newest (SEL-11). One that hasn't reports an old
    /// selection, such as while a script waits after `select`.
    pub fn selection_is_shown(&self, seq: &str) -> bool {
        seq.parse() == Ok(self.selection_seq)
    }

    pub fn set_selection(
        &mut self,
        reference: &str,
        start: usize,
        end: usize,
    ) -> Result<(), XtError> {
        let field = self.world.lookup_ref(reference)?;
        if self.debug_holds_back(field) {
            return Ok(());
        }
        self.require_field(field)?;
        let len = self.world.get_prop(field, "text")?.chars().count();
        self.selection = Some((field, start.min(len), end.min(len).max(start.min(len))));
        Ok(())
    }

    /// `field 1` for a card's own field, else its abbreviated id (`field
    /// id 7`), so the text works as a reference (SEL-3).
    fn field_name(&self, field: ObjId) -> String {
        let own = self
            .world
            .get(field)
            .and_then(|f| f.parent)
            .is_some_and(|p| Some(p) == self.world.current_card);
        if own {
            format!("field {}", self.world.number_of(field))
        } else {
            self.world
                .name_form(field, "abbreviated id")
                .unwrap_or_default()
        }
    }

    /// `the selectedText` and the rest, or `the foundText` and the rest
    /// (SEL-3, FND-2), for a range in a field.
    /// A list field's chosen lines (LFD-3): their text, a line on each, or
    /// `line 2 of field 1` (`line 2 to 4`, first to last); `None` when it
    /// isn't a list field or nothing is chosen.
    fn list_selection(&self, field: ObjId, what: &str) -> Option<String> {
        if self.world.get_prop(field, "listbehavior").ok()? != "true" {
            return None;
        }
        let lines =
            crate::objects::hilited_lines(&self.world.get_prop(field, "hilitedline").ok()?).ok()?;
        // Lines apart from each other: the first run of them, as OXT-Beyond
        // gives it (observed 2026-12-25); the hilitedLines has them all.
        let first = *lines.first()?;
        let run = lines.iter().zip(first..).take_while(|(l, n)| *l == n);
        let last = first + run.count() - 1;
        let text = self.world.get_prop(field, "text").unwrap_or_default();
        let all: Vec<&str> = text.split('\n').collect();
        let name = self.field_name(field);
        Some(match what {
            "text" => lines
                .iter()
                .filter_map(|n| all.get(n - 1).copied())
                .collect::<Vec<_>>()
                .join("\n"),
            "line" | "chunk" if first == last => format!("line {first} of {name}"),
            "line" | "chunk" => format!("line {first} to {last} of {name}"),
            _ => name,
        })
    }

    /// A click on line `line` of a list field (LFD-4), 0 below its last
    /// line: choose lines as LiveCode does, then send `selectionChanged`.
    /// `extend` is Shift (a run of lines, with multipleHilites); `toggle`
    /// is Command or Control (one line more or less, with
    /// nonContiguousHilites). With toggleHilites a plain click adds or
    /// takes away its line. Returns whether the field is a list field
    /// that took the click, so the page sends mouseUp (or mouseRelease
    /// below the lines) on the release.
    pub fn list_click(
        &mut self,
        reference: &str,
        line: usize,
        extend: bool,
        toggle: bool,
    ) -> Result<bool, XtError> {
        let field = self.world.lookup_ref(reference)?;
        if self.debug_holds_back(field) {
            return Ok(true);
        }
        let chose = self.choose_list_lines(field, line, extend, toggle)?;
        if chose {
            self.send_event(reference, "selectionChanged")?;
        }
        Ok(chose || self.is_list_field(field))
    }

    /// Whether a field takes clicks as a list (LFD-4).
    fn is_list_field(&self, field: ObjId) -> bool {
        let on = |p: &str| self.world.get_prop(field, p).is_ok_and(|v| v == "true");
        on("listbehavior") && on("autohilite") && on("locktext")
    }

    /// LFD-4: the lines a click on `line` of a list field chooses, as
    /// LiveCode chooses them. Returns whether lines were chosen, so the
    /// caller sends `selectionChanged`: false for a field that isn't a
    /// list, or a click below its lines.
    fn choose_list_lines(
        &mut self,
        field: ObjId,
        line: usize,
        extend: bool,
        toggle: bool,
    ) -> Result<bool, XtError> {
        let on = |p: &str| self.world.get_prop(field, p).is_ok_and(|v| v == "true");
        // Only a locked field is a list, as LiveCode's dictionary says;
        // an unlocked one is edited as text.
        if !on("listbehavior") || !on("autohilite") || !on("locktext") {
            return Ok(false);
        }
        let count = self
            .world
            .get_prop(field, "text")
            .unwrap_or_default()
            .split('\n')
            .count();
        if line == 0 || line > count {
            return Ok(false);
        }
        let mut lines = crate::objects::hilited_lines(&self.world.get_prop(field, "hilitedline")?)?;
        if toggle && on("noncontiguoushilites") || on("togglehilites") && !extend {
            if let Some(at) = lines.iter().position(|n| *n == line) {
                lines.remove(at);
            } else {
                lines.push(line);
            }
        } else if extend && on("multiplehilites") && !lines.is_empty() {
            let anchor = lines[0];
            lines = (anchor.min(line)..=anchor.max(line)).collect();
        } else {
            lines = vec![line];
        }
        let text: Vec<String> = lines.iter().map(|n| n.to_string()).collect();
        self.world.set_prop(field, "hilitedline", &text.join(","))?;
        self.list_focus = Some(field);
        self.selection = None;
        Ok(true)
    }

    /// A person entering or leaving a cell of an unlocked table field (TBL-9,
    /// TBL-10). With no text, the cell was entered: openCell. With text, it
    /// was left: the text goes into the cell, and closeCell is sent if it
    /// changed. Both get the cell's numbers in the order `cell a,b` names
    /// it in this field (TBL-8): column and row, or row and column when
    /// its mediaTalkAddressing is true. Answers whether a message was sent,
    /// so the page runs it; false for a field that isn't an unlocked table.
    pub fn cell_event(
        &mut self,
        reference: &str,
        row: usize,
        column: usize,
        text: Option<&str>,
    ) -> Result<bool, XtError> {
        let field = self.world.lookup_ref(reference)?;
        if self.debug_holds_back(field) {
            return Ok(false);
        }
        let prop = |p: &str| self.world.get_prop(field, p).unwrap_or_default();
        if !prop("style").eq_ignore_ascii_case("table")
            || prop("locktext") == "true"
            || row == 0
            || column == 0
        {
            return Ok(false);
        }
        let args = if prop("mediatalkaddressing") == "true" {
            vec![row.to_string(), column.to_string()]
        } else {
            vec![column.to_string(), row.to_string()]
        };
        let Some(text) = text else {
            self.send_event_with(reference, "openCell", args)?;
            return Ok(true);
        };
        // One cell is in one row and one column: a tab in it becomes a
        // space, and a return a soft return, numToChar(11) (TBL-11).
        let text: String = text
            .replace("\r\n", "\n")
            .chars()
            .map(|c| match c {
                '\t' => ' ',
                '\n' | '\r' => '\u{0B}',
                c => c,
            })
            .collect();
        let old = prop("text");
        let path = [
            (ChunkKind::Line, chunk::Selector::Index(row as i64)),
            (ChunkKind::Cell, chunk::Selector::Index(column as i64)),
        ];
        // A table field's own rows and cells are returns and tabs, whatever
        // a script set the delimiters to (DLM-1).
        let field_delims = chunk::Delims::default();
        let (now, _) = chunk::read(&old, ChunkKind::Line, &field_delims, &path[0].1, 0);
        let (now, _) = chunk::read(&now, ChunkKind::Cell, &field_delims, &path[1].1, 0);
        if now == text {
            return Ok(false);
        }
        let new = chunk::put(&old, &path, Placement::Into, &text, &field_delims, 0)?;
        self.world.set_prop(field, "text", &new)?;
        self.send_event_with(reference, "closeCell", args)?;
        Ok(true)
    }

    fn describe_range(&self, range: Option<(ObjId, usize, usize)>, what: &str) -> String {
        let Some((field, a, b)) = range else {
            return String::new();
        };
        let text = self.world.get_prop(field, "text").unwrap_or_default();
        let name = self.field_name(field);
        match what {
            "text" => text.chars().skip(a).take(b - a).collect(),
            "chunk" => format!("char {} to {b} of {name}", a + 1),
            "line" => {
                // SEL-16: from the first selected character's line to the
                // last one's, as in OpenXTalk (OXT-Beyond, 2026-12-25).
                let line = |at| text.chars().take(at).filter(|c| *c == '\n').count() + 1;
                match (line(a), line(a.max(b.saturating_sub(1)))) {
                    (first, last) if first == last => format!("line {first} of {name}"),
                    (first, last) => format!("line {first} to {last} of {name}"),
                }
            }
            _ => name,
        }
    }

    /// Search the fields of every card, from the current one, wrapping
    /// around once (FND-1). A repeated `find` starts just after the last
    /// match and ends with the text before it. Returns the card, the field,
    /// and the character range found.
    /// FLP-5: is this field left out of `find`?
    fn dont_search(&self, field: ObjId) -> bool {
        self.world
            .get_prop(field, "dontsearch")
            .is_ok_and(|v| v == "true")
    }

    fn find_text(
        &self,
        needle: &str,
        mode: FindMode,
        only: Option<ObjId>,
    ) -> Option<(ObjId, ObjId, usize, usize)> {
        let needle: Vec<char> = needle.to_lowercase().chars().collect();
        if needle.is_empty() {
            return None;
        }
        let card = self.world.current_card?;
        let stack = self.world.stack_of(card)?;
        let cards = self.world.children_of_kind(stack, ObjKind::Card);
        let start = cards.iter().position(|&c| c == card)?;
        // Every field to search, in order, from the current card on. A
        // background's field is there for each card, as each can have its own
        // text (OBJ-32).
        let fields: Vec<(ObjId, ObjId)> = cards[start..]
            .iter()
            .chain(&cards[..start])
            .flat_map(|&c| self.fields_of(c).into_iter().map(move |f| (c, f)))
            .filter(|(_, f)| only.is_none_or(|o| o == *f))
            // FLP-5: a field whose dontSearch is true is left out, unless
            // the search names it.
            .filter(|(_, f)| only.is_some() || !self.dont_search(*f))
            .collect();
        // Where to begin: after the last match, if it is among them.
        let (first, offset) = match self.found {
            Some((f, _, end)) => match fields.iter().position(|x| x.1 == f) {
                Some(i) => (i, end),
                None => (0, 0),
            },
            None => (0, 0),
        };
        let text_of = |(card, f): (ObjId, ObjId)| -> Vec<char> {
            self.world.text_on(f, card).to_lowercase().chars().collect()
        };
        let search = |f: (ObjId, ObjId), from: usize, to: usize| {
            let text = text_of(f);
            (from..to.min(text.len()))
                .find(|&at| {
                    text[at..].starts_with(&needle) && matches_at(&text, at, needle.len(), mode)
                })
                .map(|at| (f.0, f.1, at, at + needle.len()))
        };
        let n = fields.len();
        if n == 0 {
            return None;
        }
        // The first field from the offset, every other field in turn, and
        // last the start of the first field.
        search(fields[first], offset, usize::MAX)
            .or_else(|| (1..n).find_map(|k| search(fields[(first + k) % n], 0, usize::MAX)))
            .or_else(|| search(fields[first], 0, offset))
    }

    /// Does a card have all of these in its fields, or in one (MRK-4)?
    fn card_has(
        &self,
        card: ObjId,
        needles: &[Vec<char>],
        mode: FindMode,
        only: Option<ObjId>,
    ) -> bool {
        let texts: Vec<Vec<char>> = self
            .fields_of(card)
            .into_iter()
            .filter(|f| only.is_none_or(|o| o == *f))
            .filter(|f| only.is_some() || !self.dont_search(*f))
            .map(|f| self.world.text_on(f, card).to_lowercase().chars().collect())
            .collect();
        let found = |needle: &Vec<char>| {
            texts.iter().any(|text| {
                (0..text.len()).any(|at| {
                    text[at..].starts_with(needle) && matches_at(text, at, needle.len(), mode)
                })
            })
        };
        needles.iter().any(|n| !n.is_empty()) && needles.iter().all(found)
    }

    /// `mark cards where` is over (MRK-3), or was stopped by an error.
    fn end_marking(&mut self, marking: Option<(Vec<ObjId>, ObjId)>) {
        if let Some((_, back)) = marking.filter(|m| self.world.get(m.1).is_some()) {
            self.world.visit(back);
        }
    }

    /// The fields on a card in order: the background's, then the card's
    /// own, going into groups as they come.
    fn fields_of(&self, card: ObjId) -> Vec<ObjId> {
        fn walk(world: &World, holder: ObjId, out: &mut Vec<ObjId>) {
            for &child in world
                .get(holder)
                .map(|o| o.children.as_slice())
                .unwrap_or(&[])
            {
                match world.get(child).map(|o| o.kind) {
                    Some(ObjKind::Field) => out.push(child),
                    Some(ObjKind::Group | ObjKind::Background) => walk(world, child, out),
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.world, card, &mut out);
        out
    }

    /// The system switched between light and dark (THM-6): send
    /// `systemAppearanceChanged` to the current card, where its card,
    /// background, stack, or the standard library may handle it; nobody
    /// has to. The handlers run on the next `run`. A host calls this only
    /// when the appearance really changed, and redraws either way.
    pub fn system_appearance_changed(&mut self) -> Result<(), XtError> {
        if !self.can_take_events() {
            return Err(XtError::new("A script is still running"));
        }
        let card = self.current_card_or_err()?;
        if self.debug_holds_back(card) {
            return Ok(());
        }
        self.send_message(card, "systemAppearanceChanged", true)
    }

    /// Bring a stack's window to the front, as a click on it does (WIN-5):
    /// it becomes `the topStack` and the current stack. The stack that was
    /// in front gets `suspendStack`, then this one `resumeStack`; their
    /// handlers run on the next `run`. A stack that isn't open has no
    /// window to bring forward, so nothing happens: a system window's
    /// focus can arrive after its stack closed (STA-15), and must not open
    /// the stack again.
    pub fn focus_stack(&mut self, reference: &str) -> Result<(), XtError> {
        if !self.can_take_events() {
            return Err(XtError::new("A script is still running"));
        }
        let stack = self.stack_ref(reference)?;
        if self.debug_holds_back(stack) {
            return Ok(());
        }
        if !self.world.open.contains(&stack) {
            return Ok(());
        }
        let old = self.world.open.first().copied();
        if old == Some(stack) {
            return Ok(());
        }
        let card = self
            .world
            .shown_card(stack)
            .ok_or_else(|| XtError::new("That stack has no cards"))?;
        self.world.show(card);
        // Frames run last-pushed first: suspend the old stack, then resume.
        self.send_message(stack, "resumeStack", true)?;
        if let Some(old) = old.filter(|old| !self.debug_holds_back(*old)) {
            self.send_message(old, "suspendStack", true)?;
        }
        Ok(())
    }

    /// Choose an item from a menu button, as a click on a menu item does
    /// (MNU-3). `choice` is the item's line number, its path for a
    /// submenu item (`Recent|a.txt`), or its label. Sets `the menuHistory`
    /// to the item's line, and the `label` of an `option` or `comboBox`
    /// menu to the item, then sends `menuPick` with the item's path to the
    /// button; the handler runs on the next `run`.
    pub fn choose_menu_item(&mut self, reference: &str, choice: &str) -> Result<(), XtError> {
        self.choose_from_menu(reference, choice, |items| menus::find_item(items, choice))
    }

    /// The same by the item's line alone, as a system's own menu reports it
    /// (MNU-51): in a menu of sizes, line 9 isn't the item called 9.
    pub fn choose_menu_line(&mut self, reference: &str, line: usize) -> Result<(), XtError> {
        self.choose_from_menu(reference, &line.to_string(), |items| {
            items
                .iter()
                .find(|i| i.line == line && i.enabled && !i.separator)
        })
    }

    fn choose_from_menu(
        &mut self,
        reference: &str,
        choice: &str,
        find: impl Fn(&[menus::MenuItem]) -> Option<&menus::MenuItem>,
    ) -> Result<(), XtError> {
        if !self.can_take_events() {
            return Err(XtError::new("A script is still running"));
        }
        let button = self.world.lookup_ref(reference)?;
        if self.debug_holds_back(button) {
            return Ok(());
        }
        if self.world.get(button).map(|o| o.kind) != Some(ObjKind::Button) {
            return Err(XtError::new(format!("{reference} is not a menu button")));
        }
        let items = menus::parse_menu(&self.world.get_prop(button, "text")?);
        let item = find(&items)
            .ok_or_else(|| XtError::new(format!("The menu has no item \"{choice}\" to choose")))?
            .clone();
        // It acts on the stack the person works in, as an event does
        // (WIN-40): opening a palette leaves that the default stack, and
        // Paste then put things in it. A palette's own menu acts on it.
        let own = self.world.stack_of(button);
        let own = own.filter(|&s| self.world.mode_of(s) == "palette");
        let stack = own.or(self.world.top_stack());
        let (Some(stack), Some(before)) = (stack, self.world.current_stack) else {
            return self.choose_item(button, &item);
        };
        if stack == before {
            return self.choose_item(button, &item);
        }
        let (depth, shows) = (self.frames.len(), self.world.shows);
        // Before the item is chosen: `doMenu` goes to the current card.
        self.world.set_default(stack);
        let chosen = self.choose_item(button, &item);
        if chosen.is_ok() && self.frames.len() > depth {
            self.frame_mut().default_before = Some((before, shows));
        } else {
            self.world.set_default(before);
        }
        chosen
    }

    /// Choose an item (MNU-8): record it in `the menuHistory` (and the
    /// label of an option menu), then send, in order of preference: the
    /// item's own menu message (HyperCard); else `menuPick` to the button,
    /// if any handler on its path takes it (LiveCode); else `doMenu item,
    /// menu` to the current card (HyperCard).
    fn is_menu_button(&self, id: ObjId) -> bool {
        self.world
            .get(id)
            .is_some_and(|o| o.kind == ObjKind::Button)
            && self
                .world
                .get_prop(id, "style")
                .is_ok_and(|s| s.eq_ignore_ascii_case("menu"))
    }

    /// IDE-7: tell the library, whose `xtScriptTextChanged` gives the
    /// fields that hold scripts their font and size again.
    fn script_text_changed(&mut self) -> Result<(), XtError> {
        match self.world.current_card {
            Some(card) => self.send_message(card, "xtScriptTextChanged", true),
            None => Ok(()),
        }
    }

    /// `set the menuHistory of <menu button> to n` (MNU-12).
    fn set_menu_history(&mut self, button: ObjId, value: &str) -> Result<(), XtError> {
        let items = menus::parse_menu(&self.world.get_prop(button, "text")?);
        let line: usize = value.trim().parse().map_err(|_| {
            XtError::new(format!("The menuHistory is a line number, not \"{value}\""))
        })?;
        let Some(item) = items
            .iter()
            .find(|i| i.line == line && !i.separator)
            .cloned()
        else {
            return Err(XtError::new(format!("The menu has no item {line}")));
        };
        self.world
            .set_prop(button, "menuhistory", &line.to_string())?;
        let mode = self.world.get_prop(button, "menumode")?.to_lowercase();
        if mode == "option" || mode == "combobox" {
            self.world.set_prop(button, "label", &item.label)?;
        }
        // `lock messages` stops the menuPick, as in LiveCode and OpenXTalk:
        // scripts lock messages to show a choice without acting on it.
        if !self.lock_messages && self.find_handler(button, "menuPick", None).is_some() {
            self.send_message_args(button, "menuPick", vec![Value::from(item.path)], true)?;
        }
        Ok(())
    }

    /// SEL-23: `select line 2 of button "Menu"`, as in HyperCard 2: the
    /// popup shows that line, and nothing is sent, since nobody picked it.
    /// 0 and empty choose no line.
    fn select_button_line(&mut self, button: ObjId, line: &str) -> Result<(), XtError> {
        let line = if line.is_empty() { 0 } else { to_index(line)? };
        let items = menus::parse_menu(&self.world.get_prop(button, "text")?);
        let label = if line == 0 {
            String::new()
        } else {
            let item = items
                .iter()
                .find(|i| i.line as i64 == line && !i.separator)
                .ok_or_else(|| XtError::new(format!("The menu has no item {line}")))?;
            item.label.clone()
        };
        self.world
            .set_prop(button, "menuhistory", &line.to_string())?;
        let mode = self.world.get_prop(button, "menumode")?.to_lowercase();
        if mode == "option" || mode == "combobox" {
            self.world.set_prop(button, "label", &label)?;
        }
        Ok(())
    }

    fn choose_item(&mut self, button: ObjId, item: &menus::MenuItem) -> Result<(), XtError> {
        self.world
            .set_prop(button, "menuhistory", &item.line.to_string())?;
        let mode = self.world.get_prop(button, "menumode")?.to_lowercase();
        if mode == "option" || mode == "combobox" {
            self.world.set_prop(button, "label", &item.label)?;
        }
        let messages = self.world.get_prop(button, "menumessages")?;
        let message = messages
            .split('\n')
            .nth(item.line - 1)
            .map(str::trim)
            .unwrap_or("")
            .to_string();
        if !message.is_empty() {
            // A menu message is a message name, maybe with words after it
            // as its parameters, sent to the current card.
            let mut words = message.split_whitespace();
            let name = words.next().unwrap_or_default().to_string();
            let args = words.map(Value::from).collect();
            let card = self.current_card_or_err()?;
            return self.send_message_args(card, &name, args, true);
        }
        if self.find_handler(button, "menuPick", None).is_some() {
            return self.send_message_args(
                button,
                "menuPick",
                vec![Value::from(item.path.clone())],
                true,
            );
        }
        let menu = self.world.get_prop(button, "name")?;
        self.send_do_menu(&item.label, &menu)
    }

    /// Send `doMenu item, menu` to the current card (MNU-9). Nobody handling
    /// it is fine: the standard library will act on the standard items.
    fn send_do_menu(&mut self, item: &str, menu: &str) -> Result<(), XtError> {
        let card = self.current_card_or_err()?;
        self.send_message_args(
            card,
            "doMenu",
            vec![Value::from(item), Value::from(menu)],
            true,
        )
    }

    fn current_card_or_err(&self) -> Result<ObjId, XtError> {
        self.world
            .current_card
            .ok_or_else(|| XtError::new("There is no current card"))
    }

    /// The menu buttons of the current stack's menubar.
    fn menu_buttons(&self) -> Vec<ObjId> {
        let (Some(stack), Some(card)) = (self.world.current_stack, self.world.current_card) else {
            return Vec::new();
        };
        match self.menubar_of(stack, card) {
            Some(group) => self.world.children_of_kind(group, ObjKind::Button),
            None => Vec::new(),
        }
    }

    /// The menu button named `name` in the current stack's menubar.
    fn menu_named(&self, name: &str) -> Result<ObjId, XtError> {
        // `menuItem 3 of button "Externals"` gives the button's long id.
        let any_button = || {
            let id = self.world.lookup_ref(name).ok()?;
            (self.world.get(id)?.kind == ObjKind::Button).then_some(id)
        };
        self.world
            .first_named(&self.menu_buttons(), name)
            .or_else(any_button)
            .ok_or_else(|| XtError::new(format!("There is no menu \"{name}\"")))
    }

    /// HyperCard's menu commands (MNU-5 to MNU-9), on the menu buttons of
    /// the current stack's menubar group.
    fn menu_op(&mut self, op: MenuOp) -> Result<(), XtError> {
        match op {
            MenuOp::Create => {
                let name = self.pop()?;
                if self
                    .world
                    .first_named(&self.menu_buttons(), &name)
                    .is_some()
                {
                    return Err(XtError::new(format!("There is already a menu \"{name}\"")));
                }
                let group = self.ensure_menubar()?;
                let button = self.world.create(ObjKind::Button, &name, Some(group));
                self.world.set_prop(button, "style", "menu")?;
            }
            MenuOp::Delete { has_item } => {
                let item = if has_item { Some(self.pop()?) } else { None };
                let name = self.pop()?;
                let menu = self.menu_named(&name)?;
                match item {
                    None => self.world.delete(menu),
                    Some(item) => {
                        let line = self.menu_line_any(menu, &item)?;
                        self.edit_menu_lines(menu, |text, messages| {
                            text.remove(line);
                            if line < messages.len() {
                                messages.remove(line);
                            }
                        })?;
                    }
                }
            }
            MenuOp::Put {
                placement,
                has_item,
                has_messages,
            } => {
                let messages = if has_messages {
                    Some(self.pop()?)
                } else {
                    None
                };
                let item = if has_item { Some(self.pop()?) } else { None };
                let name = self.pop()?;
                let menu = self.menu_named(&name)?;
                let value = self.pop()?;
                // HyperCard lists items with commas; lines work too.
                let split = |t: &str| -> Vec<String> {
                    t.split([',', '\n']).map(|s| s.trim().to_string()).collect()
                };
                let new_items = split(&value);
                let new_messages = messages.as_deref().map(split);
                let line = match &item {
                    Some(i) => Some(self.menu_line_any(menu, i)?),
                    None => None,
                };
                self.edit_menu_lines(menu, |text, msgs| {
                    msgs.resize(text.len(), String::new());
                    let mut add_msgs = new_messages.clone().unwrap_or_default();
                    add_msgs.resize(new_items.len(), String::new());
                    match (line, placement) {
                        (Some(at), _) => {
                            text[at] = value.trim().to_string();
                            if let Some(m) = &new_messages {
                                msgs[at] = m.first().cloned().unwrap_or_default();
                            }
                        }
                        (None, Placement::Into) => {
                            *text = new_items.clone();
                            *msgs = add_msgs;
                        }
                        (None, Placement::Before) => {
                            text.splice(0..0, new_items.clone());
                            msgs.splice(0..0, add_msgs);
                        }
                        (None, Placement::After) => {
                            text.extend(new_items.clone());
                            msgs.extend(add_msgs);
                        }
                    }
                })?;
            }
            MenuOp::Enable { on, has_item } => {
                let item = if has_item { Some(self.pop()?) } else { None };
                let name = self.pop()?;
                let menu = self.menu_named(&name)?;
                match item {
                    None => {
                        self.world
                            .set_prop(menu, "enabled", if on { "true" } else { "false" })?;
                    }
                    Some(item) => {
                        let line = self.menu_line_any(menu, &item)?;
                        self.edit_menu_lines(menu, |text, _| {
                            let raw = &text[line];
                            let tabs = raw.chars().take_while(|c| *c == '\t').count();
                            let (indent, body) = raw.split_at(tabs);
                            let body = body.strip_prefix('(').unwrap_or(body);
                            text[line] = if on {
                                format!("{indent}{body}")
                            } else {
                                format!("{indent}({body}")
                            };
                        })?;
                    }
                }
            }
            MenuOp::GetItem(prop) => {
                let item = self.pop()?;
                let name = self.pop()?;
                let menu = self.menu_named(&name)?;
                let line = self.menu_line_any(menu, &item)?;
                let text = self.world.get_prop(menu, "text")?;
                let parts = menus::LineParts::read(text.split('\n').nth(line).unwrap_or(""));
                let flag = |b: bool| if b { "true" } else { "false" }.to_string();
                let value = match prop {
                    ItemProp::CheckMark => flag(parts.checked == Some(true)),
                    ItemProp::Enabled => flag(!parts.disabled),
                    ItemProp::CommandChar => parts.shortcut.clone().unwrap_or_default(),
                    ItemProp::Name => parts.label(),
                    ItemProp::MenuMessage => self
                        .world
                        .get_prop(menu, "menumessages")?
                        .split('\n')
                        .nth(line)
                        .unwrap_or("")
                        .trim()
                        .to_string(),
                };
                self.push(value);
            }
            MenuOp::SetItem(prop) => {
                let item = self.pop()?;
                let name = self.pop()?;
                let value = self.pop()?;
                let menu = self.menu_named(&name)?;
                let line = self.menu_line_any(menu, &item)?;
                // Check the value first, so a bad one changes nothing.
                let flag = match prop {
                    ItemProp::CheckMark | ItemProp::Enabled => {
                        match value.trim().to_lowercase().as_str() {
                            "true" => true,
                            "false" => false,
                            _ => {
                                return Err(XtError::new(format!(
                                    "Expected true or false, not \"{value}\""
                                )))
                            }
                        }
                    }
                    _ => false,
                };
                // MNU-42: one character, or one of OXT's named keys.
                let shortcut = if prop == ItemProp::CommandChar {
                    let given = value.trim();
                    let mut chars = given.chars();
                    match (chars.next(), chars.next()) {
                        (None, _) => None,
                        (Some(c), None) => Some(c.to_string()),
                        _ => match menus::named_key(given) {
                            Some(key) => Some(key.to_string()),
                            None => {
                                return Err(XtError::new(format!(
                                    "A commandChar is one character or a key's name (F1, Left, PgUp, ...), not \"{value}\""
                                )))
                            }
                        },
                    }
                } else {
                    None
                };
                self.edit_menu_lines(menu, |text, msgs| {
                    if prop == ItemProp::MenuMessage {
                        msgs.resize(text.len(), String::new());
                        msgs[line] = value.trim().to_string();
                        return;
                    }
                    let mut parts = menus::LineParts::read(&text[line]);
                    match prop {
                        ItemProp::CheckMark => {
                            parts.checked = match (flag, parts.checked) {
                                (true, _) => Some(true),
                                // A check item stays one, unchecked.
                                (false, Some(_)) => Some(false),
                                (false, None) => None,
                            }
                        }
                        ItemProp::Enabled => parts.disabled = !flag,
                        // MNU-41: the key changes; the keys held with it stay.
                        ItemProp::CommandChar => {
                            // A character with none held is Command's; a
                            // named key may have none (MNU-42).
                            let named = shortcut.as_deref().and_then(menus::named_key).is_some();
                            if shortcut.is_none() {
                                parts.modifiers.clear();
                            } else if parts.modifiers.is_empty() && !named {
                                parts.modifiers = vec!["command"];
                            }
                            parts.shortcut = shortcut.clone();
                        }
                        ItemProp::Name => parts.set_label(value.trim()),
                        ItemProp::MenuMessage => {}
                    }
                    text[line] = parts.write();
                })?;
            }
            MenuOp::ItemCount => {
                let name = self.pop()?;
                let menu = self.menu_named(&name)?;
                let text = self.world.get_prop(menu, "text")?;
                let n = text.split('\n').filter(|l| !l.trim().is_empty()).count();
                self.push(n.to_string());
            }
            MenuOp::DoMenu { has_menu } => {
                let menu_name = if has_menu { Some(self.pop()?) } else { None };
                let item = self.pop()?;
                // Find the item in the named menu, or in any menu.
                // A menu the menubar lacks (HyperCard's own Edit or Font,
                // say) is like an item no menu has (MNU-17).
                let buttons = match &menu_name {
                    Some(name) => self.menu_named(name).into_iter().collect(),
                    None => self.menu_buttons(),
                };
                for button in buttons {
                    let items = menus::parse_menu(&self.world.get_prop(button, "text")?);
                    if let Some(found) = menus::find_item(&items, &item) {
                        let found = found.clone();
                        return self.choose_item(button, &found);
                    }
                }
                // No menu has it: a stack's own `doMenu` handler may.
                self.send_do_menu(&item, menu_name.as_deref().unwrap_or(""))?;
            }
        }
        Ok(())
    }

    /// The location functions (EVT-15, WIN-39), as OXT-Beyond answers them
    /// (observed 2026-12-17): `controlAtLoc` gives `control <n>`, n counting
    /// every control on the card in layer order, groups too, for the
    /// innermost and topmost control at a point of the current stack's
    /// card; empty where there is none. `controlAtScreenLoc` does the same
    /// for the window at a screen point, front to back, adding `of stack`
    /// when that isn't the current stack. `globalLoc` and `localLoc` turn
    /// a point of the current stack's window into the screen's and back.
    fn location_function(&self, name: &str, args: &[Value]) -> Result<Option<Value>, XtError> {
        let lower = name.to_lowercase();
        if !matches!(
            lower.as_str(),
            "controlatloc" | "controlatscreenloc" | "globalloc" | "localloc"
        ) {
            return Ok(None);
        }
        // One point, or (leniently) its two numbers as two arguments.
        let text = args
            .iter()
            .map(|a| a.text().to_string())
            .collect::<Vec<_>>()
            .join(",");
        let numbers: Vec<i64> = text
            .split(',')
            .map(|n| n.trim().parse::<f64>().map(|f| f.round() as i64))
            .collect::<Result<_, _>>()
            .map_err(|_| XtError::new(format!("{name} needs a point, such as 10,20")))?;
        let [x, y] = numbers[..] else {
            return Err(XtError::new(format!("{name} needs a point, such as 10,20")));
        };
        let origin = |stack: ObjId| {
            self.world
                .get_prop(stack, "rect")
                .ok()
                .and_then(|r| rect_numbers(&r))
                .map_or((0, 0), |[l, t, _, _]| (l, t))
        };
        let current = self.world.current_stack;
        match lower.as_str() {
            "globalloc" | "localloc" => {
                let (l, t) = current.map_or((0, 0), origin);
                let (dx, dy) = if lower == "globalloc" {
                    (l, t)
                } else {
                    (-l, -t)
                };
                Ok(Some(Value::from(format!("{},{}", x + dx, y + dy))))
            }
            _ => {
                let (stack, at) = if lower == "controlatloc" {
                    match current {
                        Some(s) => (s, (x, y)),
                        None => return Ok(Some(Value::default())),
                    }
                } else {
                    let window = self.world.open.iter().copied().find(|s| {
                        self.world
                            .get_prop(*s, "rect")
                            .ok()
                            .and_then(|r| rect_numbers(&r))
                            .is_some_and(|[l, t, r, b]| x >= l && x < r && y >= t && y < b)
                    });
                    match window {
                        Some(s) => {
                            let (l, t) = origin(s);
                            (s, (x - l, y - t))
                        }
                        None => return Ok(Some(Value::default())),
                    }
                };
                // controlAtLoc: the current card (EVT-15); a window's: the
                // card it shows.
                let card = if lower == "controlatloc" {
                    Some(self.current_card_or_err()?)
                } else {
                    self.world.shown_card(stack)
                };
                let Some(card) = card else {
                    return Ok(Some(Value::default()));
                };
                let hit = self.part_at(card, at, true).filter(|id| {
                    self.world
                        .get(*id)
                        .is_some_and(|o| crate::objects::is_control(o.kind))
                });
                let Some(id) = hit else {
                    return Ok(Some(Value::default()));
                };
                // WIN-59: what a scripted kind is made of has no number
                // (PRT-2), as the steps of a grid's row: its id names it.
                let mut found = match self.world.layer_of(id) {
                    0 => format!("control id {}", self.world.get(id).map_or(0, |o| o.id)),
                    layer => format!("control {layer}"),
                };
                if Some(stack) != current {
                    let name = self.world.get_prop(stack, "name").unwrap_or_default();
                    found.push_str(&format!(" of stack \"{name}\""));
                }
                Ok(Some(Value::from(found)))
            }
        }
    }

    /// The topmost visible part at a card-relative point, inside groups,
    /// leaving out the menubar (EVT-7): what a click there lands on.
    /// A url read finished (URL-1, URL-10). A `file:` or `binfile:` url
    /// that can't be read is empty, with "can't open file" in the result,
    /// as in OpenXTalk (observed in OXT-Beyond 9.7.1, 2026-12-18); the
    /// script goes on. Other urls still stop with the host's error.
    fn url_read(
        &mut self,
        read: Result<Vec<u8>, XtError>,
        binary: bool,
        file: bool,
        host: &mut dyn Host,
    ) -> Result<(), XtError> {
        match read {
            Ok(bytes) => {
                if file {
                    self.result = Value::default();
                }
                self.push(whole_url_value(bytes, binary));
            }
            Err(e) if file => {
                // URL-11: OpenXTalk's words stay in the result, for scripts
                // that test them; the warning says why, in plain words.
                self.warn_file(e.message, host);
                self.result = Value::from("can't open file");
                self.push(Value::default());
            }
            Err(e) => return Err(e),
        }
        Ok(())
    }

    /// `set the defaultFolder` (FLD-1): to a folder that is there; otherwise
    /// the result says so and it stays as it was, as in LiveCode.
    fn set_default_folder(&mut self, path: String, there: bool) {
        if there {
            let path = match path.trim_end_matches('/') {
                "" => "/".to_string(),
                p => p.to_string(),
            };
            self.default_folder = Some(path);
            self.result = Value::default();
        } else {
            self.result = Value::from("can't open directory");
        }
    }

    /// `create folder` finished (URL-5): OpenXTalk's words in the result
    /// (URL-10), and why as a warning (URL-11); the script goes on.
    fn folder_made(&mut self, done: Result<(), XtError>, host: &mut dyn Host) {
        self.result = match done {
            Ok(()) => Value::default(),
            Err(e) => {
                self.warn_file(e.message, host);
                Value::from("can't create that directory")
            }
        };
    }

    /// `delete file|folder` finished (URL-9, URL-10, URL-11).
    fn path_deleted(&mut self, done: Result<(), XtError>, host: &mut dyn Host) {
        self.result = match done {
            Ok(()) => Value::default(),
            Err(e) => {
                self.warn_file(e.message, host);
                Value::from("can't delete that file")
            }
        };
    }

    /// `rename` finished (SYS-2): OpenXTalk's words in the result.
    fn path_renamed(&mut self, done: Result<(), XtError>, host: &mut dyn Host) {
        self.result = match done {
            Ok(()) => Value::default(),
            Err(e) => {
                self.warn_file(e.message, host);
                Value::from("can't rename file")
            }
        };
    }

    /// `the openProcesses` or `the openProcessIDs`; empty where there are
    /// no processes.
    fn process_list(&mut self, request: ProcessRequest, host: &mut dyn Host) -> String {
        let call = ProcessCall {
            request,
            owner: self.event_owner(),
            callback: None,
        };
        host.process(call)
            .map(|r| String::from_utf8_lossy(&r.data).into_owned())
            .unwrap_or_default()
    }

    /// A fact about the system (SYS-3) onto the stack, or a wait for the
    /// host. `word` is one of `system_word`'s.
    fn system_fact(
        &mut self,
        word: &str,
        index: Option<String>,
        host: &mut dyn Host,
    ) -> Option<Flow> {
        let what = match word {
            "openprocessids" => {
                let ids = self.process_list(ProcessRequest::ListIds, host);
                self.push(ids);
                return None;
            }
            "tempname" => SystemFact::TempName,
            // SYS-5: of the disk the defaultFolder is on.
            "diskspace" => SystemFact::DiskSpace {
                folder: self.default_folder(host),
            },
            "volumes" => SystemFact::Volumes,
            "machine" => SystemFact::Machine,
            "hostname" => SystemFact::HostName,
            "processid" => SystemFact::ProcessId,
            "commandname" => SystemFact::CommandName,
            "applicationpaths" => SystemFact::ApplicationPaths {
                path: self.stored("$PATH"),
            },
            // ENV-5: `appPath()` is this program; `appPath("")`, likely a
            // variable never filled in, is empty.
            "applicationpath" if index.is_none() => SystemFact::OwnPath,
            // With the `$PATH` as scripts left it.
            "applicationpath" => SystemFact::ApplicationPath {
                name: index.clone().unwrap_or_default(),
                path: self.stored("$PATH"),
                folders: self
                    .hints
                    .get("applicationpaths")
                    .cloned()
                    .unwrap_or_default(),
            },
            _ => SystemFact::CommandArguments,
        };
        let list = what == SystemFact::CommandArguments;
        match host.system_fact(&what) {
            Pending::Ready(said) => {
                self.finish_fact(list, index, said);
                None
            }
            Pending::Later => Some(self.wait_for(Waiting::SystemFact { list, index })),
        }
    }

    /// The host said it. SYS-9: the arguments are an array numbered from 1,
    /// or the one with this number, empty when there is none.
    fn finish_fact(&mut self, list: bool, index: Option<String>, said: String) {
        if !list {
            return self.push(said);
        }
        let mut all = said.split('\0').filter(|_| !said.is_empty());
        match index {
            Some(n) => {
                let one = n
                    .parse::<usize>()
                    .ok()
                    .and_then(|n| n.checked_sub(1))
                    .and_then(|n| all.nth(n))
                    .unwrap_or_default();
                self.push(one.to_string());
            }
            None => {
                let args = crate::value::Array::from_list(all.map(Value::from));
                self.push(Value::from(args));
            }
        }
    }

    /// A url write finished (URL-2, URL-10): as a read, a `file:` url that
    /// can't be written leaves "can't open file" in the result.
    /// One request to a web address (URL-12), by the library `web` outside
    /// the engine. The caller has checked that the script may.
    fn web_request(
        &mut self,
        method: &str,
        url: String,
        data: Vec<u8>,
        wants_value: bool,
        host: &mut dyn Host,
    ) -> Result<Flow, XtError> {
        let hint = |name| self.hints.get(name).cloned().unwrap_or_default();
        let request = WebRequest {
            method: method.to_string(),
            url,
            headers: hint("httpheaders"),
            data,
            timeout: hint("sockettimeoutinterval").parse().unwrap_or(10_000),
            file: String::new(),
        };
        self.note_web_headers(Some(&request.headers), None);
        let call = ForeignCall {
            library: crate::web::LIBRARY,
            name: crate::web::REQUEST,
            args: request.to_args(),
        };
        match host.call_foreign(&call) {
            Pending::Ready(done) => {
                self.web_answered(done, wants_value);
                Ok(Flow::Continue)
            }
            Pending::Later => Ok(self.wait_for(Waiting::Web { wants_value })),
        }
    }

    /// URL-13: as in OpenXTalk, a web address that fails isn't an error: it
    /// gives empty, and the result says why, starting with "error".
    fn web_answered(&mut self, done: Result<Value, XtError>, wants_value: bool) {
        let reply = done.and_then(|value| WebReply::from_value(&value));
        if let Ok(reply) = &reply {
            self.note_web_headers(None, Some(&reply.headers));
        }
        let (problem, body) = match reply {
            Ok(reply) if reply.problem.is_empty() => (String::new(), reply.body),
            Ok(reply) => (reply.problem, Vec::new()),
            Err(e) => (e.message, Vec::new()),
        };
        self.result = match problem.as_str() {
            "" => Value::default(),
            problem => Value::from(format!("error {problem}")),
        };
        if wants_value {
            self.push(whole_url_value(body, true));
        }
    }

    fn url_written(
        &mut self,
        done: Result<(), XtError>,
        file: bool,
        host: &mut dyn Host,
    ) -> Result<(), XtError> {
        self.result = match done {
            Ok(()) => Value::default(),
            Err(e) if file => {
                self.warn_file(e.message, host);
                Value::from("can't open file")
            }
            Err(e) => return Err(e),
        };
        Ok(())
    }

    /// The part on top at a point of the card. `see_through` (IMG-4): an
    /// image's fully transparent pixels let the point through to what is
    /// under it, as OpenXTalk's controlAtLoc does (observed in OXT-Beyond
    /// 9.7.1, 2026-12-18); for browsing and the pointer tool, not for paint
    /// tools, which paint in those pixels (maintainer, 2026-12-18).
    fn part_at(&self, card: ObjId, at: (i64, i64), see_through: bool) -> Option<ObjId> {
        self.part_and_place(card, at, see_through).map(|(id, _)| id)
    }

    /// The part at a point, and that point where the part's own rect is: a
    /// scrolled group shows its parts away from their rects, and only
    /// inside its own (SCL-7).
    fn part_and_place(
        &self,
        card: ObjId,
        at: (i64, i64),
        see_through: bool,
    ) -> Option<(ObjId, (i64, i64))> {
        let menubar = self
            .world
            .current_stack
            .and_then(|stack| self.menubar_of(stack, card));
        let children = |id| {
            self.world
                .get(id)
                .map(|o| o.children.clone())
                .unwrap_or_default()
        };
        let shown = |id| {
            self.world
                .get_prop(id, "visible")
                .map(|v| v != "false")
                .unwrap_or(false)
        };
        let inside = |id, at: (i64, i64)| {
            let [l, t, r, b] = rect_numbers(&self.world.get_prop(id, "rect").ok()?)?;
            Some(at.0 >= l && at.0 < r && at.1 >= t && at.1 < b)
        };
        // The point among a group's parts; none if what it shows there is
        // cut off.
        let within = |group, at: (i64, i64)| {
            let prop = |name| self.world.get_prop(group, name).unwrap_or_default();
            let scroll = |name| prop(name).trim().parse::<f64>().unwrap_or(0.0).round() as i64;
            let (across, down) = (scroll("hscroll"), scroll("vscroll"));
            let scrolls = (across, down) != (0, 0)
                || prop("vscrollbar") == "true"
                || prop("hscrollbar") == "true";
            if scrolls && inside(group, at) == Some(false) {
                return None;
            }
            Some((at.0 + across, at.1 + down))
        };
        // Bottom to top, as the parts are drawn; the last one hit is on top.
        let mut hit = None;
        let mut pending: Vec<(ObjId, (i64, i64))> = Vec::new();
        for child in children(card) {
            match self.world.get(child).map(|o| o.kind) {
                Some(ObjKind::Background) if shown(child) => {
                    if let Some(at) = within(child, at) {
                        pending.extend(children(child).into_iter().map(|c| (c, at)));
                    }
                }
                Some(ObjKind::Background) => {}
                _ => pending.push((child, at)),
            }
        }
        // A group's own parts are above it, in order.
        while !pending.is_empty() {
            let (part, at) = pending.remove(0);
            if Some(part) == menubar || !shown(part) {
                continue;
            }
            if self.world.get(part).map(|o| o.kind) == Some(ObjKind::Group) {
                if let Some(at) = within(part, at) {
                    pending.splice(0..0, children(part).into_iter().map(|c| (c, at)));
                }
                continue;
            }
            // A HyperCard card or background picture is never hit: clicks
            // go to its card, as in HyperCard (MHC-15).
            if self.world.is_layer_picture(part) {
                continue;
            }
            if inside(part, at) == Some(true) && !(see_through && self.clear_at(part, at)) {
                hit = Some((part, at));
            }
        }
        hit
    }

    /// Is an image fully transparent at this point of the card (IMG-4)? A
    /// picture whose pixels can't be read counts as opaque, as its rect.
    pub(crate) fn clear_at(&self, part: ObjId, at: (i64, i64)) -> bool {
        if self.world.get(part).map(|o| o.kind) != Some(ObjKind::Image) {
            return false;
        }
        let Some([l, t, _, _]) = self.rect_of(part) else {
            return false;
        };
        let Ok(pixels) = self.image_pixels(part) else {
            return false;
        };
        let (x, y) = (at.0 as f64 - l, at.1 as f64 - t);
        if x < 0.0 || y < 0.0 {
            return false;
        }
        let (x, y) = (x as usize, y as usize);
        if x >= pixels.width || y >= pixels.height {
            return false;
        }
        pixels.rgba.get((y * pixels.width + x) * 4 + 3) == Some(&0)
    }

    /// Hold the keys a `click at` or `drag` names until its handlers return
    /// (EVT-7).
    fn hold_keys(&mut self, keys: &[String]) {
        if keys.is_empty() {
            return;
        }
        let saved = self.held_keys.map_or(self.modifiers, |(_, saved)| saved);
        self.held_keys = Some((self.frames.len(), saved));
        for key in keys {
            match key.as_str() {
                "shiftkey" => self.modifiers.shift = true,
                "optionkey" | "altkey" => self.modifiers.option = true,
                "commandkey" | "cmdkey" => self.modifiers.command = true,
                _ => self.modifiers.control = true,
            }
        }
    }

    /// Send these messages to the target, first to last, after the op that
    /// asks: each handler's frame is pushed, the last message's first, so
    /// the first runs first and the others follow as each returns.
    fn send_in_order(&mut self, target: ObjId, messages: &[&str]) -> Result<(), XtError> {
        for message in messages.iter().rev() {
            self.send_message_args(target, message, vec![Value::from("1")], true)?;
        }
        Ok(())
    }

    /// `click at x,y` (EVT-7): with the browse tool, the part there (or the
    /// card) gets `mouseDown` and `mouseUp`, as a person's click sends them;
    /// an autoHilite checkbox or radio button changes its hilite first, as
    /// on the page. An unlocked field gets none, as in HyperCard, where
    /// the click places the insertion point. With other tools nothing is
    /// clicked; the click is only recorded.
    fn click_at(&mut self, at: (i64, i64), keys: &[String]) -> Result<(), XtError> {
        let card = self.current_card_or_err()?;
        self.set_pointer(at.0, at.1, false);
        self.set_click(at.0, at.1);
        if self.tool != "browse tool" {
            return Ok(());
        }
        // From here on, the point where the part's own rect is.
        let (target, at) = self.part_and_place(card, at, true).unwrap_or((card, at));
        let kind = self.world.get(target).map(|o| o.kind);
        // EVT-23: the click functions name the place in a field's text, as
        // the page reports it for a person's click.
        let mut chose_lines = false;
        if kind == Some(ObjKind::Field) {
            if let Some(index) = self.field_char_at(target, at) {
                self.click_char = Some((target, index));
            }
            if self.world.get_prop(target, "locktext")? != "true" {
                return Ok(());
            }
            // A list field chooses the line clicked, as on the page (LFD-4).
            let line = self.field_line_at(target, at);
            let shift = keys.iter().any(|k| k == "shiftkey");
            let toggle = keys
                .iter()
                .any(|k| k != "shiftkey" && k != "optionkey" && k != "altkey");
            chose_lines = self.choose_list_lines(target, line, shift, toggle)?;
        }
        if kind == Some(ObjKind::Button) && self.world.get_prop(target, "autohilite")? != "false" {
            let style = self.world.get_prop(target, "style")?.to_lowercase();
            // A button of a family stays hilited when clicked (BTN-11), as
            // a radio button does; the others of the family go off.
            let family = !matches!(self.world.get_prop(target, "family")?.trim(), "" | "0");
            if style == "checkbox" || style == "radiobutton" || family {
                let on = style != "checkbox" || self.world.get_prop(target, "hilite")? != "true";
                self.world.set_prop(target, "hilite", &bool_text(on))?;
            }
        }
        self.hold_keys(keys);
        if chose_lines {
            return self.send_in_order(target, &["mouseDown", "selectionChanged", "mouseUp"]);
        }
        self.send_in_order(target, &["mouseDown", "mouseUp"])
    }

    /// EVT-23: the field's text laid out as the engine estimates it
    /// elsewhere (`the formattedHeight`, MSR-2): lines of `textHeight`,
    /// characters half the `textSize` wide, inside its margins, scrolled by
    /// its `vScroll`, long lines wrapped unless `dontWrap`. Each laid-out
    /// row is its line number (from 1) and the index of its first
    /// character in the whole text, with its length.
    fn field_rows(&self, field: ObjId) -> Vec<(usize, usize, usize)> {
        let prop = |name: &str| self.world.get_prop(field, name).unwrap_or_default();
        let number = |name: &str| prop(name).trim().parse::<f64>().ok();
        let size = number("textsize").filter(|s| *s > 0.0).unwrap_or(12.0);
        let [left, _, right, _] = self.world.text_room(field);
        let room = if prop("dontwrap") == "true" {
            usize::MAX
        } else {
            let width = number("width").unwrap_or(0.0) - left - right;
            ((width / (size / 2.0)).floor() as usize).max(1)
        };
        let mut rows = Vec::new();
        let mut start = 0;
        for (n, line) in prop("text").split('\n').enumerate() {
            let length = line.chars().count();
            let mut at = 0;
            loop {
                let part = (length - at).min(room);
                rows.push((n + 1, start + at, part));
                at += part;
                if at >= length {
                    break;
                }
            }
            start += length + 1;
        }
        rows
    }

    /// EVT-23: the laid-out row under a point on the card, if it is over
    /// one, and how far along it the point is, in characters (rounded to
    /// the nearest place between two).
    fn field_row_at(&self, field: ObjId, at: (i64, i64)) -> Option<((usize, usize, usize), usize)> {
        let prop = |name: &str| self.world.get_prop(field, name).unwrap_or_default();
        let number = |name: &str| prop(name).trim().parse::<f64>().ok();
        let [l, t, _, _] = rect_numbers(&prop("rect"))?;
        let size = number("textsize").filter(|s| *s > 0.0).unwrap_or(12.0);
        let height = number("textheight")
            .filter(|h| *h > 0.0)
            .unwrap_or(size * 4.0 / 3.0);
        let [left, top, _, _] = self.world.text_room(field);
        let down = at.1 as f64 - t as f64 - top + number("vscroll").unwrap_or(0.0);
        let across = at.0 as f64 - l as f64 - left;
        if down < 0.0 {
            return None;
        }
        let rows = self.field_rows(field);
        let row = *rows.get((down / height).floor() as usize)?;
        let along = ((across.max(0.0) / (size / 2.0)).round() as usize).min(row.2);
        Some((row, along))
    }

    /// TXT-9: a field's text with a line end where each row ends, and two
    /// where a line does: as the host laid it out, or estimated.
    fn wrapped_text(&self, field: ObjId, host: Option<String>) -> String {
        if let Some(text) = host {
            return text;
        }
        let prop = |name: &str| self.world.get_prop(field, name).unwrap_or_default();
        let number = |name: &str| prop(name).trim().parse::<f64>().ok();
        let size = number("textsize").filter(|s| *s > 0.0).unwrap_or(12.0);
        let [left, _, right, _] = self.world.text_room(field);
        // Half the text's size a letter, and broken between words.
        let room = (number("width").unwrap_or(0.0) - left - right) / (size / 2.0);
        let room = match prop("dontwrap") == "true" {
            true => f64::INFINITY,
            false => room.max(1.0),
        };
        let wrap = |line: &str| {
            let (mut out, mut used) = (String::new(), 0);
            for word in line.split(' ') {
                let long = word.chars().count();
                if !out.is_empty() {
                    let fits = (used + 1 + long) as f64 <= room;
                    out.push(if fits { ' ' } else { '\n' });
                    used = if fits { used + 1 } else { 0 };
                }
                out.push_str(word);
                used += long;
            }
            out
        };
        let text = prop("text");
        let out = text.split('\n').map(wrap).collect::<Vec<_>>().join("\n\n");
        out.replace('\u{b}', "\n")
    }

    /// SEL-21: where a character of a field is on the card, as `x,y`. The
    /// host tells it from the field's top left, as if it weren't scrolled.
    fn char_place(&self, field: ObjId, at: usize, host: Option<String>) -> String {
        let prop = |name: &str| self.world.get_prop(field, name).unwrap_or_default();
        let number = |name: &str| prop(name).trim().parse::<f64>().ok();
        let told = host.and_then(|p| {
            let (x, y) = p.split_once(',')?;
            Some((x.trim().parse::<f64>().ok()?, y.trim().parse::<f64>().ok()?))
        });
        let (x, y) = told.unwrap_or_else(|| {
            let size = number("textsize").filter(|s| *s > 0.0).unwrap_or(12.0);
            let height = number("textheight").filter(|h| *h > 0.0);
            let [left, top, _, _] = self.world.text_room(field);
            let rows = self.field_rows(field);
            let row = rows.iter().rposition(|r| r.1 <= at).unwrap_or(0);
            let along = at - rows.get(row).map_or(0, |r| r.1).min(at);
            let down = row as f64 * height.unwrap_or(size * 4.0 / 3.0);
            (left + along as f64 * size / 2.0, top + down)
        });
        let [l, t, _, _] = rect_numbers(&prop("rect")).unwrap_or_default();
        let (across, down) = self.world.scrolled_by(field);
        let x = l as f64 + x - number("hscroll").unwrap_or(0.0) - across;
        let y = t as f64 + y - number("vscroll").unwrap_or(0.0) - down;
        format!("{:.0},{:.0}", x, y)
    }

    /// EVT-26: the color of a picture's first pixel, as `r,g,b`.
    fn first_pixel(&self, png: &[u8]) -> Result<String, XtError> {
        let codec = self.codec.as_ref();
        let codec = codec.ok_or_else(|| XtError::new("This engine can't read pictures"))?;
        let [r, g, b, _] = codec.decode(png).map_err(XtError::new)?.get(0, 0);
        Ok(format!("{r},{g},{b}"))
    }

    /// EVT-23: the character a click at this point lands before (from 0),
    /// or none below the text.
    fn field_char_at(&self, field: ObjId, at: (i64, i64)) -> Option<usize> {
        self.field_row_at(field, at)
            .map(|((_, start, _), along)| start + along)
    }

    /// EVT-23: the line under a point (from 1), or 0 below the last.
    fn field_line_at(&self, field: ObjId, at: (i64, i64)) -> usize {
        self.field_row_at(field, at)
            .map_or(0, |((line, _, _), _)| line)
    }

    /// `drag from a to b` (EVT-8): with the browse tool, the part at the
    /// start gets `mouseDown`, then `mouseUp` if the end is still on it, or
    /// `mouseRelease` if not; with the pointer tool, the control at the
    /// start moves by the distance dragged, as dragging it does on the
    /// page; with a paint tool it paints (PNT-8), the mouse going through
    /// every pixel on the way, so Draw Multiple leaves its copies.
    ///
    /// A paint drag leaves the person's mouse as it is (PNT-14): a script
    /// that paints while the button is held, following `the mouseLoc`,
    /// still sees `the mouse` down. The others end with it up at `to`.
    fn drag(
        &mut self,
        from: (i64, i64),
        to: (i64, i64),
        keys: &[String],
        host: &mut dyn Host,
    ) -> Result<(), XtError> {
        let card = self.current_card_or_err()?;
        if self.paint_tool().is_none() {
            self.set_pointer(to.0, to.1, false);
        }
        match self.tool.as_str() {
            "browse tool" => {
                let target = self.part_at(card, from, true).unwrap_or(card);
                let still_on = self.part_at(card, to, true).unwrap_or(card) == target;
                self.set_click(from.0, from.1);
                self.hold_keys(keys);
                let last = if still_on { "mouseUp" } else { "mouseRelease" };
                self.send_in_order(target, &["mouseDown", last])
            }
            "pointer tool" => {
                let Some(part) = self.part_at(card, from, true) else {
                    return Ok(());
                };
                if let Some([l, t, r, b]) = rect_numbers(&self.world.get_prop(part, "rect")?) {
                    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                    let moved = format!("{},{},{},{}", l + dx, t + dy, r + dx, b + dy);
                    self.world.set_prop(part, "rect", &moved)?;
                }
                Ok(())
            }
            _ if self.paint_tool().is_some() => {
                let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1);
                let path: Vec<(f64, f64)> = (0..=steps)
                    .map(|i| {
                        let along = |a: i64, b: i64| (a + (b - a) * i / steps) as f64;
                        (along(from.0, to.0), along(from.1, to.1))
                    })
                    .collect();
                // The keys are down while it paints: Shift turns a line
                // (PNT-31).
                self.hold_keys(keys);
                self.paint_with_tool(card, &path, None, false, host)?;
                Ok(())
            }
            tool => {
                self.warn(
                    format!("Painting with the {tool} isn't built yet, so dragging with it does nothing"),
                    host,
                );
                Ok(())
            }
        }
    }

    /// The current stack's menubar group, made (in the current card's
    /// background) and set as its menubar if it has none.
    fn ensure_menubar(&mut self) -> Result<ObjId, XtError> {
        let stack = self
            .world
            .current_stack
            .ok_or_else(|| XtError::new("There is no current stack"))?;
        let card = self.current_card_or_err()?;
        if let Some(group) = self.menubar_of(stack, card) {
            return Ok(group);
        }
        let mut name = self.world.get_prop(stack, "menubar")?;
        if name.is_empty() {
            name = "Menubar".to_string();
            self.world.set_prop(stack, "menubar", &name)?;
        }
        // A background of its own on every card, so each shows the menus.
        let group = self.world.create(ObjKind::Background, &name, Some(stack));
        for card in self.world.children_of_kind(stack, ObjKind::Card) {
            self.world.place(group, card, false);
        }
        Ok(group)
    }

    /// The line index (from 0) of an item, enabled or not, by its number
    /// (from 1) or its label.
    fn menu_line_any(&self, menu: ObjId, item: &str) -> Result<usize, XtError> {
        let text = self.world.get_prop(menu, "text")?;
        let lines = text.split('\n').filter(|l| !l.trim().is_empty()).count();
        if let Ok(n) = item.trim().parse::<usize>() {
            if n >= 1 && n <= lines {
                return Ok(n - 1);
            }
        }
        menus::parse_menu(&text)
            .into_iter()
            .find(|i| {
                i.path.eq_ignore_ascii_case(item.trim())
                    || i.label.eq_ignore_ascii_case(item.trim())
            })
            .map(|i| i.line - 1)
            .ok_or_else(|| XtError::new(format!("The menu has no item \"{item}\"")))
    }

    /// Change a menu's item lines and its menu messages together, keeping
    /// them aligned line for line.
    fn edit_menu_lines(
        &mut self,
        menu: ObjId,
        change: impl FnOnce(&mut Vec<String>, &mut Vec<String>),
    ) -> Result<(), XtError> {
        let text = self.world.get_prop(menu, "text")?;
        let mut lines: Vec<String> = if text.is_empty() {
            Vec::new()
        } else {
            text.split('\n').map(str::to_string).collect()
        };
        let msgs = self.world.get_prop(menu, "menumessages")?;
        let mut messages: Vec<String> = if msgs.is_empty() {
            Vec::new()
        } else {
            msgs.split('\n').map(str::to_string).collect()
        };
        change(&mut lines, &mut messages);
        while messages.last().is_some_and(String::is_empty) {
            messages.pop();
        }
        self.world.set_prop(menu, "text", &lines.join("\n"))?;
        self.world
            .set_prop(menu, "menumessages", &messages.join("\n"))
    }

    /// The person asked to close a stack's window, with its close button
    /// (WIN-9). The stack first gets `closeStackRequest`: if a handler takes
    /// it and does not `pass` it, the window stays open. Otherwise, once
    /// the handlers have run, the window closes and the stack gets
    /// `closeStack`. It stays in memory. (The `close stack` command closes
    /// directly, as in LiveCode.)
    pub fn close_stack(&mut self, reference: &str) -> Result<(), XtError> {
        if !self.can_take_events() {
            return Err(XtError::new("A script is still running"));
        }
        let stack = self.stack_ref(reference)?;
        if self.debug_holds_back(stack) {
            return Ok(());
        }
        if self
            .find_handler(stack, "closeStackRequest", None)
            .is_none()
        {
            self.close_window(stack);
            return Ok(());
        }
        self.passed_out = None;
        self.pending_close = Some(stack);
        self.send_message(stack, "closeStackRequest", true)
    }

    /// Resize a stack's window, as dragging its resize grip does (WIN-10):
    /// set its rect and send `resizeStack newWidth, newHeight, oldWidth,
    /// oldHeight`.
    pub fn resize_stack(&mut self, reference: &str, rect: &str) -> Result<(), XtError> {
        if !self.can_take_events() {
            return Err(XtError::new("A script is still running"));
        }
        let stack = self.stack_ref(reference)?;
        if self.debug_holds_back(stack) {
            return Ok(());
        }
        let old = self.stack_size(stack)?;
        // WIN-51: the screen changed, or has a menubar's room less.
        if self.world.is_fullscreen(stack) {
            if self.world.get_prop(stack, "fullscreenmode")?.is_empty() {
                if let Some(rect) = rect_numbers(rect) {
                    self.world
                        .fill_screen(stack, &rect.map(|n| n.to_string()).join(","));
                }
            }
            return self.stack_resized(stack, old);
        }
        let before = rect_numbers(&self.world.get_prop(stack, "rect")?);
        let rect = match (before, rect_numbers(rect)) {
            (Some(before), Some(wanted)) => {
                let [l, t, r, b] = self.within_size_limits(stack, before, wanted);
                format!("{l},{t},{r},{b}")
            }
            _ => rect.to_string(),
        };
        self.world.set_prop(stack, "rect", &rect)?;
        self.stack_resized(stack, old)
    }

    /// A rect the person dragged a window to, kept within the stack's
    /// minWidth, maxWidth, minHeight, and maxHeight (WIN-20). The side
    /// that was dragged gives way: when the left edge moved and the right
    /// didn't, the right stays where it was, and so on.
    fn within_size_limits(&self, stack: ObjId, before: [i64; 4], wanted: [i64; 4]) -> [i64; 4] {
        let limit = |name: &str, default: i64| {
            self.world
                .get_prop(stack, name)
                .ok()
                .and_then(|v| v.trim().parse::<f64>().ok())
                .map_or(default, |v| v.round() as i64)
        };
        let [mut l, mut t, mut r, mut b] = wanted;
        // Not `clamp`, which panics when the minimum is the larger: the
        // maximum wins then.
        let width = (r - l)
            .max(limit("minwidth", 0))
            .min(limit("maxwidth", 65535))
            .max(0);
        if l != before[0] && r == before[2] {
            l = r - width;
        } else {
            r = l + width;
        }
        // Not `clamp`, which panics when the minimum is the larger: the
        // maximum wins then.
        let height = (b - t)
            .max(limit("minheight", 0))
            .min(limit("maxheight", 65535))
            .max(0);
        if t != before[1] && b == before[3] {
            t = b - height;
        } else {
            b = t + height;
        }
        [l, t, r, b]
    }

    fn stack_size(&self, stack: ObjId) -> Result<[String; 2], XtError> {
        Ok([
            self.world.get_prop(stack, "width")?,
            self.world.get_prop(stack, "height")?,
        ])
    }

    /// WIN-51: a fullscreen stack with no fullscreenMode is the size of the
    /// screen it is on. Where there is no screen it stays as it is.
    fn fit_fullscreen(&mut self, stack: ObjId, host: &dyn Host) -> Result<(), XtError> {
        let mode = self.world.get_prop(stack, "fullscreenmode")?;
        if !self.world.is_fullscreen(stack) || !mode.is_empty() {
            return Ok(());
        }
        let n: usize = self.screen_of(stack, host).trim().parse().unwrap_or(1);
        let screens = host.screen_rects(false);
        if let Some(rect) = screens.lines().nth(n.max(1) - 1).and_then(rect_numbers) {
            self.world
                .fill_screen(stack, &rect.map(|n| n.to_string()).join(","));
        }
        Ok(())
    }

    /// WIN-52: Escape leaves fullscreen when no script handled the key
    /// (maintainer, 2026-12-26), so nobody is stuck in a stack without a
    /// way out. The page asks for it.
    pub fn leave_fullscreen(&mut self, reference: &str) -> Result<(), XtError> {
        if !self.can_take_events() {
            return Err(XtError::new("A script is still running"));
        }
        let stack = self.stack_ref(reference)?;
        if self.debug_holds_back(stack) {
            return Ok(());
        }
        let old = self.stack_size(stack)?;
        self.world.set_prop(stack, "fullscreen", "false")?;
        self.stack_resized(stack, old)
    }

    /// Send `resizeStack` to the stack's card, if its size has changed
    /// (WIN-10).
    fn stack_resized(&mut self, stack: ObjId, old: [String; 2]) -> Result<(), XtError> {
        let new = self.stack_size(stack)?;
        if new == old || self.lock_messages {
            return Ok(());
        }
        let args = new.into_iter().chain(old).map(Value::from).collect();
        let card = self.world.shown_card(stack).unwrap_or(stack);
        self.send_message_args(card, "resizeStack", args, true)
    }

    /// Minimize a stack's window, or bring it back (WIN-8): sets `the
    /// iconic` and sends `iconifyStack` or `unIconifyStack`. Bringing it
    /// back also brings it to the front.
    pub fn iconify_stack(&mut self, reference: &str, iconic: bool) -> Result<(), XtError> {
        if !self.can_take_events() {
            return Err(XtError::new("A script is still running"));
        }
        let stack = self.stack_ref(reference)?;
        if self.debug_holds_back(stack) {
            return Ok(());
        }
        if self.world.is_iconic(stack) == iconic {
            return Ok(());
        }
        self.world.set_iconic(stack, iconic);
        if iconic {
            self.send_message(stack, "iconifyStack", true)
        } else {
            self.focus_stack(reference)?;
            self.send_message(stack, "unIconifyStack", true)
        }
    }

    /// Move a stack's window, as dragging its title bar does (WIN-5): set
    /// its rect and send it `moveStack`.
    pub fn move_stack(&mut self, reference: &str, rect: &str) -> Result<(), XtError> {
        if !self.can_take_events() {
            return Err(XtError::new("A script is still running"));
        }
        let stack = self.stack_ref(reference)?;
        if self.debug_holds_back(stack) {
            return Ok(());
        }
        self.world.set_prop(stack, "rect", rect)?;
        self.send_message(stack, "moveStack", true)
    }

    fn stack_ref(&self, reference: &str) -> Result<ObjId, XtError> {
        let id = self.world.lookup_ref(reference)?;
        match self.world.get(id).map(|o| o.kind) {
            Some(ObjKind::Stack) => Ok(id),
            _ => Err(XtError::new(format!("{reference} is not a stack"))),
        }
    }

    /// Close the window and send `closeCard`, `closeBackground`, and
    /// `closeStack` to the card it showed (WIN-3, WIN-13).
    fn close_window(&mut self, stack: ObjId) {
        let card = self.world.shown_card(stack).unwrap_or(stack);
        self.world.close(stack);
        // WIN-45: a stack of this file whose destroyStack is true says the
        // file leaves memory once all its stacks are closed.
        let main = self.world.mainstack(stack);
        let mut file = vec![main];
        file.extend(self.world.substacks(main));
        if file.iter().any(|s| self.is_true_prop(*s, "destroystack")) {
            self.to_purge.push(stack);
        }
        let world = &self.world;
        self.topics.forget(|who| world.stack_of(who) == Some(stack));
        // Shown as a menu only until it closes (MNU-28).
        if crate::objects::is_menu_mode(self.world.mode_of(stack)) {
            self.world.set_mode(stack, "toplevel");
        }
        if self.lock_messages {
            return;
        }
        // Frames run last-pushed first. No handler is fine.
        let _ = self.send_message(card, "closeStack", true);
        for background in self.world.backgrounds(card).into_iter().rev() {
            let id = self.world.get(background).map(|o| o.id).unwrap_or_default();
            let id = vec![Value::from(id.to_string())];
            let _ = self.send_message_args(card, "closeBackground", id, true);
        }
        // EVT-29: a background's groups after the card, the others before.
        let (back, front): (Vec<_>, Vec<_>) = self
            .group_messages(card, "closeControl", card)
            .into_iter()
            .rev()
            .partition(|(top, _)| self.kind_is_background(*top));
        for (_, group) in back {
            let _ = self.send_message(group, "closeControl", true);
        }
        let _ = self.send_message(card, "closeCard", true);
        for (_, group) in front {
            let _ = self.send_message(group, "closeControl", true);
        }
    }

    fn kind_is_background(&self, id: ObjId) -> bool {
        self.world
            .get(id)
            .is_some_and(|o| o.kind == ObjKind::Background)
    }

    /// Whether a property of an object is true; false when it can't be read.
    fn is_true_prop(&self, id: ObjId, name: &str) -> bool {
        self.world
            .get_prop(id, name)
            .is_ok_and(|v| v.trim().eq_ignore_ascii_case("true"))
    }

    /// WIN-45, as OXT's Dictionary gives the destroyStack: when a stack
    /// closes and a stack of its file has destroyStack true, the file is
    /// removed from memory, the mainstack and its substacks,
    /// once none of them is open and no handler is running. A stack opened
    /// again meanwhile stays, and so does a file whose stacks are the only
    /// ones in memory. Its file, if it has one, isn't touched.
    fn purge_closed_stacks(&mut self) {
        if !self.frames.is_empty() {
            return;
        }
        let mut mains: Vec<ObjId> = Vec::new();
        for stack in std::mem::take(&mut self.to_purge) {
            if self.world.get(stack).is_none() {
                continue;
            }
            let main = self.world.mainstack(stack);
            if !mains.contains(&main) {
                mains.push(main);
            }
        }
        for main in mains {
            let mut file = vec![main];
            file.extend(self.world.substacks(main));
            if file.iter().any(|s| self.world.open.contains(s)) {
                continue;
            }
            if self.world.stacks.iter().all(|s| file.contains(s)) {
                continue;
            }
            // Deleting a stack in memory leaves the current stack right.
            let _ = self.delete_object(main);
        }
    }

    /// Set a property from outside a script, as a field does when the
    /// person types into it (BKD-2). Same rules as `set the <name> of`.
    pub fn set_property(
        &mut self,
        reference: &str,
        name: &str,
        value: impl Into<Value>,
    ) -> Result<(), XtError> {
        let id = self.world.lookup_ref(reference)?;
        if self.debug_holds_back(id) {
            return Ok(());
        }
        let value = value.into();
        if name.eq_ignore_ascii_case("script") {
            return self.set_script_value(id, &value);
        }
        self.world.set_shown_prop_value(id, name, value)
    }

    /// What a backend should show (BKD-3): the current stack and card, and
    /// the parts on the card, the background's first (they are behind),
    /// then the card's, each in creation order (back to front). Each part is
    /// an array with its `ref`, its `kind`, its `props` (as `the properties
    /// of` gives them), and, for a group, its `parts`.
    /// Add a pack of icons, patterns, and cursors (PIC-1).
    pub fn add_pictures(&mut self, pack: &str) -> Result<(), XtError> {
        // BKD-6: icons come from packs.
        *self.kept_views.get_mut() = Default::default();
        self.pictures.add(pack)
    }

    /// The pseudoFonts (FNT-5): each use with its fonts, or, for the page,
    /// only the uses given some.
    fn pseudo_fonts_view(&self, every: bool) -> Array {
        let mut out = Array::new();
        for name in PSEUDO_FONT_USES {
            let fonts = self.pseudo_fonts.get(name).cloned().unwrap_or_default();
            if every || !fonts.text().is_empty() {
                out.set(name, fonts);
            }
        }
        out
    }

    pub fn view(&self) -> Result<Value, XtError> {
        self.with_pictures_apart(|| self.view_in(&Look::builtin(false)))
    }

    /// The view, with the system's light or dark appearance from the host,
    /// so `system` stacks get the right theme colors (THM-5).
    pub fn view_with(&self, host: &mut dyn Host) -> Result<Value, XtError> {
        let look = look_of(host);
        let mut view = self.with_pictures_apart(|| self.view_in(&look))?;
        // What the person may do, for the backend (ULV-4).
        if let Value::Array(a) = &mut view {
            Rc::make_mut(a).set(
                "userLevel",
                Value::from(self.effective_level(host).to_string()),
            );
        }
        Ok(view)
    }

    fn view_in(&self, dark: &Look) -> Result<Value, XtError> {
        self.check_kept_views(dark);
        // The front stack's card, whichever stack is the default (WIN-14);
        // a palette in front of it doesn't count (WIN-19).
        let front = self.world.top_stack();
        let card = front
            .and_then(|s| self.world.shown_card(s))
            .or(self.world.current_card)
            .ok_or_else(|| XtError::new("There is no current card"))?;
        let stack = self
            .world
            .stack_of(card)
            .ok_or_else(|| XtError::new("There is no current stack"))?;
        let mut view = Array::new();
        view.set("stack", self.view_of(stack, false, dark)?);
        view.set("card", self.view_of(card, false, dark)?);
        // BKD-5: the front card's parts are its window's too, so they are
        // described once; not when that window draws a menubar group apart
        // (MNU-4), as they differ then.
        let windows = self.windows_view(dark)?;
        let parts = match self.menubar_of(stack, card) {
            None => self.window_parts(&windows, stack),
            Some(_) => None,
        };
        view.set(
            "parts",
            match parts {
                Some(parts) => parts,
                None => self.parts_shown(stack, card, None, dark)?,
            },
        );
        view.set("windows", windows);
        // The menus the page shows at its top, as a desktop's menu bar
        // (MNU-16).
        if let Some(group) = self
            .default_menubar
            .filter(|g| self.world.get(*g).is_some())
        {
            let menus = match self.held_menus.get(&None) {
                Some(held) => held.clone(),
                None => self.menus_in(group, dark)?,
            };
            view.set("menubar", menus);
        }
        // FNT-5: the fonts each use stands for, for the page to draw.
        let fonts = self.pseudo_fonts_view(false);
        if !fonts.is_empty() {
            view.set("pseudoFonts", Value::from(fonts));
        }
        // FNT-8
        if let Some(fonts) = self.fonts_view() {
            view.set("fonts", Value::from(fonts));
        }
        // IMG-23: which pictures the page is to read by themselves.
        if let Some(pictures) = self.pictures_given() {
            view.set("pictures", Value::from(pictures));
        }
        // WIN-57
        if let Some(hides) = self.hints.get("hidepalettes") {
            view.set("hidePalettes", Value::from(hides.as_str()));
        }
        // TIP-2: only when a script has set it.
        if let Some(delay) = self.hints.get("tooltipdelay") {
            view.set("toolTipDelay", Value::from(delay.as_str()));
        }
        self.add_cursors(card, &mut view);
        // The backdrop (BDR-1): a layer behind every window, hiding what is
        // behind the program, as "r,g,b". A pattern isn't drawn yet, so it
        // is black.
        if let Some(text) = self
            .hints
            .get("backdrop")
            .filter(|t| !t.eq_ignore_ascii_case("none"))
        {
            let rgb = match crate::color::parse(text) {
                Ok(Some(c)) if text.parse::<i64>().is_err() => {
                    // The engine keeps colors from 0 to 1.
                    let byte = |v: f64| (v * 255.0).round().clamp(0.0, 255.0);
                    format!("{},{},{}", byte(c.r), byte(c.g), byte(c.b))
                }
                _ => "0,0,0".to_string(),
            };
            view.set("backdrop", Value::from(rgb));
            // BDR-2: hidden while another program is in front.
            if self.hints.get("hidebackdrop").is_some_and(|v| v == "true") {
                view.set("hideBackdrop", Value::from("true"));
            }
        }
        // Counts the selections scripts made, so a backend shows each once
        // and never overrides the person's own (SEL-2).
        view.set("selectionSeq", Value::from(self.selection_seq.to_string()));
        // `lock screen` (SCR-1): a backend that draws while a script waits
        // leaves the screen as it was until this is false again.
        view.set("lockScreen", Value::from(bool_text(self.lock_screen > 0)));
        // The last visual effect, for the backend to draw once (VFX-3).
        if let Some((effect, n)) = &self.transition {
            view.set("transition", Value::from(effect.as_str()));
            view.set("transitionSeq", Value::from(n.to_string()));
            if let Some(rect) = &self.transition_rect {
                view.set("transitionRect", Value::from(rect.as_str()));
            }
        }
        Ok(Value::from(view))
    }

    /// The parts in a stack's window of `windows_view`, if it has one.
    fn window_parts(&self, windows: &Value, stack: ObjId) -> Option<Value> {
        let Value::Array(windows) = windows else {
            return None;
        };
        let name = self.world.ref_string(stack)?;
        windows.iter().find_map(|(_, w)| match w {
            Value::Array(w) if w.get("ref")?.text() == name => w.get("parts").cloned(),
            _ => None,
        })
    }

    /// The open stacks as windows, back to front (WIN-6): each with its
    /// `ref`, `mode`, `title` (the stack's label, else its name), `rect`,
    /// whether it is the `top` one, its shown `card`, and that card's
    /// `parts`, as in the rest of the view.
    fn windows_view(&self, dark: &Look) -> Result<Value, XtError> {
        let mut windows = Vec::new();
        for &stack in self.world.open.iter().rev() {
            let Some(card) = self.world.shown_card(stack) else {
                continue;
            };
            let label = self.world.get_prop(stack, "label").unwrap_or_default();
            let title = if label.is_empty() {
                self.world.get_prop(stack, "name").unwrap_or_default()
            } else {
                label
            };
            let mut window = Array::new();
            window.set(
                "ref",
                Value::from(self.world.ref_string(stack).unwrap_or_default()),
            );
            window.set("mode", Value::from(self.world.mode_of(stack)));
            window.set("appearance", Value::from(self.appearance_for(stack, dark)));
            // PRT-19
            let blend = self.world.get_prop(stack, "blendlevel")?;
            if blend != "0" {
                window.set("blendLevel", Value::from(blend));
            }
            window.set("title", Value::from(title));
            window.set(
                "rect",
                Value::from(self.world.get_prop(stack, "rect").unwrap_or_default()),
            );
            let (x, y) = self.world.scroll_of(stack);
            if (x, y) != (0.0, 0.0) {
                window.set("scroll", Value::from(format!("{x},{y}")));
            }
            if self.is_editing(stack) {
                window.set("editing", Value::from("true"));
            }
            // The mouse paints here (PNT-8).
            if self.is_painting(stack) {
                window.set("painting", Value::from(self.tool.clone()));
                if let Some(rect) = self.selection_rect(stack) {
                    window.set("paintSelection", Value::from(rect));
                }
                // The lasso's shape, for marching ants round it (PNT-28).
                if let Some(path) = self.selection_outline(stack) {
                    window.set("paintSelectionPath", Value::from(path));
                }
            }
            // The kind an object tool draws (TL-3).
            if self.is_creating(stack) {
                if let Some(kind) = self.object_tool() {
                    window.set("creating", Value::from(kind));
                    // How the mouse draws it: corner by corner, or freehand
                    // (TL-10).
                    let style = match kind {
                        "graphic" => self.world.template_prop(ObjKind::Graphic, "style"),
                        _ => None,
                    };
                    // PEN-1: `path`, the pen tool, point by point.
                    if let Some(style) =
                        style.filter(|s| matches!(s.as_str(), "polygon" | "curve" | "path"))
                    {
                        window.set("creatingStyle", Value::from(style));
                    }
                }
            }
            // The window the person works in: a palette in front isn't it
            // (WIN-19), so effects and the native app follow the topStack.
            let top = Some(stack) == self.world.top_stack();
            window.set("top", Value::from(if top { "true" } else { "false" }));
            window.set(
                "visible",
                Value::from(self.world.get_prop(stack, "visible").unwrap_or_default()),
            );
            window.set("card", self.view_of(card, false, dark)?);
            // A menu has no frame (MNU-28), only a strip to tear it off by,
            // if it may be (MNU-29).
            let is_menu = crate::objects::is_menu_mode(self.world.mode_of(stack));
            let decorations = match is_menu {
                true => String::new(),
                false => self
                    .world
                    .get_prop(stack, "decorations")
                    .unwrap_or_default(),
            };
            window.set("decorations", Value::from(decorations));
            if self.world.is_fullscreen(stack) {
                window.set("fullscreen", Value::from("true"));
                let mode = self.world.get_prop(stack, "fullscreenmode")?;
                window.set("fullscreenMode", Value::from(mode));
            }
            // WIN-55: the picture whose opaque part is the window's shape.
            let shape = self.world.get_prop(stack, "windowshape")?;
            if let Some(number) = shape.parse::<i64>().ok().filter(|n| *n != 0) {
                let own = self.world.find_by_id(ObjKind::Image, number, Some(stack));
                let image = own.or_else(|| self.image_by_id(card, number));
                let src = image.and_then(|i| Some((self.image_src(i)?, self.rect_of(i)?)));
                if let Some((src, [l, t, r, b])) = src {
                    window.set("shape", Value::from(src));
                    window.set("shapeSize", Value::from(format!("{},{}", r - l, b - t)));
                }
            }
            if is_menu && self.world.get_prop(stack, "tearoff")? == "true" {
                window.set("tearOff", Value::from("true"));
            }
            // How small and large the person may drag it (WIN-20).
            for name in ["minWidth", "minHeight", "maxWidth", "maxHeight"] {
                let v = self.world.get_prop(stack, name).unwrap_or_default();
                window.set(name, Value::from(v));
            }
            window.set(
                "resizable",
                Value::from(self.world.get_prop(stack, "resizable").unwrap_or_default()),
            );
            // Drawn larger or smaller (WIN-32).
            window.set(
                "scaleFactor",
                Value::from(
                    self.world
                        .get_prop(stack, "scalefactor")
                        .unwrap_or_default(),
                ),
            );
            window.set(
                "iconic",
                Value::from(self.world.is_iconic(stack).to_string()),
            );
            // The menubar group is drawn as the window's menubar, not on the
            // card (MNU-4).
            let menubar = self.menubar_of(stack, card);
            let menus = match (self.held_menus.get(&Some(stack)), menubar) {
                // LCK-7
                (Some(held), _) => held.clone(),
                (None, Some(group)) => self.menus_in(group, dark)?,
                (None, None) => Value::from(Array::new()),
            };
            window.set("menubar", menus);
            window.set("parts", self.parts_shown(stack, card, menubar, dark)?);
            // EDT-3: where the group being edited is, for an outline.
            if let Some(rect) = self
                .edited_group_on(stack, card)
                .and_then(|group| self.rect_of(group))
            {
                window.set("editRect", Value::from(rect.map(format_number).join(",")));
            }
            windows.push(Value::from(window));
        }
        Ok(Value::from(Array::from_list(windows)))
    }

    /// The buttons of a menubar group, as views: one menu each.
    fn menus_in(&self, group: ObjId, dark: &Look) -> Result<Value, XtError> {
        let buttons = self
            .world
            .get(group)
            .map(|o| o.children.clone())
            .unwrap_or_default();
        let mut menus = Vec::new();
        for b in buttons {
            if self.world.get(b).map(|o| o.kind) == Some(ObjKind::Button) {
                menus.push(self.view_of(b, false, dark)?);
            }
        }
        Ok(Value::from(Array::from_list(menus)))
    }

    /// The group a stack names as its menubar, found among the parts of the
    /// card it shows and of that card's background.
    /// A group by its name (MNU-35): of the current stack first, then of the
    /// other stacks, in the order they were opened.
    fn group_named(&self, name: &str) -> Option<ObjId> {
        let current = self.world.current_stack;
        let stacks = current.into_iter().chain(self.world.stacks.iter().copied());
        stacks
            .flat_map(|stack| self.world.stack_groups(stack))
            .find(|g| {
                self.world
                    .get_prop(*g, "name")
                    .is_ok_and(|n| n.eq_ignore_ascii_case(name))
            })
    }

    fn menubar_of(&self, stack: ObjId, card: ObjId) -> Option<ObjId> {
        let name = self.world.get_prop(stack, "menubar").ok()?;
        if name.is_empty() {
            return None;
        }
        let backgrounds = self.world.backgrounds(card);
        backgrounds
            .into_iter()
            .chain([card])
            .flat_map(|holder| self.world.children_of_kind(holder, ObjKind::Group))
            .find(|g| {
                self.world
                    .get_prop(*g, "name")
                    .is_ok_and(|n| n.eq_ignore_ascii_case(&name))
            })
    }

    /// The parts on a card, the background's first, as views.
    /// What the host needs to draw an object (SNP-1). A rect is in the card's
    /// coordinates, and only what it shares with the object is drawn, as in
    /// OpenXTalk (observed in OXT-Beyond, 2026-12-19).
    fn snapshot_request(
        &self,
        id: ObjId,
        rect: &str,
        size: &str,
        effects: bool,
        dark: &Look,
    ) -> Result<Value, XtError> {
        let numbers = |text: &str| -> Option<Vec<f64>> {
            text.split(',')
                .map(|n| n.trim().parse::<f64>().ok().filter(|n| n.is_finite()))
                .collect()
        };
        let kind = self.world.get(id).ok_or_else(object_gone)?.kind;
        let mut request = Array::new();
        // A stack is the card it shows; a card is drawn with all its parts.
        let card = match kind {
            ObjKind::Stack => Some(self.world.shown_card(id).ok_or_else(object_gone)?),
            ObjKind::Card => Some(id),
            _ => None,
        };
        let mut region = if let Some(card) = card {
            let stack = self.world.stack_of(card).ok_or_else(object_gone)?;
            let [w, h] = self.stack_size(stack)?;
            request.set("stack", self.view_of(stack, false, dark)?);
            request.set("card", self.view_of(card, false, dark)?);
            request.set("parts", self.parts_on(card, dark)?);
            let side = |s: &str| s.parse::<f64>().unwrap_or(0.0);
            [0.0, 0.0, side(&w), side(&h)]
        } else {
            let part = self.view_of(id, true, dark)?;
            request.set("parts", Value::from(Array::from_list(vec![part])));
            self.rect_of(id)
                .ok_or_else(|| XtError::new("snapshot: that object isn't drawn"))?
        };
        if !rect.trim().is_empty() {
            let given: [f64; 4] =
                numbers(rect)
                    .and_then(|n| n.try_into().ok())
                    .ok_or_else(|| {
                        XtError::new(format!("snapshot: \"{rect}\" is not left,top,right,bottom"))
                    })?;
            region = [
                region[0].max(given[0]),
                region[1].max(given[1]),
                region[2].min(given[2]),
                region[3].min(given[3]),
            ];
        }
        let region = region.map(f64::round);
        let mut to = [region[2] - region[0], region[3] - region[1]];
        if to[0] < 1.0 || to[1] < 1.0 {
            return Err(XtError::new(
                "snapshot: the rectangle is empty, or has nothing of the object in it",
            ));
        }
        if !size.trim().is_empty() {
            to = numbers(size)
                .and_then(|n| <[f64; 2]>::try_from(n).ok())
                .map(|n| n.map(f64::round))
                .filter(|n| n[0] >= 1.0 && n[1] >= 1.0)
                .ok_or_else(|| XtError::new(format!("snapshot: \"{size}\" is not width,height")))?;
        }
        // As many as `crop` allows (IMG-9).
        if to[0] * to[1] > 64_000_000.0 {
            return Err(XtError::new("snapshot: the image is too big to make"));
        }
        let [l, t, r, b] = region;
        request.set("region", Value::from(format!("{l},{t},{r},{b}")));
        request.set("size", Value::from(format!("{},{}", to[0], to[1])));
        request.set("effects", Value::from(bool_text(effects)));
        Ok(Value::from(request))
    }

    fn parts_on(&self, card: ObjId, dark: &Look) -> Result<Value, XtError> {
        self.parts_on_except(card, None, dark)
    }

    /// The parts a window shows: those on its card or, while a group is
    /// edited (EDT-3), only those in the group, as if they were on the card
    /// themselves. So nothing cuts them off at the group's rect or scrolls
    /// them, and each can be reached.
    fn parts_shown(
        &self,
        stack: ObjId,
        card: ObjId,
        menubar: Option<ObjId>,
        dark: &Look,
    ) -> Result<Value, XtError> {
        let Some(group) = self.edited_group_on(stack, card) else {
            return self.parts_on_except(card, menubar, dark);
        };
        let parts = &self.world.get(group).ok_or_else(object_gone)?.children;
        let parts: Result<Vec<Value>, XtError> = parts
            .iter()
            .map(|part| self.view_of(*part, true, dark))
            .collect();
        Ok(Value::from(Array::from_list(parts?)))
    }

    /// The parts on a card, leaving out one (the menubar group).
    fn parts_on_except(
        &self,
        card: ObjId,
        except: Option<ObjId>,
        dark: &Look,
    ) -> Result<Value, XtError> {
        let mut parts = Vec::new();
        let children = |id| {
            self.world
                .get(id)
                .map(|o| o.children.clone())
                .unwrap_or_default()
        };
        for child in children(card) {
            // A background isn't a box of its own: its parts are on the card.
            let background = self.world.get(child).map(|o| o.kind) == Some(ObjKind::Background);
            let shown = if !background {
                vec![child]
            } else if self.world.get_prop(child, "visible")? == "false" || Some(child) == except {
                continue;
            } else {
                children(child)
            };
            for part in shown.into_iter().filter(|p| Some(*p) != except) {
                parts.push(self.view_of(part, true, dark)?);
            }
        }
        Ok(Value::from(Array::from_list(parts)))
    }

    /// An image's picture as a `data:` address (BIN-9), if it holds one.
    fn image_src(&self, image: ObjId) -> Option<String> {
        data_url(self.image_picture(image)?.as_bytes())
    }

    /// The picture a page shows for an image, if it holds one, in a format
    /// browsers draw.
    fn image_picture(&self, image: ObjId) -> Option<Rc<Bytes>> {
        let props = &self.world.get(image)?.props;
        // SVG is shown as it is, so it is sharp on any screen (DRW-3).
        if let Some(svg) = props.get("svgxml") {
            let bytes = crate::svg::compile(svg).ok()?.bytes().into_owned();
            return Some(Rc::new(Bytes::new(bytes)));
        }
        let Some(Value::Data(data)) = props.get("text") else {
            return None;
        };
        // A compiled drawing, as LiveCode's images hold them (DRW-5): kept
        // as its bytes, so `the text` gives them back, and shown as SVG.
        if crate::drawing::is_drawing(data.as_bytes()) {
            let color = self.drawing_color(image);
            let drawn = crate::drawing::to_svg(data.as_bytes(), &color).ok()?;
            return Some(Rc::new(Bytes::new(drawn.svg.into_bytes())));
        }
        if let Some(played) = self.replayed_picture(image, data.as_bytes()) {
            return Some(played);
        }
        if crate::base64::image_type(data.as_bytes()).is_some() {
            return Some(data.clone());
        }
        self.shown_as_png(image, data.as_bytes())
    }

    /// The cursors of the view alone (CUR-1, CUR-6): cheap, for a page that
    /// shows them in the middle of a long script.
    ///
    /// A loop sets the ball thousands of times between two looks, maybe by
    /// whole turns each time, so here it goes on by one from the last look.
    pub fn cursors(&mut self) -> Value {
        if std::mem::take(&mut self.busy_set) {
            self.busy_turn = (self.busy_shown + 1) % 8;
            self.busy_shown = self.busy_turn;
        }
        let mut view = Array::new();
        if let Some(card) = self.world.current_card {
            self.add_cursors(card, &mut view);
        }
        Value::from(view)
    }

    fn add_cursors(&self, card: ObjId, view: &mut Array) {
        for (hint, key) in [("cursor", "cursor"), ("defaultcursor", "defaultCursor")] {
            if let Some(cursor) = self.hints.get(hint).and_then(|c| self.cursor_view(card, c)) {
                view.set(key, cursor);
            }
        }
        if let Some(cursor) = self.tool_cursor(card) {
            view.set("toolCursor", cursor);
        }
    }

    /// What a cursor (CUR-2) is drawn as: its name in small letters, for the
    /// backend's own, or a picture with its hot spot: an image's of the
    /// card's stack, MetaCard's, or an image's of another stack. `None` for
    /// one there isn't.
    fn cursor_view(&self, card: ObjId, cursor: &str) -> Option<Value> {
        let name = cursor.trim().to_lowercase();
        if CURSOR_NAMES.contains(&name.as_str()) {
            return Some(Value::from(name));
        }
        // CUR-5: HyperCard's four cursors had numbers too, apart from its
        // icons' numbers. Here both are image ids, and in a stack from
        // HyperCard an image numbered so is an icon, such as an alert's.
        if self.world.is_from_hypercard(card) {
            let known = [
                ("1", "ibeam"),
                ("2", "cross"),
                ("3", "plus"),
                ("4", "watch"),
            ];
            if let Some((_, known)) = known.iter().find(|(n, _)| *n == name) {
                return Some(Value::from(*known));
            }
        }
        let number: i64 = match name.as_str() {
            "busy" => 16 + self.busy_turn,
            _ => name.parse().ok()?,
        };
        let stack = self.world.stack_of(card);
        let own = self.world.find_by_id(ObjKind::Image, number, stack);
        let own = own.filter(|_| name != "busy");
        let (src, spot) = match (own, self.pictures.get(PictureKind::Cursor, number)) {
            (None, Some(p)) => (data_url(&p.bytes)?, p.spot.clone()),
            _ => {
                let image = own.or_else(|| self.image_by_id(card, number))?;
                let spot = self.world.get_prop(image, "hotspot").ok()?;
                (self.image_src(image)?, spot)
            }
        };
        let mut picture = Array::new();
        picture.set("src", Value::from(src));
        picture.set("hotSpot", Value::from(spot));
        Some(Value::from(picture))
    }

    /// The picture an object's color slot is filled with (PAT-3), and its
    /// width and height: the picture's own, however large its image is
    /// shown, as in OXT-Beyond (observed 2026-12-20).
    fn pattern_tile(&self, id: ObjId, slot: usize) -> Option<(String, f64, f64)> {
        let number = self.world.shown_pattern(id, slot)?;
        // PAT-5: an image of its own stack first, since ids start at 1
        // here, then MetaCard's by number, then the other stacks' images.
        let stack = self.world.stack_of(id);
        let own = self.world.find_by_id(ObjKind::Image, number, stack);
        let pack = self.pictures.get(PictureKind::Pattern, number);
        if let (None, Some(picture)) = (own, pack) {
            let (w, h) = crate::turned::size_in_file(&picture.bytes)?;
            return Some((data_url(&picture.bytes)?, w, h));
        }
        let image = own.or_else(|| self.image_by_id(id, number))?;
        let src = self.image_src(image)?;
        let own = match self.world.get(image)?.props.get("text") {
            Some(Value::Data(data)) => crate::turned::size_in_file(data.as_bytes()),
            _ => None,
        };
        let (w, h) = own.or_else(|| {
            let [l, t, r, b] = self.rect_of(image)?;
            Some((r - l, b - t))
        })?;
        (w >= 1.0 && h >= 1.0).then_some((src, w, h))
    }

    /// What a drawing's "current colour" paint draws with (DRW-5): the
    /// image's background color, its own or inherited, fully opaque; gray
    /// 192 when nothing sets one, as LiveCode draws it.
    fn drawing_color(&self, image: ObjId) -> String {
        let set = self
            .world
            .inherited_color(image, "backcolor")
            .ok()
            .flatten();
        let color = set.and_then(|c| crate::color::parse(&c).ok().flatten());
        match color {
            Some(c) => c.to_hex().chars().take(7).collect(),
            None => "#C0C0C0".to_string(),
        }
    }

    /// The backend drew an image's SVG as a PNG (DRW-4): its pixels become
    /// the image's text. `src` and the size are what it drew; if the image has
    /// changed since, this is out of date, and it will be asked again.
    pub fn set_pixels(
        &mut self,
        reference: &str,
        src: &str,
        (width, height): (f64, f64),
        png: Vec<u8>,
    ) -> Result<(), XtError> {
        let id = self.world.lookup_ref(reference)?;
        // A turned image's SVG is drawn as it is before it is turned (IMG-19).
        let same_size = match self.world.turn_of(id) {
            Some(turn) => turn.size == (width, height),
            None => self
                .rect_of(id)
                .is_some_and(|[l, t, r, b]| (r - l, b - t) == (width, height)),
        };
        if same_size && self.world.needs_pixels(id) && self.image_src(id).as_deref() == Some(src) {
            if let Some(obj) = self.world.get_mut(id) {
                obj.props.insert("text".to_string(), Value::from(png));
            }
        }
        Ok(())
    }

    /// The image with id `n` for an icon of `owner` (ICN-1): in the
    /// owner's own stack first, then in the other stacks, as LiveCode
    /// looks icons up (as remembered).
    fn image_by_id(&self, owner: ObjId, n: i64) -> Option<ObjId> {
        self.stacks_from(owner)
            .find_map(|stack| self.world.find_by_id(ObjKind::Image, n, Some(stack)))
    }

    /// BTN-25: an icon given by an image's name is that image's id, and 0
    /// when there is none, as OXT-Beyond keeps it. `None` if this isn't an
    /// icon set by a name.
    fn icon_by_name(&self, button: ObjId, prop: &str, value: &str) -> Option<String> {
        let name = value.trim();
        let by_name = !name.is_empty() && name.parse::<f64>().is_err();
        let is_icon =
            crate::objects::ICONS.contains(&crate::objects::canonical_prop(prop).as_str());
        let is_button = || self.world.get(button).map(|o| o.kind) == Some(ObjKind::Button);
        if !by_name || !is_icon || !is_button() {
            return None;
        }
        let image = self.image_by_name(button, name);
        let id = image.and_then(|i| self.world.get(i)).map_or(0, |o| o.id);
        Some(id.to_string())
    }

    /// The first image of this name, looked for in the same order (IMG-8).
    fn image_by_name(&self, owner: ObjId, name: &str) -> Option<ObjId> {
        // A row of a data grid may set hundreds of icons by name, so the
        // images are looked for once, until an image or what is where
        // changes (`wide`), or the order of the stacks.
        let mut index = self.image_names.borrow_mut();
        if index.wide != self.world.wide || index.stacks != self.world.stacks {
            *index = ImageNames {
                wide: self.world.wide,
                stacks: self.world.stacks.clone(),
                found: HashMap::new(),
            };
        }
        let mut of_stack = |stack: ObjId| -> Option<ObjId> {
            let names = index.found.entry(stack).or_insert_with(|| {
                let mut names = HashMap::new();
                self.name_images(stack, &mut names);
                names
            });
            names.get(&name.to_ascii_lowercase()).copied()
        };
        self.stacks_from(owner).find_map(&mut of_stack)
    }

    /// The images in an object by name, the first of each.
    fn name_images(&self, holder: ObjId, names: &mut HashMap<String, ObjId>) {
        let children = self.world.get(holder).map(|o| o.children.as_slice());
        for &id in children.unwrap_or_default() {
            if self.world.get(id).is_some_and(|o| o.kind == ObjKind::Image) {
                let own = self.world.get_prop(id, "name").unwrap_or_default();
                names.entry(own.to_ascii_lowercase()).or_insert(id);
            }
            self.name_images(id, names);
        }
    }

    /// Every stack in memory, in the order OXT's Dictionary gives for icons
    /// (ICN-3): the object's own, its mainstack, that one's substacks, then
    /// the others. A stack may come twice, which finds nothing new.
    fn stacks_from(&self, owner: ObjId) -> impl Iterator<Item = ObjId> + '_ {
        let home = self.world.stack_of(owner);
        let main = home.map(|s| self.world.mainstack(s));
        let family = main.map(|m| self.world.substacks(m)).unwrap_or_default();
        home.into_iter()
            .chain(main)
            .chain(family)
            .chain(self.world.stacks.iter().copied())
    }

    /// A picture pack's pictures for scripts (PIC-3): `xtPackNumbers(kind)`
    /// is the numbers of its icons, patterns, cursors, or brushes, one a
    /// line, and `xtPackPicture(kind, number)` is one's file, empty if there
    /// is none. `xtPackName(kind, number)` is a HyperCard icon's name (HCI-3).
    fn pack_function(&self, name: &str, args: &[Value]) -> Result<Option<Value>, XtError> {
        let one = name.eq_ignore_ascii_case("xtPackPicture");
        let named = name.eq_ignore_ascii_case("xtPackName");
        // `xtIsLineArt(picture)` (TWO-3): is it only pure black and white?
        if name.eq_ignore_ascii_case("xtIsLineArt") {
            let picture = args.first().map(|a| a.bytes().into_owned());
            let is = picture.is_some_and(|p| self.is_line_art(&p));
            return Ok(Some(Value::from(is.to_string())));
        }
        if !one && !named && !name.eq_ignore_ascii_case("xtPackNumbers") {
            return Ok(None);
        }
        let word = args.first().map(|a| a.text().to_lowercase());
        let kind = match word.as_deref().unwrap_or("") {
            "icon" => PictureKind::Icon,
            "pattern" => PictureKind::Pattern,
            "cursor" => PictureKind::Cursor,
            "brush" => PictureKind::Brush,
            "hypercard" => PictureKind::HyperCard,
            _ => {
                return Err(XtError::new(format!(
                    "{name} needs icon, pattern, cursor, brush, or hypercard"
                )))
            }
        };
        if !one && !named {
            let numbers: Vec<String> = self
                .pictures
                .numbers(kind)
                .iter()
                .map(|n| n.to_string())
                .collect();
            return Ok(Some(Value::from(numbers.join("\n"))));
        }
        let number = args.get(1).and_then(|n| n.text().trim().parse().ok());
        let picture = number.and_then(|n| self.pictures.get(kind, n));
        if named {
            // Only those have names; the others keep a hot spot there.
            let own = picture.filter(|_| kind == PictureKind::HyperCard);
            return Ok(Some(Value::from(own.map_or("", |p| p.spot.as_str()))));
        }
        Ok(Some(picture.map_or_else(Value::default, |p| {
            Value::Data(Rc::new(Bytes::new(p.bytes.clone())))
        })))
    }

    /// The snippets in use (IDE-9): the person's, then the standard ones.
    fn all_snippets(&self) -> String {
        let standard = crate::completion::STANDARD_SNIPPETS.trim_end();
        match self.snippets.as_str() {
            "" => standard.to_string(),
            own => format!("{own}\n{standard}"),
        }
    }

    /// What can complete the word before the caret in a field that holds a
    /// script (IDE-9): `caret` counts characters of `script`, the text as
    /// typed so far. Given a snippet's name, only that snippet. Nothing for
    /// a field with no `xtCompleteFor`. Runs nothing.
    pub fn complete(
        &self,
        reference: &str,
        script: &str,
        caret: usize,
        snippet: &str,
    ) -> Result<crate::completion::Offer, XtError> {
        use crate::completion;
        let field = self.world.lookup_ref(reference)?;
        let kind = self.world.get_prop(field, "xtcompletefor")?;
        let mut offer = completion::Offer {
            from: caret,
            choices: Vec::new(),
        };
        if kind.is_empty() {
            return Ok(offer);
        }
        let snippets = completion::snippets_for(&self.all_snippets(), &kind);
        if !snippet.is_empty() {
            offer
                .choices
                .extend(completion::snippet_named(script, caret, &snippets, snippet));
            return Ok(offer);
        }
        let others = self.world.get_prop(field, "xtcompletiontext")?;
        Ok(completion::offer(script, caret, &others, &snippets))
    }

    /// An object as the backend draws it; a control that hasn't changed as it
    /// was described before (BKD-6).
    fn view_of(&self, id: ObjId, with_parts: bool, dark: &Look) -> Result<Value, XtError> {
        self.kept_view(id, dark, || self.new_view_of(id, with_parts, dark))
    }

    fn new_view_of(&self, id: ObjId, with_parts: bool, dark: &Look) -> Result<Value, XtError> {
        let obj = self.world.get(id).ok_or_else(object_gone)?;
        let mut item = Array::new();
        item.set(
            "ref",
            Value::from(self.world.ref_string(id).unwrap_or_default()),
        );
        item.set("kind", Value::from(kind_name(obj.kind)));
        // A scripted kind's name (PRT-2): `player`, `browser`, `counter`.
        if let Some(part) = &obj.part {
            item.set("part", Value::from(part.to_lowercase()));
        }
        // The selected range of a field, in characters from 0 (SEL-2).
        if let Some((field, a, b)) = self.selection {
            if field == id {
                item.set("selection", Value::from(format!("{a},{b}")));
            }
        }
        // Where a script scrolled a field to (SCL-2).
        if let Some((x, y, n)) = self.world.scrolled_by_script(id) {
            item.set("scroll", Value::from(format!("{x},{y},{n}")));
        }
        // EVT-21: grabbed, so the backend moves it with the pointer.
        if self.grabbed == Some(id) {
            item.set("grabbed", Value::from("true"));
        }
        // Selected as an object (SEL-8): the backend draws its outline.
        if self.world.selected.contains(&id) {
            item.set("selected", Value::from("true"));
        }
        // It works as in Browse while its stack is edited (EDM-3).
        if self.tool == "pointer tool" && self.cant_select(id) {
            item.set("browse", Value::from("true"));
        }
        let mut props = self.world.properties(id)?;
        // BKD-9: a script's custom property sets say nothing of how it looks,
        // and may be large: a stack's fonts (FNT-10), a grid's data.
        for set in self.world.prop_sets(id) {
            props.remove(&set.to_lowercase());
        }
        // EFF-7: the page draws with the text font and size the object uses:
        // its own, else the nearest set along its groups, card, and stack,
        // as `the effective textFont` gives them, so a button in a Courier
        // 18 stack is drawn in Courier 18. Resolved here, so no backend
        // repeats the rule (as the colors, THM-5).
        for key in ["textfont", "textsize"] {
            if let Some(v) = self.world.inherited_text(id, key) {
                props.set(key, Value::from(v));
            }
        }
        // With nothing set, a button's or field's text is 12 points, its
        // effective textSize, as it was drawn when that was their default;
        // the page's own 13 is for the other kinds.
        if matches!(obj.kind, ObjKind::Button | ObjKind::Field)
            && self.world.inherited_text(id, "textsize").is_none()
        {
            props.set("textsize", Value::from("12"));
        }
        // SCB-5: with a letter before it, as `0.0` in the view's JSON would
        // be the number 0 (JSN-2).
        if obj.kind == ObjKind::Scrollbar {
            if let Some(format) = props.get("numberformat").filter(|f| !f.text().is_empty()) {
                item.set("valueFormat", Value::from(format!("f{}", format.text())));
            }
        }
        // A default button in a HyperCard stack (HCAddressing true, as the
        // HyperCard importer sets it) is drawn with HyperCard's ring rather
        // than the accent fill (BTN-6, maintainer 2026-12-11).
        if obj.kind == ObjKind::Button && self.world.hc_addressing(id) {
            item.set("hcLook", Value::from("true"));
        }
        // An image's picture goes to the backend as a `data:` address, not
        // as bytes in the view (BIN-9), or apart from it (IMG-23).
        if obj.kind == ObjKind::Image {
            let picture = self.image_picture(id);
            let colored = picture
                .as_ref()
                .and_then(|p| self.in_colors_of(id, id, p, dark));
            if let Some(src) = colored
                .as_ref()
                .or(picture.as_ref())
                .and_then(|p| self.picture_address(p))
            {
                item.set("src", Value::from(src));
            }
            if self.world.needs_pixels(id) {
                item.set("draw", Value::from("true"));
                // Its pixels are its own, not the colors it shows in (TWO-2).
                if let Some(own) = picture.filter(|_| colored.is_some()) {
                    if let Some(src) = self.picture_address(&own) {
                        item.set("drawSrc", Value::from(src));
                    }
                }
            }
            // How its picture is turned in its rect (IMG-19).
            if let Some(turn) = self.world.turn_of(id) {
                item.set("turn", Value::from(turn.text()));
            }
            props.remove("text");
            props.remove("svgxml");
        }
        // MED-10: where a file named by a relative path may be.
        let player = matches!(obj.part.as_deref(), Some(p) if p.eq_ignore_ascii_case("player"));
        if player || (obj.kind == ObjKind::Image && item.get("src").is_none()) {
            let file = props.get("filename").map(|v| v.text().to_string());
            let paths = self.linked_paths(id, file.as_deref().unwrap_or_default());
            if !paths.is_empty() {
                item.set("filePaths", Value::from(paths.join("\n")));
            }
        }
        // SCH-2: the box around a search field's icon. A path that can't be
        // read has none, so no icon is drawn.
        if obj.kind == ObjKind::Button {
            let d = props.get("iconpath").map(|v| v.text().to_string());
            let commands = d.and_then(|d| crate::path::parse(&d).ok());
            if let Some(b) = commands.as_deref().and_then(crate::path::path_box) {
                item.set("pathBox", Value::from(b.map(format_number).join(",")));
            }
        }
        // A graphic's SVG path (GRC-3): the box around it, in its own
        // numbers, which the backend stretches to fill the rect.
        if obj.kind == ObjKind::Graphic {
            let d = props.get("svgpath").map(|v| v.text().to_string());
            let commands = d.and_then(|d| crate::path::parse(&d).ok());
            // Turned as the backend draws it (GRC-9).
            let flipped = props.get("flipped").is_some_and(|v| v.text() == "true");
            let angle = props
                .get("angle")
                .and_then(|v| v.text().trim().parse::<f64>().ok())
                .unwrap_or(0.0);
            let turned = |c: &[crate::path::Command]| crate::path::turned_box(c, flipped, angle);
            if let Some(b) = commands.as_deref().and_then(turned) {
                item.set("pathBox", Value::from(b.map(format_number).join(",")));
            }
            // Its handles (GRC-6), on the card: one line each, "x,y,point"
            // or "x,y,control,joined handles", counted from 1.
            let mode = props.get("editmode").map(|v| v.text().to_lowercase());
            if mode.as_deref() == Some("polygon") {
                let lines = edit::handle_lines(&self.path_handles(id));
                if !lines.is_empty() {
                    item.set("pathHandles", Value::from(lines));
                }
            }
        }
        // A button's icons (ICN-1): each one's picture, found by image id.
        if obj.kind == ObjKind::Button {
            let mut icons = Array::new();
            for prop in crate::objects::ICONS {
                let n = self.world.get_prop(id, prop)?;
                let n = n.trim().parse::<i64>().ok().filter(|n| *n != 0);
                // HCI-4: a HyperCard stack's 1 is the note alert, unless it
                // has an icon 1 itself; another stack's image 1 is a cursor.
                let system = n.and_then(crate::pictures::system_icon);
                let system = system.filter(|_| self.world.is_from_hypercard(id));
                let image = n.and_then(|n| self.image_by_id(id, n));
                let image = image.filter(|i| system.is_none() || self.world.is_from_hypercard(*i));
                // An image in a stack first, then a picture pack's (ICN-2).
                let src = system.or(n).and_then(|n| match image {
                    Some(image) => {
                        let own = self.image_picture(image)?;
                        // In the button's colors, not the image's (TWO-1).
                        let colored = self.in_colors_of(id, image, &own, dark);
                        self.picture_address(&colored.unwrap_or(own))
                    }
                    None => data_url(&self.pictures.get(PictureKind::Icon, n)?.bytes),
                });
                if let Some(src) = src {
                    icons.set(prop, Value::from(src));
                }
            }
            // BTN-19: said only when it changes what is drawn.
            if icons.get("visitedicon").is_some() && self.world.get_prop(id, "visited")? == "true" {
                item.set("visited", Value::from("true"));
            }
            if !icons.is_empty() {
                item.set("icons", Value::from(icons));
            }
        }
        // A styled field's runs (STY-8): each its text and its style, with
        // colors as #RRGGBB[AA] so no color name reaches the backend.
        if obj.kind == ObjKind::Field && !obj.styles.is_plain() {
            let text = self.world.get_prop(id, "text")?;
            let mut chars = text.chars();
            let mut runs = Array::new();
            for (n, (len, style)) in obj.styles.pieces(text.chars().count()).iter().enumerate() {
                let piece: String = chars.by_ref().take(*len).collect();
                let mut s = Array::new();
                // STY-22: nothing to draw.
                for (key, value) in style.iter().filter(|s| s.0 != "metadata") {
                    let value = if key == "forecolor" || key == "backcolor" {
                        match crate::color::parse(value) {
                            Ok(Some(c)) => c.to_hex(),
                            _ => continue,
                        }
                    } else {
                        value.clone()
                    };
                    s.set(key, Value::from(value));
                }
                let mut run = Array::new();
                run.set("text", Value::from(piece));
                run.set("style", Value::from(s));
                runs.set(&(n + 1).to_string(), Value::from(run));
            }
            item.set("runs", Value::from(runs));
            // Its lines' settings (PAR-5), by line number, those that set any.
            let mut lines = Array::new();
            let marks = crate::styles::list_marks(&obj.styles.lines);
            for (n, settings) in obj.styles.lines.iter().enumerate() {
                if settings.keys().any(|k| k != crate::styles::LINE_METADATA) {
                    let mut s = Array::new();
                    // Its bullet or number (PAR-9), empty for `skip`.
                    if let Some(Some(mark)) = marks.get(n) {
                        s.set("marker", Value::from(mark.text.clone()));
                    }
                    let drawn = |s: &(&String, &String)| s.0 != crate::styles::LINE_METADATA;
                    for (key, value) in settings.iter().filter(drawn) {
                        let color =
                            matches!(key.as_str(), "bordercolor" | crate::styles::LINE_COLOR);
                        let value = match crate::color::parse(value) {
                            Ok(Some(c)) if color => c.to_hex(),
                            _ => value.clone(),
                        };
                        s.set(key, Value::from(value));
                    }
                    lines.set(&(n + 1).to_string(), Value::from(s));
                }
            }
            if !lines.is_empty() {
                item.set("lines", Value::from(lines));
            }
        }
        // A field that shows a script (IDE-8): the color of each kind of
        // word, for its stack's look. The backend asks `script_words` which
        // word is which, again as the person types.
        if obj.kind == ObjKind::Field && self.world.get_prop(id, "xtcolorscript")? == "true" {
            let is_dark = self.appearance_for(id, dark) == "dark";
            let own = match self.world.stack_of(id) {
                Some(stack) => self.world.get_prop(stack, "xtscriptcolors")?,
                None => String::new(),
            };
            let text = if own.is_empty() {
                &self.script_colors
            } else {
                &own
            };
            let mut colors = Array::new();
            for (kind, color) in crate::script_colors::ColorSet::parse(text)?.colors(is_dark) {
                colors.set(kind, Value::from(color.to_string()));
            }
            item.set("scriptColors", Value::from(colors));
        }
        item.set("props", Value::from(props));
        // The colors to draw with, resolved here so no backend repeats the
        // rules (THM-5): inherited or from the theme, as #RRGGBB[AA], and
        // whether the object looks light or dark.
        if crate::objects::has_colors(obj.kind) {
            item.set("colors", Value::from(self.colors_of(id, dark)?));
            item.set("appearance", Value::from(self.appearance_for(id, dark)));
            // STY-10: a card's link colors, its stack's own or the global
            // ones, as #RRGGBB, and whether links are underlined. The
            // defaults are for a light card: a dark one, where dark blue
            // can't be read, has lighter ones unless someone set a color.
            if obj.kind == ObjKind::Card {
                let stack = self.world.stack_of(id);
                let is_dark = self.appearance_for(id, dark) == "dark";
                let default = |name: &str| match name {
                    "linkcolor" if is_dark => "#7db0ff",
                    "linkhilitecolor" if is_dark => "#ff8a80",
                    "linkvisitedcolor" if is_dark => "#c9a6f5",
                    _ => paint_setting(name).map_or("", |s| s.1),
                };
                let pick = |name: &str| -> String {
                    let own = stack
                        .and_then(|s| self.world.get_prop(s, name).ok())
                        .filter(|v| !v.trim().is_empty());
                    own.or_else(|| self.hints.get(name).cloned())
                        .unwrap_or_else(|| default(name).to_string())
                };
                let mut links = Array::new();
                for (name, key) in [
                    ("linkcolor", "color"),
                    ("linkhilitecolor", "hilite"),
                    ("linkvisitedcolor", "visited"),
                ] {
                    let hex = crate::color::parse(&pick(name))
                        .ok()
                        .flatten()
                        .map(|c| c.to_hex())
                        .unwrap_or_default();
                    links.set(key, Value::from(hex));
                }
                links.set("underline", Value::from(pick("underlinelinks")));
                item.set("links", Value::from(links));
            }
            // PAT-3: the pictures of the patterns that are drawn; the edges',
            // the shadow's, and the focus ring's only on controls that have
            // them (PAT-6).
            let mut patterns = Array::new();
            let edged = matches!(
                obj.kind,
                ObjKind::Button | ObjKind::Field | ObjKind::Group | ObjKind::Graphic
            );
            for slot in 0..if edged { 8 } else { 3 } {
                if let Some((src, w, h)) = self.pattern_tile(id, slot) {
                    let mut tile = Array::new();
                    tile.set("src", Value::from(src));
                    tile.set("width", Value::from(format_number(w)));
                    tile.set("height", Value::from(format_number(h)));
                    patterns.set(crate::objects::PATTERN_PROPS[slot], Value::from(tile));
                }
            }
            if !patterns.is_empty() {
                item.set("patterns", Value::from(patterns));
            }
        }
        // A menu button's items, parsed once here for every backend (MNU-1).
        if obj.kind == ObjKind::Button
            && self
                .world
                .get_prop(id, "style")?
                .eq_ignore_ascii_case("menu")
        {
            item.set("menu", menu_view(&self.world.get_prop(id, "text")?));
        }
        if with_parts && obj.kind == ObjKind::Group {
            let mut parts = Vec::new();
            for &child in &obj.children {
                parts.push(self.view_of(child, true, dark)?);
            }
            item.set("parts", Value::from(Array::from_list(parts)));
        }
        Ok(Value::from(item))
    }

    /// The stacks, cards, and controls as an indented list. The current stack
    /// and card are marked with a star.
    pub fn describe_objects(&self) -> String {
        let mut out = String::new();
        for &stack in &self.world.stacks {
            self.describe_object(stack, 0, &mut out);
        }
        out
    }

    fn describe_object(&self, id: ObjId, depth: usize, out: &mut String) {
        let Some(obj) = self.world.get(id) else {
            return;
        };
        let current = Some(id) == self.world.current_stack || Some(id) == self.world.current_card;
        let name = obj
            .props
            .get("name")
            .map(|v| v.text().to_string())
            .unwrap_or_default();
        out.push_str(&format!(
            "{}{} id {} \"{}\"{}\n",
            "  ".repeat(depth),
            kind_name(obj.kind),
            obj.id,
            name,
            if current { " *" } else { "" }
        ));
        for &child in &obj.children {
            self.describe_object(child, depth + 1, out);
        }
    }

    /// After a call: if it started a handler (a frame above `depth`), note
    /// which of its reference parameters (`@p`) give their value back to
    /// which of the caller's variables (HND-16).
    fn note_references(&mut self, depth: usize, refs: &[Option<String>]) {
        if self.frames.len() != depth + 1 {
            return;
        }
        let frame = self.frame_mut();
        let params = frame.handler.params.clone();
        for (param, var) in params.iter().zip(refs) {
            if let (Some(name), Some(var)) = (param.strip_prefix('@'), var) {
                frame.copy_back.push((name.to_lowercase(), var.clone()));
            }
        }
    }

    /// `return x for value|error` (HND-18), as OpenXTalk's dictionary has
    /// it. For error: `the result` is x; a function gives empty, a command
    /// empties the caller's `it`. For value: `the result` is empty; a
    /// function gives x, a command puts x into the caller's `it`.
    fn do_return_for(&mut self, error: bool) -> Result<(), XtError> {
        let value = self.pop_value()?;
        let wants_value = self.frames.last().is_some_and(|f| f.wants_value);
        let (given, result) = if error {
            (Value::default(), value)
        } else {
            (value, Value::default())
        };
        self.push(given.clone());
        self.do_return()?;
        if !wants_value && !self.frames.is_empty() {
            self.write_var("it", given);
        }
        self.result = result;
        Ok(())
    }

    fn do_return(&mut self) -> Result<(), XtError> {
        let value = self.pop_value()?;
        let mut finished = match self.pop_frame() {
            Some(f) => f,
            None => return Ok(()),
        };
        // Reference parameters give their values back (HND-16).
        if !self.frames.is_empty() {
            for (param, var) in std::mem::take(&mut finished.copy_back) {
                let v = finished.locals.get(&param).cloned().unwrap_or_default();
                self.write_var(&var, v);
            }
        }
        if finished.is_main {
            self.main_locals = finished.locals;
        }
        // WID-4: a stand-in's state, for the save that sent OnSave.
        if let (Some(obj), Some((_, states))) =
            (finished.saves_state, self.stand_in_states.as_mut())
        {
            states.insert(obj, value.clone());
        }
        match (self.frames.last_mut(), finished.result_before) {
            // Sent by the engine (WID-2): the result as it was.
            (_, Some(before)) => self.result = before,
            (Some(caller), None) if finished.wants_value => caller.stack.push(value),
            (Some(_), None) => self.result = value,
            (None, None) => {}
        }
        Ok(())
    }

    /// The statements given to `do` or `debugDo`, ready to run.
    fn do_handler(&self, text: &str) -> Result<Handler, XtError> {
        let script = parse_script_with(text, &self.part_names()).map_err(|e| {
            XtError::new(format!(
                "The script given to do has an error: {}",
                e.message
            ))
        })?;
        if !script.handlers.is_empty() || !script.parts.is_empty() {
            return Err(XtError::new(
                "do can run statements, but can't define handlers",
            ));
        }
        Ok(compile_handler("<do>", &[], &script.main))
    }

    /// Run code from `do` or `value` as a frame that borrows the current
    /// frame's variables, `me`, `the target`, and parameters (DO-1, DO-2).
    fn push_borrowing_frame(&mut self, handler: Handler, wants_value: bool) -> Result<(), XtError> {
        let lender = self.frames.len().saturating_sub(1);
        self.push_frame_borrowing_from(lender, handler, wants_value)
    }

    fn push_frame_borrowing_from(
        &mut self,
        lender: usize,
        handler: Handler,
        wants_value: bool,
    ) -> Result<(), XtError> {
        if self.frames.len() >= self.max_depth {
            return Err(XtError::new(
                "Too many nested handler calls. Is do calling itself forever?",
            ));
        }
        let caller = &mut self.frames[lender];
        let locals = std::mem::take(&mut caller.locals);
        let globals = std::mem::take(&mut caller.globals);
        let (me, target, args) = (caller.me, caller.target, caller.args.clone());
        let part = caller.part.clone();
        let script_of = caller.script_of;
        let (number_format, text_rules) = (caller.number_format.clone(), caller.text_rules);
        let delims = caller.delims.clone();
        let mut frame = Frame::new(Rc::new(handler), false, wants_value, locals);
        frame.globals = globals;
        frame.me = me;
        frame.part = part;
        frame.script_of = script_of;
        frame.target = target;
        frame.args = args;
        frame.borrows = true;
        frame.lender = lender;
        frame.number_format = number_format;
        frame.text_rules = text_rules;
        frame.delims = delims;
        self.frames.push(frame);
        Ok(())
    }

    /// Run the handlers above `depth` with this stack as the default, and go
    /// back to the one before when they end (WIN-14).
    fn run_in_stack(&mut self, stack: Option<ObjId>, depth: usize) {
        let (Some(stack), Some(before)) = (stack, self.world.current_stack) else {
            return;
        };
        let shows = self.world.shows;
        if stack != before && self.frames.len() > depth {
            self.frame_mut().default_before = Some((before, shows));
            self.world.set_default(stack);
        }
    }

    /// `send_message_args`, with the target's stack as the default, as a
    /// script's own `send` and `dispatch` do (WIN-14).
    fn send_in_stack(
        &mut self,
        target: ObjId,
        name: &str,
        args: Vec<Value>,
        quiet: bool,
    ) -> Result<(), XtError> {
        let depth = self.frames.len();
        self.send_message_args(target, name, args, quiet)?;
        self.run_in_stack(self.world.stack_of(target), depth);
        Ok(())
    }

    /// A message sent `in` some time, now that it is due.
    fn send_timer(&mut self, timer: Timer) -> Result<(), XtError> {
        match &timer.text {
            Some(text) => self.send_or_run(timer.target, &timer.message, timer.args, text),
            None => self.send_in_stack(timer.target, &timer.message, timer.args, false),
        }
    }

    /// A script's `send`. HND-32: a message nothing handles may be a
    /// statement (`send "get note(5)" to button 1`, `send "go next" to
    /// this card`): it runs as one, with the target as `me`, so it finds
    /// the functions of the target's own script.
    fn send_or_run(
        &mut self,
        target: ObjId,
        name: &str,
        args: Vec<Value>,
        text: &str,
    ) -> Result<(), XtError> {
        if !is_system_message(name) && self.find_handler(target, name, None).is_none() {
            // What isn't a statement either gets the usual error, below.
            if let Ok(script) = parse_script_with(text, &self.part_names()) {
                // A bare name would be this very message again, and as a call
                // from the target it would find a private handler (HND-19).
                let calls = |s: &Stmt| matches!(s.kind, StmtKind::Call { .. });
                if script.handlers.is_empty()
                    && script.parts.is_empty()
                    && !script.main.iter().any(calls)
                {
                    let depth = self.frames.len();
                    let handler = Rc::new(compile_handler("<send>", &[], &script.main));
                    self.push_handler_frame(
                        handler,
                        Vec::new(),
                        Some(target),
                        Some(target),
                        false,
                    )?;
                    self.run_in_stack(self.world.stack_of(target), depth);
                    return Ok(());
                }
            }
        }
        self.send_in_stack(target, name, args, false)
    }

    /// Remove the top frame. A frame from `do` or `value` first gives the
    /// variables it borrowed back to the frame below, whichever way it ends.
    fn pop_frame(&mut self) -> Option<Frame> {
        let mut frame = self.frames.pop()?;
        let marking = frame.marking.take();
        self.end_marking(marking);
        // If the handler went to a card, that stays (observed in OpenXTalk).
        if let Some((stack, shows)) = frame.default_before {
            if self.world.shows == shows && self.world.get(stack).is_some() {
                self.world.set_default(stack);
            }
        }
        if frame.borrows {
            if let Some(below) = self.frames.get_mut(frame.lender) {
                below.locals = std::mem::take(&mut frame.locals);
                below.globals = std::mem::take(&mut frame.globals);
                below.number_format = frame.number_format.clone();
                below.text_rules = frame.text_rules;
                below.delims = std::mem::take(&mut frame.delims);
            }
        }
        Some(frame)
    }

    /// `the effective rect` (WIN-16): a stack's with its window's title bar
    /// and edges, which whatever draws the window knows; any other object's
    /// is its rect.
    fn effective_rect(
        &self,
        id: ObjId,
        prop: &str,
        host: &mut dyn Host,
    ) -> Result<String, XtError> {
        let rect = self.world.shown_prop_value(id, "rect")?.text().to_string();
        let is_stack = self.world.get(id).map(|o| o.kind) == Some(ObjKind::Stack);
        let frame = is_stack
            .then(|| self.world.ref_string(id))
            .flatten()
            .and_then(|r| host.host_info(&format!("frame.{r}")))
            .unwrap_or_default();
        Ok(crate::objects::framed_rect(&rect, &frame, prop))
    }

    /// The color an object actually uses (THM-1, THM-2): the nearest one
    /// set along its color chain, else its theme color: the color of the
    /// role this property plays for this kind, in light or dark.
    fn effective_color(
        &self,
        id: ObjId,
        prop: &str,
        host: &mut dyn Host,
    ) -> Result<String, XtError> {
        // THM-7 (maintainer, 2026-12-23): a color the object or an owner
        // set keeps the form it was set in (`red` stays `red`), as in
        // OXT-Beyond; a theme color, which nobody set, reads as `r,g,b`
        // there, so scripts that take `item 1 of` it keep working. The
        // page still gets `#RRGGBB[AA]` (THM-5, `color_for`).
        if let Some(set) = self.world.inherited_color(id, prop)? {
            return Ok(set);
        }
        let theme = self.color_for(id, prop, &look_of(host))?;
        Ok(match crate::color::parse(&theme)? {
            Some(c) => c.to_rgb_text(),
            None => theme,
        })
    }

    /// The colors an object is drawn with, as #RRGGBB[AA] (THM-5).
    fn colors_of(&self, id: ObjId, look: &Look) -> Result<Array, XtError> {
        let mut colors = Array::new();
        for prop in crate::objects::COLOR_PROPS {
            let text = self.color_for(id, prop, look)?;
            let hex = crate::color::parse(&text)?
                .map(|c| c.to_hex())
                .unwrap_or_default();
            colors.set(prop, Value::from(hex));
        }
        Ok(colors)
    }

    /// `effective_color`, given whether the system is dark.
    fn color_for(&self, id: ObjId, prop: &str, look: &Look) -> Result<String, XtError> {
        if let Some(set) = self.world.inherited_color(id, prop)? {
            return Ok(set);
        }
        let kind = self.world.get(id).map(|o| o.kind).ok_or_else(object_gone)?;
        let canonical = crate::objects::canonical_prop(&prop.to_lowercase());
        let role = crate::theme::role_for(kind, &canonical);
        let dark = self.appearance_for(id, look) == "dark";
        Ok(look.color(role, dark).to_string())
    }

    /// `the effective <prop> of <object>` for what isn't a rect, a
    /// pattern, or the stackAppearance (EFF-1 to EFF-5), as OpenXTalk
    /// gives it (observed in OXT-Beyond, 2026-12-23): text properties and
    /// colors inherit, `visible` looks at the groups the object is in, and
    /// any other property is its plain value, so a script can ask for the
    /// effective value of anything.
    fn effective_prop(
        &self,
        id: ObjId,
        prop: &str,
        host: &mut dyn Host,
    ) -> Result<String, XtError> {
        let key = crate::objects::canonical_prop(&prop.to_lowercase());
        let own = |k: &str| {
            self.world
                .get(id)
                .and_then(|o| o.props.get(k))
                .map(|v| v.text().trim().to_string())
                .filter(|v| !v.is_empty())
        };
        Ok(match key.as_str() {
            // PRT-20: without a compositor of OpenXTalk's, as its
            // Dictionary says.
            "layermode" => "static".to_string(),
            // EFF-2: the nearest set, else nothing for the font.
            "textfont" => self
                .world
                .inherited_text(id, "textfont")
                .unwrap_or_default(),
            "textsize" => self.effective_text_size(id).to_string(),
            // EFF-4: its own, else 4/3 of the effective textSize, rounded
            // down (OXT: 12 for 9 points, 17 for 13, 24 for 18).
            "textheight" => own("textheight").unwrap_or_else(|| {
                ((self.effective_text_size(id) * 4.0 / 3.0).floor() as i64).to_string()
            }),
            // EFF-3: the textStyle never inherits in OpenXTalk, from a group,
            // the card, or the stack: its own, else plain (docs/oxt-quirks.md).
            "textstyle" => own("textstyle").unwrap_or_else(|| "plain".to_string()),
            "visible" => self.world.effectively_visible(id)?.to_string(),
            "invisible" => (!self.world.effectively_visible(id)?).to_string(),
            _ if self.world.has_color_prop(id, &key) => self.effective_color(id, prop, host)?,
            // EFF-1: anything else is its plain value.
            _ if self.only_lines_have(id, &key).is_err() => {
                return self.only_lines_have(id, prop).map(|()| String::new())
            }
            _ => self.world.get_prop_value(id, &key)?.text().to_string(),
        })
    }

    /// `the effective <style> of <chunk>` (EFF-6), as OXT-Beyond gives it
    /// (2026-12-23): `mixed` when the chunk's runs differ, the chunk's own
    /// style when it has one, else its field's effective one. The
    /// textFont is OpenXTalk's quirk: a single run's own font is passed
    /// over for the field's (docs/oxt-quirks.md).
    fn effective_chunk_style(
        &self,
        field: ObjId,
        a: usize,
        b: usize,
        key: &str,
        host: &mut dyn Host,
    ) -> Result<String, XtError> {
        if crate::styles::is_line_attribute(key) {
            return self.world.effective_line_setting(field, a, b, key);
        }
        let own = self.world.chunk_style(field, a, b, key)?;
        if own == "mixed" || key == "metadata" {
            return Ok(own);
        }
        if own.trim().is_empty() || key == "textfont" {
            return self.effective_prop(field, key, host);
        }
        // THM-7: a run's own color reads as `r,g,b`, as OXT-Beyond gives it
        // (`0,0,255` for a word set to `blue`, 2026-12-23).
        let canonical = crate::objects::canonical_prop(key);
        if canonical == "forecolor" || canonical == "backcolor" {
            if let Ok(Some(c)) = crate::color::parse(&own) {
                return Ok(c.to_rgb_text());
            }
        }
        Ok(own)
    }

    /// The textSize an object uses (EFF-2): the nearest set along its color
    /// chain, else 12, the size the page draws with.
    fn effective_text_size(&self, id: ObjId) -> f64 {
        self.world
            .inherited_text(id, "textsize")
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|n| *n > 0.0)
            .unwrap_or(12.0)
    }

    /// `light` or `dark` for an object (THM-4): its stack's stackAppearance,
    /// or, when that is `system`, the system's appearance from the host
    /// (light when the host doesn't say).
    fn effective_appearance(&self, id: ObjId, host: &mut dyn Host) -> String {
        self.appearance_for(id, &Look::builtin(system_is_dark(host)))
            .to_string()
    }

    /// `light` or `dark` for an object, given whether the system is dark.
    fn appearance_for(&self, id: ObjId, look: &Look) -> &'static str {
        let chosen = self
            .world
            .stack_of(id)
            .and_then(|s| self.world.get_prop(s, "stackappearance").ok())
            .unwrap_or_default();
        match chosen.as_str() {
            "light" => "light",
            "dark" => "dark",
            _ if look.system_dark => "dark",
            _ => "light",
        }
    }

    /// Keep an effect for the next card change (VFX-2). Several play one
    /// after another, divided by `; ` (VFX-10).
    fn queue_effect(&mut self, effect: String) {
        self.pending_effect = Some(match self.pending_effect.take() {
            Some(before) => format!("{before}; {effect}"),
            None => effect,
        });
    }

    /// Have the backend draw a visual effect on the next redraw (VFX-3).
    fn show_effect(&mut self, effect: String) {
        let n = self.transition.as_ref().map_or(0, |(_, n)| n + 1);
        self.transition = Some((effect, n));
        self.transition_rect = self.effect_rect.take();
    }

    /// `the userLevel` that counts (ULV-2): as set, but never above what
    /// the host allows.
    fn effective_level(&self, host: &mut dyn Host) -> u8 {
        self.user_level.min(host.user_level_ceiling().clamp(1, 6))
    }

    /// `set the userLevel to n` (ULV-2): a whole number 1 to 6, and never
    /// above the host's ceiling, so a stack can't give itself powers the
    /// person running it hasn't allowed.
    fn set_user_level(&mut self, text: &str, host: &mut dyn Host) -> Result<(), XtError> {
        let n = text
            .trim()
            .parse::<u8>()
            .ok()
            .filter(|n| (1..=6).contains(n))
            .ok_or_else(|| {
                XtError::new(format!(
                    "The userLevel is a whole number from 1 to 6, not \"{text}\""
                ))
            })?;
        let ceiling = host.user_level_ceiling().clamp(1, 6);
        if n > ceiling {
            return Err(XtError::new(format!(
                "The userLevel can't go above {ceiling} ({}) here: that is as high as this program allows",
                USER_LEVELS[usize::from(ceiling) - 1]
            )));
        }
        self.user_level = n;
        if n < Capability::Authoring.level() {
            self.choose_tool("browse", host)?;
        }
        Ok(())
    }

    /// Refuse, with a friendly reason, what the user level doesn't allow
    /// (ULV-3).
    /// The object a host event should go back to (SCK-1): the object
    /// whose script is running, or else the current card.
    fn event_owner(&self) -> String {
        self.frames
            .last()
            .and_then(|f| f.me)
            .or(self.world.current_card)
            .and_then(|id| self.world.ref_string(id))
            .unwrap_or_default()
    }

    /// Note a warning for every handler that is never used, because an earlier
    /// one has the same kind and name (HND-20), in a script or in one of its part
    /// definitions. `place` says which script, in words.
    fn check_duplicates(&mut self, script: &crate::ast::Script, place: &str) {
        let parts = script
            .parts
            .iter()
            .map(|p| (&p.handlers, format!("the part {}", p.name)));
        let lists = std::iter::once((&script.handlers, place.to_string())).chain(parts);
        for (handlers, place) in lists {
            // The line of the first handler with each key. The keys are those
            // of the handler tables, so this warns exactly when a handler is
            // lost: `on x` and `function x` may share a name (HND-21).
            let mut seen: HashMap<String, usize> = HashMap::new();
            for def in handlers {
                let key = def.key();
                if let Some(first) = seen.get(&key) {
                    self.script_warnings.push(Warning {
                        message: format!(
                            "There is more than one {} handler named {} in {place}; only the first, on line {}, is used",
                            def.kind_word(),
                            def.name,
                            first + 1
                        ),
                        handler: def.name.clone(),
                        line: Some(def.line + 1),
                    });
                } else {
                    seen.insert(key, def.line);
                }
            }
        }
    }

    /// Hand over the warnings found while compiling scripts.
    fn send_script_warnings(&mut self, host: &mut dyn Host) {
        for warning in self.script_warnings.drain(..) {
            host.warn(&warning);
        }
    }

    /// PAR-2: a field has a `firstIndent` of its own, for the lines without
    /// one; the other line settings are only its lines', as in OpenXTalk.
    /// Checked here, not in the world, so an older stack file that holds one
    /// as a custom property still opens.
    fn only_lines_have(&self, id: ObjId, name: &str) -> Result<(), XtError> {
        let key = name.to_lowercase();
        let field = self.world.get(id).map(|o| o.kind) == Some(ObjKind::Field);
        let mut names = crate::styles::LINE_ATTRIBUTES.iter();
        let name = names.find(|(k, _)| *k == key && !crate::styles::is_field_setting(k));
        if let (true, Some((_, name))) = (field, name) {
            return Err(XtError::new(format!(
                "The {name} belongs to the lines of a field, not to the field: say the {name} of line 1 to -1 of it"
            )));
        }
        Ok(())
    }

    /// WRN-2 (field note FN-5, maintainer 2026-12-14): setting a property
    /// of OpenXTalk's that libreXTalk hasn't built still makes a custom
    /// property, as before (and as LiveCode does for unknown names), but
    /// the host is warned, once per name, so a stack that relies on it
    /// (`the currentFrame` of an animated image) shows why nothing happens.
    /// Custom properties with other names stay silent.
    fn warn_if_unbuilt(&mut self, id: ObjId, name: &str, host: &mut dyn Host) {
        // The standard library's own sets (the Message Box's scrollbars)
        // aren't the person's to fix: no warning for them.
        if self.frames.last().is_some_and(|f| f.handler.trusted) {
            return;
        }
        let key = crate::objects::canonical_prop(&name.to_lowercase());
        // An image's are its color table (IMG-14), others' their eight.
        let kind = self.world.get(id).map(|o| o.kind);
        let built_here = match key.as_str() {
            "colors" => kind.is_some_and(crate::objects::has_colors),
            // Forms of a field's text; other objects have none.
            "htmltext" | "rtftext" | "styledtext" => kind == Some(ObjKind::Field),
            _ => false,
        };
        if built_here
            || !is_unbuilt_standard(&key)
            || !self.world.is_custom_prop(id, &key)
            || self.warned_props.contains(&key)
        {
            return;
        }
        self.warned_props.insert(key);
        self.warn(
            format!(
                "The {name} is a standard OpenXTalk property that libreXTalk hasn't built yet: it is kept as a custom property and does nothing"
            ),
            host,
        );
    }

    /// Hand a warning to the host (WRN-1), naming the handler and line of
    /// the op running now. `run_inner` moves the program counter on before
    /// running an op, so the op's own line is the one before it.
    /// A file request failed (URL-11): say why, unless the standard
    /// library asked. It checks `the result` itself, and reads files that
    /// may not be there yet (a person's snippets), which isn't news.
    fn warn_file(&self, message: String, host: &mut dyn Host) {
        let from_library = self
            .frames
            .last()
            .is_some_and(|frame| self.library.values().any(|h| Rc::ptr_eq(h, &frame.handler)));
        if !from_library {
            self.warn(message, host);
        }
    }

    fn warn(&self, message: String, host: &mut dyn Host) {
        let (handler, line) = match self.frames.last() {
            Some(frame) => {
                let line = frame
                    .pc
                    .checked_sub(1)
                    .and_then(|pc| frame.handler.lines.get(pc))
                    .map(|line| line + 1);
                // Loose statements run in a handler named `<main>`, which
                // means nothing to a person; they get no handler name.
                let name = &frame.handler.name;
                let name = if name == "<main>" { "" } else { name };
                (name.to_string(), line)
            }
            None => (String::new(), None),
        };
        host.warn(&Warning {
            message,
            handler,
            line,
        });
    }

    fn require(&self, what: Capability, host: &mut dyn Host) -> Result<(), XtError> {
        let level = self.effective_level(host);
        if level >= what.level() {
            return Ok(());
        }
        let need = what.level();
        let name = |n: u8| USER_LEVELS[usize::from(n) - 1];
        let ceiling = host.user_level_ceiling().clamp(1, 6);
        let advice = if need > ceiling {
            // Raising the level can't help: say so, not "raise it".
            format!(
                "this program allows only up to level {ceiling} ({})",
                name(ceiling)
            )
        } else {
            format!(
                "the userLevel is {level} ({}); if this stack is to be trusted with that, set the userLevel to {need}",
                name(level)
            )
        };
        Err(XtError::new(format!(
            "{} need user level {need} ({}), and {advice}.",
            what.what(),
            name(need)
        )))
    }

    /// Remember a path the person chose in a file dialog (URL-3).
    /// Every line is a path: `answer files` gives several (DLG-9).
    fn grant(&mut self, path: Option<&str>) {
        for p in path.unwrap_or("").lines().map(str::trim) {
            if !p.is_empty() {
                self.granted.push(p.trim_end_matches('/').to_string());
            }
        }
    }

    /// May a script read or write this url (URL-3)? A file the person
    /// chose in a dialog, or any file in a folder they chose, yes; anything
    /// else needs user level 6.
    /// A file, process, or standard-stream command (STR-1 to STR-6). Its
    /// values are on the stack as `StreamOp` describes. Returns a flow when
    /// it must wait for the host.
    ///
    /// As in LiveCode, a file or process that can't be opened, read, or
    /// written puts the reason in `the result` instead of stopping the
    /// script; a permission refusal is still an error.
    fn stream_op(&mut self, op: StreamOp, host: &mut dyn Host) -> Result<Option<Flow>, XtError> {
        match op {
            StreamOp::Open {
                target,
                mode,
                binary,
                has_encoding,
                has_callback,
            } => {
                // STR-8: pushed last, so taken first.
                let callback = if has_callback {
                    Some(self.pop()?)
                } else {
                    None
                };
                let encoding = if has_encoding {
                    let e = self.pop()?;
                    // Checked now, so a misspelled one is found at once.
                    crate::base64::text_encode("", &e)?;
                    Some(e)
                } else {
                    None
                };
                let name = self.pop()?;
                self.result = Value::default();
                if target == TargetKind::Process {
                    self.require_process(&name, host)?;
                    return self.process_call(host, ProcessRequest::Open { name, mode }, callback);
                }
                if mode == OpenMode::Neither {
                    return Err(XtError::new(
                        "A file opens for read, write, append, or update",
                    ));
                }
                let path = self.resolve_path(&name, host);
                self.require_url("file", &path, host)?;
                if self.file_index(&name).is_some() {
                    return Ok(None); // already open: nothing to do
                }
                // Writing and appending start empty; reading and updating
                // start with what the file holds.
                if matches!(mode, OpenMode::Write | OpenMode::Append) {
                    self.files.push(OpenFile {
                        name,
                        path,
                        data: Vec::new(),
                        pos: 0,
                        mode,
                        binary,
                        encoding,
                        dirty: mode == OpenMode::Write,
                    });
                    return Ok(None);
                }
                match host.read_url(&format!("binfile:{path}")) {
                    Pending::Ready(read) => {
                        self.finish_open_file((name, path), mode, binary, encoding, read)
                    }
                    Pending::Later => {
                        return Ok(Some(self.wait_for(Waiting::OpenFile {
                            name,
                            path,
                            mode,
                            binary,
                            encoding,
                        })))
                    }
                }
                Ok(None)
            }
            StreamOp::Close(target) => {
                let name = self.pop()?;
                self.result = Value::default();
                if target == TargetKind::Process {
                    return self.process_call(host, ProcessRequest::Close { name }, None);
                }
                let Some(i) = self.file_index(&name) else {
                    self.result = Value::from("File is not open");
                    return Ok(None);
                };
                let file = self.files.remove(i);
                if !file.dirty {
                    return Ok(None);
                }
                let append = file.mode == OpenMode::Append;
                match host.write_url(&format!("binfile:{}", file.path), &file.data, append) {
                    Pending::Ready(done) => {
                        self.result = Value::from(done.err().map(|e| e.message).unwrap_or_default())
                    }
                    Pending::Later => return Ok(Some(self.wait_for(Waiting::CloseFile))),
                }
                Ok(None)
            }
            StreamOp::Read {
                from,
                has_at,
                amount,
                has_message,
            } => {
                let callback = if has_message { Some(self.pop()?) } else { None };
                let amount = match amount {
                    AmountKind::Count(unit) => {
                        let n = self.pop()?;
                        let n = n
                            .trim()
                            .parse::<f64>()
                            .ok()
                            .filter(|n| *n >= 0.0)
                            .ok_or_else(|| {
                                XtError::new(format!("read for needs a number, not \"{n}\""))
                            })? as usize;
                        match unit {
                            CountUnit::Bytes => ReadAmount::Bytes(n),
                            CountUnit::Chars => ReadAmount::Chars(n),
                            CountUnit::Lines => ReadAmount::Lines(n),
                        }
                    }
                    AmountKind::Until => {
                        ReadAmount::Until(crate::value::text_bytes(&self.pop()?).into_owned())
                    }
                    AmountKind::ToEnd => ReadAmount::ToEnd,
                };
                let at = if has_at { Some(self.pop()?) } else { None };
                let name = match from {
                    TargetKind::File | TargetKind::Process => self.pop()?,
                    _ => String::new(),
                };
                self.result = Value::default();
                let (value, eof) = match from {
                    // Nothing read: `the result` says why.
                    TargetKind::File => self
                        .read_file(&name, at.as_deref(), &amount)?
                        .unwrap_or_default(),
                    _ => {
                        let binary = false;
                        let request = if from == TargetKind::Process {
                            ProcessRequest::Read {
                                name: name.clone(),
                                amount,
                            }
                        } else {
                            ProcessRequest::ReadStdin { amount }
                        };
                        let call = ProcessCall {
                            request,
                            owner: self.event_owner(),
                            callback: callback.clone(),
                        };
                        match host.process(call) {
                            Ok(reply) => (url_value(reply.data, binary), reply.eof),
                            Err(e) => {
                                self.result = Value::from(e.message);
                                (Value::default(), false)
                            }
                        }
                    }
                };
                if eof {
                    self.result = Value::from("eof");
                }
                match callback {
                    // Processes and standard input answer in the
                    // background; a file is read already, so its message
                    // is sent as soon as nothing else runs (STR-6).
                    Some(message) => {
                        if from == TargetKind::File {
                            self.queue_callback(&message, vec![Value::from(name), value]);
                        }
                    }
                    None => self.push(value),
                }
                Ok(None)
            }
            StreamOp::Write {
                to,
                has_at,
                at_end,
                has_message,
            } => {
                let callback = if has_message { Some(self.pop()?) } else { None };
                let at = if has_at { Some(self.pop()?) } else { None };
                let name = match to {
                    TargetKind::File | TargetKind::Process => self.pop()?,
                    _ => String::new(),
                };
                let value = self.pop_value()?;
                self.result = Value::default();
                match to {
                    TargetKind::File => self.write_file(&name, &value, at.as_deref(), at_end)?,
                    _ => {
                        let data = if value.is_data() {
                            value.bytes().into_owned()
                        } else {
                            value.text().as_bytes().to_vec()
                        };
                        let request = match to {
                            TargetKind::Process => ProcessRequest::Write {
                                name: name.clone(),
                                data,
                            },
                            _ => ProcessRequest::WriteStd {
                                data,
                                error: to == TargetKind::Stderr,
                            },
                        };
                        if let Some(flow) = self.process_call(host, request, None)? {
                            return Ok(Some(flow));
                        }
                    }
                }
                if let Some(message) = callback {
                    self.queue_callback(&message, vec![Value::from(name)]);
                }
                Ok(None)
            }
            StreamOp::Kill { has_signal } => {
                let name = self.pop()?;
                let signal = if has_signal {
                    self.pop()?
                } else {
                    "TERM".to_string()
                };
                self.result = Value::default();
                self.require_process(&name, host)?;
                self.process_call(host, ProcessRequest::Kill { name, signal }, None)
            }
            StreamOp::Launch { kind, has_with } => {
                let with = if has_with { Some(self.pop()?) } else { None };
                let what = self.pop()?;
                self.result = Value::default();
                self.require_process(&what, host)?;
                self.process_call(host, ProcessRequest::Launch { what, kind, with }, None)
            }
        }
    }

    /// `play` (SND-2 to SND-4). The sound is, in order: an audioClip (or,
    /// with `videoClip`, a videoClip) of that name in the current stack,
    /// whose `text` is its sound file; with notes, or a voice the
    /// synthesizer knows, notes played in that voice (`music`); else a
    /// sound file, read through the host. A sound that can't be found or
    /// played puts the reason in `the result`, as LiveCode does.
    fn play(
        &mut self,
        kind: ClipKind,
        looping: bool,
        has_tempo: bool,
        has_notes: bool,
        host: &mut dyn Host,
    ) -> Result<Option<Flow>, XtError> {
        let notes = if has_notes { Some(self.pop()?) } else { None };
        let tempo = if has_tempo {
            to_number(&self.pop()?)?
        } else {
            crate::music::DEFAULT_TEMPO
        };
        let what = self.pop()?;
        self.result = Value::default();
        let clip_kind = match kind {
            ClipKind::Video => ObjKind::VideoClip,
            _ => ObjKind::AudioClip,
        };
        // A reference to the clip (`play videoClip "v" of stack "x"`), or
        // its name in the current stack.
        let by_ref = self
            .world
            .lookup_ref(what.trim())
            .ok()
            .filter(|id| self.world.get(*id).map(|o| o.kind) == Some(clip_kind));
        let clip = by_ref.or_else(|| {
            self.world.current_stack.and_then(|stack| {
                self.world
                    .children_of_kind(stack, clip_kind)
                    .into_iter()
                    .find(|&id| {
                        self.world
                            .get_prop(id, "name")
                            .is_ok_and(|n| n.eq_ignore_ascii_case(what.trim()))
                    })
            })
        });
        if let Some(id) = clip {
            let data = match self.world.get_prop_value(id, "text") {
                Ok(v) => v.bytes().into_owned(),
                Err(_) => Vec::new(),
            };
            let play = ClipPlay {
                video: kind == ClipKind::Video,
                looping,
                tempo,
                notes,
            };
            if !data.is_empty() {
                self.play_clip(what, data, play, host)?;
                return Ok(None);
            }
            // MED-5: nothing kept in the stack, so the file or web address
            // it is linked to, read each time, with that one's permission.
            let link = self.world.get_prop(id, "filename").unwrap_or_default();
            let link = link.trim();
            if link.is_empty() {
                let k = if play.video { "videoClip" } else { "audioClip" };
                self.result = Value::from(format!("{k} \"{what}\" has no sound yet"));
                return Ok(None);
            }
            let urls = match url_parts(link) {
                Ok((scheme, _)) if is_web_scheme(scheme) => vec![link.to_string()],
                // A file url, or a plain path, which is no url.
                other => {
                    let path = other.map_or(link, |(_, path)| path);
                    let mut paths = vec![self.resolve_path(path, host)];
                    // MED-10: a relative path may be beside the stack, too.
                    for more in self.linked_paths(id, link) {
                        if !paths.contains(&more) {
                            paths.push(more);
                        }
                    }
                    paths.iter().map(|p| format!("binfile:{p}")).collect()
                }
            };
            return self.read_clip(what, play, urls, host);
        }
        if kind != ClipKind::Any {
            let k = if kind == ClipKind::Video {
                "videoClip"
            } else {
                "audioClip"
            };
            // PLY-19: no clip, so a file, as OpenXTalk's dictionary has it.
            // A plain name is taken for a clip's, so a missing one is told
            // as that, with no question about files.
            if what.contains(['/', '\\', '.']) {
                let path = self.resolve_path(&what, host);
                let play = ClipPlay {
                    video: kind == ClipKind::Video,
                    looping,
                    tempo,
                    notes,
                };
                return self.read_clip(what, play, vec![format!("binfile:{path}")], host);
            }
            self.result = Value::from(format!("no such {k} \"{what}\""));
            return Ok(None);
        }
        let voice = crate::music::voice_names()
            .iter()
            .any(|v| v.eq_ignore_ascii_case(what.trim()));
        if notes.is_some() || voice {
            // A voice alone plays one middle C, as HyperCard played a
            // sound's sample once.
            let text = notes.unwrap_or_else(|| "c4q".to_string());
            let (notes, warnings) = crate::music::parse_notes(&text, tempo)?;
            for w in warnings {
                self.warn(w, host);
            }
            let sound = Sound {
                data: crate::music::render_wav(&what, &notes),
                name: what,
                looping,
                video: false,
            };
            self.start_sound(sound, host)?;
            return Ok(None);
        }
        // A sound file, from the default folder (FLD-1), with a file's
        // permission (URL-3).
        let path = self.resolve_path(&what, host);
        self.require_url("file", &path, host)?;
        match host.read_url(&format!("binfile:{path}")) {
            Pending::Ready(Ok(data)) => {
                let sound = Sound {
                    name: what,
                    data,
                    looping,
                    video: false,
                };
                self.start_sound(sound, host)?;
                Ok(None)
            }
            Pending::Ready(Err(_)) => {
                self.result = Value::from(format!("can't find sound \"{what}\""));
                Ok(None)
            }
            Pending::Later => Ok(Some(self.wait_for(Waiting::PlayFile {
                name: what,
                looping,
                clip: None,
                others: Vec::new(),
            }))),
        }
    }

    /// Read a linked clip's file and play it (MED-5): the first of these
    /// urls that can be read (MED-10), each with its own permission. When
    /// none can, the result says why.
    fn read_clip(
        &mut self,
        name: String,
        play: ClipPlay,
        urls: Vec<String>,
        host: &mut dyn Host,
    ) -> Result<Option<Flow>, XtError> {
        let mut urls = urls.into_iter();
        let mut problem = String::new();
        while let Some(url) = urls.next() {
            let (scheme, path) = url_parts(&url)?;
            match scheme {
                scheme if is_web_scheme(scheme) => self.require_url(scheme, &url, host)?,
                _ => self.require_url("file", path, host)?,
            }
            match host.read_url(&url) {
                Pending::Ready(Ok(data)) => {
                    self.play_clip(name, data, play, host)?;
                    return Ok(None);
                }
                Pending::Ready(Err(e)) => problem = e.message,
                Pending::Later => {
                    return Ok(Some(self.wait_for(Waiting::PlayFile {
                        name,
                        looping: play.looping,
                        clip: Some(play),
                        others: urls.collect(),
                    })))
                }
            }
        }
        // Only now: one found in the second place is no problem.
        self.result = Value::from(problem);
        Ok(None)
    }

    /// Play a clip's file, kept in the stack or just read (MED-5).
    fn play_clip(
        &mut self,
        what: String,
        data: Vec<u8>,
        clip: ClipPlay,
        host: &mut dyn Host,
    ) -> Result<(), XtError> {
        // A linked AIFF or AU file is played as WAV, as an imported one is
        // kept (MED-1); one that can't be is handed on as it is.
        let data = match crate::sound_file::kind(&data) {
            Some("aiff" | "au") => crate::sound_file::to_wav(&data).unwrap_or(data),
            _ => data,
        };
        let data = match clip.notes {
            _ if clip.video => data,
            // SND-9: notes are played on an audioClip's own samples.
            Some(text) => {
                let (notes, warnings) = crate::music::parse_notes(&text, clip.tempo)?;
                for w in warnings {
                    self.warn(w, host);
                }
                match crate::music::render_on_sound(&data, &notes) {
                    Some(wav) => wav,
                    None => {
                        self.result = Value::from(format!(
                            "notes can't be played on audioClip \"{what}\": it isn't a WAV sound"
                        ));
                        return Ok(());
                    }
                }
            }
            // SND-10: with no notes, as middle C.
            None => crate::music::at_middle_c(&data).unwrap_or(data),
        };
        let sound = Sound {
            name: what,
            data,
            looping: clip.looping,
            video: clip.video,
        };
        self.start_sound(sound, host)
    }

    /// Hand a sound to the host; an error goes in `the result` (SND-2).
    fn start_sound(&mut self, sound: Sound, host: &mut dyn Host) -> Result<(), XtError> {
        // PLY-19: a MIDI file holds notes, not sound: the library has the
        // system's synthesizer play them, as it does `play "c d e" with
        // instrument`.
        if sound.data.starts_with(b"MThd") {
            self.movie = None;
            self.push(Value::from(sound.data));
            self.push(Value::from(sound.looping.to_string()));
            return self.call("xtPlayMIDIFile", 2, false, host);
        }
        self.movie = sound.video.then(|| sound.name.clone());
        if let Err(e) = host.play(&sound) {
            self.result = Value::from(e.message);
        }
        Ok(())
    }

    /// `the defaultFolder` (FLD-1): as a script set it, else the host's
    /// current folder.
    fn default_folder(&mut self, host: &mut dyn Host) -> String {
        match &self.default_folder {
            Some(f) => f.clone(),
            None => host.current_folder(),
        }
    }

    /// A path from the default folder (FLD-1): a path that starts at the
    /// top (`/`, `~`, a Windows drive or share) is used as it is; any
    /// other starts in the default folder, as in LiveCode.
    fn resolve_path(&mut self, path: &str, host: &mut dyn Host) -> String {
        let folder = self.default_folder(host);
        path_from(&folder, path)
    }

    /// MED-10: the full paths a relative `filename` of an image, a clip,
    /// or a player may mean, the first that is there: from the default folder, then from
    /// the folder the object's stack is saved in, as OpenXTalk's dictionary
    /// says. None for a full path or an address, or when neither folder is
    /// known, as in a web page.
    fn linked_paths(&self, id: ObjId, file: &str) -> Vec<String> {
        let file = file.trim();
        // A scheme (`https:`, `data:`) or a Windows drive.
        let named = file.split('/').next().is_some_and(|p| p.contains(':'));
        if file.is_empty() || named || path_from("/", file) == file {
            return Vec::new();
        }
        let stack = self.world.stack_of(id);
        let saved = stack.and_then(|s| {
            let files = &self.world.files;
            let path = files.get(&s).or(files.get(&self.world.mainstack(s)))?;
            let cut = path.rfind(['/', '\\'])?;
            Some(path[..cut.max(1)].to_string())
        });
        let mut paths: Vec<String> = Vec::new();
        for folder in [self.default_folder.clone(), saved].into_iter().flatten() {
            let path = path_from(&folder, file);
            if path != file && !paths.contains(&path) {
                paths.push(path);
            }
        }
        paths
    }

    /// The file to read for a stack that isn't in memory, by its name
    /// (STF-1): from the stackFiles of the stack whose script runs, then of
    /// its main stack, then the same for the defaultStack. A path there
    /// starts at the folder of the stack that has the list, as OpenXTalk's
    /// dictionary says. None when the name is known, isn't listed, or its
    /// file was read already (and holds no such stack).
    fn stack_file_of(&mut self, name: &str, host: &mut dyn Host) -> Option<String> {
        let name = name.trim();
        if name.is_empty()
            || self.world.first_named(&self.world.stacks, name).is_some()
            || self.world.lookup_ref(name).is_ok()
        {
            return None;
        }
        let me = self.frames.last().and_then(|f| f.me);
        let own = me.and_then(|id| self.world.stack_of(id));
        let mut holders = Vec::new();
        for stack in [own, self.world.current_stack].into_iter().flatten() {
            holders.extend([stack, self.world.mainstack(stack)]);
        }
        let (holder, file) = holders.into_iter().find_map(|holder| {
            let list = self.world.get_prop(holder, "stackfiles").ok()?;
            let file = list.lines().find_map(|line| {
                let (listed, file) = line.split_once(',')?;
                (listed.eq_ignore_ascii_case(name) && !file.is_empty()).then(|| file.to_string())
            })?;
            Some((holder, file))
        })?;
        let main = self.world.mainstack(holder);
        let path = match self
            .world
            .files
            .get(&main)
            .and_then(|f| f.rfind(['/', '\\']))
        {
            Some(cut) => path_from(&self.world.files[&main][..cut], &file),
            None => self.resolve_path(&file, host),
        };
        (!self.world.files.values().any(|f| *f == path)).then_some(path)
    }

    /// A `file:` or `binfile:` url's path from the default folder (FLD-1);
    /// web addresses as they are.
    fn resolve_url(&mut self, url: &str, host: &mut dyn Host) -> Result<String, XtError> {
        let (scheme, path) = url_parts(url)?;
        if is_web_scheme(scheme) {
            return Ok(url.to_string());
        }
        let (scheme, path) = (scheme.to_string(), path.to_string());
        Ok(format!("{scheme}:{}", self.resolve_path(&path, host)))
    }

    /// `the files`, `the folders`, `files(path)`, `folders(path)` (FLD-2):
    /// the names in a folder, one a line, onto the stack, or a wait for
    /// the host. Listing needs the permission files need (URL-3); a folder
    /// that can't be listed gives empty, with the reason in `the result`.
    fn list_folder(
        &mut self,
        path: &str,
        folders: bool,
        detailed: bool,
        host: &mut dyn Host,
    ) -> Result<Option<Flow>, XtError> {
        self.require_url("file", path, host)?;
        match host.list_folder(path, folders, detailed) {
            Pending::Ready(read) => {
                self.finish_list(read);
                Ok(None)
            }
            Pending::Later => Ok(Some(self.wait_for(Waiting::ListFolder))),
        }
    }

    /// SHL-1: the host's answer, "status" then a line break then the
    /// output: the output is the value and the status `the result`, as
    /// when the engine runs it; a failure is an error the script can catch.
    fn finish_shell(&mut self, done: Result<String, XtError>) {
        match done {
            Ok(text) => {
                let (status, output) = text.split_once('\n').unwrap_or((text.as_str(), ""));
                self.result = Value::from(status.trim().to_string());
                self.push(output.to_string());
            }
            Err(e) => {
                self.result = Value::from(e.message);
                self.push(String::new());
            }
        }
    }

    /// SHL-3: as `do ... as shell` ends when the engine runs it: the output
    /// in `it`, the status in `the result`; a failure is an error.
    fn finish_do_shell(&mut self, done: Result<String, XtError>) -> Result<(), XtError> {
        let text = done?;
        let (status, output) = text.split_once('\n').unwrap_or((text.as_str(), ""));
        self.result = Value::from(status.trim().to_string());
        self.write_var("it", output.to_string());
        Ok(())
    }

    fn finish_list(&mut self, read: Result<Vec<u8>, XtError>) {
        match read {
            Ok(bytes) => {
                self.result = Value::default();
                self.push(String::from_utf8_lossy(&bytes).into_owned());
            }
            Err(e) => {
                self.result = Value::from(e.message);
                self.push(String::new());
            }
        }
    }

    /// Ask the host; a failure goes in `the result` (STR-3).
    fn process_call(
        &mut self,
        host: &mut dyn Host,
        request: ProcessRequest,
        callback: Option<String>,
    ) -> Result<Option<Flow>, XtError> {
        let call = ProcessCall {
            request,
            owner: self.event_owner(),
            callback,
        };
        if let Err(e) = host.process(call) {
            self.result = Value::from(e.message);
        }
        Ok(None)
    }

    /// Running another program needs what shell commands need: user level
    /// 6 and the host's permission (STR-3, ULV-3).
    fn require_process(&mut self, command: &str, host: &mut dyn Host) -> Result<(), XtError> {
        self.require(Capability::Shell, host)?;
        if !host.allow_shell("process", command) {
            return Err(XtError::new(
                "The host does not allow running other programs",
            ));
        }
        Ok(())
    }

    /// Send `message` to the object running the script as soon as nothing
    /// else runs (STR-6), the way host events are sent.
    fn queue_callback(&mut self, message: &str, args: Vec<Value>) {
        let owner = self.event_owner();
        if let Ok(target) = self.world.lookup_ref(&owner) {
            let id = self.next_timer;
            self.next_timer += 1;
            self.timers.push(Timer {
                id,
                due: Duration::ZERO,
                target,
                message: message.to_string(),
                args,
                text: None,
            });
        }
    }

    /// The open file named `name` (STR-1); names compare as written.
    fn file_index(&self, name: &str) -> Option<usize> {
        self.files.iter().position(|f| f.name == name)
    }

    /// The host has read a file for `open file` (STR-1). A file to update
    /// that can't be read starts empty; one to read puts the reason in
    /// `the result` and isn't opened.
    fn finish_open_file(
        &mut self,
        (name, path): (String, String),
        mode: OpenMode,
        binary: bool,
        encoding: Option<String>,
        read: Result<Vec<u8>, XtError>,
    ) {
        let data = match read {
            Ok(data) => data,
            Err(_) if mode == OpenMode::Update => Vec::new(),
            Err(e) => {
                self.result = Value::from(e.message);
                return;
            }
        };
        // Text with no encoding given takes the one its byte order mark
        // names, and starts after the mark (UNI-2), as OXT-Beyond's
        // dictionary says (OXT-Beyond itself keeps the mark as a character).
        let mut pos = 0;
        let mut encoding = encoding;
        if !binary && encoding.is_none() {
            if let Some((name, len)) = crate::base64::byte_order_mark(&data) {
                encoding = Some(name.to_string());
                pos = len;
            }
        }
        self.files.push(OpenFile {
            name,
            path,
            data,
            pos,
            mode,
            binary,
            encoding,
            dirty: false,
        });
    }

    /// A position given with `at`: from 1 at the start, or from -1 at the
    /// end (STR-2).
    fn stream_position(at: &str, len: usize) -> Result<usize, XtError> {
        let n = at
            .trim()
            .parse::<f64>()
            .map_err(|_| XtError::new(format!("at needs a number, not \"{at}\"")))?
            as i64;
        Ok(if n < 0 {
            len.saturating_sub(n.unsigned_abs() as usize)
        } else {
            (n.max(1) as usize - 1).min(len)
        })
    }

    /// `read from file` (STR-2): the value and whether the end was reached,
    /// or `None` with the reason in `the result`.
    fn read_file(
        &mut self,
        name: &str,
        at: Option<&str>,
        amount: &ReadAmount,
    ) -> Result<Option<(Value, bool)>, XtError> {
        let Some(i) = self.file_index(name) else {
            self.result = Value::from("File is not open");
            return Ok(None);
        };
        let file = &mut self.files[i];
        if matches!(file.mode, OpenMode::Write | OpenMode::Append) {
            self.result = Value::from("File is not open for read");
            return Ok(None);
        }
        if let Some(at) = at {
            file.pos = Self::stream_position(at, file.data.len())?;
        }
        let rest = &file.data[file.pos..];
        let end = take_amount(rest, amount, true).unwrap_or(rest.len());
        let bytes = rest[..end].to_vec();
        file.pos += end;
        let eof = file.pos >= file.data.len();
        let value = match &file.encoding {
            Some(enc) if !file.binary => {
                Value::from(crate::base64::text_decode(&bytes, enc)?.replace("\r\n", "\n"))
            }
            _ => url_value(bytes, file.binary),
        };
        Ok(Some((value, eof)))
    }

    /// `write ... to file` (STR-2): over what is there from the position,
    /// growing the file as needed.
    fn write_file(
        &mut self,
        name: &str,
        value: &Value,
        at: Option<&str>,
        at_end: bool,
    ) -> Result<(), XtError> {
        let Some(i) = self.file_index(name) else {
            self.result = Value::from("File is not open");
            return Ok(());
        };
        let file = &mut self.files[i];
        if file.mode == OpenMode::Read {
            self.result = Value::from("File is not open for write");
            return Ok(());
        }
        let data = if value.is_data() || file.binary {
            value.bytes().into_owned()
        } else if let Some(enc) = &file.encoding {
            crate::base64::text_encode(value.text(), enc)?
        } else {
            value.text().as_bytes().to_vec()
        };
        if file.mode == OpenMode::Append || at_end {
            file.pos = file.data.len();
        } else if let Some(at) = at {
            file.pos = Self::stream_position(at, file.data.len())?;
        }
        let end = file.pos + data.len();
        if end > file.data.len() {
            file.data.resize(end, 0);
        }
        file.data[file.pos..end].copy_from_slice(&data);
        file.pos = end;
        file.dirty = true;
        Ok(())
    }

    fn require_url(&self, scheme: &str, path: &str, host: &mut dyn Host) -> Result<(), XtError> {
        if !is_web_scheme(scheme) {
            // S-2 (audit 2026-12-13), URL-7: compare the paths with `.` and `..`
            // worked out, or `chosen/../secret.txt` walks out of a folder
            // the person chose. A path that still climbs above its start
            // is never inside one. Links on a real disk can't be followed
            // here (the engine does no I/O); hosts that grant folders must
            // resolve them before reading (noted in the audit).
            let path = normal_path(path);
            let chosen = path.as_deref().is_some_and(|path| {
                self.granted.iter().filter_map(|g| normal_path(g)).any(|g| {
                    path == g
                        || path
                            .strip_prefix(g.as_str())
                            .is_some_and(|rest| rest.starts_with('/') || g.ends_with('/'))
                })
            });
            if chosen {
                return Ok(());
            }
            return self.require(Capability::Files, host);
        }
        self.require(Capability::Network, host)
    }

    /// WIN-38 (field note FN-1, maintainer 2026-12-14): a stack with no
    /// place of its own (a new one, or one saved without a rect) opens with
    /// its center at the main screen's working center; if it doesn't fit in
    /// the working screen, its top left goes at the working screen's top
    /// left instead. Where the host has no screen (`xt`), it stays as it is.
    fn place_new_stacks(&mut self, host: &mut dyn Host) {
        let screens = host.screen_rects(true);
        let screen: Vec<i64> = screens
            .lines()
            .next()
            .unwrap_or_default()
            .split(',')
            .filter_map(|n| n.trim().parse().ok())
            .collect();
        let stacks = std::mem::take(&mut self.to_place);
        let [sl, st, sr, sb] = screen[..] else {
            return;
        };
        for stack in stacks {
            // This runs before the script's next statement, so a script's own
            // `set the rect` right after `create stack` still wins.
            if self.world.get(stack).is_none() {
                continue;
            }
            let rect: Vec<i64> = self
                .world
                .get_prop(stack, "rect")
                .unwrap_or_default()
                .split(',')
                .filter_map(|n| n.trim().parse::<f64>().ok().map(|f| f.round() as i64))
                .collect();
            let [l, t, r, b] = rect[..] else { continue };
            let (w, h) = (r - l, b - t);
            let (left, top) = if w <= sr - sl && h <= sb - st {
                (sl + (sr - sl - w) / 2, st + (sb - st - h) / 2)
            } else {
                (sl, st)
            };
            let placed = format!("{left},{top},{},{}", left + w, top + h);
            let _ = self.world.set_prop(stack, "rect", &placed);
        }
    }

    /// IDL-1: with nothing running, send `idle` to the current card if it
    /// is time and something there handles it. `None` when idle isn't sent
    /// at all (the host doesn't ask for it, no card, nothing handles it, or
    /// messages are locked); zero when it was just sent, so its handler
    /// runs; else how long until the next one.
    fn idle_turn(&mut self, host: &mut dyn Host) -> Result<Option<Duration>, XtError> {
        if !host.sends_idle() || self.lock_messages {
            return Ok(None);
        }
        let Some(card) = self.world.current_card else {
            return Ok(None);
        };
        if self.find_handler(card, "idle", None).is_none() {
            return Ok(None);
        }
        let rate = Duration::from_millis(self.idle_rate);
        let now = host.now();
        let due = self.last_idle + rate;
        if now < due {
            return Ok(Some(due - now));
        }
        self.last_idle = now;
        self.send_in_stack(card, "idle", Vec::new(), false)?;
        Ok(Some(Duration::ZERO))
    }

    /// The timer due first, if any.
    fn earliest_timer(&self) -> Option<usize> {
        // DBG-4: while a script is paused, only the debugger's stacks' own.
        let due = |i: &usize| !self.debug_holds_back(self.timers[*i].target);
        (0..self.timers.len())
            .filter(due)
            .min_by_key(|&i| (self.timers[i].due, self.timers[i].id))
    }

    /// `the pendingMessages` (TMR-4): one line per message not yet sent,
    /// `id,seconds from now,message,target`, soonest first.
    fn pending_messages(&self, now: Duration) -> String {
        let mut timers: Vec<&Timer> = self.timers.iter().collect();
        timers.sort_by_key(|t| (t.due, t.id));
        timers
            .iter()
            .map(|t| {
                let left = t.due.saturating_sub(now).as_secs_f64();
                format!(
                    "{},{},{},{}",
                    t.id,
                    format_number(left),
                    t.message,
                    self.world.ref_string(t.target).unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Is `the lockMoves`, `the lockRecent`, and so on true?
    fn locked(&self, what: &str) -> bool {
        self.hints
            .get(&format!("lock{what}"))
            .is_some_and(|v| v.eq_ignore_ascii_case("true"))
    }

    /// `lock` or `unlock` something, or set its property (LCK-1 to LCK-9).
    /// `lockColorMap` is only remembered: no screen today has a color table
    /// to lock, and OpenXTalk's does nothing there either (LCK-9).
    fn set_lock(&mut self, what: &str, on: bool, host: &mut dyn Host) -> Result<(), XtError> {
        if what == "messages" {
            self.lock_messages = on;
            return Ok(());
        }
        let was = self.locked(what);
        self.hints.insert(format!("lock{what}"), bool_text(on));
        match what {
            "clipboard" if !on => self.unlock_clipboard(host),
            "moves" if !on => {
                self.start_held_moves()?;
            }
            "menus" if !on => self.held_menus.clear(),
            "menus" if !was => self.hold_menus(&look_of(host))?,
            // LCK-8: whose handler this is; the library's own code locks
            // for whoever called it.
            "errordialogs" => {
                let mine = self.frames.iter().rev().find(|f| !f.handler.trusted);
                self.error_locker = mine.filter(|_| on).and_then(|f| f.me);
            }
            _ => {}
        }
        Ok(())
    }

    /// With no handler running, the locks end by themselves, as in
    /// OpenXTalk (LCK-4), and the moves held start. True when that gave
    /// something to run.
    fn end_locks(&mut self) -> Result<bool, XtError> {
        self.drop_locks();
        self.start_held_moves()
    }

    /// CUR-1: the cursor is what the pointer is over again, unless locked.
    fn free_cursor(&mut self) {
        let locked = self.hints.get("lockcursor");
        if !locked.is_some_and(|v| v.eq_ignore_ascii_case("true")) {
            self.hints.remove("cursor");
        }
    }

    /// `lock screen` and `unlock screen` (SCR-1, LCK-4). The first lock
    /// forgets the rect of an effect that was never played (VFX-16).
    fn screen_lock(&mut self, on: bool) {
        if on && self.lock_screen == 0 {
            self.effect_rect = None;
        }
        self.lock_screen = match on {
            true => self.lock_screen.saturating_add(1),
            false => self.lock_screen.saturating_sub(1),
        };
    }

    fn drop_locks(&mut self) {
        self.lock_screen = 0;
        self.lock_messages = false;
        for lock in ["lockmoves", "lockrecent", "lockmenus", "lockerrordialogs"] {
            self.hints.remove(lock);
        }
        self.held_menus.clear();
        self.error_locker = None;
    }

    /// Start the moves made while moves were locked (LCK-5). The standard
    /// library's xtMove keeps them, and xtStartMoves starts them together.
    fn start_held_moves(&mut self) -> Result<bool, XtError> {
        let held = self.globals.get("gxtheldmoves");
        if held.is_none_or(|v| v.text().is_empty()) {
            return Ok(false);
        }
        let Some(card) = self.world.current_card else {
            return Ok(false);
        };
        let depth = self.frames.len();
        self.send_message_args(card, "xtStartMoves", Vec::new(), true)?;
        Ok(self.frames.len() > depth)
    }

    /// Keep the menu bars as they are now, for the backend to go on drawing
    /// while scripts change them (LCK-7).
    fn hold_menus(&mut self, look: &Look) -> Result<(), XtError> {
        let mut held = HashMap::new();
        if let Some(group) = self.default_menubar {
            if self.world.get(group).is_some() {
                held.insert(None, self.menus_in(group, look)?);
            }
        }
        for &stack in &self.world.open {
            let card = self.world.shown_card(stack);
            let menus = match card.and_then(|c| self.menubar_of(stack, c)) {
                Some(group) => self.menus_in(group, look)?,
                None => Value::from(Array::new()),
            };
            held.insert(Some(stack), menus);
        }
        self.held_menus = held;
        Ok(())
    }

    /// An error nothing caught (LCK-8): stop the handlers and send
    /// `errorDialog` to the object whose handler locked error dialogs, else
    /// to the one whose script has the error. False when nothing there
    /// handles it, so the host shows the error: an error is never lost.
    /// Loose statements, as at the prompt, show theirs unless locked.
    fn send_error_dialog(
        &mut self,
        err: &XtError,
        thrown: bool,
        host: &mut dyn Host,
    ) -> Result<bool, XtError> {
        if self.in_error_dialog {
            return Ok(false);
        }
        // The library's handlers fail for the script that called them.
        let running = &self.frames[self.debug_floor()..];
        let Some(frame) = running.iter().rev().find(|f| !f.handler.trusted) else {
            return Ok(false);
        };
        let locked = self.locked("errordialogs");
        let target = match (locked, frame.me) {
            (true, me) => self.error_locker.or(me).or(self.world.current_card),
            (false, me) => me,
        };
        let target = target.filter(|t| self.world.get(*t).is_some());
        let Some(target) = target else {
            return Ok(false);
        };
        if self.find_handler(target, "errorDialog", None).is_none() {
            return Ok(false);
        }
        // As OpenXTalk's: a code, the line, the column, and a hint. The
        // engine has no error codes, so that is 0. What a script throws
        // comes as it threw it.
        let by_script = !self.frames.last().is_some_and(|f| f.handler.trusted);
        let line = frame.pc.checked_sub(1);
        let line = line.and_then(|pc| frame.handler.lines.get(pc));
        let text = match thrown && by_script {
            true => err.message.clone(),
            false => format!("0,{},0,{}", line.map_or(0, |l| l + 1), err.message),
        };
        self.abort();
        self.unlock_clipboard(host);
        self.end_locks()?;
        self.in_error_dialog = true;
        self.send_in_stack(target, "errorDialog", vec![Value::from(text)], true)?;
        Ok(true)
    }

    /// `the recentCards` (long ids) or `the recentNames` (short names), this
    /// card first, of one stack or of all (HIS-4).
    fn recent_cards(&self, which: &str, stack: Option<ObjId>) -> String {
        let form = match which.eq_ignore_ascii_case("recentcards") {
            true => "long id",
            false => "short name",
        };
        let mut cards: Vec<ObjId> = self.history.cards().collect();
        // Before any card change, the one shown is the only one visited.
        if cards.is_empty() {
            cards.extend(self.world.current_card);
        }
        let lines: Vec<String> = cards
            .into_iter()
            .filter(|c| stack.is_none() || self.world.stack_of(*c) == stack)
            .filter_map(|c| self.world.name_form(c, form))
            .collect();
        lines.join("\n")
    }

    /// Stop everything, keeping the prompt's variables. While a script is
    /// paused for the debugger, only what runs on top of it.
    fn abort(&mut self) {
        let floor = self.debug_floor();
        if floor > 0 {
            self.waits.retain(|(depth, _)| *depth <= floor);
            self.reply = None;
            while self.frames.len() > floor {
                self.pop_frame();
            }
            return;
        }
        self.waits.clear();
        self.pending_close = None;
        self.passed_out = None;
        self.reply = None;
        // Pop one by one, so variables borrowed by `do` go home first.
        while self.frames.len() > 1 {
            self.pop_frame();
        }
        if let Some(first) = self.pop_frame() {
            if first.is_main {
                self.main_locals = first.locals;
            }
        }
    }

    // ----- variables -------------------------------------------------------

    fn lookup_var(&self, key: &str) -> Option<Value> {
        // ENV-2: global everywhere, with no declaration; empty if not set.
        if key.starts_with('$') {
            return Some(self.globals.get(key).cloned().unwrap_or_default());
        }
        let frame = self.frames.last()?;
        if frame.globals.contains(key) {
            self.globals.get(key).cloned()
        } else if let Some(place) = self.script_local(key) {
            self.script_local_value(&place, key).cloned()
        } else {
            frame.locals.get(key).cloned()
        }
    }

    /// Where the variable `key` lives, when it is declared with `local`
    /// outside the handlers of the running code's script and the handler has
    /// no local of its own by that name (VAR-2).
    fn script_local(&self, key: &str) -> Option<ScriptLocal> {
        let frame = self.frames.last()?;
        if frame.locals.contains_key(key) {
            return None;
        }
        match (frame.me, &frame.part) {
            (Some(me), Some(part)) => {
                let def = self.world.parts.get(&**part)?;
                def.locals
                    .contains_key(key)
                    .then(|| ScriptLocal::Part(me, Rc::clone(part)))
            }
            // BHV-4: a behavior's script locals, this object's own copy.
            (Some(me), None) if frame.script_of.is_some() => {
                let b = frame.script_of?;
                self.world
                    .get(b)?
                    .script_locals
                    .contains_key(key)
                    .then_some(ScriptLocal::Behavior(me, b))
            }
            (Some(me), None) => self
                .world
                .get(me)?
                .script_locals
                .contains_key(key)
                .then_some(ScriptLocal::Object(me)),
            (None, _) => {
                // Code from `do` belongs to the handler that ran it. The
                // loose statements themselves have these as their own.
                let mut handler = self.frames.last()?;
                while handler.borrows {
                    handler = self.frames.get(handler.lender)?;
                }
                let shared =
                    self.loose_locals.contains(key) && !handler.is_main && !handler.handler.trusted;
                shared.then_some(ScriptLocal::Loose)
            }
        }
    }

    fn script_local_value(&self, place: &ScriptLocal, key: &str) -> Option<&Value> {
        match place {
            ScriptLocal::Object(id) => self.world.get(*id)?.script_locals.get(key),
            ScriptLocal::Part(id, part) => {
                let own = self.world.get(*id)?.part_locals.get(&**part);
                own.and_then(|locals| locals.get(key))
                    .or_else(|| self.world.parts.get(&**part)?.locals.get(key))
            }
            ScriptLocal::Behavior(id, b) => {
                let own = self.world.get(*id)?.behavior_locals.get(b);
                own.and_then(|locals| locals.get(key))
                    .or_else(|| self.world.get(*b)?.script_locals.get(key))
            }
            ScriptLocal::Loose => match self.loose_frame() {
                Some(i) => self.frames[i].locals.get(key),
                None => self.main_locals.get(key),
            },
        }
    }

    /// The same, to change it. The slot is made if it isn't there yet.
    fn script_local_mut(&mut self, place: ScriptLocal, key: String) -> Option<&mut Value> {
        Some(match place {
            ScriptLocal::Object(id) => {
                let o = self.world.get_unseen(id)?;
                o.script_locals.entry(key).or_default()
            }
            ScriptLocal::Part(id, part) => {
                let first = self.world.parts.get(&*part)?.locals.get(&key).cloned();
                let o = self.world.get_unseen(id)?;
                let locals = o.part_locals.entry(part.to_string()).or_default();
                locals.entry(key).or_insert(first.unwrap_or_default())
            }
            ScriptLocal::Behavior(id, b) => {
                let first = self.world.get(b)?.script_locals.get(&key).cloned();
                let o = self.world.get_unseen(id)?;
                let locals = o.behavior_locals.entry(b).or_default();
                locals.entry(key).or_insert(first.unwrap_or_default())
            }
            ScriptLocal::Loose => {
                let locals = match self.loose_frame() {
                    Some(i) => &mut self.frames[i].locals,
                    None => &mut self.main_locals,
                };
                locals.entry(key).or_default()
            }
        })
    }

    /// The delimiters of the running handler (DLM-3), or the defaults.
    fn delims(&self) -> &chunk::Delims {
        self.frames
            .last()
            .map(|f| &f.delims)
            .unwrap_or(&self.default_delims)
    }

    /// The frame holding the loose statements' variables while they run:
    /// their own, or that of a `do` which has borrowed them (DO-1).
    fn loose_frame(&self) -> Option<usize> {
        let main = self.frames.iter().position(|f| f.is_main)?;
        Some(self.holder_of(main))
    }

    /// The frame that has a handler's variables now: code it runs with `do`
    /// borrows them (DO-1), and so does `debugDo` (DBG-13), which can lend
    /// them again.
    fn holder_of(&self, level: usize) -> usize {
        let mut holder = level;
        for (i, frame) in self.frames.iter().enumerate().skip(level + 1) {
            if frame.borrows && frame.lender == holder {
                holder = i;
            }
        }
        holder
    }

    /// Constants first, then variables. A name that is neither evaluates to
    /// itself, as in classic HyperTalk (spec VAL-8 is still open).
    /// A variable's whole value, so an array stays an array. Constants come
    /// first; a name that is neither evaluates to itself, as in classic
    /// HyperTalk.
    fn read_value(&self, name: &str) -> Value {
        let value = constant(name);
        if let Some(c) = value.clone().filter(|_| !gives_way(name)) {
            // `true` and `false` are strictly booleans (TYP-3).
            if matches!(c.as_str(), "true" | "false") {
                return Value::typed(c, Kind::Boolean);
            }
            return Value::Text(c);
        }
        // A constant that gives way to a variable (TBL-12) is read only
        // when no variable of that name has a value.
        self.lookup_var(&name.to_lowercase())
            .or_else(|| value.map(Value::Text))
            .unwrap_or_else(|| Value::Text(name.to_string()))
    }

    /// The program's environment (ENV-1) and the words it was started with
    /// (ENV-3), as global variables.
    fn read_environment(&mut self, host: &mut dyn Host) {
        self.environment_read = true;
        for (name, value) in host.env_vars() {
            let name = format!("${name}");
            let key = name.to_lowercase();
            self.global_names.entry(key.clone()).or_insert(name);
            self.globals.entry(key).or_insert_with(|| value.into());
        }
    }

    /// Note a change to an environment variable, by the name as written.
    fn environment_touched(&mut self, name: &str) {
        let key = name.to_lowercase();
        self.global_names
            .entry(key.clone())
            .or_insert_with(|| name.to_string());
        self.environment_changed.push(key);
    }

    /// ENV-2: the programs scripts start have what scripts changed.
    fn tell_environment(&mut self, host: &mut dyn Host) {
        for key in std::mem::take(&mut self.environment_changed) {
            let value = self.globals.get(&key).map(|v| v.text().to_string());
            let name = match value {
                Some(_) => self.global_names.get(&key).cloned(),
                None => self.global_names.remove(&key),
            };
            let name = name.unwrap_or(key)[1..].to_string();
            // `$1` is the command line's, no environment variable.
            if !name.starts_with(|c: char| c.is_ascii_digit()) {
                self.environment.insert(name, value);
            }
        }
        host.set_env_vars(&self.environment);
    }

    /// The names of the running handler's variables (LST-2): parameters,
    /// its own, the script locals it sees, and the globals it declared, each
    /// a line's text by commas. Our lists are in alphabetical order.
    fn variable_names(&self) -> [String; 4] {
        // In `do` and `debugDo`, of the handler whose variables they use.
        let Some(newest) = self.frames.len().checked_sub(1) else {
            return Default::default();
        };
        let frame = &self.frames[newest];
        let mut writer = newest;
        while self.frames[writer].borrows {
            writer = self.frames[writer].lender;
        }
        let handler = &self.frames[writer].handler;
        // Variables are kept in lowercase; the code has them as written.
        let mut written: HashMap<String, String> = HashMap::new();
        for op in &handler.code {
            if let Op::Load(n)
            | Op::Store(n)
            | Op::StoreBefore(n)
            | Op::StoreAfter(n)
            | Op::Local(n)
            | Op::Global(n)
            | Op::PutChunk { name: n, .. }
            | Op::StoreElement { name: n, .. } = op
            {
                written.entry(n.to_lowercase()).or_insert_with(|| n.clone());
            }
        }
        let list = |keys: Vec<&String>| {
            let mut names: Vec<&String> = keys
                .into_iter()
                // Not the ones the compiler makes for itself.
                .filter(|k| k.chars().all(|c| c.is_alphanumeric() || c == '_'))
                .map(|k| {
                    let global = self.global_names.get(k);
                    written.get(k).or(global).unwrap_or(k)
                })
                .collect();
            names.sort_by_key(|n| n.to_lowercase());
            names
                .iter()
                .map(|n| n.as_str())
                .collect::<Vec<_>>()
                .join(",")
        };
        let params: Vec<String> = handler.params.iter().map(|p| p.to_lowercase()).collect();
        let is_param = |k: &str| params.iter().any(|p| p.trim_start_matches('@') == k);
        let shared: Vec<&String> = match (frame.me, &frame.part, frame.script_of) {
            (Some(_), Some(part), _) => match self.world.parts.get(&**part) {
                Some(def) => def.locals.keys().collect(),
                None => Vec::new(),
            },
            (Some(me), None, script_of) => match self.world.get(script_of.unwrap_or(me)) {
                Some(object) => object.script_locals.keys().collect(),
                None => Vec::new(),
            },
            (None, ..) => self.loose_locals.iter().collect(),
        };
        [
            handler.params.join(","),
            list(frame.locals.keys().filter(|k| !is_param(k)).collect()),
            list(shared),
            list(frame.globals.iter().collect()),
        ]
    }

    /// `randomBytes(count)` (RND-1).
    fn push_random_bytes(&mut self, args: &[Value], host: &mut dyn Host) -> Result<(), XtError> {
        let [count] = args else {
            return Err(XtError::new("randomBytes needs how many bytes to make"));
        };
        let count = to_number(count.text())?.trunc();
        if count > 100_000_000.0 {
            return Err(XtError::new("randomBytes makes at most 100 million bytes"));
        }
        // Fewer than none is none, as in OpenXTalk.
        let bytes = self.random_bytes(count.max(0.0) as usize, host);
        self.push(Value::from(bytes));
        Ok(())
    }

    /// `uuid([type [, namespace, name]])` (RND-2).
    fn push_uuid(&mut self, args: &[Value], host: &mut dyn Host) -> Result<(), XtError> {
        let kind = args.first().map_or("", |v| v.text()).trim().to_lowercase();
        let (version, mut bytes) = match kind.as_str() {
            "" | "random" => (4, self.random_bytes(16, host)),
            "md5" | "sha1" => {
                let [_, space, part] = args else {
                    return Err(XtError::new(format!(
                        "uuid(\"{kind}\") needs a namespace, itself a UUID, and a name"
                    )));
                };
                let digits: String = space.text().trim().split('-').collect();
                let space: Option<Vec<u8>> = (digits.len() == 32 && digits.is_ascii())
                    .then(|| {
                        let pair =
                            |i: usize| u8::from_str_radix(&digits[2 * i..2 * i + 2], 16).ok();
                        (0..16).map(pair).collect()
                    })
                    .flatten();
                let mut text = space
                    .ok_or_else(|| XtError::new(format!("\"{}\" isn't a UUID", args[1].text())))?;
                text.extend(part.bytes().iter());
                match kind.as_str() {
                    "md5" => (3, crate::digest::md5(&text)),
                    _ => (5, crate::digest::sha1(&text)),
                }
            }
            _ => {
                return Err(XtError::new(format!(
                    "uuid makes \"random\", \"md5\", or \"sha1\" identifiers, not \"{kind}\""
                )))
            }
        };
        bytes.truncate(16);
        // OpenXTalk swaps these two bytes of an identifier made from a name
        // (OXT-Beyond 9.7.1, 2026-12-25), so what a script there has stored
        // is found again; the standard (RFC 9562) doesn't.
        if version != 4 {
            bytes.swap(6, 7);
        }
        // The version and the variant have fixed places.
        bytes[6] = bytes[6] & 0x0f | version << 4;
        bytes[8] = bytes[8] & 0x3f | 0x80;
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        self.push(format!(
            "{}-{}-{}-{}-{}",
            &hex[..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..]
        ));
        Ok(())
    }

    /// RND-1: bytes no one can guess: the host gives a secret start once
    /// (its `randomSeed`), and SHA-512 makes as many as are wanted from it,
    /// changing it each time so earlier ones can't be worked out later. With
    /// a host that has no such seed they are only as good as `random`, and
    /// the host gets a warning.
    fn random_bytes(&mut self, count: usize, host: &mut dyn Host) -> Vec<u8> {
        let mut seed = match self.random_seed.take() {
            Some(seed) => seed,
            None => {
                let mut seed: Vec<u8> = self.next_random().to_le_bytes().to_vec();
                match host.host_info("randomSeed") {
                    Some(secret) => seed.extend(secret.as_bytes()),
                    None => self.warn(
                        "This host has no secure random numbers, so randomBytes and uuid could be guessed"
                            .to_string(),
                        host,
                    ),
                }
                seed
            }
        };
        let mut bytes = Vec::with_capacity(count + 64);
        let start = seed.len();
        let mut block = 0u64;
        while bytes.len() < count {
            seed.truncate(start);
            seed.extend(block.to_le_bytes());
            bytes.extend(crate::digest::sha512(&seed));
            block += 1;
        }
        seed.truncate(start);
        seed.extend(b"next");
        self.random_seed = Some(crate::digest::sha512(&seed));
        bytes.truncate(count);
        bytes
    }

    /// `merge(text)` (MRG-1): `[[expression]]` becomes its value, and
    /// `<?statements?>` what they return, in the running handler's own
    /// variables. What can't be understood, or fails, is left as it is, as
    /// OpenXTalk leaves it. Each piece is a call of its own, so its script
    /// may wait or call handlers.
    fn merge(&mut self, args: &[Value]) -> Result<(), XtError> {
        let [text] = args else {
            return Err(XtError::new(format!(
                "merge expects 1 argument(s) but got {}",
                args.len()
            )));
        };
        let mut pieces = Vec::new();
        for piece in merge_pieces(text.text()) {
            pieces.push(match piece {
                MergePiece::Text(text) => Expr::Literal(text.to_string()),
                MergePiece::Script(source, original) => Expr::Call {
                    name: MERGE_PIECE.to_string(),
                    args: vec![Expr::Literal(source), Expr::Literal(original.to_string())],
                },
            });
        }
        // Joined in pairs, so a long text doesn't make a deep expression.
        while pieces.len() > 1 {
            let mut joined = Vec::with_capacity(pieces.len().div_ceil(2));
            let mut all = pieces.into_iter();
            while let Some(left) = all.next() {
                joined.push(match all.next() {
                    Some(right) => Expr::Binary {
                        op: BinOp::Concat,
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                    None => left,
                });
            }
            pieces = joined;
        }
        let Some(all) = pieces.pop() else {
            self.push(String::new());
            return Ok(());
        };
        let body = vec![Stmt {
            line: 0,
            kind: StmtKind::Return(Some(all)),
        }];
        self.push_borrowing_frame(compile_handler("<merge>", &[], &body), true)?;
        Ok(())
    }

    /// One `[[...]]` or `<?...?>`: its script, and how it was written.
    fn merge_piece(&mut self, args: &[Value]) -> Result<(), XtError> {
        let (source, original) = (args[0].text(), args[1].text());
        let whole = Expr::Literal(original.to_string());
        let script = match parse_script_with(source, &self.part_names()) {
            Ok(script) if script.handlers.is_empty() => script,
            _ => {
                self.push(original);
                return Ok(());
            }
        };
        // Only `[[...]]` starts with `[`, and holds one expression.
        let one =
            matches!(script.main.as_slice(), [s] if matches!(s.kind, StmtKind::Return(Some(_))));
        if original.starts_with('[') && !one {
            self.push(original);
            return Ok(());
        }
        let body = vec![Stmt {
            line: 0,
            kind: StmtKind::Try {
                body: script.main,
                var: None,
                catch_body: vec![Stmt {
                    line: 0,
                    kind: StmtKind::Return(Some(whole)),
                }],
                finally_body: Vec::new(),
            },
        }];
        self.push_borrowing_frame(compile_handler("<merge>", &[], &body), true)?;
        Ok(())
    }

    /// Is this variable, about to change, a global here?
    fn is_global(&mut self, name: &str, key: &str) -> bool {
        if key.starts_with('$') {
            self.environment_touched(name);
            return true;
        }
        self.frames.last().is_some_and(|f| f.globals.contains(key))
    }

    /// Take a variable's value out of it, leaving it unset. The value is
    /// empty if the variable was never set.
    fn take_var(&mut self, name: &str) -> Value {
        let key = name.to_lowercase();
        let is_global = self.is_global(name, &key);
        let taken = if is_global {
            self.globals.remove(&key)
        } else if let Some(place) = self.script_local(&key) {
            // A script local stays declared: take its value, leave empty.
            self.script_local_mut(place, key).map(std::mem::take)
        } else {
            self.frame_mut().locals.remove(&key)
        };
        taken.unwrap_or_default()
    }

    /// Pop `depth` keys, the last one on top, as text.
    fn pop_keys(&mut self, depth: usize) -> Result<Vec<String>, XtError> {
        let mut keys = Vec::with_capacity(depth);
        for _ in 0..depth {
            keys.push(self.pop()?);
        }
        keys.reverse();
        Ok(keys)
    }

    /// The stored text of a variable, or empty if it was never assigned.
    fn stored(&self, name: &str) -> String {
        self.lookup_var(&name.to_lowercase())
            .unwrap_or_default()
            .into_text()
    }

    fn write_var(&mut self, name: &str, value: impl Into<Value>) {
        let value = value.into();
        let key = name.to_lowercase();
        let is_global = self.is_global(name, &key);
        if is_global {
            self.globals.insert(key, value);
        } else if let Some(place) = self.script_local(&key) {
            if let Some(slot) = self.script_local_mut(place, key) {
                *slot = value;
            }
        } else {
            self.frame_mut().locals.insert(key, value);
        }
    }
}

/// The inner function that runs a piece of `merge`; no script can write it.
const MERGE_PIECE: &str = "$mergepiece";

/// A part of a text given to `merge`: as it is, or a script to run and what
/// it was written as.
enum MergePiece<'a> {
    Text(&'a str),
    Script(String, &'a str),
}

fn merge_pieces(text: &str) -> Vec<MergePiece<'_>> {
    let mut pieces = Vec::new();
    // `done` is up to where the text is in pieces, `from` where to look.
    let (mut done, mut from) = (0, 0);
    while let Some(at) = text[from..].find(['[', '<']).map(|i| i + from) {
        let rest = &text[at..];
        let len = if let Some(inner) = rest.strip_prefix("[[") {
            // The first `]]` that closes no bracket of the expression's
            // own: `[[tNames[1]]]`.
            let mut open = 0;
            inner
                .bytes()
                .enumerate()
                .find(|(i, b)| {
                    match b {
                        b'[' => open += 1,
                        b']' if open > 0 => open -= 1,
                        b']' => return inner[i + 1..].starts_with(']'),
                        _ => {}
                    }
                    false
                })
                .map(|(i, _)| i + 4)
        } else {
            let inner = rest.strip_prefix("<?");
            inner.and_then(|inner| inner.find("?>")).map(|i| i + 4)
        };
        let Some(len) = len else {
            from = at + 1;
            continue;
        };
        let inner = &rest[2..len - 2];
        let source = match rest.starts_with('[') {
            true => format!("return {inner}"),
            false => inner.to_string(),
        };
        pieces.push(MergePiece::Text(&text[done..at]));
        pieces.push(MergePiece::Script(source, &rest[..len]));
        done = at + len;
        from = done;
    }
    pieces.push(MergePiece::Text(&text[done..]));
    pieces
}

// ----- messages ----------------------------------------------------------------

/// A unit of time in seconds.
fn unit_seconds(unit: WaitUnit, n: f64) -> f64 {
    match unit {
        WaitUnit::Ticks => n / 60.0,
        WaitUnit::Seconds => n,
        WaitUnit::Milliseconds => n / 1000.0,
        WaitUnit::Microseconds => n / 1_000_000.0,
    }
}

/// Split a message given to `send` into its name and parameters (TMR-5):
/// `"setScore 10, Ada"` is `setScore` with `10` and `Ada`. The parameters
/// are separated by commas; quotes around one are removed. (LiveCode
/// evaluates each as an expression; this simpler form is Provisional.)
fn split_message(message: &str) -> Result<(String, Vec<Value>), XtError> {
    let message = message.trim();
    let (name, rest) = match message.find(char::is_whitespace) {
        Some(at) => (&message[..at], message[at..].trim()),
        None => (message, ""),
    };
    if name.is_empty() {
        return Err(XtError::new("Send needs a message name"));
    }
    let args = if rest.is_empty() {
        Vec::new()
    } else {
        rest.split(',')
            .map(|a| {
                let a = a.trim();
                let a = a
                    .strip_prefix('"')
                    .and_then(|x| x.strip_suffix('"'))
                    .unwrap_or(a);
                Value::from(a)
            })
            .collect()
    };
    Ok((name.to_string(), args))
}

// ----- values ----------------------------------------------------------------

/// The element of `value` at `keys`, if every step is an array that has it.
fn element_at<'a>(value: &'a Value, keys: &[String]) -> Option<&'a Value> {
    let mut current = value;
    for key in keys {
        current = current.as_array()?.get(key)?;
    }
    Some(current)
}

/// Store `value` at `keys` inside `target`, turning `target` and every step
/// on the way into an array where it is not one (ARR-2). `before` and
/// `after` join text to the element's text.
fn store_at(target: &mut Value, keys: &[String], value: Value, placement: Placement) {
    let Some((first, rest)) = keys.split_first() else {
        *target = value;
        return;
    };
    if !target.is_array() {
        *target = Value::from(Array::new());
    }
    if let Value::Array(rc) = target {
        let slot = Rc::make_mut(rc).entry_mut(first);
        if rest.is_empty() {
            *slot = match placement {
                Placement::Into => value,
                Placement::Before => Value::from(format!("{}{}", value.text(), slot.text())),
                Placement::After => Value::from(format!("{}{}", slot.text(), value.text())),
            };
        } else {
            store_at(slot, rest, value, placement);
        }
    }
}

/// Remove the element at `keys` inside `target`, if it is there.
fn remove_at(target: &mut Value, keys: &[String]) {
    let Some((first, rest)) = keys.split_first() else {
        return;
    };
    if let Value::Array(rc) = target {
        let array = Rc::make_mut(rc);
        if rest.is_empty() {
            array.remove(first);
        } else if let Some(child) = array.get_mut(first) {
            remove_at(child, rest);
        }
    }
}

/// `JSONToArray(json)` and `ArrayToJSON(value [, forceRootType [, pretty]])`
/// (JSN-6), as in OpenXTalk's JSON library. `forceRootType` is `object`,
/// `array`, or empty; `pretty` is true for prettified text, minified
/// otherwise. Returns `None` for any other name.
/// The functions on binary data (BIN-5 to BIN-7): `base64Encode`,
/// `base64Decode`, `numToByte`, `byteToNum`, `textEncode`, `textDecode`.
/// `None` for any other name.
fn binary_function(name: &str, args: &[Value]) -> Result<Option<Value>, XtError> {
    let lname = name.to_lowercase();
    let want = |n: usize| -> Result<(), XtError> {
        if args.len() == n {
            Ok(())
        } else {
            Err(XtError::new(format!(
                "{name} expects {n} argument(s) but got {}",
                args.len()
            )))
        }
    };
    Ok(Some(match lname.as_str() {
        "base64encode" => {
            want(1)?;
            Value::from(crate::base64::encode(&args[0].bytes()))
        }
        "base64decode" => {
            want(1)?;
            Value::from(crate::base64::decode(args[0].text())?)
        }
        // URL-6: on bytes, so text goes as one byte a character when it
        // can (BIN-3); decoding gives data, which `textDecode` turns into
        // UTF-8 text.
        "urlencode" => {
            want(1)?;
            Value::from(url_encode(&args[0].bytes()))
        }
        "urldecode" => {
            want(1)?;
            Value::from(url_decode(&args[0].bytes()))
        }
        "binaryencode" => {
            if args.is_empty() {
                return Err(XtError::new("binaryEncode needs a format list"));
            }
            Value::from(crate::binfmt::encode(args[0].text(), &args[1..])?)
        }
        // Reached only when the arguments after the data are not all
        // variable names; the usual form is compiled on its own (BIN-11).
        "binarydecode" => {
            return Err(XtError::new(
                "binaryDecode needs a format list, the data, and then variable names to put the values in",
            ))
        }
        "numtobyte" => {
            want(1)?;
            let n = to_number(args[0].text())?;
            // As in LiveCode, only the low 8 bits count.
            Value::from(vec![(n.trunc() as i64).rem_euclid(256) as u8])
        }
        "bytetonum" => {
            want(1)?;
            // Strictly an integer, as in OpenXTalk (TYP-3).
            match args[0].bytes().first() {
                Some(b) => Value::typed(b.to_string(), Kind::Integer),
                None => Value::default(),
            }
        }
        "drawingsvgcompile" => {
            want(1)?;
            crate::svg::compile(&args[0])?
        }
        "textencode" | "textdecode" => {
            if args.is_empty() || args.len() > 2 {
                return Err(XtError::new(format!(
                    "{name} expects 1 or 2 argument(s) but got {}",
                    args.len()
                )));
            }
            let encoding = args
                .get(1)
                .map(|v| v.text().to_string())
                .unwrap_or_else(|| "UTF-8".into());
            if lname == "textencode" {
                Value::from(crate::base64::text_encode(args[0].text(), &encoding)?)
            } else {
                Value::from(crate::base64::text_decode(&args[0].bytes(), &encoding)?)
            }
        }
        _ => return Ok(None),
    }))
}

fn json_function(name: &str, args: &[Value]) -> Result<Option<Value>, XtError> {
    let lname = name.to_lowercase();
    let arity = |min: usize, max: usize| {
        if args.len() < min || args.len() > max {
            Err(XtError::new(format!(
                "{name} expects {min} to {max} argument(s) but got {}",
                args.len()
            )))
        } else {
            Ok(())
        }
    };
    match lname.as_str() {
        "jsontoarray" => {
            arity(1, 1)?;
            Ok(Some(json::from_json(args[0].text())?))
        }
        "arraytojson" => {
            arity(1, 3)?;
            let root = match args.get(1).map(|a| a.text().trim().to_lowercase()) {
                None => None,
                Some(r) if r.is_empty() => None,
                Some(r) if r == "object" => Some(json::Root::Object),
                Some(r) if r == "array" => Some(json::Root::Array),
                Some(r) => {
                    return Err(XtError::new(format!(
                        "ArrayToJSON's root type is object, array, or empty, not \"{r}\""
                    )))
                }
            };
            let pretty = match args.get(2).map(|a| a.text().trim().to_lowercase()) {
                None => false,
                Some(p) if p.is_empty() || p == "false" => false,
                Some(p) if p == "true" => true,
                Some(p) => {
                    return Err(XtError::new(format!(
                        "ArrayToJSON's pretty setting is true or false, not \"{p}\""
                    )))
                }
            };
            let layout = if pretty {
                json::Layout::Prettified
            } else {
                json::Layout::Minified
            };
            Ok(Some(Value::from(json::to_json(&args[0], layout, root))))
        }
        _ => Ok(None),
    }
}

/// `split` (ARR-10): cut `text` at each `primary` into elements 1, 2, ...
/// A delimiter at the very end makes no empty last element, as with items
/// and lines. With `secondary`, each piece is cut at its first `secondary`
/// into a key and a value; a piece without one is a key with an empty value.
fn split_text(text: &str, primary: &str, secondary: Option<&str>) -> Result<Array, XtError> {
    if primary.is_empty() || secondary.is_some_and(str::is_empty) {
        return Err(XtError::new("split needs delimiters that are not empty"));
    }
    let mut pieces: Vec<&str> = if text.is_empty() {
        Vec::new()
    } else {
        text.split(primary).collect()
    };
    if text.ends_with(primary) {
        pieces.pop();
    }
    let mut array = Array::new();
    match secondary {
        None => {
            for (i, piece) in pieces.iter().enumerate() {
                array.set(&(i + 1).to_string(), Value::from(*piece));
            }
        }
        Some(second) => {
            for piece in pieces {
                let (key, value) = piece.split_once(second).unwrap_or((piece, ""));
                array.set(key, Value::from(value));
            }
        }
    }
    Ok(array)
}

/// `combine` (ARR-11): join the elements, in key order, with `primary`; with
/// `secondary`, join each key and its value with it first. An element that
/// is itself an array counts as empty text.
fn combine_array(array: &Array, primary: &str, secondary: Option<&str>) -> Result<String, XtError> {
    if primary.is_empty() || secondary.is_some_and(str::is_empty) {
        return Err(XtError::new("combine needs delimiters that are not empty"));
    }
    let parts: Vec<String> = array
        .iter()
        .map(|(key, value)| match secondary {
            Some(second) => format!("{key}{second}{}", value.text()),
            None => value.text().to_string(),
        })
        .collect();
    Ok(parts.join(primary))
}

/// The name of a delimiter property, as an error message writes it (DLM-1).
fn delimiter_word(name: &str) -> Option<&'static str> {
    Some(match name {
        "itemdelimiter" => "itemDelimiter",
        "linedelimiter" => "lineDelimiter",
        "columndelimiter" => "columnDelimiter",
        "rowdelimiter" => "rowDelimiter",
        _ => return None,
    })
}

/// `combine ... by row|column` (DLM-2), as in OpenXTalk, which allows only
/// numbered keys: the elements in number order. By row they are the rows,
/// joined by the rowDelimiter; by column each is a column, its cells one a
/// row, and row k of the table is cell k of every column, joined by the
/// columnDelimiter.
fn combine_table(array: &Array, column: bool, d: &chunk::Delims) -> Result<String, XtError> {
    let mut keyed = Vec::new();
    for (key, value) in array.iter() {
        let Ok(n) = key.trim().parse::<i64>() else {
            return Err(XtError::new(
                "combine by row or column needs an array whose keys are numbers",
            ));
        };
        keyed.push((n, value.text().to_string()));
    }
    keyed.sort_by_key(|(n, _)| *n);
    if !column {
        let rows: Vec<String> = keyed.into_iter().map(|(_, v)| v).collect();
        return Ok(rows.join(&d.row));
    }
    let columns: Vec<Vec<String>> = keyed
        .iter()
        .map(|(_, v)| chunk::pieces(v, ChunkKind::Row, d))
        .collect();
    let height = columns.iter().map(Vec::len).max().unwrap_or(0);
    let rows: Vec<String> = (0..height)
        .map(|r| {
            columns
                .iter()
                .map(|c| c.get(r).map(String::as_str).unwrap_or(""))
                .collect::<Vec<_>>()
                .join(&d.column)
        })
        .collect();
    Ok(rows.join(&d.row))
}

fn bool_text(b: bool) -> String {
    if b { "true" } else { "false" }.to_string()
}

/// A menu's items as a view: each with its `label`, `depth`, `separator`,
/// `enabled`, `checked` (`true`, `false`, or empty), `shortcut`,
/// `mnemonic`, `line`, and `path` (MNU-1).
fn menu_view(text: &str) -> Value {
    let flag = |b: bool| Value::from(if b { "true" } else { "false" });
    let items = menus::parse_menu(text).into_iter().map(|i| {
        let mut a = Array::new();
        a.set("label", Value::from(i.label));
        a.set("depth", Value::from(i.depth.to_string()));
        a.set("separator", flag(i.separator));
        a.set("enabled", flag(i.enabled));
        a.set(
            "checked",
            Value::from(i.checked.map_or("", |c| if c { "true" } else { "false" })),
        );
        // MNU-36: `!r` and `!u` items, marked with a diamond.
        a.set("radio", flag(i.radio));
        a.set(
            "shortcut",
            Value::from(i.shortcut.clone().unwrap_or_default()),
        );
        // MNU-41: the keys held with it, such as `command,shift`.
        a.set("modifiers", Value::from(i.modifiers.join(",")));
        a.set(
            "mnemonic",
            Value::from(i.mnemonic.map(String::from).unwrap_or_default()),
        );
        a.set("line", Value::from(i.line.to_string()));
        a.set("path", Value::from(i.path));
        Value::from(a)
    });
    Value::from(Array::from_list(items))
}

/// Values as text, for code that works on text (built-in functions).
fn texts(values: &[Value]) -> Vec<String> {
    values.iter().map(|v| v.text().to_string()).collect()
}

/// A value as `:vars` shows it: the text, or a note that it is an array.
fn describe_value(value: &Value) -> String {
    match value {
        Value::Text(text) | Value::Typed(text, _) => text.clone(),
        Value::Array(array) => format!("(an array of {} entries)", array.len()),
        Value::Data(data) => format!("(binary data, {} bytes)", data.as_bytes().len()),
    }
}

/// The value of a constant, if `name` is one. Constants are case-insensitive.
/// `return`, `cr`, `linefeed`, and `lf` are all the same character: a newline
/// (a line feed), not a carriage return, as in OpenXTalk and xBuilder.
/// `crlf` is a carriage return followed by a line feed. `eof` is the
/// end-of-transmission character (ASCII 4) and `null` is ASCII 0, as in LiveCode.
pub(crate) fn constant(name: &str) -> Option<String> {
    let value = match name.to_lowercase().as_str() {
        "empty" => String::new(),
        "space" => " ".to_string(),
        "tab" => "\t".to_string(),
        "return" | "cr" | "linefeed" | "lf" => "\n".to_string(),
        "crlf" => "\r\n".to_string(),
        "formfeed" => "\u{c}".to_string(),
        // A line break inside a table's cell, which doesn't start a row
        // (TBL-11): the vertical tab, as FileMaker exports one.
        // `sr` is its short form, as `cr` and `lf` are (TBL-12).
        "softreturn" | "sr" => "\u{b}".to_string(),
        "eof" | "endoffile" => "\u{4}".to_string(),
        "null" => "\u{0}".to_string(),
        "backslash" => "\\".to_string(),
        "slash" => "/".to_string(),
        "quote" => "\"".to_string(),
        "comma" => ",".to_string(),
        "colon" => ":".to_string(),
        "true" => "true".to_string(),
        "false" => "false".to_string(),
        "pi" => format_number(std::f64::consts::PI),
        "zero" => "0".to_string(),
        "one" => "1".to_string(),
        "two" => "2".to_string(),
        "three" => "3".to_string(),
        "four" => "4".to_string(),
        "five" => "5".to_string(),
        "six" => "6".to_string(),
        "seven" => "7".to_string(),
        "eight" => "8".to_string(),
        "nine" => "9".to_string(),
        "ten" => "10".to_string(),
        "infinity" => "inf".to_string(),
        "scrollbarfactor" => "65535".to_string(),
        _ => return None,
    };
    Some(value)
}

/// A path as it is when absolute, else from `folder`.
fn path_from(folder: &str, path: &str) -> String {
    let b = path.as_bytes();
    let absolute = path.starts_with('/')
        || path.starts_with('~')
        || path.starts_with('\\')
        || (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':');
    if path.is_empty() || absolute || folder.is_empty() {
        return path.to_string();
    }
    format!("{}/{path}", folder.trim_end_matches('/'))
}

/// The ops after `RevertRead` that a stack not reverted skips.
const REVERT_OPS: usize = 4;

/// The words for an object or its text that `the functionNames` has too, as
/// in OpenXTalk (LST-1): `the target`, `the templateButton`.
const NAMED_OBJECTS: &[&str] = &[
    "me",
    "owner",
    "selection",
    "target",
    "templateAudioClip",
    "templateButton",
    "templateCard",
    "templateField",
    "templateGraphic",
    "templateGroup",
    "templateImage",
    "templatePlayer",
    "templateScrollbar",
    "templateStack",
    "templateVideoClip",
];

/// The constants, as `the constantNames` lists them (LST-1). The last lines
/// are OpenXTalk's too, but stand for themselves here, as any word does that
/// is no variable: `set the cursor to watch` (CST-2).
pub(crate) const CONSTANT_NAMES: &[&str] = &[
    "backslash",
    "colon",
    "comma",
    "cr",
    "crlf",
    "empty",
    "endoffile",
    "eof",
    "false",
    "formfeed",
    "lf",
    "linefeed",
    "null",
    "pi",
    "quote",
    "return",
    "slash",
    "softreturn",
    "space",
    "sr",
    "tab",
    "true",
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "infinity",
    "scrollbarfactor",
    "arrow",
    "busy",
    "clock",
    "cross",
    "hand",
    "help",
    "ibeam",
    "none",
    "plus",
    "watch",
    "done",
    "down",
    "left",
    "right",
    "up",
];

/// Is this the name of a constant? Scripts cannot assign to constants.
/// libreXTalk's own constants, which OpenXTalk doesn't have, aren't counted:
/// they give way to variables (TBL-12).
pub(crate) fn is_constant(name: &str) -> bool {
    constant(name).is_some() && !gives_way(name)
}

/// Constants that give way to a variable of the same name: the name is the
/// variable wherever the script declares or sets one, and the constant
/// where no variable of that name has a value.
///
/// - libreXTalk's own (TBL-12): a script from OpenXTalk or LiveCode may
///   already use `sr` or `softReturn` as a variable, and must run unchanged.
/// - Those HyperCard didn't have (MHC-25, maintainer 2026-12-24): its
///   constants were colon, comma, down, empty, false, formFeed, lineFeed,
///   pi, quote, return, space, tab, true, up (HyperTalk Reference 2.4), so
///   a HyperCard script may use `cr` or `null` as a variable (HyperGASP
///   Tour 2.4 does). OpenXTalk refuses to set these, so no script that runs
///   there sets one, and giving way changes nothing for it.
fn gives_way(name: &str) -> bool {
    matches!(
        name.to_lowercase().as_str(),
        "sr" | "softreturn" | "cr" | "lf" | "crlf" | "eof" | "null" | "backslash" | "slash"
            // CST-2: newer here than scripts that use them as variables.
            | "endoffile" | "zero" | "one" | "two" | "three" | "four" | "five" | "six"
            | "seven" | "eight" | "nine" | "ten" | "infinity" | "scrollbarfactor"
    )
}

/// Does `text` match a wildcard `pattern` (FLT-1)? `*` is any run of
/// characters, `?` any one, `[abc]` one of those (`[a-z]` a range, `[!a]`
/// any but those), and every other character itself; case is ignored
/// unless `case_sensitive`. As LiveCode's filter patterns, as remembered.
fn wildcard_match(pattern: &str, text: &str, case_sensitive: bool) -> bool {
    let fold = |s: &str| -> Vec<char> {
        if case_sensitive {
            s.chars().collect()
        } else {
            s.to_lowercase().chars().collect()
        }
    };
    let (p, t) = (fold(pattern), fold(text));
    // Matching from (pattern, text) positions, remembering the last `*` to
    // retry from: linear in practice, with no recursion.
    let (mut pi, mut ti) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while ti < t.len() {
        let step = match p.get(pi) {
            Some('*') => {
                star = Some((pi, ti));
                pi += 1;
                continue;
            }
            Some('?') => Some(pi + 1),
            Some('[') => match class_match(&p, pi, t[ti]) {
                Some((true, end)) => Some(end),
                _ => None,
            },
            Some(c) if *c == t[ti] => Some(pi + 1),
            _ => None,
        };
        match (step, star) {
            (Some(next), _) => {
                pi = next;
                ti += 1;
            }
            (None, Some((sp, st))) => {
                pi = sp + 1;
                ti = st + 1;
                star = Some((sp, st + 1));
            }
            (None, None) => return false,
        }
    }
    p[pi..].iter().all(|c| *c == '*')
}

/// A `[...]` class at `p[start]`: whether `c` is in it, and where the
/// pattern goes on. `None` when there is no closing `]`, so `[` is itself.
fn class_match(p: &[char], start: usize, c: char) -> Option<(bool, usize)> {
    let mut i = start + 1;
    let negate = matches!(p.get(i), Some('!' | '^'));
    if negate {
        i += 1;
    }
    let mut found = false;
    let first = i;
    while i < p.len() && (p[i] != ']' || i == first) {
        if p.get(i + 1) == Some(&'-') && p.get(i + 2).is_some_and(|e| *e != ']') {
            if p[i] <= c && c <= p[i + 2] {
                found = true;
            }
            i += 3;
        } else {
            if p[i] == c {
                found = true;
            }
            i += 1;
        }
    }
    if i >= p.len() {
        return Some((c == '[', start + 1));
    }
    Some((found != negate, i + 1))
}

/// `text` with every `old` replaced by `new`, ignoring case unless
/// `case_sensitive` (TXT-1, TXT-4). Matching is on lowercase text, so it
/// works by characters, not bytes.
fn replace_text(text: &str, old: &str, new: &str, case_sensitive: bool) -> String {
    if old.is_empty() {
        return text.to_string();
    }
    if case_sensitive {
        return text.replace(old, new);
    }
    let chars: Vec<char> = text.chars().collect();
    let lower: Vec<char> = text.to_lowercase().chars().collect();
    let target: Vec<char> = old.to_lowercase().chars().collect();
    // Lowercasing can change the length of a few characters; then match
    // exactly instead.
    if lower.len() != chars.len() {
        return text.replace(old, new);
    }
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if lower[i..].starts_with(&target) {
            out.push_str(new);
            i += target.len();
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// Sort pieces by their keys, keeping equal ones in their order (TXT-2).
fn sort_pieces(
    pieces: Vec<String>,
    keys: &[String],
    by: SortType,
    descending: bool,
    case_sensitive: bool,
    cutoff: i64,
) -> Result<Vec<String>, XtError> {
    use std::cmp::Ordering;
    let mut order: Vec<usize> = (0..pieces.len()).collect();
    let date = |s: &str| crate::datetime::parse_with_cutoff(s, 0, 0, cutoff);
    let compare = |a: &str, b: &str| -> Ordering {
        match by {
            SortType::DateTime => match (date(a), date(b)) {
                (Some(x), Some(y)) => x.cmp(&y),
                // Text that is not a date goes after the dates.
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => folded(a, case_sensitive).cmp(&folded(b, case_sensitive)),
            },
            SortType::Numeric => match (parse_num(a), parse_num(b)) {
                (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
                // Text that is not a number goes after the numbers.
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => folded(a, case_sensitive).cmp(&folded(b, case_sensitive)),
            },
            _ => folded(a, case_sensitive).cmp(&folded(b, case_sensitive)),
        }
    };
    let key = |i: usize| keys.get(i).map(String::as_str).unwrap_or("");
    order.sort_by(|&a, &b| {
        let (ka, kb) = (key(a), key(b));
        // In a numeric sort, text that is not a number stays after the
        // numbers whichever way the sort goes.
        let kind_differs = match by {
            SortType::Numeric => parse_num(ka).is_some() != parse_num(kb).is_some(),
            SortType::DateTime => date(ka).is_some() != date(kb).is_some(),
            SortType::Text => false,
        };
        if kind_differs {
            return compare(ka, kb);
        }
        let o = compare(ka, kb);
        if descending {
            o.reverse()
        } else {
            o
        }
    });
    Ok(order.into_iter().map(|i| pieces[i].clone()).collect())
}

/// A part file's name, without its folder: `parts/counter.xtpart` is
/// `counter.xtpart` (PRT-7).
fn file_name(path: &str) -> String {
    path.trim()
        .trim_start_matches("file:")
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(path)
        .to_string()
}

/// Two part files are the same when their names match, ignoring case.
fn same_file(a: &str, b: &str) -> bool {
    file_name(a).eq_ignore_ascii_case(&file_name(b))
}

/// A url's kind and path (URL-1): `file:notes.txt` is ("file",
/// "notes.txt"); `file://` and `binfile://` forms work too. An unknown
/// kind is an error.
pub fn url_parts(url: &str) -> Result<(&'static str, &str), XtError> {
    let trimmed = url.trim();
    for scheme in ["binfile", "file", "https", "http", "ftps", "ftp"] {
        if let Some(rest) = trimmed
            .get(..scheme.len() + 1)
            .filter(|p| p.eq_ignore_ascii_case(&format!("{scheme}:")))
            .map(|_| &trimmed[scheme.len() + 1..])
        {
            let path = if is_web_scheme(scheme) {
                rest
            } else {
                rest.strip_prefix("//").unwrap_or(rest)
            };
            return Ok((scheme, path));
        }
    }
    Err(XtError::new(format!(
        "\"{url}\" isn't a url this engine knows: use file:, binfile:, http:, https:, or ftp:"
    )))
}

/// Bytes read in a stream (a file, a process) as a value: UTF-8 text, or
/// binary data.
fn url_value(bytes: Vec<u8>, binary: bool) -> Value {
    if binary {
        Value::from(bytes)
    } else {
        Value::from(String::from_utf8_lossy(&bytes).replace("\r\n", "\n"))
    }
}

/// What a url holds, as a value: text for `file:` (UTF-8, or what its byte
/// order mark names, without the mark, as in OXT-Beyond, UNI-2), binary
/// data for `binfile:` and web addresses (URL-1).
fn whole_url_value(bytes: Vec<u8>, binary: bool) -> Value {
    if binary {
        Value::from(bytes)
    } else {
        Value::from(crate::base64::file_text(&bytes).replace("\r\n", "\n"))
    }
}

/// A picture as a `data:` address, if it is in a format a page can show.
/// Messages that scripts written for LiveCode send by its IDE's names, and
/// the standard library's handlers for them (LCN-1). Our own names never
/// begin with `rev` (maintainer, 2026-12-05); scripts are never rewritten,
/// so `send`, `do`, and `dispatch` reach these too, and a script's own
/// handler of the LiveCode name still comes first.
const COMPAT_NAMES: &[(&str, &str)] = &[
    ("revupdategeometry", "xtUpdateGeometry"),
    ("revcachegeometry", "xtCacheGeometry"),
];

/// Our name for a LiveCode one, if it has one (LCN-1).
fn compat_name(name: &str) -> Option<&'static str> {
    let name = name.to_lowercase();
    COMPAT_NAMES
        .iter()
        .find(|(theirs, _)| *theirs == name)
        .map(|(_, ours)| *ours)
}

fn data_url(bytes: &[u8]) -> Option<String> {
    let mime = crate::base64::image_type(bytes)?;
    let coded: String = crate::base64::encode(bytes)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    Some(format!("data:{mime};base64,{coded}"))
}

/// Does a match at `at` of `len` characters count, for this find mode
/// (FND-1)? At the start of a word, or anywhere, or a whole word.
fn matches_at(text: &[char], at: usize, len: usize, mode: FindMode) -> bool {
    let starts_word = at == 0 || !text[at - 1].is_alphanumeric();
    let ends_word = at + len >= text.len() || !text[at + len].is_alphanumeric();
    match mode {
        FindMode::Anywhere => true,
        FindMode::WordStart => starts_word,
        FindMode::Whole => starts_word && ends_word,
    }
}

/// Does `text` pass `x is a <type>` (TYP-1)? As LiveCode does, as
/// remembered: a number is any text that reads as one (not empty); an
/// integer a number with no fraction (`3.0` is one); a point two integers
/// and a rect four, separated by commas; a boolean `true` or `false`; a
/// color any form `color.rs` reads.
/// `x is strictly <kind>` (TYP-3): how the value was made, not what it
/// reads as. Plain text, even `5` or empty, is a string.
fn is_strictly(value: &Value, kind: ValueKind) -> bool {
    match (kind, value) {
        (ValueKind::Array, Value::Array(_)) => true,
        (ValueKind::Sequence, Value::Array(a)) => strictly_sequence(a),
        (ValueKind::Dictionary, Value::Array(a)) => {
            a.mark() == Mark::Dictionary || (!a.is_empty() && !strictly_sequence(a))
        }
        (ValueKind::BinaryString, Value::Data(_)) => true,
        (ValueKind::String, Value::Text(_)) => true,
        (ValueKind::Nothing, v) => v.kind() == Some(Kind::Nothing),
        (ValueKind::Boolean, v) => v.kind() == Some(Kind::Boolean),
        (ValueKind::Integer, v) => v.kind() == Some(Kind::Integer),
        (ValueKind::Real | ValueKind::Number, v) => v.kind() == Some(Kind::Real),
        _ => false,
    }
}

/// `is a sequence`, `is a dictionary`, `is a numeric sequence` (ARR-16):
/// what the keys are, as OXT-Beyond's dictionary describes them and its
/// engine gives (observed 2026-12-11); the mark counts only when empty.
fn array_passes(check: TypeCheck, value: &Value) -> bool {
    let Some(a) = value.as_array() else {
        return false;
    };
    let empty_as = |marks: &[Mark]| a.is_empty() && marks.contains(&a.mark());
    match check {
        TypeCheck::Sequence => a.keys_are_one_to_n() || empty_as(&[Mark::Sequence]),
        TypeCheck::Dictionary => !a.is_empty() || empty_as(&[Mark::Sequence, Mark::Dictionary]),
        TypeCheck::NumericSequence => a.keys_are_numeric_run() || empty_as(&[Mark::Sequence]),
        _ => false,
    }
}

/// Elements by position are in arrays only (ARR-17).
fn not_a_list() -> XtError {
    XtError::new("Elements are in arrays: this is text (use item, line, or word for text)")
}

/// `is strictly a sequence` (ARR-15): made as one and still keyed 1 to N
/// (or empty), or keyed 1 to N with no mark; never one made as a dictionary.
fn strictly_sequence(a: &Array) -> bool {
    match a.mark() {
        Mark::Dictionary => false,
        Mark::Sequence => a.is_empty() || a.keys_are_one_to_n(),
        Mark::None => a.keys_are_one_to_n(),
    }
}

/// `x as <kind>` (TYP-4), as OXT-Beyond 9.7.1 converts (observed
/// 2026-12-11): the value made that kind, or an error if it can't be.
fn convert_as(value: Value, kind: ValueKind) -> Result<Value, XtError> {
    let has_elements = value.as_array().is_some_and(|a| !a.is_empty());
    match kind {
        // An array with a mark, or none (ARR-15); empty is an empty array.
        ValueKind::Array | ValueKind::Sequence | ValueKind::Dictionary => {
            let mut array = match value {
                Value::Array(a) => Rc::unwrap_or_clone(a),
                v if v.text().is_empty() && !v.is_data() => Array::new(),
                v => return Err(XtError::new(format!("\"{}\" can't be an array", v.text()))),
            };
            let mark = match kind {
                ValueKind::Sequence if !array.is_empty() && !array.keys_are_one_to_n() => {
                    return Err(XtError::new(
                        "This array can't be a sequence: its keys must be 1 to N",
                    ))
                }
                ValueKind::Sequence => Mark::Sequence,
                ValueKind::Dictionary => Mark::Dictionary,
                _ => Mark::None,
            };
            array.set_mark(mark);
            Ok(Value::from(array))
        }
        ValueKind::String | ValueKind::BinaryString if has_elements => {
            Err(XtError::new("An array with elements can't be text"))
        }
        ValueKind::String => Ok(Value::from(value.into_text())),
        ValueKind::BinaryString => match value {
            Value::Data(_) => Ok(value),
            v => Ok(Value::from(crate::value::text_bytes(v.text()).into_owned())),
        },
        ValueKind::Number | ValueKind::Real => {
            let text = value.text().trim();
            // Empty counts as 0, as in arithmetic (OPR-7).
            let n = if text.is_empty() {
                0.0
            } else {
                parse_num(text)
                    .ok_or_else(|| XtError::new(format!("\"{text}\" can't be a number")))?
            };
            Ok(Value::typed(format_number(n), Kind::Real))
        }
        ValueKind::Integer => {
            let text = value.text().trim();
            let whole = parse_num(text).filter(|n| n.fract() == 0.0 && n.abs() <= 2147483647.0);
            match whole {
                Some(n) => Ok(Value::typed((n as i64).to_string(), Kind::Integer)),
                None => Err(XtError::new(format!(
                    "\"{text}\" can't be an integer: it must be a whole number up to 2147483647 either way"
                ))),
            }
        }
        ValueKind::Boolean => match value.text().trim().to_lowercase().as_str() {
            "true" => Ok(boolean(true)),
            "false" => Ok(boolean(false)),
            text => Err(XtError::new(format!("\"{text}\" can't be a boolean"))),
        },
        ValueKind::Nothing => Ok(Value::nothing()),
    }
}

/// `true` or `false` as a comparison gives it: strictly a boolean (TYP-3).
fn boolean(b: bool) -> Value {
    Value::typed(bool_str(b), Kind::Boolean)
}

fn passes_type(check: TypeCheck, text: &str) -> bool {
    let integer = |s: &str| parse_num(s).is_some_and(|n| n.fract() == 0.0);
    let integers = |n: usize| {
        let parts: Vec<&str> = text.split(',').collect();
        parts.len() == n && parts.iter().all(|p| integer(p))
    };
    match check {
        TypeCheck::Number => parse_num(text).is_some(),
        TypeCheck::Integer => integer(text),
        TypeCheck::Point => integers(2),
        TypeCheck::Rect => integers(4),
        TypeCheck::Boolean => matches!(text.trim().to_lowercase().as_str(), "true" | "false"),
        TypeCheck::Color => matches!(crate::color::parse(text), Ok(Some(_))),
        TypeCheck::Date => crate::datetime::parse(text, 0, 0).is_some(),
        TypeCheck::Ascii => text.is_ascii(),
        // Arrays only (`array_passes`): text is none of these.
        TypeCheck::Sequence | TypeCheck::Dictionary | TypeCheck::NumericSequence => false,
    }
}

pub(crate) fn parse_num(s: &str) -> Option<f64> {
    let s = s.trim();
    // Hexadecimal, `0x1F` or `-0x10` (VAL-16), as OpenXTalk reads it.
    let (sign, unsigned) = match s.strip_prefix('-') {
        Some(rest) => (-1.0, rest),
        None => (1.0, s.strip_prefix('+').unwrap_or(s)),
    };
    if let Some(hex) = unsigned
        .strip_prefix("0x")
        .or_else(|| unsigned.strip_prefix("0X"))
    {
        return u64::from_str_radix(hex, 16).ok().map(|n| sign * n as f64);
    }
    // Rust also reads "inf" and "NaN", which aren't xTalk numbers.
    if !s.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '+')) {
        return None;
    }
    s.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// A script with the lines outside its handlers emptied, so that the others
/// keep their numbers (OXT-15).
fn handlers_only(text: &str) -> String {
    let mut open: Option<String> = None;
    let mut lines = Vec::new();
    for line in text.lines() {
        let mut words = line.split_whitespace().map(str::to_lowercase);
        let mut first = words.next().unwrap_or_default();
        if first == "private" {
            first = words.next().unwrap_or_default();
        }
        let name = words.next().unwrap_or_default();
        let ends = first == "end" && open.as_ref() == Some(&name);
        let starts = ["on", "function", "command", "getprop", "setprop"].contains(&first.as_str());
        if open.is_none() && starts {
            open = Some(name);
        }
        let declares = ["local", "global", "constant"].contains(&first.as_str());
        let keep = open.is_some() || declares || first.starts_with(['#', '-', '/']);
        lines.push(if keep { line } else { "" });
        if ends {
            open = None;
        }
    }
    lines.join("\n")
}

/// OXT-19: the handler of `text` that holds 0-based `line`, as the first
/// and last line of it, and its name; None if the line isn't in one.
fn handler_around(text: &str, line: usize) -> Option<(usize, usize, String)> {
    let mut open: Option<(usize, String)> = None;
    for (i, l) in text.lines().enumerate() {
        let mut words = l.split_whitespace().map(str::to_lowercase);
        let mut first = words.next().unwrap_or_default();
        if first == "private" {
            first = words.next().unwrap_or_default();
        }
        let name = words.next().unwrap_or_default();
        let starts = ["on", "function", "command", "getprop", "setprop"].contains(&first.as_str());
        if open.is_none() && starts {
            // The name as the script spells it, for the note.
            let spelled = l.split_whitespace().find(|w| w.eq_ignore_ascii_case(&name));
            open = Some((i, spelled.unwrap_or(&name).to_string()));
        } else if first == "end"
            && open
                .as_ref()
                .is_some_and(|(_, n)| n.eq_ignore_ascii_case(&name))
        {
            let (start, name) = open.take()?;
            if (start..=i).contains(&line) {
                return Some((start, i, name));
            }
        }
    }
    // A handler with no `end` runs to the end of the script.
    open.filter(|(start, _)| *start <= line)
        .map(|(start, name)| (start, text.lines().count().saturating_sub(1), name))
}

/// OXT-19: `text` with lines `first` to `last` behind `-- `, after a
/// comment saying why.
fn comment_lines(text: &str, first: usize, last: usize, why: &str) -> String {
    let mut out = Vec::new();
    for (i, l) in text.lines().enumerate() {
        if i == first {
            out.push(format!(
                "-- libreXTalk commented this handler out: it doesn't compile here ({why})"
            ));
        }
        if (first..=last).contains(&i) {
            out.push(format!("-- {l}"));
        } else {
            out.push(l.to_string());
        }
    }
    out.join("\n")
}

/// `line 2 of field 1` and `char 3 to 5 of field 1`, as `the clickLine` and
/// `the selectedChunk` write them: the chunk, and the field's name.
fn chunk_of_field(text: &str) -> Option<(ChunkKind, Selector, String)> {
    let (chunk, field) = text.split_once(" of ")?;
    let words: Vec<&str> = chunk.split(' ').collect();
    let kind = match *words.first()? {
        "line" => ChunkKind::Line,
        "char" => ChunkKind::Char,
        _ => return None,
    };
    let sel = match words[1..] {
        [a] => Selector::Index(a.parse().ok()?),
        [a, "to", b] => Selector::Range(a.parse().ok()?, b.parse().ok()?),
        _ => return None,
    };
    Some((kind, sel, field.to_string()))
}

/// VER-5: a version in Apple's 8-digit form, as HyperCard's `the long
/// version` gives it: two digits of the major version, one each of the
/// minor and bug-fix, the stage (20 development, 40 alpha, 60 beta, 80
/// final), and two of the release: "2.2" is 02208000, "26.0.0-beta.4"
/// 26006004.
pub fn long_version(version: &str) -> String {
    let (numbers, stage) = version.split_once('-').unwrap_or((version, ""));
    let mut parts = numbers
        .split('.')
        .map(|p| p.trim().parse::<u32>().unwrap_or(0));
    let major = parts.next().unwrap_or(0).min(99);
    let minor = parts.next().unwrap_or(0).min(9);
    let bug = parts.next().unwrap_or(0).min(9);
    let stage = stage.to_lowercase();
    let (code, release) = match stage.split_once('.') {
        Some((name, n)) => (name.to_string(), n.parse::<u32>().unwrap_or(0).min(99)),
        None => (stage.clone(), 0),
    };
    let code = match code.as_str() {
        "" => 80,
        "beta" | "b" | "rc" => 60,
        "alpha" | "a" => 40,
        _ => 20,
    };
    format!("{major:02}{minor}{bug}{code}{release:02}")
}

/// GO-5: the line among `go_to`'s messages where the card changes, after
/// the close messages and before the open ones. Not a message name a
/// script can have.
const SWITCH: &str = "\u{1}switch";

/// What a setting may be (PNT-4, SET-5).
#[derive(Clone, Copy)]
enum SettingCheck {
    /// A whole number from the first to the second.
    Whole(i64, i64),
    /// A number 0 or above.
    Size,
    AboveZero,
    /// This many numbers 0 or above, with commas between.
    Sizes(usize),
    Color,
    Boolean,
    /// Anything, such as a pattern's image id or empty.
    Any,
    /// One of these words, in any case, kept as written here.
    Choice(&'static [&'static str]),
    /// `none`, a color, or a pattern's number or image id (the backdrop).
    Backdrop,
}

/// The paint tools' settings (PNT-4): name (as written, found in any case), default (as observed in
/// OpenXTalk Beyond, 2026-12-09), and what each may be. Kept until the
/// paint tools use them.
const PAINT_SETTINGS: &[(&str, &str, SettingCheck)] = &[
    ("brush", "8", SettingCheck::Whole(1, i64::MAX)),
    ("brushColor", "255,255,255", SettingCheck::Color),
    ("penColor", "0,0,0", SettingCheck::Color),
    ("lineSize", "1", SettingCheck::Size),
    ("eraser", "2", SettingCheck::Whole(1, i64::MAX)),
    ("spray", "34", SettingCheck::Whole(1, i64::MAX)),
    ("filled", "true", SettingCheck::Boolean),
    ("polySides", "4", SettingCheck::Whole(3, 50)),
    ("roundRadius", "15", SettingCheck::Size),
    ("centered", "false", SettingCheck::Boolean),
    ("multiple", "false", SettingCheck::Boolean),
    // HyperCard's: the pixels between Draw Multiple's copies (PNT-5).
    ("multiSpace", "1", SettingCheck::Whole(1, i64::MAX)),
    // libreXTalk's (PNT-25): how hard a round brush's or eraser's edge is, 0 (all fade) to 100 (a whole-pixel edge).
    ("brushHardness", "100", SettingCheck::Whole(0, 100)),
    // PNT-26, PNT-27 (maintainer, 2026-12-23): libreXTalk's own.
    ("brushSpacing", "25", SettingCheck::Whole(1, 200)),
    ("brushOpacity", "100", SettingCheck::Whole(0, 100)),
    // PNT-31: OXT's (its Dictionary: an integer above 1, 16 by default).
    ("slices", "16", SettingCheck::Whole(2, 360)),
    ("brushPattern", "", SettingCheck::Any),
    ("penPattern", "", SettingCheck::Any),
    // Of the JPEG files `export` makes (IMG-5); 100 as in OpenXTalk.
    ("JPEGQuality", "100", SettingCheck::Whole(1, 100)),
    // SET-6: HyperCard 1.0's paint settings, kept for its stacks. The
    // pattern is a number in HyperCard's palette of 40, 12 (black) by
    // default; the powerKeys' default is OXT's Dictionary's (true).
    ("pattern", "12", SettingCheck::Whole(1, 40)),
    ("powerKeys", "true", SettingCheck::Boolean),
    // The drag command's pixels a second, 0 for as fast as it can (OXT's
    // Dictionary); `drag` doesn't use it yet.
    ("dragSpeed", "0", SettingCheck::Whole(0, 65535)),
    // SET-7: the timing settings MetaCard and OXT stacks set when they
    // open, with OXT's Dictionary's defaults. The moveSpeed is how fast
    // `move` goes with no time (MOV-3); the others are kept for scripts
    // that read them: libreXTalk's `type` puts its text in at once, its
    // screen is drawn when the browser draws, and its scrollbars don't
    // repeat on their own yet.
    ("moveSpeed", "200", SettingCheck::Whole(0, 65535)),
    // REC-2: how `record sound` records, with OXT's Dictionary's defaults;
    // the rate is in thousands of samples a second.
    ("recordRate", "22.05", SettingCheck::AboveZero),
    ("recordChannels", "1", SettingCheck::Whole(1, 2)),
    ("recordSampleSize", "8", SettingCheck::Whole(8, 16)),
    ("recordFormat", "wave", SettingCheck::Any),
    ("recordCompression", "raw ", SettingCheck::Any),
    ("recordInput", "dflt", SettingCheck::Any),
    // SBK-7: the bank `play ... with instrument` uses when it names none;
    // empty for the one the host plays with.
    ("defaultSoundBank", "", SettingCheck::Any),
    // ENV-6: where `applicationPath` looks; empty for the system's.
    ("applicationPaths", "", SettingCheck::Any),
    ("typingRate", "100", SettingCheck::Whole(0, 65535)),
    ("syncRate", "20", SettingCheck::Whole(1, 65535)),
    // Negative: a held click on a scrollbar doesn't repeat.
    ("repeatRate", "50", SettingCheck::Whole(-65535, 65535)),
    ("repeatDelay", "5", SettingCheck::Whole(0, 65535)),
];

/// Whether `the <name>` is one of the paint tools' settings (PNT-4) or the
/// IDE's (SET-5).
pub(crate) fn is_paint_setting(name: &str) -> bool {
    paint_setting(name).is_some()
}

/// MetaCard's and LiveCode's settings for the IDE and the program (SET-5):
/// name, default, and what each may be. The defaults are the Dictionary's
/// where it gives one (raisePalettes, selectionHandleColor), else as
/// observed in OpenXTalk Beyond (2026-12-10). Remembered: libreXTalk
/// doesn't act on them yet, so scripts that set and read them run.
const IDE_SETTINGS: &[(&str, &str, SettingCheck)] = &[
    (
        "lookAndFeel",
        "Appearance Manager",
        SettingCheck::Choice(&["Appearance Manager", "Macintosh", "Motif", "Windows 95"]),
    ),
    ("emacsKeyBindings", "false", SettingCheck::Boolean),
    ("pointerFocus", "true", SettingCheck::Boolean),
    ("raiseMenus", "true", SettingCheck::Boolean),
    ("raisePalettes", "true", SettingCheck::Boolean),
    ("systemFileSelector", "true", SettingCheck::Boolean),
    ("selectionHandleColor", "0,0,0", SettingCheck::Color),
    ("showInvisibles", "false", SettingCheck::Boolean),
    ("backdrop", "none", SettingCheck::Backdrop),
    // TIP-2: milliseconds the mouse rests before a tool tip; 0 for none.
    ("toolTipDelay", "500", SettingCheck::Whole(0, i64::MAX)),
    // HND-33: OXT's default; how many handlers may wait for each other.
    ("recursionLimit", "400000", SettingCheck::Whole(0, i64::MAX)),
    // KEY-16: whether the arrow keys go from card to card.
    ("navigationArrows", "true", SettingCheck::Boolean),
    // EVT-30: how soon and how near a second click makes a double-click.
    ("doubleClickInterval", "500", SettingCheck::Whole(0, 65535)),
    ("doubleClickDelta", "4", SettingCheck::Whole(0, 32767)),
    // SET-8: taken and kept for scripts that set them, with no effect yet
    // (macOS itself no longer uses types and creators).
    ("hideConsoleWindows", "false", SettingCheck::Boolean),
    ("fileType", "", SettingCheck::Any),
    // WIN-57: false on every system, as in OXT-Beyond (2027-01-01). Until a
    // script sets it, a native Mac app hides its palettes as Macs do.
    ("hidePalettes", "false", SettingCheck::Boolean),
    // Kept (WIN-58): whether all the program's windows come forward together.
    ("raiseWindows", "false", SettingCheck::Boolean),
    // CUR-1: the cursor over a card, for the browse tool.
    ("defaultCursor", "arrow", SettingCheck::Any),
    ("hideBackdrop", "false", SettingCheck::Boolean),
    // How the screen is drawn (SCN-2): remembered; the backend decides.
    ("screenGamma", "2.2", SettingCheck::Size),
    ("screenNoPixmaps", "false", SettingCheck::Boolean),
    ("screenSharedMemory", "false", SettingCheck::Boolean),
    (
        "stackFileVersion",
        "8.1",
        SettingCheck::Choice(&["2.4", "2.7", "5.5", "7.0", "8.0", "8.1"]),
    ),
    ("explicitVariables", "false", SettingCheck::Boolean),
    // STY-10: how link text is drawn, unless a stack sets its own; the
    // defaults are OXT-Beyond's Dictionary's (read 2026-12-22).
    ("linkColor", "0,0,238", SettingCheck::Color),
    ("linkHiliteColor", "255,0,0", SettingCheck::Color),
    ("linkVisitedColor", "81,24,128", SettingCheck::Color),
    ("underlineLinks", "true", SettingCheck::Boolean),
    ("preserveVariables", "false", SettingCheck::Boolean),
    // EDT-2: HyperCard's `editBkgnd` with no stack; kept for each stack.
    ("editBackground", "false", SettingCheck::Boolean),
    // SET-6: HyperCard's userModify (changes to a locked stack that are
    // thrown away), which OXT's Dictionary says has no effect and is
    // always true: it can be set to true or false, and stays true.
    ("userModify", "true", SettingCheck::Boolean),
    // PRN-3: how cards go on the page, in points; the defaults are the
    // Dictionary's, and US Letter's size where the printer isn't asked.
    ("printMargins", "72,72,72,72", SettingCheck::Sizes(4)),
    ("printGutters", "36,36", SettingCheck::Sizes(2)),
    ("printPaperSize", "612,792", SettingCheck::Sizes(2)),
    ("printScale", "1", SettingCheck::AboveZero),
    ("printRowsFirst", "true", SettingCheck::Boolean),
    ("printCardBorders", "false", SettingCheck::Boolean),
    (
        "printPaperOrientation",
        "portrait",
        SettingCheck::Choice(&[
            "portrait",
            "landscape",
            "reverse portrait",
            "reverse landscape",
        ]),
    ),
    ("printTitle", "", SettingCheck::Any),
];

/// The fonts named for their use (FNT-4), as OpenXTalk lists them.
const PSEUDO_FONT_USES: [&str; 7] = [
    "Default",
    "Menu",
    "Message",
    "Styled Text",
    "System",
    "Text",
    "Tooltip",
];

/// A key of the pseudoFonts (FNT-5): a use, in any case, with or without
/// its parentheses.
fn pseudo_font_use(key: &str) -> Result<&'static str, XtError> {
    let bare = key.trim();
    let bare = bare
        .strip_prefix('(')
        .and_then(|k| k.strip_suffix(')'))
        .unwrap_or(bare);
    PSEUDO_FONT_USES
        .into_iter()
        .find(|u| u.eq_ignore_ascii_case(bare.trim()))
        .ok_or_else(|| {
            XtError::new(format!(
                "\"{key}\" isn't a font's use; the pseudoFonts has {}",
                PSEUDO_FONT_USES.join(", ")
            ))
        })
}
fn paint_setting(name: &str) -> Option<(&'static str, &'static str, SettingCheck)> {
    PAINT_SETTINGS
        .iter()
        .chain(IDE_SETTINGS)
        .find(|s| s.0.eq_ignore_ascii_case(name))
        .copied()
}

fn check_paint_setting(name: &str, check: SettingCheck, v: &str) -> Result<String, XtError> {
    if let SettingCheck::Choice(words) = check {
        if let Some(w) = words.iter().find(|w| w.eq_ignore_ascii_case(v)) {
            return Ok((*w).to_string());
        }
        let list = words.join(", ");
        return Err(XtError::new(format!(
            "The {name} is one of {list}, not \"{v}\""
        )));
    }
    if matches!(check, SettingCheck::Boolean)
        && (v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("false"))
    {
        return Ok(v.to_lowercase());
    }
    let ok = match check {
        SettingCheck::Whole(lo, hi) => v.parse::<i64>().is_ok_and(|n| n >= lo && n <= hi),
        SettingCheck::Size => parse_num(v).is_some_and(|n| n >= 0.0),
        SettingCheck::AboveZero => parse_num(v).is_some_and(|n| n > 0.0),
        SettingCheck::Sizes(count) => {
            v.split(',').count() == count
                && v.split(',')
                    .all(|n| parse_num(n.trim()).is_some_and(|n| n >= 0.0))
        }
        SettingCheck::Color => crate::color::parse(v).is_ok(),
        SettingCheck::Boolean => v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("false"),
        SettingCheck::Any => true,
        SettingCheck::Backdrop => {
            v.eq_ignore_ascii_case("none")
                || v.parse::<i64>().is_ok_and(|n| n >= 1)
                || crate::color::parse(v).is_ok()
        }
        SettingCheck::Choice(_) => false,
    };
    if ok {
        return Ok(v.to_string());
    }
    let what = match check {
        SettingCheck::Whole(lo, hi) if hi == i64::MAX => format!("a whole number from {lo} up"),
        SettingCheck::Whole(lo, hi) => format!("a whole number from {lo} to {hi}"),
        SettingCheck::Size => "a number 0 or above".to_string(),
        SettingCheck::AboveZero => "a number above 0".to_string(),
        SettingCheck::Sizes(count) => format!("{count} numbers with commas between, 0 or above"),
        SettingCheck::Color => "a color".to_string(),
        SettingCheck::Boolean => "true or false".to_string(),
        SettingCheck::Any | SettingCheck::Choice(_) => String::new(),
        SettingCheck::Backdrop => "none, a color, or a pattern".to_string(),
    };
    Err(XtError::new(format!("The {name} is {what}, not \"{v}\"")))
}

/// This build's own version (VER-1): the year's two digits, the release,
/// and a fix's number when there is one: 26.0, then 26.0.1. A testing
/// build's label follows: 26.0-alpha.1.
fn own_version() -> String {
    let full = env!("CARGO_PKG_VERSION");
    let (numbers, label) = full.split_once('-').unwrap_or((full, ""));
    let numbers = numbers.strip_suffix(".0").unwrap_or(numbers);
    if label.is_empty() {
        numbers.to_string()
    } else {
        format!("{numbers}-{label}")
    }
}

/// A string is numeric if it parses as a finite number (spec VAL-2).
pub(crate) fn to_number(s: &str) -> Result<f64, XtError> {
    parse_num(s).ok_or_else(|| XtError::new(format!("Expected a number but found \"{s}\"")))
}

/// A chunk index: a number with any fraction dropped.
fn to_index(s: &str) -> Result<i64, XtError> {
    Ok(to_number(s)?.trunc() as i64)
}

/// A nonzero starting value for the random number generator, from a time.
/// SplitMix64's last steps, a public domain way to spread a number's bits
/// (Sebastiano Vigna): the same number always gives the same one (RND-3).
fn splitmix(n: u64) -> u64 {
    let mut z = n.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn seed(now: Duration) -> u64 {
    let nanos = now.as_nanos() as u64;
    if nanos == 0 {
        0x2545_F491_4F6C_DD1D
    } else {
        nanos | 1
    }
}

/// `the platform` (PLT-1): the operating system the engine was built for,
/// fixed when it is built. The BSDs and other Unix systems report `Unix`.
/// WebAssembly built for web pages reports `HTML5`, and WebAssembly built
/// for a WASI runtime (`wasm32-wasip1`, used for tests) reports `WASI`.
pub(crate) fn platform() -> String {
    let name = if cfg!(all(target_arch = "wasm32", target_os = "unknown")) {
        "HTML5"
    } else if cfg!(target_os = "wasi") {
        "WASI"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "ios") {
        "iOS"
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "android") {
        "Android"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else {
        "Unix"
    };
    name.to_string()
}

/// `the processor` (PLT-2): the processor the engine was built for.
/// WebAssembly reports `JS`, as 5.14 lists for HTML5 (Provisional).
fn processor() -> String {
    let name = if cfg!(target_arch = "x86_64") {
        "X86_64"
    } else if cfg!(target_arch = "x86") {
        "X86"
    } else if cfg!(target_arch = "aarch64") {
        "Arm64"
    } else if cfg!(target_arch = "arm") {
        "Arm"
    } else if cfg!(any(target_arch = "powerpc", target_arch = "powerpc64")) {
        "PowerPC"
    } else if cfg!(target_arch = "wasm32") {
        "JS"
    } else {
        std::env::consts::ARCH
    };
    name.to_string()
}

/// The system clock, where the platform has one the engine can read.
/// WebAssembly without an operating system (`wasm32-unknown-unknown`) has
/// none, and reading it there would stop the engine, so it reports zero;
/// a host on that platform supplies the time itself.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn system_now() -> Duration {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn system_now() -> Duration {
    Duration::ZERO
}

fn to_bool(s: &str) -> Result<bool, XtError> {
    match s.trim().to_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(XtError::new(format!(
            "Expected true or false but found \"{s}\""
        ))),
    }
}

fn bool_str(b: bool) -> String {
    (if b { "true" } else { "false" }).to_string()
}

/// Compare numerically if both sides are numbers, otherwise as text without
/// regard to case (spec EXP-4).
/// `the caseSensitive` and `the wholeMatches` (TXT-4): both false at the
/// start of every handler, as in LiveCode (as remembered).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TextRules {
    /// Comparisons, `replace`, text sorts, and the offset functions
    /// respect case.
    pub case_sensitive: bool,
    /// `wordOffset`, `itemOffset`, and `lineOffset` need the whole piece
    /// to match, not just contain the text.
    pub whole_matches: bool,
    /// `the convertOctals` (VAL-21): text such as `017` counts in eights.
    pub octals: bool,
    /// `the useSystemDate` (DAT-14).
    pub system_date: bool,
}

/// VAL-21: a whole number that starts with a zero, as base 8, in the usual
/// form; `None` for any other text. An 8 or 9 counts as it stands, so `019`
/// is 17, as OpenXTalk counts it (observed in OXT-Beyond, 2027-01-01).
pub(crate) fn octal(text: &str) -> Option<String> {
    let text = text.trim();
    let (minus, digits) = match text.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", text),
    };
    let whole = digits.len() > 1 && digits.starts_with('0');
    if !whole || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n = digits.bytes().try_fold(0u64, |n, b| {
        n.checked_mul(8)?.checked_add(u64::from(b - b'0'))
    })?;
    Some(format!("{minus}{n}"))
}

/// Text as compared: as it is, or folded to lowercase.
fn folded(s: &str, case_sensitive: bool) -> std::borrow::Cow<'_, str> {
    if case_sensitive {
        std::borrow::Cow::Borrowed(s)
    } else {
        std::borrow::Cow::Owned(s.to_lowercase())
    }
}

fn compare(l: &str, r: &str, case_sensitive: bool) -> Ordering {
    match (parse_num(l), parse_num(r)) {
        (Some(a), Some(b)) => a.partial_cmp(&b).unwrap_or(Ordering::Equal),
        _ => folded(l, case_sensitive).cmp(&folded(r, case_sensitive)),
    }
}

fn contains(haystack: &str, needle: &str, case_sensitive: bool) -> bool {
    folded(haystack, case_sensitive).contains(&*folded(needle, case_sensitive))
}

fn binary(
    op: BinOp,
    l: &str,
    r: &str,
    fmt: &NumberFormat,
    rules: TextRules,
) -> Result<String, XtError> {
    let case = rules.case_sensitive;
    match op {
        BinOp::Concat => Ok(format!("{l}{r}")),
        BinOp::ConcatSpace => Ok(format!("{l} {r}")),
        BinOp::Add
        | BinOp::Sub
        | BinOp::Mul
        | BinOp::Div
        | BinOp::IntDiv
        | BinOp::Mod
        | BinOp::Pow => arithmetic(op, l, r, fmt),
        BinOp::Eq => Ok(bool_str(compare(l, r, case) == Ordering::Equal)),
        BinOp::Ne => Ok(bool_str(compare(l, r, case) != Ordering::Equal)),
        BinOp::Lt => Ok(bool_str(compare(l, r, case) == Ordering::Less)),
        BinOp::Gt => Ok(bool_str(compare(l, r, case) == Ordering::Greater)),
        BinOp::Le => Ok(bool_str(compare(l, r, case) != Ordering::Greater)),
        BinOp::Ge => Ok(bool_str(compare(l, r, case) != Ordering::Less)),
        BinOp::Contains => Ok(bool_str(contains(l, r, case))),
        BinOp::BeginsWith => Ok(bool_str(folded(l, case).starts_with(&*folded(r, case)))),
        BinOp::EndsWith => Ok(bool_str(folded(l, case).ends_with(&*folded(r, case)))),
        BinOp::IsIn => Ok(bool_str(contains(r, l, case))),
        BinOp::IsNotIn => Ok(bool_str(!contains(r, l, case))),
        // Compiled with jumps, so the right side may not be evaluated
        // (EXP-13); these stay for constant folding and other callers.
        BinOp::And => Ok(bool_str(to_bool(l)? && to_bool(r)?)),
        BinOp::Or => {
            let a = to_bool(l)?;
            let b = to_bool(r)?;
            Ok(bool_str(a || b))
        }
    }
}

/// The operators that work on numbers, where empty counts as 0 (OPR-7).
fn is_arithmetic(op: BinOp) -> bool {
    matches!(
        op,
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::IntDiv | BinOp::Mod | BinOp::Pow
    )
}

fn arithmetic(op: BinOp, l: &str, r: &str, fmt: &NumberFormat) -> Result<String, XtError> {
    let a = to_number(l)?;
    let b = to_number(r)?;
    let result = match op {
        BinOp::Add => a + b,
        BinOp::Sub => a - b,
        BinOp::Mul => a * b,
        BinOp::Div | BinOp::IntDiv | BinOp::Mod if b == 0.0 => {
            return Err(XtError::new("Can't divide by zero"));
        }
        BinOp::Div => a / b,
        BinOp::IntDiv => (a / b).trunc(),
        BinOp::Mod => a % b,
        BinOp::Pow => {
            let p = a.powf(b);
            if !p.is_finite() {
                return Err(XtError::new(format!(
                    "{a} ^ {b} has no number for an answer"
                )));
            }
            p
        }
        _ => return Err(XtError::new("Internal error: not an arithmetic operator")),
    };
    Ok(fmt.format(result))
}

/// Turn a number into text. Whole numbers print without a decimal point;
/// everything else prints with up to ten decimal places and trailing zeros
/// removed. The exact rule is still open (spec VAL-5, open question 6).
pub fn format_number(n: f64) -> String {
    NumberFormat::default().format(n)
}

/// `the numberFormat` (NUM-1): how a computed number becomes text. In the
/// pattern, the zeros before the point are the fewest whole digits, the
/// zeros after it the fewest decimals, and the zeros and `#`s after it the
/// most. `0.00` shows 2 as `2.00`; `0.######` is HyperCard's and LiveCode's
/// default. Ours is `0.##########`, up to ten decimals: values here are
/// text, as in HyperCard, so a shorter default would lose precision in
/// chained arithmetic (`1/3 * 3` would give `0.999999`).
#[derive(Debug, Clone, PartialEq)]
pub struct NumberFormat {
    pattern: String,
    min_int: usize,
    min_frac: usize,
    max_frac: usize,
}

impl Default for NumberFormat {
    fn default() -> Self {
        NumberFormat {
            pattern: "0.##########".to_string(),
            min_int: 1,
            min_frac: 0,
            max_frac: 10,
        }
    }
}

impl NumberFormat {
    /// Read a pattern such as `0.00`, `#.##`, or `000`.
    pub fn parse(pattern: &str) -> Result<Self, XtError> {
        // `set the numberFormat to default`, as real stacks write it.
        if pattern.eq_ignore_ascii_case("default") {
            return Ok(Self::default());
        }
        let bad = || {
            XtError::new(format!(
                "\"{pattern}\" isn't a number format. Use zeros and # signs, as in 0.00 or 0.######"
            ))
        };
        let (whole, frac) = match pattern.split_once('.') {
            Some((w, f)) => (w, f),
            None => (pattern, ""),
        };
        if pattern.is_empty() || !whole.chars().all(|c| c == '0' || c == '#') {
            return Err(bad());
        }
        // After the point: zeros first, then # signs.
        let min_frac = frac.chars().take_while(|c| *c == '0').count();
        if !frac[min_frac..].chars().all(|c| c == '#') {
            return Err(bad());
        }
        Ok(NumberFormat {
            pattern: pattern.to_string(),
            min_int: whole.chars().filter(|c| *c == '0').count(),
            min_frac,
            max_frac: frac.len(),
        })
    }

    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    /// A number as text in this format.
    pub fn format(&self, n: f64) -> String {
        let mut s = format!("{:.*}", self.max_frac, n.abs());
        if s.contains('.') {
            // Drop zeros past the fewest decimals.
            let point = s.find('.').unwrap_or(s.len());
            let keep = point + 1 + self.min_frac;
            while s.len() > keep && s.ends_with('0') {
                s.pop();
            }
            if s.ends_with('.') {
                s.pop();
            }
        }
        let (whole, rest) = match s.find('.') {
            Some(p) => (s[..p].to_string(), s[p..].to_string()),
            None => (s.clone(), String::new()),
        };
        let whole = if whole == "0" && self.min_int == 0 && !rest.is_empty() {
            String::new()
        } else if whole.len() < self.min_int {
            format!("{}{whole}", "0".repeat(self.min_int - whole.len()))
        } else {
            whole
        };
        let body = format!("{whole}{rest}");
        let zero = body.chars().all(|c| c == '0' || c == '.');
        if n < 0.0 && !zero {
            format!("-{body}")
        } else {
            body
        }
    }
}

/// "A card", "An audioClip": the kind name with its article, capitalized.
fn with_article(name: &str) -> String {
    let vowel = name.starts_with(['a', 'e', 'i', 'o', 'u']);
    format!("{} {name}", if vowel { "An" } else { "A" })
}

/// The host's look: its light or dark appearance and its system colors by
/// role, with the built-in theme where it has none (THM-3).
fn look_of(host: &mut dyn Host) -> Look {
    let dark = system_is_dark(host);
    Look::new(dark, |role, is_dark| host.system_color(role, is_dark))
}

/// Does the host say the system looks dark (LIB-4)?
fn system_is_dark(host: &mut dyn Host) -> bool {
    host.host_info("appearance")
        .is_some_and(|a| a.eq_ignore_ascii_case("dark"))
}

fn object_gone() -> XtError {
    XtError::new("That object no longer exists")
}

/// Does a script that opens a stack in this mode wait for it to close: a
/// dialog (WIN-11) or a menu (MNU-28)?
fn waits_to_close(mode: &str) -> bool {
    mode == "modal" || crate::objects::is_menu_mode(mode)
}

/// Messages the engine and backends send on their own. One that nobody
/// handles is ignored instead of being an error.
fn is_system_message(name: &str) -> bool {
    matches!(
        name.to_lowercase().as_str(),
        "mousedown"
            | "mouseup"
            | "mouseenter"
            | "mouseleave"
            | "mousestilldown"
            | "keydown"
            | "keyup"
            | "opencard"
            | "preopencard"
            | "closecard"
            | "openstack"
            | "preopenstack"
            | "closestack"
            | "openbackground"
            | "preopenbackground"
            | "closebackground"
            | "idle"
            | "newcard"
            | "newbutton"
            | "newfield"
            | "deletecard"
            | "deletebutton"
            | "deletefield"
            | "systemappearancechanged"
            | "openfield"
            | "closefield"
            | "exitfield"
            | "returninfield"
            | "tabkey"
            | "arrowkey"
            | "returnkey"
            | "enterkey"
            // KEY-6 to KEY-9 (FN-4)
            | "enterinfield"
            | "escapekey"
            | "functionkey"
            | "rawkeydown"
            | "rawkeyup"
    )
}

/// IDE-7: a scriptTextSize, a number above 0.
fn script_text_size(text: &str) -> Result<String, XtError> {
    match text.trim().parse::<f64>() {
        Ok(n) if n.is_finite() && n > 0.0 => Ok(text.trim().to_string()),
        _ => Err(XtError::new(format!(
            "The scriptTextSize is a number above 0, not \"{text}\""
        ))),
    }
}

/// Global properties `the propertyNames` also gives (LST-4), as OXT's does:
/// other lists of the engine's have them.
const GLOBAL_PROPERTIES: [&str; 7] = [
    "fontFilesInUse",
    "loadedExtensions",
    "logMessage",
    "screenMouseLoc",
    "stacksInUse",
    "systemAppearance",
    "tool",
];

/// A list of controls a script found one in by its name or number, kept
/// until what is where changes, or a name.
struct KeptList {
    list: Rc<Vec<ObjId>>,
    /// How often one was looked for by name.
    asked: u32,
    /// The first of each name, in lower case, once that is worth its while.
    names: HashMap<String, ObjId>,
}

/// Whose controls, which kind, and which layer of a card (`numbered`).
type ListKey = (ObjId, ObjKind, Option<ObjKind>);

#[derive(Default)]
struct KeptLists {
    wide: u64,
    lists: HashMap<ListKey, KeptList>,
}

/// The images of each stack by their names in lower case, as they were when
/// the world's `wide` and `stacks` were these.
#[derive(Default)]
struct ImageNames {
    wide: u64,
    stacks: Vec<ObjId>,
    found: HashMap<ObjId, HashMap<String, ObjId>>,
}

/// WRN-2: is this (lowercase) name a standard OpenXTalk property that
/// libreXTalk hasn't built? The list is kept in `unbuilt-properties.txt`.
pub(crate) fn is_unbuilt_standard(key: &str) -> bool {
    // Asked each time a script sets a property, so the list is read once.
    static NAMES: std::sync::OnceLock<HashSet<&str>> = std::sync::OnceLock::new();
    let read = || {
        let lines = UNBUILT_PROPERTIES.lines();
        lines.filter(|l| !l.starts_with('#')).collect()
    };
    NAMES.get_or_init(read).contains(key)
}

/// The list WRN-2 checks: one name a line, `#` lines are comments.
pub(crate) const UNBUILT_PROPERTIES: &str = include_str!("unbuilt-properties.txt");

/// S-2: a file path with `.` and `..` worked out and `\\` read as `/`,
/// for comparing it with the folders the person chose; `None` if it climbs
/// above where it starts (`../x`, `/a/../../x`). Repeated slashes become one,
/// and a trailing slash is kept off (except for the root `/`).
fn normal_path(path: &str) -> Option<String> {
    let path = path.replace('\\', "/");
    let rooted = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    Some(if rooted { format!("/{joined}") } else { joined })
}

/// "100,200" as a point, for `click at` and `drag` (EVT-7, EVT-8).
fn point_of(text: &str, what: &str) -> Result<(i64, i64), XtError> {
    let n: Vec<f64> = text
        .split(',')
        .filter_map(|v| v.trim().parse::<f64>().ok())
        .collect();
    match n[..] {
        [x, y] if text.split(',').count() == 2 => Ok((x.round() as i64, y.round() as i64)),
        _ => Err(XtError::new(format!(
            "{what} needs a point, as in 100,200, not \"{text}\""
        ))),
    }
}

/// A rect, "left,top,right,bottom", as four whole numbers.
fn rect_numbers(text: &str) -> Option<[i64; 4]> {
    let n: Vec<i64> = text
        .split(',')
        .filter_map(|v| v.trim().parse::<f64>().ok())
        .map(|v| v.round() as i64)
        .collect();
    n.try_into().ok()
}

/// A stack's tree without what changes as it is used rather than made
/// (IDE-4): its window's place and size, and the card it shows.
fn unchanged_form(mut tree: PartNode) -> PartNode {
    tree.props
        .retain(|(k, _)| !matches!(k.as_str(), "rect" | "left" | "top" | "loc" | "currentcard"));
    tree
}

fn is_drag_data(name: &str) -> bool {
    name.eq_ignore_ascii_case("dragdata") || name.eq_ignore_ascii_case("fulldragdata")
}

fn is_clipboard_data(name: &str) -> bool {
    ["clipboarddata", "fullclipboarddata"]
        .iter()
        .any(|n| name.eq_ignore_ascii_case(n))
}

/// Does this instruction read the clipboard (CPY-5)?
fn looks_at_clipboard(op: &Op) -> bool {
    match op {
        Op::The(name) | Op::TheKey(name) => {
            is_clipboard_data(name) || name.eq_ignore_ascii_case("clipboard")
        }
        Op::Lock(what, on) => *on && what == "clipboard",
        Op::Paste => true,
        _ => false,
    }
}

/// `file:` and `binfile:` urls name local files (URL-10).
fn is_file_scheme(scheme: &str) -> bool {
    scheme == "file" || scheme == "binfile"
}

/// A host's "true" or "false" (VFS-1); a failure to answer is no.
fn answered_yes(said: Result<String, XtError>) -> bool {
    said.is_ok_and(|s| s.trim().eq_ignore_ascii_case("true"))
}

/// The setting a chunk of a field's text is asked for. The background color
/// of a line is the whole line's, behind that of its characters, as in
/// OpenXTalk (PAR-13, observed): `the backColor of char 1 to 5 of line 2` is
/// theirs, and `of line 2` the line's.
fn chunk_setting(steps: &[(ChunkKind, SelShape)], name: String) -> String {
    let whole = matches!(
        steps.last(),
        Some((ChunkKind::Line | ChunkKind::Paragraph, _))
    );
    line_setting(whole, name)
}

/// The same, given whether the chunk is a whole line.
fn line_setting(whole: bool, name: String) -> String {
    match name.strip_suffix("backcolor") {
        Some(before) if whole => format!("{before}{}", crate::styles::LINE_COLOR),
        // STY-22: so is its metadata.
        _ => match name.strip_suffix("metadata") {
            Some(before) if whole => format!("{before}{}", crate::styles::LINE_METADATA),
            _ => name,
        },
    }
}

/// STY-11: a reference that starts with chunks, such as `char 1 to 5 of
/// line 2 of field id 3`, as its chunks, the largest first, and the
/// reference after them. The chunks are numbers by now, or `last` and the
/// like.
fn chunk_reference(text: &str) -> Option<(Vec<(ChunkKind, Selector)>, &str)> {
    fn word(text: &str) -> Option<(&str, &str)> {
        text.trim_start().split_once(' ')
    }
    let mut path = Vec::new();
    let mut rest = text;
    while let Some((first, after)) = word(rest) {
        let (first, after) = match first.eq_ignore_ascii_case("the") {
            true => word(after)?,
            false => (first, after),
        };
        let (kind, selector, after) = if let Some(kind) = chunk_kind_of(first) {
            let (from, after) = word(after)?;
            let from = from.parse().ok()?;
            match word(after)? {
                (to, after) if to.eq_ignore_ascii_case("to") => {
                    let (to, after) = word(after)?;
                    (kind, Selector::Range(from, to.parse().ok()?), after)
                }
                _ => (kind, Selector::Index(from), after),
            }
        } else if let Some(ordinal) = ordinal_of(first) {
            let (kind, after) = word(after)?;
            // `the last field` is an object, not a chunk.
            let Some(kind) = chunk_kind_of(kind) else {
                break;
            };
            (kind, Selector::Ordinal(ordinal), after)
        } else {
            break;
        };
        let (of, after) = word(after)?;
        if !of.eq_ignore_ascii_case("of") && !of.eq_ignore_ascii_case("in") {
            return None;
        }
        path.push((kind, selector));
        rest = after;
    }
    path.reverse();
    (!path.is_empty()).then_some((path, rest))
}

/// The style named in `the textStyle["bold"]` (STY-12), as the engine
/// spells it; empty for `plain`.
fn one_style_name(key: &str) -> Result<String, XtError> {
    let name = crate::styles::normalize_style(key)?;
    if name.contains(',') {
        return Err(XtError::new(
            "Name one style, as in: the textStyle[\"bold\"]",
        ));
    }
    Ok(name)
}

/// Whether a textStyle has a style: `mixed` when only some of the text does.
fn style_state(styles: &str, style: &str) -> String {
    if styles == "mixed" {
        return styles.to_string();
    }
    let on = match style {
        "" => matches!(styles.trim(), "" | "plain"),
        _ => styles
            .split(',')
            .any(|s| s.trim().eq_ignore_ascii_case(style)),
    };
    bool_text(on).to_string()
}

/// A textStyle with one style added or taken out. `plain` takes out all.
fn with_style(styles: &str, style: &str, on: bool) -> String {
    let others = styles
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case(style));
    let mut list: Vec<&str> = others.collect();
    match (style, on) {
        ("", true) => list.clear(),
        (_, true) => list.push(style),
        _ => {}
    }
    match list.is_empty() {
        true => "plain".to_string(),
        false => list.join(","),
    }
}
