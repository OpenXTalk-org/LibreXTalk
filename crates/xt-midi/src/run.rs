//! Music that another program sounds (SBK-2, SBK-15), and the program that
//! plays a sound file on each system.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// A lock that a panicked thread held is still good here: each holds a whole
/// value at every moment.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// A new file of ours in the system's folder for such files, gone when this
/// is let go.
pub struct TempFile(PathBuf);

impl TempFile {
    pub fn new(ending: &str) -> std::io::Result<(TempFile, std::fs::File)> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let name = format!(
            "librextalk-{}-{}-{}.{ending}",
            std::process::id(),
            now.map_or(0, |t| t.as_nanos()),
            COUNT.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        // Never one that is there already, such as another person's link.
        let file = std::fs::File::create_new(&path)?;
        Ok((TempFile(path), file))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A program to run: its path or name, what follows it, and the file it
/// plays, kept until it is done.
pub struct Job {
    pub words: Vec<OsString>,
    pub _file: Arc<TempFile>,
}

/// One start of the music, on a thread that waits for the program to end.
pub struct Running {
    child: Arc<Mutex<Option<Child>>>,
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
    pub looping: bool,
    /// When the program first started; getting ready may take a moment.
    since: Arc<Mutex<Option<Instant>>>,
}

impl Running {
    /// `prepare` is done on the thread, and should give up when its flag
    /// says to stop.
    pub fn start(
        looping: bool,
        prepare: impl FnOnce(&AtomicBool) -> Option<Job> + Send + 'static,
    ) -> Running {
        let child = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        let since = Arc::new(Mutex::new(None));
        let (its_child, its_stop, its_since) = (child.clone(), stop.clone(), since.clone());
        let thread = thread::spawn(move || {
            let Some(job) = prepare(&its_stop) else {
                return;
            };
            loop {
                {
                    // Held while starting, so a stop finds the child or comes
                    // before it.
                    let mut child = lock(&its_child);
                    if its_stop.load(Ordering::SeqCst) {
                        return;
                    }
                    let mut command = Command::new(&job.words[0]);
                    command.args(&job.words[1..]);
                    command.stdin(Stdio::null());
                    command.stdout(Stdio::null()).stderr(Stdio::null());
                    match command.spawn() {
                        Ok(started) => *child = Some(started),
                        Err(_) => return,
                    }
                    lock(&its_since).get_or_insert_with(Instant::now);
                }
                let went_well = wait(&its_child);
                // One that fails would only fail again.
                if !looping || !went_well || its_stop.load(Ordering::SeqCst) {
                    return;
                }
            }
        });
        Running {
            child,
            stop,
            thread,
            looping,
            since,
        }
    }

    /// Seconds since it was first heard.
    pub fn heard(&self) -> f64 {
        lock(&self.since).map_or(0.0, |s| s.elapsed().as_secs_f64())
    }

    pub fn is_over(&self) -> bool {
        self.thread.is_finished()
    }

    pub fn stop(self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(child) = lock(&self.child).as_mut() {
            // Only our own; it may have just ended by itself.
            let _ = child.kill();
        }
        let _ = self.thread.join();
    }

    /// Wait for its end; what loops has none, and stops.
    pub fn finish(self) {
        if self.looping {
            self.stop();
        } else {
            let _ = self.thread.join();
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

/// Where a program is in these folders. Only whole paths: a program in the
/// folder a stack happens to be opened from must not run because of its name.
pub fn look_in(name: &str, folders: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    folders
        .filter(|f| f.is_absolute())
        .map(|f| f.join(&name))
        .find(|p| p.is_file())
}

/// The program that plays a WAV file here, and what follows it, the file
/// being last or in its place; none if there is none (SND-2).
///
/// - macOS: `afplay`.
/// - Linux: `paplay` (PulseAudio or PipeWire), else `aplay` (ALSA), else
///   `ffplay` if it is installed.
/// - Windows: PowerShell's `Media.SoundPlayer`.
pub fn sound_command(file: &Path) -> Option<Vec<OsString>> {
    if cfg!(target_os = "macos") {
        return Some(vec!["afplay".into(), file.into()]);
    }
    if cfg!(windows) {
        let quoted = file.to_string_lossy().replace('\'', "''");
        return Some(vec![
            "powershell".into(),
            "-NoProfile".into(),
            "-Command".into(),
            format!("(New-Object Media.SoundPlayer '{quoted}').PlaySync()").into(),
        ]);
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let players: [(&str, &[&str]); 3] = [
        ("paplay", &[]),
        ("aplay", &["-q"]),
        ("ffplay", &["-nodisp", "-autoexit", "-loglevel", "quiet"]),
    ];
    players.iter().find_map(|(name, options)| {
        let mut words = vec![look_in(name, std::env::split_paths(&path))?.into()];
        words.extend(options.iter().map(OsString::from));
        words.push(file.into());
        Some(words)
    })
}
