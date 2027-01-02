//! PLY-15 to PLY-17: `play ... with instrument`, `playPMD`, and the
//! AVMIDIPlayer names, with a host that only writes down what it is asked.
//! Nothing here makes a sound.

use xt_core::foreign::ForeignCall;
use xt_core::{Host, Interpreter, Pending, Sound, Value, XtError};

#[derive(Default)]
struct Band {
    said: Vec<String>,
    /// The calls: name, patch, channel, tempo in microseconds, bank, loops.
    asked: Vec<String>,
    played: Vec<String>,
    /// The system has a synthesizer.
    synth: bool,
}

/// A MIDI file that chooses patch 74 on channel 1, then ends.
const TUNE: &[u8] = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk\0\0\0\x07\0\xC0\x49\x60\xFF\x2F\0";

/// The first patch chosen, with its channel from 1.
fn patch(data: &[u8]) -> String {
    let at = data
        .windows(3)
        .position(|w| w[0] == 0 && w[1] & 0xF0 == 0xC0);
    at.map(|i| {
        format!(
            "patch {} channel {}",
            data[i + 2] + 1,
            (data[i + 1] & 15) + 1
        )
    })
    .unwrap_or_default()
}

impl Host for Band {
    fn message(&mut self, text: &str) {
        self.said.push(text.to_string());
    }
    fn host_info(&mut self, key: &str) -> Option<String> {
        match key {
            "defaultSoundBank" if self.synth => Some("/banks/first.dls".into()),
            "midiPlayer" if self.synth => Some("AVMIDIPlayer".into()),
            _ => None,
        }
    }
    fn play(&mut self, sound: &Sound) -> Result<(), XtError> {
        self.played.push(sound.name.clone());
        Ok(())
    }
    fn read_url(&mut self, url: &str) -> Pending<Result<Vec<u8>, XtError>> {
        Pending::Ready(match url {
            "binfile:/tunes/drums.mid" => Ok(TUNE.to_vec()),
            "binfile:/films/intro.mp4" => Ok(b"\0\0\0\x18ftypmp42".to_vec()),
            _ => Err(XtError::new("can't open file")),
        })
    }
    fn call_foreign(&mut self, call: &ForeignCall) -> Pending<Result<Value, XtError>> {
        let text = |n: usize| {
            call.args
                .get(n)
                .map(|v| v.text().to_string())
                .unwrap_or_default()
        };
        let what = if call.name.starts_with("xtPlay") {
            let data = call.args[0].bytes().into_owned();
            format!("{} {} [{}] {}", call.name, patch(&data), text(1), text(2))
        } else {
            format!("{} {}", call.name, text(0))
        };
        self.asked.push(what.trim_end().to_string());
        Pending::Ready(Ok(Value::from(if self.synth { "2" } else { "" })))
    }
}

fn run(synth: bool, script: &str) -> Band {
    let mut band = Band {
        synth,
        ..Band::default()
    };
    let mut engine = Interpreter::new();
    xt_midi::register(&mut engine);
    engine.load(script).expect("a script");
    engine.run_to_end(&mut band).expect("no error");
    band
}

#[test]
fn ply_15_play_with_an_instrument_a_bank_and_a_channel() {
    let band = run(
        true,
        r#"play "c4q (e g)h" with instrument "Nylon Guitar" on channel 3
play "c4q" with instrument 25
play "c4q" with instrument "distorted" tempo 90 looping
play "c4q" from soundBank "/my/Grand.sf2" with instrument "Flute"
play "flute" "c4q" on channel 2
put the defaultSoundBank
set the defaultSoundBank to "/my/Other.sf2"
play "c4q" with instrument "Flute"
play "c4q" from soundBank "/my/Grand.sf2" with instrument "Flute"
put the defaultSoundBank"#,
    );
    assert_eq!(
        band.asked,
        [
            "xtPlayMIDI patch 25 channel 3 [] false",
            "xtPlayMIDI patch 25 channel 1 [] false",
            "xtPlayMIDI patch 31 channel 1 [] true",
            "xtPlayMIDIWith patch 74 channel 1 [/my/Grand.sf2] false",
            "xtPlayMIDI patch 74 channel 2 [] false",
            "xtPlayMIDIWith patch 74 channel 1 [/my/Other.sf2] false",
            "xtPlayMIDIWith patch 74 channel 1 [/my/Grand.sf2] false",
        ]
    );
    assert_eq!(band.said, ["/banks/first.dls", "/my/Other.sf2"]);
    assert!(band.played.is_empty());
}

#[test]
fn ply_15_what_isnt_there_is_an_error() {
    let band = run(
        true,
        r#"try
  play "c" with instrument "no such thing"
catch e
  put e
end try
try
  play "c" on channel 17
catch e
  put e
end try"#,
    );
    assert!(band.said[0].contains("no such thing"), "{:?}", band.said);
    assert!(band.said[1].contains("1 to 16"), "{:?}", band.said);
}

#[test]
fn ply_15_without_a_synthesizer_our_own_voices_play() {
    let band = run(
        false,
        "play \"c4q e\" with instrument \"Pan Flute\"\nput \"[\" & the defaultSoundBank & the loadedExtensions & \"]\"",
    );
    assert_eq!(band.played, ["flute"]);
    assert!(!band.said[0].contains("avmidiplay"), "{:?}", band.said);
    assert!(band.said[0].starts_with("[internal"), "{:?}", band.said);
}

/// SBK-13: `internal`, in any case, is the player's own sounds, as with no
/// bank; where there is no player, our own voices.
#[test]
fn sbk_13_internal_is_a_bank_with_no_file() {
    let script = r#"set the defaultSoundBank to "/my/Grand.sf2"
play "c4q" with instrument "Flute" from soundBank "Internal"
play "c4q" with instrument "Flute" from soundBank empty
set the defaultSoundBank to "internal"
put the defaultSoundBank
play "c4q" with instrument "Flute"
set the defaultSoundBank to empty
put the defaultSoundBank"#;
    let band = run(true, script);
    assert_eq!(
        band.asked,
        [
            "xtPlayMIDI patch 74 channel 1 [] false",
            "xtPlayMIDIWith patch 74 channel 1 [/my/Grand.sf2] false",
            "xtPlayMIDI patch 74 channel 1 [] false",
        ]
    );
    assert_eq!(band.said, ["internal", "/banks/first.dls"]);
    let without = run(false, script);
    assert_eq!(without.said, ["internal", "internal"]);
    assert_eq!(without.played, ["flute"; 3]);
}

#[test]
fn ply_16_playpmd_tells_its_arguments_apart() {
    let band = run(
        true,
        r#"playPMD "tempo 90", "c4q e", "Distorted", "/my/Grand.sf2"
playPMD "/my/Grand.dls", "Flute", "c4q e"
playPMD "c4q e"
playPMD 25, "tempo 90", "c4q", "/my/Grand.sf2"
playPMD "c", "Banjo"
PerformMusicData "60 62", "Pan Flute"
playPMD_AVMIDIPlayer "c4q", 120, 1
playPMD_FluidSynth "c4q", 120, 25, 0, "/my/Grand.sf2"
playPMD "Boing", "c4q""#,
    );
    assert_eq!(
        band.asked,
        [
            "xtPlayMIDIWith patch 31 channel 1 [/my/Grand.sf2] false",
            "xtPlayMIDIWith patch 74 channel 1 [/my/Grand.dls] false",
            "xtPlayMIDI patch 1 channel 1 [] false",
            "xtPlayMIDIWith patch 25 channel 1 [/my/Grand.sf2] false",
            "xtPlayMIDI patch 106 channel 1 [] false",
            "xtPlayMIDI patch 76 channel 1 [] false",
            "xtPlayMIDI patch 1 channel 1 [] false",
            "xtPlayMIDIWith patch 25 channel 1 [/my/Grand.sf2] false",
        ]
    );
    assert_eq!(band.played, ["boing"]);
}

#[test]
fn ply_17_the_avmidiplayer_extensions_names() {
    let band = run(
        true,
        r#"put the loadedExtensions contains "avmidiplay"
AVMIDIPlayerSetRate 1.0
AVMIDIPlayerPlay
put AVMIDIPlayerDuration()
AVMIDIPlayerStop"#,
    );
    assert_eq!(band.said, ["true", "2"]);
    assert_eq!(
        band.asked,
        [
            "AVMIDIPlayerSetRate 1.0",
            "xtStartMIDI",
            "AVMIDIPlayerDuration",
            "AVMIDIPlayerStop"
        ]
    );
}

#[test]
fn ply_18_the_avmidiplayer_extensions_callback() {
    // The stand-in player is never playing, so the music has ended at once.
    let band = run(
        true,
        r#"on AVMIDIPlayerStopped
  put "stopped"
end AVMIDIPlayerStopped
AVMIDIPlayerPlay
wait 300 milliseconds with messages
put "asked"
AVMIDIPlayerPlayWithCallback
AVMIDIPlayerPlay
wait 300 milliseconds with messages
AVMIDIPlayerRemoveCallback
AVMIDIPlayerPlay
wait 300 milliseconds with messages
put "done""#,
    );
    assert_eq!(band.said, ["asked", "stopped", "done"]);
}

/// Scripts keep `playPMD` as it is written, and a library's own handlers
/// come before ours.
#[test]
fn ply_16_a_loaded_librarys_own_playpmd_comes_first() {
    let script = r#"create stack "Library"
set the script of stack "Library" to "on playPMD pNotes" & cr & "put pNotes && quote & the paramCount & quote" & cr & "end playPMD"
create stack "Song"
playPMD "c4q", "Flute"
start using stack "Library"
playPMD "c4q", "Flute"
put the script of stack "Library" contains "on playPMD pNotes""#;
    let band = run(true, script);
    assert_eq!(band.asked, ["xtPlayMIDI patch 74 channel 1 [] false"]);
    assert_eq!(band.said, ["c4q \"2\"", "true"]);
}

#[test]
fn ply_19_play_takes_a_clips_file_and_midi_files_go_to_the_synthesizer() {
    // `play vc theMIDIfile`, as the maintainer's drum grid stack has it.
    let script = r#"play vc "/tunes/drums.mid"
put "1" && the result
play "/tunes/drums.mid" looping
play audioClip "/films/none.wav"
put "2" && the result
play videoClip "/films/intro.mp4"
put "3" && the result
play videoClip "Intro"
put "4" && the result
create audioClip "Tune"
set the text of audioClip "Tune" to url "binfile:/tunes/drums.mid"
set the defaultSoundBank to "/my/Grand.sf2"
play audioClip "Tune""#;
    let band = run(true, script);
    assert_eq!(
        band.asked,
        [
            "xtPlayMIDI patch 74 channel 1 [] false",
            "xtPlayMIDI patch 74 channel 1 [] true",
            "xtPlayMIDIWith patch 74 channel 1 [/my/Grand.sf2] false",
        ]
    );
    assert_eq!(band.played, ["/films/intro.mp4"]);
    assert_eq!(
        band.said,
        [
            "1 ",
            "2 can't open file",
            "3 ",
            "4 no such videoClip \"Intro\""
        ]
    );
    // With nothing to play MIDI, the result says so.
    let band = run(false, "play vc \"/tunes/drums.mid\"\nput the result");
    assert_eq!(band.said, ["can't play MIDI here"]);
    assert!(band.played.is_empty());
}
