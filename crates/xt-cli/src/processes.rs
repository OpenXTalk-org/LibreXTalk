//! Processes, `launch`, and standard input and output for `xt` (STR-3 to
//! STR-6), through Rust's standard library, with no other dependency.
//!
//! `open process` runs its command line through the system's shell (`sh
//! -c`, or `cmd /C` on Windows), with pipes for what it was opened for. A
//! thread per process reads its output as it comes and passes it here
//! through a channel. A read without a message waits for its data, as in
//! LiveCode; a read `with message` goes on in the background and becomes a
//! `HostEvent` the engine sends with the process's name and the data.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

use xt_core::{
    take_amount, HostEvent, LaunchKind, OpenMode, ProcessCall, ProcessRequest, ReadAmount,
    StreamReply, Value, XtError,
};

/// What the reader threads report: the process's serial number, so a
/// thread left from an earlier process of the same name is ignored.
enum Output {
    Data(u64, Vec<u8>),
    Ended(u64),
}

struct Proc {
    serial: u64,
    child: Child,
    stdin: Option<ChildStdin>,
    /// Opened for reading: its output comes through the channel.
    reads: bool,
    /// What has arrived and no read has taken yet.
    buffer: Vec<u8>,
    /// Its output has ended.
    ended: bool,
    /// STR-8: opened `with callback`: the object and handler its output is
    /// sent to as it arrives, and whether the last message (its end) went.
    stream: Option<(String, String)>,
    told_end: bool,
}

/// A `read ... with message` waiting for its data.
struct WaitingRead {
    name: String,
    amount: ReadAmount,
    owner: String,
    message: String,
}

pub struct Processes {
    procs: HashMap<String, Proc>,
    next_serial: u64,
    waiting: Vec<WaitingRead>,
    ready: Vec<HostEvent>,
    tx: Sender<Output>,
    rx: Receiver<Output>,
    stdin_buffer: Vec<u8>,
    stdin_ended: bool,
    /// What scripts changed of the environment (ENV-2).
    pub environment: xt_core::Environment,
}

impl Default for Processes {
    fn default() -> Self {
        let (tx, rx) = channel();
        Processes {
            procs: HashMap::new(),
            next_serial: 1,
            waiting: Vec::new(),
            ready: Vec::new(),
            tx,
            rx,
            stdin_buffer: Vec::new(),
            stdin_ended: false,
            environment: Default::default(),
        }
    }
}

/// The system's shell, to run a command line.
fn shell_command(line: &str) -> Command {
    if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(line);
        c
    } else {
        let mut c = Command::new("sh");
        c.arg("-c").arg(line);
        c
    }
}

/// Start a program with nothing connected, and let it go on by itself.
fn detached(mut command: Command) -> Result<(), XtError> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| XtError::new(format!("Can't start it: {e}")))?;
    // Wait for it on a thread of its own, so it leaves no zombie behind.
    thread::spawn(move || child.wait());
    Ok(())
}

impl Processes {
    pub fn call(&mut self, call: ProcessCall) -> Result<StreamReply, XtError> {
        let ProcessCall {
            request,
            owner,
            callback,
        } = call;
        match request {
            ProcessRequest::Open { name, mode } => {
                self.open(name, mode, callback.map(|message| (owner, message)))
            }
            ProcessRequest::Read { name, amount } => match callback {
                Some(message) => {
                    if !self.proc(&name)?.reads {
                        return Err(XtError::new("Process is not open for read"));
                    }
                    self.waiting.push(WaitingRead {
                        name,
                        amount,
                        owner,
                        message,
                    });
                    Ok(StreamReply::default())
                }
                None => self.read(&name, &amount),
            },
            ProcessRequest::Write { name, data } => {
                let stdin = self
                    .proc(&name)?
                    .stdin
                    .as_mut()
                    .ok_or_else(|| XtError::new("Process is not open for write"))?;
                stdin
                    .write_all(&data)
                    .and_then(|()| stdin.flush())
                    .map_err(|e| XtError::new(format!("Can't write to the process: {e}")))?;
                Ok(StreamReply::default())
            }
            ProcessRequest::Close { name } => {
                let mut p = self
                    .procs
                    .remove(&name)
                    .ok_or_else(|| XtError::new("Process is not open"))?;
                // Closing its input tells it no more is coming; it may go
                // on running, and a thread waits for it to end.
                drop(p.stdin.take());
                thread::spawn(move || p.child.wait());
                self.waiting.retain(|w| w.name != name);
                Ok(StreamReply::default())
            }
            ProcessRequest::Kill { name, signal } => {
                let p = self.proc(&name)?;
                if cfg!(windows) {
                    p.child
                        .kill()
                        .map_err(|e| XtError::new(format!("Can't stop the process: {e}")))?;
                } else {
                    // `kill -9` or `kill -TERM`: the signal is a number or
                    // a name, nothing else.
                    let signal = signal.trim().trim_start_matches("SIG").to_string();
                    if signal.is_empty() || !signal.chars().all(|c| c.is_ascii_alphanumeric()) {
                        return Err(XtError::new(format!("\"{signal}\" isn't a signal")));
                    }
                    let status = Command::new("kill")
                        .arg(format!("-{signal}"))
                        .arg(p.child.id().to_string())
                        .status()
                        .map_err(|e| XtError::new(format!("Can't stop the process: {e}")))?;
                    if !status.success() {
                        return Err(XtError::new("Can't stop the process"));
                    }
                }
                Ok(StreamReply::default())
            }
            ProcessRequest::Launch { what, kind, with } => {
                launch(&what, kind, with.as_deref(), &self.environment)?;
                Ok(StreamReply::default())
            }
            ProcessRequest::List => {
                // In the order they were opened, as OpenXTalk lists them
                // (observed 2026-12-25); before, sorted by name.
                let mut procs: Vec<(&String, &Proc)> = self.procs.iter().collect();
                procs.sort_unstable_by_key(|(_, p)| p.serial);
                let names: Vec<&str> = procs.iter().map(|(name, _)| name.as_str()).collect();
                Ok(StreamReply {
                    data: names.join("\n").into_bytes(),
                    eof: false,
                })
            }
            // SYS-8: the same order as the names; 0 for one that has ended.
            ProcessRequest::ListIds => {
                let mut procs: Vec<(&String, &mut Proc)> = self.procs.iter_mut().collect();
                procs.sort_unstable_by_key(|(_, p)| p.serial);
                let ids: Vec<String> = procs
                    .into_iter()
                    .map(|(_, p)| match p.child.try_wait() {
                        Ok(None) => p.child.id().to_string(),
                        _ => "0".to_string(),
                    })
                    .collect();
                Ok(StreamReply {
                    data: ids.join("\n").into_bytes(),
                    eof: false,
                })
            }
            ProcessRequest::ReadStdin { amount } => {
                let reply = self.read_stdin(&amount)?;
                if let Some(message) = callback {
                    // Standard input is read now; the message comes next.
                    self.ready.push(HostEvent {
                        target: owner,
                        message,
                        args: vec![Value::from("stdin"), Value::from(reply.data)],
                    });
                    return Ok(StreamReply::default());
                }
                Ok(reply)
            }
            ProcessRequest::WriteStd { data, error } => {
                let done = if error {
                    let mut e = std::io::stderr();
                    e.write_all(&data).and_then(|()| e.flush())
                } else {
                    let mut o = std::io::stdout();
                    o.write_all(&data).and_then(|()| o.flush())
                };
                done.map_err(|e| XtError::new(format!("Can't write: {e}")))?;
                Ok(StreamReply::default())
            }
        }
    }

    fn proc(&mut self, name: &str) -> Result<&mut Proc, XtError> {
        self.procs
            .get_mut(name)
            .ok_or_else(|| XtError::new("Process is not open"))
    }

    fn open(
        &mut self,
        name: String,
        mode: OpenMode,
        stream: Option<(String, String)>,
    ) -> Result<StreamReply, XtError> {
        if self.procs.contains_key(&name) {
            return Ok(StreamReply::default());
        }
        let writes = matches!(mode, OpenMode::Write | OpenMode::Append | OpenMode::Update);
        let reads = matches!(mode, OpenMode::Read | OpenMode::Update);
        let mut command = shell_command(&name);
        xt_core::set_environment(&mut command, &self.environment);
        if mode == OpenMode::Neither {
            detached(command)?;
            return Ok(StreamReply::default());
        }
        command
            .stdin(if writes {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(if reads { Stdio::piped() } else { Stdio::null() })
            .stderr(Stdio::null());
        let mut child = command
            .spawn()
            .map_err(|e| XtError::new(format!("Can't start \"{name}\": {e}")))?;
        let serial = self.next_serial;
        self.next_serial += 1;
        if let Some(mut out) = child.stdout.take() {
            let tx = self.tx.clone();
            thread::spawn(move || {
                let mut buf = [0u8; 8192];
                loop {
                    match out.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            if tx.send(Output::Data(serial, buf[..n].to_vec())).is_err() {
                                return;
                            }
                        }
                    }
                }
                let _ = tx.send(Output::Ended(serial));
            });
        }
        let stdin = child.stdin.take();
        self.procs.insert(
            name,
            Proc {
                serial,
                child,
                stdin,
                reads,
                buffer: Vec::new(),
                ended: !reads,
                stream,
                told_end: false,
            },
        );
        Ok(StreamReply::default())
    }

    /// File one report from a reader thread with its process.
    fn file(&mut self, output: Output) {
        let (serial, data) = match output {
            Output::Data(s, d) => (s, Some(d)),
            Output::Ended(s) => (s, None),
        };
        if let Some(p) = self.procs.values_mut().find(|p| p.serial == serial) {
            match data {
                Some(d) => p.buffer.extend(d),
                None => p.ended = true,
            }
        }
    }

    /// Take `amount` from a process's output if it is there (or the output
    /// has ended).
    fn take(&mut self, name: &str, amount: &ReadAmount) -> Option<StreamReply> {
        let p = self.procs.get_mut(name)?;
        let end = take_amount(&p.buffer, amount, p.ended)?;
        let data: Vec<u8> = p.buffer.drain(..end).collect();
        Some(StreamReply {
            eof: p.ended && p.buffer.is_empty(),
            data,
        })
    }

    /// A read that waits for its data.
    fn read(&mut self, name: &str, amount: &ReadAmount) -> Result<StreamReply, XtError> {
        if !self.proc(name)?.reads {
            return Err(XtError::new("Process is not open for read"));
        }
        loop {
            while let Ok(output) = self.rx.try_recv() {
                self.file(output);
            }
            if let Some(reply) = self.take(name, amount) {
                return Ok(reply);
            }
            match self.rx.recv() {
                Ok(output) => self.file(output),
                Err(_) => return Err(XtError::new("The process's output is gone")),
            }
        }
    }

    fn read_stdin(&mut self, amount: &ReadAmount) -> Result<StreamReply, XtError> {
        let mut input = std::io::stdin().lock();
        loop {
            if let Some(end) = take_amount(&self.stdin_buffer, amount, self.stdin_ended) {
                let data: Vec<u8> = self.stdin_buffer.drain(..end).collect();
                return Ok(StreamReply {
                    eof: self.stdin_ended && self.stdin_buffer.is_empty(),
                    data,
                });
            }
            let mut buf = [0u8; 8192];
            match input.read(&mut buf) {
                Ok(0) => self.stdin_ended = true,
                Ok(n) => self.stdin_buffer.extend_from_slice(&buf[..n]),
                Err(e) => return Err(XtError::new(format!("Can't read standard input: {e}"))),
            }
        }
    }

    /// Reads with a message whose data has come, as events (STR-6).
    pub fn poll(&mut self) -> Vec<HostEvent> {
        while let Ok(output) = self.rx.try_recv() {
            self.file(output);
        }
        let mut still = Vec::new();
        for w in std::mem::take(&mut self.waiting) {
            match self.take(&w.name, &w.amount) {
                Some(reply) => self.ready.push(HostEvent {
                    target: w.owner,
                    message: w.message,
                    args: vec![Value::from(w.name), Value::from(reply.data)],
                }),
                None => still.push(w),
            }
        }
        self.waiting = still;
        // STR-8: what each streamed process has printed since the last
        // message, as one message; when its output ends, a last one with
        // "eof" as the third value.
        let mut names: Vec<&String> = self.procs.keys().collect();
        names.sort_unstable();
        let mut events = Vec::new();
        for name in names {
            let p = &self.procs[name];
            let Some((owner, message)) = &p.stream else {
                continue;
            };
            let ending = p.ended && !p.told_end;
            if p.buffer.is_empty() && !ending {
                continue;
            }
            let mut args = vec![Value::from(name.clone()), Value::from(p.buffer.clone())];
            if ending {
                args.push(Value::from("eof"));
            }
            events.push((
                name.clone(),
                ending,
                HostEvent {
                    target: owner.clone(),
                    message: message.clone(),
                    args,
                },
            ));
        }
        for (name, ending, event) in events {
            if let Some(p) = self.procs.get_mut(&name) {
                p.buffer.clear();
                p.told_end |= ending;
            }
            self.ready.push(event);
        }
        std::mem::take(&mut self.ready)
    }

    /// Something is still to come: a read with a message, or an event not
    /// yet handed over.
    pub fn expects_events(&self) -> bool {
        !self.waiting.is_empty()
            || !self.ready.is_empty()
            || self
                .procs
                .values()
                .any(|p| p.stream.is_some() && !p.told_end)
    }
}

/// `launch` (STR-5): a program, a document in its program (or the one
/// `with` names), or a web address in the browser, each left running.
fn launch(
    what: &str,
    kind: LaunchKind,
    with: Option<&str>,
    environment: &xt_core::Environment,
) -> Result<(), XtError> {
    let mac = cfg!(target_os = "macos");
    let mut command = match (kind, with) {
        // A document or address in a program the script names.
        (LaunchKind::Document | LaunchKind::Url, Some(app)) if mac => {
            let mut c = Command::new("open");
            c.arg("-a").arg(app).arg(what);
            c
        }
        (LaunchKind::Document | LaunchKind::Url, Some(app)) => {
            let mut c = Command::new(app);
            c.arg(what);
            c
        }
        // The system's choice of program.
        (LaunchKind::Document | LaunchKind::Url, None) if mac => {
            let mut c = Command::new("open");
            c.arg(what);
            c
        }
        (LaunchKind::Document | LaunchKind::Url, None) if cfg!(windows) => {
            let mut c = Command::new("cmd");
            c.args(["/C", "start", ""]).arg(what);
            c
        }
        (LaunchKind::Document | LaunchKind::Url, None) => {
            let mut c = Command::new("xdg-open");
            c.arg(what);
            c
        }
        // A macOS application bundle opens with `open -a`.
        (LaunchKind::App, _) if mac && what.trim_end_matches('/').ends_with(".app") => {
            let mut c = Command::new("open");
            c.arg("-a").arg(what);
            c
        }
        (LaunchKind::App, _) => Command::new(what),
    };
    xt_core::set_environment(&mut command, environment);
    detached(command)
}
