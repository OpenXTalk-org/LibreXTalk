//! Sockets for `xt` (SCK-1, SCK-2): real TCP connections through Rust's
//! standard library, with no other dependency.
//!
//! Each connection has a thread that reads whatever arrives and passes it
//! here through a channel; so does each listening port, for new
//! connections. The engine never blocks on the network except in a read
//! without a message, which waits here for its data (up to
//! `the socketTimeoutInterval`). Everything else that happens later, such
//! as data for a `read ... with message`, a new connection, or a closed
//! socket, becomes a `HostEvent` the engine sends as a message.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use xt_core::{HostEvent, SocketCall, SocketRequest, XtError};

/// Who can connect to a port a script accepts connections on: anyone who can
/// reach this machine, as in LiveCode. In tests, only this machine itself.
const LISTEN_ON: &str = if cfg!(test) { "127.0.0.1" } else { "0.0.0.0" };

/// What the reader and listener threads report.
enum NetEvent {
    Data(String, Vec<u8>),
    Closed(String),
    Error(String, String),
    Accepted {
        port: u16,
        stream: TcpStream,
        name: String,
    },
}

struct Conn {
    /// For writing and closing; the reader thread has its own handle.
    stream: TcpStream,
    /// What has arrived and no read has taken yet.
    buffer: Vec<u8>,
    /// The object that opened it (or accepted it), for socketClosed and
    /// socketError.
    owner: String,
    closed: bool,
}

/// A `read ... with message` waiting for its data.
struct WaitingRead {
    socket: String,
    until: Option<Vec<u8>>,
    count: Option<usize>,
    owner: String,
    message: String,
}

pub struct Sockets {
    conns: HashMap<String, Conn>,
    /// Listening ports: who accepts, and the message for each connection.
    listening: HashMap<u16, (String, String)>,
    waiting: Vec<WaitingRead>,
    /// Events ready to hand to the engine.
    ready: Vec<HostEvent>,
    tx: Sender<NetEvent>,
    rx: Receiver<NetEvent>,
}

impl Default for Sockets {
    fn default() -> Self {
        let (tx, rx) = channel();
        Sockets {
            conns: HashMap::new(),
            listening: HashMap::new(),
            waiting: Vec::new(),
            ready: Vec::new(),
            tx,
            rx,
        }
    }
}

fn event(target: &str, message: &str, args: Vec<xt_core::Value>) -> HostEvent {
    HostEvent {
        target: target.to_string(),
        message: message.to_string(),
        args,
    }
}

/// Take from `buffer` what a read asks for, if it has arrived: up to and
/// including `until`, or `count` bytes, or (with neither) everything.
fn take(buffer: &mut Vec<u8>, until: Option<&[u8]>, count: Option<usize>) -> Option<Vec<u8>> {
    match (until, count) {
        (Some(end), _) if !end.is_empty() => {
            let at = buffer.windows(end.len()).position(|w| w == end)?;
            Some(buffer.drain(..at + end.len()).collect())
        }
        (_, Some(n)) => (buffer.len() >= n).then(|| buffer.drain(..n).collect()),
        _ => (!buffer.is_empty()).then(|| std::mem::take(buffer)),
    }
}

impl Sockets {
    /// A socket command from the engine. Everything finishes now, except
    /// that a read with a message waits in the background.
    pub fn call(&mut self, call: SocketCall) -> Result<Vec<u8>, XtError> {
        match call.request {
            SocketRequest::Open { to } => {
                self.open(&to, &call.owner)?;
                if let Some(m) = call.callback {
                    self.ready
                        .push(event(&call.owner, &m, vec![to.clone().into()]));
                }
                Ok(to.into_bytes())
            }
            SocketRequest::Write { socket, data } => {
                let conn = self.conn(&socket)?;
                conn.stream
                    .write_all(&data)
                    .map_err(|e| XtError::new(format!("Can't write to socket {socket}: {e}")))?;
                if let Some(m) = call.callback {
                    self.ready.push(event(&call.owner, &m, vec![socket.into()]));
                }
                Ok(Vec::new())
            }
            SocketRequest::Read {
                socket,
                until,
                count,
                timeout,
            } => {
                self.conn(&socket)?;
                match call.callback {
                    Some(message) => {
                        self.waiting.push(WaitingRead {
                            socket,
                            until,
                            count,
                            owner: call.owner,
                            message,
                        });
                        self.pump();
                        Ok(Vec::new())
                    }
                    None => self.read_now(&socket, until.as_deref(), count, timeout, &call.owner),
                }
            }
            SocketRequest::Close { socket } => {
                if let Some(conn) = self.conns.remove(&socket) {
                    let _ = conn.stream.shutdown(Shutdown::Both);
                } else if let Ok(port) = socket.trim().parse::<u16>() {
                    // A listening port closes by its number, as in LiveCode.
                    // Its thread ends when the program does.
                    self.listening.remove(&port);
                }
                self.waiting.retain(|w| w.socket != socket);
                Ok(Vec::new())
            }
            SocketRequest::Accept { port } => {
                let callback = call.callback.unwrap_or_default();
                self.listen(port)?;
                self.listening.insert(port, (call.owner, callback));
                Ok(Vec::new())
            }
            SocketRequest::List => {
                let mut names: Vec<String> = self.listening.keys().map(u16::to_string).collect();
                names.extend(self.conns.keys().cloned());
                names.sort();
                Ok(names.join("\n").into_bytes())
            }
        }
    }

    /// Events for the engine: data for waiting reads, new connections,
    /// closed sockets.
    pub fn poll(&mut self) -> Vec<HostEvent> {
        self.pump();
        std::mem::take(&mut self.ready)
    }

    /// Will events still come?
    pub fn expects_events(&self) -> bool {
        !self.waiting.is_empty() || !self.listening.is_empty() || !self.ready.is_empty()
    }

    fn conn(&mut self, socket: &str) -> Result<&mut Conn, XtError> {
        self.conns
            .get_mut(socket)
            .ok_or_else(|| XtError::new(format!("There is no open socket {socket}")))
    }

    /// `host:port`, optionally followed by `|name`, which LiveCode allows
    /// to tell connections apart; the whole text names the socket.
    fn open(&mut self, to: &str, owner: &str) -> Result<(), XtError> {
        if self.conns.contains_key(to) {
            return Err(XtError::new(format!("Socket {to} is already open")));
        }
        let address = to.split('|').next().unwrap_or(to).trim();
        let bad = |e: String| XtError::new(format!("Can't open socket to {address}: {e}"));
        let target = address
            .to_socket_addrs()
            .map_err(|e| bad(e.to_string()))?
            .next()
            .ok_or_else(|| bad("no such address".to_string()))?;
        let stream = TcpStream::connect_timeout(&target, Duration::from_secs(10))
            .map_err(|e| bad(e.to_string()))?;
        self.add(to.to_string(), stream, owner.to_string())
    }

    fn add(&mut self, name: String, stream: TcpStream, owner: String) -> Result<(), XtError> {
        let mut reader = stream
            .try_clone()
            .map_err(|e| XtError::new(format!("Can't use socket {name}: {e}")))?;
        let tx = self.tx.clone();
        let thread_name = name.clone();
        thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => {
                        let _ = tx.send(NetEvent::Closed(thread_name));
                        break;
                    }
                    Ok(n) => {
                        if tx
                            .send(NetEvent::Data(thread_name.clone(), buf[..n].to_vec()))
                            .is_err()
                        {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(NetEvent::Error(thread_name, e.to_string()));
                        break;
                    }
                }
            }
        });
        self.conns.insert(
            name,
            Conn {
                stream,
                buffer: Vec::new(),
                owner,
                closed: false,
            },
        );
        Ok(())
    }

    fn listen(&mut self, port: u16) -> Result<(), XtError> {
        if self.listening.contains_key(&port) {
            return Ok(());
        }
        let listener = TcpListener::bind((LISTEN_ON, port))
            .map_err(|e| XtError::new(format!("Can't accept connections on port {port}: {e}")))?;
        let tx = self.tx.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let name = stream
                    .peer_addr()
                    .map(|a| a.to_string())
                    .unwrap_or_else(|_| format!("port {port}"));
                if tx.send(NetEvent::Accepted { port, stream, name }).is_err() {
                    break;
                }
            }
        });
        Ok(())
    }

    /// A read without a message: wait here until its data has arrived, the
    /// socket closes (then what has arrived), or the time runs out (then
    /// an error, and `socketTimeout` to the owner).
    fn read_now(
        &mut self,
        socket: &str,
        until: Option<&[u8]>,
        count: Option<usize>,
        timeout: Duration,
        owner: &str,
    ) -> Result<Vec<u8>, XtError> {
        let deadline = Instant::now() + timeout;
        loop {
            {
                let conn = self.conn(socket)?;
                if let Some(data) = take(&mut conn.buffer, until, count) {
                    return Ok(data);
                }
                if conn.closed {
                    return Ok(std::mem::take(&mut conn.buffer));
                }
            }
            let left = deadline.saturating_duration_since(Instant::now());
            match self.rx.recv_timeout(left) {
                Ok(ev) => self.note(ev),
                Err(RecvTimeoutError::Timeout) => {
                    self.ready
                        .push(event(owner, "socketTimeout", vec![socket.into()]));
                    return Err(XtError::new(format!(
                        "Timed out reading from socket {socket}"
                    )));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(XtError::new("The network threads have stopped"));
                }
            }
        }
    }

    /// Take in everything the threads have reported, then give waiting
    /// reads their data and report closed sockets.
    fn pump(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            self.note(ev);
        }
        let mut still = Vec::new();
        for w in std::mem::take(&mut self.waiting) {
            let Some(conn) = self.conns.get_mut(&w.socket) else {
                continue;
            };
            let data = take(&mut conn.buffer, w.until.as_deref(), w.count).or_else(|| {
                // A closed socket gives what is left to the read waiting.
                (conn.closed && !conn.buffer.is_empty()).then(|| std::mem::take(&mut conn.buffer))
            });
            match data {
                Some(data) => self.ready.push(event(
                    &w.owner,
                    &w.message,
                    vec![w.socket.clone().into(), data.into()],
                )),
                None if conn.closed => {}
                None => still.push(w),
            }
        }
        self.waiting = still;
        let closed: Vec<String> = self
            .conns
            .iter()
            .filter(|(_, c)| c.closed && c.buffer.is_empty())
            .map(|(n, _)| n.clone())
            .collect();
        for name in closed {
            if let Some(conn) = self.conns.remove(&name) {
                self.ready
                    .push(event(&conn.owner, "socketClosed", vec![name.into()]));
            }
        }
    }

    fn note(&mut self, ev: NetEvent) {
        match ev {
            NetEvent::Data(name, bytes) => {
                if let Some(conn) = self.conns.get_mut(&name) {
                    conn.buffer.extend(bytes);
                }
            }
            NetEvent::Closed(name) => {
                if let Some(conn) = self.conns.get_mut(&name) {
                    conn.closed = true;
                }
            }
            NetEvent::Error(name, message) => {
                if let Some(conn) = self.conns.remove(&name) {
                    self.waiting.retain(|w| w.socket != name);
                    self.ready.push(event(
                        &conn.owner,
                        "socketError",
                        vec![name.into(), message.into()],
                    ));
                }
            }
            NetEvent::Accepted { port, stream, name } => {
                let Some((owner, message)) = self.listening.get(&port).cloned() else {
                    return;
                };
                if self.add(name.clone(), stream, owner.clone()).is_ok() {
                    self.ready.push(event(&owner, &message, vec![name.into()]));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_reads_what_a_read_asks_for() {
        let mut b = b"one\ntwo\n".to_vec();
        assert_eq!(take(&mut b, Some(b"\n"), None), Some(b"one\n".to_vec()));
        assert_eq!(take(&mut b, None, Some(2)), Some(b"tw".to_vec()));
        assert_eq!(take(&mut b, Some(b"x"), None), None);
        assert_eq!(take(&mut b, None, None), Some(b"o\n".to_vec()));
        assert_eq!(take(&mut b, None, None), None);
    }

    // Run it with: cargo test -p xt-cli -- --ignored on_this_machine
    #[test]
    #[ignore = "uses the network (this machine only); CI runs it"]
    fn a_server_and_a_client_on_this_machine() {
        // Accept on a free port, connect to it, and pass a line each way.
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let mut net = Sockets::default();
        let owner = "card id 2 of stack id 1";
        let accept = |p| SocketCall {
            request: SocketRequest::Accept { port: p },
            owner: owner.to_string(),
            callback: Some("newClient".to_string()),
        };
        net.call(accept(port)).unwrap();
        let to = format!("127.0.0.1:{port}");
        net.call(SocketCall {
            request: SocketRequest::Open { to: to.clone() },
            owner: owner.to_string(),
            callback: None,
        })
        .unwrap();
        net.call(SocketCall {
            request: SocketRequest::Write {
                socket: to.clone(),
                data: b"hello\n".to_vec(),
            },
            owner: owner.to_string(),
            callback: None,
        })
        .unwrap();
        // The server side arrives as an event naming the new socket.
        let deadline = Instant::now() + Duration::from_secs(5);
        let server = loop {
            let events = net.poll();
            if let Some(e) = events.iter().find(|e| e.message == "newClient") {
                break e.args[0].text().to_string();
            }
            assert!(Instant::now() < deadline, "no connection arrived");
            thread::sleep(Duration::from_millis(10));
        };
        let line = net
            .call(SocketCall {
                request: SocketRequest::Read {
                    socket: server.clone(),
                    until: Some(b"\n".to_vec()),
                    count: None,
                    timeout: Duration::from_secs(5),
                },
                owner: owner.to_string(),
                callback: None,
            })
            .unwrap();
        assert_eq!(line, b"hello\n");
        let list = String::from_utf8(
            net.call(SocketCall {
                request: SocketRequest::List,
                owner: owner.to_string(),
                callback: None,
            })
            .unwrap(),
        )
        .unwrap();
        assert!(list.lines().any(|l| l == to) && list.lines().any(|l| l == port.to_string()));
        // Closing the client: the server's socket reports socketClosed.
        net.call(SocketCall {
            request: SocketRequest::Close { socket: to },
            owner: owner.to_string(),
            callback: None,
        })
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if net
                .poll()
                .iter()
                .any(|e| e.message == "socketClosed" && e.args[0].text() == server)
            {
                break;
            }
            assert!(Instant::now() < deadline, "no socketClosed");
            thread::sleep(Duration::from_millis(10));
        }
    }
}
