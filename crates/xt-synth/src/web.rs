//! The module a web page loads when a script names a sound bank (SBK-14).
//! The page (`web/music.mjs`) calls these with bytes in this module's
//! memory, as it does the engine's (`xt-wasm`) and SQLite's.

use std::cell::RefCell;

use crate::{Bank, Performance};

#[derive(Default)]
struct Module {
    input: Vec<u8>,
    /// Why the last call failed, as text.
    problem: String,
    bank: Option<Bank>,
    music: Option<Performance>,
    /// Samples: all of the left ear's, then the right's.
    sound: Vec<f32>,
}

thread_local! {
    static MODULE: RefCell<Module> = RefCell::default();
}

/// Do something with the module; 0 if it went well.
fn attempt(work: impl FnOnce(&mut Module) -> Result<(), String>) -> i32 {
    MODULE.with(|m| {
        let mut m = m.borrow_mut();
        m.problem = work(&mut m).err().unwrap_or_default();
        i32::from(!m.problem.is_empty())
    })
}

/// Room for `len` bytes of input, for the page to fill before a call.
#[no_mangle]
pub extern "C" fn xtsb_input(len: u32) -> *mut u8 {
    MODULE.with(|m| {
        let mut m = m.borrow_mut();
        m.input = vec![0; len as usize];
        m.input.as_mut_ptr()
    })
}

/// The input is a sound bank, in place of the last one.
#[no_mangle]
pub extern "C" fn xtsb_bank() -> i32 {
    attempt(|m| {
        // Two banks at once could need more memory than there is.
        (m.music, m.bank) = (None, None);
        let bytes = std::mem::take(&mut m.input);
        m.bank = Some(Bank::read(&bytes)?);
        Ok(())
    })
}

/// The input is MIDI data, to be played with the bank from its start.
#[no_mangle]
pub extern "C" fn xtsb_start(sample_rate: u32, looping: i32) -> i32 {
    attempt(|m| {
        let bytes = std::mem::take(&mut m.input);
        let bank = m.bank.as_ref().ok_or("There is no sound bank")?;
        m.music = Some(Performance::new(bank, &bytes, sample_rate, looping != 0)?);
        Ok(())
    })
}

/// The next samples: where they are, `frames` for the left ear and then as
/// many for the right.
#[no_mangle]
pub extern "C" fn xtsb_render(frames: u32) -> *const f32 {
    MODULE.with(|m| {
        let m = &mut *m.borrow_mut();
        m.sound.clear();
        m.sound.resize(frames as usize * 2, 0.0);
        let (left, right) = m.sound.split_at_mut(frames as usize);
        if let Some(music) = &mut m.music {
            music.render(left, right);
        }
        m.sound.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn xtsb_problem_ptr() -> *const u8 {
    MODULE.with(|m| m.borrow().problem.as_ptr())
}

#[no_mangle]
pub extern "C" fn xtsb_problem_len() -> u32 {
    MODULE.with(|m| m.borrow().problem.len() as u32)
}
