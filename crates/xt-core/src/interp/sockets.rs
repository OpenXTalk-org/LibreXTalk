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
    ["hostaddress", "peeraddress", "hostnametoaddress"]
        .into_iter()
        .find(|w| w.eq_ignore_ascii_case(name))
}

impl Interpreter {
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
            SocketOp::Accept { datagram } => {
                let p = self.pop()?;
                let port = p.trim().parse::<u16>().map_err(|_| {
                    XtError::new(format!("accept needs a port number, not \"{p}\""))
                })?;
                SocketRequest::Accept { port, datagram }
            }
        };
        self.require(Capability::Network, host)?;
        let call = SocketCall {
            request,
            owner: self.event_owner(),
            callback,
        };
        let opens = matches!(kind, SocketOp::Open { .. } | SocketOp::Secure { .. });
        let reads_now = kind == SocketOp::Read && !has_message;
        let gives = reads_now || matches!(kind, SocketOp::Accept { .. });
        match host.socket(call) {
            Pending::Ready(done) => {
                let bytes = done?;
                // What went wrong, which the owner also hears (SCK-4).
                self.result = if opens {
                    Value::from(String::from_utf8_lossy(&bytes).into_owned())
                } else {
                    Value::default()
                };
                if gives {
                    self.push(Value::from(bytes));
                }
                Ok(None)
            }
            Pending::Later if reads_now => Ok(Some(self.wait_for(Waiting::ReadUrl {
                binary: true,
                file: false,
            }))),
            Pending::Later => Err(XtError::new(
                "Internal error: a host must finish this socket command at once",
            )),
        }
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
    /// message])` (SCK-5), for `word`, one of `address_word`'s.
    pub(super) fn address(
        &mut self,
        word: &str,
        args: &[Value],
        host: &mut dyn Host,
    ) -> Result<(), XtError> {
        let looks_up = word == "hostnametoaddress";
        let most = if looks_up { 2 } else { 1 };
        if args.is_empty() || args.len() > most {
            return Err(XtError::new(format!(
                "{word} expects {most} argument(s) but got {}",
                args.len()
            )));
        }
        self.require(Capability::Network, host)?;
        let of = args[0].text().trim().to_string();
        let request = match word {
            "hostnametoaddress" => SocketRequest::Resolve { name: of },
            _ => SocketRequest::Address {
                socket: of,
                peer: word == "peeraddress",
            },
        };
        let owner = self.event_owner();
        let call = SocketCall {
            request,
            owner: owner.clone(),
            callback: None,
        };
        let found = match host.socket(call) {
            Pending::Ready(found) => found,
            Pending::Later => Err(XtError::new("The host can't look up addresses")),
        };
        // A name that isn't found is no error, as in OpenXTalk: `the
        // result` says so.
        let (said, result) = match found {
            Ok(bytes) => (String::from_utf8_lossy(&bytes).into_owned(), String::new()),
            Err(e) if looks_up => (String::new(), e.message),
            Err(e) => return Err(e),
        };
        self.result = Value::from(result);
        match args
            .get(1)
            .map(|m| m.text().trim())
            .filter(|m| !m.is_empty())
        {
            Some(message) => {
                self.host_event(HostEvent {
                    target: owner,
                    message: message.to_string(),
                    args: vec![said.into()],
                });
                self.push("");
            }
            None => self.push(said),
        }
        Ok(())
    }
}
