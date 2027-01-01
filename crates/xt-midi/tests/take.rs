//! Takes of live MIDI (MID-11 to MID-13): the library's handlers with a port
//! that heard four messages, and the file made of them.

use xt_core::foreign::{ForeignCall, ForeignFn};
use xt_core::{base64, Host, Interpreter, Pending, Value, XtError};

#[derive(Default)]
struct Keyboard {
    said: Vec<String>,
}

impl Host for Keyboard {
    fn message(&mut self, text: &str) {
        self.said.push(text.to_string());
    }
    fn call_foreign(&mut self, call: &ForeignCall) -> Pending<Result<Value, XtError>> {
        let heard: [(f64, &[u8]); 4] = [
            (250.0, &[0x90, 60, 100]),
            (750.4, &[0x80, 60, 64]),
            (750.4, &[0xB0, 64, 127]),
            (1000.0, &[0xF8]),
        ];
        let line = |(time, bytes): &(f64, &[u8])| format!("{time} {}", base64::encode(bytes));
        Pending::Ready(Ok(match call.name {
            "xtMidiRecorded" => heard.iter().map(line).collect::<Vec<_>>().join("\n").into(),
            _ => "".into(),
        }))
    }
}

fn run(script: &str) -> Result<Vec<String>, String> {
    let function = |name| ForeignFn {
        name,
        synonym: name,
        files: false,
        path: None,
        variables: None,
    };
    let mut interp = Interpreter::new();
    xt_midi::register(&mut interp);
    interp.register_foreign(
        "midiPorts",
        &["xtMidiRecord", "xtMidiRecorded"].map(function),
    );
    let mut host = Keyboard::default();
    let done = interp.run_source(script, &mut host);
    done.map(|_| host.said).map_err(|e| e.message)
}

#[test]
fn mid_11_a_take_counts_from_its_start() {
    let said = run(r#"midiStartRecording 1
put midiStopRecording(1) into tTake
repeat with i = 1 to the number of elements of tTake
  put tTake[i] into e
  put e["time"] && e["delta"] && e["text"]
end repeat"#);
    assert_eq!(
        said.unwrap(),
        [
            "250 0.25 noteOn C4 velocity 100 channel 1",
            "750.4 0.5004 noteOff C4 velocity 64 channel 1",
            "750.4 0 controlChange 64 (sustain) value 127 channel 1",
            "1000 0.2496 system 248",
        ]
    );
}

#[test]
fn mid_12_every_kind_in_words() {
    let said = run(
        r#"repeat for each item tHex in "A03C10,B10540,C228,D020,E00040,E00000,F07E01F7"
  put midiEventText(midiDecode(binaryEncode("H*", tHex)))
end repeat"#,
    );
    assert_eq!(
        said.unwrap(),
        [
            "polyAftertouch C4 pressure 16 channel 1",
            "controlChange 5 value 64 channel 2",
            "programChange 40 channel 3",
            "channelPressure 32 channel 1",
            "pitchBend 0 channel 1",
            "pitchBend -8192 channel 1",
            "sysex 4 bytes",
        ]
    );
}

fn hex(script: &str) -> Result<String, String> {
    let script = format!("{script}\nget binaryDecode(\"H*\", tFile, tHex)\nput tHex");
    run(&script).map(|said| said.concat())
}

/// The header with its ticks, then the track: its length, tempo, messages,
/// and end.
#[test]
fn mid_13_a_take_as_a_file() {
    let take = "put midiTakeToMIDIData(midiStopRecording(1)";
    let file = |ticks: &str, track: &str| {
        let size = track.len() / 2;
        format!("4d5468640000000600000001{ticks}4d54726b{size:08x}{track}")
    };
    // 500 ticks to a beat of 500 ms. The clock isn't in files.
    let notes = "8374803c4000b0407f00ff2f00";
    assert_eq!(
        hex(&format!("{take}) into tFile")).unwrap(),
        file("01f4", &format!("00ff510307a120817a903c64{notes}"))
    );
    // Another tempo: as many ticks as the beat has milliseconds.
    assert_eq!(
        hex(&format!("{take}, 60, true) into tFile")).unwrap(),
        file("03e8", &format!("00ff51030f424000903c64{notes}"))
    );
}

#[test]
fn mid_13_a_take_may_be_changed_or_made_by_a_script() {
    let made = r#"put "noteOn" into e["kind"]
put 2 into e["channel"]
put 64 into e["data1"]
put 90 into e["data2"]
put 10 into e["time"]
put e into tTake[2]
put 0 into e["time"]
put "pitchBend" into e["kind"]
put 8192 into e["value14"]
put e into tTake[3]
put midiTakeToMIDIData(tTake) into tFile"#;
    // In the order of their times.
    assert!(hex(made).unwrap().contains("00e100400a91405a00ff2f00"));
    let wrong = "put \"noteOn\" into t[1][\"kind\"]\nput midiTakeToMIDIData(t)";
    assert!(run(wrong)
        .unwrap_err()
        .contains("Message 1 of the take has no time"));
    assert!(run("put midiTakeToMIDIData(\"x\")").is_err());
    assert!(run("put midiTakeToMIDIData(empty, 1)")
        .unwrap_err()
        .contains("tempo"));
}

/// Lines as a port's player gets them (MID-14).
#[test]
fn mid_14_a_take_for_a_port() {
    let said = run("put xtMidiTakeLines(midiStopRecording(1))").unwrap();
    // In one answer, without the clock.
    assert_eq!(said, ["250 kDxk\n750.4 gDxA\n750.4 sEB/"]);
}

const SHOW: &str = r#"
repeat with i = 1 to the number of elements of tTake
  put tTake[i]["time"] && tTake[i]["text"]
end repeat"#;

fn read(hex: &str) -> Result<Vec<String>, String> {
    let bytes = format!("put midiTakeFromMIDIData(binaryEncode(\"H*\", \"{hex}\")) into tTake");
    run(&(bytes + SHOW))
}

#[test]
fn mid_15_a_file_comes_back_as_the_take_it_was() {
    let again = run(&format!(
        "put midiTakeFromMIDIData(midiTakeToMIDIData(midiStopRecording(1), 90)) into tTake{SHOW}"
    ));
    assert_eq!(
        again.unwrap(),
        [
            "250 noteOn C4 velocity 100 channel 1",
            "750 noteOff C4 velocity 64 channel 1",
            "750 controlChange 64 (sustain) value 127 channel 1",
        ]
    );
}

/// Two tracks, the first with the tempos: 96 ticks a beat, 120 beats a
/// minute, then 60 from the second beat. The second leaves out the bytes
/// that say again what kind of message it is, and has a name.
#[test]
fn mid_15_tracks_and_tempos() {
    let tempos = "4d54726b00000012 00ff510307a120 60ff51030f4240 00ff2f00".replace(' ', "");
    let notes = "4d54726b00000019 00ff03024869 00913c64 603c00 60c005 00f0027ef7 00ff2f00";
    let notes = notes.replace(' ', "");
    let head = "4d546864000000060001000200 60".replace(' ', "");
    assert_eq!(
        read(&format!("{head}{tempos}{notes}")).unwrap(),
        [
            "0 noteOn C4 velocity 100 channel 2",
            "500 noteOff C4 velocity 0 channel 2",
            "1500 programChange 5 channel 1",
            "1500 sysex 3 bytes",
        ]
    );
}

#[test]
fn mid_15_film_frames_and_broken_files() {
    // 25 frames of 40 ticks a second: a tick is a millisecond.
    let head = "4d5468640000000600000001e728";
    let track = "4d54726b0000000c8168903c648168803c4000ff2f00";
    let cut = &track[..track.len() - 12];
    let whole = read(&format!("{head}{track}")).unwrap();
    assert_eq!(whole[0], "232 noteOn C4 velocity 100 channel 1");
    assert_eq!(whole[1], "464 noteOff C4 velocity 64 channel 1");
    // What there is of a file that broke off.
    assert_eq!(read(&format!("{head}{cut}")).unwrap(), whole[..1]);
    assert!(read("00112233").unwrap_err().contains("isn't the data"));
    assert!(read("").is_err());
}
