//! Web addresses through the system's own `curl` (URL-12 to URL-16;
//! maintainer, 2026-12-31). macOS and Windows 10 or later come with it, and
//! most Linux systems have it, so libreXTalk needs no network library of its
//! own, and uses the system's certificates and proxies.
//!
//! It is started directly, never through a shell, so nothing in an address
//! can be taken for a command, and a script needs no permission for shell
//! commands, only the one for web addresses.

use std::ffi::OsString;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use xt_core::foreign::ForeignCall;
use xt_core::web::{WebReply, WebRequest, REQUEST};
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
        self.run(request).unwrap_or_else(|problem| WebReply {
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
        });
        match reply.problem.as_str() {
            "" => Ok(reply.body),
            problem => Err(XtError::new(format!("Can't read \"{url}\": {problem}"))),
        }
    }

    fn run(&self, request: &WebRequest) -> Result<WebReply, String> {
        let said = |e: std::io::Error| e.to_string();
        let folder = PrivateFolder::new().map_err(said)?;
        let headers = folder.0.join("headers");
        let body = folder.0.join("body");
        if sends_data(request) {
            fs::write(&body, &request.data).map_err(said)?;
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
        let done = child.wait_with_output().map_err(said)?;
        let headers = fs::read(&headers).unwrap_or_default();
        let headers = last_headers(&String::from_utf8_lossy(&headers));
        let problem = if done.status.success() {
            refusal(&headers)
        } else {
            let words = String::from_utf8_lossy(&done.stderr);
            curl_problem(&words, done.status.code())
        };
        Ok(WebReply {
            problem,
            headers,
            body: done.stdout,
        })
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
