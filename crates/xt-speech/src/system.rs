//! Speaking through the system's own programs, one at a time and in the
//! background, so the script goes on:
//!
//! - macOS: `say`, with every voice in System Settings.
//! - Windows: the .NET speech classes, through PowerShell.
//! - Linux and FreeBSD: `spd-say` (Speech Dispatcher), which speaks with
//!   whichever engine and voice the person set up, so better voices than
//!   eSpeak's work here without our knowing them; else `espeak-ng` or
//!   `espeak`.
//!
//! The text goes in through standard input and the settings as separate
//! arguments or variables, never inside a command line a shell reads, so
//! nothing in them can run.

use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::thread;

use xt_core::foreign::{self, ForeignCall};
use xt_core::{Value, XtError};

/// What can speak here.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Engine {
    Say,
    Windows,
    Dispatcher,
    Espeak(&'static str),
}

/// A voice: its name, and `male`, `female`, `neuter`, or empty if unknown.
#[derive(Debug, Clone, PartialEq)]
struct Voice {
    name: String,
    gender: &'static str,
}

/// How to speak; `None` is the system's own setting (TTS-3).
#[derive(Debug, Clone, Default)]
struct Settings {
    voice: Option<String>,
    /// `male` or `female`, where the engine can choose by that alone.
    gender: &'static str,
    /// Words a minute.
    speed: Option<f64>,
    /// 30 to 127, 60 being middle C, as OpenXTalk has it.
    pitch: Option<f64>,
    /// 0 to 100.
    volume: Option<f64>,
}

/// The speech of one program.
#[derive(Default)]
pub struct Speech {
    engine: Option<Engine>,
    voices: Option<Vec<Voice>>,
    settings: Settings,
    speaking: Option<Child>,
}

impl Speech {
    /// Answer a call that came as text (FGN-4).
    pub fn call_by_wire(&mut self, name: &str, args: &str) -> Result<String, XtError> {
        let known = crate::FUNCTIONS.iter().find(|f| f.name == name);
        let known = known.ok_or_else(|| not_ours(name))?;
        let call = ForeignCall {
            library: crate::LIBRARY,
            name: known.name,
            args: foreign::from_wire(args)?,
        };
        Ok(foreign::answer_to_wire(&self.call(&call)))
    }

    /// Answer a call. Where nothing can speak, a command's result says so.
    pub fn call(&mut self, call: &ForeignCall) -> Result<Value, XtError> {
        let text = |n: usize| call.args.get(n).map(|v| v.text()).unwrap_or_default();
        let number = |low: f64, high: f64| {
            let given = text(0).trim().parse::<f64>().ok().filter(|n| n.is_finite());
            given.map(|n| n.clamp(low, high)).ok_or_else(|| {
                XtError::new(format!("{}: \"{}\" is not a number", call.name, text(0)))
            })
        };
        match call.name {
            "isSpeaking" => {
                return Ok(Value::from(if self.is_speaking() {
                    "true"
                } else {
                    "false"
                }))
            }
            "getSpeechVolume" => {
                let volume = self.settings.volume.unwrap_or(100.0);
                return Ok(Value::from(volume.round().to_string()));
            }
            "stopSpeech" | "unloadSpeech" => {
                self.stop();
                return Ok(Value::default());
            }
            _ => {}
        }
        let Some(engine) = self.engine() else {
            return Ok(Value::from(match call.name {
                "speechVoices" => "",
                _ => NO_SPEECH,
            }));
        };
        match call.name {
            "speechVoices" => {
                let wanted = text(0).trim().to_lowercase();
                let voices = self.voices(engine).iter();
                let names = voices.filter(|v| wanted.is_empty() || v.gender == wanted);
                let names: Vec<&str> = names.map(|v| v.name.as_str()).collect();
                return Ok(Value::from(names.join("\n")));
            }
            // An unknown name goes back to the system's voice, as OpenXTalk
            // says it does.
            "setSpeechVoice" => {
                self.stop();
                self.settings.voice = self.find_voice(engine, text(0));
            }
            "setSpeechSpeed" => self.settings.speed = Some(number(1.0, 300.0)?),
            "setSpeechPitch" => self.settings.pitch = Some(number(30.0, 127.0)?),
            "setSpeechVolume" => self.settings.volume = Some(number(0.0, 100.0)?),
            "speak" => {
                let mut settings = self.settings.clone();
                if !text(1).trim().is_empty() {
                    settings.voice = self.find_voice(engine, text(1));
                }
                settings.gender = match text(2).trim().to_lowercase().as_str() {
                    "male" => "male",
                    "female" => "female",
                    _ => "",
                };
                if !settings.gender.is_empty() {
                    let all = self.voices(engine);
                    let one = all.iter().find(|v| v.gender == settings.gender);
                    settings.voice = one.map(|v| v.name.clone());
                }
                self.stop();
                if !text(0).trim().is_empty() {
                    if let Err(problem) = self.speak(engine, text(0), &settings) {
                        return Ok(Value::from(format!("Can't speak: {problem}")));
                    }
                }
            }
            name => return Err(not_ours(name)),
        }
        Ok(Value::default())
    }

    fn engine(&mut self) -> Option<Engine> {
        if self.engine.is_none() {
            self.engine = find_engine();
        }
        self.engine
    }

    fn voices(&mut self, engine: Engine) -> &[Voice] {
        self.voices.get_or_insert_with(|| list_voices(engine))
    }

    fn find_voice(&mut self, engine: Engine, name: &str) -> Option<String> {
        let name = name.trim();
        let voices = self.voices(engine);
        let found = voices.iter().find(|v| v.name.eq_ignore_ascii_case(name));
        // `Eddy` for `Eddy (English (US))`.
        let found = found.or_else(|| {
            let start = format!("{} (", name.to_lowercase());
            voices
                .iter()
                .find(|v| v.name.to_lowercase().starts_with(&start))
        });
        found.map(|v| v.name.clone())
    }

    fn speak(&mut self, engine: Engine, text: &str, with: &Settings) -> std::io::Result<()> {
        let mut command = command(engine, with);
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let text = format!("{}{text}\n", prefix(engine, with));
        if let Some(mut input) = child.stdin.take() {
            // On its own thread: a long text waits for the voice to read it.
            thread::spawn(move || {
                let _ = input.write_all(text.as_bytes());
            });
        }
        self.speaking = Some(child);
        Ok(())
    }

    fn is_speaking(&mut self) -> bool {
        let child = self.speaking.as_mut();
        child.is_some_and(|c| matches!(c.try_wait(), Ok(None)))
    }

    fn stop(&mut self) {
        let was = self.is_speaking();
        if let Some(mut child) = self.speaking.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        // The speaking is Speech Dispatcher's own, so it must be told too.
        if was && self.engine == Some(Engine::Dispatcher) {
            let _ = quiet("spd-say").arg("--cancel").status();
        }
    }
}

// There is no `Drop`: `xt run hello.xt` ends right after its `speak`, and the
// system's program finishes the sentence by itself.

const NO_SPEECH: &str = if cfg!(any(windows, target_os = "macos")) {
    "Text to speech isn't available on this computer"
} else {
    "Text to speech isn't available on this computer: it needs Speech Dispatcher (spd-say) or eSpeak NG"
};

fn not_ours(name: &str) -> XtError {
    XtError::new(format!("{name} isn't a speech function"))
}

fn quiet(program: &str) -> Command {
    let mut command = Command::new(program);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: no console flashes up in the native app.
        command.creation_flags(0x0800_0000);
    }
    command
}

fn find_engine() -> Option<Engine> {
    if cfg!(target_os = "macos") {
        return Some(Engine::Say);
    }
    if cfg!(windows) {
        return Some(Engine::Windows);
    }
    let runs = |program: &str| {
        quiet(program)
            .arg("--version")
            .status()
            .is_ok_and(|s| s.success())
    };
    if runs("spd-say") {
        return Some(Engine::Dispatcher);
    }
    let espeak = ["espeak-ng", "espeak"].into_iter().find(|p| runs(p));
    espeak.map(Engine::Espeak)
}

/// What the .NET classes need said; the settings come as variables.
const WINDOWS_SPEAK: &str = "\
Add-Type -AssemblyName System.Speech
[Console]::InputEncoding = New-Object System.Text.UTF8Encoding $false
$s = New-Object System.Speech.Synthesis.SpeechSynthesizer
if ($env:XT_VOICE) { $s.SelectVoice($env:XT_VOICE) }
if ($env:XT_RATE) { $s.Rate = [int]$env:XT_RATE }
if ($env:XT_VOLUME) { $s.Volume = [int]$env:XT_VOLUME }
$t = [Console]::In.ReadToEnd()
if ($env:XT_PITCH) {
  $x = [Security.SecurityElement]::Escape($t)
  $l = $s.Voice.Culture.Name
  $s.SpeakSsml(\"<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='$l'><prosody pitch='$env:XT_PITCH'>$x</prosody></speak>\")
} else { $s.Speak($t) }";

const WINDOWS_VOICES: &str = "\
Add-Type -AssemblyName System.Speech
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false
(New-Object System.Speech.Synthesis.SpeechSynthesizer).GetInstalledVoices() |
  Where-Object { $_.Enabled } |
  ForEach-Object { $_.VoiceInfo.Name + \"`t\" + $_.VoiceInfo.Gender }";

fn powershell(script: &str) -> Command {
    let mut command = quiet("powershell");
    command.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    command
}

/// The program that speaks what it reads from its input.
fn command(engine: Engine, with: &Settings) -> Command {
    // Half as high to twice as high, from OpenXTalk's scale.
    let octaves = with.pitch.map(|p| ((p - 60.0) / 24.0).clamp(-1.0, 1.0));
    match engine {
        Engine::Say => {
            let mut c = quiet("say");
            if let Some(voice) = &with.voice {
                c.args(["-v", voice]);
            }
            if let Some(speed) = with.speed {
                c.args(["-r", &format!("{speed:.0}")]);
            }
            c.args(["-f", "-"]);
            c
        }
        Engine::Windows => {
            let mut c = powershell(WINDOWS_SPEAK);
            for name in ["XT_VOICE", "XT_RATE", "XT_VOLUME", "XT_PITCH"] {
                c.env_remove(name);
            }
            if let Some(voice) = &with.voice {
                c.env("XT_VOICE", voice);
            }
            if let Some(speed) = with.speed {
                // -10 to 10, a third as fast to three times as fast.
                let rate = 10.0 * (speed / 180.0).ln() / 3f64.ln();
                c.env("XT_RATE", format!("{:.0}", rate.clamp(-10.0, 10.0)));
            }
            if let Some(volume) = with.volume {
                c.env("XT_VOLUME", format!("{volume:.0}"));
            }
            if let Some(octaves) = octaves {
                c.env(
                    "XT_PITCH",
                    format!("{:+.0}%", (octaves.exp2() - 1.0) * 100.0),
                );
            }
            c
        }
        Engine::Dispatcher => {
            let mut c = quiet("spd-say");
            // It ends when the speaking does, and reads its input.
            c.args(["--wait", "--pipe-mode"]);
            if let Some(voice) = &with.voice {
                c.args(["--synthesis-voice", voice]);
            } else if !with.gender.is_empty() {
                c.args(["--voice-type", &format!("{}1", with.gender)]);
            }
            if let Some(speed) = with.speed {
                let rate = 100.0 * (speed / 180.0).ln() / 3f64.ln();
                c.args(["--rate", &format!("{:.0}", rate.clamp(-100.0, 100.0))]);
            }
            if let Some(octaves) = octaves {
                c.args(["--pitch", &format!("{:.0}", octaves * 100.0)]);
            }
            if let Some(volume) = with.volume {
                c.args(["--volume", &format!("{:.0}", volume * 2.0 - 100.0)]);
            }
            c
        }
        Engine::Espeak(program) => {
            let mut c = quiet(program);
            c.arg("--stdin");
            if let Some(voice) = &with.voice {
                c.args(["-v", voice]);
            } else if with.gender == "female" {
                c.args(["-v", "+f2"]);
            }
            if let Some(speed) = with.speed {
                c.args(["-s", &format!("{speed:.0}")]);
            }
            if let Some(octaves) = octaves {
                c.args(["-p", &format!("{:.0}", 50.0 + octaves * 49.0)]);
            }
            if let Some(volume) = with.volume {
                c.args(["-a", &format!("{volume:.0}")]);
            }
            c
        }
    }
}

/// `say` takes the pitch and the volume as commands in the text.
fn prefix(engine: Engine, with: &Settings) -> String {
    let mut text = String::new();
    if engine == Engine::Say {
        if let Some(pitch) = with.pitch {
            text += &format!("[[pbas {pitch:.0}]]");
        }
        if let Some(volume) = with.volume {
            text += &format!("[[volm {:.2}]]", volume / 100.0);
        }
    }
    text
}

fn list_voices(engine: Engine) -> Vec<Voice> {
    let (mut command, read): (Command, fn(&str) -> Option<Voice>) = match engine {
        Engine::Say => {
            let mut c = quiet("say");
            c.args(["-v", "?"]);
            (c, say_voice)
        }
        Engine::Windows => (powershell(WINDOWS_VOICES), windows_voice),
        Engine::Dispatcher => {
            let mut c = quiet("spd-say");
            c.arg("--list-synthesis-voices");
            (c, dispatcher_voice)
        }
        Engine::Espeak(program) => {
            let mut c = quiet(program);
            c.arg("--voices");
            (c, espeak_voice)
        }
    };
    let Ok(output) = command.stdout(Stdio::piped()).output() else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut voices: Vec<Voice> = Vec::new();
    for voice in text.lines().filter_map(read) {
        if !voices.contains(&voice) {
            voices.push(voice);
        }
    }
    voices
}

/// `Albert              en_US    # Hello! My name is Albert.`: the name may
/// have spaces, so the language before the `#` ends it.
fn say_voice(line: &str) -> Option<Voice> {
    let (start, _) = line.split_once('#')?;
    let (name, _) = start.trim_end().rsplit_once(char::is_whitespace)?;
    let name = name.trim().to_string();
    let gender = mac_gender(&name);
    (!name.is_empty()).then_some(Voice { name, gender })
}

/// `say` doesn't tell a voice's gender. These are the English voices people
/// know; others are listed only when no gender is asked for.
fn mac_gender(name: &str) -> &'static str {
    let first = name.split(" (").next().unwrap_or(name);
    match first {
        "Samantha" | "Victoria" | "Karen" | "Moira" | "Tessa" | "Kathy" | "Vicki" | "Allison"
        | "Ava" | "Susan" | "Fiona" | "Kate" | "Serena" | "Flo" | "Sandy" | "Shelley"
        | "Grandma" | "Agnes" | "Princess" => "female",
        "Alex" | "Daniel" | "Fred" | "Tom" | "Bruce" | "Ralph" | "Junior" | "Oliver" | "Lee"
        | "Rishi" | "Eddy" | "Reed" | "Rocko" | "Grandpa" | "Albert" | "Aaron" => "male",
        "Zarvox" | "Trinoids" | "Whisper" | "Bells" | "Boing" | "Bubbles" | "Cellos" | "Organ"
        | "Wobble" | "Jester" | "Bahh" | "Superstar" | "Bad News" | "Good News" => "neuter",
        _ => "",
    }
}

/// `Microsoft Zira Desktop`, a tab, `Female`.
fn windows_voice(line: &str) -> Option<Voice> {
    let (name, gender) = line.trim().split_once('\t')?;
    Some(Voice {
        name: name.to_string(),
        gender: match gender {
            "Female" => "female",
            "Male" => "male",
            "Neutral" => "neuter",
            _ => "",
        },
    })
}

/// Columns of name, language, and variant, the first line being titles.
fn dispatcher_voice(line: &str) -> Option<Voice> {
    let mut columns = line.split_whitespace().rev();
    let (_, language) = (columns.next()?, columns.next()?);
    let end = line.rfind(&format!(" {language} "))?;
    let name = line[..end].trim();
    (!name.is_empty() && name != "NAME").then(|| Voice {
        name: name.to_string(),
        gender: "",
    })
}

/// ` 5  en-gb  --/M  English_(Great_Britain)  gmw/en`: number, language,
/// age and gender, name.
fn espeak_voice(line: &str) -> Option<Voice> {
    let columns: Vec<&str> = line.split_whitespace().collect();
    let (_, gender) = columns.get(2)?.split_once('/')?;
    columns[0].parse::<u32>().ok()?;
    Some(Voice {
        name: columns.get(3)?.to_string(),
        gender: match gender {
            "M" => "male",
            "F" => "female",
            _ => "",
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(engine: Engine, with: &Settings) -> String {
        let command = command(engine, with);
        let args: Vec<_> = command.get_args().map(|a| a.to_string_lossy()).collect();
        args.join(" ")
    }

    #[test]
    fn tts_2_reading_the_systems_lists_of_voices() {
        let voice = |v: Option<Voice>| v.map(|v| format!("{}/{}", v.name, v.gender));
        let is = |v: Option<Voice>, want: &str| assert_eq!(voice(v).as_deref(), Some(want));
        is(
            say_voice("Bad News            en_US    # Hello! My name is Bad News."),
            "Bad News/neuter",
        );
        is(
            say_voice("Eddy (English (US)) en_US    # Hello! My name is Eddy."),
            "Eddy (English (US))/male",
        );
        is(
            say_voice("Amélie              fr_CA    # Bonjour!"),
            "Amélie/",
        );
        assert_eq!(say_voice("nothing here"), None);
        is(
            windows_voice("Microsoft Zira Desktop\tFemale\r"),
            "Microsoft Zira Desktop/female",
        );
        is(
            dispatcher_voice("English (America)+Andy   en-us   Andy"),
            "English (America)+Andy/",
        );
        assert_eq!(dispatcher_voice("NAME   LANGUAGE   VARIANT"), None);
        is(
            espeak_voice(" 5  en-gb          --/M      English_(Great_Britain) gmw/en"),
            "English_(Great_Britain)/male",
        );
        assert_eq!(
            espeak_voice("Pty Language       Age/Gender VoiceName File"),
            None
        );
    }

    #[test]
    fn tts_3_settings_for_each_system() {
        let with = Settings {
            voice: Some("Al".into()),
            gender: "",
            speed: Some(180.0),
            pitch: Some(72.0),
            volume: Some(50.0),
        };
        assert_eq!(arguments(Engine::Say, &with), "-v Al -r 180 -f -");
        assert_eq!(prefix(Engine::Say, &with), "[[pbas 72]][[volm 0.50]]");
        assert_eq!(
            arguments(Engine::Dispatcher, &with),
            "--wait --pipe-mode --synthesis-voice Al --rate 0 --pitch 50 --volume 0"
        );
        assert_eq!(
            arguments(Engine::Espeak("espeak-ng"), &with),
            "--stdin -v Al -s 180 -p 74 -a 50"
        );
        let windows = command(Engine::Windows, &with);
        let set = |name: &str| {
            let mut all = windows.get_envs();
            all.find(|(n, _)| *n == name)
                .and_then(|(_, v)| v)
                .map(|v| v.to_string_lossy().into_owned())
        };
        assert_eq!(set("XT_VOICE").as_deref(), Some("Al"));
        assert_eq!(set("XT_RATE").as_deref(), Some("0"));
        assert_eq!(set("XT_PITCH").as_deref(), Some("+41%"));
        // Nothing set: the system's own settings.
        assert_eq!(arguments(Engine::Say, &Settings::default()), "-f -");
        assert_eq!(prefix(Engine::Say, &Settings::default()), "");
    }

    /// On a real Mac, without a sound: the volume is 0.
    #[cfg(target_os = "macos")]
    #[test]
    fn tts_1_speaking_on_a_mac_silently() {
        let mut speech = Speech::default();
        let mut call = |name: &'static str, args: &[&str]| {
            let args = args.iter().map(|a| Value::from(*a)).collect();
            let call = ForeignCall {
                library: crate::LIBRARY,
                name,
                args,
            };
            speech.call(&call).unwrap().text().to_string()
        };
        assert!(call("speechVoices", &[]).lines().count() > 1);
        assert_eq!(call("getSpeechVolume", &[]), "100");
        assert_eq!(call("setSpeechVolume", &["0"]), "");
        assert_eq!(call("getSpeechVolume", &[]), "0");
        assert_eq!(call("isSpeaking", &[]), "false");
        assert_eq!(
            call(
                "speak",
                &["-v is not an option. One, two, three, four, five, six."]
            ),
            ""
        );
        assert_eq!(call("isSpeaking", &[]), "true");
        assert_eq!(call("stopSpeech", &[]), "");
        assert_eq!(call("isSpeaking", &[]), "false");
    }
}
