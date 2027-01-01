//! The recorder of `xt` and the native app: one recording at a time, into a
//! folder only this person can read, which goes when it ends.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use xt_core::foreign::{self, ForeignCall};
use xt_core::{Value, XtError};

#[cfg(target_os = "macos")]
use crate::apple::Apple;
use crate::programs::Program;
use crate::tidy_wav;

/// How to record (REC-2).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct How {
    /// Samples a second.
    pub rate: u32,
    pub channels: u16,
    /// 8 or 16.
    pub bits: u16,
    pub input: String,
}

impl How {
    /// The input by name; `None` for the one chosen in the system. The four
    /// letters of QuickTime's inputs (`imic`, `cd`) mean nothing any more.
    pub fn device(&self) -> Option<&str> {
        let old = ["", "dflt", "imic", "emic", "cd", "irca", "tvfm", "idav"];
        let old = old.contains(&self.input.trim())
            || ["mbay", "modm", "zvpc"].contains(&self.input.trim());
        (!old).then_some(self.input.trim())
    }
}

enum Running {
    #[cfg(target_os = "macos")]
    Apple(Apple),
    Program(Program),
}

struct Recording {
    target: String,
    running: Running,
    folder: PathBuf,
}

impl Recording {
    fn stop(&mut self) -> Option<Vec<u8>> {
        match &mut self.running {
            #[cfg(target_os = "macos")]
            Running::Apple(apple) => apple.stop(),
            Running::Program(program) => program.stop(),
        }
        tidy_wav(&fs::read(self.folder.join("sound.wav")).ok()?)
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        // Stopping twice does nothing, and the program may be ending.
        let _ = self.stop();
        let _ = fs::remove_dir_all(&self.folder);
    }
}

#[derive(Default)]
pub struct Recorder {
    now: Option<Recording>,
}

impl Recorder {
    /// A call as text, as the native app's page sends it.
    pub fn call_by_wire(&mut self, name: &str, args: &str) -> Result<String, XtError> {
        let known = crate::FUNCTIONS.iter().find(|f| f.name == name);
        let known =
            known.ok_or_else(|| XtError::new(format!("{name} isn't a recording function")))?;
        let call = ForeignCall {
            library: crate::LIBRARY,
            name: known.name,
            args: foreign::from_wire(args)?,
        };
        Ok(foreign::answer_to_wire(&self.call(&call)))
    }

    pub fn call(&mut self, call: &ForeignCall) -> Result<Value, XtError> {
        let text = |n: usize| call.args.get(n).map(|v| v.text().to_string());
        let text = |n: usize| text(n).unwrap_or_default();
        Ok(match call.name {
            "startRecording" => {
                let number = |n: usize, or: u32| text(n).trim().parse::<u32>().unwrap_or(or);
                let how = How {
                    rate: number(2, 22050).clamp(4000, 192_000),
                    channels: number(3, 1).clamp(1, 2) as u16,
                    bits: if number(4, 8) > 8 { 16 } else { 8 },
                    input: text(5),
                };
                let target = match text(0) {
                    file if file.is_empty() => format!("clip\n{}", text(1)),
                    file => format!("file\n{file}"),
                };
                match self.start(target, &how) {
                    Ok(()) => Value::default(),
                    // REC-4: an outcome, for the result.
                    Err(problem) => problem.into(),
                }
            }
            "stopRecording" => {
                let sound = self.now.take().and_then(|mut r| r.stop());
                sound.map(Value::from).unwrap_or_default()
            }
            "recordingTarget" => {
                let target = self.now.as_ref().map(|r| r.target.clone());
                target.unwrap_or_default().into()
            }
            _ => match self.now.as_ref().map(|r| &r.running) {
                #[cfg(target_os = "macos")]
                Some(Running::Apple(apple)) => apple.loudness(),
                Some(Running::Program(program)) => program.loudness(),
                None => 0,
            }
            .to_string()
            .into(),
        })
    }

    fn start(&mut self, target: String, how: &How) -> Result<(), String> {
        self.now = None;
        if how.input.trim().eq_ignore_ascii_case("none") {
            return Err("The recordInput is none, so nothing is recorded".into());
        }
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("xt-recording-{}-{count}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let mut make = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            make.mode(0o700);
        }
        // An error if it is there: someone else may have made it.
        make.create(&folder)
            .map_err(|e| format!("can't record: {e}"))?;
        match run(how, &folder.join("sound.wav")) {
            Ok(running) => {
                self.now = Some(Recording {
                    target,
                    running,
                    folder,
                });
                Ok(())
            }
            Err(problem) => {
                let _ = fs::remove_dir_all(&folder);
                Err(problem)
            }
        }
    }
}

fn run(how: &How, file: &std::path::Path) -> Result<Running, String> {
    #[cfg(target_os = "macos")]
    let problem = match Apple::start(how, file) {
        Ok(apple) => return Ok(Running::Apple(apple)),
        // REC-4: no is no, for a program too.
        Err(problem) if problem == crate::apple::REFUSED => return Err(problem),
        Err(problem) => problem,
    };
    let program = Program::start(how, file).map(Running::Program);
    // What Apple's recorder said is the better message.
    #[cfg(target_os = "macos")]
    let program = program.map_err(|_| problem);
    program
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::programs::{arguments, peak};

    fn how(bits: u16, input: &str) -> How {
        How {
            rate: 44100,
            channels: 2,
            bits,
            input: input.into(),
        }
    }

    #[test]
    fn rec_6_what_the_programs_are_told() {
        assert_eq!(
            arguments("arecord", &how(16, "dflt")).join(" "),
            "-q -t wav -f S16_LE -r 44100 -c 2"
        );
        assert!(arguments("arecord", &how(8, "hw:1")).ends_with(&["-D".into(), "hw:1".into()]));
        assert_eq!(
            arguments("parecord", &how(8, "mic")).join(" "),
            "--file-format=wav --format=u8 --rate=44100 --channels=2 --device=mic"
        );
    }

    #[test]
    fn rec_5_loudness() {
        assert_eq!(peak(&[128, 128], 8), 0);
        assert_eq!(peak(&[128, 0], 8), 100);
        assert_eq!(peak(&[0, 0, 0, 0x40], 16), 50);
        assert_eq!(peak(&[], 16), 0);
    }

    #[test]
    fn rec_3_with_nothing_recording() {
        let mut recorder = Recorder::default();
        for (name, want) in [
            ("stopRecording", ""),
            ("recordingTarget", ""),
            ("recordLoudness", "0"),
        ] {
            let call = ForeignCall {
                library: crate::LIBRARY,
                name,
                args: Vec::new(),
            };
            assert_eq!(recorder.call(&call).unwrap().text(), want);
        }
        // Without a microphone being asked for.
        let refused = recorder.start("clip\nx".into(), &how(8, "none"));
        assert!(refused.unwrap_err().contains("none"));
    }
}
