//! What the person chose, kept between launches (SHL-2): a file in the
//! system's folder for application settings, one folder for each app, by its
//! program's name, so a standalone doesn't share the IDE's choices.

use std::fs;
use std::path::PathBuf;

/// The app's own settings folder: Application Support on macOS, AppData on
/// Windows, `~/.config` (or `XDG_CONFIG_HOME`) elsewhere.
fn folder() -> Option<PathBuf> {
    let app = std::env::current_exe()
        .ok()?
        .file_stem()?
        .to_string_lossy()
        .into_owned();
    let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let base = if cfg!(target_os = "macos") {
        env("HOME")?.join("Library/Application Support")
    } else if cfg!(windows) {
        env("APPDATA")?
    } else {
        env("XDG_CONFIG_HOME").or_else(|| env("HOME").map(|h| h.join(".config")))?
    };
    Some(base.join("libreXTalk").join(app))
}

const SHELL: &str = "allow-shell";

/// Did the person allow shell commands in this app?
pub fn shell_allowed() -> bool {
    folder().is_some_and(|f| f.join(SHELL).is_file())
}

/// Remember the choice. A failure only means it is asked again next time.
pub fn set_shell_allowed(on: bool) {
    // Tests don't touch the person's settings.
    if cfg!(test) {
        return;
    }
    let Some(folder) = folder() else { return };
    let file = folder.join(SHELL);
    if on {
        if fs::create_dir_all(&folder).is_ok() {
            let _ = fs::write(file, "yes\n");
        }
    } else {
        let _ = fs::remove_file(file);
    }
}
