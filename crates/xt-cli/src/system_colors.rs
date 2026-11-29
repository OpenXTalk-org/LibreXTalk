//! The operating system's colors for the engine's theme roles (THM-3).
//!
//! On macOS, AppKit's named system colors are "dynamic": each looks
//! different in light (Aqua) and dark (DarkAqua). A small JavaScript for
//! Automation script, run once through `osascript`, resolves each one under
//! both appearances in sRGB and prints `role mode r,g,b[,a]` lines (alpha
//! 0 to 255, only when the color is translucent, as some AppKit colors
//! are). Elsewhere, or if the script fails, there are no system colors and
//! the engine's built-in theme is used.
//!
//! The core engine does no I/O; asking the system belongs to the host.

use std::collections::HashMap;

/// The roles and the AppKit colors that play them. The drop shadow is left
/// to the built-in theme: AppKit's `shadowColor` is opaque black.
const APPKIT: &[(&str, &str)] = &[
    ("window", "windowBackgroundColor"),
    ("text", "labelColor"),
    ("controlFace", "controlColor"),
    ("controlText", "controlTextColor"),
    ("fieldSurface", "textBackgroundColor"),
    ("fieldText", "textColor"),
    ("selection", "selectedTextBackgroundColor"),
    ("border", "separatorColor"),
    ("bevelLight", "highlightColor"),
    ("bevelDark", "shadowColor"),
    ("focusRing", "keyboardFocusIndicatorColor"),
];

/// The script: for each appearance, make it current and print every
/// role's color in sRGB. (`setCurrentAppearance` is old but still resolves
/// dynamic colors, and needs no window.)
fn script() -> String {
    let roles: Vec<String> = APPKIT
        .iter()
        .map(|(role, name)| format!("['{role}', '{name}']"))
        .collect();
    format!(
        r#"ObjC.import('AppKit');
const roles = [{}];
const lines = [];
for (const [mode, name] of [['light', $.NSAppearanceNameAqua], ['dark', $.NSAppearanceNameDarkAqua]]) {{
  $.NSAppearance.setCurrentAppearance($.NSAppearance.appearanceNamed(name));
  for (const [role, color] of roles) {{
    const c = $.NSColor[color].colorUsingColorSpace($.NSColorSpace.sRGBColorSpace);
    if (!c || c.isNil()) continue;
    const to = (v) => Math.round(v * 255);
    const parts = [to(c.redComponent), to(c.greenComponent), to(c.blueComponent)];
    if (c.alphaComponent < 1) parts.push(to(c.alphaComponent));
    lines.push(role + ' ' + mode + ' ' + parts.join(','));
  }}
}}
lines.join('\n');"#,
        roles.join(", ")
    )
}

/// Read the script's output: `role mode color` per line, keyed by role and
/// whether it is the dark one. Lines that don't fit are skipped.
pub fn parse(output: &str) -> HashMap<(String, bool), String> {
    let mut colors = HashMap::new();
    for line in output.lines() {
        let mut words = line.split_whitespace();
        let (Some(role), Some(mode), Some(color), None) =
            (words.next(), words.next(), words.next(), words.next())
        else {
            continue;
        };
        let dark = match mode {
            "light" => false,
            "dark" => true,
            _ => continue,
        };
        colors.insert((role.to_string(), dark), color.to_string());
    }
    colors
}

/// The system's colors, or none: on macOS from AppKit, elsewhere nothing.
pub fn load() -> HashMap<(String, bool), String> {
    if !cfg!(target_os = "macos") {
        return HashMap::new();
    }
    let output = std::process::Command::new("osascript")
        .args(["-l", "JavaScript", "-e", &script()])
        .output();
    match output {
        Ok(out) if out.status.success() => parse(&String::from_utf8_lossy(&out.stdout)),
        _ => HashMap::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_output_is_read_by_role_and_mode() {
        let colors = parse(
            "window light 236,236,236\ntext dark 255,255,255,216\nnonsense\nwindow sepia 1,2,3\n",
        );
        assert_eq!(
            colors.get(&("window".into(), false)).map(String::as_str),
            Some("236,236,236")
        );
        assert_eq!(
            colors.get(&("text".into(), true)).map(String::as_str),
            Some("255,255,255,216")
        );
        assert_eq!(colors.len(), 2);
    }

    #[test]
    fn the_script_names_every_role_once() {
        let s = script();
        for (role, name) in APPKIT {
            assert!(s.contains(&format!("['{role}', '{name}']")));
        }
    }

    /// Runs the real script. On a Mac: `cargo test -p xt-cli -- --ignored`.
    #[test]
    #[ignore]
    fn macos_gives_a_color_for_every_role_in_both_appearances() {
        let colors = load();
        for (role, _) in APPKIT {
            for dark in [false, true] {
                let c = colors.get(&(role.to_string(), dark));
                assert!(c.is_some(), "{role} {dark}");
            }
        }
    }
}
