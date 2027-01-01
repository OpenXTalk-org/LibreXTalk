//! Apple's recorder (REC-6): `AVAudioRecorder`, macOS 10.7 and later.
//!
//! The framework is loaded while the program runs, not linked, as in
//! xt-speech: a program that never records never loads it.
//!
//! This is the crate's one file with `unsafe` (maintainer, 2026-12-26: allowed
//! in small modules that talk to the system). Each block says why its calls
//! are right; in debug builds `objc2` checks the types as well.
//!
//! The recorder lives on a thread of its own and never leaves it, so it need
//! not be safe to share; the rest of the program sends it requests.

use std::path::Path;
use std::ptr::null_mut;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

use block2::RcBlock;
use objc2::rc::{autoreleasepool, Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2::{msg_send, sel};
use objc2_foundation::{NSBundle, NSDictionary, NSError, NSNumber, NSString, NSURL};

use crate::system::How;

/// REC-4: what the result says when the person, or the system, said no.
pub(crate) const REFUSED: &str =
    "The microphone isn't allowed: see System Settings, Privacy & Security, Microphone";

enum Request {
    Loudness(Sender<u32>),
    Stop(Sender<()>),
}

pub(crate) struct Apple {
    requests: Sender<Request>,
}

impl Apple {
    /// Ask for the microphone, and begin. It waits for the person's answer.
    pub fn start(how: &How, file: &Path) -> Result<Apple, String> {
        let (requests, incoming) = channel();
        let (ready, started) = channel();
        let (how, file) = (how.clone(), file.to_path_buf());
        thread::Builder::new()
            .name("recording".into())
            .spawn(move || serve(&how, &file, &incoming, &ready))
            .map_err(|e| format!("can't record: {e}"))?;
        let started = started.recv().map_err(|_| "can't record".to_string())?;
        started.map(|()| Apple { requests })
    }

    fn ask<T: Default>(&self, request: impl FnOnce(Sender<T>) -> Request) -> T {
        let (answer, answered) = channel();
        let _ = self.requests.send(request(answer));
        answered.recv().unwrap_or_default()
    }

    pub fn loudness(&self) -> u32 {
        self.ask(Request::Loudness)
    }

    /// The file is whole when this returns. A second time does nothing.
    pub fn stop(&self) {
        self.ask(Request::Stop)
    }
}

fn serve(how: &How, file: &Path, incoming: &Receiver<Request>, ready: &Sender<Result<(), String>>) {
    let recorder = match autoreleasepool(|_| begin(how, file)) {
        Ok(recorder) => recorder,
        Err(problem) => {
            let _ = ready.send(Err(problem));
            return;
        }
    };
    let _ = ready.send(Ok(()));
    for request in incoming {
        // SAFETY: AVAudioRecorder's `updateMeters` and `stop` take and give
        // nothing; `peakPowerForChannel:` takes an NSUInteger, 0 for the
        // first channel, which there always is, and gives a float.
        autoreleasepool(|_| unsafe {
            match request {
                Request::Loudness(answer) => {
                    let _: () = msg_send![&recorder, updateMeters];
                    let decibels: f32 = msg_send![&recorder, peakPowerForChannel: 0usize];
                    let _ = answer.send(from_decibels(decibels));
                }
                Request::Stop(answer) => {
                    let _: () = msg_send![&recorder, stop];
                    let _ = answer.send(());
                }
            }
        });
    }
}

/// 0 is the loudest there is, and silence is about -160. As part of the
/// loudest sample, as for the programs (REC-5).
fn from_decibels(decibels: f32) -> u32 {
    (10f32.powf(decibels / 20.0) * 100.0)
        .clamp(0.0, 100.0)
        .round() as u32
}

/// A class of AVFoundation, which is loaded first.
fn class(name: &std::ffi::CStr) -> Result<&'static AnyClass, String> {
    let path = "/System/Library/Frameworks/AVFoundation.framework";
    let missing = || "can't record: this Mac has no AVFoundation".to_string();
    let bundle = NSBundle::bundleWithPath(&NSString::from_str(path)).ok_or_else(missing)?;
    // SAFETY: loading one of the system's own frameworks runs only Apple's
    // code; `load` takes nothing and gives a BOOL.
    let loaded: bool = unsafe { msg_send![&bundle, load] };
    AnyClass::get(name).filter(|_| loaded).ok_or_else(missing)
}

/// REC-4: what the person said, asking them the first time. An app needs
/// NSMicrophoneUsageDescription in its Info.plist, or macOS ends it here.
fn allowed() -> Result<bool, String> {
    let device = class(c"AVCaptureDevice")?;
    // Before macOS 10.14 there was nothing to ask.
    if !device
        .metaclass()
        .responds_to(sel!(authorizationStatusForMediaType:))
    {
        return Ok(true);
    }
    // AVMediaTypeAudio is the text "soun".
    let sound = NSString::from_str("soun");
    // SAFETY: a class method that takes an NSString and gives an NSInteger.
    let status: isize = unsafe { msg_send![device, authorizationStatusForMediaType: &*sound] };
    match status {
        3 => return Ok(true),
        // 1: the Mac's settings don't let anyone; 2: the person said no.
        1 | 2 => return Ok(false),
        _ => {}
    }
    let (answer, answered) = channel();
    let heard = RcBlock::new(move |yes: Bool| {
        let _ = answer.send(yes.as_bool());
    });
    // SAFETY: takes an NSString and a block that takes a BOOL. The system
    // copies the block, and calls it once, on a thread of its own; it holds
    // only a Sender, which may be used on any one thread.
    let _: () = unsafe {
        msg_send![device, requestAccessForMediaType: &*sound, completionHandler: &*heard]
    };
    Ok(answered.recv().unwrap_or(false))
}

fn begin(how: &How, file: &Path) -> Result<Retained<AnyObject>, String> {
    let recorder = class(c"AVAudioRecorder")?;
    if !allowed()? {
        return Err(REFUSED.into());
    }
    let url = NSURL::fileURLWithPath(&NSString::from_str(&file.to_string_lossy()));
    // The constants' values are their own names. Plain samples ("lpcm"),
    // as WAV files have them: whole numbers, the small end first.
    let settings = [
        (
            "AVFormatIDKey",
            NSNumber::new_u32(u32::from_be_bytes(*b"lpcm")),
        ),
        ("AVSampleRateKey", NSNumber::new_f64(how.rate.into())),
        (
            "AVNumberOfChannelsKey",
            NSNumber::new_u32(how.channels.into()),
        ),
        ("AVLinearPCMBitDepthKey", NSNumber::new_u32(how.bits.into())),
        ("AVLinearPCMIsFloatKey", NSNumber::new_bool(false)),
        ("AVLinearPCMIsBigEndianKey", NSNumber::new_bool(false)),
    ];
    let keys = settings.each_ref().map(|(k, _)| NSString::from_str(k));
    let values = settings.each_ref().map(|(_, v)| &**v);
    let settings: Retained<NSDictionary<NSString, NSNumber>> =
        NSDictionary::from_slices(&keys.each_ref().map(|k| &**k), &values);
    let mut error: *mut NSError = null_mut();
    // SAFETY: `initWithURL:settings:error:` takes an NSURL, an NSDictionary
    // with NSString keys, and where to put an NSError; it gives nil when it
    // fails, so an Option.
    let made: Option<Retained<AnyObject>> = unsafe {
        let new: Allocated<AnyObject> = msg_send![recorder, alloc];
        msg_send![new, initWithURL: &*url, settings: &*settings, error: &mut error]
    };
    let made = made.ok_or_else(|| {
        // SAFETY: nil, or an NSError that lives until the pool around us ends.
        let said = unsafe { error.as_ref() }.map(|e| e.localizedDescription().to_string());
        format!("can't record: {}", said.unwrap_or_default())
    })?;
    // SAFETY: `setMeteringEnabled:` takes a BOOL; `record` takes nothing and
    // gives a BOOL.
    let began: bool = unsafe {
        let _: () = msg_send![&made, setMeteringEnabled: true];
        msg_send![&made, record]
    };
    if !began {
        return Err("can't record: no microphone was found".into());
    }
    Ok(made)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rec_5_from_decibels() {
        assert_eq!(from_decibels(-160.0), 0);
        assert_eq!(from_decibels(-6.02), 50);
        assert_eq!(from_decibels(3.0), 100);
    }

    #[test]
    fn rec_6_this_mac_has_the_recorder() {
        // Nobody is asked for the microphone, and nothing is recorded.
        for name in [c"AVAudioRecorder", c"AVCaptureDevice"] {
            assert!(class(name).is_ok());
        }
    }
}
