//! Text to speech (TTS-1 to TTS-4), the second library outside the engine
//! (FGN-1). It uses whatever the system has (maintainer, 2026-12-26), and
//! brings no voices of its own.

use xt_core::foreign::ForeignFn;
use xt_core::Interpreter;

#[cfg(feature = "system")]
mod system;
#[cfg(feature = "system")]
pub use system::Speech;

/// The library's name in a `ForeignCall`.
pub const LIBRARY: &str = "speech";

const fn function(name: &'static str, synonym: &'static str) -> ForeignFn {
    ForeignFn {
        name,
        synonym,
        files: false,
        path: None,
        variables: None,
    }
}

/// Our names, which are OpenXTalk's without `rev`, and OpenXTalk's.
///
/// `speak` has three arguments: the text, and what HyperCard's `with female
/// voice` or `with voice "Otis"` said, for that text only.
pub const FUNCTIONS: &[ForeignFn] = &[
    function("speak", "revSpeak"),
    function("stopSpeech", "revStopSpeech"),
    function("isSpeaking", "revIsSpeaking"),
    function("speechVoices", "revSpeechVoices"),
    function("setSpeechVoice", "revSetSpeechVoice"),
    function("setSpeechSpeed", "revSetSpeechSpeed"),
    function("setSpeechPitch", "revSetSpeechPitch"),
    function("setSpeechVolume", "revSetSpeechVolume"),
    function("getSpeechVolume", "revGetSpeechVolume"),
    function("unloadSpeech", "revUnloadSpeech"),
];

/// Tell the engine about the functions. The host must also answer them.
pub fn register(interp: &mut Interpreter) {
    interp.register_foreign(LIBRARY, FUNCTIONS);
}
