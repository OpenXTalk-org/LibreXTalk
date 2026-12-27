//! Playing with a synthesizer of our own, `xt-synth`, which is RustySynth
//! (SBK-2): wherever there is a SoundFont and a way to play a sound file. It
//! makes the music into a sound file, which the system's own program plays,
//! as for every other sound (SND-2), so no sound library is linked in.

use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use xt_synth::{Bank, Performance};

use crate::player::Player;
use crate::run::{lock, sound_command, Job, Running, TempFile};

const RATE: u32 = 44_100;

/// Notes ring on after the music's end, at most this long, in seconds.
const RINGING: u32 = 4;

/// The longest piece, in seconds: a WAV file's size is a 32-bit number.
const LONGEST: f64 = 6.0 * 3600.0;

pub fn is_there() -> bool {
    sound_command(Path::new("")).is_some()
}

pub fn find() -> Option<Box<dyn Player>> {
    Some(Box::new(Rusty::default()))
}

/// SoundFont 2 only. SF3 banks begin the same way and have this ending; one
/// with another name is refused when it is read.
pub fn reads(bank: &Path) -> bool {
    if bank
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("sf3"))
    {
        return false;
    }
    let mut start = [0; 12];
    let read = std::fs::File::open(bank).and_then(|mut f| f.read_exact(&mut start));
    read.is_ok() && xt_synth::is_sound_font(&start)
}

/// A bank kept for the next music, and which file it was.
struct Kept {
    path: PathBuf,
    changed: Option<SystemTime>,
    bank: Bank,
}

struct Loaded {
    midi: Arc<[u8]>,
    bank: Bank,
    seconds: f64,
}

struct State {
    kept: Option<Kept>,
    loaded: Option<Loaded>,
    playing: Option<Running>,
    /// Where it was stopped, or where what plays began, in seconds.
    place: f64,
    rate: f64,
}

/// A player's state; `Default` can't give a rate of 1.
struct Rusty(Mutex<State>);

impl Default for Rusty {
    fn default() -> Self {
        Rusty(Mutex::new(State {
            kept: None,
            loaded: None,
            playing: None,
            place: 0.0,
            rate: 1.0,
        }))
    }
}

impl State {
    fn bank(&mut self, path: &Path) -> Result<Bank, String> {
        let changed = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        if let Some(kept) = &self.kept {
            if kept.path == path && kept.changed == changed {
                return Ok(kept.bank.clone());
            }
        }
        // Two large ones at once may be too much.
        self.kept = None;
        let bank = std::fs::read(path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| Bank::read(&bytes))
            .map_err(|e| format!("Can't use the sound bank \"{}\": {e}", path.display()))?;
        self.kept = Some(Kept {
            path: path.to_path_buf(),
            changed,
            bank: bank.clone(),
        });
        Ok(bank)
    }

    fn place(&self) -> f64 {
        let (Some(loaded), Some(playing)) = (&self.loaded, &self.playing) else {
            return self.place;
        };
        let now = self.place + playing.heard() * self.rate;
        if playing.looping && loaded.seconds > 0.0 {
            now % loaded.seconds
        } else {
            now.min(loaded.seconds)
        }
    }

    fn stop(&mut self) {
        let place = self.place();
        if let Some(playing) = self.playing.take() {
            playing.stop();
            self.place = place;
        }
    }

    fn start(&mut self, looping: bool) {
        self.stop();
        let Some(loaded) = &self.loaded else {
            return;
        };
        if self.place >= loaded.seconds {
            self.place = 0.0;
        }
        let (midi, bank) = (loaded.midi.clone(), loaded.bank.clone());
        let (seconds, place, rate) = (loaded.seconds, self.place, self.rate);
        self.playing = Some(Running::start(looping, move |stop| {
            let mut music = Performance::new(&bank, &midi, RATE, looping).ok()?;
            music.set_speed(rate);
            music.skip(place / rate);
            // What loops is one whole round, from this place back to it.
            let length = if looping { seconds } else { seconds - place };
            let file = record(&mut music, length / rate, looping, stop)?;
            let words = sound_command(file.path())?;
            let file = Arc::new(file);
            Some(Job { words, _file: file })
        }));
    }

    /// Do something to what plays, which must begin again for it.
    fn change(&mut self, how: impl FnOnce(&mut State)) {
        let looping = self.playing.as_ref().filter(|p| !p.is_over());
        let looping = looping.map(|p| p.looping);
        self.stop();
        how(self);
        if let Some(looping) = looping {
            self.start(looping);
        }
    }
}

/// The music as a WAV file of this many seconds, and the ringing after it;
/// none if told to stop, or it can't be written.
fn record(
    music: &mut Performance,
    seconds: f64,
    looping: bool,
    stop: &AtomicBool,
) -> Option<TempFile> {
    let ringing = if looping { 0 } else { RINGING * RATE };
    let frames = (seconds.min(LONGEST) * f64::from(RATE)).round() as u32 + ringing;
    let (file, to) = TempFile::new("wav").ok()?;
    let mut to = BufWriter::new(to);
    to.write_all(&wav_header(frames)).ok()?;
    let (mut left, mut right) = ([0.0; 4096], [0.0; 4096]);
    let mut remaining = frames;
    while remaining > 0 {
        if stop.load(Ordering::SeqCst) {
            return None;
        }
        let count = remaining.min(4096) as usize;
        music.render(&mut left[..count], &mut right[..count]);
        for (l, r) in left[..count].iter().zip(&right[..count]) {
            // `as` keeps what is too loud at the loudest there is.
            to.write_all(&((l * 32767.0) as i16).to_le_bytes()).ok()?;
            to.write_all(&((r * 32767.0) as i16).to_le_bytes()).ok()?;
        }
        remaining -= count as u32;
    }
    to.flush().ok()?;
    Some(file)
}

/// 16 bits, two channels.
fn wav_header(frames: u32) -> Vec<u8> {
    let size = frames * 4;
    let mut out = b"RIFF".to_vec();
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 4).to_le_bytes());
    out.extend(b"\x04\0\x10\0data");
    out.extend(size.to_le_bytes());
    out
}

impl Player for Rusty {
    fn needs_bank(&self) -> bool {
        true
    }

    fn load(&self, data: &[u8], bank: Option<&Path>) -> Result<f64, String> {
        let seconds = crate::length(data).ok_or("This is not MIDI data")?;
        let mut state = lock(&self.0);
        let bank = state.bank(bank.ok_or("RustySynth needs a sound bank")?)?;
        // To know now, and not on the thread, that it can be played.
        Performance::new(&bank, data, RATE, false)?;
        state.stop();
        state.place = 0.0;
        state.rate = 1.0;
        state.loaded = Some(Loaded {
            midi: data.into(),
            bank,
            seconds,
        });
        Ok(seconds)
    }

    fn start(&self, looping: bool) {
        lock(&self.0).start(looping);
    }

    fn stop(&self) {
        lock(&self.0).stop();
    }

    fn is_playing(&self) -> bool {
        let state = lock(&self.0);
        state.playing.as_ref().is_some_and(|p| !p.is_over())
    }

    fn length(&self) -> f64 {
        lock(&self.0).loaded.as_ref().map_or(0.0, |l| l.seconds)
    }

    fn place(&self) -> f64 {
        lock(&self.0).place()
    }

    fn go_to(&self, seconds: f64) {
        lock(&self.0).change(|state| {
            let end = state.loaded.as_ref().map_or(0.0, |l| l.seconds);
            state.place = seconds.min(end);
        });
    }

    fn set_rate(&self, rate: f32) {
        // Below this a short piece would fill the disk.
        let rate = f64::from(rate).clamp(0.05, 32.0);
        lock(&self.0).change(|state| state.rate = rate);
    }

    fn finish(&self) {
        let playing = lock(&self.0).playing.take();
        if let Some(playing) = playing {
            playing.finish();
        }
    }
}

impl Drop for Rusty {
    fn drop(&mut self) {
        lock(&self.0).stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bank() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../xt-synth/tests/sine.sf2")
    }

    fn song() -> Vec<u8> {
        crate::write(&crate::read("a4q a4 a4 a4", 120.0, 1))
    }

    /// Nothing is played: the sound file is made and looked at.
    #[test]
    fn sbk_2_music_becomes_a_sound_file() {
        let bank = Bank::read(&std::fs::read(bank()).unwrap()).unwrap();
        for (looping, seconds) in [(false, 2 + RINGING), (true, 2)] {
            let mut music = Performance::new(&bank, &song(), RATE, looping).unwrap();
            let go = AtomicBool::new(false);
            let file = record(&mut music, 2.0, looping, &go).unwrap();
            let bytes = std::fs::read(file.path()).unwrap();
            assert_eq!(bytes.len() as u32, 44 + seconds * RATE * 4);
            assert_eq!(bytes[..44], wav_header(seconds * RATE));
            let loud = bytes[44..]
                .chunks(2)
                .map(|b| i16::from_le_bytes([b[0], b[1]]));
            assert!(loud.max().unwrap() > 1000);
            let path = file.path().to_path_buf();
            drop(file);
            assert!(!path.exists());
        }
        let mut music = Performance::new(&bank, &song(), RATE, false).unwrap();
        assert!(record(&mut music, 2.0, false, &AtomicBool::new(true)).is_none());
    }

    /// With the system's own program for sounds, and music that is a rest.
    #[test]
    fn sbk_2_it_starts_moves_and_stops() {
        if !is_there() {
            return;
        }
        let rusty = Rusty::default();
        // Its one event is its end, after four quarter notes of 96 ticks.
        let rest = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk\0\0\0\x05\x83\0\xFF\x2F\0";
        assert_eq!(rusty.load(rest, Some(&bank())), Ok(2.0));
        rusty.start(true);
        let begun = std::time::Instant::now();
        let until = |done: &dyn Fn() -> bool| {
            while !done() {
                assert!(begun.elapsed().as_secs() < 30, "it never started");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        };
        until(&|| rusty.place() > 0.0);
        rusty.set_rate(2.0);
        rusty.go_to(1.0);
        assert!(rusty.place() >= 1.0);
        until(&|| rusty.place() > 1.0);
        rusty.stop();
        assert!(!rusty.is_playing());
        let place = rusty.place();
        assert!(place > 0.0 && place == rusty.place());
    }

    #[test]
    fn sbk_2_it_loads_a_sound_font_and_nothing_else() {
        let rusty = Rusty::default();
        assert!(reads(&bank()) && !reads(Path::new("/no/such.sf2")));
        assert_eq!(rusty.load(&song(), Some(&bank())), Ok(2.0));
        assert_eq!(
            (rusty.length(), rusty.place(), rusty.is_playing()),
            (2.0, 0.0, false)
        );
        // Without playing, a place is only remembered.
        rusty.go_to(1.5);
        assert_eq!(rusty.place(), 1.5);
        rusty.go_to(9.0);
        assert_eq!(rusty.place(), 2.0);
        assert!(rusty.load(b"no", Some(&bank())).is_err());
        let not_a_bank = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        assert!(rusty
            .load(&song(), Some(&not_a_bank))
            .unwrap_err()
            .contains("Cargo.toml"));
        assert!(rusty.load(&song(), None).is_err());
    }
}
