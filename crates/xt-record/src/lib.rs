//! Sound recording (REC-1 to REC-6), a library outside the engine (FGN-1).
//! It uses whatever the system has: Apple's recorder on a Mac, or a recording
//! program on Linux. A web page records in `web/recording.mjs`.

use xt_core::foreign::ForeignFn;
use xt_core::Interpreter;

#[cfg(all(feature = "system", target_os = "macos"))]
mod apple;
#[cfg(feature = "system")]
mod programs;
#[cfg(feature = "system")]
mod system;
mod wav;
#[cfg(feature = "system")]
pub use system::Recorder;
pub use wav::tidy_wav;

/// The library's name in a `ForeignCall`.
pub const LIBRARY: &str = "recording";

const fn function(name: &'static str, path: Option<usize>) -> ForeignFn {
    ForeignFn {
        name,
        synonym: name,
        files: false,
        path,
        variables: None,
    }
}

/// - `startRecording(file, clip, rate, channels, bits, input)`: one of the
///   first two is empty. Asks for the microphone (REC-4), then gives empty,
///   or why it can't record.
/// - `stopRecording()`: the sound, as a WAV file's bytes.
/// - `recordingTarget()`: `file` or `clip` and, on the next line, its name;
///   empty when nothing is being recorded.
/// - `recordLoudness()`: 0 to 100 (REC-5).
pub const FUNCTIONS: &[ForeignFn] = &[
    function("startRecording", Some(0)),
    function("stopRecording", None),
    function("recordingTarget", None),
    function("recordLoudness", None),
];

/// Tell the engine about the functions. The host must also answer them.
pub fn register(interp: &mut Interpreter) {
    interp.register_foreign(LIBRARY, FUNCTIONS);
}
