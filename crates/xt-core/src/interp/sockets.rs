//! Sockets (SCK-1 to SCK-5): the commands, which the host carries out, and
//! the functions that give a socket's or a name's address.

use std::time::Duration;

use super::{Capability, Flow, Host, HostEvent, Interpreter, Pending, Waiting};
use super::{SecureOptions, SocketCall, SocketKind, SocketRequest};
use crate::compile::SocketOp;
use crate::error::XtError;
use crate::value::Value;

/// Is this one of the functions that give an address (SCK-5)? In small
/// letters.
pub(crate) fn address_word(name: &str) -> Option<&'static str> {
    [
        "hostaddress",
        "peeraddress",
        "hostnametoaddress",
        "hostaddresstoname",
    ]
    .into_iter()
    .find(|w| w.eq_ignore_ascii_case(name))
}

/// What a socket request's answer is for.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum SocketGives {
    /// Nothing but that it was done.
    Nothing,
    /// `open`, `secure`: what went wrong, if anything, for `the result`.
    Result,
    /// A read that waited: the data, for `it`.
    Data,
    /// `accept`: the port, for `it`, or what went wrong.
    Port,
    /// A function's value.
    Value,
    /// `the openSockets`: none where there are no sockets.
    List,
    /// A lookup's value; what went wrong goes in `the result`. With a
    /// message, the value is sent to this object instead.
    Found(Option<(String, String)>),
}

impl Interpreter {
    /// Ask the host, which answers now or later (the page asks the app).
    fn ask_socket(
        &mut self,
        request: SocketRequest,
        callback: Option<String>,
        gives: SocketGives,
        host: &mut dyn Host,
    ) -> Result<Option<Flow>, XtError> {
        let call = SocketCall {
            request,
            owner: self.event_owner(),
            callback,
        };
        match host.socket(call) {
            Pending::Ready(done) => self.socket_done(gives, done).map(|()| None),
            Pending::Later => Ok(Some(self.wait_for(Waiting::Socket(gives)))),
        }
    }

    /// The host answered.
    pub(super) fn socket_done(
        &mut self,
        gives: SocketGives,
        done: Result<Vec<u8>, XtError>,
    ) -> Result<(), XtError> {
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        // A name that isn't found is no error, as in OpenXTalk: `the
        // result` says so.
        let (bytes, problem) = match (done, &gives) {
            (Err(e), SocketGives::Found(_)) => (Vec::new(), e.message),
            (Err(_), SocketGives::List) => (Vec::new(), String::new()),
            (done, _) => (done?, String::new()),
        };
        match gives {
            SocketGives::Nothing => self.result = Value::default(),
            // What went wrong, which the owner also hears (SCK-4).
            SocketGives::Result => self.result = Value::from(text(&bytes)),
            SocketGives::Data => {
                self.result = Value::default();
                self.push(Value::from(bytes));
            }
            SocketGives::Port => {
                let said = text(&bytes);
                let (port, problem) = match said.parse::<u16>() {
                    Ok(_) => (said, String::new()),
                    Err(_) => (String::new(), said),
                };
                self.result = Value::from(problem);
                self.push(port);
            }
            SocketGives::Value | SocketGives::List => self.push(text(&bytes)),
            SocketGives::Found(message) => {
                self.result = Value::from(problem);
                match message {
                    Some((target, message)) => {
                        self.host_event(HostEvent {
                            target,
                            message,
                            args: vec![text(&bytes).into()],
                        });
                        self.push("");
                    }
                    None => self.push(text(&bytes)),
                }
            }
        }
        Ok(())
    }

    /// `the openSockets` (SCK-1).
    pub(super) fn open_sockets(&mut self, host: &mut dyn Host) -> Result<Option<Flow>, XtError> {
        self.ask_socket(SocketRequest::List, None, SocketGives::List, host)
    }

    /// A socket command, its values on the stack.
    pub(super) fn socket_op(
        &mut self,
        kind: SocketOp,
        has_until: bool,
        has_count: bool,
        has_message: bool,
        host: &mut dyn Host,
    ) -> Result<Option<Flow>, XtError> {
        let callback = if has_message { Some(self.pop()?) } else { None };
        let count = if has_count {
            let n = self.pop()?;
            Some(n.trim().parse::<usize>().map_err(|_| {
                XtError::new(format!("read for needs a number of bytes, not \"{n}\""))
            })?)
        } else {
            None
        };
        let until = if has_until {
            Some(crate::value::text_bytes(&self.pop()?).into_owned())
        } else {
            None
        };
        let request = match kind {
            SocketOp::Open { datagram, secure } => {
                let kind = match secure {
                    Some(verify) => SocketKind::Secure(self.secure_options(verify)?),
                    None if datagram => SocketKind::Datagram,
                    None => SocketKind::Stream,
                };
                let from = self.pop()?;
                let to = self.pop()?;
                SocketRequest::Open { to, from, kind }
            }
            SocketOp::Secure { verify } => {
                let how = self.secure_options(verify)?;
                let socket = self.pop()?;
                SocketRequest::Secure { socket, how }
            }
            SocketOp::Close => SocketRequest::Close {
                socket: self.pop()?,
            },
            SocketOp::Write => {
                let socket = self.pop()?;
                let data = self.pop_value()?.bytes().into_owned();
                SocketRequest::Write { socket, data }
            }
            SocketOp::Read => {
                let ms = self.hints.get("sockettimeoutinterval");
                let ms = ms.and_then(|t| t.parse::<f64>().ok()).unwrap_or(10_000.0);
                SocketRequest::Read {
                    socket: self.pop()?,
                    until,
                    count,
                    timeout: Duration::from_millis(ms as u64),
                }
            }
            SocketOp::Accept { datagram, secure } => {
                let kind = match secure {
                    Some(verify) => SocketKind::Secure(self.secure_options(verify)?),
                    None if datagram => SocketKind::Datagram,
                    None => SocketKind::Stream,
                };
                let p = self.pop()?;
                let port = p.trim().parse::<u16>().map_err(|_| {
                    XtError::new(format!("accept needs a port number, not \"{p}\""))
                })?;
                SocketRequest::Accept { port, kind }
            }
        };
        self.require(Capability::Network, host)?;
        let gives = match kind {
            SocketOp::Open { .. } | SocketOp::Secure { .. } => SocketGives::Result,
            SocketOp::Accept { .. } => SocketGives::Port,
            SocketOp::Read if !has_message => SocketGives::Data,
            _ => SocketGives::Nothing,
        };
        self.ask_socket(request, callback, gives, host)
    }

    /// The host to verify, the certificate, and the key, from the stack; and
    /// `the sslCertificates` (SCK-3).
    fn secure_options(&mut self, verify: bool) -> Result<SecureOptions, XtError> {
        let key = self.pop()?;
        let certificate = self.pop()?;
        let host = self.pop()?;
        let trusted = self.hints.get("sslcertificates");
        let trusted = trusted.cloned().unwrap_or_default();
        Ok(SecureOptions {
            verify,
            host,
            trusted: trusted.lines().map(str::to_string).collect(),
            certificate,
            key,
        })
    }

    /// `hostAddress(s)`, `peerAddress(s)`, `hostNameToAddress(name [,
    /// message])`, `hostAddressToName(address)` (SCK-5), for `word`, one of
    /// `address_word`'s.
    pub(super) fn address(
        &mut self,
        word: &str,
        args: &[Value],
        host: &mut dyn Host,
    ) -> Result<Option<Flow>, XtError> {
        let most = if word == "hostnametoaddress" { 2 } else { 1 };
        if args.is_empty() || args.len() > most {
            return Err(XtError::new(format!(
                "{word} expects {most} argument(s) but got {}",
                args.len()
            )));
        }
        self.require(Capability::Network, host)?;
        let of = args[0].text().trim().to_string();
        let message = args.get(1).map(|m| m.text().trim().to_string());
        let message = message.filter(|m| !m.is_empty());
        let found = SocketGives::Found(message.map(|m| (self.event_owner(), m)));
        let (request, gives) = match word {
            "hostnametoaddress" => (SocketRequest::Resolve { name: of }, found),
            "hostaddresstoname" => (SocketRequest::NameOf { address: of }, found),
            _ => {
                let peer = word == "peeraddress";
                (
                    SocketRequest::Address { socket: of, peer },
                    SocketGives::Value,
                )
            }
        };
        self.ask_socket(request, None, gives, host)
    }
}

impl SocketCall {
    /// As one line of text (`foreign::to_wire`), for a host in another
    /// program: what to do, for whom, the callback, then what it is about.
    pub fn to_wire(&self) -> String {
        let text = |s: &str| Value::from(s);
        let kind = |kind: &SocketKind| match kind {
            SocketKind::Stream => vec![text("stream")],
            SocketKind::Datagram => vec![text("datagram")],
            SocketKind::Secure(how) => [vec![text("secure")], how.values()].concat(),
        };
        let (name, mut about) = match &self.request {
            SocketRequest::Open { to, from, kind: k } => {
                ("open", [vec![text(to), text(from)], kind(k)].concat())
            }
            SocketRequest::Secure { socket, how } => {
                ("secure", [vec![text(socket)], how.values()].concat())
            }
            SocketRequest::Close { socket } => ("close", vec![text(socket)]),
            SocketRequest::Write { socket, data } => {
                ("write", vec![text(socket), data.clone().into()])
            }
            SocketRequest::Read {
                socket,
                until,
                count,
                timeout,
            } => (
                "read",
                vec![
                    text(socket),
                    text(&timeout.as_millis().to_string()),
                    text(&count.map(|n| n.to_string()).unwrap_or_default()),
                    until.clone().unwrap_or_default().into(),
                ],
            ),
            SocketRequest::Accept { port, kind: k } => {
                ("accept", [vec![text(&port.to_string())], kind(k)].concat())
            }
            SocketRequest::Address { socket, peer } => {
                let side = if *peer { "peer" } else { "host" };
                ("address", vec![text(socket), text(side)])
            }
            SocketRequest::Resolve { name } => ("resolve", vec![text(name)]),
            SocketRequest::NameOf { address } => ("nameOf", vec![text(address)]),
            SocketRequest::List => ("list", Vec::new()),
        };
        let callback = self.callback.as_deref().unwrap_or_default();
        let mut all = vec![text(name), text(&self.owner), text(callback)];
        all.append(&mut about);
        crate::foreign::to_wire(&all)
    }

    /// The call in a line from [`SocketCall::to_wire`].
    pub fn from_wire(line: &str) -> Result<SocketCall, XtError> {
        let values = crate::foreign::from_wire(line)?;
        // What isn't there reads as empty.
        let text = |n: usize| {
            values
                .get(n)
                .map(|v| v.text().to_string())
                .unwrap_or_default()
        };
        let bytes = |n: usize| {
            values
                .get(n)
                .map(|v| v.bytes().into_owned())
                .unwrap_or_default()
        };
        let options = |n: usize| SecureOptions {
            verify: text(n) == "true",
            host: text(n + 1),
            trusted: text(n + 2).lines().map(str::to_string).collect(),
            certificate: text(n + 3),
            key: text(n + 4),
        };
        let kind = |n: usize| match text(n).as_str() {
            "datagram" => SocketKind::Datagram,
            "secure" => SocketKind::Secure(options(n + 1)),
            _ => SocketKind::Stream,
        };
        let request = match text(0).as_str() {
            "open" => SocketRequest::Open {
                to: text(3),
                from: text(4),
                kind: kind(5),
            },
            "secure" => SocketRequest::Secure {
                socket: text(3),
                how: options(4),
            },
            "close" => SocketRequest::Close { socket: text(3) },
            "write" => SocketRequest::Write {
                socket: text(3),
                data: bytes(4),
            },
            "read" => SocketRequest::Read {
                socket: text(3),
                timeout: Duration::from_millis(text(4).parse().unwrap_or(10_000)),
                count: text(5).parse().ok(),
                until: Some(bytes(6)).filter(|u| !u.is_empty()),
            },
            "accept" => SocketRequest::Accept {
                port: text(3).parse().unwrap_or(0),
                kind: kind(4),
            },
            "address" => SocketRequest::Address {
                socket: text(3),
                peer: text(4) == "peer",
            },
            "resolve" => SocketRequest::Resolve { name: text(3) },
            "nameOf" => SocketRequest::NameOf { address: text(3) },
            "list" => SocketRequest::List,
            other => {
                return Err(XtError::new(format!("There is no socket command {other}")));
            }
        };
        Ok(SocketCall {
            request,
            owner: text(1),
            callback: Some(text(2)).filter(|c| !c.is_empty()),
        })
    }
}

impl SecureOptions {
    /// In the order `SocketCall::from_wire` reads them.
    fn values(&self) -> Vec<Value> {
        let verify = if self.verify { "true" } else { "false" };
        let trusted = self.trusted.join("\n");
        [verify, &self.host, &trusted, &self.certificate, &self.key]
            .into_iter()
            .map(Value::from)
            .collect()
    }
}
