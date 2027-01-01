//! A program built without MIDI ports (MID-10), or for a system nobody has
//! written them for yet: each call says so.

use super::Which;

const NONE: &str = match cfg!(feature = "ports") {
    true => "libreXTalk has no MIDI ports on this system yet",
    false => "This program was built without MIDI (the midi module)",
};

pub(crate) fn names(_inputs: bool) -> Result<Vec<String>, String> {
    Err(NONE.into())
}

pub(crate) struct Output;

impl Output {
    pub fn open(which: &Which) -> Result<Self, String> {
        which.find(&[]).map_err(|_| NONE)?;
        Ok(Output)
    }

    pub fn send(&mut self, _: &[u8]) -> Result<(), String> {
        Err(NONE.into())
    }
}

pub(crate) struct Input;

impl Input {
    pub fn open(which: &Which, _: impl FnMut(u64, &[u8]) + Send + 'static) -> Result<Self, String> {
        which.find(&[]).map_err(|_| NONE)?;
        Ok(Input)
    }
}
