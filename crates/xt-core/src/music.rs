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
    /// A springy, wobbling pitch, synthesized: `synthboing`.
    Boing,
    /// A recorded sound, pitch-shifted to each note: `boing`, the
    /// maintainer's own recording (2026-12-02), not Apple's.
    Sampled(&'static [u8]),
}

/// The maintainer's recorded boing: mono, 8-bit, 11,127 samples a second.
const BOING: &[u8] = include_bytes!("sounds/boing.wav");

/// The note a sample sounds at when played unshifted: middle C, as
/// HyperCard's sampled voices were (as remembered; Provisional).
const SAMPLE_NOTE: f64 = 60.0;

fn voice(name: &str) -> Voice {
    match name.to_lowercase().as_str() {
        "harpsichord" | "piano" => Voice::Harpsichord,
        "flute" => Voice::Flute,
        "synthboing" => Voice::Boing,
        "boing" => Voice::Sampled(BOING),
        _ => Voice::Harpsichord,
    }
}

/// The voices `play` knows by name (SND-3); any other name with notes
/// that is not a clip or a file plays the harpsichord.
pub fn voice_names() -> &'static [&'static str] {
    &["boing", "flute", "harpsichord", "piano", "synthboing"]
}

const RATE: u32 = 22_050;

/// SND-9: the notes played on a sound file's own samples, from its base
/// note and with its loop (`smpl`, MED-3), as a mono 16-bit WAV file; or
/// `None` when it isn't a WAV file of 8- or 16-bit samples.
pub fn render_on_sound(file: &[u8], notes: &[Note]) -> Option<Vec<u8>> {
    read_wav(file).map(|pcm| wav(&render_sampled(&pcm, notes)))
}

/// SND-10: a sound played with no notes plays as middle C, as HyperCard
/// played a sampled sound as a note (*Inside Macintosh: Sound*: a note
/// is played from the sound's base frequency), so a sound whose base note
/// isn't middle C plays faster or slower than its rate, all of it. The
/// maintainer's Monty Python stacks mark their speech as note 72 and sound
/// an octave too high played at their rate (heard 2026-12-24 in Safari and
/// Firefox); their "Spam", marked 60, and the rest sound right this way
/// (the maintainer, by ear, 2026-12-24). Returns the
/// WAV file with its rate changed, the samples untouched, or `None` when
/// it has no `smpl` chunk, its note is middle C, or it isn't a WAV file.
pub fn at_middle_c(file: &[u8]) -> Option<Vec<u8>> {
    let pcm = read_wav(file)?;
    if pcm.base_note == SAMPLE_NOTE {
        return None;
    }
    let factor = 2f64.powf((SAMPLE_NOTE - pcm.base_note) / 12.0);
    let mut out = file.to_vec();
    let le32 = |b: &[u8], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let mut at = 12;
    while at + 8 <= out.len() {
        let len = le32(&out, at + 4) as usize;
        let body = at + 8;
        if &out[at..at + 4] == b"fmt " && body + 16 <= out.len() {
            let rate = (f64::from(le32(&out, body + 4)) * factor).round().max(1.0) as u32;
            let block = u32::from(u16::from_le_bytes([out[body + 12], out[body + 13]]));
            out[body + 4..body + 8].copy_from_slice(&rate.to_le_bytes());
            out[body + 8..body + 12].copy_from_slice(&(rate * block).to_le_bytes());
            return Some(out);
        }
        // Chunks are padded to an even length.
        at = body + len + (len & 1);
    }
    None
}

/// The notes as a mono 16-bit WAV file at 22,050 samples a second.
pub fn render_wav(instrument: &str, notes: &[Note]) -> Vec<u8> {
    let voice = voice(instrument);
    if let Voice::Sampled(file) = voice {
        if let Some(pcm) = read_wav(file) {
            return wav(&render_sampled(&pcm, notes));
        }
    }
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
                Voice::Harpsichord | Voice::Sampled(_) => (freq, (-t * 6.0).exp()),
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
                Voice::Harpsichord | Voice::Sampled(_) => {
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

/// A sound's samples, mono, from -1.0 to 1.0, and its rate; the MIDI note
/// it sounds at unshifted, and its loop's first and last frames (SND-9,
/// from a `smpl` chunk, MED-3).
struct Pcm {
    samples: Vec<f64>,
    rate: f64,
    base_note: f64,
    sustain: Option<(usize, usize)>,
}

/// Read a PCM WAV file: 8-bit (unsigned) or 16-bit, any number of
/// channels (mixed to mono), any rate. Anything else is `None`.
fn read_wav(bytes: &[u8]) -> Option<Pcm> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let u16_at = |i: usize| {
        bytes
            .get(i..i + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
    };
    let u32_at = |i: usize| {
        bytes
            .get(i..i + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let (mut channels, mut rate, mut bits) = (0usize, 0u32, 0u16);
    let mut data: Option<&[u8]> = None;
    // SND-9: middle C and no loop unless a `smpl` chunk says otherwise.
    let (mut base_note, mut sustain) = (SAMPLE_NOTE, None);
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let len = u32_at(at + 4)? as usize;
        let body = at + 8;
        let end = body.checked_add(len)?.min(bytes.len());
        if id == b"fmt " {
            if u16_at(body)? != 1 {
                return None; // not plain PCM
            }
            channels = u16_at(body + 2)? as usize;
            rate = u32_at(body + 4)?;
            bits = u16_at(body + 14)?;
        } else if id == b"data" {
            data = Some(&bytes[body..end]);
        } else if id == b"smpl" {
            // The unity note at 12, the loop count at 28, the first loop's
            // first and last frames at 44 and 48 (MED-3).
            if let Some(note) = u32_at(body + 12).filter(|n| *n <= 127) {
                base_note = f64::from(note);
            }
            if u32_at(body + 28).unwrap_or(0) > 0 {
                if let (Some(a), Some(b)) = (u32_at(body + 44), u32_at(body + 48)) {
                    if b > a {
                        sustain = Some((a as usize, b as usize));
                    }
                }
            }
        }
        // Chunks are padded to an even length.
        at = body + len + (len & 1);
    }
    let data = data?;
    if channels == 0 || rate == 0 {
        return None;
    }
    let width = match bits {
        8 => 1,
        16 => 2,
        _ => return None,
    };
    let frame = width * channels;
    let samples = data
        .chunks_exact(frame)
        .map(|f| {
            let sum: f64 = f
                .chunks_exact(width)
                .map(|s| match width {
                    1 => (s[0] as f64 - 128.0) / 128.0,
                    _ => i16::from_le_bytes([s[0], s[1]]) as f64 / 32768.0,
                })
                .sum();
            sum / channels as f64
        })
        .collect();
    Some(Pcm {
        samples,
        rate: rate as f64,
        base_note,
        sustain,
    })
}

/// Play a sample at each note's pitch (SND-3): read faster for higher
/// notes, slower for lower, with linear interpolation, from the sound's
/// base note (SND-9). A note longer than the sound is silent after it,
/// unless the sound has a loop: then the loop repeats until the note ends,
/// as a sampled instrument's sustain loop does (*Inside Macintosh: Sound*).
/// A shorter note cuts it off, fading out so it doesn't click. A rest is
/// silence.
fn render_sampled(pcm: &Pcm, notes: &[Note]) -> Vec<i16> {
    let mut out = Vec::new();
    for note in notes {
        let count = (note.secs * RATE as f64).round() as usize;
        let Some(midi) = note.midi else {
            out.extend(std::iter::repeat_n(0, count));
            continue;
        };
        let step = 2f64.powf((midi as f64 - pcm.base_note) / 12.0) * pcm.rate / RATE as f64;
        for n in 0..count {
            let mut pos = n as f64 * step;
            if let Some((first, last)) = pcm.sustain {
                // Past the loop's last frame, go round it again.
                let (first, len) = (first as f64, (last + 1 - first) as f64);
                if pos > first + len {
                    pos = first + (pos - first) % len;
                }
            }
            let i = pos as usize;
            let Some(&a) = pcm.samples.get(i) else {
                out.push(0);
                continue;
            };
            let b = pcm.samples.get(i + 1).copied().unwrap_or(0.0);
            let x = a + (b - a) * (pos - i as f64);
            let left = (count - n) as f64 / RATE as f64;
            let edge = (left / 0.01).min(1.0);
            out.push((x * edge * 0.9 * i16::MAX as f64) as i16);
        }
    }
    out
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
    #[test]
    fn the_recorded_boing_is_read_and_pitch_shifted() {
        // The maintainer's recording: mono, 8-bit, 11,127 a second, 0.7 s.
        let pcm = super::read_wav(super::BOING).unwrap();
        assert_eq!(pcm.rate, 11_127.0);
        assert_eq!(pcm.samples.len(), 7_787);
        let samples = |w: &[u8]| -> Vec<i16> {
            w[44..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| i16::from_le_bytes(*b))
                .collect()
        };
        let last_sound = |s: &[i16]| s.iter().rposition(|x| x.abs() > 300).unwrap_or(0);
        // Middle C plays the sample as recorded: a whole note lasts its 0.7 s.
        let c4 = samples(&render_wav("boing", &parse_notes("c4w", 120.0).unwrap().0));
        assert_eq!(c4.len(), 2 * 22_050);
        let c4_end = last_sound(&c4) as f64 / 22_050.0;
        assert!((0.55..=0.71).contains(&c4_end), "{c4_end}");
        // An octave up reads it twice as fast, so it ends in half the time.
        let c5 = samples(&render_wav("boing", &parse_notes("c5w", 120.0).unwrap().0));
        let c5_end = last_sound(&c5) as f64 / 22_050.0;
        assert!((c5_end - c4_end / 2.0).abs() < 0.03, "{c5_end} vs {c4_end}");
        // It is not the synthesized one, which keeps its own name.
        assert_ne!(
            render_wav("boing", &parse_notes("c", 120.0).unwrap().0),
            render_wav("synthboing", &parse_notes("c", 120.0).unwrap().0)
        );
        // A rest is silence; a short note is cut off.
        let short = samples(&render_wav(
            "boing",
            &parse_notes("c4s r", 120.0).unwrap().0,
        ));
        assert_eq!(short.len(), (0.25 * 22_050.0) as usize);
        assert!(short[short.len() / 2..].iter().all(|&x| x == 0));
    }

    /// SND-9: a sound with a loop keeps sounding through a long note by
    /// going round its loop; without one it is silent after its end.
    #[test]
    fn a_looped_sound_sustains_a_long_note() {
        // Ten frames at 22,050, all loud; looped over frames 4 to 7.
        let mut wav = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        wav.extend(16u32.to_le_bytes());
        wav.extend([1, 0, 1, 0]);
        wav.extend(22_050u32.to_le_bytes());
        wav.extend(22_050u32.to_le_bytes());
        wav.extend([1, 0, 8, 0]);
        wav.extend(b"data");
        wav.extend(10u32.to_le_bytes());
        wav.extend([255; 10]);
        let looped = crate::sound_file::with_tuning(
            wav.clone(),
            60,
            &[crate::sound_file::Loop {
                start: 4,
                end: 7,
                back_and_forth: false,
            }],
        );
        let notes = parse_notes("c4w", 120.0).unwrap().0;
        let loud = |file: &[u8]| {
            let out = render_on_sound(file, &notes).unwrap();
            // Halfway through the note, well past the sound's ten frames.
            let n = (out.len() - 44) / 4;
            i16::from_le_bytes([out[44 + 2 * n], out[45 + 2 * n]])
        };
        assert!(loud(&looped) > 20_000);
        assert_eq!(loud(&wav), 0);
        let pcm = read_wav(&looped).unwrap();
        assert_eq!((pcm.base_note, pcm.sustain), (60.0, Some((4, 7))));
    }

    #[test]
    fn read_wav_refuses_what_it_cant_read() {
        assert!(super::read_wav(b"not a wav file").is_none());
        // Our own 16-bit output reads back.
        let ours = render_wav("flute", &parse_notes("c", 120.0).unwrap().0);
        let pcm = super::read_wav(&ours).unwrap();
        assert_eq!(pcm.rate, 22_050.0);
        assert_eq!(pcm.samples.len(), (ours.len() - 44) / 2);
    }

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
