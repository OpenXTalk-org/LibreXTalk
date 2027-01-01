//! The open ports of `xt` and the native app.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use crate::player::Player;

use xt_core::foreign::{self, ForeignCall, Handles};
use xt_core::{HostEvent, Value, XtError};

#[cfg(all(feature = "ports", any(target_os = "macos", target_os = "windows")))]
#[path = "system.rs"]
mod backend;
#[cfg(all(feature = "ports", target_os = "linux"))]
#[path = "linux.rs"]
mod backend;
#[cfg(not(all(
    feature = "ports",
    any(target_os = "macos", target_os = "windows", target_os = "linux")
)))]
#[path = "none.rs"]
mod backend;

/// As many messages as an input keeps for a script that doesn't collect
/// them; then the oldest go, so a forgotten port can't fill the memory.
const MOST_WAITING: usize = 10_000;

/// A message that came in by a port with a callback (MID-6).
#[derive(Debug, Clone, PartialEq)]
pub struct Arrival {
    /// The object whose script opened the port.
    pub target: String,
    pub callback: String,
    pub port: u64,
    /// Seconds since the message before it; 0 for the first.
    pub delta: f64,
    /// None when it is a take played to the port that came to its end.
    pub bytes: Vec<u8>,
}

impl Arrival {
    /// The message the engine sends, which the library's own handler takes.
    pub fn event(&self) -> HostEvent {
        HostEvent {
            target: self.target.clone(),
            message: "xtMidiArrived".into(),
            args: vec![
                self.callback.as_str().into(),
                self.port.to_string().into(),
                self.delta.to_string().into(),
                xt_core::base64::encode(&self.bytes).into(),
            ],
        }
    }
}

/// Told of each arrival at once, on the system's own thread.
type Listener = Arc<dyn Fn(Arrival) + Send + Sync>;

/// What an input shares with the system's thread that fills it.
#[derive(Default)]
struct Inbox {
    waiting: VecDeque<(f64, Vec<u8>)>,
    /// When the message before came, in microseconds.
    last: Option<u64>,
    take: Option<Take>,
    sysex: Ignored,
    time: Ignored,
    sensing: Ignored,
}

/// What arrives while a script records (MID-11). Nothing in it is dropped:
/// it was asked for.
struct Take {
    started: Instant,
    /// Milliseconds since it started, and the message.
    events: Vec<(f64, Vec<u8>)>,
}

/// Ignored until a script asks for it, as RtMidi does: a clock alone is 24
/// messages a beat.
struct Ignored(bool);

impl Default for Ignored {
    fn default() -> Self {
        Ignored(true)
    }
}

impl Inbox {
    fn ignores(&self, bytes: &[u8]) -> bool {
        match bytes.first() {
            Some(0xF0) => self.sysex.0,
            Some(0xF1 | 0xF8) => self.time.0,
            Some(0xFE) => self.sensing.0,
            Some(_) => false,
            None => true,
        }
    }

    /// The seconds since the message before.
    fn since(&mut self, now: u64) -> f64 {
        let before = self.last.replace(now).unwrap_or(now);
        now.saturating_sub(before) as f64 / 1_000_000.0
    }
}

/// A lock is "poisoned" when a thread failed while it had it; what it guards
/// is still good to use.
fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

enum Port {
    Out {
        /// What is playing to it. Before the port itself, as the fields go
        /// in this order and its last notes still have to be ended.
        playing: Option<Playing>,
        port: Arc<Mutex<backend::Output>>,
    },
    In {
        inbox: Arc<Mutex<Inbox>>,
        /// Whom to tell: the object and its handler.
        callback: Option<(String, String)>,
        /// Dropping it closes the port.
        _open: backend::Input,
    },
}

struct Playing {
    player: Player,
    /// Whom to tell of its end, if `poll` is to.
    callback: Option<(String, String)>,
}

/// Which port to open.
pub(crate) enum Which<'a> {
    Number(usize),
    Named(&'a str),
    /// One of our own, which other programs see by this name.
    Virtual(&'a str),
}

impl<'a> Which<'a> {
    fn read(virtual_port: bool, text: &'a str) -> Self {
        match text.trim().parse() {
            _ if virtual_port => Which::Virtual(text),
            Ok(number) => Which::Number(number),
            Err(_) => Which::Named(text),
        }
    }

    /// Its place among the ports there are.
    pub(crate) fn find(&self, names: &[String]) -> Result<usize, String> {
        let found = match self {
            Which::Number(n) => (*n < names.len()).then_some(*n),
            Which::Named(name) => names.iter().position(|n| n.eq_ignore_ascii_case(name)),
            Which::Virtual(_) => None,
        };
        found.ok_or_else(|| match self {
            Which::Number(n) => format!("There is no MIDI port {n}"),
            Which::Named(name) | Which::Virtual(name) => {
                format!("There is no MIDI port \"{name}\"")
            }
        })
    }
}

#[derive(Default)]
pub struct Ports {
    open: Handles<Port>,
    error: String,
    listener: Option<Listener>,
}

impl Ports {
    /// Be told of messages for a callback as they come, instead of asking
    /// with `poll`. For ports opened from now on.
    pub fn listen(&mut self, listener: impl Fn(Arrival) + Send + Sync + 'static) {
        self.listener = Some(Arc::new(listener));
    }

    /// Close every port, as when the scripts that opened them are gone.
    pub fn close_all(&mut self) {
        self.open.retain(|_| false);
    }

    /// Whether a callback may still be told something (SCK-2).
    pub fn expects_events(&self) -> bool {
        let told = |p: &Port| {
            matches!(
                p,
                Port::In {
                    callback: Some(_),
                    ..
                }
            )
        };
        // `xt` must not end before the music does.
        if self.is_playing() {
            return true;
        }
        self.open.iter().any(|(_, p)| told(p))
    }

    fn is_playing(&self) -> bool {
        let plays = |p: &Port| {
            // One that has finished still has someone to tell.
            matches!(p, Port::Out { playing: Some(p), .. }
                if !p.player.finished() || p.callback.is_some())
        };
        self.open.iter().any(|(_, p)| plays(p))
    }

    /// What arrived for callbacks since the last time, oldest first.
    pub fn poll(&mut self) -> Vec<HostEvent> {
        let mut events = Vec::new();
        let numbers: Vec<u64> = self.open.iter().map(|(n, _)| n).collect();
        for port in numbers {
            let Some(Port::Out { playing, .. }) = self.open.get_mut(port) else {
                continue;
            };
            let ended = playing.as_mut().filter(|p| p.player.finished());
            if let Some((target, callback)) = ended.and_then(|p| p.callback.take()) {
                let end = Arrival {
                    target,
                    callback,
                    port,
                    delta: 0.0,
                    bytes: Vec::new(),
                };
                events.push(end.event());
            }
        }
        for (number, port) in self.open.iter() {
            let Port::In {
                inbox,
                callback: Some((target, callback)),
                ..
            } = port
            else {
                continue;
            };
            for (delta, bytes) in lock(inbox).waiting.drain(..) {
                let (target, callback) = (target.clone(), callback.clone());
                let arrival = Arrival {
                    target,
                    callback,
                    port: number,
                    delta,
                    bytes,
                };
                events.push(arrival.event());
            }
        }
        events
    }

    /// A call as text, as the native app's page sends it.
    pub fn call_by_wire(&mut self, name: &str, args: &str) -> Result<String, XtError> {
        let known = crate::FUNCTIONS.iter().find(|f| f.name == name);
        let known = known.ok_or_else(|| XtError::new(format!("{name} isn't a MIDI function")))?;
        let answer = self.call(&ForeignCall {
            library: crate::LIBRARY,
            name: known.name,
            args: foreign::from_wire(args)?,
        });
        Ok(foreign::answer_to_wire(&answer))
    }

    /// A failure is an outcome, kept for `midiLastError`, never an error
    /// that stops the script (MID-3).
    pub fn call(&mut self, call: &ForeignCall) -> Result<Value, XtError> {
        if call.name == "xtMidiError" {
            return Ok(self.error.as_str().into());
        }
        let done = self.answer(call);
        self.error = done.as_ref().err().cloned().unwrap_or_default();
        Ok(done.unwrap_or_else(|_| match call.name {
            "xtMidiOpen" => "0".into(),
            "xtMidiSend" => "false".into(),
            _ => "".into(),
        }))
    }

    fn answer(&mut self, call: &ForeignCall) -> Result<Value, String> {
        let text = |n: usize| {
            call.args
                .get(n)
                .map(|v| v.text().to_string())
                .unwrap_or_default()
        };
        let number = || text(0).trim().parse::<u64>().unwrap_or(0);
        let not_open = || format!("There is no open MIDI port {}", text(0));
        match call.name {
            "xtMidiPorts" => Ok(backend::names(text(0) == "in")?.join("\n").into()),
            "xtMidiOpen" => {
                let kind = text(0);
                let which = text(1);
                let which = Which::read(kind.starts_with("virtual"), &which);
                let port = match kind.ends_with(['t', 'T']) {
                    true => Port::Out {
                        playing: None,
                        port: Arc::new(Mutex::new(backend::Output::open(&which)?)),
                    },
                    false => self.open_input(&which, text(2), text(3))?,
                };
                Ok(self.open.add(port).to_string().into())
            }
            "xtMidiSend" => {
                let bytes = call
                    .args
                    .get(1)
                    .map(|v| v.bytes().into_owned())
                    .unwrap_or_default();
                match self.open.get_mut(number()) {
                    Some(Port::Out { port, .. }) => lock(port).send(&bytes)?,
                    Some(Port::In { .. }) => return Err("That MIDI port is an input".into()),
                    None => return Err(not_open()),
                }
                Ok("true".into())
            }
            "xtMidiWaiting" => match self.open.get(number()) {
                Some(Port::In { inbox, .. }) => {
                    let line = |(delta, bytes): (f64, Vec<u8>)| {
                        format!("{delta} {}", xt_core::base64::encode(&bytes))
                    };
                    let lines: Vec<String> = lock(inbox).waiting.drain(..).map(line).collect();
                    Ok(lines.join("\n").into())
                }
                Some(Port::Out { .. }) => Err("That MIDI port is an output".into()),
                None => Err(not_open()),
            },
            "xtMidiRecord" => match self.open.get(number()) {
                Some(Port::In { inbox, .. }) => {
                    lock(inbox).take = Some(Take {
                        started: Instant::now(),
                        events: Vec::new(),
                    });
                    Ok("".into())
                }
                Some(Port::Out { .. }) => Err("That MIDI port is an output".into()),
                None => Err(not_open()),
            },
            "xtMidiRecorded" => match self.open.get(number()) {
                Some(Port::In { inbox, .. }) => {
                    let take = lock(inbox).take.take();
                    let take = take.ok_or("Nothing is being recorded from that MIDI port")?;
                    let line = |(time, bytes): &(f64, Vec<u8>)| {
                        format!("{time} {}", xt_core::base64::encode(bytes))
                    };
                    let lines: Vec<String> = take.events.iter().map(line).collect();
                    Ok(lines.join("\n").into())
                }
                Some(Port::Out { .. }) => Err("That MIDI port is an output".into()),
                None => Err(not_open()),
            },
            "xtMidiPlay" => {
                let take = read_take(&text(1))?;
                let tell = (!text(3).is_empty()).then(|| (text(2), text(3)));
                let listener = self.listener.clone();
                let number = number();
                match self.open.get_mut(number) {
                    Some(Port::Out { playing, port }) => {
                        // The one before ends first, with its notes.
                        *playing = None;
                        let output = Arc::clone(port);
                        // A message that fails is left out, as the take
                        // must go on.
                        let send = move |bytes: &[u8]| {
                            let _ = lock(&output).send(bytes);
                        };
                        let told = tell.clone().zip(listener.clone());
                        let done = move || {
                            if let Some(((target, callback), listener)) = told {
                                listener(Arrival {
                                    target,
                                    callback,
                                    port: number,
                                    delta: 0.0,
                                    bytes: Vec::new(),
                                });
                            }
                        };
                        *playing = Some(Playing {
                            player: Player::start(take, send, done),
                            callback: tell.filter(|_| listener.is_none()),
                        });
                        Ok("".into())
                    }
                    Some(Port::In { .. }) => Err("That MIDI port is an input".into()),
                    None => Err(not_open()),
                }
            }
            "xtMidiStop" => match self.open.get_mut(number()) {
                Some(Port::Out { playing, .. }) => {
                    *playing = None;
                    Ok("".into())
                }
                Some(Port::In { .. }) => Err("That MIDI port is an input".into()),
                None => Err(not_open()),
            },
            "xtMidiPlaying" => {
                let plays = matches!(self.open.get(number()),
                    Some(Port::Out { playing: Some(p), .. }) if !p.player.finished());
                Ok(plays.to_string().into())
            }
            "xtMidiIgnore" => match self.open.get(number()) {
                Some(Port::In { inbox, .. }) => {
                    let mut inbox = lock(inbox);
                    inbox.sysex.0 = text(1) == "true";
                    inbox.time.0 = text(2) == "true";
                    inbox.sensing.0 = text(3) == "true";
                    Ok("".into())
                }
                Some(Port::Out { .. }) => Err("That MIDI port is an output".into()),
                None => Err(not_open()),
            },
            // Closing one that isn't open does nothing.
            "xtMidiClose" => {
                self.open.remove(number());
                Ok("".into())
            }
            name => Err(format!("{name} isn't a MIDI function")),
        }
    }

    fn open_input(
        &mut self,
        which: &Which,
        target: String,
        callback: String,
    ) -> Result<Port, String> {
        let inbox = Arc::new(Mutex::new(Inbox::default()));
        let callback = (!callback.is_empty()).then_some((target, callback));
        // The port this will be: numbers go up by one.
        let port = self.open.next();
        let tell = callback.clone().zip(self.listener.clone());
        let filled = Arc::clone(&inbox);
        // Runs on the system's thread, so it only notes what came.
        let arrived = move |now: u64, bytes: &[u8]| {
            let mut inbox = lock(&filled);
            if inbox.ignores(bytes) {
                return;
            }
            let (delta, bytes) = (inbox.since(now), bytes.to_vec());
            if let Some(take) = &mut inbox.take {
                let time = take.started.elapsed().as_micros() as f64 / 1000.0;
                take.events.push((time, bytes.clone()));
            }
            if let Some(((target, callback), listener)) = &tell {
                let (target, callback) = (target.clone(), callback.clone());
                return listener(Arrival {
                    target,
                    callback,
                    port,
                    delta,
                    bytes,
                });
            }
            if inbox.waiting.len() >= MOST_WAITING {
                inbox.waiting.pop_front();
            }
            inbox.waiting.push_back((delta, bytes));
        };
        Ok(Port::In {
            _open: backend::Input::open(which, arrived)?,
            inbox,
            callback,
        })
    }
}

/// Lines of milliseconds, a space, and a message in base64, as a take.
fn read_take(lines: &str) -> Result<Vec<(f64, Vec<u8>)>, String> {
    let one = |line: &str| {
        let (time, code) = line.split_once(' ')?;
        let time = time.parse::<f64>().ok();
        // A day is long enough, and keeps the clock from overflowing.
        let time = time.filter(|t| (0.0..=86_400_000.0).contains(t))?;
        Some((time, xt_core::base64::decode(code).ok()?))
    };
    let take: Option<Vec<_>> = lines.lines().map(one).collect();
    take.ok_or_else(|| "That isn't a take".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(ports: &mut Ports, name: &'static str, args: &[&str]) -> String {
        let args = args.iter().map(|a| Value::from(*a)).collect();
        let call = ForeignCall {
            library: crate::LIBRARY,
            name,
            args,
        };
        ports.call(&call).unwrap().text().to_string()
    }

    #[test]
    fn mid_3_a_port_that_is_not_there_gives_zero_and_the_reason() {
        let mut ports = Ports::default();
        assert_eq!(
            call(&mut ports, "xtMidiOpen", &["out", "9999", "", ""]),
            "0"
        );
        assert_ne!(call(&mut ports, "xtMidiError", &[]), "");
        assert_eq!(call(&mut ports, "xtMidiSend", &["7", "x"]), "false");
        assert_eq!(
            call(&mut ports, "xtMidiError", &[]),
            "There is no open MIDI port 7"
        );
        // The next one that works forgets it.
        call(&mut ports, "xtMidiClose", &["7"]);
        assert_eq!(call(&mut ports, "xtMidiError", &[]), "");
    }

    #[test]
    fn mid_7_an_input_ignores_sysex_time_and_sensing_at_first() {
        let mut inbox = Inbox::default();
        let ignored = |inbox: &Inbox, first| inbox.ignores(&[first, 0]);
        for first in [0xF0, 0xF1, 0xF8, 0xFE] {
            assert!(ignored(&inbox, first));
        }
        for first in [0x90, 0xB0, 0xF2, 0xFA, 0xFC] {
            assert!(!ignored(&inbox, first));
        }
        inbox.time.0 = false;
        assert!(!ignored(&inbox, 0xF8) && ignored(&inbox, 0xF0));
        assert_eq!(inbox.since(5_000_000), 0.0);
        assert_eq!(inbox.since(5_250_000), 0.25);
    }

    #[test]
    fn mid_2_a_port_by_number_or_name() {
        let names = ["Keys".to_string(), "Synth".to_string()];
        assert_eq!(Which::read(false, "1").find(&names), Ok(1));
        assert_eq!(Which::read(false, "synth").find(&names), Ok(1));
        assert!(Which::read(false, "2").find(&names).is_err());
        assert!(matches!(Which::read(true, "1"), Which::Virtual("1")));
    }

    /// Between two ports of our own: nothing plugged in, no sound made.
    /// Needs the system's MIDI service, which a test machine may not have.
    #[test]
    #[cfg(all(unix, feature = "ports"))]
    #[cfg_attr(
        not(target_os = "macos"),
        ignore = "needs ALSA's sequencer, which CI starts for it"
    )]
    fn mid_4_a_virtual_port_carries_messages() {
        let mut ports = Ports::default();
        let name = format!("xt test {}", std::process::id());
        let input = call(
            &mut ports,
            "xtMidiOpen",
            &["virtualIn", &name, "card 1", "got"],
        );
        assert_ne!(input, "0", "{}", call(&mut ports, "xtMidiError", &[]));
        let output = call(&mut ports, "xtMidiOpen", &["out", &name, "", ""]);
        assert_ne!(output, "0", "{}", call(&mut ports, "xtMidiError", &[]));
        assert!(ports.expects_events());
        // MID-11: the clock starts with the take, not with the port.
        std::thread::sleep(std::time::Duration::from_millis(300));
        call(&mut ports, "xtMidiRecord", &[&input]);
        std::thread::sleep(std::time::Duration::from_millis(100));
        for bytes in [vec![0x90, 60, 64], vec![0xF8], vec![0x80, 60, 0]] {
            let args = vec![Value::from(output.as_str()), Value::from(bytes)];
            let sent = ports.call(&ForeignCall {
                library: crate::LIBRARY,
                name: "xtMidiSend",
                args,
            });
            assert_eq!(sent.unwrap().text(), "true");
        }
        let mut events = Vec::new();
        for _ in 0..100 {
            events.extend(ports.poll());
            if events.len() >= 2 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let bytes: Vec<String> = events
            .iter()
            .map(|e| e.args[3].text().to_string())
            .collect();
        let coded = |b: &[u8]| xt_core::base64::encode(b);
        assert_eq!(bytes, [coded(&[0x90, 60, 64]), coded(&[0x80, 60, 0])]);
        // The take has them too, though a callback was told.
        let take = call(&mut ports, "xtMidiRecorded", &[&input]);
        let took: Vec<&str> = take.split_whitespace().collect();
        assert_eq!([took[1], took[3]], [bytes[0].as_str(), bytes[1].as_str()]);
        let first: f64 = took[0].parse().unwrap();
        assert!((100.0..300.0).contains(&first), "{take}");
        // MID-14: and it can be played again. The port has a callback, which
        // is told of the notes, and then of the end.
        call(
            &mut ports,
            "xtMidiPlay",
            &[&output, &take, "card 1", "over"],
        );
        assert_eq!(call(&mut ports, "xtMidiPlaying", &[&output]), "true");
        let mut told = Vec::new();
        for _ in 0..100 {
            told.extend(ports.poll());
            if told.len() >= 3 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let mut told: Vec<&str> = told.iter().map(|e| e.args[3].text()).collect();
        told.sort_unstable();
        assert_eq!(told, ["", &coded(&[0x80, 60, 0]), &coded(&[0x90, 60, 64])]);
        assert_eq!(call(&mut ports, "xtMidiPlaying", &[&output]), "false");
        call(&mut ports, "xtMidiClose", &[&input]);
        assert!(!ports.expects_events());
    }
}
