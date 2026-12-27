//! Playing with FluidSynth's own program, `fluidsynth`, where a person has
//! installed it (SBK-15): the fallback where the system has no synthesizer.
//! It runs as a separate program and nothing of it is included here, as it
//! is LGPL.
//!
//! The program plays a file from its start to its end, so there is no
//! going to a place and no other rate: those do nothing.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::player::Player;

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
    look_in(std::env::split_paths(&path).chain(more.iter().map(PathBuf::from)))
}

/// Only whole paths: a program in the folder a stack happens to be opened
/// from must not run because of its name.
fn look_in(folders: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    let name = format!("fluidsynth{}", std::env::consts::EXE_SUFFIX);
    folders
        .filter(|f| f.is_absolute())
        .map(|f| f.join(&name))
        .find(|p| p.is_file())
}

pub fn is_there() -> bool {
    program().is_some()
}

pub fn find() -> Option<Box<dyn Player>> {
    program().map(|p| Box::new(FluidSynth::new(&p)) as Box<dyn Player>)
}

/// What is loaded: the music in a file of ours, and the bank.
struct Loaded {
    file: PathBuf,
    bank: PathBuf,
    seconds: f64,
}

/// One start of the music, on a thread that waits for the program to end.
struct Playing {
    child: Arc<Mutex<Option<Child>>>,
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
    looping: bool,
    since: Instant,
}

#[derive(Default)]
struct State {
    loaded: Option<Loaded>,
    playing: Option<Playing>,
    /// Where it was stopped, in seconds.
    place: f64,
}

pub struct FluidSynth {
    program: PathBuf,
    state: Mutex<State>,
}

/// A lock that a panicked thread held is still good here: each holds a whole
/// value at every moment.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Loaded {
    fn place(&self, playing: &Playing) -> f64 {
        let heard = playing.since.elapsed().as_secs_f64();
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
        playing.stop.store(true, Ordering::SeqCst);
        if let Some(child) = lock(&playing.child).as_mut() {
            // Only our own; it may have just ended by itself.
            let _ = child.kill();
        }
        let _ = playing.thread.join();
    }

    fn forget(&mut self) {
        self.stop();
        self.place = 0.0;
        if let Some(loaded) = self.loaded.take() {
            let _ = std::fs::remove_file(loaded.file);
        }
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
        let file = write_file(data).map_err(|e| format!("Can't write the music: {e}"))?;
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
        let (program, bank, file) = (
            self.program.clone(),
            loaded.bank.clone(),
            loaded.file.clone(),
        );
        let child = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        let (its_child, its_stop) = (child.clone(), stop.clone());
        let thread = thread::spawn(move || loop {
            {
                // Held while starting, so a stop finds the child or comes
                // before it.
                let mut child = lock(&its_child);
                if its_stop.load(Ordering::SeqCst) {
                    return;
                }
                let mut command = Command::new(&program);
                // No MIDI input, no commands typed, no greeting.
                command.args(["-n", "-i", "-q"]).arg(&bank).arg(&file);
                command.stdin(Stdio::null());
                command.stdout(Stdio::null()).stderr(Stdio::null());
                match command.spawn() {
                    Ok(started) => *child = Some(started),
                    Err(_) => return,
                }
            }
            let went_well = wait(&its_child);
            // One that fails would only fail again.
            if !looping || !went_well || its_stop.load(Ordering::SeqCst) {
                return;
            }
        });
        state.playing = Some(Playing {
            child,
            stop,
            thread,
            looping,
            since: Instant::now(),
        });
    }

    fn stop(&self) {
        lock(&self.state).stop();
    }

    fn is_playing(&self) -> bool {
        let state = lock(&self.state);
        state
            .playing
            .as_ref()
            .is_some_and(|p| !p.thread.is_finished())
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
            if playing.looping {
                lock(&self.state).playing = Some(playing);
                self.stop();
            } else {
                let _ = playing.thread.join();
            }
        }
    }
}

/// Wait for the program to end, leaving it free to be stopped meanwhile.
/// Did it end well?
fn wait(child: &Mutex<Option<Child>>) -> bool {
    loop {
        let ended = match lock(child).as_mut() {
            Some(child) => child.try_wait(),
            None => return false,
        };
        match ended {
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Ok(Some(status)) => return status.success(),
            Err(_) => return false,
        }
    }
}

/// SoundFonts and DLS files are both RIFF files.
fn is_bank(path: &Path) -> bool {
    use std::io::Read;
    let mut start = [0; 4];
    let read = std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut start));
    read.is_ok() && &start == b"RIFF"
}

/// A new file of ours in the system's folder for such files.
fn write_file(data: &[u8]) -> std::io::Result<PathBuf> {
    use std::io::Write;
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let name = format!(
        "librextalk-{}-{}-{}.mid",
        std::process::id(),
        now.map_or(0, |t| t.as_nanos()),
        COUNT.fetch_add(1, Ordering::Relaxed)
    );
    let path = std::env::temp_dir().join(name);
    // Never one that is there already, such as another person's link.
    let mut file = std::fs::File::create_new(&path)?;
    file.write_all(data)?;
    Ok(path)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// A folder with a bank and a `fluidsynth` that makes no sound: it
    /// writes down what it is given and takes a while.
    fn pretend(name: &str, seconds: &str) -> (PathBuf, FluidSynth) {
        let folder = std::env::temp_dir().join(format!("xt-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("bank.sf2"), b"RIFF....").unwrap();
        let program = folder.join("fluidsynth");
        let log = folder.join("log");
        let script = format!(
            "#!/bin/sh\necho \"$@\" >> '{}'\nexec sleep {seconds}\n",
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

    #[test]
    fn sbk_15_the_program_plays_a_file_and_is_stopped() {
        let (folder, player) = pretend("stop", "30");
        let bank = folder.join("bank.sf2");
        assert_eq!(player.load(&song(), Some(&bank)), Ok(2.0));
        assert!(!player.is_playing());
        player.start(false);
        while starts(&folder) == 0 {
            thread::sleep(Duration::from_millis(10));
        }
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
        while starts(&folder) < 4 {
            thread::sleep(Duration::from_millis(10));
        }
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
        let there = look_in([PathBuf::from("."), folder.clone()].into_iter());
        assert_eq!(there, Some(not_a_bank));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
