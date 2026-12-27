//! Apple's own speech APIs (TTS-5): `AVSpeechSynthesizer` (macOS 10.14 and
//! later), else `NSSpeechSynthesizer` (older, deprecated since 14). Where
//! neither works, the caller uses the `say` command.
//!
//! The frameworks are loaded while the program runs, not linked: linked, a
//! Mac without one couldn't start the program at all, and no fallback would
//! get its turn.
//!
//! This is the crate's one file with `unsafe` (maintainer, 2026-12-26: allowed
//! in small modules that talk to the system). Rust can't check a call by
//! name to an Objective-C object, so each `unsafe` block says why its calls
//! are right: the method exists on that class, and the types are those in
//! Apple's headers. In debug builds `objc2` checks the types as well.
//!
//! The objects live on a thread of their own and never leave it, so they
//! need not be safe to share; the rest of the program sends it requests.

use std::cell::{Cell, RefCell};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use objc2::rc::{autoreleasepool, Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2::{msg_send, sel};
use objc2_foundation::{NSArray, NSBundle, NSDictionary, NSNumber, NSString};

use super::{octaves, Settings, Voice};

/// Which API speaks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Api {
    AvSpeech,
    NsSpeech,
}

enum Request {
    Voices(Sender<Vec<Voice>>),
    Speak(String, Settings, Sender<bool>),
    Stop(Sender<()>),
    IsSpeaking(Sender<bool>),
}

/// The thread that speaks.
pub struct Apple {
    requests: Sender<Request>,
    /// The person's language, such as `en-US`.
    pub language: String,
}

impl Apple {
    /// The newest API that works here.
    pub fn find() -> Option<Apple> {
        [Api::AvSpeech, Api::NsSpeech]
            .into_iter()
            .find_map(Apple::with)
    }

    pub fn with(api: Api) -> Option<Apple> {
        let (requests, incoming) = channel();
        let (ready, started) = channel();
        thread::Builder::new()
            .name("speech".into())
            .spawn(move || serve(api, &incoming, &ready))
            .ok()?;
        let language = started.recv().ok()??;
        Some(Apple { requests, language })
    }

    /// Ask the thread, and wait for its answer; the default if it is gone.
    fn ask<T: Default>(&self, request: impl FnOnce(Sender<T>) -> Request) -> T {
        let (answer, answered) = channel();
        let _ = self.requests.send(request(answer));
        answered.recv().unwrap_or_default()
    }

    pub fn voices(&self) -> Vec<Voice> {
        self.ask(Request::Voices)
    }

    pub fn speak(&self, text: &str, with: &Settings) -> bool {
        let (text, with) = (text.to_string(), with.clone());
        self.ask(|answer| Request::Speak(text, with, answer))
    }

    pub fn stop(&self) {
        self.ask(Request::Stop)
    }

    pub fn is_speaking(&self) -> bool {
        self.ask(Request::IsSpeaking)
    }
}

/// The thread's work: make the synthesizer, say so, and answer until the
/// program lets go of the `Apple`.
fn serve(api: Api, incoming: &Receiver<Request>, ready: &Sender<Option<String>>) {
    let Some(speaker) = Speaker::new(api) else {
        let _ = ready.send(None);
        return;
    };
    let _ = ready.send(Some(speaker.language()));
    for request in incoming {
        // Objective-C keeps what it returns until the pool around it ends.
        autoreleasepool(|_| match request {
            Request::Voices(answer) => drop(answer.send(speaker.voices())),
            Request::Speak(text, with, answer) => drop(answer.send(speaker.speak(&text, &with))),
            Request::Stop(answer) => {
                speaker.stop();
                let _ = answer.send(());
            }
            Request::IsSpeaking(answer) => drop(answer.send(speaker.is_speaking())),
        });
    }
}

/// A class of a framework, loading the framework first.
fn class(framework: &str, name: &std::ffi::CStr) -> Option<&'static AnyClass> {
    let path = format!("/System/Library/Frameworks/{framework}.framework");
    let bundle = NSBundle::bundleWithPath(&NSString::from_str(&path))?;
    // SAFETY: loading one of the system's own frameworks runs only Apple's
    // code; `load` takes nothing and gives a BOOL.
    let loaded: bool = unsafe { msg_send![&bundle, load] };
    if !loaded {
        return None;
    }
    AnyClass::get(name)
}

/// A new synthesizer.
fn new_object(class: &AnyClass) -> Option<Retained<AnyObject>> {
    // SAFETY: only for the two synthesizer classes, which have a plain
    // `init`; it may give nil, so an Option.
    unsafe { msg_send![class, new] }
}

struct Speaker {
    api: Api,
    synthesizer_class: &'static AnyClass,
    /// AVSpeechSynthesizer gets a new one for each text: in a program with
    /// no event loop, as `xt`, one speaks only its first text and is silent
    /// for the others (observed on macOS 15, 2026-12-26).
    synthesizer: RefCell<Retained<AnyObject>>,
    /// Something was said, and hasn't been heard to end or been stopped.
    saying: Cell<bool>,
    /// `AVSpeechSynthesisVoice` or, for the older API, `NSSpeechSynthesizer`.
    voice_class: &'static AnyClass,
    utterance_class: Option<&'static AnyClass>,
}

impl Speaker {
    fn new(api: Api) -> Option<Speaker> {
        let speaker = match api {
            Api::AvSpeech => {
                let class_of = |name| class("AVFoundation", name);
                let synthesizer_class = class_of(c"AVSpeechSynthesizer")?;
                Speaker {
                    api,
                    synthesizer_class,
                    synthesizer: RefCell::new(new_object(synthesizer_class)?),
                    saying: Cell::new(false),
                    voice_class: class_of(c"AVSpeechSynthesisVoice")?,
                    utterance_class: Some(class_of(c"AVSpeechUtterance")?),
                }
            }
            Api::NsSpeech => {
                let synthesizer_class = class("AppKit", c"NSSpeechSynthesizer")?;
                Speaker {
                    api,
                    synthesizer_class,
                    synthesizer: RefCell::new(new_object(synthesizer_class)?),
                    saying: Cell::new(false),
                    voice_class: synthesizer_class,
                    utterance_class: None,
                }
            }
        };
        // An API with no voices is no use.
        let any = autoreleasepool(|_| !speaker.voices().is_empty());
        any.then_some(speaker)
    }

    fn language(&self) -> String {
        // SAFETY: `+[AVSpeechSynthesisVoice currentLanguageCode]` takes
        // nothing and gives an NSString.
        let code: Option<Retained<NSString>> = match self.api {
            Api::AvSpeech => unsafe { msg_send![self.voice_class, currentLanguageCode] },
            Api::NsSpeech => None,
        };
        code.map(|c| c.to_string()).unwrap_or_default()
    }

    fn voices(&self) -> Vec<Voice> {
        match self.api {
            Api::AvSpeech => {
                // SAFETY: `+speechVoices` gives an NSArray of voices.
                let all: Retained<NSArray<AnyObject>> =
                    unsafe { msg_send![self.voice_class, speechVoices] };
                all.iter().map(|v| av_voice(&v)).collect()
            }
            Api::NsSpeech => {
                // SAFETY: `+availableVoices` gives an NSArray of names, each
                // an NSString.
                let all: Retained<NSArray<NSString>> =
                    unsafe { msg_send![self.voice_class, availableVoices] };
                all.iter().map(|id| self.ns_voice(&id)).collect()
            }
        }
    }

    fn ns_voice(&self, id: &NSString) -> Voice {
        // SAFETY: `+attributesForVoice:` takes an NSString and gives an
        // NSDictionary with NSString keys.
        let about: Retained<NSDictionary<NSString, AnyObject>> =
            unsafe { msg_send![self.voice_class, attributesForVoice: id] };
        let text = |key: &str| {
            let value = about.objectForKey(&NSString::from_str(key));
            let value = value.and_then(|v| v.downcast::<NSString>().ok());
            value.map(|v| v.to_string()).unwrap_or_default()
        };
        Voice {
            name: text("VoiceName"),
            gender: match text("VoiceGender").as_str() {
                "VoiceGenderMale" => "male",
                "VoiceGenderFemale" => "female",
                "VoiceGenderNeuter" | "VoiceGenderNeutral" => "neuter",
                _ => "",
            },
            language: text("VoiceLocaleIdentifier").replace('_', "-"),
            id: id.to_string(),
        }
    }

    fn speak(&self, text: &str, with: &Settings) -> bool {
        let started = self.start(text, with);
        self.saying.set(started);
        started
    }

    fn start(&self, text: &str, with: &Settings) -> bool {
        let voice = with.voice.as_ref().map(|v| NSString::from_str(&v.id));
        let volume = with.volume.map(|v| (v / 100.0) as f32);
        // Nothing to say, such as "...", never starts.
        if !text.contains(char::is_alphanumeric) {
            self.stop();
            return true;
        }
        if self.api == Api::AvSpeech {
            self.stop();
            let Some(new) = new_object(self.synthesizer_class) else {
                return false;
            };
            self.synthesizer.replace(new);
        }
        let text = NSString::from_str(text);
        let speaker = self.synthesizer.borrow();
        let speaker = &**speaker;
        match self.utterance_class {
            // AVSpeechSynthesizer.
            Some(utterance) => {
                // SAFETY: `initWithString:` takes an NSString; the setters
                // take a float each (a float is `f32`), and `setVoice:` a
                // voice or nil, which `voiceWithIdentifier:` gives.
                unsafe {
                    let new: Allocated<AnyObject> = msg_send![utterance, alloc];
                    let made: Option<Retained<AnyObject>> = msg_send![new, initWithString: &*text];
                    let Some(saying) = made else { return false };
                    if let Some(id) = voice {
                        let voice: Option<Retained<AnyObject>> =
                            msg_send![self.voice_class, voiceWithIdentifier: &*id];
                        let _: () = msg_send![&saying, setVoice: voice.as_deref()];
                    }
                    if let Some(speed) = with.speed {
                        let _: () = msg_send![&saying, setRate: av_rate(speed)];
                    }
                    if let Some(pitch) = with.pitch {
                        let times = octaves(pitch).exp2() as f32;
                        let _: () = msg_send![&saying, setPitchMultiplier: times];
                    }
                    if let Some(volume) = volume {
                        let _: () = msg_send![&saying, setVolume: volume];
                    }
                    let _: () = msg_send![speaker, speakUtterance: &*saying];
                }
                self.has_started()
            }
            // NSSpeechSynthesizer: settings stay until changed, so all are
            // set each time.
            None => {
                // SAFETY: `setVoice:` takes an NSString or nil and gives a
                // BOOL; it also puts the speed and pitch back to the voice's
                // own. `setRate:` and `setVolume:` take a float,
                // `setObject:forProperty:error:` an object, an NSString, and
                // where to put an error or nothing, and `startSpeakingString:`
                // an NSString; both of these give a BOOL.
                unsafe {
                    let _: Bool = msg_send![speaker, setVoice: voice.as_deref()];
                    if let Some(speed) = with.speed {
                        let _: () = msg_send![speaker, setRate: speed as f32];
                    }
                    if let Some(pitch) = with.pitch {
                        let pitch = NSNumber::new_f64(pitch);
                        let _: Bool = msg_send![
                            speaker,
                            setObject: &*pitch,
                            forProperty: &*NSString::from_str("pbas"),
                            error: std::ptr::null_mut::<*mut AnyObject>()
                        ];
                    }
                    let _: () = msg_send![speaker, setVolume: volume.unwrap_or(1.0)];
                    let started: Bool = msg_send![speaker, startSpeakingString: &*text];
                    started.as_bool()
                }
            }
        }
    }

    /// AVSpeechSynthesizer says it is speaking only once it has started, some
    /// 15 ms later. A script that asks `isSpeaking()` right after `speak`
    /// must hear true, so wait for that; if it never starts, the next way to
    /// speak gets its turn.
    fn has_started(&self) -> bool {
        let asked = Instant::now();
        while !self.says_it_speaks() {
            if asked.elapsed() > Duration::from_secs(1) {
                self.stop();
                return false;
            }
            thread::sleep(Duration::from_millis(2));
        }
        true
    }

    fn stop(&self) {
        self.saying.set(false);
        let speaker = self.synthesizer.borrow();
        // SAFETY: `stopSpeakingAtBoundary:` takes an NSInteger, 0 being "at
        // once", and gives a BOOL; `stopSpeaking` takes and gives nothing.
        unsafe {
            match self.api {
                Api::AvSpeech => {
                    let _: Bool = msg_send![&**speaker, stopSpeakingAtBoundary: 0isize];
                }
                Api::NsSpeech => {
                    let _: () = msg_send![&**speaker, stopSpeaking];
                }
            }
        }
    }

    /// NSSpeechSynthesizer can say no for a moment while it speaks (seen on
    /// macOS 26, 2026-12-27), which would end a script's `wait until not
    /// isSpeaking()` early. So the end counts once it has said no for a
    /// tenth of a second, and stays the end until the next text.
    fn is_speaking(&self) -> bool {
        if !self.saying.get() {
            return false;
        }
        let asked = Instant::now();
        while asked.elapsed() < Duration::from_millis(100) {
            if self.says_it_speaks() {
                return true;
            }
            thread::sleep(Duration::from_millis(5));
        }
        self.saying.set(false);
        false
    }

    fn says_it_speaks(&self) -> bool {
        // SAFETY: both classes have `isSpeaking`, which gives a BOOL.
        unsafe { msg_send![&**self.synthesizer.borrow(), isSpeaking] }
    }
}

fn av_voice(voice: &AnyObject) -> Voice {
    // SAFETY: `name`, `language`, and `identifier` give NSStrings (10.14).
    // `gender`, an NSInteger, came with 10.15, so it is asked for first.
    unsafe {
        let text =
            |found: Option<Retained<NSString>>| found.map(|t| t.to_string()).unwrap_or_default();
        let knows: Bool = msg_send![voice, respondsToSelector: sel!(gender)];
        let gender: isize = if knows.as_bool() {
            msg_send![voice, gender]
        } else {
            0
        };
        Voice {
            name: text(msg_send![voice, name]),
            gender: ["", "male", "female"]
                .get(gender as usize)
                .copied()
                .unwrap_or(""),
            language: text(msg_send![voice, language]),
            id: text(msg_send![voice, identifier]),
        }
    }
}

/// The slowest AVSpeechSynthesizer speaks, in words a minute; the older API
/// goes slower.
pub const AV_SLOWEST: f64 = 119.0;

/// AVSpeechSynthesizer's rate, 0 to 1, for a speed in words a minute, where
/// 175 is a voice's usual speed. Its scale isn't even, so this goes by how
/// long a text took at each rate (measured on macOS 15, 2026-12-26).
fn av_rate(speed: f64) -> f32 {
    const MEASURED: [(f64, f64); 8] = [
        (0.68, 0.1),
        (0.72, 0.2),
        (0.84, 0.3),
        (0.92, 0.4),
        (1.0, 0.5),
        (1.28, 0.55),
        (1.54, 0.6),
        (2.04, 0.7),
    ];
    let times = (speed / 175.0).clamp(MEASURED[0].0, MEASURED[7].0);
    let above = MEASURED.windows(2).find(|w| times <= w[1].0);
    let rate = above.map_or(0.7, |w| {
        let ((t0, r0), (t1, r1)) = (w[0], w[1]);
        r0 + (r1 - r0) * (times - t0) / (t1 - t0)
    });
    rate as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tts_5_the_usual_speed_is_the_usual_rate() {
        assert_eq!(av_rate(175.0), 0.5);
        assert_eq!(av_rate(1.0), 0.1);
        assert!(av_rate(300.0) > 0.6 && av_rate(300.0) <= 0.7);
    }

    /// Both APIs, at volume 0: they find voices, speak, end, and stop. A
    /// machine without voices, as a test server may be, has neither.
    #[test]
    fn tts_5_both_apis_speak_silently() {
        for api in [Api::AvSpeech, Api::NsSpeech] {
            let Some(apple) = Apple::with(api) else {
                eprintln!("{api:?} has no voices here");
                continue;
            };
            let voices = apple.voices();
            assert!(
                voices
                    .iter()
                    .all(|v| !v.name.is_empty() && !v.id.is_empty()),
                "{api:?}"
            );
            assert!(voices.iter().any(|v| v.gender == "female"), "{api:?}");
            let mut with = Settings {
                voice: voices
                    .iter()
                    .find(|v| v.language.starts_with("en"))
                    .cloned(),
                speed: Some(250.0),
                pitch: Some(66.0),
                volume: Some(0.0),
            };
            let wait = |until: bool| {
                let start = Instant::now();
                while apple.is_speaking() != until && start.elapsed() < Duration::from_secs(10) {
                    thread::sleep(Duration::from_millis(10));
                }
                assert_eq!(apple.is_speaking(), until, "{api:?}");
            };
            assert!(apple.speak("One.", &with), "{api:?}");
            assert!(apple.is_speaking(), "{api:?}");
            wait(false);
            with.voice = None;
            assert!(apple.speak("One two three four five six seven eight.", &with));
            wait(true);
            // Another before the first has ended, then stopped.
            assert!(apple.speak("Two three four five six seven eight nine.", &with));
            wait(true);
            apple.stop();
            wait(false);
        }
    }
}
