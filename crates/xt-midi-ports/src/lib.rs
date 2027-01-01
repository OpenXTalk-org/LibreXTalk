//! Live MIDI (MID-1 to MID-8), a library outside the engine (FGN-1): the
//! ports of the keyboards, synthesizers, and programs on this computer.
//!
//! Only raw messages cross here. What the bytes mean, and the handlers
//! scripts use (named as in Seth Morrow's midixt), are in
//! `xt-core/src/stdlib/midi.xt`, the same for every host. A web page's ports
//! are in `web/midi.mjs`. Playing a tune is another crate, `xt-midi`.

use xt_core::foreign::ForeignFn;
use xt_core::Interpreter;

#[cfg(feature = "system")]
mod player;
#[cfg(feature = "system")]
mod ports;
#[cfg(feature = "system")]
pub use ports::{Arrival, Ports};

/// The library's name in a `ForeignCall`.
pub const LIBRARY: &str = "midiPorts";

const fn function(name: &'static str) -> ForeignFn {
    ForeignFn {
        name,
        synonym: name,
        files: false,
        path: None,
        variables: None,
    }
}

/// - `xtMidiPorts(kind)`: the names of the `in` or `out` ports, one a line.
/// - `xtMidiOpen(kind, which, target, callback)`: a port's number, or 0.
///   `kind` is `in`, `out`, `virtualIn`, or `virtualOut`; `which` a port's
///   place in the list, from 0, or its name, or a virtual port's own name.
///   With a callback, each message that arrives is sent to `target` as
///   `xtMidiArrived callback, number, seconds, bytes` (MID-6).
/// - `xtMidiSend(number, bytes)`: whether it went.
/// - `xtMidiWaiting(number)`: what arrived, one message a line: the seconds
///   since the one before, a space, and its bytes in base64.
/// - `xtMidiRecord(number)`: start a take (MID-11), at 0 from now. What
///   arrives goes in it besides where it goes otherwise.
/// - `xtMidiRecorded(number)`: end the take and give it, one message a line:
///   the milliseconds since it started, a space, and the bytes in base64.
/// - `xtMidiPlay(number, take, target, callback)`: play lines such as
///   `xtMidiRecorded` gives (MID-14). At its end `target` is sent
///   `xtMidiArrived` with no bytes.
/// - `xtMidiStop(number)`: stop it, and the notes that sound.
/// - `xtMidiPlaying(number)`: true or false.
/// - `xtMidiIgnore(number, sysex, time, sensing)`: what not to take.
/// - `xtMidiClose(number)`.
/// - `xtMidiError()`: why the last call failed; empty if it didn't.
pub const FUNCTIONS: &[ForeignFn] = &[
    function("xtMidiPorts"),
    function("xtMidiOpen"),
    function("xtMidiSend"),
    function("xtMidiWaiting"),
    function("xtMidiRecord"),
    function("xtMidiRecorded"),
    function("xtMidiPlay"),
    function("xtMidiStop"),
    function("xtMidiPlaying"),
    function("xtMidiIgnore"),
    function("xtMidiClose"),
    function("xtMidiError"),
];

/// Tell the engine about the functions. The host must also answer them.
pub fn register(interp: &mut Interpreter) {
    interp.register_foreign(LIBRARY, FUNCTIONS);
}
