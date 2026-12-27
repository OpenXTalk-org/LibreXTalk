//! Playing MIDI data with the system's own synthesizer (SBK-1), and the
//! sound banks it can use. Where there is none, `xtPlayMIDI` answers empty
//! and the standard library plays the notes in the engine's own voices.

#[cfg(target_os = "macos")]
#[path = "apple.rs"]
mod apple;
#[cfg(target_os = "macos")]
use apple::Player;

use std::path::{Path, PathBuf};

use xt_core::foreign::{self, ForeignCall};
use xt_core::{Value, XtError};

/// Where there is no player of the system's yet: nothing can make one, so
/// none of this ever runs.
#[cfg(not(target_os = "macos"))]
enum Player {}

#[cfg(not(target_os = "macos"))]
impl Player {
    fn load(&self, _: &[u8], _: Option<&Path>) -> Result<f64, String> {
        match *self {}
    }
    fn start(&self, _: bool) {}
    fn stop(&self) {}
    fn length(&self) -> f64 {
        match *self {}
    }
    fn place(&self) -> f64 {
        match *self {}
    }
    fn go_to(&self, _: f64) {}
    fn set_rate(&self, _: f32) {}
}

/// What a script may ask the host about (LIB-4): the bank used when none
/// is named, and which player there is.
pub fn host_info(key: &str) -> Option<String> {
    match key {
        "defaultSoundBank" => sound_banks()
            .first()
            .map(|b| b.to_string_lossy().into_owned()),
        "midiPlayer" if cfg!(target_os = "macos") => Some("AVMIDIPlayer".into()),
        _ => None,
    }
}

/// The MIDI player of one program.
#[derive(Default)]
pub struct Music {
    #[cfg(target_os = "macos")]
    player: Option<Player>,
}

impl Music {
    /// Answer a call that came as text (FGN-4).
    pub fn call_by_wire(&mut self, name: &str, args: &str) -> Result<String, XtError> {
        let known = crate::FUNCTIONS.iter().find(|f| f.name == name);
        let known = known.ok_or_else(|| not_ours(name))?;
        let call = ForeignCall {
            library: crate::LIBRARY,
            name: known.name,
            args: foreign::from_wire(args)?,
        };
        Ok(foreign::answer_to_wire(&self.call(&call)))
    }

    pub fn call(&mut self, call: &ForeignCall) -> Result<Value, XtError> {
        let text = |n: usize| {
            call.args
                .get(n)
                .map(|v| v.text().trim())
                .unwrap_or_default()
        };
        match call.name {
            "soundBanks" => {
                let banks = sound_banks();
                let paths: Vec<_> = banks.iter().map(|p| p.to_string_lossy()).collect();
                Ok(Value::from(paths.join("\n")))
            }
            "xtStopMIDI" => {
                self.stop();
                Ok(Value::default())
            }
            "xtPlayMIDI" | "xtPlayMIDIWith" | "xtLoadMIDI" => {
                let data = call.args.first().map(|v| v.bytes().into_owned());
                // xtPlayMIDI needs no permission for files, so it takes none.
                let bank = match text(1) {
                    path if !path.is_empty() && call.name != "xtPlayMIDI" => Some(full_path(path)),
                    _ => sound_banks().into_iter().next(),
                };
                if let Some(bank) = bank.as_ref().filter(|b| !b.is_file()) {
                    return Err(XtError::new(format!(
                        "There is no sound bank at \"{}\"",
                        bank.display()
                    )));
                }
                let Some(player) = self.player() else {
                    return Ok(Value::default());
                };
                let seconds = player
                    .load(&data.unwrap_or_default(), bank.as_deref())
                    .map_err(XtError::new)?;
                if call.name != "xtLoadMIDI" {
                    player.start(text(2).eq_ignore_ascii_case("true"));
                }
                Ok(Value::from(seconds.to_string()))
            }
            "AVMIDIPlayerIsPlaying" => Ok(Value::from(self.is_playing().to_string())),
            name if crate::FUNCTIONS.iter().any(|f| f.name == name) => {
                let Some(player) = self.player() else {
                    return Ok(Value::default());
                };
                let number = text(0)
                    .parse::<f64>()
                    .ok()
                    .filter(|n| n.is_finite() && *n >= 0.0);
                let needed = || {
                    XtError::new(format!(
                        "{name}: \"{}\" is not a number of 0 or more",
                        text(0)
                    ))
                };
                let seconds = match name {
                    "AVMIDIPlayerPlay" => {
                        player.start(false);
                        return Ok(Value::default());
                    }
                    "AVMIDIPlayerSetRate" => {
                        player.set_rate(number.ok_or_else(needed)? as f32);
                        return Ok(Value::default());
                    }
                    "AVMIDIPlayerSetCurrentPosition" => {
                        player.go_to(number.ok_or_else(needed)?);
                        return Ok(Value::default());
                    }
                    "AVMIDIPlayerDuration" => player.length(),
                    "AVMIDIPlayerStop" => {
                        player.stop();
                        player.place()
                    }
                    _ => player.place(),
                };
                Ok(Value::from(seconds.to_string()))
            }
            name => Err(not_ours(name)),
        }
    }

    #[cfg(target_os = "macos")]
    fn player(&mut self) -> Option<&Player> {
        if self.player.is_none() {
            self.player = Player::find();
        }
        self.player.as_ref()
    }
    #[cfg(not(target_os = "macos"))]
    fn player(&mut self) -> Option<&Player> {
        None
    }

    pub fn stop(&self) {
        #[cfg(target_os = "macos")]
        if let Some(player) = &self.player {
            player.stop();
        }
    }

    pub fn is_playing(&self) -> bool {
        #[cfg(target_os = "macos")]
        if let Some(player) = &self.player {
            return player.is_playing();
        }
        false
    }

    /// Let what plays be heard to its end, before the program ends. What
    /// loops has none, and stops.
    pub fn finish(&self) {
        #[cfg(target_os = "macos")]
        if let Some(player) = &self.player {
            player.finish();
        }
    }
}

fn not_ours(name: &str) -> XtError {
    XtError::new(format!("The music library has no function {name}"))
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

fn full_path(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), home()) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(path),
    }
}

/// The sound banks in the places each system keeps them, its own first.
pub fn sound_banks() -> Vec<PathBuf> {
    let (own, folders): (&[&str], Vec<PathBuf>) = if cfg!(target_os = "macos") {
        let banks = "Library/Audio/Sounds/Banks";
        let mut folders = vec![Path::new("/").join(banks)];
        folders.extend(home().map(|h| h.join(banks)));
        (&["/System/Library/Components/CoreAudio.component/Contents/Resources/gs_instruments.dls"], folders)
    } else if cfg!(windows) {
        (
            &[
                r"C:\Windows\System32\drivers\gm.dls",
                r"C:\Windows\SysWOW64\drivers\gm.dls",
            ],
            Vec::new(),
        )
    } else {
        let folders = ["/usr/share", "/usr/local/share"];
        let kinds = ["sounds/sf2", "soundfonts", "sounds/sf3"];
        let all = folders
            .iter()
            .flat_map(|f| kinds.iter().map(move |k| Path::new(f).join(k)));
        (
            &[
                "/usr/share/sounds/sf2/FluidR3_GM.sf2",
                "/usr/share/soundfonts/default.sf2",
            ],
            all.collect(),
        )
    };
    let mut found: Vec<PathBuf> = own
        .iter()
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .collect();
    for folder in folders {
        let Ok(entries) = std::fs::read_dir(folder) else {
            continue;
        };
        let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        files.sort();
        for file in files {
            let kind = file
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default()
                .to_lowercase();
            if matches!(kind.as_str(), "sf2" | "sf3" | "dls")
                && file.is_file()
                && !found.contains(&file)
            {
                found.push(file);
            }
        }
    }
    found
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    /// Loads and measures; nothing is played.
    #[test]
    fn apples_player_reads_what_we_write() {
        let song = crate::read("c4q e g c5", 120.0, 25);
        let data = crate::write(&song);
        assert!(sound_banks()[0].ends_with("gs_instruments.dls"));
        for bank in [None, sound_banks().into_iter().next()] {
            let seconds = apple::length(&data, bank.as_deref()).unwrap();
            assert!((seconds - 2.0).abs() < 0.1, "{seconds}");
        }
        assert!(apple::length(b"not music", None).is_err());
    }

    #[test]
    fn a_bank_that_isnt_there_is_an_error() {
        let args = vec![
            Value::from(crate::write(&crate::read("c", 120.0, 1))),
            Value::from("/no/such.sf2"),
        ];
        let call = ForeignCall {
            library: crate::LIBRARY,
            name: "xtPlayMIDIWith",
            args,
        };
        assert!(Music::default()
            .call(&call)
            .unwrap_err()
            .message
            .contains("/no/such.sf2"));
    }
}
