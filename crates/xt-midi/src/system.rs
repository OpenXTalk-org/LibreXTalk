//! Playing MIDI data with the system's own synthesizer (SBK-1), ours
//! (SBK-2), or the `fluidsynth` program (SBK-15), and the sound banks they
//! can use. Where none can play, `xtPlayMIDI` answers empty and the standard
//! library plays the notes in the engine's own voices.

#[cfg(target_os = "macos")]
#[path = "apple.rs"]
mod apple;
#[path = "command.rs"]
mod command;
#[cfg(feature = "synth")]
#[path = "rusty.rs"]
mod rusty;

use std::path::{Path, PathBuf};

use crate::player::{Offer, Player};
use xt_core::foreign::{self, ForeignCall};
use xt_core::{Value, XtError};

/// The players in this build, the first that can play it being used, with
/// the bank named or one it reads (SBK-12). A new one is a module with a `Player`, and a line here.
const PLAYERS: &[Offer] = &[
    #[cfg(target_os = "macos")]
    Offer {
        name: "AVMIDIPlayer",
        is_there: || true,
        reads: |_| true,
        find: apple::Apple::find,
    },
    #[cfg(feature = "synth")]
    Offer {
        name: "RustySynth",
        is_there: rusty::is_there,
        reads: rusty::reads,
        find: rusty::find,
    },
    // SBK-15: a program of the person's own, after everything built in.
    Offer {
        name: "FluidSynth",
        is_there: command::is_there,
        reads: |_| true,
        find: command::find,
    },
];

/// `$PATH` as a script set it (ENV-2), for the players that are programs;
/// none for this program's own.
pub fn set_path(path: Option<&str>) {
    command::set_path(path);
}

/// The player that music with no bank named would have, and its bank.
fn offered() -> Option<(&'static Offer, PathBuf)> {
    let banks = sound_banks();
    let mut there = PLAYERS.iter().filter(|p| (p.is_there)());
    there.find_map(|p| Some((p, first_bank(p, &banks)?)))
}

fn first_bank(player: &Offer, banks: &[PathBuf]) -> Option<PathBuf> {
    banks.iter().find(|b| (player.reads)(b)).cloned()
}

/// What a script may ask the host about (LIB-4): the bank used when none
/// is named, and which player there is.
pub fn host_info(key: &str) -> Option<String> {
    match key {
        // Only a bank something here can play; with none, the engine says
        // `internal` (SBK-13).
        "defaultSoundBank" => offered().map(|(_, bank)| bank.to_string_lossy().into_owned()),
        // With no bank there may still be one that a script names.
        "midiPlayer" => offered()
            .map(|(player, _)| player)
            .or_else(|| PLAYERS.iter().find(|p| (p.is_there)()))
            .map(|p| p.name.to_string()),
        _ => None,
    }
}

/// A player there may be, once it was needed: `found` is none until then,
/// and has none if it is there and doesn't work, so it isn't tried again.
struct Seat {
    offer: Offer,
    found: Option<Option<Box<dyn Player>>>,
}

impl Seat {
    /// One that isn't there may come, as with a new `$PATH`.
    fn player(&mut self) -> Option<&dyn Player> {
        if self.found.is_none() && (self.offer.is_there)() {
            self.found = Some((self.offer.find)());
        }
        self.found.as_ref()?.as_deref()
    }
}

/// The music of one program, and its players.
pub struct Music {
    seats: Vec<Seat>,
    /// Which one has the music.
    current: Option<usize>,
}

impl Default for Music {
    fn default() -> Self {
        Music::with(PLAYERS)
    }
}

impl Music {
    /// With players of the program's own choice, the first that works being
    /// used, as a program built on libreXTalk may want.
    pub fn with(offers: &[Offer]) -> Music {
        Music {
            seats: offers
                .iter()
                .map(|&offer| Seat { offer, found: None })
                .collect(),
            current: None,
        }
    }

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
                let mut paths: Vec<_> = banks.iter().map(|p| p.to_string_lossy()).collect();
                paths.push(foreign::INTERNAL_BANK.into());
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
                    _ => None,
                };
                if let Some(bank) = bank.as_ref().filter(|b| !b.is_file()) {
                    return Err(XtError::new(format!(
                        "There is no sound bank at \"{}\"",
                        bank.display()
                    )));
                }
                let Some(seconds) = self.load(&data.unwrap_or_default(), bank)? else {
                    return Ok(Value::default());
                };
                if call.name != "xtLoadMIDI" {
                    if let Some(player) = self.playing() {
                        player.start(text(2).eq_ignore_ascii_case("true"));
                    }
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

    /// Give the music to the first player that can play it, with the bank
    /// named or one it reads: its length, or none if there is no player.
    /// The error is that of the first that tried.
    fn load(&mut self, data: &[u8], named: Option<PathBuf>) -> Result<Option<f64>, XtError> {
        self.stop();
        let banks = match &named {
            Some(_) => Vec::new(),
            None => sound_banks(),
        };
        let mut problem = None;
        for (at, seat) in self.seats.iter_mut().enumerate() {
            let bank = named.clone().or_else(|| first_bank(&seat.offer, &banks));
            let Some(player) = seat.player() else {
                continue;
            };
            if bank.is_none() && player.needs_bank() {
                continue;
            }
            match player.load(data, bank.as_deref()) {
                Ok(seconds) => {
                    self.current = Some(at);
                    return Ok(Some(seconds));
                }
                Err(e) => {
                    problem.get_or_insert(e);
                }
            }
        }
        problem.map_or(Ok(None), |e| Err(XtError::new(e)))
    }

    /// The one that has the music.
    fn playing(&self) -> Option<&dyn Player> {
        self.seats.get(self.current?)?.found.as_ref()?.as_deref()
    }

    /// That one, or before any music the first there is.
    fn player(&mut self) -> Option<&dyn Player> {
        if self.current.is_none() {
            let found = self.seats.iter_mut().position(|s| s.player().is_some());
            self.current = found;
        }
        self.playing()
    }

    pub fn stop(&self) {
        if let Some(player) = self.playing() {
            player.stop();
        }
    }

    pub fn is_playing(&self) -> bool {
        self.playing().is_some_and(|p| p.is_playing())
    }

    /// Let what plays be heard to its end, before the program ends. What
    /// loops has none, and stops.
    pub fn finish(&self) {
        if let Some(player) = self.playing() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static HEARD: Mutex<Vec<String>> = Mutex::new(Vec::new());

    /// A player that only writes down what it is told.
    struct Paper;

    impl Player for Paper {
        fn load(&self, data: &[u8], _: Option<&Path>) -> Result<f64, String> {
            HEARD.lock().unwrap().push(format!("load {}", data.len()));
            Ok(3.0)
        }
        fn start(&self, looping: bool) {
            HEARD.lock().unwrap().push(format!("start {looping}"));
        }
        fn stop(&self) {
            HEARD.lock().unwrap().push("stop".into());
        }
        fn is_playing(&self) -> bool {
            true
        }
        fn length(&self) -> f64 {
            3.0
        }
        fn place(&self) -> f64 {
            1.5
        }
        fn go_to(&self, _: f64) {}
        fn set_rate(&self, _: f32) {}
        fn finish(&self) {}
    }

    /// SBK-12: another player takes the place of the system's, after one
    /// that isn't there.
    #[test]
    fn a_player_can_be_replaced() {
        let mut music = Music::with(&[
            Offer {
                name: "missing",
                is_there: || false,
                reads: |_| true,
                find: || None,
            },
            Offer {
                name: "paper",
                is_there: || true,
                reads: |_| true,
                find: || Some(Box::new(Paper)),
            },
        ]);
        let mut call = |name, args: &[&str]| {
            let args = args.iter().map(|a| Value::from(*a)).collect();
            let library = crate::LIBRARY;
            let done = music.call(&ForeignCall {
                library,
                name,
                args,
            });
            done.unwrap().text().to_string()
        };
        assert_eq!(call("xtPlayMIDI", &["12345", "", "true"]), "3");
        assert_eq!(call("AVMIDIPlayerIsPlaying", &[]), "true");
        assert_eq!(call("AVMIDIPlayerStop", &[]), "1.5");
        assert_eq!(*HEARD.lock().unwrap(), ["load 5", "start true", "stop"]);
        // With none at all, the answer is empty, and our own voices play.
        let mut none = Music::with(&[]);
        let call = ForeignCall {
            library: crate::LIBRARY,
            name: "xtPlayMIDI",
            args: vec![Value::from("12345")],
        };
        assert_eq!(none.call(&call).unwrap().text(), "");
    }

    /// SBK-12: a player that can't use the bank named leaves it to the next;
    /// with none that can, the first one's reason is the error.
    #[test]
    fn the_next_player_takes_what_the_first_cant() {
        struct Picky;
        impl Player for Picky {
            fn load(&self, _: &[u8], _: Option<&Path>) -> Result<f64, String> {
                Err("not this bank".into())
            }
            fn start(&self, _: bool) {}
            fn stop(&self) {}
            fn is_playing(&self) -> bool {
                false
            }
            fn length(&self) -> f64 {
                0.0
            }
            fn place(&self) -> f64 {
                0.0
            }
            fn go_to(&self, _: f64) {}
            fn set_rate(&self, _: f32) {}
            fn finish(&self) {}
        }
        let picky = Offer {
            name: "picky",
            is_there: || true,
            reads: |_| true,
            find: || Some(Box::new(Picky)),
        };
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let load = |offers: &[Offer]| Music::with(offers).load(b"", Some(here.clone()));
        assert_eq!(load(&[picky]).unwrap_err().message, "not this bank");
        #[cfg(feature = "synth")]
        {
            let song = crate::write(&crate::read("c4q", 120.0, 1));
            let bank = here.with_file_name("../xt-synth/tests/sine.sf2");
            let offers = [
                picky,
                *PLAYERS.iter().find(|p| p.name == "RustySynth").unwrap(),
            ];
            if (offers[1].is_there)() {
                let mut music = Music::with(&offers);
                assert_eq!(music.load(&song, Some(bank)).unwrap(), Some(0.5));
                assert_eq!(music.current, Some(1));
            }
        }
    }

    /// Loads and measures; nothing is played.
    #[cfg(target_os = "macos")]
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

    /// SBK-1: files that aren't banks once ended the whole program, by an
    /// exception of Apple's. Loads only; nothing is played.
    #[test]
    fn a_damaged_bank_is_an_error() {
        let song = crate::write(&crate::read("c4q", 120.0, 1));
        let folder = std::env::temp_dir().join(format!("xt-banks-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let good =
            std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../xt-synth/tests/sine.sf2"))
                .unwrap();
        let mut music = Music::default();
        let mut load = |name: &str, bytes: &[u8]| {
            let file = folder.join(name);
            std::fs::write(&file, bytes).unwrap();
            music.load(&song, Some(file))
        };
        // None where this computer has nothing that plays.
        if load("good.sf2", &good).unwrap().is_some() {
            for (name, bytes) in [
                ("empty.sf2", &b""[..]),
                ("cut.sf2", &good[..900]),
                ("text.sf2", b"not a bank"),
                ("junk.dls", b"RIFF\x10\0\0\0DLS junkjunk"),
            ] {
                assert!(load(name, bytes).is_err(), "{name}");
            }
            assert_eq!(load("good.sf2", &good).unwrap(), Some(0.5));
        }
        std::fs::remove_dir_all(folder).unwrap();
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
