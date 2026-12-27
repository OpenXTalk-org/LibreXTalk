//! `speak` and HyperCard's wording for it (TTS-4).

use super::*;
use crate::foreign::{ForeignCall, ForeignFn};

#[derive(Default)]
struct Mouth(Vec<String>);

impl Host for Mouth {
    fn message(&mut self, text: &str) {
        self.0.push(text.to_string());
    }
    fn call_foreign(&mut self, call: &ForeignCall) -> Pending<Result<Value, XtError>> {
        let args: Vec<&str> = call.args.iter().map(|a| a.text()).collect();
        self.0.push(format!("{}({})", call.name, args.join("|")));
        Pending::Ready(Ok(Value::default()))
    }
}

fn said(script: &str) -> Result<Vec<String>, String> {
    let mut interp = Interpreter::new();
    let speak = ForeignFn {
        name: "speak",
        synonym: "revSpeak",
        files: false,
        path: None,
        variables: None,
    };
    interp.register_foreign("speech", &[speak]);
    let mut host = Mouth::default();
    interp
        .run_source(script, &mut host)
        .map_err(|e| e.message)?;
    Ok(host.0)
}

#[test]
fn tts_4_speak_with_a_voice() {
    for (script, want) in [
        ("speak \"Hi\" && \"you\"", "speak(Hi you)"),
        ("speak (\"Hi\") & \"!\"", "speak(Hi!)"),
        ("revSpeak \"Hi\"", "speak(Hi)"),
        ("speak \"Hi\" with voice \"Otis\"", "speak(Hi|Otis|)"),
        ("speak \"Hi\" with voice otis", "speak(Hi|otis|)"),
        ("speak \"Hi\" with female voice", "speak(Hi||female)"),
        ("speak \"Hi\" with Male voice", "speak(Hi||male)"),
        (
            "if true then speak \"Hi\" with male voice",
            "speak(Hi||male)",
        ),
    ] {
        assert_eq!(said(script).unwrap(), [want], "{script}");
    }
    let error = said("speak \"Hi\" with feeling").unwrap_err();
    assert!(error.contains("Expected 'voice'"), "{error}");
}

#[test]
fn tts_4_a_script_s_own_speak_wins() {
    let own = "speak \"Hi\" with voice \"Al\"\non speak t, v\nput v && t\nend speak";
    assert_eq!(said(own).unwrap(), ["Al Hi"]);
}
