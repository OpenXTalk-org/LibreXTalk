//! Playing with FluidSynth's own program, `fluidsynth`, where a person has
//! installed it (SBK-15): the fallback where the system has no synthesizer.
//! It runs as a separate program and nothing of it is included here, as it
//! is LGPL.
//!
//! The program plays a file from its start to its end, so there is no
//! going to a place and no other rate: those do nothing.

use std::ffi::OsString;
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::player::Player;
use crate::run::{lock, look_in, Job, Running, TempFile};

/// The `PATH` a script set (ENV-2), in place of this program's own.
static SET_PATH: Mutex<Option<OsString>> = Mutex::new(None);

pub fn set_path(path: Option<&str>) {
    *lock(&SET_PATH) = path.map(OsString::from);
}

/// Where `fluidsynth` is: a folder of the `PATH`, or one where Homebrew or
/// MacPorts puts commands, which the `PATH` of an app opened from the Finder
/// lacks.
fn program() -> Option<PathBuf> {
    let set = lock(&SET_PATH).clone();
    let path = set.or_else(|| std::env::var_os("PATH")).unwrap_or_default();
    let more = ["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"];
    look_in(
        "fluidsynth",
        std::env::split_paths(&path).chain(more.iter().map(PathBuf::from)),
    )
}

pub fn is_there() -> bool {
    program().is_some()
}

pub fn find() -> Option<Box<dyn Player>> {
    program().map(|p| Box::new(FluidSynth::new(&p)) as Box<dyn Player>)
}

/// What is loaded: the music in a file of ours, and the bank.
struct Loaded {
    file: Arc<TempFile>,
    bank: PathBuf,
    seconds: f64,
}

#[derive(Default)]
struct State {
    loaded: Option<Loaded>,
    playing: Option<Running>,
    /// Where it was stopped, in seconds.
    place: f64,
}

pub struct FluidSynth {
    program: PathBuf,
    state: Mutex<State>,
}

impl Loaded {
    fn place(&self, playing: &Running) -> f64 {
        let heard = playing.heard();
        if playing.looping && self.seconds > 0.0 {
            heard % self.seconds
        } else {
            heard.min(self.seconds)
        }
    }
}

impl State {
    fn stop(&mut self) {
        let Some(playing) = self.playing.take() else {
            return;
        };
        if let Some(loaded) = &self.loaded {
            self.place = loaded.place(&playing);
        }
        playing.stop();
    }

    fn forget(&mut self) {
        self.stop();
        self.place = 0.0;
        self.loaded = None;
    }
}

impl FluidSynth {
    fn new(program: &Path) -> FluidSynth {
        FluidSynth {
            program: program.to_path_buf(),
            state: Mutex::default(),
        }
    }
}

impl Drop for FluidSynth {
    fn drop(&mut self) {
        lock(&self.state).forget();
    }
}

impl Player for FluidSynth {
    fn needs_bank(&self) -> bool {
        true
    }

    fn load(&self, data: &[u8], bank: Option<&Path>) -> Result<f64, String> {
        let seconds = crate::length(data).ok_or("This is not MIDI data")?;
        let bank = bank.ok_or("FluidSynth needs a sound bank")?;
        // The program would go on with a bank it can't read, in silence.
        if !is_bank(bank) {
            return Err(format!("\"{}\" is not a sound bank", bank.display()));
        }
        let mut state = lock(&self.state);
        state.forget();
        let file = TempFile::new("mid").and_then(|(file, mut to)| {
            to.write_all(data)?;
            Ok(Arc::new(file))
        });
        let file = file.map_err(|e| format!("Can't write the music: {e}"))?;
        state.loaded = Some(Loaded {
            file,
            bank: bank.to_path_buf(),
            seconds,
        });
        Ok(seconds)
    }

    fn start(&self, looping: bool) {
        let mut state = lock(&self.state);
        state.stop();
        let Some(loaded) = &state.loaded else {
            return;
        };
        // No MIDI input, no commands typed, no greeting.
        let mut words: Vec<OsString> = vec![self.program.clone().into()];
        words.extend(["-n", "-i", "-q"].map(OsString::from));
        words.extend([
            loaded.bank.clone().into(),
            loaded.file.path().as_os_str().into(),
        ]);
        let file = loaded.file.clone();
        state.playing = Some(Running::start(looping, move |_| {
            Some(Job { words, _file: file })
        }));
    }

    fn stop(&self) {
        lock(&self.state).stop();
    }

    fn is_playing(&self) -> bool {
        let state = lock(&self.state);
        state.playing.as_ref().is_some_and(|p| !p.is_over())
    }

    fn length(&self) -> f64 {
        lock(&self.state).loaded.as_ref().map_or(0.0, |l| l.seconds)
    }

    fn place(&self) -> f64 {
        let state = lock(&self.state);
        match (&state.loaded, &state.playing) {
            (Some(loaded), Some(playing)) => loaded.place(playing),
            _ => state.place,
        }
    }

    fn go_to(&self, _: f64) {}

    fn set_rate(&self, _: f32) {}

    fn finish(&self) {
        let playing = lock(&self.state).playing.take();
        if let Some(playing) = playing {
            playing.finish();
        }
    }
}

/// Is this a whole SoundFont or DLS file? Both are RIFF files, made of parts
/// that each say their name and size: a SoundFont's instruments are in the
/// list `pdta`, a DLS bank's in `lins`.
fn is_bank(path: &Path) -> bool {
    let look = || -> std::io::Result<bool> {
        let mut file = BufReader::new(std::fs::File::open(path)?);
        let length = file.get_ref().metadata()?.len();
        let mut head = [0; 12];
        file.read_exact(&mut head)?;
        let instruments = match (&head[..4], &head[8..]) {
            (b"RIFF", b"sfbk") => b"pdta",
            (b"RIFF", b"DLS ") => b"lins",
            _ => return Ok(false),
        };
        let mut at = 12;
        while at + 12 <= length {
            file.seek(SeekFrom::Start(at))?;
            file.read_exact(&mut head)?;
            let size = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
            // Parts start at even places.
            let end = at + 8 + u64::from(size);
            if &head[..4] == b"LIST" && &head[8..] == instruments {
                return Ok(end <= length);
            }
            at = end + end % 2;
        }
        Ok(false)
    };
    look().unwrap_or(false)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::thread;
    use std::time::{Duration, Instant};

    /// A folder with a bank and a `fluidsynth` that makes no sound: it
    /// writes down what it is given and takes a while. `printf`, as the
    /// `echo` of Linux's sh takes the first word, `-n`, for its own.
    fn pretend(name: &str, seconds: &str) -> (PathBuf, FluidSynth) {
        let folder = std::env::temp_dir().join(format!("xt-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let bank = Path::new(env!("CARGO_MANIFEST_DIR")).join("../xt-synth/tests/sine.sf2");
        std::fs::copy(bank, folder.join("bank.sf2")).unwrap();
        let program = folder.join("fluidsynth");
        let log = folder.join("log");
        let script = format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec sleep {seconds}\n",
            log.display()
        );
        std::fs::write(&program, script).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let player = FluidSynth::new(&program);
        (folder, player)
    }

    fn song() -> Vec<u8> {
        crate::write(&crate::read("c4q e g c5", 120.0, 25))
    }

    fn starts(folder: &Path) -> usize {
        let log = std::fs::read_to_string(folder.join("log")).unwrap_or_default();
        log.lines().count()
    }

    /// Wait until it has started this often, but not forever.
    fn until_started(folder: &Path, times: usize) {
        let since = Instant::now();
        while starts(folder) < times {
            assert!(
                since.elapsed() < Duration::from_secs(30),
                "started {} times, not {times}",
                starts(folder)
            );
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn sbk_15_the_program_plays_a_file_and_is_stopped() {
        let (folder, player) = pretend("stop", "30");
        let bank = folder.join("bank.sf2");
        assert_eq!(player.load(&song(), Some(&bank)), Ok(2.0));
        assert!(!player.is_playing());
        player.start(false);
        until_started(&folder, 1);
        assert!(player.is_playing());
        let log = std::fs::read_to_string(folder.join("log")).unwrap();
        assert!(log.starts_with(&format!("-n -i -q {} ", bank.display())));
        let file = PathBuf::from(log.trim().rsplit(' ').next().unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), song());
        let before = Instant::now();
        player.stop();
        assert!(before.elapsed() < Duration::from_secs(10));
        assert!(!player.is_playing());
        assert!(player.place() > 0.0);
        // Nothing is left behind.
        drop(player);
        assert!(!file.exists());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn sbk_15_looping_starts_again_and_finish_waits() {
        let (folder, player) = pretend("loop", "0.05");
        player
            .load(&song(), Some(&folder.join("bank.sf2")))
            .unwrap();
        player.start(false);
        player.finish();
        assert!(!player.is_playing());
        assert_eq!(starts(&folder), 1);
        player.start(true);
        until_started(&folder, 4);
        player.finish();
        assert!(!player.is_playing());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn sbk_15_what_it_cant_play_is_an_error() {
        let (folder, player) = pretend("error", "0");
        let not_a_bank = folder.join("fluidsynth");
        assert!(player.load(&song(), Some(&not_a_bank)).is_err());
        assert!(player.load(&song(), None).is_err());
        assert!(player.load(b"no", Some(&folder.join("bank.sf2"))).is_err());
        // Found by its folder, and never from a relative one.
        let there = look_in(
            "fluidsynth",
            [PathBuf::from("."), folder.clone()].into_iter(),
        );
        assert_eq!(there, Some(not_a_bank));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
