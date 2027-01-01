//! Tests that run whole scripts through the engine.

use std::time::Duration;

use std::collections::HashMap;

use crate::{
    Array, DialogRequest, EditEvent, Host, HostReply, Interpreter, PartNode, Pending, Status,
    Value, XtError,
};

mod behaviors;
mod colors;
mod completion;
mod data_grid;
mod debugger;
mod edit;
mod files;
mod font_files;
mod functions;
mod gaps_objects;
mod group_messages;
mod kept_views;
mod language;
mod locks;
mod midi;
mod objects;
mod paint;
mod paragraphs;
mod parts;
mod printing;
mod recording;
mod speech;
mod system;
mod text;
mod values;
mod web_addresses;
mod windows;

#[derive(Default)]
struct Capture {
    out: Vec<String>,
    /// VFS-1: answer `there is a file` later, as a page does, keeping the
    /// answer here for the test to hand back.
    answer_later: bool,
    later_exists: Option<bool>,
    slept: Vec<Duration>,
    /// Prompts shown by `answer` and `ask`, for the tests to check.
    prompts: Vec<String>,
    /// The pictures they had (DLG-5): a word, and how its address begins.
    dialog_icons: Vec<String>,
    /// Button choices for `answer`, used in order. Empty means the first button.
    answers: Vec<usize>,
    /// Replies for `pick` (PCK-1): a button and line numbers, used in order.
    picks: Vec<(usize, Vec<usize>)>,
    /// Replies for `ask`, used in order. Empty means accept the default.
    asks: Vec<Option<String>>,
    /// Dialog forms shown, as `form|prompt|default|types`.
    dialogs: Vec<String>,
    /// Replies for dialog forms, used in order. Empty means the headless
    /// default: accept the suggested value, or cancel if there is none.
    choices: Vec<Option<String>>,
    /// Stacks saved by `save stack`, by file name: an in-memory disk.
    files: HashMap<String, PartNode>,
    /// When true, every dialog and file call answers `Later`, like a
    /// browser host; the test then gives the reply.
    later: bool,
    /// Plain files for `url` and `start using file`, by path.
    disk: HashMap<String, String>,
    /// The same, for files that aren't text.
    data_files: HashMap<String, Vec<u8>>,
    /// Warnings (WRN-1), as `handler|line|message`.
    warnings: Vec<String>,
    /// Text handed to the system's clipboard (CPY-4).
    copied_text: Vec<String>,
    /// What `read_clipboard` finds on the system's clipboard (CPY-5).
    system_clipboard: Option<String>,
    /// Menus opened by `popup button` (MNU-30): the button, and where.
    menus: Vec<(String, Option<(f64, f64)>)>,
    /// Whether the engine should send `idle` (IDL-1), as the page does.
    idle: bool,
}

impl Host for Capture {
    fn open_menu(&mut self, button: &str, _items: &Value, _card: &str, at: Option<(f64, f64)>) {
        self.menus.push((button.to_string(), at));
    }

    fn sends_idle(&self) -> bool {
        self.idle
    }

    fn message(&mut self, text: &str) {
        self.out.push(text.to_string());
    }

    fn copy_text(&mut self, text: &str) {
        self.copied_text.push(text.to_string());
    }

    fn read_clipboard(&mut self) -> Option<Pending<Result<Vec<u8>, XtError>>> {
        let read = self.system_clipboard.clone()?;
        Some(Pending::Ready(Ok(read.into_bytes())))
    }

    fn warn(&mut self, w: &crate::Warning) {
        let line = w.line.map(|l| l.to_string()).unwrap_or_default();
        self.warnings
            .push(format!("{}|{line}|{}", w.handler, w.message));
    }

    fn read_url(&mut self, url: &str) -> Pending<Result<Vec<u8>, XtError>> {
        let (_, path) = crate::url_parts(url).unwrap();
        if let Some(data) = self.data_files.get(path) {
            return Pending::Ready(Ok(data.clone()));
        }
        Pending::Ready(
            self.disk
                .get(path)
                .map(|t| t.as_bytes().to_vec())
                .ok_or_else(|| XtError::new(format!("No file {path}"))),
        )
    }

    fn allow_shell(&mut self, _shell: &str, _script: &str) -> bool {
        true
    }

    fn dialog_icon(&mut self, word: &str, src: Option<&str>) {
        let kind = src.and_then(|s| s.split(';').next()).unwrap_or("none");
        self.dialog_icons.push(format!("{word} {kind}"));
    }

    fn answer(&mut self, prompt: &str, buttons: &[String]) -> Pending<usize> {
        self.prompts.push(format!("{prompt}|{}", buttons.join("/")));
        if self.later {
            return Pending::Later;
        }
        if self.answers.is_empty() {
            Pending::Ready(0)
        } else {
            Pending::Ready(self.answers.remove(0))
        }
    }

    /// `pick` (PCK-1): records the prompt, lines and buttons; the scripted
    /// picks are a button and line numbers, the last button and nothing
    /// chosen when there are none.
    fn pick(&mut self, request: &crate::PickRequest) -> Pending<(usize, Vec<usize>)> {
        self.prompts.push(format!(
            "{}|{}|{}|{}{}",
            request.prompt,
            request.items.join("/"),
            request.buttons.join("/"),
            if request.multiple { "multiple" } else { "one" },
            if request.at.is_empty() {
                String::new()
            } else {
                format!("|at {}", request.at)
            }
        ));
        if self.later {
            return Pending::Later;
        }
        if self.picks.is_empty() {
            Pending::Ready((request.buttons.len() - 1, Vec::new()))
        } else {
            Pending::Ready(self.picks.remove(0))
        }
    }

    fn ask(&mut self, prompt: &str, default: &str) -> Pending<Option<String>> {
        self.prompts.push(format!("{prompt}|{default}"));
        if self.later {
            return Pending::Later;
        }
        if self.asks.is_empty() {
            Pending::Ready(Some(default.to_string()))
        } else {
            Pending::Ready(self.asks.remove(0))
        }
    }

    fn choose(&mut self, request: &DialogRequest) -> Pending<Option<String>> {
        self.dialogs.push(format!(
            "{:?}|{}|{}|{}",
            request.form,
            request.prompt,
            request.default,
            request.types.join("/")
        ));
        if self.later {
            return Pending::Later;
        }
        if !self.choices.is_empty() {
            return Pending::Ready(self.choices.remove(0));
        }
        Pending::Ready((!request.default.is_empty()).then(|| request.default.to_string()))
    }

    fn save_stack(&mut self, path: &str, stack: &PartNode) -> Pending<Result<(), XtError>> {
        self.files.insert(path.to_string(), stack.clone());
        if self.later {
            return Pending::Later;
        }
        Pending::Ready(Ok(()))
    }

    fn path_exists(&mut self, path: &str, folder: bool) -> Pending<bool> {
        let there = !folder && (self.files.contains_key(path) || self.disk.contains_key(path));
        if self.answer_later {
            self.later_exists = Some(there);
            return Pending::Later;
        }
        Pending::Ready(there)
    }

    fn delete_path(&mut self, path: &str, _folder: bool) -> Pending<Result<(), XtError>> {
        let gone = self.files.remove(path).is_some() | self.disk.remove(path).is_some();
        Pending::Ready(if gone {
            Ok(())
        } else {
            Err(XtError::new(format!("No such file: {path}")))
        })
    }

    fn open_stack(&mut self, path: &str) -> Pending<Result<PartNode, XtError>> {
        if self.later {
            return Pending::Later;
        }
        Pending::Ready(
            self.files
                .get(path)
                .cloned()
                .ok_or_else(|| XtError::new(format!("No such file: {path}"))),
        )
    }

    // Record waits instead of really sleeping, so tests stay fast.
    fn sleep(&mut self, duration: Duration) {
        self.slept.push(duration);
    }

    // The clock moves on by the time the test "slept", so messages sent
    // `in` some time come due without really waiting.
    fn now(&mut self) -> Duration {
        let real = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        real + self.slept.iter().sum::<Duration>()
    }
}

fn run_full(src: &str) -> Capture {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(src, &mut host)
        .expect("script should run");
    host
}

fn run(src: &str) -> Vec<String> {
    run_full(src).out
}

fn run_err(src: &str) -> XtError {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(src, &mut host)
        .expect_err("script should fail")
}

/// A host that implements only what is required, so it denies shell access.
struct Silent;

impl Host for Silent {
    fn message(&mut self, _text: &str) {}
}

/// Run `first` in one engine, then `second` in a new engine that sees the
/// files the first one saved, as if the program had been started again.
fn run_twice(first: &str, second: &str) -> Capture {
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(first, &mut host)
        .expect("first script should run");
    host.out.clear();
    Interpreter::new()
        .run_source(second, &mut host)
        .expect("second script should run");
    host
}

/// A host that answers every dialog and file call later, as a browser host
/// does. The test plays the person (or the browser) by calling `reply`.
fn later_host() -> Capture {
    Capture {
        later: true,
        ..Capture::default()
    }
}

/// Run `setup`, then choose `choice` from `menu`, and return what was shown.
fn choose(setup: &str, menu: &str, choice: &str) -> (Interpreter, Vec<String>) {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source(setup, &mut host).unwrap();
    host.out.clear();
    interp.choose_menu_item(menu, choice).unwrap();
    interp.run(&mut host).unwrap();
    (interp, host.out)
}

/// A host that knows a few things about its system.
#[derive(Default)]
struct Informed(Capture);

impl Host for Informed {
    fn message(&mut self, text: &str) {
        self.0.message(text);
    }
    fn host_info(&mut self, key: &str) -> Option<String> {
        match key {
            "appearance" => Some("dark".into()),
            "systemVersion" => Some("15.1".into()),
            _ => None,
        }
    }
}

fn run_informed(src: &str) -> Result<Vec<String>, XtError> {
    let mut interp = Interpreter::new();
    let mut host = Informed::default();
    interp.run_source(src, &mut host)?;
    Ok(host.0.out)
}

const PNG_1X1: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

/// A host that "runs" JavaScript by echoing it, with a ceiling.
struct Js(Vec<String>, u8);

impl Host for Js {
    fn message(&mut self, text: &str) {
        self.0.push(text.to_string());
    }
    fn user_level_ceiling(&self) -> u8 {
        self.1
    }
    fn run_javascript(&mut self, code: &str) -> Pending<Result<String, XtError>> {
        if code.contains("bad") {
            return Pending::Ready(Err(XtError::new("JavaScript error: bad")));
        }
        Pending::Ready(Ok(format!("ran {code}")))
    }
}
