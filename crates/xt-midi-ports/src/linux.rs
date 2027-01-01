//! Linux's ports, by ALSA's sequencer (MID-9, maintainer 2027-01-01).
//!
//! ALSA's library is loaded when a script first asks for a port, not linked:
//! a linked program doesn't start at all where the library is missing, and
//! this way only MIDI says so, in `midiLastError`. The signatures, the event,
//! and the constants are as the crate `alsa-sys` 0.6.1 (MIT) has them.

use std::ffi::{c_char, c_int, c_long, c_short, c_uint, c_void, CStr, CString};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::JoinHandle;
use std::time::Instant;

use super::Which;

/// What other programs see us as.
const NAME: &str = "libreXTalk";

const OPEN_OUTPUT: c_int = 1;
const OPEN_INPUT: c_int = 2;
const NONBLOCK: c_int = 1;
/// A port that can be read, and that others may connect to for it.
const CAN_READ: c_uint = 1 | 32;
const CAN_WRITE: c_uint = 2 | 64;
const NO_EXPORT: c_uint = 128;
/// Plain MIDI, and a program rather than an instrument.
const TYPE: c_uint = 2 | 1_048_576;
/// ALSA's own ports, such as its timer.
const SYSTEM_CLIENT: c_int = 0;
const TO_SUBSCRIBERS: u8 = 254;
const AT_ONCE: u8 = 253;
/// The encoder's word for a message that isn't whole yet.
const NO_EVENT: u8 = 255;
/// The longest piece a system exclusive message is sent in.
const PIECE: usize = 256;

/// ALSA's `snd_seq_event_t`, 28 bytes. What is in it is the encoder's and the
/// decoder's business; only who sends it to whom is ours.
#[repr(C)]
struct Event {
    kind: u8,
    flags: u8,
    tag: u8,
    queue: u8,
    time: [u32; 2],
    source: [u8; 2],
    dest: [u8; 2],
    data: [u32; 3],
}

/// Declares the functions once, for the struct and for finding them.
macro_rules! library {
    ($($name:ident = $symbol:literal: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        struct Alsa { $($name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* }

        impl Alsa {
            fn load() -> Result<Alsa, String> {
                // SAFETY: a constant name, ending in 0. Running a system
                // library's own start-up code is what loading one means.
                let library = unsafe { libc::dlopen(c"libasound.so.2".as_ptr(), libc::RTLD_NOW) };
                if library.is_null() {
                    return Err("MIDI needs ALSA's library, libasound.so.2, which isn't installed".into());
                }
                Ok(Alsa { $($name: {
                    // SAFETY: the library stays loaded, and the name ends in 0.
                    let found = unsafe { libc::dlsym(library, $symbol.as_ptr()) };
                    if found.is_null() {
                        return Err(format!("This ALSA library has no {}", $symbol.to_string_lossy()));
                    }
                    // SAFETY: the function of this name has this signature.
                    unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(found) }
                },)* })
            }
        }
    };
}

library! {
    strerror = c"snd_strerror": fn(c_int) -> *const c_char;
    open = c"snd_seq_open": fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int;
    close = c"snd_seq_close": fn(*mut c_void) -> c_int;
    client_id = c"snd_seq_client_id": fn(*mut c_void) -> c_int;
    set_client_name = c"snd_seq_set_client_name": fn(*mut c_void, *const c_char) -> c_int;
    create_port = c"snd_seq_create_simple_port": fn(*mut c_void, *const c_char, c_uint, c_uint) -> c_int;
    connect_from = c"snd_seq_connect_from": fn(*mut c_void, c_int, c_int, c_int) -> c_int;
    connect_to = c"snd_seq_connect_to": fn(*mut c_void, c_int, c_int, c_int) -> c_int;
    event_input = c"snd_seq_event_input": fn(*mut c_void, *mut *mut Event) -> c_int;
    output_direct = c"snd_seq_event_output_direct": fn(*mut c_void, *mut Event) -> c_int;
    poll_count = c"snd_seq_poll_descriptors_count": fn(*mut c_void, c_short) -> c_int;
    poll_descriptors = c"snd_seq_poll_descriptors": fn(*mut c_void, *mut libc::pollfd, c_uint, c_short) -> c_int;
    next_client = c"snd_seq_query_next_client": fn(*mut c_void, *mut c_void) -> c_int;
    next_port = c"snd_seq_query_next_port": fn(*mut c_void, *mut c_void) -> c_int;
    client_new = c"snd_seq_client_info_malloc": fn(*mut *mut c_void) -> c_int;
    client_free = c"snd_seq_client_info_free": fn(*mut c_void);
    client_set = c"snd_seq_client_info_set_client": fn(*mut c_void, c_int);
    client_get = c"snd_seq_client_info_get_client": fn(*const c_void) -> c_int;
    client_name = c"snd_seq_client_info_get_name": fn(*mut c_void) -> *const c_char;
    port_new = c"snd_seq_port_info_malloc": fn(*mut *mut c_void) -> c_int;
    port_free = c"snd_seq_port_info_free": fn(*mut c_void);
    port_set_client = c"snd_seq_port_info_set_client": fn(*mut c_void, c_int);
    port_set = c"snd_seq_port_info_set_port": fn(*mut c_void, c_int);
    port_get = c"snd_seq_port_info_get_port": fn(*const c_void) -> c_int;
    port_name = c"snd_seq_port_info_get_name": fn(*const c_void) -> *const c_char;
    port_can = c"snd_seq_port_info_get_capability": fn(*const c_void) -> c_uint;
    coder_new = c"snd_midi_event_new": fn(usize, *mut *mut c_void) -> c_int;
    coder_free = c"snd_midi_event_free": fn(*mut c_void);
    coder_reset = c"snd_midi_event_init": fn(*mut c_void);
    encode = c"snd_midi_event_encode": fn(*mut c_void, *const u8, c_long, *mut Event) -> c_long;
    decode = c"snd_midi_event_decode": fn(*mut c_void, *mut u8, c_long, *const Event) -> c_long;
    no_status = c"snd_midi_event_no_status": fn(*mut c_void, c_int);
}

/// The library, loaded once. One that isn't there is looked for again the
/// next time, as it may have been installed meanwhile.
fn alsa() -> Result<&'static Alsa, String> {
    static LOADED: OnceLock<Alsa> = OnceLock::new();
    match LOADED.get() {
        Some(alsa) => Ok(alsa),
        None => {
            let alsa = Alsa::load()?;
            Ok(LOADED.get_or_init(|| alsa))
        }
    }
}

/// Text ALSA keeps, copied.
///
/// # Safety
/// `text` is null or a C string.
unsafe fn words(text: *const c_char) -> String {
    match text.is_null() {
        true => String::new(),
        false => CStr::from_ptr(text).to_string_lossy().into_owned(),
    }
}

/// An answer below 0 is an error's number.
fn check(alsa: &Alsa, answer: c_int) -> Result<c_int, String> {
    if answer >= 0 {
        return Ok(answer);
    }
    // SAFETY: any number gives a C string that stays.
    Err(format!("MIDI: {}", unsafe {
        words((alsa.strerror)(answer))
    }))
}

fn c_text(text: &str) -> CString {
    CString::new(text.replace('\0', "")).unwrap_or_default()
}

/// A connection to the sequencer, and the coder that goes with it. Only one
/// thread uses it at a time.
struct Client {
    alsa: &'static Alsa,
    seq: *mut c_void,
    coder: *mut c_void,
}

// SAFETY: ALSA's handles may move between threads; they only must not be
// used by two at once, and a `Client` isn't shared.
unsafe impl Send for Client {}

impl Drop for Client {
    fn drop(&mut self) {
        // SAFETY: both are this client's, and nothing uses them after this.
        unsafe {
            if !self.coder.is_null() {
                (self.alsa.coder_free)(self.coder);
            }
            (self.alsa.close)(self.seq);
        }
    }
}

/// A port of some program or instrument.
struct Place {
    client: c_int,
    port: c_int,
    name: String,
}

impl Client {
    fn open(direction: c_int) -> Result<Self, String> {
        let alsa = alsa()?;
        let mut seq = ptr::null_mut();
        // SAFETY: the places for the answers are ours and live long enough,
        // and the names end in 0.
        unsafe {
            check(
                alsa,
                (alsa.open)(&mut seq, c"default".as_ptr(), direction, NONBLOCK),
            )?;
            let mut client = Client {
                alsa,
                seq,
                coder: ptr::null_mut(),
            };
            check(alsa, (alsa.set_client_name)(seq, c_text(NAME).as_ptr()))?;
            check(alsa, (alsa.coder_new)(PIECE, &mut client.coder))?;
            // Each message whole, with its status byte.
            (alsa.no_status)(client.coder, 1);
            Ok(client)
        }
    }

    /// The ports of others that can do all of this.
    fn places(&self, can: c_uint) -> Result<Vec<Place>, String> {
        let alsa = self.alsa;
        let (mut client, mut port) = (ptr::null_mut(), ptr::null_mut());
        let mut places = Vec::new();
        // SAFETY: the two records are made here, used only here, and freed
        // at the end; names are copied before the next query changes them.
        unsafe {
            check(alsa, (alsa.client_new)(&mut client))?;
            if let Err(e) = check(alsa, (alsa.port_new)(&mut port)) {
                (alsa.client_free)(client);
                return Err(e);
            }
            let own = (alsa.client_id)(self.seq);
            (alsa.client_set)(client, -1);
            while (alsa.next_client)(self.seq, client) >= 0 {
                let id = (alsa.client_get)(client);
                if id == own || id == SYSTEM_CLIENT {
                    continue;
                }
                let program = words((alsa.client_name)(client));
                (alsa.port_set_client)(port, id);
                (alsa.port_set)(port, -1);
                while (alsa.next_port)(self.seq, port) >= 0 {
                    let has = (alsa.port_can)(port);
                    if has & can != can || has & NO_EXPORT != 0 {
                        continue;
                    }
                    let name = words((alsa.port_name)(port));
                    places.push(Place {
                        client: id,
                        port: (alsa.port_get)(port),
                        name: full_name(&program, &name),
                    });
                }
            }
            (alsa.port_free)(port);
            (alsa.client_free)(client);
        }
        Ok(places)
    }

    /// A port of our own: open to others when virtual, else joined to the
    /// one asked for.
    fn join(&self, which: &Which, input: bool) -> Result<c_int, String> {
        let alsa = self.alsa;
        let (ours, theirs) = match input {
            true => (CAN_WRITE, CAN_READ),
            false => (CAN_READ, CAN_WRITE),
        };
        let place = match which {
            Which::Virtual(_) => None,
            _ => {
                let mut places = self.places(theirs)?;
                let names: Vec<String> = places.iter().map(|p| p.name.clone()).collect();
                Some(places.swap_remove(which.find(&names)?))
            }
        };
        let (name, can) = match which {
            Which::Virtual(name) => (*name, ours),
            _ => (NAME, ours | NO_EXPORT),
        };
        // SAFETY: the handle is open, and the name lives through the call.
        unsafe {
            let port = (alsa.create_port)(self.seq, c_text(name).as_ptr(), can, TYPE);
            let port = check(alsa, port)?;
            if let Some(place) = place {
                let join = if input {
                    alsa.connect_from
                } else {
                    alsa.connect_to
                };
                check(alsa, join(self.seq, port, place.client, place.port))?;
            }
            Ok(port)
        }
    }
}

/// A port is often called only "MIDI 1", so the program or instrument's name
/// goes before it, unless it is there already.
fn full_name(program: &str, port: &str) -> String {
    match port.starts_with(program) || program == NAME {
        true => port.to_string(),
        false => format!("{program}: {port}"),
    }
}

pub(crate) fn names(inputs: bool) -> Result<Vec<String>, String> {
    let can = if inputs { CAN_READ } else { CAN_WRITE };
    let places = Client::open(OPEN_OUTPUT | OPEN_INPUT)?.places(can)?;
    Ok(places.into_iter().map(|p| p.name).collect())
}

pub(crate) struct Output {
    client: Client,
    port: u8,
}

impl Output {
    pub fn open(which: &Which) -> Result<Self, String> {
        let client = Client::open(OPEN_OUTPUT)?;
        let port = client.join(which, false)? as u8;
        Ok(Output { client, port })
    }

    pub fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
        let Client { alsa, seq, coder } = self.client;
        // SAFETY: the handles are open and ours. `encode` reads no more than
        // the bytes left, and the event, which may point into the coder, is
        // sent before the coder is used again.
        unsafe {
            (alsa.coder_reset)(coder);
            let mut rest = bytes;
            while !rest.is_empty() {
                let mut event: Event = std::mem::zeroed();
                event.kind = NO_EVENT;
                let used = (alsa.encode)(coder, rest.as_ptr(), rest.len() as c_long, &mut event);
                if used <= 0 {
                    return Err("That isn't a MIDI message".into());
                }
                rest = &rest[(used as usize).min(rest.len())..];
                if event.kind == NO_EVENT {
                    continue;
                }
                event.queue = AT_ONCE;
                event.source[1] = self.port;
                event.dest = [TO_SUBSCRIBERS, 0];
                check(alsa, (alsa.output_direct)(seq, &mut event))?;
            }
        }
        Ok(())
    }
}

pub(crate) struct Input {
    done: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Input {
    pub fn open(
        which: &Which,
        mut arrived: impl FnMut(u64, &[u8]) + Send + 'static,
    ) -> Result<Self, String> {
        let client = Client::open(OPEN_INPUT)?;
        client.join(which, true)?;
        let done = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&done);
        let thread = std::thread::spawn(move || listen(&client, &stop, &mut arrived));
        Ok(Input {
            done,
            thread: Some(thread),
        })
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Wait for messages until told to stop, which it looks for 20 times a
/// second; a message wakes it at once.
fn listen(client: &Client, stop: &AtomicBool, arrived: &mut dyn FnMut(u64, &[u8])) {
    let Client { alsa, seq, coder } = *client;
    let started = Instant::now();
    let mut buffer = [0u8; 4096];
    // A system exclusive message comes in pieces.
    let mut sysex: Vec<u8> = Vec::new();
    // SAFETY: the handles stay open while `client` lives. ALSA writes as
    // many descriptors as there is room for, and no more than `buffer` has;
    // an event it gives is good until the next is asked for.
    unsafe {
        let count = (alsa.poll_count)(seq, libc::POLLIN).max(0) as usize;
        let mut waits = vec![
            libc::pollfd {
                fd: -1,
                events: 0,
                revents: 0
            };
            count
        ];
        (alsa.poll_descriptors)(seq, waits.as_mut_ptr(), count as c_uint, libc::POLLIN);
        while !stop.load(Ordering::SeqCst) {
            libc::poll(waits.as_mut_ptr(), count as libc::nfds_t, 50);
            loop {
                let mut event: *mut Event = ptr::null_mut();
                let got = (alsa.event_input)(seq, &mut event);
                // Messages were lost, as the script's computer was too busy:
                // go on with those that are left.
                if got == -libc::ENOSPC {
                    sysex.clear();
                    continue;
                }
                if got < 0 || event.is_null() {
                    break;
                }
                (alsa.coder_reset)(coder);
                let size = (alsa.decode)(coder, buffer.as_mut_ptr(), buffer.len() as c_long, event);
                // News of connections isn't MIDI, and gives an error here.
                if size <= 0 {
                    continue;
                }
                let bytes = &buffer[..size as usize];
                let now = started.elapsed().as_micros() as u64;
                if bytes[0] == 0xF0 || (!sysex.is_empty() && bytes[0] < 0x80) || bytes[0] == 0xF7 {
                    if bytes[0] == 0xF0 {
                        sysex.clear();
                    }
                    sysex.extend_from_slice(bytes);
                    if sysex.last() == Some(&0xF7) {
                        arrived(now, &sysex);
                        sysex.clear();
                    }
                    continue;
                }
                arrived(now, bytes);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mid_9_the_event_is_as_big_as_alsas() {
        assert_eq!(std::mem::size_of::<Event>(), 28);
    }

    #[test]
    fn mid_2_a_port_is_named_after_its_instrument() {
        assert_eq!(full_name("Juno", "MIDI 1"), "Juno: MIDI 1");
        assert_eq!(full_name("Juno", "Juno MIDI 1"), "Juno MIDI 1");
        assert_eq!(full_name(NAME, "My Sequencer"), "My Sequencer");
    }
}
