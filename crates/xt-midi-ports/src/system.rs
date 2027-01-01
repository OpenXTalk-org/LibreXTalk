//! Ports by the system: CoreMIDI, Windows' multimedia service, or ALSA, by
//! the crate `midir`.

use midir::{MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};

use super::Which;

/// What other programs see us as.
const NAME: &str = "libreXTalk";

fn words(problem: impl std::fmt::Display) -> String {
    format!("MIDI: {problem}")
}

fn input_names(midi: &MidiInput) -> Vec<String> {
    let ports = midi.ports();
    let names = ports.iter().map(|p| midi.port_name(p));
    // One that went away meanwhile keeps its place, so numbers stay right.
    names.map(Result::unwrap_or_default).collect()
}

fn output_names(midi: &MidiOutput) -> Vec<String> {
    let ports = midi.ports();
    let names = ports.iter().map(|p| midi.port_name(p));
    names.map(Result::unwrap_or_default).collect()
}

/// A Mac tells a program of ports that come and go only through the run loop
/// of the thread that used MIDI first; with nobody waiting there, the list
/// stays as it was at the start (seen on macOS 15, 2027-01-01). So that
/// thread is one of our own, which does nothing but wait.
#[cfg(target_os = "macos")]
fn watch() {
    use core_foundation::runloop::{kCFRunLoopDefaultMode, CFRunLoop};
    use std::sync::{mpsc, Once};
    use std::time::Duration;

    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        let (ready, wait) = mpsc::channel();
        std::thread::spawn(move || {
            let _first = MidiInput::new(NAME);
            let _ = ready.send(());
            loop {
                // SAFETY: a constant of the system's, never changed.
                let mode = unsafe { kCFRunLoopDefaultMode };
                CFRunLoop::run_in_mode(mode, Duration::from_secs(3600), false);
                // It comes back at once when there is nothing to wait for.
                std::thread::sleep(Duration::from_millis(200));
            }
        });
        let _ = wait.recv();
    });
}

#[cfg(not(target_os = "macos"))]
fn watch() {}

fn midi_input() -> Result<MidiInput, String> {
    watch();
    MidiInput::new(NAME).map_err(words)
}

fn midi_output() -> Result<MidiOutput, String> {
    watch();
    MidiOutput::new(NAME).map_err(words)
}

pub(crate) fn names(inputs: bool) -> Result<Vec<String>, String> {
    Ok(match inputs {
        true => input_names(&midi_input()?),
        false => output_names(&midi_output()?),
    })
}

pub(crate) struct Output(MidiOutputConnection);

impl Output {
    pub fn open(which: &Which) -> Result<Self, String> {
        let midi = midi_output()?;
        if let Which::Virtual(name) = which {
            return virtual_output(midi, name).map(Output);
        }
        let port = which.find(&output_names(&midi))?;
        let port = midi.ports().into_iter().nth(port);
        let port = port.ok_or("That MIDI port has gone")?;
        midi.connect(&port, NAME).map(Output).map_err(words)
    }

    pub fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.0.send(bytes).map_err(words)
    }
}

pub(crate) struct Input(#[allow(dead_code)] MidiInputConnection<()>);

impl Input {
    pub fn open(
        which: &Which,
        mut arrived: impl FnMut(u64, &[u8]) + Send + 'static,
    ) -> Result<Self, String> {
        let midi = midi_input()?;
        let arrived = move |now: u64, bytes: &[u8], _: &mut ()| arrived(now, bytes);
        if let Which::Virtual(name) = which {
            return virtual_input(midi, name, arrived).map(Input);
        }
        let port = which.find(&input_names(&midi))?;
        let port = midi.ports().into_iter().nth(port);
        let port = port.ok_or("That MIDI port has gone")?;
        midi.connect(&port, NAME, arrived, ())
            .map(Input)
            .map_err(words)
    }
}

#[cfg(unix)]
fn virtual_output(midi: MidiOutput, name: &str) -> Result<MidiOutputConnection, String> {
    midir::os::unix::VirtualOutput::create_virtual(midi, name).map_err(words)
}

#[cfg(unix)]
fn virtual_input(
    midi: MidiInput,
    name: &str,
    arrived: impl FnMut(u64, &[u8], &mut ()) + Send + 'static,
) -> Result<MidiInputConnection<()>, String> {
    midir::os::unix::VirtualInput::create_virtual(midi, name, arrived, ()).map_err(words)
}

#[cfg(not(unix))]
const NO_VIRTUAL: &str = "Windows has no virtual MIDI ports";

#[cfg(not(unix))]
fn virtual_output(_: MidiOutput, _: &str) -> Result<MidiOutputConnection, String> {
    Err(NO_VIRTUAL.into())
}

#[cfg(not(unix))]
fn virtual_input(
    _: MidiInput,
    _: &str,
    _: impl FnMut(u64, &[u8], &mut ()) + Send + 'static,
) -> Result<MidiInputConnection<()>, String> {
    Err(NO_VIRTUAL.into())
}
