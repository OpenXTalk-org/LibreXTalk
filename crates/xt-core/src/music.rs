//! `play` (SND-2 to SND-4): HyperCard's note strings, and a small
//! synthesizer that turns them into a WAV file a host can play.
//!
//! The note format is HyperCard's, as remembered from its documentation
//! (Provisional; check against the HyperTalk references): each note is a
//! name `a` to `g` (or `r` for a rest), then optionally `#` or `b`, an
//! octave digit, and a duration letter `w h q e s t x` (whole to 64th),
//! which may be followed by `.` (dotted) or `3` (a triplet). A MIDI note
//! number (`60` is middle C) may stand for the name, accidental, and
//! octave. An octave or duration left out is the previous note's
//! (confirmed by the maintainer, 2026-12-02); the first note starts at
//! octave 4, a quarter note. The voices are our own simple
//! synthesis, not anyone's recorded samples (CLAUDE.md section 4).

use crate::error::XtError;

/// HyperCard's default tempo, in quarter notes a minute (confirmed by the
/// maintainer, 2026-12-02).
pub const DEFAULT_TEMPO: f64 = 120.0;

/// One note: a MIDI number (none for a rest) and its length in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    pub midi: Option<u8>,
    pub secs: f64,
}

/// Read a note string at a tempo. The second list holds warnings
/// (SND-4): notes skipped because they can't be read, and notes played but
/// not as written. Only a tempo that isn't above 0 is an error.
pub fn parse_notes(text: &str, tempo: f64) -> Result<(Vec<Note>, Vec<String>), XtError> {
    if !(tempo.is_finite() && tempo > 0.0) {
        return Err(XtError::new(format!(
            "The tempo must be above 0, not {tempo}"
        )));
    }
    let quarter = 60.0 / tempo;
    let mut octave: i32 = 4;
    let mut beats = 1.0; // the last note's length, in quarter notes
    let mut notes = Vec::new();
    let mut warnings = Vec::new();
    for word in text.split(|c: char| c.is_whitespace() || c == ',') {
        if word.is_empty() {
            continue;
        }
        // A note that can't be read is skipped with a warning, as HyperCard
        // skipped what it couldn't read (maintainer, 2026-12-02), and the
        // octave and length carried on are left as they were.
        match read_note(word, octave, beats, &mut warnings) {
            Some((midi, new_octave, new_beats)) => {
                octave = new_octave;
                beats = new_beats;
                notes.push(Note {
                    midi,
                    secs: beats * quarter,
                });
            }
            None => warnings.push(format!("Can't read the note \"{word}\", so it is skipped")),
        }
    }
    Ok((notes, warnings))
}

/// Can this word be read as a note (SND-5)? `e.`, which plays with a
/// warning, counts.
pub fn is_note(word: &str) -> bool {
    !word.is_empty() && read_note(word, 4, 1.0, &mut Vec::new()).is_some()
}

/// One note, given the octave and length carried from the note before:
/// its MIDI number (none for a rest) and the octave and length it carries
/// on, or `None` if it can't be read.
fn read_note(
    word: &str,
    mut octave: i32,
    mut beats: f64,
    warnings: &mut Vec<String>,
) -> Option<(Option<u8>, i32, f64)> {
    let chars: Vec<char> = word.to_lowercase().chars().collect();
    let mut i = 0;
    let pitch: Option<i32>;
    if chars[0].is_ascii_digit() {
        // A MIDI number: all its digits.
        let mut n = 0i32;
        while i < chars.len() && chars[i].is_ascii_digit() {
            n = n
                .saturating_mul(10)
                .saturating_add(chars[i].to_digit(10).unwrap_or(0) as i32);
            i += 1;
        }
        if n > 127 {
            return None;
        }
        octave = n / 12 - 1;
        pitch = Some(n);
    } else {
        let step = match chars[0] {
            'c' => Some(0),
            'd' => Some(2),
            'e' => Some(4),
            'f' => Some(5),
            'g' => Some(7),
            'a' => Some(9),
            'b' => Some(11),
            'r' => None,
            _ => return None,
        };
        i = 1;
        let mut shift = 0;
        // `b` right after the name is a flat (`bb` is B flat).
        while i < chars.len() && (chars[i] == '#' || chars[i] == 'b') {
            shift += if chars[i] == '#' { 1 } else { -1 };
            i += 1;
        }
        if i < chars.len() && chars[i].is_ascii_digit() {
            octave = chars[i].to_digit(10).unwrap_or(4) as i32;
            i += 1;
        }
        pitch = step.map(|s| (octave + 1) * 12 + s + shift);
    }
    // A duration letter, then `.` or `3`. A note with neither keeps the
    // last note's length (confirmed). `.` or `3` with no letter (`e.`)
    // plays at the last note's length, as MIDI's running status does, with
    // a warning (maintainer, 2026-12-02).
    if i < chars.len() {
        if let Some(b) = match chars[i] {
            'w' => Some(4.0),
            'h' => Some(2.0),
            'q' => Some(1.0),
            'e' => Some(0.5),
            's' => Some(0.25),
            't' => Some(0.125),
            'x' => Some(0.0625),
            _ => None,
        } {
            beats = b;
            i += 1;
            while i < chars.len() {
                match chars[i] {
                    '.' => beats *= 1.5,
                    '3' => beats *= 2.0 / 3.0,
                    _ => return None,
                }
                i += 1;
            }
        } else if chars[i..].iter().all(|&c| c == '.' || c == '3') {
            warnings.push(format!(
                "The note \"{word}\" has no length letter before its {}, so it plays as long as the note before it",
                if chars[i] == '.' { "dot" } else { "triplet mark" }
            ));
        } else {
            return None;
        }
    }
    let midi = match pitch {
        Some(p) if (0..=127).contains(&p) => Some(p as u8),
        Some(_) => return None,
        None => None,
    };
    Some((midi, octave, beats))
}

/// The voices: how a note sounds. Unknown names get the harpsichord, the
/// default sound (maintainer, 2026-12-02).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Voice {
    /// Bright and quickly fading, like a plucked string: the default.
    Harpsichord,
    /// Breathy and steady.
    Flute,
    /// A springy, wobbling pitch: `synthboing`, and `boing` until a
    /// recorded boing is added.
    Boing,
}

fn voice(name: &str) -> Voice {
    match name.to_lowercase().as_str() {
        "harpsichord" | "piano" => Voice::Harpsichord,
        "flute" => Voice::Flute,
        "synthboing" | "boing" => Voice::Boing,
        _ => Voice::Harpsichord,
    }
}

/// The voices `play` knows by name (SND-3); any other name with notes
/// that is not a clip or a file plays the harpsichord.
pub fn voice_names() -> &'static [&'static str] {
    &["boing", "flute", "harpsichord", "piano", "synthboing"]
}

const RATE: u32 = 22_050;

/// The notes as a mono 16-bit WAV file at 22,050 samples a second.
pub fn render_wav(instrument: &str, notes: &[Note]) -> Vec<u8> {
    let voice = voice(instrument);
    let mut samples: Vec<i16> = Vec::new();
    // A little pseudo-random noise for the flute's breath, the same every
    // time so the output is reproducible.
    let mut seed: u32 = 0x1234_5678;
    for note in notes {
        let count = (note.secs * RATE as f64).round() as usize;
        let Some(midi) = note.midi else {
            samples.extend(std::iter::repeat_n(0, count));
            continue;
        };
        let freq = 440.0 * 2f64.powf((midi as f64 - 69.0) / 12.0);
        let mut phase = 0.0f64;
        for n in 0..count {
            let t = n as f64 / RATE as f64;
            let left = (count - n) as f64 / RATE as f64;
            // A short fade in and out so notes don't click.
            let edge = (t / 0.005).min(1.0) * (left / 0.01).min(1.0);
            let (f, v) = match voice {
                Voice::Harpsichord => (freq, (-t * 6.0).exp()),
                Voice::Flute => (
                    freq * (1.0 + 0.003 * (t * 30.0).sin()),
                    1.0 - (-t * 30.0).exp(),
                ),
                Voice::Boing => (
                    freq * (1.0 + 0.6 * (-t * 8.0).exp() * (t * 40.0).cos()),
                    (-t * 4.0).exp(),
                ),
            };
            phase += f / RATE as f64;
            let x = std::f64::consts::TAU * phase;
            let wave = match voice {
                Voice::Boing => x.sin(),
                Voice::Harpsichord => {
                    x.sin() * 0.6 + (2.0 * x).sin() * 0.25 + (3.0 * x).sin() * 0.15
                }
                Voice::Flute => {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let noise = (seed >> 16) as f64 / 32768.0 - 1.0;
                    x.sin() * 0.9 + (2.0 * x).sin() * 0.08 + noise * 0.04
                }
            };
            samples.push((wave * v * edge * 0.3 * i16::MAX as f64) as i16);
        }
    }
    wav(&samples)
}

/// A WAV file of mono 16-bit samples. RIFF is little-endian, whatever the
/// machine (CLAUDE.md 5.15).
fn wav(samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

/// What kind of sound file the bytes are, as a file extension (`wav`,
/// `aiff`, `mp3`, `ogg`, `m4a`, `mid`), or empty if unknown. Hosts use it
/// to name a temporary file or a blob.
pub fn sound_type(bytes: &[u8]) -> &'static str {
    let at = |i: usize, tag: &[u8]| bytes.len() >= i + tag.len() && &bytes[i..i + tag.len()] == tag;
    if at(0, b"RIFF") && at(8, b"WAVE") {
        "wav"
    } else if at(0, b"FORM") && (at(8, b"AIFF") || at(8, b"AIFC")) {
        "aiff"
    } else if at(0, b"ID3") || (bytes.len() > 1 && bytes[0] == 0xFF && bytes[1] & 0xE0 == 0xE0) {
        "mp3"
    } else if at(0, b"OggS") {
        "ogg"
    } else if at(4, b"ftyp") {
        "m4a"
    } else if at(0, b"MThd") {
        "mid"
    } else {
        ""
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_carry_their_octave_and_length() {
        let (n, warnings) = parse_notes("c4q e g c5h r e. 60 bb3e3 d.", 60.0).unwrap();
        let midi: Vec<Option<u8>> = n.iter().map(|n| n.midi).collect();
        assert_eq!(
            midi,
            vec![
                Some(60),
                Some(64),
                Some(67),
                Some(72),
                None,
                Some(76),
                Some(60),
                Some(58),
                Some(50)
            ]
        );
        let secs: Vec<f64> = n
            .iter()
            .map(|n| (n.secs * 1000.0).round() / 1000.0)
            .collect();
        // `e.` and `d.` have no length letter: the last note's length, with
        // a warning each (SND-4).
        assert_eq!(secs, vec![1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 0.333, 0.333]);
        assert_eq!(warnings.len(), 2);
        assert!(warnings[0].contains("\"e.\""), "{warnings:?}");
        // The first note's length, with nothing before it, is a quarter.
        let (n, w) = parse_notes("g.", 60.0).unwrap();
        assert_eq!((n[0].secs, w.len()), (1.0, 1));
        // Unreadable notes are skipped with a warning, and don't change
        // the octave or length carried on.
        let (n, w) = parse_notes("c5h c4z h c4q.x 200 e", 60.0).unwrap();
        let got: Vec<(Option<u8>, f64)> = n.iter().map(|n| (n.midi, n.secs)).collect();
        assert_eq!(got, vec![(Some(72), 2.0), (Some(76), 2.0)]);
        assert_eq!(w.len(), 4, "{w:?}");
        assert!(
            w[0].contains("\"c4z\"") && w[0].contains("skipped"),
            "{w:?}"
        );
        assert!(parse_notes("c", 0.0).is_err());
    }

    #[test]
    fn a_wav_is_as_long_as_its_notes() {
        let (notes, _) = parse_notes("c4q r", 120.0).unwrap();
        let wav = render_wav("flute", &notes);
        assert_eq!(sound_type(&wav), "wav");
        // Two half seconds at 22,050 samples, two bytes each, plus the header.
        assert_eq!(wav.len(), 44 + 22_050 * 2);
        assert_eq!(render_wav("flute", &notes), wav, "the same every time");
    }
}
