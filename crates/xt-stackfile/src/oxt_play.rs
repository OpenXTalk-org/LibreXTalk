//! `play` with an instrument, a sound bank, or a channel (PLY-15) is ours
//! alone. A save in OpenXTalk's format says it as `playPMD`, the command of
//! the General Music library there (OXT-35). `playPMD` itself, and every
//! other line, stays as written.
//!
//! `playPMD` tells what it is given apart by its looks, and in turn: an
//! instrument (its number only when first), `tempo 90`, the notes, and a
//! bank's path, which must follow a named instrument, as a name sets the
//! bank back to the default.

use xt_core::{music_forms, MusicForm, Span};

/// What was changed, and what couldn't be said.
#[derive(Default)]
pub struct Changed {
    pub forms: usize,
    pub channels: usize,
    pub looping: usize,
    pub internal: usize,
    /// Scripts with such lines that can't be read.
    pub unread: usize,
}

impl Changed {
    /// For the save's notes.
    pub fn notes(&self) -> Vec<String> {
        let mut notes = Vec::new();
        let lines = |n: usize| format!("{n} line{}", if n == 1 { "" } else { "s" });
        if self.forms > 0 {
            notes.push(format!(
                "In OpenXTalk, music needs the General Music library: {} with play now say playPMD",
                lines(self.forms)
            ));
        }
        for (count, what) in [
            (self.channels, "\"on channel\""),
            (self.looping, "\"looping\""),
            (self.internal, "the \"internal\" sound bank"),
        ] {
            if count > 0 {
                notes.push(format!(
                    "playPMD has nothing for {what}, so it was left out of {}",
                    lines(count)
                ));
            }
        }
        if self.unread > 0 {
            notes.push(format!(
                "Scripts that don't compile keep their play lines as they are, which OpenXTalk doesn't know: {}",
                self.unread
            ));
        }
        notes
    }
}

/// The script as OpenXTalk understands it.
pub fn for_oxt(script: &str, changed: &mut Changed) -> String {
    let lower = script.to_lowercase();
    let ours = ["instrument", "soundbank", "channel"];
    if !lower.contains("play") || !ours.iter().any(|w| lower.contains(w)) {
        return script.to_string();
    }
    let Ok(forms) = music_forms(script, &[]) else {
        let ours = |line: &str| {
            line.trim_start().starts_with("play ")
                && ["with instrument", "from soundbank", "on channel"]
                    .iter()
                    .any(|w| line.contains(w))
        };
        changed.unread += usize::from(lower.lines().any(ours));
        return script.to_string();
    };
    // From the last back, so the places of those before stay right.
    let starts = line_starts(script);
    let mut out = script.to_string();
    for form in forms.iter().rev() {
        let (from, to) = place(script, &starts, form.whole);
        out.replace_range(from..to, &play_pmd(script, &starts, form, changed));
        changed.forms += 1;
    }
    out
}

fn play_pmd(script: &str, starts: &[usize], form: &MusicForm, changed: &mut Changed) -> String {
    let text = |span: Span| {
        let (from, to) = place(script, starts, span);
        &script[from..to]
    };
    let notes = text(form.notes);
    let mut given: Vec<String> = Vec::new();
    if let Some(instrument) = form.instrument.map(text) {
        given.push(match instrument {
            // The word is a voice here, but a variable there.
            word if word.eq_ignore_ascii_case("piano") => "\"piano\"".into(),
            // A number is known up to 127 there; the last has only a name.
            last if quoted(last).unwrap_or(last).trim() == "128" => "\"Gunshot\"".into(),
            other => other.to_string(),
        });
    }
    let number = |text: &str| text.trim().parse::<f64>().is_ok();
    match form.tempo.map(text) {
        Some(tempo) if number(tempo) => given.push(format!("\"tempo {tempo}\"")),
        Some(tempo) => given.push(format!("\"tempo\" && ({tempo})")),
        // First, a number alone would be an instrument.
        None if given.is_empty() && quoted(notes).is_some_and(number) => {
            given.push("\"tempo 120\"".into());
        }
        None => {}
    }
    given.push(match quoted(notes) {
        // Notes as short as `c` are found in the names of instruments, as
        // in `Music Box`. No name has two spaces, and notes may.
        Some(short) if in_a_name(short) => format!("\"{short}  \""),
        _ => notes.to_string(),
    });
    match form.bank.map(text) {
        Some(bank) if quoted(bank).is_some_and(|b| b.eq_ignore_ascii_case("internal")) => {
            changed.internal += 1;
        }
        Some(bank) => given.push(bank.to_string()),
        None => {}
    }
    changed.channels += usize::from(form.channel.is_some());
    changed.looping += usize::from(form.looping);
    format!("playPMD {}", given.join(", "))
}

/// Short enough to be part of an instrument's name; `c4q` is in none.
fn in_a_name(notes: &str) -> bool {
    let count = notes.chars().count();
    count < 3 || (count == 3 && !notes.contains(|c: char| c.is_ascii_digit()))
}

/// The text of a string in quotes that is all there is.
fn quoted(text: &str) -> Option<&str> {
    let inside = text.strip_prefix('"')?.strip_suffix('"')?;
    (!inside.contains('"')).then_some(inside)
}

/// Where each line begins, in bytes.
fn line_starts(text: &str) -> Vec<usize> {
    let after = text.match_indices('\n').map(|(at, _)| at + 1);
    std::iter::once(0).chain(after).collect()
}

/// A span, which counts characters, in bytes.
fn place(text: &str, starts: &[usize], span: Span) -> (usize, usize) {
    let byte = |(line, col): (usize, usize)| {
        let start = starts.get(line).copied().unwrap_or(text.len());
        let mut chars = text[start..].char_indices();
        start + chars.nth(col).map_or(text.len() - start, |(at, _)| at)
    };
    (byte(span.0), byte(span.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(line: &str) -> String {
        for_oxt(line, &mut Changed::default())
    }

    #[test]
    fn oxt_35_play_becomes_playpmd() {
        for (ours, theirs) in [
            (
                r#"play "c4q (e g)h" with instrument "Nylon Guitar""#,
                r#"playPMD "Nylon Guitar", "c4q (e g)h""#,
            ),
            (
                r#"play tNotes tempo 90 from soundBank "/my/G.sf2" with instrument 25"#,
                r#"playPMD 25, "tempo 90", tNotes, "/my/G.sf2""#,
            ),
            (
                r#"play "flute" "c4q" & tMore tempo tSpeed + 5 from soundBank tBank"#,
                r#"playPMD "flute", "tempo" && (tSpeed + 5), "c4q" & tMore, tBank"#,
            ),
            // Notes that would be taken for something else.
            (
                r#"play "c" with instrument tName"#,
                r#"playPMD tName, "c  ""#,
            ),
            (
                r#"play "6000" on channel 2"#,
                r#"playPMD "tempo 120", "6000""#,
            ),
            (
                r#"play piano "c4q" on channel 2"#,
                r#"playPMD "piano", "c4q""#,
            ),
            (
                r#"play "c4q" with instrument 128"#,
                r#"playPMD "Gunshot", "c4q""#,
            ),
        ] {
            assert_eq!(one(ours), theirs);
            // Saying it a second time changes nothing.
            assert_eq!(one(theirs), theirs);
        }
    }

    #[test]
    fn oxt_35_everything_else_stays() {
        let script = "on mouseUp\n  -- play \"c\" with instrument 5, é\n  if tÉ then play \"c4q\" with instrument \"Flute\" on channel 3 looping -- why\n  else play \"d4q\" \\\n    from soundBank \"Internal\" ; beep\n  put \"play c with instrument 5\"\n  play \"flute\" tempo 90 \"c4q\"\n  play stop\n  playPMD \"c4q\", \"Flute\"\nend mouseUp\n";
        let mut changed = Changed::default();
        let expected = script
            .replace(
                "play \"c4q\" with instrument \"Flute\" on channel 3 looping",
                "playPMD \"Flute\", \"c4q\"",
            )
            .replace(
                "play \"d4q\" \\\n    from soundBank \"Internal\"",
                "playPMD \"d4q\"",
            );
        assert_eq!(for_oxt(script, &mut changed), expected);
        assert_eq!(
            (
                changed.forms,
                changed.channels,
                changed.looping,
                changed.internal
            ),
            (2, 1, 1, 1)
        );
        assert_eq!(changed.notes().len(), 4);
        // One that doesn't compile is kept, and said.
        let broken = "on x\n  play \"c\" with instrument 5\n  repeat )\nend x";
        let mut changed = Changed::default();
        assert_eq!(for_oxt(broken, &mut changed), broken);
        assert_eq!((changed.forms, changed.unread), (0, 1));
        assert!(Changed::default().notes().is_empty());
    }
}
