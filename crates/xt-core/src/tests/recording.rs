//! `record sound` and what goes with it (REC-1 to REC-5), with a host
//! whose microphone is a list of the calls it got.

use super::*;
use crate::foreign::{ForeignCall, ForeignFn};

#[derive(Default)]
struct Studio {
    /// The button `answer` gets.
    press: usize,
    said: Vec<String>,
    target: String,
    refuses: bool,
    written: Vec<(String, Vec<u8>)>,
}

impl Host for Studio {
    fn message(&mut self, text: &str) {
        self.said.push(text.to_string());
    }
    fn warn(&mut self, warning: &crate::interp::Warning) {
        self.said.push(format!("warning: {}", warning.message));
    }
    fn answer(&mut self, _: &str, buttons: &[String]) -> Pending<usize> {
        self.said.push(buttons.join("/"));
        Pending::Ready(self.press)
    }
    fn write_url(&mut self, url: &str, data: &[u8], _: bool) -> Pending<Result<(), XtError>> {
        self.written.push((url.to_string(), data.to_vec()));
        Pending::Ready(Ok(()))
    }
    fn call_foreign(&mut self, call: &ForeignCall) -> Pending<Result<Value, XtError>> {
        let args: Vec<&str> = call.args.iter().map(|a| a.text()).collect();
        Pending::Ready(Ok(match call.name {
            "startRecording" if self.refuses => "The microphone isn't allowed".into(),
            "startRecording" => {
                self.said.push(args.join("|"));
                self.target = match args[0] {
                    "" => format!("clip\n{}", args[1]),
                    file => format!("file\n{file}"),
                };
                Value::default()
            }
            "stopRecording" => {
                self.target.clear();
                "RIFF".into()
            }
            "recordingTarget" => self.target.as_str().into(),
            _ => "42".into(),
        }))
    }
}

fn studio(script: &str, refuses: bool) -> Result<Studio, String> {
    let mut interp = Interpreter::new();
    // As crates/xt-record lists them; that crate's engine isn't this one.
    let function = |name, path| ForeignFn {
        name,
        synonym: name,
        files: false,
        path,
        variables: None,
    };
    interp.register_foreign(
        "recording",
        &[
            function("startRecording", Some(0)),
            function("stopRecording", None),
            function("recordingTarget", None),
            function("recordLoudness", None),
        ],
    );
    let mut host = Studio {
        refuses,
        ..Studio::default()
    };
    let done = interp.run_source(script, &mut host);
    done.map(|_| host).map_err(|e| e.message)
}

#[test]
fn rec_1_into_a_file() {
    let host = studio(
        "put the recording\nrecord sound file \"/t/a b.wav\"\nput the recording && the recordLoudness\nstop recording\nput the recording",
        false,
    )
    .unwrap();
    assert_eq!(
        host.said,
        ["false", "/t/a b.wav||22050|1|8|dflt", "true 42", "false"]
    );
    assert_eq!(host.written.len(), 1);
    assert!(host.written[0].0.ends_with("/t/a b.wav"));
    assert_eq!(host.written[0].1, b"RIFF");
}

#[test]
fn rec_2_the_settings() {
    let host = studio(
        "set the recordRate to 44.1\nset the recordChannels to 2\nset the recordSampleSize to 16\nset the recordFormat to \"aiff\"\nrecord sound \"Me\"",
        false,
    )
    .unwrap();
    assert!(host.said[0].contains("recorded as wave"), "{:?}", host.said);
    assert_eq!(host.said[1], "|Me|44100|2|16|dflt");
    let error = studio("set the recordChannels to 3", false).err().unwrap();
    assert!(error.contains("recordChannels"), "{error}");
}

#[test]
fn rec_3_into_a_clip_and_stopping() {
    let host = studio(
        "record sound \"Me\"\nset the recording to false\nput the text of audioClip \"Me\"\nstop recording\nput the result is empty",
        false,
    )
    .unwrap();
    assert_eq!(host.said[1..], ["RIFF", "true"]);
    // A new recording ends, and keeps, the one before.
    let host = studio(
        "record sound \"One\"\nrecord sound \"Two\"\nput there is an audioClip \"One\"\nput there is an audioClip \"Two\"",
        false,
    )
    .unwrap();
    assert_eq!(host.said[2..], ["true", "false"]);
    let error = studio("set the recording to true", false).err().unwrap();
    assert!(error.contains("use record sound"), "{error}");
}

#[test]
fn rec_4_a_refusal_is_in_the_result() {
    let host = studio(
        "record sound \"Me\"\nput the result\nput the recording",
        true,
    )
    .unwrap();
    assert_eq!(host.said, ["The microphone isn't allowed", "false"]);
}

#[test]
fn rec_1_a_script_s_own_record_still_works() {
    let host = studio("record 3\non record n\nput n + 1\nend record", false).unwrap();
    assert_eq!(host.said, ["4"]);
}

#[test]
fn rec_7_answer_record() {
    let script = "answer record\nput the result & \"|\" & the recordRate && the recordSampleSize && the recordChannels";
    for (press, want) in [
        (0, "Cancel|22.05 8 1"),
        (2, "|44.1 16 1"),
        (3, "|44.1 16 2"),
    ] {
        let mut interp = Interpreter::new();
        let mut host = Studio {
            press,
            ..Studio::default()
        };
        interp.run_source(script, &mut host).unwrap();
        assert_eq!(host.said, ["Cancel/Voice/Music/Stereo", want]);
    }
}
