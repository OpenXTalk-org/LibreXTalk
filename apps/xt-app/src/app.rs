//! What the program does for the stack's page (STA-5, STA-6), whatever the
//! toolkit. `web/native.mjs` is the page's half.
//!
//! The page sends JSON, such as `{"key": ..., "id": 3, "op": "read",
//! "path": "/tmp/a.txt"}`, and is answered by running
//! `xtNative.reply(3, {ok: true, value: ...})` in it.
//!
//! **The key:** a browser part can show any web site, and a site shown in
//! one can also post messages to this program. So the program makes up a key
//! each time it starts and writes it into the stack's own page, where a
//! browser part (a sandboxed frame) can't read it. Requests without the key
//! are ignored.

use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use xt_core::Value;
use xt_database::Databases;
use xt_speech::Speech;

use crate::json::{field, js_array, js_string, list};
use crate::toolkit::{
    Alert, Dialog, DialogKind, DragImage, Events, Page, Placed, StackWindow, Toolkit, WindowKind,
    ALERTS, CLIPBOARD, DRAG_IMAGES, MENUS, POPUPS, WINDOWS,
};
use crate::{files, fonts, menu, settings, system};

/// A key nobody can guess. Rust seeds its hash maps from the system's random
/// numbers, so two of those hashers give it without another crate.
pub fn new_key() -> String {
    let part = || {
        std::collections::hash_map::RandomState::new()
            .build_hasher()
            .finish()
    };
    format!("{:016x}{:016x}", part(), part())
}

/// Write the key into the stack's page, before any of its own scripts.
pub fn give_key(page: &str, key: &str, shell: bool) -> String {
    // SBK-7: the bank `play` uses, and which player there is.
    let info = |name: &str| js_string(&xt_midi::host_info(name).unwrap_or_default());
    let music = format!(
        "{{defaultSoundBank:{},midiPlayer:{}}}",
        info("defaultSoundBank"),
        info("midiPlayer")
    );
    // SHL-2: whether shell commands start allowed, for the page to tell
    // its engine; the app still checks every one.
    let script = format!(
        "<head><script>window.xtNativeApp={{key:\"{key}\",menus:\"{MENUS}\",alerts:{ALERTS},windows:{WINDOWS},popups:{POPUPS},clipboard:{CLIPBOARD},dragImages:{DRAG_IMAGES},shell:{shell},folders:{folders},music:{music},environment:{environment}}};</script>",
        folders = files::special_folders(),
        environment = environment(shell)
    );
    page.replacen("<head>", &script, 1)
}

/// ENV-4: `$PATH`, with the folders where Homebrew (Apple Silicon's, then
/// Intel's) and MacPorts put commands. An app opened from the Finder gets
/// only the system's own four, though Terminal has these. They go last, so
/// the system's commands are still found first, and only where they exist.
fn path_with(path: &str, exists: impl Fn(&str) -> bool) -> String {
    let has: Vec<&str> = path.split(':').filter(|p| !p.is_empty()).collect();
    let missing = system::COMMAND_FOLDERS
        .iter()
        .filter(|m| !has.contains(m) && exists(m));
    let mut all: Vec<&str> = has.clone();
    all.extend(missing);
    all.join(":")
}

/// This app's `$PATH`, where it isn't the system's as it is.
fn app_path() -> Option<String> {
    let path = std::env::var("PATH").ok()?;
    cfg!(target_os = "macos").then(|| path_with(&path, |p| std::path::Path::new(p).is_dir()))
}

/// The app's environment variables as a JavaScript object (ENV-1). They can
/// hold passwords and keys, and a stack may come from anywhere, so all of
/// them only where the stack may run shell commands, which can read them
/// anyway; else the few that say where things are and who uses the computer.
fn environment(all: bool) -> String {
    const PLAIN: &[&str] = &[
        "PATH",
        "HOME",
        "USER",
        "LOGNAME",
        "SHELL",
        "LANG",
        "TMPDIR",
        "USERPROFILE",
        "USERNAME",
        "TEMP",
    ];
    let shown = |name: &str| all || PLAIN.iter().any(|p| name.eq_ignore_ascii_case(p));
    let entries: Vec<String> = std::env::vars_os()
        .filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)))
        .filter(|(name, _)| shown(name))
        .map(|(name, value)| match name.as_str() {
            "PATH" => (name, app_path().unwrap_or(value)),
            _ => (name, value),
        })
        .map(|(name, value)| format!("{}:{}", js_string(&name), js_string(&value)))
        .collect();
    // A value can't end the page's script.
    format!("{{{}}}", entries.join(",")).replace('<', "\\u003c")
}

/// The script that gives the page its answer. `Ok` holds JavaScript.
fn reply(id: u64, answer: Result<String, String>) -> String {
    let answer = match answer {
        Ok(value) => format!("{{ok:true,value:{value}}}"),
        Err(e) => format!("{{ok:false,error:{}}}", js_string(&e)),
    };
    format!("window.xtNative?.reply({id},{answer})")
}

/// `fit`, the title, the width, the height, each on its own line.
fn read_fit(body: &str) -> Option<(&str, f64, f64)> {
    let mut lines = body.strip_prefix("fit\n")?.lines();
    let title = lines.next()?;
    let width = lines.next()?.trim().parse().ok()?;
    let height = lines.next()?.trim().parse().ok()?;
    Some((title, width, height))
}

/// `place`, the left, the top, each on its own line (STA-9).
fn read_place(body: &str) -> Option<(f64, f64)> {
    let mut lines = body.strip_prefix("place\n")?.lines();
    let x = lines.next()?.trim().parse().ok()?;
    let y = lines.next()?.trim().parse().ok()?;
    Some((x, y))
}

/// Where the window is, as JavaScript, in whole pixels.
fn js_placed(p: Placed) -> String {
    let rect = |r: [f64; 4]| js_string(&r.map(|n| format!("{n:.0}")).join(","));
    let screens: Vec<String> = p
        .screens
        .iter()
        .map(|s| {
            let working = s.working.map_or("null".to_string(), rect);
            format!(
                "{{rect:{},working:{working},scale:{}}}",
                rect(s.rect),
                s.scale
            )
        })
        .collect();
    format!(
        "{{x:{:.0},y:{:.0},frame:{},paletteFrame:{},screens:[{}]}}",
        p.x,
        p.y,
        rect(p.frame),
        rect(p.palette_frame),
        screens.join(",")
    )
}

/// The alert a request describes (STA-20): `answer` with its buttons, or
/// `ask` with the text its field starts with.
fn read_alert(request: &Value) -> Option<Alert> {
    let array = request.as_array()?;
    let buttons: Vec<String> = list(array.get("buttons"))
        .iter()
        .map(|b| b.text().to_string())
        .collect();
    let text = array.get("field").map(|f| f.text().to_string());
    // `ask` has OK, the default, and Cancel; `answer` always a button.
    let buttons = match (&text, buttons.is_empty()) {
        (Some(_), _) => vec!["OK".to_string(), "Cancel".to_string()],
        (None, true) => vec!["OK".to_string()],
        (None, false) => buttons,
    };
    Some(Alert {
        prompt: field(request, "prompt").to_string(),
        buttons,
        field: text,
        kind: field(request, "kind").to_string(),
    })
}

/// Four numbers from "a,b,c,d".
fn read_rect(text: &str) -> Option<[f64; 4]> {
    let numbers: Vec<f64> = text
        .split(',')
        .map(|n| n.trim().parse().ok())
        .collect::<Option<_>>()?;
    numbers.try_into().ok()
}

/// One of the stacks' system windows, as the page describes it (STA-17).
fn read_stack_window(request: &Value) -> Option<StackWindow> {
    // "minWidth,minHeight,maxWidth,maxHeight", 0 where there is none.
    let limits = read_rect(field(request, "limits"));
    let kind = match field(request, "kind") {
        "palette" => WindowKind::Palette,
        "modal" => WindowKind::Modal,
        "backdrop" => WindowKind::Backdrop,
        "menu" => WindowKind::Menu,
        "fullscreen" => WindowKind::Fullscreen,
        _ => WindowKind::Normal,
    };
    Some(StackWindow {
        seq: field(request, "seq").parse().ok()?,
        asked: read_rect(field(request, "asked"))?,
        kind,
        hides: field(request, "hides") == "true",
        floats: field(request, "floats") == "true",
        title: field(request, "title").to_string(),
        content: read_rect(field(request, "content"))?,
        // Resizable unless the page says not; no limits unless it gives them.
        resizable: field(request, "resizable") != "false",
        min: limits.map_or([0.0; 2], |l| [l[0], l[1]]),
        max: limits.map_or([0.0; 2], |l| [l[2], l[3]]),
    })
}

/// What the page says about what is dragged (DRG-10).
fn read_drag_image(request: &Value) -> Option<DragImage> {
    match field(request, "phase") {
        "show" => {
            let png = xt_core::base64::decode(field(request, "png")).ok()?;
            let size = ["width", "height"].map(|n| field(request, n).parse().unwrap_or(0.0));
            // A page's part is never so large; a window must be some size.
            let fits = |n: f64| (1.0..=2000.0).contains(&n);
            size.into_iter()
                .all(fits)
                .then_some(DragImage::Show { png, size })
        }
        "follow" => Some(DragImage::Follow {
            cursor: field(request, "cursor").to_string(),
        }),
        "end" => Some(DragImage::End),
        _ => None,
    }
}

/// The page's value for an answered alert: the button's number for
/// `answer`, the text for `ask`, or null when it was cancelled.
fn js_answered(alert_had_field: bool, answered: crate::toolkit::Answered) -> String {
    match answered.text {
        Some(text) if alert_had_field && answered.button == 0 => js_string(&text),
        _ if alert_had_field => "null".to_string(),
        _ => answered.button.to_string(),
    }
}

/// The dialog a request describes: `answer file` and its relatives (DLG-1).
fn read_dialog(request: &Value, is_folder: impl Fn(&Path) -> bool) -> Option<Dialog> {
    let kind = match field(request, "form") {
        "answer file" => DialogKind::File,
        "answer files" => DialogKind::Files,
        "answer folder" => DialogKind::Folder,
        "answer program" => DialogKind::Program,
        "ask file" => DialogKind::Save,
        _ => return None,
    };
    // The suggestion is a folder to start in, a file there, or just a name.
    let default = files::local_path(field(request, "default"));
    let (folder, name) = if is_folder(&default) {
        (Some(default), None)
    } else {
        let name = default.file_name().map(|n| n.to_string_lossy().into());
        let folder = default.parent().filter(|p| is_folder(p));
        (folder.map(PathBuf::from), name)
    };
    let types = list(request.as_array().and_then(|a| a.get("types")));
    Some(Dialog {
        kind,
        prompt: field(request, "prompt").to_string(),
        folder,
        name: name.filter(|_| kind == DialogKind::Save),
        types: types.iter().map(|t| t.text().to_string()).collect(),
    })
}

pub struct App {
    pub key: String,
    /// SHL-2: whether this app runs shell commands for its scripts. Only
    /// the person turns it on, in the system's own dialog; or the stack's
    /// author, by building it with `--allow-shell`.
    /// Shared with the dialog's thread, which sets it: an `Arc` (a value
    /// several threads own together) holding an `AtomicBool` (a bool they
    /// can all read and set safely).
    pub shell: Arc<AtomicBool>,
    /// DB-1: the databases scripts have open. A `Mutex` lets one thread at a
    /// time use them.
    pub databases: Arc<Mutex<Databases>>,
    /// TTS-1: what is being spoken, and how.
    pub speech: Arc<Mutex<Speech>>,
    /// Recording sound (REC-6).
    pub recorder: Arc<Mutex<xt_record::Recorder>>,
    /// The MIDI ports open (MID-3).
    pub midi: Arc<Mutex<xt_midi_ports::Ports>>,
    pub music: Arc<Mutex<xt_midi::Music>>,
    /// URL-17: what is loading in the background, by its request's id.
    pub loads: Arc<Mutex<HashMap<String, xt_web::Running>>>,
    /// SCK-8: the sockets, from the first command on.
    pub sockets: Option<xt_sockets::Background>,
}

/// SHL-2: a standalone built with `--allow-shell` starts with this. Only at
/// the very start: a stack's own text, further in, can't turn it on.
const ALLOW_SHELL_MARK: &str = "<!-- xt-allow-shell -->";

/// Was this page built with `--allow-shell` (SHL-2)?
pub fn page_allows_shell(page: &str) -> bool {
    page.starts_with(ALLOW_SHELL_MARK)
}

impl App {
    fn request(&mut self, body: &str, request: Value, toolkit: &mut dyn Toolkit, page: &Page) {
        let id = field(&request, "id").parse().unwrap_or(0);
        let page = page.clone();
        match field(&request, "op") {
            "menubar" => {
                let menus = list(request.as_array().and_then(|a| a.get("menus")));
                toolkit.show_menus(&menu::read(&menus));
            }
            "readClipboard" => {
                let kinds = toolkit.read_clipboard();
                let lines = kinds.iter().map(|(name, data)| {
                    let coded = xt_core::base64::encode(data).replace(['\n', '\r'], "");
                    format!("{name}\t{coded}")
                });
                let text = lines.collect::<Vec<_>>().join("\n");
                page(reply(id, Ok(js_string(&text))));
            }
            "writeClipboard" => {
                let kinds = list(request.as_array().and_then(|a| a.get("kinds")));
                let kinds: Result<Vec<_>, _> = kinds
                    .iter()
                    .map(|k| {
                        let data = xt_core::base64::decode(field(k, "data"))?;
                        Ok((field(k, "name").to_string(), data))
                    })
                    .collect();
                let done = kinds.map(|kinds| toolkit.write_clipboard(kinds));
                let done = done.map(|()| "null".to_string());
                page(reply(id, done.map_err(|e: xt_core::XtError| e.message)));
            }
            "popupMenu" => {
                let menus = list(request.as_array().and_then(|a| a.get("menus")));
                let at = ["x", "y"].map(|n| field(&request, n).parse().unwrap_or(0.0));
                if let Some(menu) = menu::read(&menus).first() {
                    toolkit.popup_menu(menu, field(&request, "seq").parse().ok(), at);
                }
            }
            "stackWindow" => {
                if let Some(window) = read_stack_window(&request) {
                    toolkit.stack_window(window);
                }
            }
            "dragImage" => {
                if let Some(what) = read_drag_image(&request) {
                    toolkit.drag_image(what);
                }
            }
            "closeStackWindow" => {
                if let Ok(seq) = field(&request, "seq").parse() {
                    toolkit.close_stack_window(seq);
                }
            }
            "engineWindow" => toolkit.show_engine_window(
                field(&request, "visible") == "true",
                field(&request, "closeHides") == "true",
            ),
            "engineFullscreen" => toolkit.engine_fullscreen(field(&request, "on") == "true"),
            "print" => {
                let done = toolkit.print(field(&request, "seq").parse().ok());
                page(reply(id, done.map(|()| "true".into())));
            }
            "quit" => toolkit.quit(),
            "quitHeld" => toolkit.quit_held(),
            "window" => {
                let placed = toolkit.placed().map(js_placed);
                page(reply(id, placed.ok_or("The system doesn't say".into())));
            }
            "dialog" => match read_dialog(&request, Path::is_dir) {
                Some(dialog) => toolkit.show_dialog(
                    dialog,
                    Box::new(move |paths| {
                        // The paths, one a line; null when cancelled.
                        let value = match paths {
                            Some(all) => {
                                let all: Vec<String> =
                                    all.iter().map(|p| files::script_path(p)).collect();
                                js_string(&all.join("\n"))
                            }
                            None => "null".to_string(),
                        };
                        page(reply(id, Ok(value)));
                    }),
                ),
                None => page(reply(id, Err("This app can't show that dialog".into()))),
            },
            "alert" => match read_alert(&request) {
                Some(alert) => {
                    let asking = alert.field.is_some();
                    let answer = toolkit.show_alert(alert).map(|a| js_answered(asking, a));
                    page(reply(id, answer.ok_or("This app has no alerts".into())));
                }
                None => page(reply(id, Err("This app can't show that alert".into()))),
            },
            // SHL-2: on asks in the system's dialog, which no script can
            // answer; off needs no asking. The answer is whether it is on.
            "allowShell" => {
                let on = field(&request, "on") == "true";
                let shell = self.shell.clone();
                let done = move |on: bool| {
                    shell.store(on, Ordering::SeqCst);
                    settings::set_shell_allowed(on);
                    page(reply(id, Ok(on.to_string())));
                };
                if !on || self.shell.load(Ordering::SeqCst) {
                    done(on);
                } else {
                    toolkit.confirm(
                        "Allow shell commands?",
                        "Scripts in the stacks you open will be able to run any command on this computer, with your permissions. Allow this only if you trust them.",
                        Box::new(done),
                    );
                }
            }
            // SHL-1: a command for `shell()`, on another thread: the status,
            // a line break, and what it wrote.
            "shell" => {
                if !self.shell.load(Ordering::SeqCst) {
                    page(reply(id, Err("Shell commands aren't allowed: turn them on with File > Allow Shell Commands".into())));
                } else {
                    let command = field(&request, "command").to_string();
                    let mut environment =
                        xt_core::environment_from_wire(field(&request, "environment"));
                    // What the script sees as `$PATH`, unless it changed it.
                    if let Some(path) = app_path() {
                        environment.entry("PATH".into()).or_insert(Some(path));
                    }
                    // SHL-3: `do ... as bash` names its shell; `shell()` doesn't.
                    let shell = match field(&request, "shell") {
                        "" => "shell".to_string(),
                        name => name.to_string(),
                    };
                    thread::spawn(move || {
                        let answer = xt_core::run_shell_command(&shell, &command, &environment)
                            .map(|out| js_string(&format!("{}\n{}", out.status, out.stdout)))
                            .map_err(|e| e.message);
                        page(reply(id, answer));
                    });
                }
            }
            // URL-17: a web address in the background. How much has come is
            // told as it comes; the reply is the answer.
            "webLoad" => {
                let request = xt_core::foreign::from_wire(field(&request, "args"))
                    .and_then(|args| xt_core::web::WebRequest::from_args(&args));
                let mut request = match request {
                    Ok(request) => request,
                    Err(e) => return page(reply(id, Err(e.message))),
                };
                if !request.file.is_empty() {
                    request.file = files::local_path(&request.file)
                        .to_string_lossy()
                        .into_owned();
                }
                let (loads, key) = (self.loads.clone(), id.to_string());
                let running = xt_web::Running::default();
                loads
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .insert(key.clone(), running.clone());
                thread::spawn(move || {
                    let done =
                        xt_web::Web::default().follow(&request, &running, &mut |got, total| {
                            let total = total.map_or("null".to_string(), |n| n.to_string());
                            page(format!("window.xtNative?.webProgress({id},{got},{total})"));
                        });
                    loads
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .remove(&key);
                    let answer = xt_core::foreign::answer_to_wire(&Ok(done.to_value()));
                    page(reply(id, Ok(js_string(&answer))));
                });
            }
            "webStop" => {
                let loads = self.loads.lock().unwrap_or_else(PoisonError::into_inner);
                if let Some(running) = loads.get(field(&request, "load")) {
                    running.stop();
                }
            }
            // SCK-8: a socket command, done on the sockets' own thread; the
            // answer is its bytes. What happens later is told to the page.
            "socket" => match xt_core::SocketCall::from_wire(field(&request, "call")) {
                Ok(call) => {
                    let tell = page.clone();
                    let sockets = self.sockets.get_or_insert_with(|| {
                        xt_sockets::Background::start(move |event| tell(socket_news(&event)))
                    });
                    let answer = move |done: Result<Vec<u8>, xt_core::XtError>| {
                        let coded = done.map(|b| js_string(&xt_core::base64::encode(&b)));
                        page(reply(id, coded.map_err(|e| e.message)));
                    };
                    sockets.call(call, Box::new(answer));
                }
                Err(e) => page(reply(id, Err(e.message))),
            },
            "closeSockets" => self.sockets = None,
            // FGN-1: a call to a library outside the engine, on another
            // thread, since a query can take a while.
            "foreign" => {
                let [library, name, args] =
                    ["library", "name", "args"].map(|f| field(&request, f).to_string());
                let databases = self.databases.clone();
                let (speech, music) = (self.speech.clone(), self.music.clone());
                let recorder = self.recorder.clone();
                let midi = self.midi.clone();
                thread::spawn(move || {
                    // A lock is "poisoned" when a thread failed while it had
                    // it; what it guards is still good to use.
                    let answer = match library.as_str() {
                        xt_database::LIBRARY => databases
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .call_by_wire(&name, &args),
                        xt_midi::LIBRARY => music
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .call_by_wire(&name, &args),
                        // Each request is a curl of its own, so they need
                        // not wait for one another.
                        xt_web::LIBRARY => xt_web::Web::default().call_by_wire(&name, &args),
                        xt_record::LIBRARY => recorder
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .call_by_wire(&name, &args),
                        xt_midi_ports::LIBRARY => {
                            let mut midi = midi.lock().unwrap_or_else(PoisonError::into_inner);
                            let tell = page.clone();
                            midi.listen(move |arrival| tell(midi_news(&arrival)));
                            midi.call_by_wire(&name, &args)
                        }
                        xt_speech::LIBRARY => speech
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .call_by_wire(&name, &args),
                        _ => Err(xt_core::XtError::new(format!(
                            "{name}: this app has no {library} library"
                        ))),
                    };
                    page(reply(
                        id,
                        answer.map(|a| js_string(&a)).map_err(|e| e.message),
                    ));
                });
            }
            // On another thread, so a slow disk doesn't hold up the window.
            // The engine's values can't move between threads, so that thread
            // gets the text and reads it again.
            op if files::handles(op) => {
                let shell = self.shell.load(Ordering::SeqCst);
                let body = body.to_string();
                thread::spawn(move || {
                    let answer = xt_core::json::from_json(&body)
                        .map_err(|e| e.to_string())
                        .and_then(|request| files::answer(&request, shell));
                    page(reply(id, answer));
                });
            }
            op => page(reply(id, Err(format!("This app can't do \"{op}\"")))),
        }
    }
}

/// SCK-8: what happened on a socket, for the page to hand the engine.
fn socket_news(event: &xt_core::HostEvent) -> String {
    format!(
        "window.xtNative?.socket({},{},{})",
        js_string(&event.target),
        js_string(&event.message),
        js_string(&xt_core::foreign::to_wire(&event.args)),
    )
}

/// MID-6: a MIDI message that came in, for the page to hand the engine.
fn midi_news(arrival: &xt_midi_ports::Arrival) -> String {
    format!(
        "window.xtNative?.midi({},{},{},{},{})",
        js_string(&arrival.target),
        js_string(&arrival.callback),
        arrival.port,
        arrival.delta,
        js_string(&xt_core::base64::encode(&arrival.bytes)),
    )
}

impl Events for App {
    fn message(&mut self, body: &str, toolkit: &mut dyn Toolkit, page: &Page) {
        if let Some((title, width, height)) = read_fit(body) {
            toolkit.fit(title, width, height);
        } else if let Some((x, y)) = read_place(body) {
            toolkit.place(x, y);
        } else if body == "fonts" {
            // The page wants the installed fonts (FNT-1).
            let page = page.clone();
            thread::spawn(move || {
                page(format!("window.xtSetFonts?.({})", js_array(&fonts::load())));
            });
        } else if let Ok(request) = xt_core::json::from_json(body) {
            if field(&request, "key") == self.key {
                self.request(body, request, toolkit, page);
            }
        }
    }

    fn moved(&mut self, placed: Placed, page: &Page) {
        page(format!("window.xtNative?.placed({})", js_placed(placed)));
    }

    #[cfg(target_os = "macos")]
    fn stack_window_moved(&mut self, seq: u64, content: &str, page: &Page) {
        page(format!(
            "window.xtNative?.windowMoved({seq},{})",
            js_string(content)
        ));
    }

    #[cfg(target_os = "macos")]
    fn stack_window_focused(&mut self, seq: u64, page: &Page) {
        page(format!("window.xtNative?.windowFocused({seq})"));
    }

    #[cfg(target_os = "macos")]
    fn stack_window_close_asked(&mut self, seq: u64, page: &Page) {
        page(format!("window.xtNative?.windowCloseAsked({seq})"));
    }

    fn quit_asked(&mut self, page: &Page) {
        page("window.xtNative?.quitAsked()".into());
    }

    #[cfg(not(target_os = "windows"))]
    fn menu_chosen(&mut self, id: &str, page: &Page) {
        if let Some((menu, line)) = menu::chosen(id) {
            let (menu, line) = (js_string(menu), js_string(line));
            page(format!("window.xtNative?.menu({menu},{line})"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolkit::{Chosen, Screen};
    use std::sync::{Arc, Mutex};

    /// A toolkit that only writes down what it was asked (TLK-1).
    #[derive(Default)]
    struct Fake(Vec<String>);

    impl Toolkit for Fake {
        fn fit(&mut self, title: &str, width: f64, height: f64) {
            self.0.push(format!("fit {title} {width} {height}"));
        }
        fn place(&mut self, x: f64, y: f64) {
            self.0.push(format!("place {x} {y}"));
        }
        fn placed(&self) -> Option<Placed> {
            Some(Placed {
                x: 10.0,
                y: 60.4,
                frame: [0.0, 28.0, 0.0, 0.0],
                palette_frame: [0.0, 19.0, 0.0, 0.0],
                screens: vec![Screen {
                    rect: [0.0, 0.0, 1440.0, 900.0],
                    working: Some([0.0, 25.0, 1440.0, 830.0]),
                    scale: 2.0,
                }],
            })
        }
        fn show_menus(&mut self, menus: &[menu::Menu]) {
            self.0.push(format!("menus {}", menus.len()));
        }
        fn read_clipboard(&self) -> crate::toolkit::Kinds {
            vec![("public.html".into(), b"<b>".to_vec())]
        }
        fn write_clipboard(&mut self, kinds: crate::toolkit::Kinds) {
            self.0.push(format!("clipboard {kinds:?}"));
        }
        fn popup_menu(&mut self, menu: &menu::Menu, window: Option<u64>, at: [f64; 2]) {
            let n = menu.items.len();
            self.0.push(format!("popup {n} in {window:?} at {at:?}"));
        }
        fn show_dialog(&mut self, dialog: Dialog, chosen: Chosen) {
            self.0.push(format!("dialog {:?}", dialog.kind));
            chosen(Some(vec!["/a".into(), "/b".into()]));
        }
        fn stack_window(&mut self, w: StackWindow) {
            self.0.push(format!(
                "window {} {:?} {} {:?} resizable {} {:?} {:?}",
                w.seq, w.kind, w.title, w.content, w.resizable, w.min, w.max
            ));
        }
        fn drag_image(&mut self, what: DragImage) {
            self.0.push(format!("drag {what:?}"));
        }
        fn close_stack_window(&mut self, seq: u64) {
            self.0.push(format!("close {seq}"));
        }
        fn show_engine_window(&mut self, visible: bool, close_hides: bool) {
            self.0
                .push(format!("engine window {visible} close hides {close_hides}"));
        }
        fn engine_fullscreen(&mut self, on: bool) {
            self.0.push(format!("engine fullscreen {on}"));
        }
        fn print(&mut self, window: Option<u64>) -> Result<(), String> {
            self.0.push(format!("print {window:?}"));
            Ok(())
        }
        fn quit_held(&mut self) {
            self.0.push("quit held".into());
        }
        fn quit(&mut self) {
            self.0.push("quit".into());
        }
        fn confirm(&mut self, title: &str, _: &str, done: Box<dyn FnOnce(bool) + Send>) {
            self.0.push(format!("confirm {title}"));
            done(true);
        }
        fn show_alert(&mut self, alert: Alert) -> Option<crate::toolkit::Answered> {
            self.0.push(format!(
                "alert {} {:?} {:?}",
                alert.prompt, alert.buttons, alert.field
            ));
            // The second button, with the field's text changed.
            Some(crate::toolkit::Answered {
                button: if alert.field.is_some() { 0 } else { 1 },
                text: alert.field.map(|t| format!("{t}!")),
            })
        }
    }

    /// What the toolkit was asked, and the scripts run in the page.
    fn send(body: &str) -> (Vec<String>, Vec<String>) {
        let scripts = Arc::new(Mutex::new(Vec::new()));
        let seen = scripts.clone();
        let page: Page = Arc::new(move |s| seen.lock().unwrap().push(s));
        let mut fake = Fake::default();
        App {
            key: "k".into(),
            shell: Arc::new(AtomicBool::new(false)),
            databases: Default::default(),
            speech: Default::default(),
            recorder: Default::default(),
            midi: Default::default(),
            music: Default::default(),
            loads: Default::default(),
            sockets: None,
        }
        .message(body, &mut fake, &page);
        let scripts = scripts.lock().unwrap().clone();
        (fake.0, scripts)
    }

    #[test]
    fn the_page_fit_message() {
        assert_eq!(send("fit\nGame\n320\n240").0, ["fit Game 320 240"]);
        assert!(send("fit\nGame\nwide\n240").0.is_empty());
        assert!(send("other").0.is_empty());
    }

    #[test]
    fn the_page_moves_the_window_and_asks_where_it_is() {
        assert_eq!(send("place\n100\n-20").0, ["place 100 -20"]);
        assert!(send("place\n100").0.is_empty());
        let (_, scripts) = send(r#"{"key":"k","id":5,"op":"window"}"#);
        assert_eq!(
            scripts,
            [concat!(
                r#"window.xtNative?.reply(5,{ok:true,value:{x:10,y:60,frame:"0,28,0,0",paletteFrame:"0,19,0,0","#,
                r#"screens:[{rect:"0,0,1440,900",working:"0,25,1440,830",scale:2}]}})"#
            )]
        );
    }

    #[test]
    fn only_requests_with_the_key_are_answered() {
        let dialog = r#"{"key":"k","id":3,"op":"dialog","form":"answer files"}"#;
        let (asked, scripts) = send(dialog);
        assert_eq!(asked, ["dialog Files"]);
        assert_eq!(
            scripts,
            [r#"window.xtNative?.reply(3,{ok:true,value:"/a\u000a/b"})"#]
        );
        let (asked, scripts) = send(&dialog.replace("\"k\"", "\"guess\""));
        assert!(asked.is_empty() && scripts.is_empty());
        let (asked, scripts) = send(&dialog.replace("\"key\":\"k\",", ""));
        assert!(asked.is_empty() && scripts.is_empty());
        assert_ne!(new_key(), new_key());
    }

    #[test]
    fn menus_and_unknown_requests() {
        let menus = r#"{"key":"k","op":"menubar","menus":[{"title":"File","items":[]}]}"#;
        assert_eq!(send(menus).0, ["menus 1"]);
        // MNU-32: a menu opened in a stack's window, or the engine's own.
        let popup = r#"{"key":"k","op":"popupMenu","seq":2,"x":10.5,"y":20,"menus":[{"ref":"b","title":"","items":[{"label":"One","line":1}]}]}"#;
        assert_eq!(send(popup).0, ["popup 1 in Some(2) at [10.5, 20.0]"]);
        let own = popup.replace("\"seq\":2,", "");
        assert_eq!(send(&own).0, ["popup 1 in None at [10.5, 20.0]"]);
        let (_, scripts) = send(r#"{"key":"k","id":4,"op":"explode"}"#);
        assert!(scripts[0].contains("reply(4,{ok:false"));
    }

    #[test]
    fn the_clipboard_goes_both_ways() {
        // CPY-5
        let (_, scripts) = send(r#"{"key":"k","id":3,"op":"readClipboard"}"#);
        assert!(
            scripts[0].contains(r#"public.html\u0009PGI+"#),
            "{}",
            scripts[0]
        );
        let write =
            r#"{"key":"k","id":4,"op":"writeClipboard","kinds":[{"name":"text","data":"aGk="}]}"#;
        let (asked, scripts) = send(write);
        assert_eq!(asked, [r#"clipboard [("text", [104, 105])]"#]);
        assert!(scripts[0].contains("ok:true"));
    }

    #[test]
    fn answer_and_ask_as_the_systems_alerts() {
        // STA-20: `answer` gives the button's number, `ask` the text.
        let (asked, scripts) =
            send(r#"{"key":"k","id":6,"op":"alert","prompt":"Sure?","buttons":["No","Yes"]}"#);
        assert_eq!(asked, [r#"alert Sure? ["No", "Yes"] None"#]);
        assert_eq!(scripts, ["window.xtNative?.reply(6,{ok:true,value:1})"]);
        let (asked, scripts) =
            send(r#"{"key":"k","id":7,"op":"alert","prompt":"Name?","field":"Ann"}"#);
        assert_eq!(asked, [r#"alert Name? ["OK", "Cancel"] Some("Ann")"#]);
        assert_eq!(
            scripts,
            [r#"window.xtNative?.reply(7,{ok:true,value:"Ann!"})"#]
        );
        // DLG-5: the kind, for the system's picture.
        let request = r#"{"prompt":"No","kind":"error"}"#;
        let request = xt_core::json::from_json(request).unwrap();
        assert_eq!(read_alert(&request).unwrap().kind, "error");
        // No buttons: OK.
        let (asked, _) = send(r#"{"key":"k","id":8,"op":"alert","prompt":"Hi"}"#);
        assert_eq!(asked, [r#"alert Hi ["OK"] None"#]);
    }

    #[test]
    fn the_page_sets_the_stacks_windows() {
        // STA-17, BDR-1.
        let (asked, _) = send(concat!(
            r#"{"key":"k","op":"stackWindow","seq":2,"asked":"10,20,300,200","#,
            r#""kind":"palette","title":"Tools","content":"10,48,300,200"}"#
        ));
        assert_eq!(
            asked,
            ["window 2 Palette Tools [10.0, 48.0, 300.0, 200.0] resizable true [0.0, 0.0] [0.0, 0.0]"]
        );
        // WIN-20: a stack that isn't resizable, or only within limits.
        let (asked, _) = send(concat!(
            r#"{"key":"k","op":"stackWindow","seq":3,"asked":"0,0,100,100","#,
            r#""title":"Fixed","content":"0,0,100,100","resizable":false,"limits":"80,60,0,400"}"#
        ));
        assert_eq!(
            asked,
            ["window 3 Normal Fixed [0.0, 0.0, 100.0, 100.0] resizable false [80.0, 60.0] [0.0, 400.0]"]
        );
        let (asked, _) =
            send(r#"{"key":"k","op":"stackWindow","seq":2,"asked":"x","content":"1,2,3,4"}"#);
        assert!(asked.is_empty(), "a window without its place is left alone");
        assert_eq!(
            send(r#"{"key":"k","op":"closeStackWindow","seq":2}"#).0,
            ["close 2"]
        );
        assert_eq!(
            send(r#"{"key":"k","op":"engineWindow","visible":false}"#).0,
            ["engine window false close hides false"]
        );
        // IDE-3: the IDE's Console hides when closed, and comes back.
        assert_eq!(
            send(r#"{"key":"k","op":"engineWindow","visible":true,"closeHides":true}"#).0,
            ["engine window true close hides true"]
        );
        // WIN-53: a stack over the whole screen, in its own window or the
        // app's.
        let (asked, _) = send(concat!(
            r#"{"key":"k","op":"stackWindow","seq":4,"asked":"0,0,100,100","#,
            r#""kind":"fullscreen","title":"Show","content":"0,0,1400,900","resizable":false}"#
        ));
        assert_eq!(
            asked,
            ["window 4 Fullscreen Show [0.0, 0.0, 1400.0, 900.0] resizable false [0.0, 0.0] [0.0, 0.0]"]
        );
        assert_eq!(
            send(r#"{"key":"k","op":"engineFullscreen","on":true}"#).0,
            ["engine fullscreen true"]
        );
        // PRN-7: a stack's window by its number, or the engine's own.
        assert_eq!(
            send(r#"{"key":"k","id":9,"op":"print","seq":4}"#).0,
            ["print Some(4)"]
        );
        assert_eq!(send(r#"{"key":"k","id":9,"op":"print"}"#).0, ["print None"]);
        assert_eq!(send(r#"{"key":"k","op":"quit"}"#).0, ["quit"]);
        // IDE-4: the page holds the person's Quit while it asks them.
        assert_eq!(send(r#"{"key":"k","op":"quitHeld"}"#).0, ["quit held"]);
    }

    #[test]
    fn cancelling_ask_gives_null() {
        let answered = crate::toolkit::Answered {
            button: 1,
            text: Some("x".into()),
        };
        assert_eq!(js_answered(true, answered), "null");
    }

    #[test]
    fn the_page_gets_the_key_before_its_scripts() {
        let page = give_key("<html><head><script>x</script></head></html>", "abc", false);
        assert!(page.starts_with("<html><head><script>window.xtNativeApp={key:\"abc\""));
        assert!(page.contains("shell:false,folders:{"));
        // ENV-1: a stack that may not run shell commands doesn't get what
        // could be a secret; the plain ones it does.
        assert!(environment(false).to_uppercase().contains("\"PATH\":"));
        assert!(!environment(false).contains("CARGO"));
        assert!(environment(true).contains("CARGO"));
        assert!(!environment(true).contains('<'));
    }

    #[test]
    fn the_path_has_homebrews_folders_last() {
        // ENV-4: only those that exist, and none twice.
        let all = |_: &str| true;
        assert_eq!(
            path_with("/usr/bin:/bin", |p| p.starts_with("/usr/local")),
            "/usr/bin:/bin:/usr/local/bin:/usr/local/sbin"
        );
        let whole = path_with("/usr/local/bin:/usr/bin", all);
        assert!(whole.starts_with("/usr/local/bin:/usr/bin:/opt/homebrew/bin:"));
        assert_eq!(whole.matches("/usr/local/bin").count(), 1);
        assert_eq!(path_with("/usr/bin", |_| false), "/usr/bin");
    }

    #[test]
    fn shell_commands_wait_for_the_person_to_allow_them() {
        // SHL-1: off, a command is refused and nothing runs.
        let (_, scripts) = send(r#"{"key":"k","id":4,"op":"shell","command":"ls"}"#);
        assert_eq!(scripts.len(), 1);
        assert!(
            scripts[0].starts_with("window.xtNative?.reply(4,{ok:false"),
            "{}",
            scripts[0]
        );
        // SHL-2: turning it on asks in the system's dialog; off doesn't ask.
        let (asked, scripts) = send(r#"{"key":"k","id":5,"op":"allowShell","on":"true"}"#);
        assert_eq!(asked, ["confirm Allow shell commands?"]);
        assert_eq!(scripts, ["window.xtNative?.reply(5,{ok:true,value:true})"]);
        let (asked, scripts) = send(r#"{"key":"k","id":6,"op":"allowShell","on":"false"}"#);
        assert!(asked.is_empty());
        assert_eq!(scripts, ["window.xtNative?.reply(6,{ok:true,value:false})"]);
    }

    /// MID-6: between two ports of our own, so nothing plugged in is heard.
    #[test]
    #[cfg(all(target_os = "macos", feature = "midi"))]
    fn a_midi_message_reaches_the_page() {
        use xt_core::foreign::to_wire;
        let page_got = Arc::new(Mutex::new(Vec::new()));
        let seen = page_got.clone();
        let page: Page = Arc::new(move |s| seen.lock().unwrap().push(s));
        let mut app = App {
            key: "k".into(),
            shell: Arc::new(AtomicBool::new(false)),
            databases: Default::default(),
            speech: Default::default(),
            recorder: Default::default(),
            midi: Default::default(),
            music: Default::default(),
            loads: Default::default(),
            sockets: None,
        };
        let mut ask = |id: u32, name: &str, args: &[xt_core::Value], want: &str| {
            let args = to_wire(args);
            let body = format!(
                r#"{{"key":"k","id":{id},"op":"foreign","library":"midiPorts","name":"{name}","args":"{args}"}}"#
            );
            app.message(&body, &mut Fake::default(), &page);
            for _ in 0..500 {
                if page_got.lock().unwrap().iter().any(|s| s.contains(want)) {
                    return;
                }
                thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("no {want} in {:?}", page_got.lock().unwrap());
        };
        let name = format!("xt app test {}", std::process::id());
        let open = |kind: &str| [kind, &name, "card id 1", "got"].map(xt_core::Value::from);
        ask(
            1,
            "xtMidiOpen",
            &open("virtualIn"),
            r#"reply(1,{ok:true,value:"tMQ=="})"#,
        );
        ask(
            2,
            "xtMidiOpen",
            &open("out"),
            r#"reply(2,{ok:true,value:"tMg=="})"#,
        );
        let note = [xt_core::Value::from("2"), vec![0x90, 60, 64].into()];
        ask(
            3,
            "xtMidiSend",
            &note,
            r#"midi("card id 1","got",1,0,"kDxA")"#,
        );
    }

    /// SCK-8: an address that can't be read, so nothing touches the network.
    #[test]
    fn a_socket_that_cannot_open_tells_the_page() {
        let page_got = Arc::new(Mutex::new(Vec::new()));
        let seen = page_got.clone();
        let page: Page = Arc::new(move |s| seen.lock().unwrap().push(s));
        let mut app = App {
            key: "k".into(),
            shell: Arc::new(AtomicBool::new(false)),
            databases: Default::default(),
            speech: Default::default(),
            recorder: Default::default(),
            midi: Default::default(),
            music: Default::default(),
            loads: Default::default(),
            sockets: None,
        };
        let call = xt_core::SocketCall {
            request: xt_core::SocketRequest::Open {
                to: "no port".into(),
                from: String::new(),
                kind: xt_core::SocketKind::Stream,
            },
            owner: "card id 1".into(),
            callback: None,
        };
        let body = format!(
            r#"{{"key":"k","id":1,"op":"socket","call":"{}"}}"#,
            call.to_wire()
        );
        app.message(&body, &mut Fake::default(), &page);
        for _ in 0..500 {
            if page_got.lock().unwrap().len() == 2 {
                break;
            }
            thread::sleep(std::time::Duration::from_millis(10));
        }
        let got = page_got.lock().unwrap().clone();
        assert!(got[0].contains("reply(1,{ok:true,value:"), "{got:?}");
        assert!(
            got[1].contains(r#"socket("card id 1","socketError","#),
            "{got:?}"
        );
        app.message(
            r#"{"key":"k","id":2,"op":"closeSockets"}"#,
            &mut Fake::default(),
            &page,
        );
        assert!(app.sockets.is_none());
    }

    #[test]
    fn databases_answer_the_page() {
        // FGN-1: the answer comes from another thread. The arguments are
        // `sqlite` and `:memory:`, as the engine writes them.
        let page_got = Arc::new(Mutex::new(Vec::new()));
        let seen = page_got.clone();
        let page: Page = Arc::new(move |s| seen.lock().unwrap().push(s));
        let mut app = App {
            key: "k".into(),
            shell: Arc::new(AtomicBool::new(false)),
            databases: Default::default(),
            speech: Default::default(),
            recorder: Default::default(),
            midi: Default::default(),
            music: Default::default(),
            loads: Default::default(),
            sockets: None,
        };
        let mut ask = |body: &str| {
            app.message(body, &mut Fake::default(), &page);
            for _ in 0..500 {
                if let Some(got) = page_got.lock().unwrap().pop() {
                    return got;
                }
                thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("no answer to {body}");
        };
        let got = ask(
            r#"{"key":"k","id":1,"op":"foreign","library":"database","name":"openDatabase","args":"tc3FsaXRl,tOm1lbW9yeTo="}"#,
        );
        assert_eq!(got, "window.xtNative?.reply(1,{ok:true,value:\"tMQ==\"})");
        // The same databases the next time; a wrong number is an error the
        // engine reads, not a failure of the call.
        let got = ask(
            r#"{"key":"k","id":2,"op":"foreign","library":"database","name":"databaseType","args":"tMQ=="}"#,
        );
        assert!(got.contains("value:\"tU1FMSVRF\""), "{got}");
        let got = ask(
            r#"{"key":"k","id":3,"op":"foreign","library":"database","name":"databaseType","args":"tOQ=="}"#,
        );
        assert!(got.contains("{ok:true,value:\"e"), "{got}");
        let got = ask(r#"{"key":"k","id":4,"op":"foreign","library":"nope","name":"x","args":""}"#);
        assert!(got.contains("{ok:false"), "{got}");
    }

    #[test]
    fn what_is_dragged_is_shown_followed_and_hidden() {
        // DRG-10; a size no window can have shows nothing.
        let read = |json: &str| read_drag_image(&xt_core::json::from_json(json).unwrap());
        assert_eq!(
            read(r#"{"phase":"show","png":"aGk=","width":40,"height":20.5}"#),
            Some(DragImage::Show {
                png: b"hi".to_vec(),
                size: [40.0, 20.5]
            })
        );
        assert_eq!(
            read(r#"{"phase":"follow","cursor":"copy"}"#),
            Some(DragImage::Follow {
                cursor: "copy".into()
            })
        );
        assert_eq!(read(r#"{"phase":"end"}"#), Some(DragImage::End));
        assert_eq!(
            read(r#"{"phase":"show","png":"aGk=","width":"NaN","height":9}"#),
            None
        );
    }

    #[test]
    fn only_a_mark_at_the_start_allows_shell_commands() {
        // SHL-2: a stack's text, inside the page, can't turn it on.
        assert!(page_allows_shell(
            "<!-- xt-allow-shell -->\n<html><head></head></html>"
        ));
        assert!(!page_allows_shell(
            "<html><head></head><body><!-- xt-allow-shell --></body></html>"
        ));
        assert!(!page_allows_shell("<html></html>"));
    }

    #[test]
    fn dialogs_start_at_the_suggested_place() {
        let start = |form: &str, default: &str| {
            let json = format!(r#"{{"form":"{form}","default":"{default}"}}"#);
            let request = xt_core::json::from_json(&json).unwrap();
            let d = read_dialog(&request, |p| p == Path::new("/docs")).unwrap();
            (d.folder, d.name)
        };
        let docs = || Some(PathBuf::from("/docs"));
        assert_eq!(start("ask file", ""), (None, None));
        assert_eq!(start("answer folder", "/docs"), (docs(), None));
        assert_eq!(
            start("ask file", "/docs/a.txt"),
            (docs(), Some("a.txt".into()))
        );
        assert_eq!(start("ask file", "a.txt"), (None, Some("a.txt".into())));
        assert_eq!(start("answer file", "/docs/a.txt"), (docs(), None));
    }
}
