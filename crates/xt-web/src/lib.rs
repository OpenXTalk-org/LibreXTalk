//! Web addresses through the system's own `curl` (URL-12 to URL-16;
//! maintainer, 2026-12-31). macOS and Windows 10 or later come with it, and
//! most Linux systems have it, so libreXTalk needs no network library of its
//! own, and uses the system's certificates and proxies.
//!
//! It is started directly, never through a shell, so nothing in an address
//! can be taken for a command, and a script needs no permission for shell
//! commands, only the one for web addresses.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use xt_core::foreign::ForeignCall;
use xt_core::web::{WebNews, WebReply, WebRequest, REQUEST};
use xt_core::{Value, XtError};

pub use xt_core::web::LIBRARY;

/// Which curl to run.
#[derive(Debug, Clone)]
pub struct Web {
    program: OsString,
}

impl Default for Web {
    fn default() -> Self {
        Web {
            program: "curl".into(),
        }
    }
}

impl Web {
    /// Another program that understands curl's settings, as the tests use.
    pub fn with_program(program: impl Into<OsString>) -> Self {
        Web {
            program: program.into(),
        }
    }

    pub fn call(&self, call: &ForeignCall) -> Result<Value, XtError> {
        self.answer(call.name, &call.args)
    }

    /// A call that came from the engine as a line of text (FGN-4).
    pub fn call_by_wire(&self, name: &str, args: &str) -> Result<String, XtError> {
        let args = xt_core::foreign::from_wire(args)?;
        Ok(xt_core::foreign::answer_to_wire(&self.answer(name, &args)))
    }

    fn answer(&self, name: &str, args: &[Value]) -> Result<Value, XtError> {
        if name != REQUEST {
            return Err(XtError::new(format!("The web library has no {name}")));
        }
        Ok(self.request(&WebRequest::from_args(args)?).to_value())
    }

    /// Do one request, and wait for it. Whatever goes wrong is the reply's
    /// problem, as scripts look for it in `the result`.
    pub fn request(&self, request: &WebRequest) -> WebReply {
        self.follow(request, &Running::default(), &mut |_, _| {})
    }

    /// The same, telling how much has come as it comes; `running` can stop it.
    pub fn follow(
        &self,
        request: &WebRequest,
        running: &Running,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> WebReply {
        self.run(request, running, progress)
            .unwrap_or_else(|problem| WebReply {
                problem,
                ..WebReply::default()
            })
    }

    /// Just what an address holds.
    pub fn get(&self, url: &str) -> Result<Vec<u8>, XtError> {
        let reply = self.request(&WebRequest {
            method: "GET".to_string(),
            url: url.to_string(),
            headers: String::new(),
            data: Vec::new(),
            timeout: 10_000,
            file: String::new(),
        });
        match reply.problem.as_str() {
            "" => Ok(reply.body),
            problem => Err(XtError::new(format!("Can't read \"{url}\": {problem}"))),
        }
    }

    fn run(
        &self,
        request: &WebRequest,
        running: &Running,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<WebReply, String> {
        let said = |e: std::io::Error| e.to_string();
        let folder = PrivateFolder::new().map_err(said)?;
        let headers = folder.0.join("headers");
        let mut body = folder.0.join("body");
        if sends_data(request) {
            if request.file.is_empty() {
                fs::write(&body, &request.data).map_err(said)?;
            } else {
                body = PathBuf::from(&request.file);
                fs::metadata(&body).map_err(|e| format!("{}: {e}", body.display()))?;
            }
        }
        let mut command = Command::new(&self.program);
        // `-q`, which must be first: not the person's own ~/.curlrc, which
        // could change what comes back. The rest is read from standard
        // input, as every user of the computer can see a program's
        // arguments, and an address can have a password in it.
        command.args(["-q", "--config", "-"]);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command.spawn().map_err(|e| match e.kind() {
            ErrorKind::NotFound => {
                "curl isn't installed: web addresses need it (see https://curl.se)".to_string()
            }
            _ => format!("curl can't be started: {e}"),
        })?;
        if let Some(mut input) = child.stdin.take() {
            // If curl ended early, what it says is the better message.
            let _ = input.write_all(settings(request, &headers, &body).as_bytes());
        }
        let (output, errors) = (child.stdout.take(), child.stderr.take());
        running.set(child);
        // URL-19: into the file as it comes, so a large one needs no memory.
        // It gets its name only when all is here, so a failed download
        // doesn't cost the file that was there.
        let saves = !sends_data(request) && !request.file.is_empty();
        let partly = PathBuf::from(format!("{}.download", request.file));
        let mut sink = if saves {
            let file = fs::File::create(&partly);
            Sink::File(file.map_err(|e| {
                running.stop();
                format!("{}: {e}", partly.display())
            })?)
        } else {
            Sink::Memory(Vec::new())
        };
        let came = copy(output, &mut sink, &headers, progress);
        let mut words = String::new();
        if let Some(mut errors) = errors {
            // What can't be read is only part of a message.
            let _ = errors.read_to_string(&mut words);
        }
        let status = running.wait().map_err(said)?;
        let headers = fs::read(&headers).unwrap_or_default();
        let headers = last_headers(&String::from_utf8_lossy(&headers));
        let mut problem = match came {
            Err(e) => e.to_string(),
            Ok(()) if status.success() => refusal(&headers),
            Ok(()) => curl_problem(&words, status.code()),
        };
        let body = match sink {
            Sink::Memory(bytes) => bytes,
            Sink::File(file) => {
                drop(file); // Windows can't rename an open file
                if problem.is_empty() {
                    if let Err(e) = fs::rename(&partly, &request.file) {
                        problem = format!("{}: {e}", request.file);
                    }
                }
                if !problem.is_empty() {
                    // Left over is only what has just been made here.
                    let _ = fs::remove_file(&partly);
                }
                Vec::new()
            }
        };
        Ok(WebReply {
            problem,
            headers,
            body,
        })
    }
}

/// Where what comes is put.
enum Sink {
    Memory(Vec<u8>),
    File(fs::File),
}

fn copy(
    from: Option<impl Read>,
    sink: &mut Sink,
    headers: &Path,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> std::io::Result<()> {
    let Some(mut from) = from else {
        return Ok(());
    };
    let mut piece = vec![0; 64 * 1024];
    let (mut got, mut total) = (0, None);
    let mut told: Option<Instant> = None;
    loop {
        let count = match from.read(&mut piece) {
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            read => read?,
        };
        if count == 0 {
            return Ok(());
        }
        match sink {
            Sink::Memory(bytes) => bytes.extend_from_slice(&piece[..count]),
            Sink::File(file) => file.write_all(&piece[..count])?,
        }
        if got == 0 {
            // The headers are all here before the first of the rest.
            let headers = fs::read(headers).unwrap_or_default();
            total = length(&last_headers(&String::from_utf8_lossy(&headers)));
        }
        got += count as u64;
        // Often enough to look smooth, without a flood of messages.
        if told.is_none_or(|t| t.elapsed() >= Duration::from_millis(100)) {
            told = Some(Instant::now());
            progress(got, total);
        }
    }
}

/// The reply's `Content-Length`.
fn length(headers: &str) -> Option<u64> {
    headers.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        let found = name.trim().eq_ignore_ascii_case("content-length");
        found.then(|| value.trim().parse().ok()).flatten()
    })
}

/// The curl of a request, where another thread can stop it. It may be
/// stopped before it has started.
#[derive(Debug, Default, Clone)]
pub struct Running(Arc<Mutex<(Option<Child>, bool)>>);

impl Running {
    fn set(&self, mut child: Child) {
        // A lock is "poisoned" when a thread failed while it had it; what it
        // guards is still good to use.
        let mut slot = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.1 {
            let _ = child.kill();
        }
        slot.0 = Some(child);
    }

    pub fn stop(&self) {
        let mut slot = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        slot.1 = true;
        if let Some(child) = &mut slot.0 {
            // It may have ended just now, which is as good.
            let _ = child.kill();
        }
    }

    /// Wait for its end. Its output has ended already, so this is short.
    fn wait(&self) -> std::io::Result<std::process::ExitStatus> {
        let mut slot = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match &mut slot.0 {
            Some(child) => child.wait(),
            None => Err(ErrorKind::NotFound.into()),
        }
    }
}

/// Requests in the background (URL-17), each with a thread of its own.
#[derive(Debug)]
pub struct Background {
    web: Web,
    running: HashMap<u64, Running>,
    sender: Sender<(u64, WebNews)>,
    news: Receiver<(u64, WebNews)>,
}

impl Default for Background {
    fn default() -> Self {
        Background::new(Web::default())
    }
}

impl Background {
    pub fn new(web: Web) -> Self {
        let (sender, news) = channel();
        Background {
            web,
            running: HashMap::new(),
            sender,
            news,
        }
    }

    pub fn start(&mut self, id: u64, request: &WebRequest) {
        let running = Running::default();
        self.running.insert(id, running.clone());
        let (web, request, sender) = (self.web.clone(), request.clone(), self.sender.clone());
        thread::spawn(move || {
            // Nobody listens any more once the program is ending.
            let reply = web.follow(&request, &running, &mut |got, total| {
                let _ = sender.send((id, WebNews::Loading { got, total }));
            });
            let _ = sender.send((id, WebNews::Done(reply)));
        });
    }

    pub fn stop(&mut self, id: u64) {
        if let Some(running) = self.running.remove(&id) {
            running.stop();
        }
    }

    /// What has happened since this was last asked. Of several pieces that
    /// came meanwhile, only the newest count is told.
    pub fn poll(&mut self) -> Vec<(u64, WebNews)> {
        let mut list: Vec<(u64, WebNews)> = Vec::new();
        for (id, news) in self.news.try_iter() {
            if !self.running.contains_key(&id) {
                continue; // stopped
            }
            if matches!(news, WebNews::Done(_)) {
                self.running.remove(&id);
            }
            list.retain(|(other, old)| *other != id || matches!(old, WebNews::Done(_)));
            list.push((id, news));
        }
        list
    }

    pub fn is_busy(&self) -> bool {
        !self.running.is_empty()
    }
}

impl Drop for Background {
    /// The program ends: so do its curls.
    fn drop(&mut self) {
        for running in self.running.values() {
            running.stop();
        }
    }
}

fn sends_data(request: &WebRequest) -> bool {
    matches!(request.method.as_str(), "POST" | "PUT")
}

/// What to do, in the form of curl's settings file.
fn settings(request: &WebRequest, headers: &Path, body: &Path) -> String {
    let mut lines = vec![
        "silent".to_string(),
        "show-error".to_string(),
        // `[` and `{` in an address are themselves, not curl's patterns.
        "globoff".to_string(),
        // Never `file:` or the like, also when a site sends us elsewhere.
        setting("proto", "=http,https,ftp,ftps"),
        setting("proto-redir", "=http,https"),
        setting("max-redirs", "10"),
        setting(
            "connect-timeout",
            &format!("{:.3}", request.timeout.max(1) as f64 / 1000.0),
        ),
        setting("dump-header", &headers.to_string_lossy()),
        // The Dictionary: a space in an address is sent as %20.
        setting("url", &request.url.trim().replace(' ', "%20")),
    ];
    match request.method.as_str() {
        "POST" => lines.push(setting("data-binary", &format!("@{}", body.display()))),
        "PUT" => lines.push(setting("upload-file", &body.to_string_lossy())),
        "GET" => {}
        other => lines.push(setting("request", other)),
    }
    if request.method == "GET" || request.method == "POST" {
        lines.push("location".to_string());
    }
    for header in request.headers.lines().map(str::trim) {
        // `@name` would be a file of headers to curl.
        if header.contains(':') && !header.starts_with('@') {
            lines.push(setting("header", header));
        }
    }
    lines.join("\n") + "\n"
}

/// A setting with a value, in quotes: inside them only `\` and `"` are
/// special, and a line can't end.
fn setting(name: &str, value: &str) -> String {
    let mut quoted = String::new();
    for c in value.chars() {
        match c {
            '\\' | '"' => quoted.extend(['\\', c]),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\0' => {}
            c => quoted.push(c),
        }
    }
    format!("{name} = \"{quoted}\"")
}

/// The headers of the last reply: before it may come those of the sites that
/// sent us on, and "100 Continue".
fn last_headers(all: &str) -> String {
    let text = all.replace("\r\n", "\n");
    let blocks = text.split("\n\n").map(str::trim);
    blocks
        .filter(|b| !b.is_empty())
        .last()
        .unwrap_or("")
        .to_string()
}

/// `404 Not Found`, when a web server answers that it can't. FTP replies have
/// no such line, as curl itself fails for those.
fn refusal(headers: &str) -> String {
    let status = headers.lines().next().unwrap_or("");
    let Some((version, rest)) = status.split_once(' ') else {
        return String::new();
    };
    let code: u16 = rest
        .split(' ')
        .next()
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    if !version.starts_with("HTTP/") || code < 400 {
        return String::new();
    }
    rest.trim().to_string()
}

/// `curl: (6) Could not resolve host: x`, without curl's own part.
fn curl_problem(words: &str, code: Option<i32>) -> String {
    let line = words.lines().find(|l| l.starts_with("curl: "));
    let line = line.unwrap_or("").trim_start_matches("curl: ");
    let plain = line.split_once(") ").map_or(line, |(_, rest)| rest).trim();
    match (plain, code) {
        ("", Some(code)) => format!("curl ended with {code}"),
        ("", None) => "curl was stopped".to_string(),
        (plain, _) => plain.to_string(),
    }
}

/// A folder only this user can look into, gone when it is no longer needed.
struct PrivateFolder(PathBuf);

impl PrivateFolder {
    fn new() -> std::io::Result<PrivateFolder> {
        static COUNT: AtomicU64 = AtomicU64::new(0);
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        loop {
            let count = COUNT.fetch_add(1, Ordering::Relaxed);
            let name = format!("librextalk web {} {count}", std::process::id());
            let path = std::env::temp_dir().join(name);
            // `create` fails if something is there already, put there by
            // an earlier run or by someone else: take the next name.
            match builder.create(&path) {
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
                made => return made.map(|()| PrivateFolder(path)),
            }
        }
    }
}

impl Drop for PrivateFolder {
    fn drop(&mut self) {
        // Nothing more can be done if it stays; the system cleans up there.
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests;
