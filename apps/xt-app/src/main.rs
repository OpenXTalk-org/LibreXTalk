//! xt-app: one libreXTalk stack as a native app (STA-3).
//!
//! It opens a window holding the system's web view and shows the stack's
//! single-file player page, the same page a web standalone is, so the
//! stack runs exactly as it does in a browser. The page tells this program
//! the stack's title and size through the web view's message channel
//! (`window.ipc.postMessage`), and the window takes them. Truly native
//! widgets come later, with a native toolkit backend (roadmap D).

// The same font list as the `xt` program (FNT-1).
#[path = "../../../crates/xt-cli/src/fonts.rs"]
mod fonts;
mod payload;

use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

/// What the page asks of the window.
enum PageMessage {
    /// `fit`, a title, and the stack window's width and height in pixels.
    Fit(String, f64, f64),
    /// `fonts`: the page wants to know the installed fonts (FNT-1).
    Fonts,
    /// The answer, found on another thread so the window doesn't wait.
    FontsFound(Vec<String>),
}

/// Font names as a JavaScript array.
fn js_array(names: &[String]) -> String {
    let items: Vec<String> = names
        .iter()
        .map(|n| {
            let escaped: String = n
                .chars()
                .filter(|c| !c.is_control())
                .flat_map(|c| match c {
                    '"' | '\\' => vec!['\\', c],
                    c => vec![c],
                })
                .collect();
            format!("\"{escaped}\"")
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// The page sends lines: `fit`, the title, the width, the height.
fn parse(body: &str) -> Option<PageMessage> {
    let mut lines = body.lines();
    match lines.next()? {
        "fit" => {
            let title = lines.next()?.to_string();
            let w = lines.next()?.trim().parse().ok()?;
            let h = lines.next()?.trim().parse().ok()?;
            Some(PageMessage::Fit(title, w, h))
        }
        "fonts" => Some(PageMessage::Fonts),
        _ => None,
    }
}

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
    let page = match payload::find() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("xt-app: {e}");
            std::process::exit(1);
        }
    };
    let event_loop = EventLoopBuilder::<PageMessage>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let answers = event_loop.create_proxy();
    let window = match WindowBuilder::new()
        .with_title("libreXTalk")
        .with_inner_size(LogicalSize::new(800.0, 600.0))
        .build(&event_loop)
    {
        Ok(w) => w,
        Err(e) => {
            eprintln!("xt-app: can't open a window: {e}");
            std::process::exit(1);
        }
    };
    let mut builder = WebViewBuilder::new();
    // XT_APP_DEBUG=1 also passes the page's script errors here, for
    // checking a build where no browser console is at hand.
    if std::env::var_os("XT_APP_DEBUG").is_some() {
        builder = builder.with_initialization_script(
            "window.addEventListener('error', (e) => window.ipc.postMessage('log\\n' + e.message));\n\
             window.addEventListener('unhandledrejection', (e) => window.ipc.postMessage('log\\n' + e.reason));\n\
             { const before = console.error; console.error = (...a) => { window.ipc.postMessage('log\\n' + a.join(' ')); before(...a); }; }",
        );
    }
    let builder = builder.with_html(page).with_ipc_handler(move |request| {
        // XT_APP_DEBUG=1 shows what the page says, for checking a build.
        if std::env::var_os("XT_APP_DEBUG").is_some() {
            eprintln!("xt-app: page says {:?}", request.body());
        }
        if let Some(message) = parse(request.body()) {
            let _ = proxy.send_event(message);
        }
    });
    // On Linux the web view goes into the window's GTK box.
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        match window.default_vbox() {
            Some(vbox) => builder.build_gtk(vbox),
            None => {
                eprintln!("xt-app: this window has no GTK box for the web view");
                std::process::exit(1);
            }
        }
    };
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    let webview = builder.build(&window);
    let webview = match webview {
        Ok(v) => v,
        Err(e) => {
            eprintln!("xt-app: can't start the web view: {e}");
            std::process::exit(1);
        }
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            Event::UserEvent(PageMessage::Fit(title, w, h)) => {
                window.set_title(&title);
                if w > 0.0 && h > 0.0 {
                    window.set_inner_size(LogicalSize::new(w, h));
                }
            }
            Event::UserEvent(PageMessage::Fonts) => {
                let answers = answers.clone();
                std::thread::spawn(move || {
                    let _ = answers.send_event(PageMessage::FontsFound(fonts::load()));
                });
            }
            Event::UserEvent(PageMessage::FontsFound(names)) => {
                let script = format!("window.xtSetFonts?.({})", js_array(&names));
                let _ = webview.evaluate_script(&script);
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_fit_message() {
        match parse("fit\nGame\n320\n240") {
            Some(PageMessage::Fit(t, w, h)) => {
                assert_eq!((t.as_str(), w, h), ("Game", 320.0, 240.0))
            }
            _ => panic!("not read"),
        }
        assert!(matches!(parse("fonts"), Some(PageMessage::Fonts)));
        assert_eq!(
            js_array(&["A \"b\"".into(), "C".into()]),
            r#"["A \"b\"","C"]"#
        );
        assert!(parse("fit\nGame\nwide\n240").is_none());
        assert!(parse("other").is_none());
    }
}
