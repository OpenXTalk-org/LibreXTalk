//! xt-wasm: libreXTalk as a WebAssembly module for browsers and Node.js
//! (CLAUDE.md 5.18).
//!
//! # How JavaScript talks to the engine
//!
//! The module exports a few plain functions and imports none, so it loads
//! anywhere WebAssembly runs and needs no generated glue. Text crosses the
//! boundary through two buffers that the engine owns:
//!
//! 1. To send text in, JS calls `xt_input(len)`, which makes room for `len`
//!    bytes and returns where they go, writes the UTF-8 bytes there, then
//!    calls the function that uses them (`xt_load`, `xt_reply_text`, ...).
//! 2. Every function leaves a JSON answer in the output buffer, which JS
//!    reads from `xt_output_ptr()` and `xt_output_len()`.
//!
//! Every answer has a `status`:
//!
//! - `"finished"`: the script ran to the end.
//! - `"sleeping"`: the script is in a `wait`; call `xt_run` again after `ms`.
//! - `"waiting"`: the script needs something from the page, described by
//!   `request` (a dialog, a file to save, a file to open). Do it, give the
//!   answer with one of the `xt_reply_...` functions, then call `xt_run`.
//! - `"error"`: something went wrong; `error` has a `message` and, when
//!   known, a `line` (counting from 1).
//!
//! and `messages`, the text that `put` showed since the last answer.
//!
//! No `unsafe` code is needed: JS writes into memory the engine has handed
//! out, and the engine reads its own buffer afterwards.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use xt_core::foreign::{self, ForeignCall};
use xt_core::{
    DialogForm, DialogRequest, Host, HostReply, Interpreter, PartNode, Pending, PickRequest,
    Status, Value, XtError,
};

mod json;

use json::Json;

// ----- the engine, as ordinary Rust ------------------------------------------

/// The host the engine sees inside a web page or Node.js. It cannot show
/// anything itself, so it collects what the script shows and answers every
/// dialog and file call `Later`, describing it for the page to carry out.
#[derive(Default)]
struct WebHost {
    /// The picture of the next `answer` or `ask` (DLG-5): a word and an
    /// address.
    dialog_icon: Option<(String, String)>,
    messages: Vec<String>,
    /// How many beeps the script asked for since the last answer (SND-1).
    beeps: u32,
    /// Web addresses to load in the background since then, and the numbers
    /// of those to stop (URL-17).
    loads: Vec<Json>,
    stop_loads: Vec<Json>,
    /// The kinds of events a script flushed since then (EVT-24).
    flushed: Vec<Json>,
    /// A menu for the page to open (`popup button`, MNU-30).
    menu: Option<Json>,
    /// `quit` (QIT-1): its exit code, for the page to say.
    quit: Option<i32>,
    /// What a script put on the clipboard since the last answer (CPY-5),
    /// for the page to put on the system's clipboard.
    clipboard: Option<Vec<(String, Vec<u8>)>>,
    /// Sounds to start since the last answer (SND-2), as JSON with the
    /// data in base64, and whether to stop the one playing first.
    sounds: Vec<Json>,
    stop_sound: bool,
    /// The environment variables scripts changed (ENV-2), as text.
    environment: String,
    /// The sound playing, until the page says it ended (`xt_sound_done`).
    sound: Option<String>,
    /// Warnings since the last answer (WRN-1), for the page's console.
    warnings: Vec<Json>,
    /// What the script is waiting for, as JSON.
    request: Option<String>,
    /// The page's clock, given with each `run`: WebAssembly here has no
    /// clock of its own.
    now: std::time::Duration,
    /// The screen's size, from the page (WIN-4): the browser window, or the
    /// page's screen area.
    screen: (u32, u32),
    /// What the page told us about the system, for `hostInfo` (LIB-4):
    /// for example `appearance`, from the browser's light or dark setting.
    info: std::collections::HashMap<String, String>,
}

impl WebHost {
    /// The next dialog's picture, used once (DLG-5).
    fn icon_json(&mut self) -> Option<(&'static str, Json)> {
        let (word, src) = self.dialog_icon.take()?;
        let icon = Json::object([
            ("word", Json::from(word.as_str())),
            ("src", Json::from(src.as_str())),
        ]);
        Some(("icon", icon))
    }

    fn later<T>(&mut self, request: Json) -> Pending<T> {
        self.request = Some(request.to_string());
        Pending::Later
    }
}

impl Host for WebHost {
    /// The page keeps running after scripts end, so it gets `idle` (IDL-1).
    fn sends_idle(&self) -> bool {
        true
    }

    fn message(&mut self, text: &str) {
        self.messages.push(text.to_string());
    }

    /// A page has no processes, no standard input, and can't launch
    /// programs (STR-3 to STR-5). What a script writes to standard output
    /// or error goes where `put` goes: the message box, or a standalone's
    /// console; one line feed at the end is dropped, as `put` adds one.
    fn process(&mut self, call: xt_core::ProcessCall) -> Result<xt_core::StreamReply, XtError> {
        match call.request {
            xt_core::ProcessRequest::WriteStd { data, .. } => {
                let text = String::from_utf8_lossy(&data);
                self.messages
                    .push(text.strip_suffix('\n').unwrap_or(&text).to_string());
                Ok(xt_core::StreamReply::default())
            }
            xt_core::ProcessRequest::List | xt_core::ProcessRequest::ListIds => {
                Ok(xt_core::StreamReply::default())
            }
            xt_core::ProcessRequest::ReadStdin { .. } => {
                Err(XtError::new("A web page has no standard input"))
            }
            _ => Err(XtError::new("A web page can't run other programs")),
        }
    }

    fn now(&mut self) -> std::time::Duration {
        self.now
    }

    /// The engine runs in a web page (or in Node.js, which is a JavaScript
    /// host like a page) (PLT-3).
    fn environment(&self) -> String {
        "browser".to_string()
    }

    /// Everything (6) unless the page sets host info `maxUserLevel`, as an
    /// educator might (ULV-2). Shells are never available in a browser
    /// anyway (`allow_shell` stays no).
    fn user_level_ceiling(&self) -> u8 {
        self.info
            .get("maxUserLevel")
            .and_then(|s| s.trim().parse::<u8>().ok())
            .filter(|n| (1..=6).contains(n))
            .unwrap_or(6)
    }

    /// The page draws stacks as windows, so a modal stack makes its opener
    /// wait until it closes (WIN-11).
    fn shows_windows(&self) -> bool {
        true
    }

    fn open_menu(&mut self, button: &str, items: &Value, card: &str, at: Option<(f64, f64)>) {
        let items = xt_core::json::to_json(items, xt_core::json::Layout::Page, None);
        let mut fields = vec![
            ("ref", Json::from(button)),
            ("menu", Json::Raw(items)),
            ("card", Json::from(card)),
        ];
        if let Some((x, y)) = at {
            fields.push(("x", Json::Number(x)));
            fields.push(("y", Json::Number(y)));
        }
        self.menu = Some(Json::object(fields));
    }

    fn beep(&mut self, times: u32) {
        self.beeps += times;
    }

    fn flush_events(&mut self, kind: &str) {
        self.flushed.push(Json::from(kind));
    }

    fn quit(&mut self, code: i32) {
        self.quit = Some(code);
    }

    /// The page puts it on the system's clipboard (CPY-5): `clipboard` in
    /// the answer, an array of `[kind, base64]`.
    fn write_clipboard(&mut self, kinds: &[(String, Vec<u8>)]) {
        self.clipboard = Some(kinds.to_vec());
    }

    /// The page reads the system's clipboard (CPY-5): `{"kind":
    /// "clipboard"}`, answered with `xt_reply_data`, a line for each kind:
    /// its name, a tab, and its data in base64.
    fn read_clipboard(&mut self) -> Option<Pending<Result<Vec<u8>, XtError>>> {
        Some(self.later(Json::object([("kind", Json::from("clipboard"))])))
    }

    /// The page loads it (URL-17): `loads` in the answer. `xt_web_news`
    /// tells what becomes of it.
    fn web_start(&mut self, id: u64, request: &xt_core::web::WebRequest) -> Result<(), XtError> {
        let args = xt_core::foreign::to_wire(&request.to_args());
        self.loads.push(Json::object([
            ("id", Json::Number(id as f64)),
            ("args", Json::from(args.as_str())),
        ]));
        Ok(())
    }

    fn web_stop(&mut self, id: u64) {
        self.stop_loads.push(Json::Number(id as f64));
    }

    /// The page plays it (SND-2): `sounds` in the answer.
    fn play(&mut self, sound: &xt_core::Sound) -> Result<(), XtError> {
        let coded: String = xt_core::base64::encode(&sound.data)
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        // Only the newest sound plays.
        self.sounds.clear();
        self.stop_sound = true;
        self.sounds.push(Json::object([
            ("name", Json::from(sound.name.as_str())),
            ("data", Json::from(coded.as_str())),
            ("type", Json::from(xt_core::music::sound_type(&sound.data))),
            ("looping", Json::Raw(sound.looping.to_string())),
            ("video", Json::Raw(sound.video.to_string())),
        ]));
        self.sound = Some(sound.name.clone());
        Ok(())
    }

    fn stop_sound(&mut self) {
        self.sounds.clear();
        self.stop_sound = true;
        self.sound = None;
    }

    fn sound(&mut self) -> String {
        self.sound.clone().unwrap_or_else(|| "done".to_string())
    }

    fn warn(&mut self, warning: &xt_core::Warning) {
        let mut fields = vec![("message", Json::from(warning.message.as_str()))];
        if !warning.handler.is_empty() {
            fields.push(("handler", Json::from(warning.handler.as_str())));
        }
        if let Some(line) = warning.line {
            fields.push(("line", Json::Number(line as f64)));
        }
        self.warnings.push(Json::object(fields));
    }

    /// ENV-1: the app's, as its page gives them, named `env.<NAME>`; a
    /// browser has none.
    fn env_vars(&mut self) -> Vec<(String, String)> {
        let named = |(key, value): (&String, &String)| {
            Some((key.strip_prefix("env.")?.to_string(), value.clone()))
        };
        self.info.iter().filter_map(named).collect()
    }

    /// ENV-2: they go with each shell command.
    fn set_env_vars(&mut self, changed: &xt_core::Environment) {
        self.environment = xt_core::environment_to_wire(changed);
    }

    /// DAT-9: by the patterns the page gave (`web/dates.mjs`).
    fn system_date(&mut self, form: xt_core::datetime::SystemForm, utc: i64) -> Option<String> {
        let offset = self.utc_offset();
        xt_core::datetime::by_pattern(utc, offset, form, |name| {
            self.info.get(name).map(String::as_str)
        })
    }

    fn host_info(&mut self, key: &str) -> Option<String> {
        self.info.get(key).cloned()
    }

    /// The folder relative paths start from (FLD-1), given as host info
    /// `currentFolder`: empty in a browser (the top of the page's store),
    /// `/xtVFS` in the native apps (VFS-2).
    fn current_folder(&mut self) -> String {
        self.info.get("currentFolder").cloned().unwrap_or_default()
    }

    /// The browser's time zone (DAT-6), given as host info `utcOffset` in
    /// seconds east of UTC.
    fn utc_offset(&mut self) -> i64 {
        self.info
            .get("utcOffset")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0)
    }

    /// The page's system colors (THM-3), given as host info named
    /// `color.<role>.light` and `color.<role>.dark`.
    fn system_color(&mut self, role: &str, dark: bool) -> Option<String> {
        let mode = if dark { "dark" } else { "light" };
        self.info.get(&format!("color.{role}.{mode}")).cloned()
    }

    fn screen_rects(&self, working: bool) -> String {
        // A native app's page knows the real screens (STA-9).
        let key = if working {
            "workingScreenRects"
        } else {
            "screenRects"
        };
        if let Some(rects) = self.info.get(key).filter(|r| !r.is_empty()) {
            return rects.clone();
        }
        let (w, h) = self.screen;
        if w == 0 && h == 0 {
            String::new()
        } else {
            format!("0,0,{w},{h}")
        }
    }

    /// The page's devicePixelRatio, or in a native app each screen's own
    /// scale (WIN-31), given as host info; else 1 a screen.
    fn screen_pixel_scales(&self) -> String {
        match self.info.get("screenPixelScales").filter(|s| !s.is_empty()) {
            Some(scales) => scales.clone(),
            None => self
                .screen_rects(false)
                .lines()
                .map(|_| "1")
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }

    fn dialog_icon(&mut self, word: &str, src: Option<&str>) {
        // The word alone is enough for a system's own alert (STA-20).
        self.dialog_icon = Some((word.to_string(), src.unwrap_or("").to_string()));
    }

    fn answer(&mut self, prompt: &str, buttons: &[String]) -> Pending<usize> {
        let icon = self.icon_json();
        let request = [
            ("kind", Json::from("answer")),
            ("prompt", Json::from(prompt)),
            ("buttons", Json::strings(buttons)),
        ];
        self.later(Json::object(request.into_iter().chain(icon)))
    }

    /// `pick` (PCK-1): the page shows a list; `xt_reply_picked` answers.
    fn pick(&mut self, request: &PickRequest) -> Pending<(usize, Vec<usize>)> {
        self.later(Json::object([
            ("kind", Json::from("pick")),
            ("prompt", Json::from(request.prompt)),
            ("items", Json::strings(request.items)),
            ("buttons", Json::strings(request.buttons)),
            ("multiple", Json::Raw(request.multiple.to_string())),
            ("at", Json::from(request.at)),
        ]))
    }

    fn ask(&mut self, prompt: &str, default: &str) -> Pending<Option<String>> {
        let icon = self.icon_json();
        let request = [
            ("kind", Json::from("ask")),
            ("prompt", Json::from(prompt)),
            ("default", Json::from(default)),
        ];
        self.later(Json::object(request.into_iter().chain(icon)))
    }

    fn choose(&mut self, request: &DialogRequest) -> Pending<Option<String>> {
        let form = match request.form {
            DialogForm::AnswerFile => "answer file",
            DialogForm::AnswerFiles => "answer files",
            DialogForm::AskFile => "ask file",
            DialogForm::AnswerFolder => "answer folder",
            DialogForm::AnswerProgram => "answer program",
            DialogForm::AnswerColor => "answer color",
            DialogForm::AnswerEffect => "answer effect",
        };
        self.later(Json::object([
            ("kind", Json::from("dialog")),
            ("form", Json::from(form)),
            ("prompt", Json::from(request.prompt)),
            ("default", Json::from(request.default)),
            ("types", Json::strings(request.types)),
        ]))
    }

    /// The page decides where a saved stack goes (a download, the browser's
    /// own storage, a file picked by the person), so the engine hands it the
    /// finished file: `.xtstack.html` text, or OpenXTalk's binary format
    /// (OXT-20) as base64 in `data`.
    fn save_stack(&mut self, path: &str, stack: &PartNode) -> Pending<Result<(), XtError>> {
        let bytes = match xt_stackfile::encode(path, stack) {
            Ok(bytes) => bytes,
            Err(e) => return Pending::Ready(Err(e)),
        };
        let form = match xt_stackfile::format_for_path(path) {
            Some(xt_stackfile::Format::Oxt) => {
                let data = xt_core::base64::encode(&bytes).replace('\n', "");
                ("data", Json::from(data.as_str()))
            }
            _ => ("text", Json::from(String::from_utf8_lossy(&bytes).as_ref())),
        };
        self.later(Json::object([
            ("kind", Json::from("save")),
            ("path", Json::from(path)),
            form,
        ]))
    }

    fn open_stack(&mut self, path: &str) -> Pending<Result<PartNode, XtError>> {
        self.later(Json::object([
            ("kind", Json::from("open")),
            ("path", Json::from(path)),
        ]))
    }

    fn read_objects(&mut self, data: &[u8]) -> Result<Vec<PartNode>, XtError> {
        xt_stackfile::decode_objects(data)
    }

    /// Only in a native app: a browser takes no such kind of data.
    fn write_objects(&mut self, objects: &[PartNode]) -> Option<Vec<u8>> {
        self.info.get("appClipboard").filter(|v| *v == "true")?;
        let data = xt_stackfile::encode_objects(objects).ok()?;
        Some(data).filter(|d| !d.is_empty())
    }

    /// SHL-1: shell commands only while the page says the native app allows
    /// them (`allowShell` in the host info); the app checks again.
    fn allow_shell(&mut self, _shell: &str, _script: &str) -> bool {
        self.info.get("allowShell").is_some_and(|v| v == "true")
    }

    /// SHL-1: the page asks the native app to run it: `{"kind": "shell",
    /// "command"}`, answered with `xt_reply_script` (the status, a line
    /// break, the output) or `xt_reply_failed`.
    fn run_shell(
        &mut self,
        shell: &str,
        command: &str,
    ) -> Option<Pending<Result<String, XtError>>> {
        Some(self.later(Json::object([
            ("kind", Json::from("shell")),
            ("shell", Json::from(shell)),
            ("command", Json::from(command)),
            ("environment", Json::from(self.environment.as_str())),
        ])))
    }

    /// FGN-1: the page asks the native app: `{"kind": "foreign", "library",
    /// "name", "args"}`, `args` as `foreign::to_wire` writes them, answered
    /// with `xt_reply_script` (`foreign::answer_to_wire`) or
    /// `xt_reply_failed`.
    fn call_foreign(&mut self, call: &ForeignCall) -> Pending<Result<Value, XtError>> {
        // `the sound` while MIDI plays (SND-2); the page says when it ends.
        if call.name.starts_with("xtPlayMIDI") {
            self.sound = Some("MIDI".to_string());
        }
        self.later(Json::object([
            ("kind", Json::from("foreign")),
            ("library", Json::from(call.library)),
            ("name", Json::from(call.name)),
            ("args", Json::from(foreign::to_wire(&call.args).as_str())),
        ]))
    }

    /// The page runs JavaScript (JS-1): `{"kind": "javascript", "code"}`,
    /// answered with `xt_reply_script` (the value as text) or
    /// `xt_reply_failed`.
    fn run_javascript(&mut self, code: &str) -> Pending<Result<String, XtError>> {
        self.later(Json::object([
            ("kind", Json::from("javascript")),
            ("code", Json::from(code)),
        ]))
    }

    /// The page measures a control's text (MSR-1): `{"kind": "measure",
    /// "part"}`, the part as in the view, answered with `xt_reply_text`
    /// (`width,height`), or `xt_reply_cancel` when it can't.
    fn measure(&mut self, control: &Value) -> Pending<Option<String>> {
        let part = xt_core::json::to_json(control, xt_core::json::Layout::Page, None);
        self.later(Json::object([
            ("kind", Json::from("measure")),
            ("part", Json::Raw(part)),
        ]))
    }

    /// The page draws an object (SNP-1): `{"kind": "snapshot", "what"}`, with
    /// what the engine gives (see `Host::snapshot`), answered with the PNG
    /// file as data (`xt_reply_data`), or `xt_reply_failed`.
    fn snapshot(&mut self, request: &Value) -> Pending<Result<Vec<u8>, XtError>> {
        let what = xt_core::json::to_json(request, xt_core::json::Layout::Page, None);
        self.later(Json::object([
            ("kind", Json::from("snapshot")),
            ("what", Json::Raw(what)),
        ]))
    }

    /// The page prints (PRN-4): `{"kind": "print", "job"}`, with what the
    /// engine gives (see `Host::print`), answered as `snapshot` is.
    fn print(&mut self, job: &Value) -> Pending<Result<Vec<u8>, XtError>> {
        let job = xt_core::json::to_json(job, xt_core::json::Layout::Page, None);
        self.later(Json::object([
            ("kind", Json::from("print")),
            ("job", Json::Raw(job)),
        ]))
    }

    /// JavaScript in a browser part's page (PRT-11): the same request, with
    /// `in`, the part's reference.
    fn run_javascript_in(&mut self, part: &str, code: &str) -> Pending<Result<String, XtError>> {
        self.later(Json::object([
            ("kind", Json::from("javascript")),
            ("code", Json::from(code)),
            ("in", Json::from(part)),
        ]))
    }

    /// The page reads a url (URL-1): `{"kind": "readUrl", "url"}`, answered
    /// with `xt_reply_data` (base64) or `xt_reply_failed`.
    fn read_url(&mut self, url: &str) -> Pending<Result<Vec<u8>, XtError>> {
        self.later(Json::object([
            ("kind", Json::from("readUrl")),
            ("url", Json::from(url)),
        ]))
    }

    /// The page lists its files (FLD-2): `{"kind": "listFolder", "path",
    /// "folders", "detailed"}`, answered with the names (or detailed lines,
    /// FLD-3), one a line, as data
    /// (`xt_reply_data`), or `xt_reply_failed`.
    fn list_folder(
        &mut self,
        path: &str,
        folders: bool,
        detailed: bool,
    ) -> Pending<Result<Vec<u8>, XtError>> {
        self.later(Json::object([
            ("kind", Json::from("listFolder")),
            ("path", Json::from(path)),
            ("folders", Json::Raw(folders.to_string())),
            ("detailed", Json::Raw(detailed.to_string())),
        ]))
    }

    /// `there is a file|folder` (URL-4, VFS-1): `{"kind": "exists", "path",
    /// "folder"}`, answered with `xt_reply_script` "true" or "false".
    fn path_exists(&mut self, path: &str, folder: bool) -> Pending<bool> {
        self.later(Json::object([
            ("kind", Json::from("exists")),
            ("path", Json::from(path)),
            ("folder", Json::Raw(folder.to_string())),
        ]))
    }

    /// `create folder` (URL-5, VFS-1): `{"kind": "createFolder", "path"}`,
    /// answered with `xt_reply_saved` or `xt_reply_failed`.
    fn create_folder(&mut self, path: &str) -> Pending<Result<(), XtError>> {
        self.later(Json::object([
            ("kind", Json::from("createFolder")),
            ("path", Json::from(path)),
        ]))
    }

    /// `delete file|folder` (URL-9, VFS-1): `{"kind": "deletePath", "path",
    /// "folder"}`, answered as `create folder` is.
    fn delete_path(&mut self, path: &str, folder: bool) -> Pending<Result<(), XtError>> {
        self.later(Json::object([
            ("kind", Json::from("deletePath")),
            ("path", Json::from(path)),
            ("folder", Json::Raw(folder.to_string())),
        ]))
    }

    /// `rename` (SYS-2): `{"kind": "renamePath", "path", "to"}`, answered
    /// as `create folder` is.
    fn rename_path(&mut self, from: &str, to: &str) -> Pending<Result<(), XtError>> {
        self.later(Json::object([
            ("kind", Json::from("renamePath")),
            ("path", Json::from(from)),
            ("to", Json::from(to)),
        ]))
    }

    /// `the machine` and the like (SYS-3): `{"kind": "systemFact", "what",
    /// "folder"}`, answered with `xt_reply_script` (`folder` is whatever it
    /// is asked about): a page knows few of
    /// them, the native app around one knows them all.
    /// Sockets (SCK-8): `{"kind": "socket", "call"}`, the call as
    /// `SocketCall::to_wire` writes it, which only the app reads; answered
    /// with `xt_reply_data` or `xt_reply_failed`.
    fn socket(&mut self, call: xt_core::SocketCall) -> Pending<Result<Vec<u8>, XtError>> {
        self.later(Json::object([
            ("kind", Json::from("socket")),
            (
                "list",
                Json::Raw((call.request == xt_core::SocketRequest::List).to_string()),
            ),
            ("call", Json::from(call.to_wire().as_str())),
        ]))
    }

    fn system_fact(&mut self, what: &xt_core::SystemFact) -> Pending<String> {
        self.later(Json::object([
            ("kind", Json::from("systemFact")),
            ("what", Json::from(what.name())),
            ("folder", Json::from(what.about().as_str())),
        ]))
    }

    /// The page writes a url (URL-2): `{"kind": "writeUrl", "url", "data"
    /// (base64), "append"}`, answered with `xt_reply_saved` or
    /// `xt_reply_failed`.
    fn write_url(&mut self, url: &str, data: &[u8], append: bool) -> Pending<Result<(), XtError>> {
        let coded: String = xt_core::base64::encode(data)
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        self.later(Json::object([
            ("kind", Json::from("writeUrl")),
            ("url", Json::from(url)),
            ("data", Json::from(coded.as_str())),
            ("append", Json::Raw(append.to_string())),
        ]))
    }
}

/// One engine and its web host.
pub struct Engine {
    interp: Interpreter,
    host: WebHost,
    /// The pixels of the last paint preview (PNT-15), which the page reads
    /// straight from memory (`xt_bytes_ptr`, `xt_bytes_len`), as text or
    /// base64 would make every frame larger and slower.
    bytes: Vec<u8>,
    /// The controls of the last view (BKD-7).
    sent: Sent,
}

impl Default for Engine {
    fn default() -> Self {
        let mut interp = Interpreter::new();
        interp.set_turn(TURN);
        // Native standard-library modules (LIB-6).
        xt_compress::register(&mut interp);
        xt_image::register(&mut interp);
        xt_xml::register(&mut interp);
        xt_midi::register(&mut interp);
        xt_database::register(&mut interp);
        xt_speech::register(&mut interp);
        xt_record::register(&mut interp);
        xt_midi_ports::register(&mut interp);
        // OUT-5: text outlines are an add-in a build may leave out (the
        // `outlines` feature); without it, `textOutlines` says so.
        #[cfg(feature = "outlines")]
        xt_outline::register(&mut interp);
        #[cfg(not(feature = "outlines"))]
        interp.register_native("xtTextOutlines", |_| {
            Err(xt_core::XtError::new(
                "textOutlines: this program was built without text outlines (the outlines module)",
            ))
        });
        Engine {
            interp,
            host: WebHost::default(),
            bytes: Vec::new(),
            sent: Sent::new(),
        }
    }
}

/// How many instructions run between two looks at the clock (INT-1): a few
/// milliseconds' worth, so the page can give the browser a turn about when
/// it means to.
const TURN: u32 = 20_000;

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    /// The person asked to stop the script (INT-2): `stopping` if it will.
    pub fn interrupt(&mut self) -> String {
        let status = match self.interp.interrupt() {
            true => "stopping",
            false => "kept",
        };
        self.answer(status, None)
    }

    /// DBG-2: turn debugging on, for an IDE: the input is a JSON object whose
    /// `stacks` are the names of its own stacks, which are never paused. None
    /// turns it off.
    pub fn debugging(&mut self, request: &str) -> String {
        match parse_request(request) {
            Ok(r) => {
                let list = r.get("stacks").and_then(Value::as_array);
                let names: Vec<String> = list
                    .map(|a| a.iter().map(|(_, v)| v.text().to_string()).collect())
                    .unwrap_or_default();
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                self.interp.set_debugging(!names.is_empty());
                self.interp.set_debugger_stacks(&names);
                self.answer("set", None)
            }
            Err(e) => self.error(&e),
        }
    }

    /// Load a script. Its handlers are remembered; its loose statements run
    /// on the next `run`.
    pub fn load(&mut self, source: &str) -> String {
        match self.interp.load(source) {
            Ok(()) => self.answer("loaded", None),
            Err(e) => self.error(&e),
        }
    }

    /// Run until the script finishes, sleeps, or waits for the page.
    /// `now_ms` is the page's clock (`Date.now()`): milliseconds since 1970.
    pub fn run(&mut self, now_ms: f64) -> String {
        if now_ms.is_finite() && now_ms > 0.0 {
            self.host.now = std::time::Duration::from_secs_f64(now_ms / 1000.0);
        }
        match self.interp.run(&mut self.host) {
            Ok(Status::Finished) => self.answer("finished", None),
            Ok(Status::Paused) => {
                let keys = Json::Raw(self.interp.heeds_interrupts().to_string());
                self.answer("paused", Some(("keys", keys)))
            }
            // `wait ... with messages` (CTL-14): as idle, so the page's
            // job ends and events run; the timer carries the script on.
            Ok(Status::Sleeping(duration)) if self.interp.is_waiting_with_messages() => {
                let ms = duration.as_secs_f64() * 1000.0;
                self.answer("idle", Some(("ms", Json::Number(ms))))
            }
            Ok(Status::Sleeping(duration)) => {
                let ms = duration.as_secs_f64() * 1000.0;
                self.answer("sleeping", Some(("ms", Json::Number(ms))))
            }
            // Nothing running, but a message sent `in` some time is due
            // later (TMR-2): the page calls `run` again after `ms`.
            Ok(Status::Idle(duration)) => {
                let ms = duration.as_secs_f64() * 1000.0;
                self.answer("idle", Some(("ms", Json::Number(ms))))
            }
            // Parked until a modal stack closes: the page keeps sending
            // events, and they carry the script on.
            Ok(Status::Waiting) if self.interp.is_waiting_for_modal() => self.answer("modal", None),
            // Paused for the debugger (DBG-3): its windows get events, as
            // over a modal stack. `ms`: when one of them has a message due.
            Ok(Status::AtBreakpoint) => {
                let wait = self.interp.debug_wait();
                let ms = wait.map_or(Json::Raw("null".into()), |w| {
                    Json::Number(w.as_secs_f64() * 1000.0)
                });
                self.answer("debugging", Some(("ms", ms)))
            }
            Ok(Status::Waiting) => {
                let request = self.host.request.clone().unwrap_or_else(|| "null".into());
                self.answer("waiting", Some(("request", Json::Raw(request))))
            }
            Err(e) => self.error(&e),
        }
    }

    /// Give the page's answer to what the script is waiting for.
    pub fn reply(&mut self, reply: HostReply) -> String {
        match self.interp.reply(reply) {
            Ok(()) => {
                self.host.request = None;
                self.answer("replied", None)
            }
            Err(e) => self.error(&e),
        }
    }

    /// The page read the file the script asked to open: turn its text into
    /// a stack. A file that is not a stack becomes the reply's error, which
    /// the script can catch.
    /// The value of JavaScript the page ran, as text (JS-1).
    pub fn reply_script(&mut self, value: &str) -> String {
        if self.waiting_for("foreign") {
            return self.reply(HostReply::Foreign(foreign::answer_from_wire(value)));
        }
        self.reply(HostReply::Script(Ok(value.to_string())))
    }

    /// What a url held, as base64 (URL-1).
    pub fn reply_data(&mut self, base64: &str) -> String {
        let read = xt_core::base64::decode(base64);
        self.reply(HostReply::Read(read))
    }

    pub fn reply_opened(&mut self, file_text: &str) -> String {
        let tree = xt_stackfile::decode(file_text.as_bytes());
        self.reply(HostReply::Opened(tree))
    }

    /// `open stack`: the file's bytes in base64, so binary stacks
    /// (`.oxtstack`, `.livecode`, `.rev`; OXT-5) arrive whole.
    pub fn reply_opened_data(&mut self, base64: &str) -> String {
        let tree = xt_core::base64::decode(base64).and_then(|bytes| xt_stackfile::decode(&bytes));
        self.reply(HostReply::Opened(tree))
    }

    /// A click or another event from the page (BKD-1). `request` is JSON:
    /// `{"ref": "button id 3 of stack id 1", "message": "mouseUp"}`. Call
    /// `run` afterwards to run the handler.
    pub fn send(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let reference = field(&r, "ref")?;
            let message = field(&r, "message")?;
            // Parameters, such as the key of a keyDown (EVT-1).
            let args: Vec<String> = r
                .get("args")
                .and_then(Value::as_array)
                .map(|a| a.iter().map(|(_, v)| v.text().to_string()).collect())
                .unwrap_or_default();
            self.interp.send_event_with(&reference, &message, args)
        });
        match result {
            Ok(()) => self.answer("sent", None),
            Err(e) => self.error(&e),
        }
    }

    /// The program is starting (STU-1): the next stack opened gets
    /// `startup`. A standalone says so before opening its stack.
    pub fn start_up(&mut self) -> String {
        self.interp.start_up();
        self.answer("ok", None)
    }

    /// A press in a list field (LFD-4): `{"ref", "line", "extend",
    /// "toggle"}`, line 0 below the field's lines. Answers `{"taken":
    /// true|false}`; call `run` afterwards for its selectionChanged.
    pub fn list_click(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let line = r
                .get("line")
                .map(|v| v.text().to_string())
                .unwrap_or_default();
            let line = line
                .trim()
                .parse::<usize>()
                .map_err(|_| XtError::new("The list click's line must be a whole number"))?;
            let on = |k: &str| r.get(k).is_some_and(|v| v.text() == "true");
            self.interp
                .list_click(&field(&r, "ref")?, line, on("extend"), on("toggle"))
        });
        match result {
            Ok(taken) => self.answer("listed", Some(("taken", Json::Raw(taken.to_string())))),
            Err(e) => self.error(&e),
        }
    }

    /// A cell of an unlocked table entered or left (TBL-9, TBL-10):
    /// `{"ref", "row", "column"}`, and `"text"` when it was left. Answers
    /// `{"sent": true|false}`; call `run` afterwards for openCell or
    /// closeCell.
    pub fn cell_event(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let number = |k: &str| {
                r.get(k)
                    .map(|v| v.text().trim().to_string())
                    .unwrap_or_default()
                    .parse::<usize>()
                    .map_err(|_| XtError::new(format!("The cell's {k} must be a whole number")))
            };
            let text = r.get("text").map(|v| v.text().to_string());
            self.interp.cell_event(
                &field(&r, "ref")?,
                number("row")?,
                number("column")?,
                text.as_deref(),
            )
        });
        match result {
            Ok(sent) => self.answer("cell", Some(("sent", Json::Raw(sent.to_string())))),
            Err(e) => self.error(&e),
        }
    }

    /// The mainstacks with changes not saved (IDE-4): `{"stacks": [names]}`.
    pub fn changed_stacks(&mut self) -> String {
        // Not `answer`, which hands over what waits for the page (messages,
        // sounds, warnings): this may be asked in the middle of a run.
        let names = self.interp.changed_stacks();
        Json::object([
            ("status", Json::from("changed")),
            ("stacks", Json::strings(&names)),
        ])
        .to_string()
    }

    /// After an event has run: was it left to the page (EVT-1)? Answers
    /// `{"status":"passed","passed":true|false}`.
    pub fn event_passed(&mut self) -> String {
        let passed = self.interp.event_passed();
        self.answer("passed", Some(("passed", Json::Raw(passed.to_string()))))
    }

    /// Where the pointer is, card-relative (EVT-2): `{"x", "y", "down"}`,
    /// and `"click": true` when this is where a click happened.
    /// Drag and drop from the page (DRG-2): `{"op": "begin", "ref",
    /// "text", "files", "html"}` starts or updates a drag over an object,
    /// `{"op": "end"}` forgets it, `{"op": "state"}` only asks. The answer
    /// always says whether the drop is accepted, and the drag action.
    pub fn drag(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let op = field(&r, "op")?;
            match op.as_str() {
                "begin" => {
                    let mut data = xt_core::Array::new();
                    for key in ["text", "files", "html"] {
                        if let Some(v) = r.get(key) {
                            data.set(key, v.clone());
                        }
                    }
                    let dest = r.get("ref").map(|v| v.text().to_string());
                    self.interp.set_drag(data, dest.as_deref(), None);
                }
                "end" => self.interp.end_drag(),
                "state" => {}
                // A drag from inside a stack (DRG-3).
                "press" => self.interp.press_before_drag(&field(&r, "ref")?),
                "over" => {
                    let dest = r.get("ref").map(|v| v.text().to_string());
                    let at = r.get("at").and_then(|v| v.text().parse().ok());
                    self.interp
                        .drag_over(dest.as_deref().filter(|d| !d.is_empty()), at);
                }
                "refuse" => self.interp.refuse_drag(),
                other => return Err(XtError::new(format!("Unknown drag op {other}"))),
            }
            Ok(())
        });
        match result {
            Ok(()) => {
                let (accept, action) = self.interp.drag_state();
                let offered = self.interp.drag_offered();
                let (text, image) = self.interp.drag_looks();
                // DRG-11: null unless a script set one.
                let (interval, near) = self.interp.double_click();
                let cursor = self.interp.drag_cursor().map_or("null".to_string(), |c| {
                    xt_core::json::to_json(&c, xt_core::json::Layout::Page, None)
                });
                self.answer(
                    "drag",
                    Some((
                        "drag",
                        Json::object([
                            ("accept", Json::Raw(accept.to_string())),
                            ("action", Json::from(action.as_str())),
                            ("offered", Json::Raw(offered.to_string())),
                            ("text", Json::from(text.as_str())),
                            ("image", Json::from(image.as_str())),
                            ("cursor", Json::Raw(cursor)),
                            ("delta", Json::Raw(self.interp.drag_delta().to_string())),
                            // EVT-30: read with `state` at each press.
                            ("doubleClick", Json::Raw(format!("[{interval},{near}]"))),
                        ]),
                    )),
                )
            }
            Err(e) => self.error(&e),
        }
    }

    pub fn pointer(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let num = |k: &str| -> Result<i64, XtError> {
                field(&r, k)?
                    .parse::<f64>()
                    .map(|n| n.round() as i64)
                    .map_err(|_| XtError::new(format!("The pointer's {k} must be a number")))
            };
            let (x, y) = (num("x")?, num("y")?);
            let yes = |k: &str| r.get(k).is_some_and(|v| v.text() == "true");
            self.interp.set_pointer(x, y, yes("down"));
            // EVT-16: the button held, for `mouse(3)`.
            let held = r.get("held").and_then(|v| v.text().parse().ok());
            self.interp.set_held_button(held.unwrap_or(0));
            // Optional (EVT-4): the pointer on the screen and the part or
            // card under it; before the click, which notes its stack.
            if r.get("sx").is_some() {
                let over = r.get("over").map(|v| v.text().to_string());
                self.interp
                    .set_screen_pointer(num("sx")?, num("sy")?, over.as_deref());
                // EVT-19: the character under the pointer, over a field.
                let index = r.get("char").and_then(|v| v.text().parse().ok());
                self.interp.set_mouse_char(over.as_deref(), index);
            }
            if yes("click") {
                self.interp.set_click(x, y);
            }
            Ok(())
        });
        match result {
            Ok(()) => self.answer("set", None),
            Err(e) => self.error(&e),
        }
    }

    /// The person edits a card with the mouse (EDM-4): `{"ref", "op":
    /// "press", "x", "y"}` or `{"ref", "op": "box", "left", "top", "right",
    /// "bottom"}`, with `"extend": true` for Shift. Call `run` afterwards.
    /// Answers `{"hit": true|false}`: whether something was there.
    ///
    /// Dragging (EDM-5, EDM-6): `"op": "move"` with `"dx", "dy"`, or
    /// `"resize"` with those, `"control"`, and `"handle"`. With `"preview":
    /// true` nothing changes, and the answer is `{"places": [[ref, rect
    /// before, rect after], ...]}`.
    pub fn edit(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let num = |k: &str| -> Result<f64, XtError> {
                let n = field(&r, k)?.parse::<f64>();
                n.map_err(|_| XtError::new(format!("The edit's {k} must be a number")))
            };
            // With a paint tool (PNT-8): the mouse's path, "x,y x,y ...".
            if field(&r, "op")? == "paint" {
                let path = parse_points(&field(&r, "points")?)?;
                let card = field(&r, "ref")?;
                let hit = self.interp.paint_stroke(
                    &card,
                    &path,
                    r.get("tool").map(Value::text),
                    &mut self.host,
                )?;
                return Ok(("hit", hit.to_string()));
            }
            let event = match field(&r, "op")?.as_str() {
                "press" => xt_core::EditEvent::Press {
                    x: num("x")?,
                    y: num("y")?,
                    // Option-click (EDM-13); an older page doesn't send it.
                    any: field(&r, "any").is_ok_and(|v| v == "true"),
                },
                "box" => xt_core::EditEvent::Box {
                    rect: [num("left")?, num("top")?, num("right")?, num("bottom")?],
                },
                "move" => xt_core::EditEvent::Move {
                    dx: num("dx")?,
                    dy: num("dy")?,
                },
                "point" => xt_core::EditEvent::Point {
                    control: field(&r, "control")?,
                    index: field(&r, "index")?
                        .parse()
                        .map_err(|_| XtError::new("A point's index must be a whole number"))?,
                    x: num("x")?,
                    y: num("y")?,
                },
                // A gradient's handle (GRD-7).
                "gradient" => xt_core::EditEvent::GradientPoint {
                    control: field(&r, "control")?,
                    key: field(&r, "key")?,
                    x: num("x")?,
                    y: num("y")?,
                },
                // Double-click on a point (GRC-11).
                "curve" => xt_core::EditEvent::Curve {
                    control: field(&r, "control")?,
                    index: field(&r, "index")?
                        .parse()
                        .map_err(|_| XtError::new("A point's index must be a whole number"))?,
                },
                // With an object tool, a press and its release (TL-3).
                "create" => xt_core::EditEvent::Create {
                    from: (num("x1")?, num("y1")?),
                    to: (num("x2")?, num("y2")?),
                    path: match r.get("points") {
                        Some(v) => parse_points(v.text())?,
                        None => Vec::new(),
                    },
                    style: field(&r, "style").unwrap_or_default(),
                    svg: field(&r, "svgpath").unwrap_or_default(),
                },
                // Command- or Option-click while drawing (TL-11).
                "pointer" => xt_core::EditEvent::Pointer,
                // Option-double-click on a graphic's line (GRC-12).
                "addPoint" => xt_core::EditEvent::AddPoint {
                    x: num("x")?,
                    y: num("y")?,
                },
                "resize" => xt_core::EditEvent::Resize {
                    control: field(&r, "control")?,
                    handle: field(&r, "handle")?,
                    // Option on an image's handle (EDM-14).
                    crop: field(&r, "crop").is_ok_and(|v| v == "true"),
                    dx: num("dx")?,
                    dy: num("dy")?,
                },
                other => return Err(XtError::new(format!("Unknown edit op {other}"))),
            };
            let yes = |k: &str| r.get(k).is_some_and(|v| v.text() == "true");
            let card = field(&r, "ref")?;
            if yes("preview") {
                // A path's handle (GRC-6): the shape it would make.
                if let xt_core::EditEvent::Point {
                    control,
                    index,
                    x,
                    y,
                } = &event
                {
                    let made = self.interp.path_preview(control, *index, (*x, *y))?;
                    let mut answer = xt_core::Array::new();
                    if let Some([path, rect, path_box, handles]) = made {
                        answer.set("svgpath", Value::from(path));
                        answer.set("rect", Value::from(rect));
                        answer.set("pathBox", Value::from(path_box));
                        answer.set("pathHandles", Value::from(handles));
                    }
                    let json = xt_core::json::to_json(
                        &Value::from(answer),
                        xt_core::json::Layout::Page,
                        None,
                    );
                    return Ok(("path", json));
                }
                // A new control being drawn (TL-8): as it would be made.
                if let xt_core::EditEvent::Create {
                    from,
                    to,
                    path,
                    style,
                    svg,
                } = event
                {
                    let part = self.interp.create_preview(
                        &card,
                        from,
                        to,
                        (&path, &style, &svg),
                        &mut self.host,
                    )?;
                    let json = part.map_or("null".to_string(), |part| {
                        xt_core::json::to_json(&part, xt_core::json::Layout::Page, None)
                    });
                    return Ok(("part", json));
                }
                let places = self.interp.edit_preview(&card, &event, yes("extend"))?;
                let places: Vec<Value> = places
                    .into_iter()
                    .map(|(control, from, to)| {
                        let place = [control, from, to].map(Value::from);
                        Value::from(xt_core::Array::from_list(place.to_vec()))
                    })
                    .collect();
                let places = Value::from(xt_core::Array::from_list(places));
                let json = xt_core::json::to_json(&places, xt_core::json::Layout::Page, None);
                return Ok(("places", json));
            }
            let hit = self.interp.edit_event(&card, event, yes("extend"))?;
            Ok(("hit", hit.to_string()))
        });
        match result {
            Ok((key, json)) => self.answer("edited", Some((key, Json::Raw(json)))),
            Err(e) => self.error(&e),
        }
    }

    /// Would anything hear a message (EVT-12): `{"ref", "message"}`.
    /// Answers `{"heard": true}` or false. Runs nothing.
    pub fn heard(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            Ok(self
                .interp
                .heard(&field(&r, "ref")?, &field(&r, "message")?))
        });
        match result {
            Ok(heard) => self.answer("heard", Some(("heard", Json::Raw(heard.to_string())))),
            Err(e) => self.error(&e),
        }
    }

    /// What each piece of a script is (IDE-8), to color it as it is typed:
    /// the script itself, no JSON. Answers `{"words": "0 2 keyword,..."}`:
    /// each piece's start and length in UTF-16 units, as a page counts, and
    /// its kind. Runs nothing.
    pub fn script_words(&mut self, script: &str) -> String {
        // Where each character is, in UTF-16 units; one more for the end.
        let mut at = Vec::with_capacity(script.len() + 1);
        let mut n = 0;
        for c in script.chars() {
            at.push(n);
            n += c.len_utf16();
        }
        at.push(n);
        let words: Vec<String> = xt_core::script_colors::words(script)
            .iter()
            .map(|p| {
                let (a, b) = (at[p.start], at[p.start + p.len]);
                format!("{a} {} {}", b - a, p.kind.name())
            })
            .collect();
        self.answer(
            "words",
            Some(("words", Json::from(words.join(",").as_str()))),
        )
    }

    /// What can complete the word being typed in a script (IDE-9):
    /// `{"ref", "text", "at", "snippet"}`, the caret counted in UTF-16 units
    /// as a page counts; with `snippet`, only the one with that name.
    /// Answers `{"from", "choices": [{"label", "kind", "note", "insert",
    /// "stops": "number start length,..."}]}`, in the same units. Runs
    /// nothing.
    pub fn complete(&mut self, request: &str) -> String {
        let units = |text: &str, chars: usize| -> usize {
            text.chars().take(chars).map(char::len_utf16).sum()
        };
        let result = parse_request(request).and_then(|r| {
            let text = field(&r, "text")?;
            let at: usize = field(&r, "at")?.parse().unwrap_or(0);
            let mut seen = 0;
            let caret = text
                .chars()
                .take_while(|c| {
                    seen += c.len_utf16();
                    seen <= at
                })
                .count();
            let snippet = field(&r, "snippet").unwrap_or_default();
            let offer = self
                .interp
                .complete(&field(&r, "ref")?, &text, caret, &snippet)?;
            let choices = offer.choices.iter().map(|c| {
                let stops: Vec<String> = c
                    .stops
                    .iter()
                    .map(|s| {
                        let start = units(&c.insert, s.start);
                        let len = units(&c.insert, s.start + s.len) - start;
                        format!("{} {start} {len}", s.number)
                    })
                    .collect();
                Json::object([
                    ("label", Json::from(c.label.as_str())),
                    ("kind", Json::from(c.kind.as_str())),
                    ("note", Json::from(c.note.as_str())),
                    ("insert", Json::from(c.insert.as_str())),
                    ("stops", Json::from(stops.join(",").as_str())),
                ])
            });
            Ok(Json::object([
                ("from", Json::Number(units(&text, offer.from) as f64)),
                ("choices", Json::Array(choices.collect())),
            ]))
        });
        match result {
            Ok(offer) => self.answer("completed", Some(("offer", offer))),
            Err(e) => self.error(&e),
        }
    }

    /// What a stroke so far paints (PNT-15): `{"ref", "points"}`, the card
    /// and the mouse's path "x,y x,y ...". Answers `{"frame": {"image",
    /// "rect", "width", "height", "changed"}}`, or no frame when nothing
    /// would be painted; the changed box's pixels are left in `bytes`.
    pub fn paint_preview(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let path = parse_points(&field(&r, "points")?)?;
            self.interp.paint_preview(&field(&r, "ref")?, &path)
        });
        match result {
            Ok(Some(frame)) => {
                let list = |n: &[String]| format!("[{}]", n.join(","));
                let rect: Vec<String> = frame.rect.iter().map(|v| v.to_string()).collect();
                let changed: Vec<String> = frame.changed.iter().map(|v| v.to_string()).collect();
                let json = Json::object([
                    (
                        "image",
                        Json::from(frame.image.unwrap_or_default().as_str()),
                    ),
                    ("rect", Json::Raw(list(&rect))),
                    ("width", Json::Raw(frame.width.to_string())),
                    ("height", Json::Raw(frame.height.to_string())),
                    ("changed", Json::Raw(list(&changed))),
                ]);
                self.bytes = frame.rgba;
                self.answer("painted", Some(("frame", json)))
            }
            Ok(None) => {
                self.bytes.clear();
                self.answer("painted", None)
            }
            Err(e) => self.error(&e),
        }
    }

    /// A picture file no browser draws, such as a QuickDraw picture
    /// (IMG-22), as a PNG for the page to show: `{"picture"}` in base64.
    /// The answer's `png` is base64, empty when it can't be read.
    pub fn picture_png(&mut self, request: &str) -> String {
        use xt_core::ImageCodec;
        let picture =
            parse_request(request).and_then(|r| xt_core::base64::decode(&field(&r, "picture")?));
        match picture {
            Ok(bytes) => {
                let png: String = xt_image::Codec
                    .decode(&bytes)
                    .map(|p| xt_core::base64::encode(&xt_image::encode_png(&p)))
                    .unwrap_or_default()
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect();
                self.answer("png", Some(("png", Json::from(png.as_str()))))
            }
            Err(e) => self.error(&e),
        }
    }

    /// An image's SVG, drawn as a PNG (DRW-4): `{"ref", "src", "width",
    /// "height", "png"}`, the PNG in base64.
    pub fn pixels(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let num = |k: &str| {
                field(&r, k)?
                    .parse::<f64>()
                    .map_err(|_| XtError::new(format!("The {k} must be a number")))
            };
            let size = (num("width")?, num("height")?);
            let png = xt_core::base64::decode(&field(&r, "png")?)?;
            self.interp
                .set_pixels(&field(&r, "ref")?, &field(&r, "src")?, size, png)
        });
        match result {
            Ok(()) => self.answer("set", None),
            Err(e) => self.error(&e),
        }
    }

    /// The keyboard focus moved to a control, or away (EVT-20): `{"ref"}`.
    pub fn focus(&mut self, request: &str) -> String {
        match parse_request(request) {
            Ok(r) => {
                let reference = r
                    .get("ref")
                    .map(|v| v.text().to_string())
                    .unwrap_or_default();
                self.interp.set_focused(&reference);
                self.answer("set", None)
            }
            Err(e) => self.error(&e),
        }
    }

    /// A click landed in a field's text (EVT-5): `{"ref", "char"}`, the
    /// character it came before, counted from 0.
    pub fn click_char(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let index = field(&r, "char")?
                .parse::<usize>()
                .map_err(|_| XtError::new("The click's char must be a whole number"))?;
            self.interp.set_click_char(&field(&r, "ref")?, index)
        });
        match result {
            Ok(()) => self.answer("set", None),
            Err(e) => self.error(&e),
        }
    }

    /// The keys held down (KEY-4): `{"shift", "option", "command",
    /// "control", "capsLock"}` as true or false, and `"keys"`, the codes of
    /// every key held down, separated by commas.
    /// What became of an address the page loads (URL-17): `{"id", "got",
    /// "total"}` while it comes, `{"id", "reply"}` when it is done, the
    /// reply as a library's answer (FGN-4). The page then calls `run`.
    pub fn web_news(&mut self, request: &str) -> String {
        use xt_core::web::{WebNews, WebReply};
        let news = parse_request(request).and_then(|r| {
            let text = |k: &str| r.get(k).map(|v| v.text().to_string()).unwrap_or_default();
            let id: u64 = text("id").parse().unwrap_or(0);
            let reply = text("reply");
            if reply.is_empty() {
                let got = text("got").parse().unwrap_or(0);
                let total = text("total").parse().ok();
                return Ok((id, WebNews::Loading { got, total }));
            }
            let value = xt_core::foreign::answer_from_wire(&reply)?;
            Ok((id, WebNews::Done(WebReply::from_value(&value)?)))
        });
        match news {
            Ok((id, news)) => {
                self.interp.web_news(id, news);
                self.answer("set", None)
            }
            Err(e) => self.error(&e),
        }
    }

    /// A message from outside (MID-6): `{"target", "message", "args"}`, the
    /// values as `foreign::to_wire` writes them. The page then calls `run`.
    pub fn host_event(&mut self, request: &str) -> String {
        let event = parse_request(request).and_then(|r| {
            Ok(xt_core::HostEvent {
                target: field(&r, "target")?,
                message: field(&r, "message")?,
                args: foreign::from_wire(&field(&r, "args")?)?,
            })
        });
        match event {
            Ok(event) => {
                self.interp.host_event(event);
                self.answer("set", None)
            }
            Err(e) => self.error(&e),
        }
    }

    /// The page's sound ended (SND-2): the input is its name. A sound
    /// started since then keeps playing.
    pub fn sound_done(&mut self, name: &str) -> String {
        if self.host.sound.as_deref() == Some(name) {
            self.host.sound = None;
        }
        self.answer("set", None)
    }

    pub fn keys(&mut self, request: &str) -> String {
        let result = parse_request(request).map(|r| {
            let yes = |k: &str| r.get(k).is_some_and(|v| v.text() == "true");
            let modifiers = xt_core::Modifiers {
                shift: yes("shift"),
                option: yes("option"),
                command: yes("command"),
                control: yes("control"),
                caps_lock: yes("capsLock"),
            };
            let codes = r
                .get("keys")
                .map(|v| v.text().to_string())
                .unwrap_or_default()
                .split(',')
                .filter_map(|c| c.trim().parse::<u32>().ok())
                .collect();
            self.interp.set_keys(modifiers, codes);
        });
        match result {
            Ok(()) => self.answer("set", None),
            Err(e) => self.error(&e),
        }
    }

    /// The person selected text in a field (SEL-2): `{"ref", "start",
    /// "end"}` in characters from 0, the end not included.
    pub fn selection(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let num = |k: &str| -> Result<usize, XtError> {
                field(&r, k)?
                    .parse::<f64>()
                    .map(|n| n.max(0.0) as usize)
                    .map_err(|_| XtError::new(format!("The selection's {k} must be a number")))
            };
            // A report from before the script's own selection was shown.
            let seq = r.get("seq").map(|v| v.text().to_string());
            if seq.is_some_and(|s| !self.interp.selection_is_shown(&s)) {
                return Ok(());
            }
            self.interp
                .set_selection(&field(&r, "ref")?, num("start")?, num("end")?)
        });
        match result {
            Ok(()) => self.answer("set", None),
            Err(e) => self.error(&e),
        }
    }

    /// The person scrolled a field (SCL-2): `{"ref", "x", "y"}`.
    pub fn scrolled(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let num = |k: &str| -> Result<f64, XtError> {
                field(&r, k)?
                    .parse::<f64>()
                    .map_err(|_| XtError::new(format!("The scroll's {k} must be a number")))
            };
            self.interp
                .set_field_scroll(&field(&r, "ref")?, num("x")?, num("y")?)
        });
        match result {
            Ok(()) => self.answer("set", None),
            Err(e) => self.error(&e),
        }
    }

    /// The page changed a property, as a field does when someone types
    /// (BKD-2). `request` is JSON: `{"ref": ..., "name": "text", "value":
    /// ...}`; the value may be text or a JSON object or array.
    pub fn set_property(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let reference = field(&r, "ref")?;
            let name = field(&r, "name")?;
            let value = r.get("value").cloned().unwrap_or_default();
            self.interp.set_property(&reference, &name, value)
        });
        match result {
            Ok(()) => self.answer("set", None),
            Err(e) => self.error(&e),
        }
    }

    /// The page's screen size changed (WIN-4).
    /// The page tells the engine about the system: the input is a JSON
    /// object such as `{"appearance": "dark"}` (LIB-4). Keys given replace
    /// the ones known; others stay.
    /// When the `appearance` changes from what it was (not the first time
    /// it is given), the engine sends `systemAppearanceChanged` (THM-6);
    /// call `run` after it.
    pub fn set_host_info(&mut self, request: &str) -> String {
        match parse_request(request) {
            Ok(r) => {
                let before = self.host.info.get("appearance").cloned();
                for (key, value) in r.iter() {
                    self.host
                        .info
                        .insert(key.to_string(), value.text().to_string());
                }
                let after = self.host.info.get("appearance");
                if before.is_some() && before.as_ref() != after {
                    if let Err(err) = self.interp.system_appearance_changed() {
                        return self.error(&err);
                    }
                }
                self.answer("set", None)
            }
            Err(err) => self.error(&err),
        }
    }

    pub fn add_pictures(&mut self, pack: &str) -> String {
        match self.interp.add_pictures(pack) {
            Ok(()) => self.answer("set", None),
            Err(err) => self.error(&err),
        }
    }

    pub fn set_screen(&mut self, width: u32, height: u32) -> String {
        self.host.screen = (width, height);
        self.answer("set", None)
    }

    /// A window action from the page's window manager (WIN-5): `request` is
    /// JSON, `{"action": "focus" | "close" | "move" | "resize" | "minimize"
    /// | "restore" | "leaveFullscreen", "ref": "stack id 2", "rect": "10,40,410,340"}` (rect for
    /// move and resize only). Call `run` after it,
    /// to run the messages it sends.
    pub fn window(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let action = field(&r, "action")?;
            let reference = field(&r, "ref")?;
            match action.as_str() {
                "focus" => self.interp.focus_stack(&reference),
                "close" => self.interp.close_stack(&reference),
                "move" => self.interp.move_stack(&reference, &field(&r, "rect")?),
                "resize" => self.interp.resize_stack(&reference, &field(&r, "rect")?),
                "minimize" => self.interp.iconify_stack(&reference, true),
                "restore" => self.interp.iconify_stack(&reference, false),
                "leaveFullscreen" => self.interp.leave_fullscreen(&reference),
                other => Err(XtError::new(format!("Unknown window action \"{other}\""))),
            }
        });
        match result {
            Ok(()) => self.answer("done", None),
            Err(e) => self.error(&e),
        }
    }

    /// A menu item was chosen (MNU-3): `request` is JSON, `{"ref": <menu
    /// button>, "item": <line number, path, or label>}`. Call `run` after.
    pub fn menu(&mut self, request: &str) -> String {
        let result = parse_request(request).and_then(|r| {
            let reference = field(&r, "ref")?;
            // A system's own menu gives the item's line (MNU-51).
            if let Ok(line) = field(&r, "line") {
                let line = line
                    .parse()
                    .map_err(|_| XtError::new("A menu item's line is a number"))?;
                return self.interp.choose_menu_line(&reference, line);
            }
            let item = field(&r, "item")?;
            self.interp.choose_menu_item(&reference, &item)
        });
        match result {
            Ok(()) => self.answer("chosen", None),
            Err(e) => self.error(&e),
        }
    }

    /// The cursors alone, for the middle of a long script (CUR-6).
    fn cursors(&mut self) -> String {
        let json =
            xt_core::json::to_json(&self.interp.cursors(), xt_core::json::Layout::Page, None);
        self.answer("view", Some(("view", Json::Raw(json))))
    }

    /// What the page should show now (BKD-3), as `view` in the answer.
    pub fn view(&mut self) -> String {
        self.view_with(say_parts_once)
    }

    /// The fonts loaded (FNT-9), or one's file left in `bytes`.
    fn font(&mut self, address: &str) -> String {
        if !address.is_empty() {
            self.bytes = self.interp.font_bytes(address).unwrap_or_default();
            return self.answer("font", None);
        }
        let fonts = Value::from(self.interp.fonts_view().unwrap_or_default());
        let json = xt_core::json::to_json(&fonts, xt_core::json::Layout::Page, None);
        self.answer("fonts", Some(("fonts", Json::Raw(json))))
    }

    /// The same for a page that keeps the controls it was sent: one that is
    /// as it was in the last view is only `{"same": ref}` (BKD-7). `first`
    /// is for a page that has none.
    fn view_changes(&mut self, first: bool) -> String {
        let before = match first {
            true => Sent::new(),
            false => std::mem::take(&mut self.sent),
        };
        let mut sending = Sent::new();
        let answer = self.view_with(|view| {
            say_parts_once(view);
            say_changes(view, &before, &mut sending);
        });
        self.sent = sending;
        answer
    }

    fn view_with(&mut self, shorten: impl FnOnce(&mut Value)) -> String {
        match self.interp.view_with(&mut self.host) {
            Ok(mut view) => {
                shorten(&mut view);
                let json = xt_core::json::to_json(&view, xt_core::json::Layout::Page, None);
                self.answer("view", Some(("view", Json::Raw(json))))
            }
            Err(e) => self.error(&e),
        }
    }

    /// Give the page pictures of at least `from` bytes apart from the view
    /// (IMG-23).
    pub fn pictures_apart(&mut self, from: u32) {
        self.interp.set_pictures_apart(from as usize);
    }

    fn answer(&mut self, status: &str, extra: Option<(&str, Json)>) -> String {
        let messages = std::mem::take(&mut self.host.messages);
        let mut fields = vec![
            ("status", Json::from(status)),
            ("messages", Json::strings(&messages)),
        ];
        if let Some(field) = extra {
            fields.push(field);
        }
        // Sounds for the page to stop and play (SND-2).
        if std::mem::take(&mut self.host.stop_sound) {
            fields.push(("stopSound", Json::Raw("true".into())));
        }
        let sounds = std::mem::take(&mut self.host.sounds);
        if !sounds.is_empty() {
            fields.push(("sounds", Json::Array(sounds)));
        }
        // Beeps for the page to sound, if any (SND-1).
        if let Some(code) = self.host.quit.take() {
            fields.push(("quit", Json::Number(f64::from(code))));
        }
        if let Some(menu) = self.host.menu.take() {
            fields.push(("openMenu", menu));
        }
        let beeps = std::mem::take(&mut self.host.beeps);
        if beeps > 0 {
            fields.push(("beeps", Json::Number(f64::from(beeps))));
        }
        for (name, list) in [
            ("loads", std::mem::take(&mut self.host.loads)),
            ("stopLoads", std::mem::take(&mut self.host.stop_loads)),
        ] {
            if !list.is_empty() {
                fields.push((name, Json::Array(list)));
            }
        }
        let flushed = std::mem::take(&mut self.host.flushed);
        if !flushed.is_empty() {
            fields.push(("flushed", Json::Array(flushed)));
        }
        // For the system's clipboard, if a script changed it (CPY-5).
        if let Some(kinds) = self.host.clipboard.take() {
            let kinds = kinds.iter().map(|(kind, data)| {
                let coded = xt_core::base64::encode(data).replace(['\n', '\r'], "");
                Json::Array(vec![Json::from(kind.as_str()), Json::from(coded.as_str())])
            });
            fields.push(("clipboard", Json::Array(kinds.collect())));
        }
        // Warnings for the page's console, if any (WRN-1).
        let warnings = std::mem::take(&mut self.host.warnings);
        if !warnings.is_empty() {
            fields.push(("warnings", Json::Array(warnings)));
        }
        Json::object(fields).to_string()
    }

    fn error(&mut self, e: &XtError) -> String {
        let mut error = vec![("message", Json::from(e.message.as_str()))];
        if let Some(line) = e.line {
            error.push(("line", Json::Number((line + 1) as f64)));
        }
        self.answer("error", Some(("error", Json::object(error))))
    }
}

// ----- the exported functions ---------------------------------------------

/// The one engine of this module instance, with the two text buffers.
/// WebAssembly here runs on one thread, so a thread-local is enough.
#[derive(Default)]
struct Module {
    engine: Engine,
    input: Vec<u8>,
    output: Vec<u8>,
}

thread_local! {
    static MODULE: RefCell<Module> = RefCell::new(Module::default());
    /// Why the engine stopped, if it panicked (WEB-1): kept apart from
    /// `MODULE`, which a panic leaves borrowed, so the page can still read it.
    static PANIC: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Keep a panic's message and place before the module stops (WEB-1). A
/// panic in WebAssembly ends in a trap that tells the page nothing more
/// than "unreachable"; this is how the page can say why.
fn keep_panics() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            // The message, then where: "index out of bounds (at
            // crates/xt-core/src/interp.rs:120)".
            let payload = info.payload();
            let message = payload
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "a panic".to_string());
            let why = match info.location() {
                Some(at) => format!("{message} (at {}:{})", at.file(), at.line()),
                None => message,
            };
            // `try_with`: the hook mustn't panic again while the module ends.
            let _ = PANIC.try_with(|p| {
                if let Ok(mut p) = p.try_borrow_mut() {
                    *p = why;
                }
            });
        }));
    });
}

/// Where the message of the panic that stopped the engine starts (WEB-1).
#[no_mangle]
pub extern "C" fn xt_panic_ptr() -> *const u8 {
    PANIC.with(|p| p.borrow().as_ptr())
}

/// How many bytes that message has; 0 when there was none.
#[no_mangle]
pub extern "C" fn xt_panic_len() -> u32 {
    PANIC.with(|p| p.borrow().len() as u32)
}

/// Run `f` on the engine with the input text, and keep its JSON answer as
/// the output. Returns 0 when the answer's status is not `"error"`.
fn call(f: impl FnOnce(&mut Engine, &str) -> String) -> i32 {
    keep_panics();
    MODULE.with(|m| {
        let mut m = m.borrow_mut();
        let input = std::mem::take(&mut m.input);
        let answer = match String::from_utf8(input) {
            Ok(text) => f(&mut m.engine, &text),
            Err(_) => {
                let e = XtError::new("The text given to the engine is not UTF-8");
                m.engine.error(&e)
            }
        };
        let failed = answer.starts_with("{\"status\":\"error\"");
        m.output = answer.into_bytes();
        i32::from(failed)
    })
}

/// Make room for `len` bytes of input and return where to write them.
#[no_mangle]
pub extern "C" fn xt_input(len: u32) -> *mut u8 {
    keep_panics();
    MODULE.with(|m| {
        let mut m = m.borrow_mut();
        m.input.clear();
        m.input.resize(len as usize, 0);
        m.input.as_mut_ptr()
    })
}

/// Would anything hear a message (EVT-12): see `Engine::heard`.
#[no_mangle]
pub extern "C" fn xt_heard() -> i32 {
    call(|engine, text| engine.heard(text))
}

/// What each piece of a script is (IDE-8): see `Engine::script_words`.
#[no_mangle]
pub extern "C" fn xt_script_words() -> i32 {
    call(|engine, text| engine.script_words(text))
}

/// What can complete the word being typed (IDE-9): see `Engine::complete`.
#[no_mangle]
pub extern "C" fn xt_complete() -> i32 {
    call(|engine, text| engine.complete(text))
}

/// A stroke so far, shown while the mouse is down (PNT-15): see
/// `Engine::paint_preview`.
#[no_mangle]
pub extern "C" fn xt_paint_preview() -> i32 {
    call(|engine, text| engine.paint_preview(text))
}

/// Where the last paint preview's pixels start (PNT-15).
#[no_mangle]
pub extern "C" fn xt_bytes_ptr() -> *const u8 {
    MODULE.with(|m| m.borrow().engine.bytes.as_ptr())
}

/// How many bytes of pixels the last paint preview left.
#[no_mangle]
pub extern "C" fn xt_bytes_len() -> u32 {
    MODULE.with(|m| m.borrow().engine.bytes.len() as u32)
}

/// A font's file (FNT-9), by its address in the view's `fonts`, for the page
/// to read as `xt_bytes_ptr`; the input empty, those fonts as a list.
#[no_mangle]
pub extern "C" fn xt_font() -> i32 {
    call(|engine, address| engine.font(address))
}

/// Give the page pictures of at least `from` bytes apart from the view, for
/// it to read with the two calls below (IMG-23).
#[no_mangle]
pub extern "C" fn xt_pictures_apart(from: u32) {
    MODULE.with(|m| m.borrow_mut().engine.pictures_apart(from));
}

/// Where a picture of the last view starts (IMG-23): the engine's own copy,
/// so none is made for the page, and it stays only until the next view. Null for a number that isn't in the view.
#[no_mangle]
pub extern "C" fn xt_picture_ptr(number: u32) -> *const u8 {
    MODULE.with(|m| {
        let picture = m.borrow().engine.interp.picture_apart(number.into());
        picture.map_or(std::ptr::null(), |p| p.as_bytes().as_ptr())
    })
}

/// How many bytes a picture of the last view has (IMG-23).
#[no_mangle]
pub extern "C" fn xt_picture_len(number: u32) -> u32 {
    MODULE.with(|m| {
        let picture = m.borrow().engine.interp.picture_apart(number.into());
        picture.map_or(0, |p| p.as_bytes().len() as u32)
    })
}

/// Where the last JSON answer starts.
#[no_mangle]
pub extern "C" fn xt_output_ptr() -> *const u8 {
    MODULE.with(|m| m.borrow().output.as_ptr())
}

/// How many bytes the last JSON answer has.
#[no_mangle]
pub extern "C" fn xt_output_len() -> u32 {
    MODULE.with(|m| m.borrow().output.len() as u32)
}

/// Load the script in the input.
#[no_mangle]
pub extern "C" fn xt_load() -> i32 {
    call(|engine, text| engine.load(text))
}

/// Run until the script finishes, sleeps, or waits. `now_ms` is the
/// page's clock, `Date.now()`.
#[no_mangle]
pub extern "C" fn xt_run(now_ms: f64) -> i32 {
    call(|engine, _| engine.run(now_ms))
}

/// A click or another event from the page: the input is
/// `{"ref": ..., "message": ...}`. Then call `xt_run`.
#[no_mangle]
pub extern "C" fn xt_send() -> i32 {
    call(|engine, text| engine.send(text))
}

/// The value of JavaScript the page ran, as text (JS-1). Then `xt_run`.
#[no_mangle]
pub extern "C" fn xt_reply_script() -> i32 {
    call(|engine, text| engine.reply_script(text))
}

/// What a url held: the input is base64 (URL-1). Then `xt_run`.
#[no_mangle]
pub extern "C" fn xt_reply_data() -> i32 {
    call(|engine, text| engine.reply_data(text))
}

/// The person's selection in a field: `{"ref", "start", "end"}` (SEL-2).
#[no_mangle]
pub extern "C" fn xt_selection() -> i32 {
    call(|engine, text| engine.selection(text))
}

/// The person scrolled a field: `{"ref", "x", "y"}` (SCL-2).
#[no_mangle]
pub extern "C" fn xt_scrolled() -> i32 {
    call(|engine, text| engine.scrolled(text))
}

/// The mainstacks with changes not saved (IDE-4).
#[no_mangle]
pub extern "C" fn xt_changed_stacks() -> i32 {
    call(|engine, _| engine.changed_stacks())
}

/// After an event: was it left to the page? (EVT-1)
#[no_mangle]
pub extern "C" fn xt_event_passed() -> i32 {
    call(|engine, _| engine.event_passed())
}

/// Drag and drop: the input is `{"op", "ref", "text", "files", "html"}`
/// (DRG-2).
/// The person asked to stop the script (INT-2).
#[no_mangle]
pub extern "C" fn xt_interrupt() -> i32 {
    call(|engine, _| engine.interrupt())
}

/// The program is starting (STU-1).
#[no_mangle]
pub extern "C" fn xt_start_up() -> i32 {
    call(|engine, _| engine.start_up())
}

/// A cell of a table entered or left (TBL-9).
#[no_mangle]
pub extern "C" fn xt_cell_event() -> i32 {
    call(|engine, text| engine.cell_event(text))
}

/// A press in a list field (LFD-4).
#[no_mangle]
pub extern "C" fn xt_list_click() -> i32 {
    call(|engine, text| engine.list_click(text))
}

#[no_mangle]
pub extern "C" fn xt_drag() -> i32 {
    call(|engine, text| engine.drag(text))
}

/// Where the pointer is: the input is `{"x", "y", "down", "click"}` (EVT-2).
#[no_mangle]
pub extern "C" fn xt_pointer() -> i32 {
    call(|engine, text| engine.pointer(text))
}

/// Editing a card with the mouse (EDM-4): see `Engine::edit`.
#[no_mangle]
pub extern "C" fn xt_edit() -> i32 {
    call(|engine, text| engine.edit(text))
}

/// A picture no browser draws, as a PNG (IMG-22): see `Engine::picture_png`.
#[no_mangle]
pub extern "C" fn xt_picture_png() -> i32 {
    call(|engine, text| engine.picture_png(text))
}

/// An image's SVG as pixels (DRW-4): see `Engine::pixels`.
#[no_mangle]
pub extern "C" fn xt_pixels() -> i32 {
    call(|engine, text| engine.pixels(text))
}

/// A click in a field's text: the input is `{"ref", "char"}` (EVT-5).
#[no_mangle]
pub extern "C" fn xt_click_char() -> i32 {
    call(|engine, text| engine.click_char(text))
}

/// The keyboard focus moved: the input is `{"ref"}`, empty for none (EVT-20).
#[no_mangle]
pub extern "C" fn xt_focus() -> i32 {
    call(|engine, text| engine.focus(text))
}

/// Turn debugging on for an IDE's stacks (DBG-2).
#[no_mangle]
pub extern "C" fn xt_debugging() -> i32 {
    call(|engine, text| engine.debugging(text))
}

/// What became of a web address the page loads (URL-17).
#[no_mangle]
pub extern "C" fn xt_web_news() -> i32 {
    call(|engine, text| engine.web_news(text))
}

/// A message from outside for an object (MID-6).
#[no_mangle]
pub extern "C" fn xt_host_event() -> i32 {
    call(|engine, text| engine.host_event(text))
}

/// A sound the page played has ended: the input is its name (SND-2).
#[no_mangle]
pub extern "C" fn xt_sound_done() -> i32 {
    call(|engine, text| engine.sound_done(text))
}

/// The keys held down: the input is `{"shift", "option", "command",
/// "control", "capsLock", "keys"}` (KEY-4).
#[no_mangle]
pub extern "C" fn xt_keys() -> i32 {
    call(|engine, text| engine.keys(text))
}

/// The page changed a property: the input is `{"ref", "name", "value"}`.
#[no_mangle]
pub extern "C" fn xt_set_property() -> i32 {
    call(|engine, text| engine.set_property(text))
}

/// The page's screen size changed.
#[no_mangle]
pub extern "C" fn xt_screen(width: u32, height: u32) -> i32 {
    call(|engine, _| engine.set_screen(width, height))
}

/// What the page knows about the system: the input is a JSON object, such
/// as `{"appearance": "dark"}`, for the standard library's `hostInfo`.
#[no_mangle]
pub extern "C" fn xt_host_info() -> i32 {
    call(|engine, text| engine.set_host_info(text))
}

/// A pack of icons, patterns, and cursors (PIC-1): the input is its text.
#[no_mangle]
pub extern "C" fn xt_pictures() -> i32 {
    call(|engine, text| engine.add_pictures(text))
}

/// A window action: the input is `{"action", "ref", "rect"}`. Then `xt_run`.
#[no_mangle]
pub extern "C" fn xt_window() -> i32 {
    call(|engine, text| engine.window(text))
}

/// A menu item was chosen: the input is `{"ref", "item"}`. Then `xt_run`.
#[no_mangle]
pub extern "C" fn xt_menu() -> i32 {
    call(|engine, text| engine.menu(text))
}

/// What to show now, as `view` in the answer.
#[no_mangle]
pub extern "C" fn xt_view() -> i32 {
    call(|engine, text| match text {
        "first" => engine.view_changes(true),
        "changes" => engine.view_changes(false),
        "cursors" => engine.cursors(),
        _ => engine.view(),
    })
}

/// `pick` (PCK-1): the input is the button pressed (from 0), a return, and
/// the chosen line numbers by commas.
#[no_mangle]
pub extern "C" fn xt_reply_picked() -> i32 {
    call(|engine, text| {
        let (button, lines) = text.split_once('\n').unwrap_or((text, ""));
        let lines = lines
            .split(',')
            .filter_map(|n| n.trim().parse::<usize>().ok())
            .collect();
        engine.reply(HostReply::Picked(button.trim().parse().unwrap_or(0), lines))
    })
}

/// `answer`: the person chose button number `index` (counting from 0).
#[no_mangle]
pub extern "C" fn xt_reply_button(index: u32) -> i32 {
    call(|engine, _| engine.reply(HostReply::Button(index as usize)))
}

/// `ask` or a dialog form: the reply is the input text.
#[no_mangle]
pub extern "C" fn xt_reply_text() -> i32 {
    call(|engine, text| engine.reply(HostReply::Text(Some(text.to_string()))))
}

/// `ask` or a dialog form: the person cancelled.
#[no_mangle]
pub extern "C" fn xt_reply_cancel() -> i32 {
    call(|engine, _| engine.reply(HostReply::Text(None)))
}

/// `save stack`: the page saved the text.
#[no_mangle]
pub extern "C" fn xt_reply_saved() -> i32 {
    call(|engine, _| engine.reply(HostReply::Saved(Ok(()))))
}

/// `open stack`: the input is the file's text.
#[no_mangle]
pub extern "C" fn xt_reply_opened() -> i32 {
    call(|engine, text| engine.reply_opened(text))
}

/// `open stack`: the file's bytes, base64 (OXT-5). Then `xt_run`.
#[no_mangle]
pub extern "C" fn xt_reply_opened_data() -> i32 {
    call(|engine, text| engine.reply_opened_data(text))
}

/// `save stack` or `open stack` failed; the input says why. The script
/// sees it as an error it can catch with `try`.
#[no_mangle]
pub extern "C" fn xt_reply_failed() -> i32 {
    call(|engine, text| {
        let error = XtError::new(text);
        let reply = if engine.waiting_for("open") {
            HostReply::Opened(Err(error))
        } else if [
            "readUrl",
            "listFolder",
            "clipboard",
            "snapshot",
            "print",
            "socket",
        ]
        .iter()
        .any(|kind| engine.waiting_for(kind))
        {
            HostReply::Read(Err(error))
        } else if engine.waiting_for("foreign") {
            HostReply::Foreign(Err(error))
        } else if engine.waiting_for("javascript")
            || engine.waiting_for("shell")
            || engine.waiting_for("exists")
        {
            HostReply::Script(Err(error))
        } else {
            HostReply::Saved(Err(error))
        };
        engine.reply(reply)
    })
}

/// Read a JSON request from the page into an array.
fn parse_request(text: &str) -> Result<xt_core::Array, XtError> {
    match xt_core::json::from_json(text)? {
        Value::Array(array) => Ok((*array).clone()),
        Value::Text(_) | Value::Data(_) | Value::Typed(..) => {
            Err(XtError::new("The request must be a JSON object"))
        }
    }
}

/// A text field of a request, which must be there.
fn field(request: &xt_core::Array, name: &str) -> Result<String, XtError> {
    request
        .get(name)
        .map(|v| v.text().to_string())
        .ok_or_else(|| XtError::new(format!("The request has no \"{name}\"")))
}

impl Engine {
    /// Is the outstanding request an `open`? (Used to pick the kind of a
    /// failure reply.)
    /// Is the outstanding request of this kind? (To pick the kind of a
    /// failure reply.)
    fn waiting_for(&self, kind: &str) -> bool {
        self.host
            .request
            .as_deref()
            .is_some_and(|r| r.starts_with(&format!("{{\"kind\":\"{kind}\"")))
    }
}

/// The controls sent in a view, by `ref`.
type Sent = HashMap<String, Rc<xt_core::Array>>;

/// BKD-7: put `{"same": ref}` for each control that is the very one in
/// `before`. The engine keeps the description of a control that hasn't
/// changed (BKD-6), so the same memory is the same control; holding it here
/// keeps that memory from being used for another. What is sent, or stands,
/// goes in `now`.
fn say_changes(value: &mut Value, before: &Sent, now: &mut Sent) {
    let Value::Array(array) = value else {
        return;
    };
    let name = match (array.get("ref"), array.get("props")) {
        (Some(name), Some(_)) => Some(name.text().to_string()),
        _ => None,
    };
    if let Some(name) = name {
        let same = before.get(&name).is_some_and(|a| Rc::ptr_eq(a, array));
        // A control in two places is sent in the first.
        let twice = now.get(&name).is_some_and(|a| Rc::ptr_eq(a, array));
        now.insert(name.clone(), array.clone());
        if same || twice {
            let mut only = xt_core::Array::new();
            only.set("same", Value::from(name));
            *value = Value::from(only);
            return;
        }
        // Nothing inside it to look at, and it isn't copied to do so.
        if array.get("parts").is_none() {
            return;
        }
    }
    // Its properties hold whatever a script put there, so not those.
    let inside = Rc::make_mut(array).iter_mut();
    for (_, inner) in inside.filter(|(key, _)| *key != "props") {
        say_changes(inner, before, now);
    }
}

/// BKD-5: the front card's parts are usually the very same as its window's,
/// and a big card's take a while to write and to read: then the view has
/// that window's `ref` as `partsOf` instead, and `js/xt.mjs` puts them back.
fn say_parts_once(view: &mut Value) {
    let Value::Array(view) = view else {
        return;
    };
    let Some(Value::Array(parts)) = view.get("parts") else {
        return;
    };
    let Some(Value::Array(windows)) = view.get("windows") else {
        return;
    };
    let same = windows.iter().find_map(|(_, w)| match w {
        Value::Array(w) => match w.get("parts")? {
            Value::Array(p) if Rc::ptr_eq(p, parts) => w.get("ref").cloned(),
            _ => None,
        },
        _ => None,
    });
    if let Some(window) = same {
        let view = Rc::make_mut(view);
        view.remove("parts");
        view.set("partsOf", window);
    }
}

#[cfg(test)]
mod tests;

/// A paint stroke's points, "x,y x,y ...", in card coordinates (PNT-8).
fn parse_points(text: &str) -> Result<Vec<(f64, f64)>, XtError> {
    text.split_whitespace()
        .map(|point| {
            let (x, y) = point.split_once(',').unwrap_or((point, ""));
            match (x.parse::<f64>(), y.parse::<f64>()) {
                (Ok(x), Ok(y)) => Ok((x, y)),
                _ => Err(XtError::new("A paint stroke's points must be numbers")),
            }
        })
        .collect()
}
