//! Play sentences as MIDI data (PLY-14, roadmap G3): the notes `play`
//! takes, with more forms that stand for MIDI's own events, turned into a
//! Standard MIDI File. No file is written and nothing is played here.
//!
//! The notation is that of the General Music library, copyright (c) Paul
//! McClernan, MIT, whose `makeSMF` is a variation on UDI's (2002, public
//! domain). This is written anew in Rust from
//! `docs/design/play-notation.md`, whose section 6 lists what is done
//! differently on purpose.

#[cfg(feature = "system")]
mod length;
mod names;
#[cfg(feature = "system")]
mod player;
#[cfg(feature = "system")]
mod run;
mod sentence;
mod smf;
#[cfg(feature = "system")]
mod system;
mod take;

#[cfg(feature = "system")]
pub use length::length;
pub use names::instrument;
#[cfg(feature = "system")]
pub use player::{Offer, Player};
#[cfg(feature = "system")]
pub use run::sound_command;
pub use sentence::{read, read_on, Event, Song, What, DRUMS, TICKS};
pub use smf::write;
#[cfg(feature = "system")]
pub use system::{host_info, set_path, Music};

use xt_core::foreign::ForeignFn;
use xt_core::{Interpreter, Value, XtError};

/// The library's name in a `ForeignCall`.
pub const LIBRARY: &str = "music";

const fn function(name: &'static str, synonym: &'static str) -> ForeignFn {
    ForeignFn {
        name,
        synonym,
        files: false,
        path: None,
        variables: None,
    }
}

/// The same with a file among its arguments: a sound bank's path.
const fn with_bank(name: &'static str) -> ForeignFn {
    ForeignFn {
        files: true,
        path: Some(1),
        ..function(name, name)
    }
}

/// What the host answers for (FGN-1). The `xt` ones take the MIDI data, a
/// bank's path, and whether it loops, and give the seconds it lasts, or
/// empty where nothing can play it. The others are the names of the
/// maintainer's AVMIDIPlayer extension for OpenXTalk (PLY-17).
pub const FUNCTIONS: &[ForeignFn] = &[
    function("soundBanks", "scanStdSoundBankDirectories"),
    function("xtPlayMIDI", "xtPlayMIDI"),
    with_bank("xtPlayMIDIWith"),
    with_bank("xtLoadMIDI"),
    function("xtStopMIDI", "xtStopMIDI"),
    function("AVMIDIPlayerPlay", "AVMIDIPlayerPlay"),
    function("AVMIDIPlayerStop", "AVMIDIPlayerStop"),
    function("AVMIDIPlayerIsPlaying", "AVMIDIPlayerIsPlaying"),
    function("AVMIDIPlayerSetRate", "AVMIDIPlayerSetRate"),
    function("AVMIDIPlayerDuration", "AVMIDIPlayerDuration"),
    function(
        "AVMIDIPlayerGetCurrentPosition",
        "AVMIDIPlayerGetCurrentPosition",
    ),
    function(
        "AVMIDIPlayerSetCurrentPosition",
        "AVMIDIPlayerSetCurrentPosition",
    ),
];

/// The default tempo, in quarter notes a minute, as `play`'s.
const TEMPO: f64 = 120.0;

/// Add the functions to an engine's standard library.
pub fn register(interp: &mut Interpreter) {
    interp.register_foreign(LIBRARY, FUNCTIONS);
    interp.register_native("playSentenceToMIDIData", |args| {
        if args.is_empty() || args.len() > 4 {
            return Err(XtError::new(
                "playSentenceToMIDIData takes a play sentence, then a tempo, an instrument, and a channel if you like",
            ));
        }
        let given = |at: usize| args.get(at).map(|v| v.text().trim()).filter(|t| !t.is_empty());
        let tempo = match given(1) {
            None => TEMPO,
            Some(text) => text
                .parse::<f64>()
                .ok()
                .filter(|t| t.is_finite() && *t > 0.0)
                .ok_or_else(|| XtError::new(format!("The tempo must be a number above 0, not \"{text}\"")))?,
        };
        let number = match given(2) {
            None => 1,
            Some(text) => instrument(text)
                .ok_or_else(|| XtError::new(format!("There is no General MIDI instrument \"{text}\"")))?,
        };
        let channel = match given(3) {
            None => None,
            Some(text) => Some(
                text.parse::<u8>()
                    .ok()
                    .filter(|c| (1..=16).contains(c))
                    .ok_or_else(|| XtError::new(format!("A MIDI channel is 1 to 16, not \"{text}\"")))?
                    - 1,
            ),
        };
        let song = read_on(args[0].text(), tempo, number, channel);
        Ok(Value::from(write(&song)))
    });
    // MID-13: a take of midiStopRecording's, a tempo, and whether it starts
    // at the first message.
    interp.register_native("midiTakeToMIDIData", |args| {
        let given = |at: usize| {
            args.get(at)
                .map(|v| v.text().trim())
                .filter(|t| !t.is_empty())
        };
        let tempo = given(1).map_or(Ok(TEMPO), |t| {
            t.parse::<f64>().ok().filter(|t| *t > 0.0).ok_or_else(|| {
                XtError::new(format!("The tempo must be a number above 0, not \"{t}\""))
            })
        })?;
        let take = args.first().cloned().unwrap_or_default();
        let from_first = given(2).is_some_and(|t| t.eq_ignore_ascii_case("true"));
        Ok(Value::from(take::write(&take, tempo, from_first)?))
    });
    // For the handlers in stdlib/midi.xt: a take to a port's lines (MID-14),
    // and a file to them (MID-15).
    interp.register_native("xtMidiTakeLines", |args| {
        Ok(take::lines(&args.first().cloned().unwrap_or_default())?.into())
    });
    interp.register_native("xtMidiFileLines", |args| {
        let file = args.first().cloned().unwrap_or_default();
        let lines = take::read(&file.bytes())?;
        Ok(lines.into())
    });
    let text = |args: &[Value], at: usize| {
        args.get(at)
            .map(|v| v.text().trim().to_string())
            .unwrap_or_default()
    };
    let is_drums = |t: &str| {
        ["ch10", "drums", "true"]
            .iter()
            .any(|d| t.eq_ignore_ascii_case(d))
    };
    interp.register_native("midiNoteNumToName", move |args| {
        let note = text(args, 0).parse::<u8>().ok().filter(|n| *n < 128);
        Ok(note
            .map(|n| names::note_name(n, &text(args, 1)))
            .unwrap_or_default()
            .into())
    });
    interp.register_native("midiNoteNameToNum", move |args| {
        Ok(names::note_number(&text(args, 0)).to_string().into())
    });
    interp.register_native("gsInstrumentNumber", move |args| {
        let number = instrument(&text(args, 0));
        Ok(number.map(|n| n.to_string()).unwrap_or_default().into())
    });
    interp.register_native("gsPatchNumToName", move |args| {
        let program = text(args, 0).parse::<usize>().ok();
        Ok(program
            .map(|n| names::patch_name(n, is_drums(&text(args, 1))))
            .unwrap_or_default()
            .into())
    });
    interp.register_native("gsInstrumentNames", move |args| {
        let drums = is_drums(&text(args, 0));
        let all: Vec<String> = (0..128).map(|n| names::patch_name(n, drums)).collect();
        let csv = text(args, 1).eq_ignore_ascii_case("csv");
        Ok(all.join(if csv { "," } else { "\n" }).into())
    });
}
