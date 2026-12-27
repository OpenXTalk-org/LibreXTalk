//! PLY-14: play sentences as MIDI data.

use xt_core::{Host, Interpreter, XtError};
use xt_midi::{read, What, DRUMS};

/// The notes heard: channel, number, start, end, and velocity.
fn notes(sentence: &str) -> Vec<(u8, u8, u32, u32, u8)> {
    let song = read(sentence, 120.0, 1);
    let mut heard = Vec::new();
    for (i, e) in song.events.iter().enumerate() {
        if let What::NoteOn {
            channel,
            note,
            velocity,
        } = e.what
        {
            let off = What::NoteOff { channel, note };
            let end = song.events[i..]
                .iter()
                .find(|e| e.what == off)
                .expect("an end")
                .at;
            heard.push((channel, note, e.at, end, velocity));
        }
    }
    heard
}

fn pitches(sentence: &str) -> Vec<u8> {
    notes(sentence).iter().map(|n| n.1).collect()
}

fn lengths(sentence: &str) -> Vec<u32> {
    notes(sentence).iter().map(|n| n.3 - n.2).collect()
}

fn controls(sentence: &str, control: u8) -> Vec<(u32, u8)> {
    let is = |c: &u8| *c == control;
    read(sentence, 120.0, 1)
        .events
        .iter()
        .filter_map(|e| match &e.what {
            What::Control { control, value, .. } if is(control) => Some((e.at, *value)),
            _ => None,
        })
        .collect()
}

#[test]
fn hypertalks_notes_are_the_same_notes() {
    assert_eq!(
        pitches("c4q e g c5 bb4 f#3 60 r c"),
        [60, 64, 67, 72, 70, 54, 60, 48]
    );
    assert_eq!(pitches("C4 Eb B_ C## D^"), pitches("c4 eb bb c## d"));
    assert_eq!(
        lengths("cw ch cq ce cs ct cx"),
        [960, 480, 240, 120, 60, 30, 15]
    );
    assert_eq!(lengths("cq. ch.. cq3 ce3 c"), [360, 840, 160, 80, 80]);
    // A rest takes its time.
    assert_eq!(
        notes("cq rh e"),
        [(0, 60, 0, 240, 127), (0, 64, 720, 1200, 127)]
    );
}

#[test]
fn lengths_tie_and_divide() {
    assert_eq!(lengths("cqe cq/3 cq5 cq3."), [360, 80, 192, 240]);
    assert_eq!(lengths("Lh c L c"), [480, 240]);
}

#[test]
fn gate_and_velocity_carry_on() {
    assert_eq!(
        notes("cq@5v5 d"),
        [(0, 60, 0, 120, 63), (0, 62, 240, 360, 63)]
    );
    assert_eq!(
        notes("@5 V5 c @ V c"),
        [(0, 60, 0, 120, 63), (0, 60, 240, 480, 127)]
    );
    // One at no velocity takes its time, and isn't heard.
    assert_eq!(notes("cv0 dv10"), [(0, 62, 240, 480, 127)]);
}

#[test]
fn chords_sound_together() {
    assert_eq!(
        notes("(C4 E Gev5)h@5 c"),
        [
            (0, 60, 0, 240, 127),
            (0, 64, 0, 240, 127),
            (0, 67, 0, 60, 63),
            (0, 60, 480, 720, 127)
        ]
    );
}

#[test]
fn keys_and_transposing() {
    assert_eq!(pitches("#CF c f f^ g _B b ^C c"), [61, 66, 65, 67, 70, 60]);
    assert_eq!(pitches("~2 c ~-12 c ~0 c"), [62, 48, 60]);
}

#[test]
fn parts_start_together_on_their_own_channels() {
    assert_eq!(
        notes("$1 cq $25v5 e2q"),
        [(0, 60, 0, 240, 127), (1, 40, 0, 240, 127)]
    );
    assert_eq!(controls("$1 c $25v5 e", 7), [(0, 63)]);
    // Drums are on MIDI's tenth channel, which no other part gets.
    let drums = format!("${} 36q {}", DRUMS + 1, "$1 c ".repeat(11));
    let channels: Vec<u8> = notes(&drums).iter().map(|n| n.0).collect();
    assert_eq!(channels, [9, 0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11]);
}

#[test]
fn instruments_count_from_one_and_go_on_in_banks() {
    let program = |instrument| {
        let song = read("c", 120.0, instrument);
        let bank = song.events.iter().find_map(|e| match e.what {
            What::Control {
                control: 0, value, ..
            } => Some(value),
            _ => None,
        });
        let program = song.events.iter().find_map(|e| match e.what {
            What::Program { program, .. } => Some(program),
            _ => None,
        });
        (bank, program)
    };
    assert_eq!(program(0), (Some(0), Some(0)));
    assert_eq!(program(1), (Some(0), Some(0)));
    assert_eq!(program(128), (Some(0), Some(127)));
    assert_eq!(program(129), (Some(1), Some(0)));
}

#[test]
fn controllers() {
    assert_eq!(controls("cq P0 c", 10), [(0, 64), (240, 0)]);
    let pan = controls("P0q10", 10);
    assert_eq!(pan.last(), Some(&(240, 127)));
    assert!(pan.len() > 10);
    assert_eq!(
        controls("c H1 c H1h c", 64),
        [(240, 96), (480, 0), (480, 96), (960, 0)]
    );
    assert_eq!(controls("c Z1 c Z0", 91), [(0, 0), (240, 96), (480, 0)]);
    assert_eq!(controls("M5 c M", 1), [(0, 63), (240, 0)]);
    assert_eq!(controls("Y5 c", 11), [(0, 127), (0, 63)]);
}

#[test]
fn tempo_comments_and_signature() {
    let song = read(
        "//pmd,1,60,25\n//c Me\n//i A tune\n//s 6/8\n/* c c */ cq T200 d",
        120.0,
        1,
    );
    let tempos: Vec<_> = song
        .events
        .iter()
        .filter_map(|e| match e.what {
            What::Tempo(n) => Some((e.at, n)),
            _ => None,
        })
        .collect();
    assert_eq!(tempos, [(0, 1_000_000), (240, 500_000)]);
    assert!(song.events.iter().any(|e| e.what
        == What::Program {
            channel: 0,
            program: 24
        }));
    assert!(song
        .events
        .iter()
        .any(|e| e.what == What::Copyright("Me".into())));
    assert!(song
        .events
        .iter()
        .any(|e| e.what == What::Text("A tune".into())));
    assert!(song
        .events
        .iter()
        .any(|e| e.what == What::TimeSignature(6, 8)));
    assert_eq!(song.skipped, Vec::<String>::new());
}

#[test]
fn what_cant_be_read_is_left_out() {
    let song = read("c4 what 200 g99 e. (x y)q é d ) ( c", 120.0, 1);
    assert_eq!(
        song.skipped,
        ["what", "200", "g99", "e.", "x", "y", "(x y)q", "é", ")", "( c"]
    );
    assert_eq!(pitches("c4 what 200 g99 (x y)q é d"), [60, 62]);
    for odd in [
        "",
        "(",
        "/*",
        "|* c",
        "$",
        "~",
        "c4q99999999999",
        "$99999999999 c",
        "w",
        "//",
        "//s 4/0",
        "cwwwwww/0",
    ] {
        xt_midi::write(&read(odd, 120.0, 1));
    }
    // Longer than a MIDI file can say.
    let long = format!("c{}", "w".repeat(5_000_000));
    xt_midi::write(&read(&format!("{long} {long} c"), 120.0, 1));
}

#[derive(Default)]
struct Out {
    said: Vec<String>,
    wrote: Vec<(String, Vec<u8>)>,
}

impl Host for Out {
    fn message(&mut self, text: &str) {
        self.said.push(text.to_string());
    }
}

fn run(script: &str) -> Result<Vec<String>, XtError> {
    let mut interp = Interpreter::new();
    xt_midi::register(&mut interp);
    let mut out = Out::default();
    interp.run_source(script, &mut out)?;
    assert!(out.wrote.is_empty());
    Ok(out.said)
}

#[test]
fn a_script_gets_the_file() {
    // Written out by hand from the MIDI file specification.
    let hex = "4D546864000000060000000100F0\
               4D54726B0000002B\
               00FF510307A120\
               00B00000 00B02000 00C000 00B05B00 00B00B7F 00B00A40\
               00903C7F 8170803C40\
               00FF2F00";
    let hex: String = hex.split_whitespace().collect();
    let script = r#"
put playSentenceToMIDIData("C4q", 120, 1) into tData
repeat for each byte b in tData
  put char -2 to -1 of ("0" & baseConvert(byteToNum(b), 10, 16)) after tHex
end repeat
put tHex
"#;
    assert_eq!(run(script).unwrap(), [hex]);
    assert!(run("put playSentenceToMIDIData()").is_err());
    assert!(run(r#"put playSentenceToMIDIData("c", 0)"#).is_err());
    assert!(run(r#"put playSentenceToMIDIData("c", "fast")"#).is_err());
}
