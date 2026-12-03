//! The fonts installed on this computer, for `the fontNames` (FNT-1).
//!
//! Each system is asked with a tool it already has: AppKit through
//! `osascript` on macOS, fontconfig's `fc-list` on Linux and the BSDs, and
//! .NET through PowerShell on Windows. If that fails there is no list, and
//! the standard library's generic one is used. `apps/xt-app` uses this file
//! too, so it depends on nothing else here.

use std::process::Command;

/// The font families, sorted without regard to case, each once.
pub fn load() -> Vec<String> {
    let mut command = if cfg!(target_os = "macos") {
        let mut c = Command::new("osascript");
        c.args([
            "-l",
            "JavaScript",
            "-e",
            "ObjC.import('AppKit'); ObjC.deepUnwrap($.NSFontManager.sharedFontManager.availableFontFamilies).join('\\n')",
        ]);
        c
    } else if cfg!(windows) {
        let mut c = Command::new("powershell");
        c.args([
            "-NoProfile",
            "-Command",
            "[Console]::OutputEncoding = [Text.Encoding]::UTF8; \
             Add-Type -AssemblyName System.Drawing; \
             (New-Object System.Drawing.Text.InstalledFontCollection).Families | ForEach-Object { $_.Name }",
        ]);
        c
    } else {
        let mut c = Command::new("fc-list");
        c.args([":", "family"]);
        c
    };
    // No console window flashes up when a windowed app asks.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    match command.output() {
        Ok(out) if out.status.success() => parse(&String::from_utf8_lossy(&out.stdout)),
        _ => Vec::new(),
    }
}

/// One family a line. fontconfig gives a family's other names after commas;
/// hidden fonts (`.name` on macOS) and vertical ones (`@name` on Windows)
/// are left out.
fn parse(text: &str) -> Vec<String> {
    let mut names: Vec<String> = text
        .lines()
        .filter_map(|l| l.split(',').next())
        .map(|n| n.trim().replace('\\', ""))
        .filter(|n| !n.is_empty() && !n.starts_with(['.', '@']))
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup_by_key(|n| n.to_lowercase());
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_lists_are_read() {
        let text =
            "Menlo\n.Hidden\n@Vertical\nDejaVu Sans,DejaVu Sans Condensed\r\narial\nMenlo\n\n";
        assert_eq!(parse(text), ["arial", "DejaVu Sans", "Menlo"]);
    }
}
