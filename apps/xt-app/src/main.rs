//! xt-app: one libreXTalk stack as a native app (STA-3).
//!
//! It opens a window holding the system's web view and shows the stack's
//! single-file player page, the same page a web standalone is, so the
//! stack runs exactly as it does in a browser. The page tells this program
//! the stack's title and size through the web view's message channel
//! (`window.ipc.postMessage`), and the window takes them. The same channel
//! gives the stack the system's file dialogs, real files, and the system's
//! menu bar (`app.rs`). Truly native widgets come later, with a native
//! toolkit backend (roadmap D).
//!
//! Only the `toolkit` folder knows which GUI toolkit this is (TLK-1).
// W-2: on Windows a release build is a windowed program, so no console
// window opens with it; a debug build keeps its console for XT_APP_DEBUG.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod files;
// The same font list as the `xt` program (FNT-1).
#[path = "../../../crates/xt-cli/src/fonts.rs"]
mod fonts;
mod json;
mod menu;
mod payload;
mod settings;
// Renaming and facts about the system, as the `xt` program has (SYS-2).
#[path = "../../../crates/xt-cli/src/system.rs"]
mod system;
mod toolkit;

/// `xt-app --fuse page.html out`: write a copy of this program with the
/// page appended (STA-3), the Windows and Linux form of a native
/// standalone. The packager (tools/standalone.mjs --native) runs this.
fn fuse(page: &str, out: &str) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let program = std::fs::read(&exe).map_err(|e| e.to_string())?;
    // A program that has a page already gives just the program part.
    let program = match payload::appended(&program) {
        Some(old) => program[..program.len() - old.len() - 16].to_vec(),
        None => program,
    };
    let page = std::fs::read(page).map_err(|e| format!("{page}: {e}"))?;
    std::fs::write(out, payload::append(&program, &page)).map_err(|e| format!("{out}: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(out, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("{out}: {e}"))?;
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--fuse") {
        let (Some(page), Some(out)) = (args.get(2), args.get(3)) else {
            eprintln!("Usage: xt-app --fuse page.html out");
            std::process::exit(2);
        };
        if let Err(e) = fuse(page, out) {
            eprintln!("xt-app: {e}");
            std::process::exit(1);
        }
        return;
    }
    let key = app::new_key();
    let started = payload::find().and_then(|page| {
        // SHL-2: on if the person turned it on before, or the author built
        // the stack with it on.
        let shell = settings::shell_allowed() || app::page_allows_shell(&page);
        let app = app::App {
            databases: Default::default(),
            speech: Default::default(),
            recorder: Default::default(),
            midi: Default::default(),
            music: Default::default(),
            loads: Default::default(),
            sockets: None,
            key: key.clone(),
            shell: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(shell)),
        };
        toolkit::run(app::give_key(&page, &key, shell), app)
    });
    if let Err(e) = started {
        eprintln!("xt-app: {e}");
        // W-2: a windowed program has no console to read, so say it in a
        // dialog too (a standalone's person never sees standard error).
        toolkit::fatal(&format!("This program can't start: {e}"));
        std::process::exit(1);
    }
}
