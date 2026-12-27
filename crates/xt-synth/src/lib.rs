//! MIDI music as sound, with the instruments of a SoundFont 2 bank (SBK-2):
//! RustySynth (Nobuaki Tanaka, MIT) behind the few things libreXTalk needs.
//! Nothing here plays anything or reads a file: it takes bytes and gives
//! samples, so the same code serves `xt`, the native app, and a web page
//! (`web.rs`).

#[cfg(all(target_family = "wasm", target_os = "unknown"))]
mod web;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

use rustysynth::{MidiFile, MidiFileSequencer, SoundFont, Synthesizer, SynthesizerSettings};

/// RustySynth's own is 0.5, rather soft; at 1 some banks are too loud for
/// chords, and break up.
const VOLUME: f32 = 0.7;

/// Notes sounding at once, past which the oldest stops (SBK-9 asks for 10).
const NOTES: usize = 128;

/// Is this the start of a SoundFont? A DLS bank is a RIFF file too, of
/// another kind.
pub fn is_sound_font(start: &[u8]) -> bool {
    start.starts_with(b"RIFF") && start.get(8..12) == Some(b"sfbk")
}

/// A sound bank in memory; a copy shares it.
#[derive(Clone)]
pub struct Bank(Arc<SoundFont>);

impl Bank {
    pub fn read(bytes: &[u8]) -> Result<Bank, String> {
        if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"DLS ") {
            return Err("It is a DLS bank, and only SoundFont 2 banks can be read here".into());
        }
        if !is_sound_font(bytes) {
            return Err("It is not a SoundFont 2 bank".into());
        }
        // A bank may come from anywhere. A damaged one that RustySynth fails
        // on must not end the program.
        let read = catch_unwind(AssertUnwindSafe(|| SoundFont::new(&mut &bytes[..])));
        match read {
            Ok(Ok(font)) => Ok(Bank(Arc::new(font))),
            Ok(Err(e)) => Err(e.to_string()),
            Err(_) => Err("The sound bank is damaged".into()),
        }
    }
}

/// One piece of music being played, asked for its sound bit by bit.
pub struct Performance {
    sequencer: MidiFileSequencer,
    sample_rate: u32,
}

impl Performance {
    pub fn new(
        bank: &Bank,
        midi: &[u8],
        sample_rate: u32,
        looping: bool,
    ) -> Result<Performance, String> {
        let read = catch_unwind(AssertUnwindSafe(|| MidiFile::new(&mut &midi[..])));
        let music = match read {
            Ok(Ok(music)) => Arc::new(music),
            Ok(Err(e)) => return Err(e.to_string()),
            Err(_) => return Err("This is not MIDI data".into()),
        };
        // One of no length would go round forever.
        let looping = looping && music.get_length() > 0.0;
        let rate = i32::try_from(sample_rate).map_err(|e| e.to_string())?;
        let mut settings = SynthesizerSettings::new(rate);
        settings.maximum_polyphony = NOTES;
        let mut synth = Synthesizer::new(&bank.0, &settings).map_err(|e| e.to_string())?;
        synth.set_master_volume(VOLUME);
        let mut sequencer = MidiFileSequencer::new(synth);
        sequencer.play(&music, looping);
        Ok(Performance {
            sequencer,
            sample_rate,
        })
    }

    /// 1 is the music's own speed.
    pub fn set_speed(&mut self, speed: f64) {
        if speed.is_finite() && speed >= 0.0 {
            self.sequencer.set_speed(speed);
        }
    }

    /// The next samples, for the left and the right ear: as many as there
    /// is room for, which must be the same in both.
    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let count = left.len().min(right.len());
        self.sequencer
            .render(&mut left[..count], &mut right[..count]);
    }

    /// Go on to a place, in seconds of the music at the speed set. What is
    /// passed is played without being heard, so that instruments, volumes,
    /// and held notes are as they would be there.
    pub fn skip(&mut self, seconds: f64) {
        let mut left = [0.0; 1024];
        let mut right = [0.0; 1024];
        let mut frames = (seconds.max(0.0) * f64::from(self.sample_rate)) as u64;
        while frames > 0 {
            let count = frames.min(1024) as usize;
            self.render(&mut left[..count], &mut right[..count]);
            frames -= count as u64;
        }
    }

    /// Has the last note been played? It may still ring.
    pub fn is_over(&self) -> bool {
        self.sequencer.end_of_sequence()
    }
}
