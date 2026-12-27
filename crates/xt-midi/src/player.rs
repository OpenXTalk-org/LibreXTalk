//! What a music player is (SBK-12). Everything that can play MIDI data, now
//! or later (Apple's player, a SoundFont synthesizer of our own, a C library
//! such as FluidSynth through FFI), is one of these, in a module of its own
//! that a build may leave out. Nothing else knows which one plays.

use std::path::Path;

/// `Send`, as the app calls it from whichever thread has the lock.
pub trait Player: Send {
    /// Load music in place of what there is, with a sound bank or the
    /// player's own; its length in seconds.
    fn load(&self, data: &[u8], bank: Option<&Path>) -> Result<f64, String>;
    /// It has no sounds of its own, so without a bank it can't play.
    fn needs_bank(&self) -> bool {
        false
    }
    /// Play what is loaded, from where it is.
    fn start(&self, looping: bool);
    /// Stop where it is.
    fn stop(&self);
    fn is_playing(&self) -> bool;
    /// Of what is loaded, in seconds.
    fn length(&self) -> f64;
    fn place(&self) -> f64;
    fn go_to(&self, seconds: f64);
    /// 1 is the music's own speed.
    fn set_rate(&self, rate: f32);
    /// Wait for the end of what plays, unless it loops.
    fn finish(&self);
}

/// A player there may be: its name, and how to get it, which gives none
/// where it doesn't work. `is_there` says so without starting it.
#[derive(Clone, Copy)]
pub struct Offer {
    pub name: &'static str,
    pub is_there: fn() -> bool,
    /// Whether it plays with this bank, by a look at the file, to choose
    /// among the banks there are when a script names none.
    pub reads: fn(&Path) -> bool,
    pub find: fn() -> Option<Box<dyn Player>>,
}
