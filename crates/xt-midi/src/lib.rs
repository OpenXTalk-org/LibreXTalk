//! Play sentences as MIDI data (PLY-14, roadmap G3): the notes `play`
//! takes, with more forms that stand for MIDI's own events, turned into a
//! Standard MIDI File. No file is written and nothing is played here.
//!
//! The notation is that of the General Music library, copyright (c) Paul
//! McClernan, MIT, whose `makeSMF` is a variation on UDI's (2002, public
//! domain). This is written anew in Rust from
//! `docs/design/play-notation.md`, whose section 6 lists what is done
//! differently on purpose.

mod sentence;
mod smf;

pub use sentence::{read, Event, Song, What, DRUMS, TICKS};
pub use smf::write;

use xt_core::{Interpreter, Value, XtError};

/// The default tempo, in quarter notes a minute, as `play`'s.
const TEMPO: f64 = 120.0;

/// Add the functions to an engine's standard library.
pub fn register(interp: &mut Interpreter) {
    interp.register_native("playSentenceToMIDIData", |args| {
        if args.is_empty() || args.len() > 3 {
            return Err(XtError::new(
                "playSentenceToMIDIData takes a play sentence, then a tempo and an instrument number if you like",
            ));
        }
        let number = |at: usize, name: &str, or: f64| match args.get(at).map(|v| v.text().trim()) {
            None | Some("") => Ok(or),
            Some(text) => text
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or_else(|| XtError::new(format!("The {name} must be a number, not \"{text}\""))),
        };
        let tempo = number(1, "tempo", TEMPO)?;
        if tempo <= 0.0 {
            return Err(XtError::new(format!("The tempo must be above 0, not {tempo}")));
        }
        let instrument = number(2, "instrument", 1.0)?.clamp(0.0, 32_767.0) as u32;
        let song = read(args[0].text(), tempo, instrument);
        Ok(Value::from(write(&song)))
    });
}
