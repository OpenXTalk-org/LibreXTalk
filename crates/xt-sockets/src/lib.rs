//! Sockets for `xt` and the native app (SCK-1 to SCK-8): real TCP
//! connections and UDP datagrams; secure ones with `xt-tls`.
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
use std::net::{IpAddr, Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use socket2::{Domain, Socket, Type};
use xt_core::{HostEvent, SecureOptions, SocketCall, SocketKind, SocketRequest, XtError};

mod background;
pub use background::Background;

/// Who can connect to a port a script accepts connections on: anyone who can
/// reach this machine, as in LiveCode. In tests, only this machine itself.
const LISTEN_ON: &str = if cfg!(test) { "127.0.0.1" } else { "0.0.0.0" };

/// A connection: its name and its number. Scripts use the name; the number
/// tells it from an earlier one to the same address, whose last news may
/// come after the new one is open.
#[derive(Clone)]
struct Which {
    name: String,
    number: u64,
}

/// What the reader and listener threads report.
enum NetEvent {
    Data(Which, Vec<u8>),
    Closed(Which),
    Error(Which, String),
    Accepted {
        port: u16,
        stream: TcpStream,
        name: String,
    },
    /// On a port that accepts datagrams (SCK-6).
    Datagram {
        port: u16,
        from: SocketAddr,
        data: Vec<u8>,
    },
}

/// Where the reading threads send what happened. `wake` then tells whoever
/// waits for it, in the app; `xt` looks by itself.
#[derive(Clone)]
struct News {
    tx: Sender<NetEvent>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

impl News {
    /// False when no one listens any more.
    fn send(&self, news: NetEvent) -> bool {
        let sent = self.tx.send(news).is_ok();
        (self.wake)();
        sent
    }
}

/// A port that accepts connections.
struct Listening {
    owner: String,
    message: String,
    secure: Option<Server>,
    /// Its thread ends at the next connection after this is set.
    done: Arc<AtomicBool>,
}

/// What a socket writes to. A reader thread has its own handle.
enum Link {
    Stream(TcpStream),
    /// Datagrams to the one address it was opened to.
    Datagram(Arc<UdpSocket>),
    /// Answers to someone who sent a datagram to an open port.
    Answer(Arc<UdpSocket>, SocketAddr),
}

impl Link {
    fn send(&mut self, data: &[u8]) -> std::io::Result<()> {
        match self {
            Link::Stream(stream) => stream.write_all(data),
            Link::Datagram(socket) => socket.send(data).map(|_| ()),
            Link::Answer(socket, to) => socket.send_to(data, *to).map(|_| ()),
        }
    }

    fn address(&self, peer: bool) -> std::io::Result<SocketAddr> {
        match (self, peer) {
            (Link::Stream(s), false) => s.local_addr(),
            (Link::Stream(s), true) => s.peer_addr(),
            (Link::Datagram(s), false) | (Link::Answer(s, _), false) => s.local_addr(),
            (Link::Datagram(s), true) => s.peer_addr(),
            (Link::Answer(_, to), true) => Ok(*to),
        }
    }
}

struct Conn {
    number: u64,
    link: Link,
    /// SCK-3: what is read and written goes through this.
    secure: Option<Secure>,
    /// What has arrived and no read has taken yet.
    buffer: Vec<u8>,
    /// The object that opened it (or accepted it), for socketClosed and
    /// socketError.
    owner: String,
    closed: bool,
    /// What went wrong while it was made secure.
    failed: Option<String>,
    /// SCK-7: someone who connected to us, and the message to send once it
    /// is secure.
    arriving: Option<String>,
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
    /// How many connections there have been.
    opened: u64,
    conns: HashMap<String, Conn>,
    /// Listening ports: who accepts, and the message for each connection.
    listening: HashMap<u16, Listening>,
    /// The same for datagrams, each with its socket (SCK-6).
    datagrams: HashMap<u16, (Arc<UdpSocket>, String, String)>,
    waiting: Vec<WaitingRead>,
    /// Events ready to hand to the engine.
    ready: Vec<HostEvent>,
    tx: News,
    rx: Receiver<NetEvent>,
}

impl Default for Sockets {
    fn default() -> Self {
        Sockets::waking(Arc::new(|| ()))
    }
}

/// The reading threads end when what they read from is shut down.
impl Drop for Sockets {
    fn drop(&mut self) {
        let open: Vec<String> = self.conns.keys().cloned().collect();
        open.iter().for_each(|name| self.drop_conn(name));
        let ports: Vec<u16> = self.listening.keys().copied().collect();
        ports.iter().for_each(|port| self.stop_listening(*port));
    }
}

impl Sockets {
    /// `wake` is called, on another thread, when `poll` may have something.
    pub fn waking(wake: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (tx, rx) = channel();
        let tx = News { tx, wake };
        Sockets {
            opened: 0,
            conns: HashMap::new(),
            listening: HashMap::new(),
            datagrams: HashMap::new(),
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

/// Without `xt-tls` there are no secure sockets, and a script is told so.
#[cfg(feature = "secure")]
use xt_tls::{Secure, Server};

#[cfg(feature = "secure")]
fn new_secure(how: &SecureOptions) -> Result<Secure, String> {
    Secure::new(&xt_tls::Options {
        verify: how.verify,
        host: how.host.clone(),
        trusted: how.trusted.clone(),
        certificate: how.certificate.clone(),
        key: how.key.clone(),
    })
}

#[cfg(not(feature = "secure"))]
use plain::{new_secure, Secure, Server};

#[cfg(not(feature = "secure"))]
mod plain {
    /// Never made, so none of this runs.
    pub enum Secure {}

    #[derive(Clone)]
    pub enum Server {}

    impl Server {
        pub fn new(_: &str, _: &str) -> Result<Server, String> {
            Err("this program was made without secure sockets".to_string())
        }
        pub fn accept(&self) -> Result<Secure, String> {
            match *self {}
        }
    }

    pub fn new_secure(_: &xt_core::SecureOptions) -> Result<Secure, String> {
        Err("this program was made without secure sockets".to_string())
    }

    impl Secure {
        pub fn is_starting(&self) -> bool {
            match *self {}
        }
        pub fn received(&mut self, _: &[u8]) -> Result<Vec<u8>, String> {
            match *self {}
        }
        pub fn sending(&mut self, _: &[u8]) -> Result<Vec<u8>, String> {
            match *self {}
        }
        pub fn take_outgoing(&mut self) -> Vec<u8> {
            match *self {}
        }
        pub fn closing(&mut self) -> Vec<u8> {
            match *self {}
        }
    }
}

/// This side's address for a datagram socket: `from` as `host:port`, either
/// of which may be missing, or any port.
fn here(from: &str, target: SocketAddr) -> (String, u16) {
    let any = if target.is_ipv6() { "::" } else { "0.0.0.0" };
    let (host, port) = from.trim().rsplit_once(':').unwrap_or((from.trim(), ""));
    let host = if host.is_empty() { any } else { host };
    (host.to_string(), port.parse().unwrap_or(0))
}

/// A connection, from this side's `from` when it is given.
fn connect(from: &str, target: SocketAddr) -> std::io::Result<TcpStream> {
    let limit = Duration::from_secs(10);
    if from.trim().is_empty() {
        return TcpStream::connect_timeout(&target, limit);
    }
    let ours = here(from, target)
        .to_socket_addrs()?
        .find(|a| a.is_ipv4() == target.is_ipv4())
        .ok_or_else(|| std::io::Error::other("this side's address is of another kind"))?;
    let socket = Socket::new(Domain::for_address(target), Type::STREAM, None)?;
    socket.bind(&ours.into())?;
    socket.connect_timeout(&target.into(), limit)?;
    Ok(socket.into())
}

/// The name of the computer with an address (SCK-5).
fn name_of(address: &str) -> Result<String, XtError> {
    let bad = |e: String| XtError::new(format!("Can't find the name of {address}: {e}"));
    let ip: IpAddr = address
        .trim()
        .parse()
        .map_err(|_| bad("it is not an address".to_string()))?;
    let name = dns_lookup::lookup_addr(&ip).map_err(|e| bad(e.to_string()))?;
    // A system with no name for it may give the address back.
    if name.parse::<IpAddr>().is_ok() {
        return Err(bad("it has none".to_string()));
    }
    Ok(name)
}

/// The addresses of a computer's name, each once, IPv4 first, since older
/// scripts expect `x.x.x.x` (SCK-5).
fn addresses(name: &str) -> Result<Vec<String>, XtError> {
    let found = (name, 0)
        .to_socket_addrs()
        .map_err(|e| XtError::new(format!("Can't find the address of {name}: {e}")))?;
    let (v4, v6): (Vec<_>, Vec<_>) = found.map(|a| a.ip()).partition(|ip| ip.is_ipv4());
    let mut all: Vec<String> = Vec::new();
    for ip in v4.into_iter().chain(v6) {
        let ip = ip.to_string();
        if !all.contains(&ip) {
            all.push(ip);
        }
    }
    Ok(all)
}

impl Sockets {
    /// A socket command from the engine. Everything finishes now, except
    /// that a read with a message waits in the background.
    pub fn call(&mut self, call: SocketCall) -> Result<Vec<u8>, XtError> {
        match call.request {
            SocketRequest::Open { to, from, kind } => {
                let opened = self.open(&to, &from, kind, &call.owner);
                Ok(self.opened(to, opened, &call.owner, call.callback))
            }
            SocketRequest::Secure { socket, how } => {
                let owner = self.conn(&socket)?.owner.clone();
                let done = self.make_secure(&socket, &how);
                // OpenXTalk tells the object that opened it.
                Ok(self.opened(socket, done, &owner, None))
            }
            SocketRequest::Write { socket, data } => {
                let conn = self.conn(&socket)?;
                let cannot =
                    |e: String| XtError::new(format!("Can't write to socket {socket}: {e}"));
                let data = match &mut conn.secure {
                    Some(secure) => secure.sending(&data).map_err(cannot)?,
                    None => data,
                };
                conn.link.send(&data).map_err(|e| cannot(e.to_string()))?;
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
                if self.conns.contains_key(&socket) {
                    self.drop_conn(&socket);
                } else if let Ok(port) = socket.trim().parse::<u16>() {
                    // A listening port closes by its number, as in LiveCode.
                    // Its thread ends when the program does.
                    self.stop_listening(port);
                    self.datagrams.remove(&port);
                }
                self.waiting.retain(|w| w.socket != socket);
                Ok(Vec::new())
            }
            SocketRequest::Accept { port, kind } => {
                let message = call.callback.unwrap_or_default();
                let port = match kind {
                    SocketKind::Datagram => self.listen_for_datagrams(port, call.owner, message),
                    SocketKind::Stream => self.listen(port, call.owner, message, None),
                    SocketKind::Secure(how) => match Server::new(&how.certificate, &how.key) {
                        Ok(server) => self.listen(port, call.owner, message, Some(server)),
                        Err(e) => Err(format!("Can't accept secure connections: {e}")),
                    },
                };
                // What went wrong is the answer too.
                Ok(port.map_or_else(|e| e, |p| p.to_string()).into_bytes())
            }
            SocketRequest::Address { socket, peer } => {
                let address = match self.conns.get(&socket) {
                    Some(conn) => conn.link.address(peer).map(|a| a.ip().to_string()),
                    None => Ok("not an open socket".to_string()),
                };
                Ok(address.unwrap_or_default().into_bytes())
            }
            SocketRequest::NameOf { address } => Ok(name_of(&address)?.into_bytes()),
            SocketRequest::Resolve { name } => Ok(addresses(&name)?.join("\n").into_bytes()),
            SocketRequest::List => {
                let mut names: Vec<String> = self.listening.keys().map(u16::to_string).collect();
                names.extend(self.datagrams.keys().map(u16::to_string));
                let known = self.conns.iter().filter(|(_, c)| c.arriving.is_none());
                names.extend(known.map(|(name, _)| name.clone()));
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
        !self.waiting.is_empty()
            || !self.listening.is_empty()
            || !self.datagrams.is_empty()
            || !self.ready.is_empty()
    }

    fn conn(&mut self, socket: &str) -> Result<&mut Conn, XtError> {
        self.conns
            .get_mut(socket)
            .ok_or_else(|| XtError::new(format!("There is no open socket {socket}")))
    }

    /// The answer to an open: empty, or what went wrong, which the owner
    /// hears as `socketError` too (SCK-4).
    fn opened(
        &mut self,
        socket: String,
        done: Result<(), String>,
        owner: &str,
        callback: Option<String>,
    ) -> Vec<u8> {
        match done {
            Ok(()) => {
                if let Some(m) = callback {
                    self.ready.push(event(owner, &m, vec![socket.into()]));
                }
                Vec::new()
            }
            Err(why) => {
                let args = vec![socket.into(), why.clone().into()];
                self.ready.push(event(owner, "socketError", args));
                why.into_bytes()
            }
        }
    }

    /// `host:port`, optionally followed by `|name`, which LiveCode allows
    /// to tell connections apart; the whole text names the socket.
    fn open(&mut self, to: &str, from: &str, kind: SocketKind, owner: &str) -> Result<(), String> {
        if self.conns.contains_key(to) {
            return Err(format!("Socket {to} is already open"));
        }
        let address = to.split('|').next().unwrap_or(to).trim();
        let bad = |e: String| format!("Can't open socket to {address}: {e}");
        let target = address
            .to_socket_addrs()
            .map_err(|e| bad(e.to_string()))?
            .next()
            .ok_or_else(|| bad("no such address".to_string()))?;
        if kind == SocketKind::Datagram {
            let socket = UdpSocket::bind(here(from, target)).map_err(|e| bad(e.to_string()))?;
            socket.connect(target).map_err(|e| bad(e.to_string()))?;
            self.add_datagram(to.to_string(), Arc::new(socket), owner.to_string());
            return Ok(());
        }
        let stream = connect(from, target).map_err(|e| bad(e.to_string()))?;
        self.add(to.to_string(), stream, owner.to_string())
            .map_err(|e| e.message)?;
        match kind {
            SocketKind::Secure(how) => self.make_secure(to, &how).map_err(bad),
            _ => Ok(()),
        }
    }

    /// Agree with the other side on how to go on in secret (SCK-3); the
    /// socket closes if they can't.
    fn make_secure(&mut self, socket: &str, how: &SecureOptions) -> Result<(), String> {
        let done = self.handshake(socket, how);
        if done.is_err() {
            self.drop_conn(socket);
        }
        done
    }

    fn handshake(&mut self, socket: &str, how: &SecureOptions) -> Result<(), String> {
        let gone = || "the other side closed the connection".to_string();
        let conn = self.conns.get_mut(socket).ok_or_else(gone)?;
        if !matches!(conn.link, Link::Stream(_)) {
            return Err("a datagram socket can't be secure".to_string());
        }
        if conn.secure.is_some() {
            return Err("the socket is secure already".to_string());
        }
        let mut how = how.clone();
        if how.host.is_empty() {
            let address = socket.split('|').next().unwrap_or(socket);
            let name = address.rsplit_once(':').map_or(address, |(host, _)| host);
            how.host = name.trim().to_string();
        }
        let mut secure = new_secure(&how)?;
        let hello = secure.take_outgoing();
        conn.secure = Some(secure);
        conn.link.send(&hello).map_err(|e| e.to_string())?;
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let conn = self.conns.get(socket).ok_or_else(gone)?;
            if let Some(why) = &conn.failed {
                return Err(why.clone());
            }
            if !conn.secure.as_ref().is_some_and(Secure::is_starting) {
                return Ok(());
            }
            if conn.closed {
                return Err(gone());
            }
            let left = deadline.saturating_duration_since(Instant::now());
            let news = self.rx.recv_timeout(left);
            self.note(news.map_err(|_| "the other side didn't answer in time".to_string())?);
        }
    }

    fn is_arriving(&self, socket: &str) -> bool {
        let conn = self.conns.get(socket);
        conn.is_some_and(|c| c.arriving.is_some())
    }

    /// Close it from this side.
    fn drop_conn(&mut self, socket: &str) {
        if let Some(mut conn) = self.conns.remove(socket) {
            // Its reads don't go over to the next one of that name.
            self.waiting.retain(|w| w.socket != socket);
            if let Some(secure) = &mut conn.secure {
                let bye = secure.closing();
                let _ = conn.link.send(&bye);
            }
            if let Link::Stream(stream) = &conn.link {
                let _ = stream.shutdown(Shutdown::Both);
            }
        }
    }

    /// The next connection's name and number.
    fn next(&mut self, name: String) -> Which {
        self.opened += 1;
        Which {
            name,
            number: self.opened,
        }
    }

    fn insert(&mut self, which: Which, link: Link, owner: String) {
        let conn = Conn {
            number: which.number,
            link,
            secure: None,
            failed: None,
            arriving: None,
            buffer: Vec::new(),
            owner,
            closed: false,
        };
        self.conns.insert(which.name, conn);
    }

    /// A datagram socket, whose thread reads what is sent back to it. The
    /// thread ends when the program does, or when its socket is gone.
    fn add_datagram(&mut self, name: String, socket: Arc<UdpSocket>, owner: String) {
        let tx = self.tx.clone();
        // Weak, so that closing the socket here ends the thread.
        let reader = Arc::downgrade(&socket);
        let _ = socket.set_read_timeout(Some(Duration::from_millis(500)));
        let here = self.next(name);
        let which = here.clone();
        thread::spawn(move || {
            let mut buf = vec![0u8; 65536];
            while let Some(socket) = reader.upgrade() {
                if let Ok(n) = socket.recv(&mut buf) {
                    let data = NetEvent::Data(which.clone(), buf[..n].to_vec());
                    if !tx.send(data) {
                        break;
                    }
                }
            }
        });
        self.insert(here, Link::Datagram(socket), owner);
    }

    /// Each datagram that comes to the port sends the message (SCK-6).
    fn listen_for_datagrams(
        &mut self,
        port: u16,
        owner: String,
        message: String,
    ) -> Result<u16, String> {
        if let Some(open) = self.datagrams.get_mut(&port) {
            (open.1, open.2) = (owner, message);
            return Ok(port);
        }
        let bad = |e| format!("Can't accept datagrams on port {port}: {e}");
        let socket = UdpSocket::bind((LISTEN_ON, port)).map_err(bad)?;
        let port = socket.local_addr().map_err(bad)?.port();
        let _ = socket.set_read_timeout(Some(Duration::from_millis(500)));
        let socket = Arc::new(socket);
        let (tx, reader) = (self.tx.clone(), Arc::downgrade(&socket));
        thread::spawn(move || {
            let mut buf = vec![0u8; 65536];
            while let Some(socket) = reader.upgrade() {
                if let Ok((n, from)) = socket.recv_from(&mut buf) {
                    let data = buf[..n].to_vec();
                    if !tx.send(NetEvent::Datagram { port, from, data }) {
                        break;
                    }
                }
            }
        });
        self.datagrams.insert(port, (socket, owner, message));
        Ok(port)
    }

    fn add(&mut self, name: String, stream: TcpStream, owner: String) -> Result<(), XtError> {
        let mut reader = stream
            .try_clone()
            .map_err(|e| XtError::new(format!("Can't use socket {name}: {e}")))?;
        let tx = self.tx.clone();
        let here = self.next(name);
        let which = here.clone();
        thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => {
                        tx.send(NetEvent::Closed(which));
                        break;
                    }
                    Ok(n) => {
                        if !tx.send(NetEvent::Data(which.clone(), buf[..n].to_vec())) {
                            break;
                        }
                    }
                    Err(e) => {
                        tx.send(NetEvent::Error(which, e.to_string()));
                        break;
                    }
                }
            }
        });
        self.insert(here, Link::Stream(stream), owner);
        Ok(())
    }

    /// The port, which the system picks for port 0.
    fn listen(
        &mut self,
        port: u16,
        owner: String,
        message: String,
        secure: Option<Server>,
    ) -> Result<u16, String> {
        if let Some(open) = self.listening.get_mut(&port) {
            (open.owner, open.message, open.secure) = (owner, message, secure);
            return Ok(port);
        }
        let bad = |e| format!("Can't accept connections on port {port}: {e}");
        let listener = TcpListener::bind((LISTEN_ON, port)).map_err(bad)?;
        let port = listener.local_addr().map_err(bad)?.port();
        let done = Arc::new(AtomicBool::new(false));
        let (tx, stop) = (self.tx.clone(), Arc::clone(&done));
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let name = stream
                    .peer_addr()
                    .map(|a| a.to_string())
                    .unwrap_or_else(|_| format!("port {port}"));
                if !tx.send(NetEvent::Accepted { port, stream, name }) {
                    break;
                }
            }
        });
        let listening = Listening {
            owner,
            message,
            secure,
            done,
        };
        self.listening.insert(port, listening);
        Ok(port)
    }

    /// Stop accepting, and free the port: its thread waits for a
    /// connection, so it gets a last one, from here.
    fn stop_listening(&mut self, port: u16) {
        if let Some(listening) = self.listening.remove(&port) {
            listening.done.store(true, Ordering::SeqCst);
            let here = SocketAddr::from(([127, 0, 0, 1], port));
            let _ = TcpStream::connect_timeout(&here, Duration::from_secs(1));
        }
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
        if let NetEvent::Data(which, _) | NetEvent::Closed(which) | NetEvent::Error(which, _) = &ev
        {
            let open = self.conns.get(&which.name).map(|c| c.number);
            if open != Some(which.number) {
                return;
            }
        }
        match ev {
            NetEvent::Data(Which { name, number }, bytes) => {
                let Some(conn) = self.conns.get_mut(&name) else {
                    return;
                };
                let Some(secure) = &mut conn.secure else {
                    conn.buffer.extend(bytes);
                    return;
                };
                let starting = secure.is_starting();
                let plain = secure.received(&bytes);
                // Its own messages: part of agreeing, or why it gave up.
                let answer = secure.take_outgoing();
                let _ = conn.link.send(&answer);
                let agreed = starting && !secure.is_starting();
                match plain {
                    Ok(plain) => {
                        conn.buffer.extend(plain);
                        if let Some(message) = conn.arriving.take_if(|_| agreed) {
                            let owner = conn.owner.clone();
                            self.ready.push(event(&owner, &message, vec![name.into()]));
                        }
                    }
                    // Someone who never got in: no script knows of them.
                    Err(_) if conn.arriving.is_some() => self.drop_conn(&name),
                    Err(why) if starting => conn.failed = Some(why),
                    Err(why) => self.note(NetEvent::Error(Which { name, number }, why)),
                }
            }
            NetEvent::Closed(Which { name, .. }) => {
                // SCK-7: no script knows of one who never got in.
                if self.is_arriving(&name) {
                    return self.drop_conn(&name);
                }
                if let Some(conn) = self.conns.get_mut(&name) {
                    conn.closed = true;
                }
            }
            NetEvent::Error(Which { name, .. }, message) => {
                if self.is_arriving(&name) {
                    return self.drop_conn(&name);
                }
                if let Some(conn) = self.conns.remove(&name) {
                    self.waiting.retain(|w| w.socket != name);
                    self.ready.push(event(
                        &conn.owner,
                        "socketError",
                        vec![name.into(), message.into()],
                    ));
                }
            }
            NetEvent::Datagram { port, from, data } => {
                let Some((socket, owner, message)) = self.datagrams.get(&port).cloned() else {
                    return;
                };
                // A socket by the sender's name, to answer with.
                let name = from.to_string();
                if !self.conns.contains_key(&name) {
                    let which = self.next(name.clone());
                    self.insert(which, Link::Answer(socket, from), owner.clone());
                }
                let args = vec![name.into(), data.into()];
                self.ready.push(event(&owner, &message, args));
            }
            NetEvent::Accepted { port, stream, name } => {
                let Some(listening) = self.listening.get(&port) else {
                    return;
                };
                let (owner, message) = (listening.owner.clone(), listening.message.clone());
                let secure = match listening.secure.as_ref().map(Server::accept).transpose() {
                    Ok(secure) => secure,
                    Err(_) => return,
                };
                let (is_secure, asked) = (secure.is_some(), message.clone());
                if self.add(name.clone(), stream, owner.clone()).is_err() {
                    return;
                }
                if let Some(conn) = self.conns.get_mut(&name) {
                    conn.secure = secure;
                    conn.arriving = is_secure.then_some(asked);
                }
                if !is_secure {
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

    // Run it with: cargo test -p xt-sockets -- --ignored on_this_machine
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
            request: SocketRequest::Accept {
                port: p,
                kind: SocketKind::Stream,
            },
            owner: owner.to_string(),
            callback: Some("newClient".to_string()),
        };
        net.call(accept(port)).unwrap();
        let to = format!("127.0.0.1:{port}");
        net.call(SocketCall {
            request: SocketRequest::Open {
                to: to.clone(),
                from: String::new(),
                kind: SocketKind::Stream,
            },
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

    /// A command whose answer is text.
    fn ask(net: &mut Sockets, request: SocketRequest, callback: Option<&str>) -> String {
        let call = SocketCall {
            request,
            owner: "card id 2 of stack id 1".to_string(),
            callback: callback.map(str::to_string),
        };
        String::from_utf8(net.call(call).unwrap()).unwrap()
    }

    /// The arguments of the first such message, waited for.
    fn message(net: &mut Sockets, name: &str) -> Vec<String> {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(e) = net.poll().into_iter().find(|e| e.message == name) {
                return e.args.iter().map(|a| a.text().to_string()).collect();
            }
            assert!(Instant::now() < deadline, "no {name} came");
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn read_line(net: &mut Sockets, socket: &str) -> String {
        let request = SocketRequest::Read {
            socket: socket.to_string(),
            until: Some(b"\n".to_vec()),
            count: None,
            timeout: Duration::from_secs(5),
        };
        ask(net, request, None)
    }

    #[test]
    #[ignore = "uses the network (this machine only); CI runs it"]
    fn sck_6_datagrams_go_both_ways_on_this_machine() {
        let mut net = Sockets::default();
        // Port 0: the system picks a free one and says which.
        let accept = SocketRequest::Accept {
            port: 0,
            kind: SocketKind::Datagram,
        };
        let port = ask(&mut net, accept, Some("gotDatagram"));
        assert_ne!(port, "0");
        let to = format!("127.0.0.1:{port}");
        let open = SocketRequest::Open {
            to: to.clone(),
            from: "127.0.0.1:0".to_string(),
            kind: SocketKind::Datagram,
        };
        assert_eq!(ask(&mut net, open, None), "");
        let write = |socket: &str, data: &str| SocketRequest::Write {
            socket: socket.to_string(),
            data: data.as_bytes().to_vec(),
        };
        ask(&mut net, write(&to, "ping\n"), None);
        let got = message(&mut net, "gotDatagram");
        assert_eq!(got[1], "ping\n");
        ask(&mut net, write(&got[0], "pong\n"), None);
        assert_eq!(read_line(&mut net, &to), "pong\n");
        // SCK-5
        for (socket, said) in [(to.as_str(), "127.0.0.1"), ("x:1", "not an open socket")] {
            let socket = socket.to_string();
            let address = SocketRequest::Address { socket, peer: true };
            assert_eq!(ask(&mut net, address, None), said);
        }
        ask(&mut net, SocketRequest::Close { socket: port }, None);
        ask(&mut net, SocketRequest::Close { socket: to }, None);
        ask(
            &mut net,
            SocketRequest::Close {
                socket: got[0].clone(),
            },
            None,
        );
        assert_eq!(ask(&mut net, SocketRequest::List, None), "");
    }

    #[cfg(feature = "secure")]
    #[test]
    #[ignore = "uses the network (this machine only); CI runs it"]
    fn sck_3_a_secure_socket_on_this_machine() {
        let mut net = Sockets::default();
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../xt-tls/src/test-certificates/"
        );
        // SCK-7: our own server at the other end.
        let accept = SocketRequest::Accept {
            port: 0,
            kind: SocketKind::Secure(SecureOptions {
                certificate: format!("{folder}server.pem"),
                key: format!("{folder}server-key.pem"),
                ..SecureOptions::default()
            }),
        };
        let (known, clients) = channel();
        // A thread of its own, as the client's handshake waits for it. What
        // it sends first is its port.
        thread::spawn(move || {
            let mut server = Sockets::default();
            let port = ask(&mut server, accept, Some("newClient"));
            known.send(port).unwrap();
            loop {
                for e in server.poll() {
                    if e.message == "newClient" {
                        let socket = e.args[0].text().to_string();
                        let line = read_line(&mut server, &socket);
                        if known.send(line.clone()).is_err() {
                            return;
                        }
                        let data = line.into_bytes();
                        ask(&mut server, SocketRequest::Write { socket, data }, None);
                    }
                }
                thread::sleep(Duration::from_millis(5));
            }
        });
        let port = clients.recv_timeout(Duration::from_secs(5)).unwrap();
        let to = format!("127.0.0.1:{port}");
        let open = |kind| SocketRequest::Open {
            to: to.clone(),
            from: String::new(),
            kind,
        };
        let trusting = SecureOptions {
            verify: true,
            trusted: vec![format!("{folder}root.pem")],
            ..SecureOptions::default()
        };
        let write = |data: &[u8]| SocketRequest::Write {
            socket: to.clone(),
            data: data.to_vec(),
        };
        // Secure from the start, then a plain one made secure.
        let start = open(SocketKind::Secure(trusting.clone()));
        assert_eq!(ask(&mut net, start, Some("opened")), "");
        assert_eq!(message(&mut net, "opened"), [to.as_str()]);
        ask(&mut net, write(b"hello\n"), None);
        assert_eq!(read_line(&mut net, &to), "hello\n");
        ask(&mut net, SocketRequest::Close { socket: to.clone() }, None);
        assert_eq!(ask(&mut net, open(SocketKind::Stream), None), "");
        let socket = to.clone();
        let secure = SocketRequest::Secure {
            socket,
            how: trusting,
        };
        assert_eq!(ask(&mut net, secure, None), "");
        ask(&mut net, write(b"again\n"), None);
        assert_eq!(read_line(&mut net, &to), "again\n");
        ask(&mut net, SocketRequest::Close { socket: to.clone() }, None);
        // The server heard of each once it was secure.
        let heard: Vec<String> = clients.try_iter().collect();
        assert_eq!(heard, ["hello\n", "again\n"]);
        // A certificate no one vouches for: SCK-4, and the socket is closed.
        let doubting = SecureOptions {
            verify: true,
            ..SecureOptions::default()
        };
        let said = ask(&mut net, open(SocketKind::Secure(doubting)), None);
        assert!(said.contains("could not be verified"), "{said}");
        assert_eq!(message(&mut net, "socketError"), [to.clone(), said]);
        assert_eq!(ask(&mut net, SocketRequest::List, None), "");
    }

    #[test]
    #[ignore = "uses the network (this machine only); CI runs it"]
    fn sck_5_this_machines_name_and_side_on_this_machine() {
        let mut net = Sockets::default();
        let accept = SocketRequest::Accept {
            port: 0,
            kind: SocketKind::Stream,
        };
        let port = ask(&mut net, accept, Some("newClient"));
        // `from` chooses this side: a port that was free a moment ago.
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        let ours = free.local_addr().unwrap().to_string();
        drop(free);
        let open = SocketRequest::Open {
            to: format!("127.0.0.1:{port}"),
            from: ours.clone(),
            kind: SocketKind::Stream,
        };
        assert_eq!(ask(&mut net, open, None), "");
        assert_eq!(message(&mut net, "newClient"), [ours]);
        // Closed and opened again at once: news of the one before, which
        // may come late, doesn't close the new one.
        let to = format!("127.0.0.1:{port}");
        for _ in 0..50 {
            let socket = to.clone();
            ask(&mut net, SocketRequest::Close { socket }, None);
            let again = SocketRequest::Open {
                to: to.clone(),
                from: String::new(),
                kind: SocketKind::Stream,
            };
            assert_eq!(ask(&mut net, again, None), "");
            net.poll();
            assert!(ask(&mut net, SocketRequest::List, None).contains(&to));
        }
        // Closing the port ends the thread that listened.
        let number: u16 = port.parse().unwrap();
        ask(&mut net, SocketRequest::Close { socket: port }, None);
        let here = SocketAddr::from(([127, 0, 0, 1], number));
        let deadline = Instant::now() + Duration::from_secs(5);
        while TcpStream::connect_timeout(&here, Duration::from_secs(1)).is_ok() {
            assert!(Instant::now() < deadline, "the port still answers");
            thread::sleep(Duration::from_millis(20));
        }
        let address = "127.0.0.1".to_string();
        let name = ask(&mut net, SocketRequest::NameOf { address }, None);
        assert!(!name.is_empty());
    }
}
