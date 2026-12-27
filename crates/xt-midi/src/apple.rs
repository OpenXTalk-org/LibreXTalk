//! Apple's `AVMIDIPlayer` (macOS 10.10 and later), which plays a MIDI file
//! with an SF2 or DLS bank, or its own General MIDI sounds.
//!
//! The framework is loaded while the program runs, not linked, as for
//! speech (TTS-5), so a Mac where it is missing falls back.
//!
//! This is the crate's one file with `unsafe` (maintainer, 2026-12-26: allowed
//! in small modules that talk to the system). Each block says why its call
//! is right; in debug builds `objc2` checks the types as well.
//!
//! The player lives on a thread of its own and never leaves it.

use std::ffi::c_void;
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use objc2::encode::{Encode, Encoding, RefEncode};
use objc2::msg_send;
use objc2::rc::{autoreleasepool, Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSBundle, NSData, NSError, NSString, NSURL};

/// What the thread is asked to do, as a function it runs with what it has.
/// Only the function crosses to the thread; the player never leaves it.
type Request = Box<dyn FnOnce(&mut State) + Send>;

/// What the thread has.
struct State {
    class: &'static AnyClass,
    now: Option<Playing>,
    /// Who waits for the music to end; dropping one lets it go on.
    finishing: Vec<Sender<()>>,
}

pub struct Player {
    requests: Sender<Request>,
}

impl Player {
    pub fn find() -> Option<Player> {
        let class = player_class()?;
        let (requests, incoming) = channel();
        thread::Builder::new()
            .name("music".into())
            .spawn(move || serve(class, &incoming))
            .ok()?;
        Some(Player { requests })
    }

    /// Have the thread do something, and wait for its answer; the default
    /// if there is none, as nothing is loaded or the thread is gone.
    fn ask<T: Default + Send + 'static>(
        &self,
        work: impl FnOnce(&mut State) -> Option<T> + Send + 'static,
    ) -> T {
        let (answer, answered) = channel();
        let request: Request = Box::new(move |state| drop(answer.send(work(state))));
        let _ = self.requests.send(request);
        answered.recv().ok().flatten().unwrap_or_default()
    }

    /// Load music in place of what there is; its length in seconds.
    pub fn load(&self, data: &[u8], bank: Option<&Path>) -> Result<f64, String> {
        let data = data.to_vec();
        let bank = bank.map(|b| b.to_string_lossy().into_owned());
        let loaded: Option<Result<f64, String>> = self.ask(move |state| {
            state.stop();
            state.now = None;
            Some(Some(
                Playing::load(state.class, &data, bank.as_deref()).map(|playing| {
                    let length = playing.length();
                    state.now = Some(playing);
                    length
                }),
            ))
        });
        loaded.unwrap_or_else(|| Err("The MIDI player stopped working".into()))
    }

    /// Play what is loaded, from where it is.
    pub fn start(&self, looping: bool) {
        self.ask(move |state| {
            let playing = state.now.as_mut()?;
            playing.looping = looping;
            playing.start();
            Some(())
        })
    }

    pub fn stop(&self) {
        self.ask(|state| {
            state.stop();
            Some(())
        })
    }

    pub fn is_playing(&self) -> bool {
        self.ask(|state| state.now.as_ref().map(|p| p.playing))
    }

    pub fn length(&self) -> f64 {
        self.ask(|state| state.now.as_ref().map(Playing::length))
    }

    pub fn place(&self) -> f64 {
        self.ask(|state| state.now.as_ref().map(Playing::place))
    }

    pub fn go_to(&self, seconds: f64) {
        self.ask(move |state| state.now.as_ref().map(|p| p.go_to(seconds)))
    }

    pub fn set_rate(&self, rate: f32) {
        self.ask(move |state| state.now.as_ref().map(|p| p.set_rate(rate)))
    }

    /// Wait for the end of what plays, unless it loops.
    pub fn finish(&self) {
        let (waiting, ended) = channel();
        let request: Request = Box::new(move |state| {
            if state.now.as_ref().is_some_and(|p| p.playing && !p.looping) {
                state.finishing.push(waiting);
            }
        });
        let _ = self.requests.send(request);
        let _ = ended.recv();
    }
}

fn player_class() -> Option<&'static AnyClass> {
    let path = NSString::from_str("/System/Library/Frameworks/AVFoundation.framework");
    let bundle = NSBundle::bundleWithPath(&path)?;
    // SAFETY: loading one of the system's own frameworks runs only Apple's
    // code; `load` takes nothing and gives a BOOL.
    let loaded: bool = unsafe { msg_send![&bundle, load] };
    loaded.then(|| AnyClass::get(c"AVMIDIPlayer")).flatten()
}

/// A block that isn't there: what `play:` may be given to call at the end.
#[repr(transparent)]
struct NoBlock(*const c_void);

// SAFETY: a block is passed as a pointer, and a null one is allowed where
// Apple's header says `_Nullable`, as `play:`'s does.
unsafe impl Encode for NoBlock {
    const ENCODING: Encoding = Encoding::Block;
}

// SAFETY: as above, for a pointer to one.
unsafe impl RefEncode for NoBlock {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

struct Playing {
    player: Retained<AnyObject>,
    looping: bool,
    /// It was started, and hasn't ended or been stopped.
    playing: bool,
}

impl Playing {
    fn load(class: &AnyClass, data: &[u8], bank: Option<&str>) -> Result<Playing, String> {
        let data = NSData::with_bytes(data);
        let bank = bank.map(|b| NSURL::fileURLWithPath(&NSString::from_str(b)));
        // SAFETY: `alloc` of an ordinary class, taken by the `init` below.
        let new: Allocated<AnyObject> = unsafe { msg_send![class, alloc] };
        // SAFETY: `-initWithData:soundBankURL:error:` takes an NSData, an
        // NSURL or nil, and where to put an NSError, which `_` turns into
        // Rust's Result.
        let made: Result<Retained<AnyObject>, Retained<NSError>> = unsafe {
            msg_send![new, initWithData: &*data, soundBankURL: bank.as_deref(), error: _]
        };
        let player =
            made.map_err(|e| format!("The music can't be played: {}", e.localizedDescription()))?;
        // SAFETY: takes nothing and gives nothing.
        let _: () = unsafe { msg_send![&player, prepareToPlay] };
        Ok(Playing {
            player,
            looping: false,
            playing: false,
        })
    }

    fn start(&mut self) {
        // Played to its end, it starts over.
        if self.place() >= self.length() {
            self.go_to(0.0);
        }
        self.playing = true;
        // SAFETY: `-play:` takes a block or nil, and gives nothing.
        let _: () = unsafe { msg_send![&self.player, play: NoBlock(std::ptr::null())] };
    }

    fn stop(&mut self) {
        self.playing = false;
        // SAFETY: takes nothing and gives nothing.
        let _: () = unsafe { msg_send![&self.player, stop] };
    }

    fn length(&self) -> f64 {
        // SAFETY: a property, an NSTimeInterval, which is a double.
        unsafe { msg_send![&self.player, duration] }
    }

    fn place(&self) -> f64 {
        // SAFETY: as `duration`.
        unsafe { msg_send![&self.player, currentPosition] }
    }

    fn go_to(&self, seconds: f64) {
        // SAFETY: the property's setter takes a double.
        let _: () = unsafe { msg_send![&self.player, setCurrentPosition: seconds] };
    }

    fn set_rate(&self, rate: f32) {
        // SAFETY: the property's setter takes a float.
        let _: () = unsafe { msg_send![&self.player, setRate: rate] };
    }

    fn is_over(&self) -> bool {
        // SAFETY: a property, a BOOL.
        let sounding: bool = unsafe { msg_send![&self.player, isPlaying] };
        self.playing && (!sounding || self.place() >= self.length())
    }
}

impl State {
    fn stop(&mut self) {
        if let Some(playing) = &mut self.now {
            playing.stop();
        }
        self.finishing.clear();
    }

    /// What ended starts again if it loops; else those who wait go on.
    fn look(&mut self) {
        let Some(playing) = self.now.as_mut().filter(|p| p.is_over()) else {
            return;
        };
        let looping = playing.looping;
        playing.stop();
        if looping {
            playing.go_to(0.0);
            playing.start();
        } else {
            self.finishing.clear();
        }
    }
}

/// The thread's work, until the program lets go of the `Player`.
fn serve(class: &'static AnyClass, incoming: &Receiver<Request>) {
    let mut state = State {
        class,
        now: None,
        finishing: Vec::new(),
    };
    loop {
        // While something plays, look every so often whether it is over.
        let request = if state.now.as_ref().is_some_and(|p| p.playing) {
            incoming.recv_timeout(Duration::from_millis(20))
        } else {
            incoming.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };
        // Objective-C keeps what it returns until the pool around it ends.
        autoreleasepool(|_| state.look());
        match request {
            Ok(request) => autoreleasepool(|_| request(&mut state)),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    state.stop();
}

/// How long a MIDI file is, without playing it.
#[cfg(test)]
pub fn length(data: &[u8], bank: Option<&Path>) -> Result<f64, String> {
    let bank = bank.map(|b| b.to_string_lossy().into_owned());
    let class = player_class().ok_or("no player")?;
    autoreleasepool(|_| Ok(Playing::load(class, data, bank.as_deref())?.length()))
}
