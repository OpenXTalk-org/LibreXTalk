//! Recording by a program the system has (REC-6): ALSA's `arecord`, then
//! PulseAudio's `parecord`, then PipeWire's `pw-record`.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::system::How;

/// How each program is told. `None` for the input is the system's own.
pub(crate) fn arguments(program: &str, how: &How) -> Vec<String> {
    let (rate, channels) = (how.rate.to_string(), how.channels.to_string());
    let device = how.device();
    let mut out: Vec<String> = match program {
        "arecord" => {
            let format = if how.bits == 8 { "U8" } else { "S16_LE" };
            [
                "-q", "-t", "wav", "-f", format, "-r", &rate, "-c", &channels,
            ]
            .map(String::from)
            .to_vec()
        }
        "parecord" => vec![
            "--file-format=wav".into(),
            format!("--format={}", if how.bits == 8 { "u8" } else { "s16le" }),
            format!("--rate={rate}"),
            format!("--channels={channels}"),
        ],
        _ => vec![
            format!("--format={}", if how.bits == 8 { "u8" } else { "s16" }),
            format!("--rate={rate}"),
            format!("--channels={channels}"),
        ],
    };
    if let Some(device) = device {
        match program {
            "arecord" => out.extend(["-D".into(), device.into()]),
            "parecord" => out.push(format!("--device={device}")),
            _ => out.push(format!("--target={device}")),
        }
    }
    out
}

pub(crate) struct Program {
    child: Child,
    file: PathBuf,
    bits: u16,
}

impl Program {
    /// The first program that is there and goes on running.
    pub fn start(how: &How, file: &Path) -> Result<Program, String> {
        let mut problem = "No sound recorder was found on this computer".to_string();
        for program in ["arecord", "parecord", "pw-record"] {
            let started = Command::new(program)
                .args(arguments(program, how))
                .arg(file)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn();
            let Ok(mut child) = started else { continue };
            // With no microphone it ends at once, and says why.
            let until = Instant::now() + Duration::from_millis(250);
            loop {
                match child.try_wait() {
                    Ok(None) if Instant::now() < until => thread::sleep(Duration::from_millis(10)),
                    Ok(None) => {
                        // Nobody reads what it says from here on.
                        drop(child.stderr.take());
                        return Ok(Program {
                            child,
                            file: file.to_path_buf(),
                            bits: how.bits,
                        });
                    }
                    _ => break,
                }
            }
            let mut said = String::new();
            if let Some(mut errors) = child.stderr.take() {
                let _ = errors.read_to_string(&mut said);
            }
            let said = said.lines().next().unwrap_or("it ended at once");
            problem = format!("{program} can't record: {said}");
        }
        Err(problem)
    }

    /// Asked to end, so it writes what it still holds; made to if it won't.
    pub fn stop(&mut self) {
        let pid = self.child.id().to_string();
        let asked = Command::new("kill").args(["-INT", &pid]).status();
        let until = Instant::now() + Duration::from_secs(2);
        while asked.is_ok() && Instant::now() < until {
            if !matches!(self.child.try_wait(), Ok(None)) {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// How loud the newest part of the file is.
    pub fn loudness(&self) -> u32 {
        let newest = || -> std::io::Result<Vec<u8>> {
            let mut file = File::open(&self.file)?;
            // A multiple of every sample's size, after the 44-byte header.
            let end = file.metadata()?.len().saturating_sub(44) / 4 * 4;
            file.seek(SeekFrom::Start(44 + end.saturating_sub(4096)))?;
            let mut bytes = Vec::new();
            file.take(4096).read_to_end(&mut bytes)?;
            Ok(bytes)
        };
        peak(&newest().unwrap_or_default(), self.bits)
    }
}

/// The loudest sample, 0 to 100.
pub(crate) fn peak(sound: &[u8], bits: u16) -> u32 {
    let loudest = if bits == 8 {
        // Silence is 128.
        sound.iter().map(|b| u32::from(b.abs_diff(128)) * 256).max()
    } else {
        let samples = sound.as_chunks::<2>().0.iter();
        samples
            .map(|s| u32::from(i16::from_le_bytes(*s).unsigned_abs()))
            .max()
    };
    loudest.unwrap_or(0) * 100 / 32768
}
