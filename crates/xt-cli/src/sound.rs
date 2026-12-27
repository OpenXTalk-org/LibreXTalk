//! `play` in `xt` (SND-2): the sound is written to a temporary file and
//! played by the system's own player, in the background, so the script
//! goes on. One sound plays at a time; a new one stops the last.
//!
//! Which program that is, `xt_midi::sound_command` knows.
//!
//! No sound library is linked in, so `xt` keeps its dependencies.

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use xt_core::{Sound, XtError};

/// The sound playing, if any.
struct Playing {
    name: String,
    /// Set by `play stop` or a new sound; the player thread then ends.
    stop: Arc<AtomicBool>,
    /// Cleared by the player thread when the sound ends.
    alive: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
}

#[derive(Default)]
pub struct Speaker {
    playing: Option<Playing>,
    count: u32,
}

impl Speaker {
    pub fn play(&mut self, sound: &Sound) -> Result<(), XtError> {
        self.stop();
        let ext = match xt_core::music::sound_type(&sound.data) {
            "" => "snd",
            t => t,
        };
        self.count += 1;
        let path: PathBuf = std::env::temp_dir().join(format!(
            "xt-sound-{}-{}.{ext}",
            std::process::id(),
            self.count
        ));
        std::fs::write(&path, &sound.data)
            .map_err(|e| XtError::new(format!("can't play \"{}\": {e}", sound.name)))?;
        let player = xt_midi::sound_command(&path)
            .ok_or_else(|| XtError::new("No sound player was found on this computer"))?;
        let stop = Arc::new(AtomicBool::new(false));
        let alive = Arc::new(AtomicBool::new(true));
        let child: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
        let (t_stop, t_alive, t_child, looping) =
            (stop.clone(), alive.clone(), child.clone(), sound.looping);
        thread::spawn(move || {
            loop {
                let mut cmd = Command::new(&player[0]);
                cmd.args(&player[1..])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                let Ok(spawned) = cmd.spawn() else { break };
                if let Ok(mut slot) = t_child.lock() {
                    *slot = Some(spawned);
                }
                // Wait without holding the lock, so `stop` can kill it.
                loop {
                    let done = match t_child.lock() {
                        Ok(mut slot) => match slot.as_mut() {
                            Some(c) => !matches!(c.try_wait(), Ok(None)),
                            None => true,
                        },
                        Err(_) => true,
                    };
                    if done || t_stop.load(Ordering::SeqCst) {
                        break;
                    }
                    thread::sleep(std::time::Duration::from_millis(20));
                }
                if !looping || t_stop.load(Ordering::SeqCst) {
                    break;
                }
            }
            t_alive.store(false, Ordering::SeqCst);
            let _ = std::fs::remove_file(&path);
        });
        self.playing = Some(Playing {
            name: sound.name.clone(),
            stop,
            alive,
            child,
        });
        Ok(())
    }

    pub fn stop(&mut self) {
        if let Some(p) = self.playing.take() {
            p.stop.store(true, Ordering::SeqCst);
            if let Ok(mut slot) = p.child.lock() {
                if let Some(c) = slot.as_mut() {
                    let _ = c.kill();
                    let _ = c.wait();
                }
            }
        }
    }

    /// `the sound`: the name while it plays, else `done`.
    pub fn sound(&mut self) -> String {
        match &self.playing {
            Some(p) if p.alive.load(Ordering::SeqCst) => p.name.clone(),
            _ => "done".to_string(),
        }
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        self.stop();
    }
}
