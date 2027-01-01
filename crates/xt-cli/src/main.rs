//! `xt`: run xTalk scripts, or type them at a prompt.
//!
//!     xt                 start the prompt
//!     xt run file.xt     run a script file

mod fonts;
mod processes;
mod screens;
mod sockets;
mod sound;
mod system;
mod system_colors;

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process;

use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;

use xt_core::{
    parse_script, DialogForm, DialogRequest, Host, Interpreter, PartNode, Pending, PickRequest,
    XtError,
};

/// The host for a terminal: the message box is standard output, and a wait
/// really sleeps (the default `sleep` in the `Host` trait).
struct StdoutHost {
    /// Recording sound (REC-6).
    recorder: xt_record::Recorder,
    /// The MIDI ports open (MID-3).
    midi: xt_midi_ports::Ports,
    /// Text to speech (TTS-1).
    speech: xt_speech::Speech,
    /// Web addresses, by the system's curl (URL-12).
    web: xt_web::Web,
    /// `load url` (URL-17).
    loads: xt_web::Background,
    /// The system's synthesizer (SBK-1).
    music: xt_midi::Music,
    /// Open databases (DB-1).
    #[cfg(feature = "databases")]
    databases: xt_database::Databases,
    /// May scripts run shell commands? See `Host::allow_shell`.
    allow_shell: bool,
    /// The highest user level, 6 unless `--max-user-level` lowers it, as
    /// an educator might (ULV-2).
    max_level: u8,
    /// The system's colors by theme role and dark or not, read the first
    /// time they are needed (THM-3).
    system_colors: Option<HashMap<(String, bool), String>>,
    /// The installed fonts, once asked for (FNT-1).
    fonts: Option<Vec<String>>,
    /// The local offset from UTC in seconds, read once (DAT-6).
    utc_offset: Option<i64>,
    /// Open sockets and listening ports (SCK-1).
    sockets: sockets::Sockets,
    /// The system's error number from the last file request, 0 when it
    /// worked: `the sysError` (SYS-1).
    os_error: i64,
    /// Open processes and standard input (STR-3).
    processes: processes::Processes,
    /// `play` (SND-2).
    speaker: sound::Speaker,
    /// The computer's screens (SCN-4), asked for when a script reads them.
    screens: screens::Screens,
    /// Show warnings (WRN-1) on standard error? `xt run --warnings`, or
    /// `:warnings` at the prompt.
    warnings: bool,
    /// What the command line has after the script's file (SYS-9).
    arguments: Vec<String>,
}

/// The terminal answers every question at once, so these return plain
/// values; the `Host` methods below wrap them as `Pending::Ready`.
/// A file error in plain words (URL-11): what went wrong, not the
/// system's code, which `the sysError` has.
fn plain(e: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    match e.kind() {
        NotFound => "there is no such file or folder".to_string(),
        PermissionDenied => "permission denied".to_string(),
        AlreadyExists => "it already exists".to_string(),
        IsADirectory => "it is a folder, not a file".to_string(),
        NotADirectory => "part of the path is a file, not a folder".to_string(),
        DirectoryNotEmpty => "the folder isn't empty".to_string(),
        ReadOnlyFilesystem => "the disk can't be written to".to_string(),
        StorageFull => "the disk is full".to_string(),
        _ => e.to_string(),
    }
}

impl StdoutHost {
    /// Keep the system's error number from a file request (SYS-1): its
    /// errno, or GetLastError on Windows; 0 when it worked.
    fn note<T>(&mut self, done: std::io::Result<T>) -> std::io::Result<T> {
        self.os_error = match &done {
            Ok(_) => 0,
            Err(e) => i64::from(e.raw_os_error().unwrap_or(-1)),
        };
        done
    }

    fn allow_shell_now(&mut self) -> bool {
        if !self.allow_shell {
            eprintln!("(shell commands are off: run with --allow-shell to permit them)");
        }
        self.allow_shell
    }

    fn answer_now(&mut self, prompt: &str, buttons: &[String]) -> usize {
        // With only one button there is nothing to choose, so show the
        // message and carry on without waiting.
        if buttons.len() <= 1 {
            match buttons.first() {
                Some(label) => println!("{prompt} [{label}]"),
                None => println!("{prompt}"),
            }
            return 0;
        }

        println!("{prompt}");
        for (i, label) in buttons.iter().enumerate() {
            if i == 0 {
                println!("  {}: {label} (default)", i + 1);
            } else {
                println!("  {}: {label}", i + 1);
            }
        }
        loop {
            print!("Choose 1-{} [1]: ", buttons.len());
            io::stdout().flush().ok();
            let mut line = String::new();
            match io::stdin().read_line(&mut line) {
                Ok(0) | Err(_) => return 0, // end of input: pick the first button
                Ok(_) => {}
            }
            let reply = line.trim();
            if reply.is_empty() {
                return 0; // Return alone accepts the default
            }
            if let Ok(n) = reply.parse::<usize>() {
                if (1..=buttons.len()).contains(&n) {
                    return n - 1;
                }
            }
            if let Some(i) = buttons.iter().position(|b| b.eq_ignore_ascii_case(reply)) {
                return i;
            }
        }
    }

    /// `pick` in the terminal (PCK-3): the lines numbered; numbers typed
    /// (by commas or spaces) choose them with the last button; another
    /// button's name presses it; Return alone, or the end of input, presses
    /// the first button.
    fn pick_now(&mut self, request: &PickRequest) -> (usize, Vec<usize>) {
        println!("{}", request.prompt);
        for (i, item) in request.items.iter().enumerate() {
            println!("  {}: {item}", i + 1);
        }
        let last = request.buttons.len().saturating_sub(1);
        if request.buttons.len() > 2 {
            println!("  Buttons: {}", request.buttons.join(", "));
        }
        let how = if request.multiple {
            "numbers (such as 1,3)"
        } else {
            "a number"
        };
        loop {
            match request.buttons.first() {
                Some(first) if last > 0 => print!(
                    "Type {how} for {}, or Return for {first}: ",
                    request.buttons[last]
                ),
                _ => print!("Type {how}: "),
            }
            io::stdout().flush().ok();
            let mut line = String::new();
            match io::stdin().read_line(&mut line) {
                Ok(0) | Err(_) => return (0, Vec::new()),
                Ok(_) => {}
            }
            let reply = line.trim();
            if reply.is_empty() {
                return (0, Vec::new());
            }
            if let Some(i) = request.buttons[..last]
                .iter()
                .position(|b| b.eq_ignore_ascii_case(reply))
            {
                return (i, Vec::new());
            }
            let numbers: Option<Vec<usize>> = reply
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter(|t| !t.is_empty())
                .map(|t| {
                    t.parse::<usize>()
                        .ok()
                        .filter(|n| (1..=request.items.len()).contains(n))
                })
                .collect();
            match numbers {
                Some(n) if !n.is_empty() && (request.multiple || n.len() == 1) => return (last, n),
                _ => println!("Choose from 1 to {}.", request.items.len()),
            }
        }
    }

    fn ask_now(&mut self, prompt: &str, default: &str) -> Option<String> {
        if default.is_empty() {
            print!("{prompt} ");
        } else {
            print!("{prompt} [{default}] ");
        }
        io::stdout().flush().ok();
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(0) | Err(_) => None, // end of input counts as cancelling
            Ok(_) => {
                let reply = line.trim_end_matches(['\n', '\r']);
                if reply.is_empty() {
                    Some(default.to_string())
                } else {
                    Some(reply.to_string())
                }
            }
        }
    }

    /// Save a stack to a file. The file name's extension picks the format
    /// (`.xtstack.html` for now). A failed write leaves any old file as it
    /// was: the new text goes to a temporary file first, which then
    /// replaces the old one.
    fn save_stack_now(&mut self, path: &str, stack: &PartNode) -> Result<(), XtError> {
        let bytes = xt_stackfile::encode(path, stack)?;
        let temp = format!("{path}.saving");
        fs::write(&temp, &bytes)
            .and_then(|()| fs::rename(&temp, path))
            .map_err(|e| {
                let _ = fs::remove_file(&temp);
                XtError::new(format!("Couldn't save \"{path}\": {e}"))
            })
    }

    fn open_stack_now(&mut self, path: &str) -> Result<PartNode, XtError> {
        let bytes =
            fs::read(path).map_err(|e| XtError::new(format!("Couldn't open \"{path}\": {e}")))?;
        // MAF-18: a StuffIt archive only the user's own extractor opens
        // whole goes to it; without one, the file opens as far as the
        // engine reads it, with notes on the rest.
        if xt_stackfile::needs_outside_tool(&bytes) {
            if let Some(opened) = xt_stackfile::outside::open(path) {
                return opened;
            }
        }
        // MAF-20: a HyperCard stack's resources, kept beside it.
        let fork = xt_stackfile::resource_fork_beside(path);
        xt_stackfile::decode_with_resource_fork(&bytes, &fork).map_err(|e| {
            let place = e
                .line
                .map(|l| format!(", line {}", l + 1))
                .unwrap_or_default();
            XtError::new(format!("\"{path}\"{place}: {}", e.message))
        })
    }

    /// A terminal has no file or color pickers, so every dialog form becomes
    /// a typed reply: a path, a color, or an effect name. Return alone takes
    /// the suggested value, or cancels when there is none.
    fn choose_now(&mut self, request: &DialogRequest) -> Option<String> {
        let what = match request.form {
            DialogForm::AnswerFile => "File to open",
            DialogForm::AnswerFiles => "File to open",
            DialogForm::AskFile => "File to save",
            DialogForm::AnswerFolder => "Folder",
            DialogForm::AnswerProgram => "Program",
            DialogForm::AnswerColor => "Color",
            DialogForm::AnswerEffect => "Visual effect",
        };
        if !request.prompt.is_empty() {
            println!("{}", request.prompt);
        }
        let mut label = what.to_string();
        if !request.types.is_empty() {
            label.push_str(&format!(" ({})", request.types.join(", ")));
        }
        if request.default.is_empty() {
            print!("{label} (Return cancels): ");
        } else {
            print!("{label} [{}]: ", request.default);
        }
        io::stdout().flush().ok();
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(0) | Err(_) => None, // end of input counts as cancelling
            Ok(_) => {
                let reply = line.trim();
                match (reply.is_empty(), request.default.is_empty()) {
                    (false, _) => Some(reply.to_string()),
                    (true, false) => Some(request.default.to_string()),
                    (true, true) => None,
                }
            }
        }
    }
}

/// REC-4: a Mac asks the person itself; elsewhere a program just gets the
/// microphone, so `xt` asks, once. With nobody at the terminal it's no.
fn microphone_allowed() -> bool {
    use std::io::IsTerminal;
    static ANSWER: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    cfg!(target_os = "macos")
        || *ANSWER.get_or_init(|| {
            if !io::stdin().is_terminal() {
                return false;
            }
            eprint!("This script wants to record sound with the microphone. Allow it? [y/N] ");
            let mut line = String::new();
            let _ = io::stdin().read_line(&mut line);
            line.trim().to_lowercase().starts_with('y')
        })
}

impl Host for StdoutHost {
    fn message(&mut self, text: &str) {
        println!("{text}");
    }

    /// `the sysError` (SYS-1): kept by each file request.
    fn sys_error(&self) -> i64 {
        self.os_error
    }

    /// The real screens, though `xt` draws no windows (SCN-4): a script may
    /// draw in a way of its own, or place other programs' windows.
    fn screen_rects(&self, working: bool) -> String {
        self.screens
            .get()
            .iter()
            .map(|s| screens::rect_text(if working { &s.working } else { &s.rect }))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn screen_pixel_scales(&self) -> String {
        self.screens
            .get()
            .iter()
            .map(|s| s.scale.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn screen_depth(&self) -> u32 {
        self.screens.get().first().map_or(0, |s| s.depth)
    }

    /// As LiveCode names them: on a Mac "local Mac" and "Mac OS"; on X11
    /// the DISPLAY. Empty where there is no screen.
    fn screen_name(&self) -> String {
        if self.screens.get().is_empty() {
            String::new()
        } else if cfg!(target_os = "macos") {
            "local Mac".to_string()
        } else if cfg!(windows) {
            String::new()
        } else {
            std::env::var("DISPLAY").unwrap_or_default()
        }
    }

    fn screen_vendor(&self) -> String {
        if cfg!(target_os = "macos") && !self.screens.get().is_empty() {
            "Mac OS".to_string()
        } else {
            String::new()
        }
    }

    /// Warnings (WRN-1) go to standard error, only when asked for, so a
    /// script's output is the same either way.
    fn warn(&mut self, warning: &xt_core::Warning) {
        if !self.warnings {
            return;
        }
        let mut place = String::new();
        if !warning.handler.is_empty() {
            place.push_str(&format!(" in {}", warning.handler));
        }
        if let Some(line) = warning.line {
            place.push_str(&format!(", line {line}"));
        }
        eprintln!("Warning{place}: {}", warning.message);
    }

    fn allow_shell(&mut self, _shell: &str, _script: &str) -> bool {
        self.allow_shell_now()
    }

    /// Everything, unless `--max-user-level N` set a lower ceiling (ULV-2).
    /// Shells still need `--allow-shell` (or the prompt) as well.
    fn user_level_ceiling(&self) -> u8 {
        self.max_level
    }

    fn answer(&mut self, prompt: &str, buttons: &[String]) -> Pending<usize> {
        self.answer_now(prompt, buttons).into()
    }

    fn pick(&mut self, request: &PickRequest) -> Pending<(usize, Vec<usize>)> {
        self.pick_now(request).into()
    }

    fn ask(&mut self, prompt: &str, default: &str) -> Pending<Option<String>> {
        self.ask_now(prompt, default).into()
    }

    fn choose(&mut self, request: &DialogRequest) -> Pending<Option<String>> {
        self.choose_now(request).into()
    }

    fn save_stack(&mut self, path: &str, stack: &PartNode) -> Pending<Result<(), XtError>> {
        self.save_stack_now(path, stack).into()
    }

    fn open_stack(&mut self, path: &str) -> Pending<Result<PartNode, XtError>> {
        self.open_stack_now(path).into()
    }

    /// System information for the standard library (LIB-4). The engine
    /// itself has no I/O, so the terminal host asks the system here.
    /// Files (URL-1, URL-2): `file:` and `binfile:` urls read and write
    /// real files, a leading `~` being the home folder. The engine has
    /// already checked the user level and the files the person chose.
    fn read_url(&mut self, url: &str) -> Pending<Result<Vec<u8>, XtError>> {
        let result = (|| {
            let (scheme, path) = xt_core::url_parts(url)?;
            if scheme.starts_with("http") {
                return Ok(Err(url.to_string()));
            }
            Ok(Ok(path.to_string()))
        })();
        let result = result.and_then(|place| {
            // A clip linked to a web address (MED-5); `url` itself asks the
            // web library.
            let path = match place {
                Ok(path) => path,
                Err(address) => return self.web.get(&address),
            };
            let read = fs::read(local_path(&path));
            self.note(read)
                .map_err(|e| XtError::new(format!("Can't read \"{path}\": {}", plain(&e))))
        });
        result.into()
    }

    /// Libraries outside the engine (FGN-1): databases (DB-1) and speech
    /// (TTS-1).
    fn call_foreign(
        &mut self,
        call: &xt_core::foreign::ForeignCall,
    ) -> Pending<Result<xt_core::Value, XtError>> {
        Pending::Ready(match call.library {
            #[cfg(feature = "databases")]
            xt_database::LIBRARY => self.databases.call(call),
            xt_midi::LIBRARY => self.music.call(call),
            xt_web::LIBRARY => self.web.call(call),
            xt_midi_ports::LIBRARY => self.midi.call(call),
            xt_record::LIBRARY => {
                if call.name == "startRecording" && !microphone_allowed() {
                    return Pending::Ready(Ok("The microphone isn't allowed".into()));
                }
                self.recorder.call(call)
            }
            _ => self.speech.call(call),
        })
    }

    /// Where `xt` was started: the default folder until a script sets
    /// `the defaultFolder` (FLD-1).
    fn current_folder(&mut self) -> String {
        std::env::current_dir()
            .map(|d| d.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default()
    }

    /// `the files` and `the folders` (FLD-2): the real folder's names,
    /// sorted, one a line.
    fn list_folder(
        &mut self,
        path: &str,
        folders: bool,
        detailed: bool,
    ) -> Pending<Result<Vec<u8>, XtError>> {
        let mut os_error = 0;
        let result = (|| {
            // LiveCode's words, so a script can test for them.
            let entries = fs::read_dir(local_path(path)).map_err(|e| {
                os_error = i64::from(e.raw_os_error().unwrap_or(-1));
                XtError::new("can't open directory")
            })?;
            // A link counts as what it points to, as `there is a file`
            // sees it.
            let mut found: Vec<(String, fs::Metadata)> = entries
                .filter_map(Result::ok)
                .filter_map(|e| {
                    Some((
                        e.file_name().to_string_lossy().into_owned(),
                        fs::metadata(e.path()).ok()?,
                    ))
                })
                .filter(|(_, m)| m.is_dir() == folders)
                .collect();
            found.sort_by_key(|(n, _)| n.to_lowercase());
            let lines: Vec<String> = found
                .into_iter()
                .map(|(name, meta)| {
                    if detailed {
                        file_info(name, &meta).line()
                    } else {
                        name
                    }
                })
                .collect();
            Ok(lines.join("\n").into_bytes())
        })();
        self.os_error = os_error;
        result.into()
    }

    /// `there is a file|folder` (URL-4): the real file system.
    fn path_exists(&mut self, path: &str, folder: bool) -> Pending<bool> {
        let there =
            fs::metadata(local_path(path))
                .is_ok_and(|m| if folder { m.is_dir() } else { m.is_file() });
        there.into()
    }

    /// Sockets (SCK-1): real TCP connections.
    fn socket(&mut self, call: xt_core::SocketCall) -> Pending<Result<Vec<u8>, XtError>> {
        Pending::Ready(self.sockets.call(call))
    }

    fn poll_events(&mut self) -> Vec<xt_core::HostEvent> {
        let mut events = self.sockets.poll();
        events.extend(self.processes.poll());
        events.extend(self.midi.poll());
        events
    }

    fn web_start(&mut self, id: u64, request: &xt_core::web::WebRequest) -> Result<(), XtError> {
        let mut request = request.clone();
        if !request.file.is_empty() {
            request.file = local_path(&request.file).to_string_lossy().into_owned();
        }
        self.loads.start(id, &request);
        Ok(())
    }

    fn web_stop(&mut self, id: u64) {
        self.loads.stop(id);
    }

    fn poll_web(&mut self) -> Vec<(u64, xt_core::web::WebNews)> {
        self.loads.poll()
    }

    fn expects_events(&self) -> bool {
        self.sockets.expects_events()
            || self.processes.expects_events()
            || self.loads.is_busy()
            || self.midi.expects_events()
    }

    fn event_pause(&self) -> std::time::Duration {
        std::time::Duration::from_millis(if self.midi.expects_events() { 2 } else { 20 })
    }

    /// Processes, `launch`, and standard input and output (STR-3 to
    /// STR-5). The engine has checked the user level and `allow_shell`.
    fn process(&mut self, call: xt_core::ProcessCall) -> Result<xt_core::StreamReply, XtError> {
        self.processes.call(call)
    }

    /// `$HOME` (ENV-1): this process's environment, and `$1` (ENV-3).
    fn env_vars(&mut self) -> Vec<(String, String)> {
        let text = |t: std::ffi::OsString| t.into_string().ok();
        let program = std::env::args_os().next().and_then(text);
        let words = program.into_iter().chain(self.arguments.iter().cloned());
        std::env::vars_os()
            .filter_map(|(name, value)| Some((text(name)?, text(value)?)))
            .chain(words.enumerate().map(|(n, word)| (n.to_string(), word)))
            .collect()
    }

    /// ENV-2: for `open process` and `launch`.
    fn set_env_vars(&mut self, changed: &xt_core::Environment) {
        self.processes.environment = changed.clone();
        // Windows spells it `Path`.
        let path = changed.iter().find(|(n, _)| n.eq_ignore_ascii_case("PATH"));
        xt_midi::set_path(path.map(|(_, value)| value.as_deref().unwrap_or_default()));
    }

    /// `create folder` (URL-5): with the folders above it, like `mkdir -p`.
    fn create_folder(&mut self, path: &str) -> Pending<Result<(), XtError>> {
        let made = fs::create_dir_all(local_path(path));
        let made = self.note(made);
        made.map_err(|e| XtError::new(format!("Can't make the folder \"{path}\": {}", plain(&e))))
            .into()
    }

    /// `delete file`, `delete folder` (URL-9): a folder only when empty.
    fn delete_path(&mut self, path: &str, folder: bool) -> Pending<Result<(), XtError>> {
        let local = local_path(path);
        let done = if folder {
            fs::remove_dir(local)
        } else {
            fs::remove_file(local)
        };
        let done = self.note(done);
        done.map_err(|e| XtError::new(format!("Can't delete \"{path}\": {}", plain(&e))))
            .into()
    }

    /// `rename` (SYS-2).
    fn rename_path(&mut self, from: &str, to: &str) -> Pending<Result<(), XtError>> {
        let done = system::rename(&local_path(from), &local_path(to));
        let done = self.note(done);
        done.map_err(|e| {
            XtError::new(format!(
                "Can't rename \"{from}\" to \"{to}\": {}",
                plain(&e)
            ))
        })
        .into()
    }

    /// `the machine` and the like (SYS-3).
    fn system_fact(&mut self, what: &xt_core::SystemFact) -> Pending<String> {
        match what {
            // SYS-9: what followed the script's file, without `xt`'s own
            // options.
            xt_core::SystemFact::CommandArguments => self.arguments.join("\0"),
            xt_core::SystemFact::DiskSpace { folder } => {
                let folder = local_path(folder).to_string_lossy().into_owned();
                system::fact(&xt_core::SystemFact::DiskSpace { folder })
            }
            // ENV-7: `appPath` may ask the shell, where shell commands may run.
            what => system::fact_or_shell(what, self.allow_shell),
        }
        .into()
    }

    fn write_url(&mut self, url: &str, data: &[u8], append: bool) -> Pending<Result<(), XtError>> {
        let result = xt_core::url_parts(url).and_then(|(_, path)| {
            let written = fs::OpenOptions::new()
                .create(true)
                .write(true)
                .append(append)
                .truncate(!append)
                .open(local_path(path))
                .and_then(|mut file| file.write_all(data));
            self.note(written).map_err(|e| {
                // A file being made is missing only when its folder is.
                let why = if e.kind() == std::io::ErrorKind::NotFound {
                    "the folder it goes in doesn't exist".to_string()
                } else {
                    plain(&e)
                };
                XtError::new(format!("Can't write \"{path}\": {why}"))
            })
        });
        result.into()
    }

    /// `play` (SND-2): the system's sound player, in the background.
    fn play(&mut self, sound: &xt_core::Sound) -> Result<(), XtError> {
        // One sound at a time (SND-2).
        self.music.stop();
        self.speaker.play(sound)
    }

    fn stop_sound(&mut self) {
        self.speaker.stop();
        self.music.stop();
    }

    fn sound(&mut self) -> String {
        if self.music.is_playing() {
            return "MIDI".into();
        }
        self.speaker.sound()
    }

    /// The terminal's bell (SND-1).
    /// `quit` (QIT-1): the program ends here, with the script's exit code.
    fn quit(&mut self, code: i32) {
        use std::io::Write;
        let _ = std::io::stdout().flush();
        std::process::exit(code);
    }

    fn beep(&mut self, times: u32) {
        for _ in 0..times {
            eprint!("\x07");
        }
    }

    /// The local time zone (DAT-6), from `date +%z` (`+0100`) on macOS and
    /// Linux, read once per session. Elsewhere UTC, for now.
    fn utc_offset(&mut self) -> i64 {
        *self.utc_offset.get_or_insert_with(|| {
            if !cfg!(unix) {
                return 0;
            }
            let Some(z) = command_output("date", &["+%z"]) else {
                return 0;
            };
            let sign = if z.starts_with('-') { -1 } else { 1 };
            let digits: String = z.chars().filter(char::is_ascii_digit).collect();
            match digits.parse::<i64>() {
                Ok(n) if digits.len() == 4 => sign * ((n / 100) * 3600 + (n % 100) * 60),
                _ => 0,
            }
        })
    }

    /// macOS's own colors for the theme's roles (THM-3), read once.
    fn system_color(&mut self, role: &str, dark: bool) -> Option<String> {
        self.system_colors
            .get_or_insert_with(system_colors::load)
            .get(&(role.to_string(), dark))
            .cloned()
    }

    fn host_info(&mut self, key: &str) -> Option<String> {
        match key {
            "appearance" => appearance(),
            "systemVersion" => system_version(),
            "randomSeed" => random_seed(),
            "defaultSoundBank" | "midiPlayer" => xt_midi::host_info(key),
            // Asked for once: listing fonts takes a moment (FNT-1).
            "fontNames" => Some(self.fonts.get_or_insert_with(fonts::load).join("\n")),
            _ => key
                .strip_prefix("folder.")
                .and_then(|name| special_folder(&name.to_ascii_lowercase())),
        }
    }
}

/// A secret start for `randomBytes` and `uuid` (RND-1), from the system: its
/// own source of random bytes on Unix. Windows has no such file, but Rust
/// asks the system for the keys of its hash tables, which are secret and
/// can't be worked out from the hashes they make.
fn random_seed() -> Option<String> {
    use std::hash::{BuildHasher, RandomState};
    use std::io::Read;
    let mut bytes = [0u8; 32];
    let file = std::fs::File::open("/dev/urandom");
    if file.and_then(|mut f| f.read_exact(&mut bytes)).is_err() {
        if !cfg!(windows) {
            return None;
        }
        let keys = RandomState::new();
        for (i, part) in bytes.chunks_mut(8).enumerate() {
            part.copy_from_slice(&keys.hash_one(i).to_le_bytes());
        }
    }
    Some(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// `specialFolderPath(name)` (STR-7): where this system keeps a kind of
/// folder, with forward slashes, as LiveCode gives paths.
fn special_folder(name: &str) -> Option<String> {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let home = if cfg!(windows) {
        env("USERPROFILE")
    } else {
        env("HOME")
    };
    let under = |rest: &str| home.as_ref().map(|h| format!("{h}/{rest}"));
    let mac = cfg!(target_os = "macos");
    let path = match name {
        "home" => home.clone(),
        "desktop" => under("Desktop"),
        "documents" => under("Documents"),
        "downloads" => under("Downloads"),
        "temporary" | "temp" => Some(std::env::temp_dir().to_string_lossy().into_owned()),
        "preferences" if mac => under("Library/Preferences"),
        "support" if mac => under("Library/Application Support"),
        "fonts" if mac => under("Library/Fonts"),
        "applications" | "apps" if mac => Some("/Applications".to_string()),
        "preferences" | "support" if cfg!(windows) => env("APPDATA"),
        "preferences" => env("XDG_CONFIG_HOME").or_else(|| under(".config")),
        "support" => env("XDG_DATA_HOME").or_else(|| under(".local/share")),
        "fonts" if cfg!(windows) => env("WINDIR").map(|w| format!("{w}/Fonts")),
        "fonts" => under(".local/share/fonts"),
        "applications" | "apps" if cfg!(windows) => env("ProgramFiles"),
        "applications" | "apps" => Some("/usr/share/applications".to_string()),
        // As OpenXTalk's dictionary lists them (VFS-3).
        "system" if mac => Some("/System".to_string()),
        "system" if cfg!(windows) => env("WINDIR").map(|w| format!("{w}/System32")),
        "start" if cfg!(windows) => {
            env("APPDATA").map(|a| format!("{a}/Microsoft/Windows/Start Menu"))
        }
        "cache" if mac => under("Library/Caches"),
        "cache" if cfg!(windows) => env("LOCALAPPDATA"),
        "cache" => env("XDG_CACHE_HOME").or_else(|| under(".cache")),
        "library" if mac => under("Library"),
        "engine" | "resources" => std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_string_lossy().into_owned())),
        _ => None,
    }?;
    let path = path.replace('\\', "/");
    // No slash at the end, except for the root.
    Some(match path.trim_end_matches('/') {
        "" => "/".to_string(),
        p => p.to_string(),
    })
}

/// A path from a url, with a leading `~` as the home folder.
fn local_path(path: &str) -> PathBuf {
    match path.strip_prefix("~/") {
        Some(rest) => std::env::var_os("HOME")
            .map(|home| PathBuf::from(home).join(rest))
            .unwrap_or_else(|| PathBuf::from(path)),
        None => PathBuf::from(path),
    }
}

/// Read one line a command prints, or `None` if it can't run.
fn command_output(program: &str, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new(program)
        .args(args)
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// `light` or `dark`. macOS keeps the setting in the global defaults, which
/// say `Dark` in dark mode and nothing at all in light mode.
fn appearance() -> Option<String> {
    if cfg!(target_os = "macos") {
        let style = command_output("defaults", &["read", "-g", "AppleInterfaceStyle"])?;
        Some(
            if style.eq_ignore_ascii_case("dark") {
                "dark"
            } else {
                "light"
            }
            .to_string(),
        )
    } else {
        None
    }
}

/// The operating system's version: `15.1` on macOS, the kernel release
/// elsewhere on Unix.
fn system_version() -> Option<String> {
    let text = if cfg!(target_os = "macos") {
        command_output("sw_vers", &["-productVersion"])?
    } else if cfg!(unix) {
        command_output("uname", &["-r"])?
    } else {
        return None;
    };
    (!text.is_empty()).then_some(text)
}

fn print_usage() {
    println!("Usage:");
    println!("  xt               start the prompt");
    println!("  xt run <file>    run a script file, or open a stack file (it gets startup)");
    println!("  xt run <file> <words>");
    println!("                   the words are the script's commandArguments");
    println!("  xt run --allow-shell <file>");
    println!("                   run a script that may use shell commands");
    println!("  xt run --warnings <file>");
    println!("                   also show warnings, such as reading a chunk that");
    println!("                   doesn't exist");
    println!("  --max-user-level N");
    println!("                   with either: the highest user level scripts may use,");
    println!("                   1 (Browsing) to 6 (Advanced, the default)");
}

fn print_help() {
    println!("Try these:");
    println!("  put \"Hello World\"");
    println!("  put 2 + 3 * 4");
    println!("  repeat with i = 1 to 3");
    println!("    put i");
    println!("  end repeat");
    println!("  on greet name");
    println!("    put \"Hello,\" && name");
    println!("  end greet");
    println!("  greet \"World\"");
    println!("  put word 2 of \"alpha beta gamma\"");
    println!("  put the number of words in \"alpha beta gamma\"");
    println!("  put \"X\" into word 2 of s");
    println!("  add 5 to total");
    println!("  put shell(\"uname -m\")");
    println!("  create button \"OK\"");
    println!("  put the name of button 1");
    println!("  create field \"msg\"; put \"hi\" into field \"msg\"");
    println!("  do \"sleep 2; date\" as bash      -- then: put it");
    println!("  put round(2.5) && length(\"hello\")");
    println!("  try");
    println!("    put 1 / 0");
    println!("  catch e");
    println!("    put \"Caught:\" && e");
    println!("  end try");
    println!();
    println!("Separate statements on one line with a semicolon: put 1; put 2");
    println!("A block (if, repeat, on, function) can span several lines.");
    println!("The prompt shows ... until the block is finished.");
    println!();
    println!("Prompt commands:");
    println!("  :load <file> load and run a script (quote paths with spaces)");
    println!("  :vars        show all variables");
    println!("  :objects     show the stacks, cards, and controls");
    println!("  :library     list the standard library's handlers");
    println!("  :warnings    turn warnings on or off (off at the start)");
    println!("  :ast <line>  show how a line is parsed");
    println!("  :help        show this help");
    println!("  :quit        leave (Ctrl-D works too)");
    println!();
    println!("Up and down arrows recall earlier lines. Ctrl-C cancels a line.");
}

/// Print an error. Syntax errors point at the place in the source.
fn report_error(source: &str, err: &XtError, show_line: bool) {
    match (err.line, err.col) {
        (Some(line), Some(col)) => {
            let text = source.lines().nth(line).unwrap_or("");
            eprintln!("  {text}");
            eprintln!("  {}^", " ".repeat(col));
            if show_line {
                eprintln!("Error (line {}): {err}", line + 1);
            } else {
                eprintln!("Error: {err}");
            }
        }
        (Some(line), None) if show_line => {
            let text = source.lines().nth(line).unwrap_or("");
            eprintln!("  {text}");
            eprintln!("Error (line {}): {err}", line + 1);
        }
        _ => eprintln!("Error: {err}"),
    }
}

fn run_file(path: &str, arguments: Vec<String>, allow_shell: bool, warnings: bool, max_level: u8) {
    let mut interp = Interpreter::new();
    // A stack file is opened as the program's first stack, so it hears
    // `startup` (STU-1); anything else is a script.
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Could not read {path}: {e}");
            process::exit(1);
        }
    };
    let source = if xt_stackfile::is_stack(&bytes) {
        interp.start_up();
        // As an xTalk string: it has no escapes, so quotes are joined in.
        let quoted = path.replace('"', "\" & quote & \"");
        format!("open stack \"{quoted}\"")
    } else {
        match String::from_utf8(bytes) {
            Ok(s) => s,
            Err(_) => {
                eprintln!("Could not read {path}: it is neither a script nor a stack");
                process::exit(1);
            }
        }
    };
    register_modules(&mut interp);
    let mut host = StdoutHost {
        speech: Default::default(),
        recorder: Default::default(),
        midi: Default::default(),
        web: Default::default(),
        loads: Default::default(),
        music: Default::default(),
        #[cfg(feature = "databases")]
        databases: Default::default(),
        arguments,
        allow_shell,
        max_level,
        system_colors: None,
        fonts: None,
        utc_offset: None,
        sockets: sockets::Sockets::default(),
        os_error: 0,
        processes: processes::Processes::default(),
        speaker: sound::Speaker::default(),
        screens: screens::Screens::default(),
        warnings,
    };
    if let Err(err) = interp.load(&source) {
        report_error(&source, &err, true);
        process::exit(1);
    }
    if let Err(err) = interp.run_to_end(&mut host) {
        report_error(&source, &err, true);
        process::exit(1);
    }
    // A script that ends with `speak` is heard to the end (TTS-5).
    host.speech.finish();
    host.music.finish();
}

enum ReplLoadError {
    Read { path: String, error: io::Error },
    Script { source: String, error: XtError },
}

fn load_repl_file(
    path: &str,
    interp: &mut Interpreter,
    host: &mut dyn Host,
) -> Result<(), ReplLoadError> {
    let source = fs::read_to_string(path).map_err(|error| ReplLoadError::Read {
        path: path.to_string(),
        error,
    })?;
    interp
        .load(&source)
        .map_err(|error| ReplLoadError::Script {
            source: source.clone(),
            error,
        })?;
    interp
        .run_to_end(host)
        .map_err(|error| ReplLoadError::Script { source, error })
}

fn show_ast(source: &str) {
    match parse_script(source) {
        Ok(script) => println!("{script:#?}"),
        Err(err) => report_error(source, &err, false),
    }
}

/// Where the prompt remembers earlier lines between sessions.
fn history_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home).join(".xt_history"))
}

fn is_load_command(input: &str) -> bool {
    input
        .strip_prefix(":load")
        .is_some_and(|rest| rest.is_empty() || rest.chars().next().is_some_and(char::is_whitespace))
}

fn parse_load_path(command: &str) -> Result<String, &'static str> {
    let rest = command
        .strip_prefix(":load")
        .ok_or("Usage: :load <file> (quote paths containing spaces)")?
        .trim();
    if rest.is_empty() {
        return Err("Usage: :load <file> (quote paths containing spaces)");
    }

    let quote = rest.chars().next().filter(|ch| *ch == '"' || *ch == '\'');
    let path = if let Some(quote) = quote {
        if !rest.ends_with(quote) || rest.len() < quote.len_utf8() * 2 {
            return Err("Use matching quotes around the complete file path.");
        }
        &rest[quote.len_utf8()..rest.len() - quote.len_utf8()]
    } else {
        if rest.chars().any(char::is_whitespace) {
            return Err("Paths containing spaces must be quoted.");
        }
        rest
    };

    if path.is_empty() {
        return Err("The file path cannot be empty.");
    }
    Ok(path.to_string())
}

fn repl(max_level: u8) {
    // The version from Cargo.toml, so it can't fall behind.
    println!(
        "xt {}. Type :help for help, :quit to leave.",
        env!("CARGO_PKG_VERSION")
    );

    let mut interp = Interpreter::new();
    register_modules(&mut interp);
    // At the prompt you are the one typing, so shell commands are allowed.
    let mut host = StdoutHost {
        speech: Default::default(),
        recorder: Default::default(),
        midi: Default::default(),
        web: Default::default(),
        loads: Default::default(),
        music: Default::default(),
        #[cfg(feature = "databases")]
        databases: Default::default(),
        arguments: Vec::new(),
        allow_shell: true,
        max_level,
        system_colors: None,
        fonts: None,
        utc_offset: None,
        sockets: sockets::Sockets::default(),
        os_error: 0,
        processes: processes::Processes::default(),
        speaker: sound::Speaker::default(),
        screens: screens::Screens::default(),
        warnings: false,
    };

    // The line editor gives us the arrow keys: up and down page through
    // earlier lines, left and right move within the line, and so on.
    let mut editor = match DefaultEditor::new() {
        Ok(editor) => editor,
        Err(e) => {
            eprintln!("Could not start the line editor: {e}");
            process::exit(1);
        }
    };
    let history_file = history_path();
    if let Some(path) = &history_file {
        // It is fine if there is no history file yet.
        let _ = editor.load_history(path);
    }

    // Lines of a block that is not finished yet.
    let mut buffer = String::new();

    loop {
        let prompt = if buffer.is_empty() { "> " } else { "... " };
        let line = match editor.readline(prompt) {
            Ok(line) => line,
            Err(ReadlineError::Interrupted) => {
                // Ctrl-C abandons whatever is being typed.
                if !buffer.is_empty() {
                    println!("(cancelled)");
                }
                buffer.clear();
                continue;
            }
            Err(ReadlineError::Eof) => break, // Ctrl-D
            Err(e) => {
                eprintln!("Could not read input: {e}");
                break;
            }
        };
        let input = line.trim_end();
        if !input.trim().is_empty() {
            let _ = editor.add_history_entry(input);
        }

        if buffer.is_empty() {
            let trimmed = input.trim();
            if let Some(rest) = trimmed.strip_prefix(":ast ") {
                show_ast(rest);
                continue;
            }
            if is_load_command(trimmed) {
                match parse_load_path(trimmed) {
                    Ok(path) => match load_repl_file(&path, &mut interp, &mut host) {
                        Ok(()) => {}
                        Err(ReplLoadError::Read { path, error }) => {
                            eprintln!("Could not read {path}: {error}");
                        }
                        Err(ReplLoadError::Script { source, error }) => {
                            report_error(&source, &error, true);
                        }
                    },
                    Err(message) => eprintln!("{message}"),
                }
                continue;
            }
            match trimmed {
                ":quit" | ":q" => break,
                ":help" => {
                    print_help();
                    continue;
                }
                ":objects" => {
                    print!("{}", interp.describe_objects());
                    continue;
                }
                ":library" => {
                    println!("{}", interp.library_handlers().join(", "));
                    println!("native: {}", interp.native_functions().join(", "));
                    continue;
                }
                ":warnings" => {
                    host.warnings = !host.warnings;
                    let state = if host.warnings { "on" } else { "off" };
                    println!("Warnings are {state}.");
                    continue;
                }
                ":vars" => {
                    for (name, value) in interp.variables() {
                        println!("{name} = {value}");
                    }
                    continue;
                }
                _ => {}
            }
        }

        if !buffer.is_empty() {
            buffer.push('\n');
        }
        buffer.push_str(input);
        if buffer.trim().is_empty() {
            buffer.clear();
            continue;
        }

        if let Err(err) = interp.load(&buffer) {
            if err.incomplete {
                continue; // ask for more lines
            }
            report_error(&buffer, &err, false);
            buffer.clear();
            continue;
        }
        if let Err(err) = interp.run_to_end(&mut host) {
            report_error(&buffer, &err, false);
        }
        buffer.clear();
    }

    if let Some(path) = &history_file {
        let _ = editor.save_history(path);
    }
}

/// Take `--max-user-level N` or `--max-user-level=N` out of the arguments:
/// the highest user level, 1 to 6 (6 when not given).
fn take_max_level(args: &mut Vec<String>) -> Result<u8, String> {
    let Some(at) = args.iter().position(|a| a.starts_with("--max-user-level")) else {
        return Ok(6);
    };
    let flag = args.remove(at);
    let value = match flag.split_once('=') {
        Some((_, v)) => v.to_string(),
        None if at < args.len() => args.remove(at),
        None => String::new(),
    };
    value
        .parse::<u8>()
        .ok()
        .filter(|n| (1..=6).contains(n))
        .ok_or_else(|| format!("--max-user-level needs a level from 1 to 6, not \"{value}\""))
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // `--max-user-level N` (or `=N`): an educator's ceiling (ULV-2).
    let max_level = match take_max_level(&mut args) {
        Ok(level) => level,
        Err(message) => {
            eprintln!("{message}");
            process::exit(2);
        }
    };
    match args.first().map(String::as_str) {
        None => repl(max_level),
        Some("run") => {
            let allow_shell = args.iter().any(|a| a == "--allow-shell");
            let warnings = args.iter().any(|a| a == "--warnings");
            // The file is the first word that isn't an option; what follows
            // it is the script's, for `the commandArguments` (SYS-9).
            let own = |a: &String| a == "--allow-shell" || a == "--warnings";
            let at = (1..args.len()).find(|&i| !args[i].starts_with("--"));
            match at {
                Some(at) => {
                    let rest = args.split_off(at + 1);
                    let rest = rest.into_iter().filter(|a| !own(a)).collect();
                    run_file(&args[at], rest, allow_shell, warnings, max_level)
                }
                None => {
                    print_usage();
                    process::exit(2);
                }
            }
        }
        Some("help") | Some("--help") | Some("-h") => print_usage(),
        Some(other) => {
            eprintln!("Unknown command '{other}'.");
            print_usage();
            process::exit(2);
        }
    }
}

/// One line of `the detailed files` (FLD-3) from what the system knows.
fn file_info(name: String, meta: &fs::Metadata) -> xt_core::FileInfo {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = |t: std::io::Result<SystemTime>| {
        t.ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
    };
    #[cfg(unix)]
    let (owner, group, permissions) = {
        use std::os::unix::fs::MetadataExt;
        (Some(meta.uid()), Some(meta.gid()), Some(meta.mode()))
    };
    #[cfg(not(unix))]
    let (owner, group, permissions) = (None, None, None);
    xt_core::FileInfo {
        name,
        size: (!meta.is_dir()).then_some(meta.len()),
        created: secs(meta.created()),
        modified: secs(meta.modified()),
        accessed: secs(meta.accessed()),
        owner,
        group,
        permissions,
        ..Default::default()
    }
}

/// The native standard-library modules (LIB-6) this build of `xt` has.
fn register_modules(interp: &mut Interpreter) {
    // HCI-2: the icons HyperCard stacks expect, so one opened and saved
    // here has them.
    interp
        .add_pictures(include_str!("../../../web/pictures/hypercard.tsv"))
        .expect("the icons that come with the program are read by a test");
    xt_compress::register(interp);
    xt_image::register(interp);
    xt_xml::register(interp);
    xt_midi::register(interp);
    xt_speech::register(interp);
    xt_record::register(interp);
    xt_midi_ports::register(interp);
    #[cfg(feature = "databases")]
    xt_database::register(interp);
    // OUT-5: text outlines are an add-in a build may leave out (the
    // `outlines` feature); without it, `textOutlines` says so.
    #[cfg(feature = "outlines")]
    xt_outline::register(interp);
    #[cfg(not(feature = "outlines"))]
    interp.register_native("xtTextOutlines", |_| {
        Err(xt_core::XtError::new(
            "textOutlines: this program was built without text outlines (the outlines module)",
        ))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_TEMP_FILE: AtomicUsize = AtomicUsize::new(0);

    fn temp_script_path() -> PathBuf {
        let id = NEXT_TEMP_FILE.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("xt repl load {} {id}.xt", process::id()))
    }

    /// URL-12, URL-13, URL-17 with the real curl and a small web server here.
    // Run it with: cargo test -p xt-cli -- --ignored on_this_machine
    #[test]
    #[ignore = "uses the network (this machine only); CI runs it"]
    fn curl_and_a_web_server_on_this_machine() {
        use std::io::{BufRead, BufReader, Read, Write};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in server.incoming() {
                let mut stream = BufReader::new(stream.unwrap());
                let (mut first, mut length, mut key) = (String::new(), 0, String::new());
                stream.read_line(&mut first).unwrap();
                loop {
                    let mut line = String::new();
                    stream.read_line(&mut line).unwrap();
                    let line = line.trim().to_lowercase();
                    if line.is_empty() {
                        break;
                    }
                    if let Some(n) = line.strip_prefix("content-length:") {
                        length = n.trim().parse().unwrap();
                    }
                    if let Some(k) = line.strip_prefix("x-key:") {
                        key = k.trim().to_string();
                    }
                }
                let mut data = vec![0; length];
                stream.read_exact(&mut data).unwrap();
                let first = first.trim().trim_end_matches(" HTTP/1.1").to_string();
                let status = match first.as_str() {
                    "GET /old" => "302 Found\r\nLocation: /new",
                    "GET /none" => "404 Not Found",
                    _ => "200 OK",
                };
                let body = format!("{first}|{key}|{}", String::from_utf8_lossy(&data));
                write!(
                    stream.get_mut(),
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        let script = r#"put "http://127.0.0.1:PORT" into tSite
on check pWhat
  global gSeen
  if the result is empty then put pWhat into tLine else put "[" & pWhat & "]" && the result into tLine
  put tLine & return after gSeen
end check
global gSeen
get url (tSite & "/a b")
check it
get url (tSite & "/old")
check it
get url (tSite & "/none")
check it
set the httpHeaders to "X-Key: k1"
post "a=1&b=2" to url (tSite & "/form")
check it
put "file" into url (tSite & "/up")
check "put"
delete url (tSite & "/up")
check "deleted"
get url "http://127.0.0.1:1/"
put the result begins with "error " into tClosed
load url (tSite & "/behind")
wait until the URLStatus of (tSite & "/behind") is not "requested" with messages
wait until the URLStatus of (tSite & "/behind") is among the items of "cached,error" with messages
put url (tSite & "/behind") && the URLStatus of (tSite & "/behind") into tLoaded"#;
        let script = script.replace("PORT", &port.to_string());
        let mut interp = Interpreter::new();
        interp.run_source(&script, &mut test_host()).unwrap();
        let seen = interp.variables();
        let value = |name: &str| {
            let found = seen.iter().find(|(n, _)| n.eq_ignore_ascii_case(name));
            found.map(|(_, v)| v.to_string()).unwrap_or_default()
        };
        assert_eq!(
            value("gSeen"),
            "GET /a%20b||\nGET /new||\n[] error 404 Not Found\nPOST /form|k1|a=1&b=2\nput\ndeleted\n"
        );
        assert_eq!(value("tClosed"), "true");
        assert_eq!(value("tLoaded"), "GET /behind|k1| cached");
    }

    fn test_host() -> StdoutHost {
        StdoutHost {
            speech: Default::default(),
            recorder: Default::default(),
            midi: Default::default(),
            web: Default::default(),
            loads: Default::default(),
            music: Default::default(),
            #[cfg(feature = "databases")]
            databases: Default::default(),
            arguments: Vec::new(),
            allow_shell: false,
            max_level: 6,
            system_colors: None,
            fonts: None,
            utc_offset: None,
            sockets: sockets::Sockets::default(),
            os_error: 0,
            processes: processes::Processes::default(),
            speaker: sound::Speaker::default(),
            screens: screens::Screens::default(),
            warnings: false,
        }
    }

    #[test]
    fn a_failed_file_request_keeps_the_systems_error_number() {
        // SYS-1: "not found" is 2 both as errno and as GetLastError.
        let mut host = test_host();
        let missing = std::env::temp_dir().join(format!("xt no such file {}", process::id()));
        let missing = missing.to_string_lossy().replace('\\', "/");
        assert!(matches!(
            host.delete_path(&missing, false),
            Pending::Ready(Err(_))
        ));
        assert_eq!(host.sys_error(), 2);
        let folder = std::env::temp_dir().to_string_lossy().replace('\\', "/");
        assert!(matches!(
            host.path_exists(&folder, true),
            Pending::Ready(true)
        ));
        assert!(matches!(
            host.create_folder(&folder),
            Pending::Ready(Ok(()))
        ));
        assert_eq!(host.sys_error(), 0);
    }

    /// examples/painting.xt runs headlessly and saves its picture
    /// (PNT-29, maintainer 2026-12-23), here in a temporary folder.
    #[test]
    fn the_painting_example_runs_and_saves_a_picture() {
        let folder = std::env::temp_dir().join(format!("xt painting {}", process::id()));
        std::fs::create_dir_all(&folder).expect("a temporary folder");
        let example = include_str!("../../../examples/painting.xt");
        let folder_text = folder.to_string_lossy().replace('\\', "/");
        let source = format!("set the defaultFolder to \"{folder_text}\"\n{example}");
        let mut interp = Interpreter::new();
        register_modules(&mut interp);
        let mut host = test_host();
        interp
            .run_source(&source, &mut host)
            .expect("the example runs");
        let png = std::fs::read(folder.join("painting.png")).expect("painting.png saved");
        assert!(png.starts_with(b"\x89PNG"));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn load_command_requires_quoted_paths_with_spaces() {
        assert!(is_load_command(":load"));
        assert!(is_load_command(":load \"a path.xt\""));
        assert!(!is_load_command(":loader file.xt"));
        assert_eq!(
            parse_load_path(":load \"a path.xt\"").as_deref(),
            Ok("a path.xt")
        );
        assert_eq!(
            parse_load_path(":load 'a path.xt'").as_deref(),
            Ok("a path.xt")
        );
        assert_eq!(
            parse_load_path(":load a path.xt"),
            Err("Paths containing spaces must be quoted.")
        );
    }

    /// OUT-5: text outlines are an add-in. With the `outlines` feature the
    /// native function is there (here it only refuses bytes that aren't a
    /// font); without it, the error says the program was built without it.
    #[test]
    fn text_outlines_say_when_they_are_left_out() {
        let mut interp = Interpreter::new();
        let mut host = test_host();
        register_modules(&mut interp);
        interp
            .load("try\n  get xtTextOutlines(\"A\", \"not a font\", 12)\ncatch tErr\n  put tErr into status\nend try\n")
            .unwrap();
        interp.run_to_end(&mut host).unwrap();
        let said = interp.variable("status").unwrap().text().to_string();
        let left_out = said.contains("built without text outlines");
        assert_eq!(left_out, !cfg!(feature = "outlines"), "{said}");
    }

    #[test]
    fn loaded_script_runs_in_the_existing_interpreter() {
        let path = temp_script_path();
        fs::write(
            &path,
            "on greet pName\n  global greeting\n  put pName into greeting\nend greet\nput \"loaded\" into status\n",
        )
        .unwrap();
        let mut interp = Interpreter::new();
        let mut host = test_host();

        let command = format!(":load \"{}\"", path.display());
        let parsed_path = parse_load_path(&command).unwrap();
        let loaded = load_repl_file(&parsed_path, &mut interp, &mut host);
        let _ = fs::remove_file(&path);
        assert!(loaded.is_ok());
        assert_eq!(interp.variable("status").unwrap().text(), "loaded");

        interp.load("greet \"Ada\"").unwrap();
        interp.run_to_end(&mut host).unwrap();
        assert_eq!(interp.variable("greeting").unwrap().text(), "Ada");
    }

    /// Real processes and files (STR-1 to STR-6): a process's output read
    /// at once and in the background, and a file written and read back.
    #[cfg(unix)]
    #[test]
    fn processes_and_files_work_for_real() {
        let path = temp_script_path().with_extension("txt");
        let mut interp = Interpreter::new();
        let mut host = test_host();
        host.allow_shell = true;
        interp
            .load(&format!(
                r#"
global gLines
on gotLine pName, pData
  global gLines
  put pData after gLines
end gotLine
put "{path}" into tPath
open file tPath for write
write "b" & return & "a" & return to file tPath
close file tPath
put "sort '" & tPath & "'" into tCommand
open process tCommand for read
read from process tCommand until eof
put it into tSorted
put the result into tEnd
close process tCommand
open process "echo later" for read
read from process "echo later" for 1 line with message "gotLine"
"#,
                path = path.display()
            ))
            .unwrap();
        interp.run_to_end(&mut host).unwrap();
        let _ = fs::remove_file(&path);
        assert_eq!(interp.variable("tSorted").unwrap().text(), "a\nb\n");
        assert_eq!(interp.variable("tEnd").unwrap().text(), "eof");
        assert_eq!(interp.variable("gLines").unwrap().text(), "later\n");
    }

    /// STR-8: a process opened `with callback` sends its output as it
    /// arrives, with no read, and "eof" last.
    #[cfg(unix)]
    #[test]
    fn a_process_streams_to_its_callback() {
        let mut interp = Interpreter::new();
        let mut host = test_host();
        host.allow_shell = true;
        interp
            .load(
                r#"
global gGot, gEnd
on gotOutput pName, pData, pEnd
  global gGot, gEnd
  put pData after gGot
  if pEnd is "eof" then put pName into gEnd
end gotOutput
open process "printf one; sleep 0.1; printf two" for binary read with callback "gotOutput"
"#,
            )
            .unwrap();
        interp.run_to_end(&mut host).unwrap();
        assert_eq!(interp.variable("gGot").unwrap().text(), "onetwo");
        assert_eq!(
            interp.variable("gEnd").unwrap().text(),
            "printf one; sleep 0.1; printf two"
        );
    }
}
