//! Visual effects for card changes (VFX-1 to VFX-3), as HyperCard names
//! them (as remembered; to check against OXT's documentation). The engine
//! only checks and records an effect; a backend draws it.

use crate::error::XtError;

/// The effects, and the directions or ways each takes (empty: none). The
/// first is used when a script gives none: OpenXTalk's dictionary has wipe,
/// push, and reveal go down, and scroll go left (VFX-8).
pub const EFFECTS: &[(&str, &[&str])] = &[
    ("plain", &[]),
    ("dissolve", &[]),
    ("wipe", &["down", "up", "left", "right"]),
    ("scroll", &["left", "right", "up", "down"]),
    ("push", &["down", "up", "left", "right"]),
    ("barn door", &["open", "close"]),
    ("iris", &["open", "close"]),
    ("zoom", &["open", "close", "in", "out"]),
    // LiveCode's reveal: the old card slides away, uncovering the new
    // (VFX-7).
    ("reveal", &["down", "up", "left", "right"]),
    // HyperCard's others (VFX-7).
    ("shrink to", &["top", "center", "bottom"]),
    ("stretch from", &["top", "center", "bottom"]),
    ("venetian blinds", &[]),
    ("checkerboard", &[]),
    // A page turning: `left` and `up` turn the old card over, off the new
    // one; `right` and `down` turn the new card back, over the old (VFX-9).
    ("curl", &["left", "right", "up", "down"]),
    // The card turns over like a playing card (VFX-9).
    ("flip", &["left", "right"]),
];

const SPEEDS: &[&str] = &["very slow", "slow", "normal", "fast", "very fast"];

/// Read an effect such as `wipe left fast` or `barn door open very slowly`
/// into its plain form (VFX-1): the name, its direction if it takes one
/// (the first is the default), and a speed if not normal. `effect` and
/// `visual` in front, `slowly` for `slow`, and `quickly` for `fast` are
/// accepted. An unknown effect is an error that lists the known ones.
pub fn parse(text: &str) -> Result<String, XtError> {
    let lower = text.to_lowercase();
    let mut words: Vec<&str> = lower.split_whitespace().collect();
    if words.first() == Some(&"visual") {
        words.remove(0);
    }
    if words.first() == Some(&"effect") {
        words.remove(0);
    }
    // `to black`, `to card`, and the like: what the effect ends on (VFX-10).
    // Not the `to` of `shrink to top`.
    let mut last = "card";
    if let Some(at) = words.iter().enumerate().position(|(i, w)| {
        *w == "to"
            && matches!(
                words.get(i + 1).copied(),
                Some("black" | "white" | "gray" | "grey" | "card" | "inverse")
            )
    }) {
        last = match words[at + 1] {
            "grey" => "gray",
            other => other,
        };
        words.truncate(at);
    }
    // `cut` is HyperCard's word for no effect; `centre` its British
    // spelling (VFX-7).
    if words.first() == Some(&"cut") {
        words[0] = "plain";
    }
    for w in words.iter_mut() {
        if *w == "centre" {
            *w = "center";
        }
    }
    // `open iris`, `close barn door`: the direction first (VFX-5).
    if words.len() >= 2 && matches!(words[0], "open" | "close" | "in" | "out") {
        let way = words.remove(0);
        let at = if words.first() == Some(&"barn") && words.get(1) == Some(&"door") {
            2
        } else {
            1
        };
        words.insert(at.min(words.len()), way);
    }
    // `barn` alone is `barn door`, as older scripts write it (VFX-5).
    if words.first() == Some(&"barn") && words.get(1) != Some(&"door") {
        words.insert(1, "door");
    }
    // `shrink` alone is `shrink to`, and `stretch` alone `stretch from`, as
    // in `visual effect "shrink"` (VFX-8).
    for (effect, joiner) in [("shrink", "to"), ("stretch", "from")] {
        if words.first() == Some(&effect) && words.get(1) != Some(&joiner) {
            words.insert(1, joiner);
        }
    }
    // VFX-15: two names, as in `scroll reveal right very fast`, which
    // OpenXTalk compiles and a maintainer's stack uses: the last one.
    let names = |w: &&str| EFFECTS.iter().any(|(name, _)| *name == *w);
    while words.len() >= 2 && names(&words[0]) && names(&words[1]) {
        words.remove(0);
    }
    let joined = words.join(" ");
    let (name, ways) = EFFECTS
        .iter()
        .filter(|(name, _)| joined == *name || joined.starts_with(&format!("{name} ")))
        .max_by_key(|(name, _)| name.len())
        .ok_or_else(|| {
            let known: Vec<&str> = EFFECTS.iter().map(|(n, _)| *n).collect();
            XtError::new(format!(
                "\"{text}\" isn't a visual effect. Try {}",
                known.join(", ")
            ))
        })?;
    let mut rest: Vec<&str> = joined[name.len()..].split_whitespace().collect();
    let way = match rest.first() {
        Some(w) if ways.contains(w) => {
            let w = *w;
            rest.remove(0);
            match w {
                "in" => "open",
                "out" => "close",
                other => other,
            }
        }
        _ => ways.first().copied().unwrap_or(""),
    };
    let speed = rest
        .join(" ")
        .replace("slowly", "slow")
        .replace("quickly", "fast");
    if !speed.is_empty() && !SPEEDS.contains(&speed.as_str()) {
        return Err(XtError::new(format!(
            "\"{speed}\" isn't a speed. Try very slow, slow, fast, or very fast"
        )));
    }
    let mut out = (*name).to_string();
    for part in [way, if speed == "normal" { "" } else { &speed }] {
        if !part.is_empty() {
            out.push(' ');
            out.push_str(part);
        }
    }
    if last != "card" {
        out.push_str(" to ");
        out.push_str(last);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_are_read_into_their_plain_form() {
        assert_eq!(parse("dissolve").unwrap(), "dissolve");
        assert_eq!(
            parse("visual effect wipe left fast").unwrap(),
            "wipe left fast"
        );
        assert_eq!(
            parse("Barn Door Open very slowly").unwrap(),
            "barn door open very slow"
        );
        assert_eq!(
            parse("wipe").unwrap(),
            "wipe down",
            "the first direction by default"
        );
        assert_eq!(parse("zoom in").unwrap(), "zoom open");
        assert_eq!(
            parse("iris close quickly to black").unwrap(),
            "iris close fast to black"
        );
        assert_eq!(parse("push up normal").unwrap(), "push up");
    }

    #[test]
    fn reveal_and_hypercards_other_effects() {
        // VFX-7.
        assert_eq!(
            parse("effect reveal left fast").unwrap(),
            "reveal left fast"
        );
        assert_eq!(parse("reveal up very fast").unwrap(), "reveal up very fast");
        assert_eq!(parse("shrink to center").unwrap(), "shrink to center");
        assert_eq!(
            parse("stretch from bottom slowly").unwrap(),
            "stretch from bottom slow"
        );
        assert_eq!(
            parse("venetian blinds fast").unwrap(),
            "venetian blinds fast"
        );
        assert_eq!(
            parse("checkerboard to black").unwrap(),
            "checkerboard to black"
        );
        assert_eq!(parse("cut").unwrap(), "plain");
        assert_eq!(parse("shrink to centre").unwrap(), "shrink to center");
    }

    #[test]
    fn effects_with_no_direction() {
        // VFX-8, VFX-9.
        for (given, read) in [
            ("push", "push down"),
            ("reveal slow", "reveal down slow"),
            ("scroll", "scroll left"),
            ("shrink", "shrink to top"),
            ("shrink fast", "shrink to top fast"),
            ("shrink to center to black", "shrink to center to black"),
            ("stretch", "stretch from top"),
            ("stretch center", "stretch from center"),
            ("curl", "curl left"),
            ("flip", "flip left"),
            ("dissolve slow to grey", "dissolve slow to gray"),
            ("dissolve to card", "dissolve"),
            ("curl down slowly", "curl down slow"),
        ] {
            assert_eq!(parse(given).unwrap(), read);
        }
    }

    #[test]
    fn unknown_effects_and_speeds_are_errors() {
        assert!(parse("sparkle").unwrap_err().message.contains("dissolve"));
        assert!(parse("wipe left sideways").is_err());
    }
}
