//! Sockets on a thread of their own, for the native app (SCK-8): its window
//! must never wait for the network. Nothing here looks again and again: the
//! thread sleeps until there is a command, or something arrived.

use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::thread;

use xt_core::{HostEvent, SocketCall, XtError};

use crate::Sockets;

/// Gets a command's answer, or the error that stops the script.
type Answer = Box<dyn FnOnce(Result<Vec<u8>, XtError>) + Send>;

enum Work {
    Call(Box<SocketCall>, Answer),
    /// A reading thread has something.
    Arrived,
    Stop,
}

/// Dropping it closes every socket.
pub struct Background {
    work: Sender<Work>,
}

impl Background {
    /// `tell` gets each event, on that thread.
    pub fn start(tell: impl Fn(HostEvent) + Send + 'static) -> Self {
        let (work, todo) = channel();
        let arrived = work.clone();
        thread::spawn(move || {
            let mut sockets = Sockets::waking(Arc::new(move || {
                // The thread may have ended; then no one needs to know.
                let _ = arrived.send(Work::Arrived);
            }));
            for work in todo {
                match work {
                    Work::Call(call, answer) => answer(sockets.call(*call)),
                    Work::Arrived => {}
                    Work::Stop => break,
                }
                sockets.poll().into_iter().for_each(&tell);
            }
        });
        Background { work }
    }

    pub fn call(&self, call: SocketCall, answer: Answer) {
        let _ = self.work.send(Work::Call(Box::new(call), answer));
    }
}

impl Drop for Background {
    fn drop(&mut self) {
        let _ = self.work.send(Work::Stop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use xt_core::{SocketKind, SocketRequest};

    /// No network: an address that can't be read is refused at once.
    #[test]
    fn sck_8_answers_and_events_come_from_the_thread() {
        let (events, heard) = channel();
        let background = Background::start(move |e| {
            let why = e.args[1].text().to_string();
            drop(events.send((e.message, e.target, why)));
        });
        let (answers, said) = channel();
        let request = SocketRequest::Open {
            to: "no port".to_string(),
            from: String::new(),
            kind: SocketKind::Stream,
        };
        let call = SocketCall {
            request,
            owner: "card id 1".to_string(),
            callback: None,
        };
        background.call(call, Box::new(move |a| drop(answers.send(a))));
        let wait = Duration::from_secs(5);
        let why = said.recv_timeout(wait).unwrap().unwrap();
        let event = heard.recv_timeout(wait).unwrap();
        let why = String::from_utf8(why).unwrap();
        assert_eq!(event, ("socketError".into(), "card id 1".into(), why));
        // Gone: nothing holds the channel's other end any more.
        drop(background);
        assert!(heard.recv_timeout(wait).is_err());
    }
}
