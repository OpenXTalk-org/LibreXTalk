//! Live MIDI's handlers (MID-1 to MID-8), with a host that has one port
//! each way, joined: what is sent out comes in again.

use super::*;
use crate::foreign::{ForeignCall, ForeignFn};
use crate::interp::HostEvent;

#[derive(Default)]
struct Studio {
    said: Vec<String>,
    /// The bytes sent, as numbers.
    sent: Vec<String>,
    waiting: Vec<Vec<u8>>,
    /// The object and handler to tell.
    told: Option<(String, String)>,
    error: String,
}

impl Host for Studio {
    fn message(&mut self, text: &str) {
        self.said.push(text.to_string());
    }
    fn poll_events(&mut self) -> Vec<HostEvent> {
        let Some((target, callback)) = self.told.clone() else {
            return Vec::new();
        };
        let event = |bytes: Vec<u8>| HostEvent {
            target: target.clone(),
            message: "xtMidiArrived".into(),
            args: vec![
                callback.as_str().into(),
                "2".into(),
                "0.5".into(),
                crate::base64::encode(&bytes).into(),
            ],
        };
        self.waiting.drain(..).map(event).collect()
    }
    fn call_foreign(&mut self, call: &ForeignCall) -> Pending<Result<Value, XtError>> {
        let text = |n: usize| call.args[n].text().to_string();
        Pending::Ready(Ok(match call.name {
            "xtMidiPorts" if text(0) == "in" => "Keys\nPads".into(),
            "xtMidiPorts" => "".into(),
            "xtMidiOpen" if text(1) == "9" => {
                self.error = "There is no MIDI port 9".into();
                "0".into()
            }
            "xtMidiOpen" => {
                self.said.push(format!("open {} {}", text(0), text(1)));
                if !text(3).is_empty() {
                    self.told = Some((text(2), text(3)));
                }
                if text(0).ends_with('t') { "1" } else { "2" }.into()
            }
            "xtMidiSend" => {
                let bytes = call.args[1].bytes().into_owned();
                let numbers: Vec<String> = bytes.iter().map(u8::to_string).collect();
                self.sent.push(numbers.join(" "));
                self.waiting.push(bytes);
                "true".into()
            }
            "xtMidiWaiting" => {
                let line = |b: Vec<u8>| format!("0.25 {}", crate::base64::encode(&b));
                let lines: Vec<String> = self.waiting.drain(..).map(line).collect();
                lines.join("\n").into()
            }
            "xtMidiError" => self.error.as_str().into(),
            name => {
                let args: Vec<&str> = call.args.iter().map(|a| a.text()).collect();
                self.said.push(format!("{name} {}", args.join(" ")));
                "".into()
            }
        }))
    }
}

fn play(source: &str) -> Studio {
    let function = |name| ForeignFn {
        name,
        synonym: name,
        files: false,
        path: None,
        variables: None,
    };
    let mut interp = Interpreter::new();
    interp.register_foreign(
        "midiPorts",
        &[
            "xtMidiPorts",
            "xtMidiOpen",
            "xtMidiSend",
            "xtMidiWaiting",
            "xtMidiIgnore",
            "xtMidiClose",
            "xtMidiStop",
            "xtMidiError",
        ]
        .map(function),
    );
    let mut studio = Studio::default();
    interp.run_source(source, &mut studio).unwrap();
    studio
}

#[test]
fn mid_2_mid_3_ports_are_listed_and_opened_by_number() {
    let studio = play(
        r#"put midiInputPorts() into tPorts
put tPorts[1] & "," & tPorts[2] && the number of elements of tPorts
put midiOutputPorts() is empty
put midiOpenOutput(0) && midiOpenVirtualOutput("") && midiOpenInput(1)
put midiOpenOutput(9) && midiLastError()
midiIgnoreTypes 2, false, true, true
midiClose 2
put midiVersion() && midiLoadNativeLib("/x") && (midiLoadNativeLibError() is empty)"#,
    );
    assert_eq!(
        studio.said,
        [
            "Keys,Pads 2",
            "true",
            "open out 0",
            "open virtualOut libreXTalk Out",
            "open in 1",
            "1 1 2",
            "0 There is no MIDI port 9",
            "xtMidiIgnore 2 false true true",
            "xtMidiClose 2",
            "2 1 true",
        ]
    );
}

#[test]
fn mid_4_each_sender_makes_its_message() {
    let studio = play(
        r#"midiNoteOn 1, 1, 60, 64
midiNoteOff 1, 16, 60, 64
midiControlChange 1, 2, 7, 100
midiProgramChange 1, 1, 5
midiChannelPressure 1, 1, 32
midiPitchBend 1, 1, 8192
midiPitchBend 1, 1, 16383
midiSend 1, numToByte(240) & numToByte(126) & numToByte(247)
midiNoteOn 1, 17, 200, -5"#,
    );
    assert_eq!(
        studio.sent,
        [
            "144 60 64",
            "143 60 64",
            "177 7 100",
            "192 5",
            "208 32",
            "224 0 64",
            "224 127 127",
            "240 126 247",
            // Held to what fits: another message would come of it otherwise.
            "159 127 0",
        ]
    );
}

#[test]
fn mid_5_what_came_in_is_collected_as_arrays() {
    let studio = play(
        r#"midiNoteOn 1, 3, 60, 64
midiNoteOn 1, 3, 60, 0
midiPitchBend 1, 1, 8192
put midiPoll(2) into tEvents
repeat with i = 1 to the number of elements of tEvents
  put tEvents[i] into e
  put e["kind"] && e["channel"] && e["data1"] && e["data2"] && e["value14"] && e["delta"] && the number of bytes of e["bytes"]
end repeat
put midiPoll(2) is empty"#,
    );
    assert_eq!(
        studio.said,
        [
            "noteOn 3 60 64  0.25 3",
            "noteOff 3 60 0  0.25 3",
            "pitchBend 1 0 64 8192 0.25 3",
            "true",
        ]
    );
}

/// As midixt 2's midiDecode answered in OXT-Beyond, 2027-01-01.
#[test]
fn mid_5_every_kind_of_message_is_named_as_in_midixt() {
    let studio = play(
        r#"repeat for each item tHex in "803C40,A03C10,B00740,C005,D020,F07E01F7,F100,F21020,F8,FE,3C40"
  put midiDecode(binaryEncode("H*", tHex)) into e
  put e["kind"] && e["channel"] && e["data1"] && e["data2"] && e["delta"]
end repeat"#,
    );
    assert_eq!(
        studio.said,
        [
            "noteOff 1 60 64 0",
            "polyAftertouch 1 60 16 0",
            "controlChange 1 7 64 0",
            "programChange 1 5 0 0",
            "channelPressure 1 32 0 0",
            "sysex 0 126 1 0",
            "system 0 0 0 0",
            "system 0 16 32 0",
            "system 0 0 0 0",
            "system 0 0 0 0",
            "other 13 64 0 0",
        ]
    );
}

#[test]
fn mid_6_a_callback_goes_to_the_object_that_opened_the_port() {
    let studio = play(
        r#"create button "One, Two"
set the script of it to "on mouseUp; get midiOpenInput(0, " & quote & "gotMIDI" & quote & "); end mouseUp; on gotMIDI pPort, pEvent; put the short name of me && pPort && pEvent[" & quote & "kind" & quote & "] && pEvent[" & quote & "data1" & quote & "] && pEvent[" & quote & "delta" & quote & "]; end gotMIDI"
send "mouseUp" to button "One, Two"
midiNoteOn 1, 1, 60, 64
midiNoteOff 1, 1, 62, 64
wait 10 milliseconds with messages
put "done""#,
    );
    assert_eq!(
        studio.said,
        [
            "open in 0",
            "One, Two 2 noteOn 60 0.5",
            "One, Two 2 noteOff 62 0.5",
            "done",
        ]
    );
}

#[test]
fn mid_16_panic_silences_every_open_port() {
    let studio = play(
        r#"get midiOpenOutput(0)
midiNoteOn 1, 3, 60, 64
midiPanic
midiPanic 1"#,
    );
    let sent = &studio.sent;
    // The note; then four messages a channel, and 128 notes of channel 3;
    // the second time only the four, as nothing was played since.
    assert_eq!(sent.len(), 1 + 64 + 128 + 64);
    assert_eq!(
        sent[1..5],
        ["176 64 0", "176 120 0", "176 121 0", "176 123 0"]
    );
    assert_eq!(sent[64], "191 123 0");
    assert_eq!(sent[65], "130 0 0");
    assert!(sent.contains(&"130 60 0".to_string()));
}
