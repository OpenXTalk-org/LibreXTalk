//! The window and its web view: `tao` and `wry`.

use std::sync::Arc;

use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Window, WindowBuilder};
use wry::{BackgroundThrottlingPolicy, WebViewBuilder};

use super::{dialogs, screens, Chosen, Dialog, Events, Page, Placed, Toolkit};
use crate::menu::Menu;

/// What reaches the main thread, where the window, menus, and page live.
/// `Clone` only because `tao` copies a handle to the event loop with it.
#[derive(Clone)]
enum Wake {
    Message(String),
    #[cfg(not(target_os = "windows"))]
    Menu(String),
    Script(String),
    /// The page's process ended: it crashed, or used too much memory
    /// (STA-32).
    #[cfg(target_os = "macos")]
    PageEnded,
}

struct Desktop {
    window: Window,
    #[cfg(not(target_os = "windows"))]
    menus: super::menus::MenuBar,
    /// The stacks' own windows, where the app makes them (STA-17).
    #[cfg(target_os = "macos")]
    children: super::children::Children,
    /// What follows the pointer in a drag (DRG-10).
    #[cfg(target_os = "macos")]
    drag: super::drag::DragWindow,
    /// The page asked to end the program.
    quit: bool,
    /// The engine's own window is to print (PRN-7): only `run` has its web
    /// view.
    print: bool,
    /// The close box hides the window instead of ending the program: the
    /// IDE's Console (IDE-3).
    close_hides: bool,
    /// When the person asked to quit, until the page holds it (IDE-4): a
    /// page that doesn't answer in a second (gone, or stuck) can't keep
    /// the program from ending.
    quit_asked: Option<std::time::Instant>,
}

impl Toolkit for Desktop {
    fn fit(&mut self, title: &str, width: f64, height: f64) {
        self.window.set_title(title);
        if width > 0.0 && height > 0.0 {
            self.window.set_inner_size(LogicalSize::new(width, height));
        }
    }

    fn place(&mut self, x: f64, y: f64) {
        // The system places the whole window, with its title bar.
        let scale = self.window.scale_factor();
        let (Ok(inner), Ok(outer)) = (self.window.inner_position(), self.window.outer_position())
        else {
            return;
        };
        let left = f64::from(inner.x - outer.x) / scale;
        let above = f64::from(inner.y - outer.y) / scale;
        self.window
            .set_outer_position(LogicalPosition::new(x - left, y - above));
    }

    fn placed(&self) -> Option<Placed> {
        let scale = self.window.scale_factor();
        let at = self.window.inner_position().ok()?.to_logical::<f64>(scale);
        let size = self.window.inner_size().to_logical::<f64>(scale);
        let outer = self.window.outer_position().ok()?.to_logical::<f64>(scale);
        let outer_size = self.window.outer_size().to_logical::<f64>(scale);
        let (left, top) = (at.x - outer.x, at.y - outer.y);
        let frame = [
            left,
            top,
            outer_size.width - size.width - left,
            outer_size.height - size.height - top,
        ];
        #[cfg(target_os = "macos")]
        let palette_frame =
            objc2::MainThreadMarker::new().map_or(frame, super::children::palette_frame);
        #[cfg(not(target_os = "macos"))]
        let palette_frame = frame;
        Some(Placed {
            x: at.x,
            y: at.y,
            frame,
            palette_frame,
            screens: screens::all(&self.window),
        })
    }

    #[cfg(not(target_os = "windows"))]
    fn show_menus(&mut self, menus: &[Menu]) {
        if let Err(e) = self.menus.show(menus, &self.window) {
            eprintln!("xt-app: can't show the menus: {e}");
        }
    }

    #[cfg(target_os = "macos")]
    fn popup_menu(&mut self, menu: &Menu, window: Option<u64>, [x, y]: [f64; 2]) {
        let corner = match window {
            Some(seq) => super::children::corner(&self.children, seq),
            None => self.window.inner_position().ok().map(|at| {
                let at = at.to_logical::<f64>(self.window.scale_factor());
                [at.x, at.y]
            }),
        };
        // No corner: the window was closed before the menu could open.
        let Some([left, top]) = corner else { return };
        if let Err(e) = self.menus.popup(menu, [left + x, top + y]) {
            eprintln!("xt-app: can't open the menu: {e}");
        }
    }

    #[cfg(target_os = "macos")]
    fn read_clipboard(&self) -> super::Kinds {
        super::pasteboard::read()
    }

    #[cfg(target_os = "macos")]
    fn write_clipboard(&mut self, kinds: super::Kinds) {
        super::pasteboard::write(&kinds);
    }

    /// The web view does (`CLIPBOARD`).
    #[cfg(not(target_os = "macos"))]
    fn read_clipboard(&self) -> super::Kinds {
        Vec::new()
    }

    #[cfg(not(target_os = "macos"))]
    fn write_clipboard(&mut self, _: super::Kinds) {}

    /// The page draws them (`POPUPS`).
    #[cfg(not(target_os = "macos"))]
    fn popup_menu(&mut self, _: &Menu, _: Option<u64>, _: [f64; 2]) {}

    /// The page draws them (`MENUS`).
    #[cfg(target_os = "windows")]
    fn show_menus(&mut self, _: &[Menu]) {}

    fn show_dialog(&mut self, dialog: Dialog, chosen: Chosen) {
        dialogs::show(dialog, &self.window, chosen);
    }

    #[cfg(target_os = "macos")]
    fn show_alert(&mut self, alert: super::Alert) -> Option<super::Answered> {
        super::alerts::show(alert)
    }

    /// The page draws them (`ALERTS`).
    #[cfg(not(target_os = "macos"))]
    fn show_alert(&mut self, _: super::Alert) -> Option<super::Answered> {
        None
    }

    fn confirm(&mut self, title: &str, text: &str, done: Box<dyn FnOnce(bool) + Send>) {
        dialogs::confirm(title, text, &self.window, done);
    }

    #[cfg(target_os = "macos")]
    fn stack_window(&mut self, window: super::StackWindow) {
        super::children::update(&self.children, window);
    }

    #[cfg(target_os = "macos")]
    fn close_stack_window(&mut self, seq: u64) {
        super::children::close(&self.children, seq);
    }

    #[cfg(target_os = "macos")]
    fn drag_image(&mut self, what: super::DragImage) {
        self.drag.update(what);
    }

    /// The stacks' windows show it (`DRAG_IMAGES`).
    #[cfg(not(target_os = "macos"))]
    fn drag_image(&mut self, _: super::DragImage) {}

    /// `wry` makes the windows here, and the page sets them itself.
    #[cfg(not(target_os = "macos"))]
    fn stack_window(&mut self, _: super::StackWindow) {}

    #[cfg(not(target_os = "macos"))]
    fn close_stack_window(&mut self, _: u64) {}

    fn show_engine_window(&mut self, visible: bool, close_hides: bool) {
        self.close_hides = close_hides;
        self.window.set_visible(visible);
        if visible {
            self.window.set_focus();
        }
    }

    /// Not a space of its own, which slides in and hides the other windows:
    /// `answer` and `ask` stay in front.
    #[cfg(target_os = "macos")]
    fn engine_fullscreen(&mut self, on: bool) {
        use tao::platform::macos::WindowExtMacOS;
        self.window.set_simple_fullscreen(on);
    }

    #[cfg(not(target_os = "macos"))]
    fn engine_fullscreen(&mut self, on: bool) {
        use tao::window::Fullscreen;
        self.window
            .set_fullscreen(on.then_some(Fullscreen::Borderless(None)));
    }

    fn print(&mut self, window: Option<u64>) -> Result<(), String> {
        #[cfg(target_os = "macos")]
        if let Some(seq) = window {
            return super::children::print(&self.children, seq);
        }
        let _ = window;
        self.print = true;
        Ok(())
    }

    fn quit_held(&mut self) {
        self.quit_asked = None;
    }

    fn quit(&mut self) {
        self.quit = true;
    }
}

/// The app's own address scheme for its page (W-1).
const PAGE_SCHEME: &str = "xtapp";

/// Where the page is: wry gives a custom scheme the form `xtapp://localhost/`
/// on macOS and Linux, and `http://xtapp.localhost/` on Windows.
fn page_url() -> String {
    if cfg!(windows) {
        format!("http://{PAGE_SCHEME}.localhost/")
    } else {
        format!("{PAGE_SCHEME}://localhost/")
    }
}

/// The answer for a request to the app's address: the page itself at `/`,
/// nothing anywhere else (the page is one file, with everything inside it).
fn serve_page(
    path: &str,
    page: &'static [u8],
) -> wry::http::Response<std::borrow::Cow<'static, [u8]>> {
    let (status, kind, body): (u16, &str, &'static [u8]) = match path {
        "" | "/" | "/index.html" => (200, "text/html; charset=utf-8", page),
        _ => (404, "text/plain", b"not found"),
    };
    wry::http::Response::builder()
        .status(status)
        .header("Content-Type", kind)
        .body(std::borrow::Cow::Borrowed(body))
        // The parts above are always valid, so building can't fail; an
        // empty answer is still better than stopping the app.
        .unwrap_or_else(|_| wry::http::Response::new(std::borrow::Cow::Borrowed(&[][..])))
}

/// Start this program anew, beside this one, which is about to end.
#[cfg(target_os = "macos")]
fn start_again() {
    let started = std::env::current_exe().and_then(|program| {
        std::process::Command::new(program)
            .args(std::env::args_os().skip(1))
            .spawn()
    });
    if let Err(e) = started {
        eprintln!("xt-app: can't start again: {e}");
    }
}

/// The window's icon (STA-33), for Windows and Linux, which show one in the
/// title bar and the list of open windows. A Mac app's is in its bundle.
fn icon() -> Option<tao::window::Icon> {
    if cfg!(target_os = "macos") {
        return None;
    }
    // Bare pixels, so the program needs no PNG reader to start.
    let pixels = include_bytes!("../../../../web/icon/window.rgba");
    tao::window::Icon::from_rgba(pixels.to_vec(), 64, 64).ok()
}

/// Open a window showing `html`, and pass on what happens until it closes.
pub fn run(html: String, mut events: impl Events + 'static) -> Result<(), String> {
    let debug = std::env::var_os("XT_APP_DEBUG").is_some();
    let event_loop = EventLoopBuilder::<Wake>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("libreXTalk")
        .with_inner_size(LogicalSize::new(800.0, 600.0))
        .with_window_icon(icon())
        .build(&event_loop)
        .map_err(|e| format!("can't open a window: {e}"))?;

    // A covered window's scripts keep their speed (TMR-6).
    // A click on a window that isn't in front reaches the page at once, not
    // only bringing the window forward: one click presses a button.
    let mut builder = WebViewBuilder::new()
        .with_background_throttling(BackgroundThrottlingPolicy::Disabled)
        .with_accept_first_mouse(true);
    // XT_APP_DEBUG=1 also passes the page's script errors here, for
    // checking a build where no browser console is at hand.
    if debug {
        builder = builder.with_initialization_script(
            "window.addEventListener('error', (e) => window.ipc.postMessage('log\\n' + e.message));\n\
             window.addEventListener('unhandledrejection', (e) => window.ipc.postMessage('log\\n' + e.reason));\n\
             { const before = console.error; console.error = (...a) => { window.ipc.postMessage('log\\n' + a.join(' ')); before(...a); }; }",
        );
    }
    // One system window per stack (STA-11): the page may open blank windows
    // with `window.open`, each a real window with a web view sharing the
    // page's scripts, so the page draws a stack into it. Nothing else may
    // open a window (a site in a browser part, say; STA-13). On macOS the
    // app makes the window itself, to set its kind (STA-17); elsewhere wry
    // does, for now.
    #[cfg(target_os = "macos")]
    let children = super::children::Children::default();
    // The page says "panel" just before it opens a palette's or a menu's
    // window (STA-30). Kept here rather than sent through the event loop,
    // which would hear of it only after the window is made.
    let next_is_panel = std::rc::Rc::new(std::cell::Cell::new(false));
    #[cfg(target_os = "macos")]
    let builder = {
        let target = (*event_loop).clone();
        let children = children.clone();
        let next_is_panel = next_is_panel.clone();
        builder.with_new_window_req_handler(move |url, features| {
            super::children::open(&target, &children, &url, next_is_panel.take(), features)
        })
    };
    #[cfg(not(target_os = "macos"))]
    let builder = builder.with_new_window_req_handler(|url, _| {
        if url == "about:blank" {
            wry::NewWindowResponse::Allow
        } else {
            wry::NewWindowResponse::Deny
        }
    });
    // W-1 (audit 2026-12-13): the page is served from an address of the
    // app's own, not handed over as a string. WebView2 on Windows takes a
    // string of at most 2 MB, and every page carries the engine (over 3 MB),
    // so a string stopped the app from starting there. Served, it has no
    // limit, and the page gets a real origin instead of about:blank.
    // The page lives as long as the program, so it is leaked once into a
    // `'static` slice that every request can borrow without copying.
    let page_bytes: &'static [u8] = Box::leak(html.into_bytes().into_boxed_slice());
    let builder = builder
        .with_custom_protocol(PAGE_SCHEME.to_string(), move |_, request| {
            serve_page(request.uri().path(), page_bytes)
        })
        .with_url(page_url());
    #[cfg(target_os = "macos")]
    let builder = {
        use wry::WebViewBuilderExtDarwin;
        let proxy = event_loop.create_proxy();
        builder.with_on_web_content_process_terminate_handler(move || {
            let _ = proxy.send_event(Wake::PageEnded);
        })
    };
    let proxy = event_loop.create_proxy();
    let builder = builder.with_ipc_handler(move |request| {
        // XT_APP_DEBUG=1 shows what the page says, for checking a build.
        if debug {
            eprintln!("xt-app: page says {:?}", request.body());
        }
        if request.body() == "panel" {
            next_is_panel.set(true);
            return;
        }
        let _ = proxy.send_event(Wake::Message(request.body().clone()));
    });
    // On Linux the web view goes into the window's GTK box.
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let vbox = window
            .default_vbox()
            .ok_or("this window has no GTK box for the web view")?;
        builder.build_gtk(vbox)
    };
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    let webview = builder.build(&window);
    let webview = webview.map_err(|e| format!("can't start the web view: {e}"))?;
    #[cfg(target_os = "macos")]
    let memory = super::memory::Limit::start();

    #[cfg(not(target_os = "windows"))]
    {
        let proxy = event_loop.create_proxy();
        super::menus::on_choice(move |id| {
            let _ = proxy.send_event(Wake::Menu(id));
        });
    }
    let proxy = event_loop.create_proxy();
    let page: Page = Arc::new(move |script| {
        let _ = proxy.send_event(Wake::Script(script));
    });
    let mut desktop = Desktop {
        window,
        #[cfg(not(target_os = "windows"))]
        menus: Default::default(),
        #[cfg(target_os = "macos")]
        children,
        #[cfg(target_os = "macos")]
        drag: Default::default(),
        quit: false,
        print: false,
        close_hides: false,
        quit_asked: None,
    };
    // The standard menus (on a Mac), until the page sends the stack's.
    desktop.show_menus(&[]);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        // A stack's window held still while the person resized it: placed
        // when they let go, which is looked for every 50 ms (STA-16).
        #[cfg(target_os = "macos")]
        if super::children::release_held(&desktop.children) {
            *control_flow = ControlFlow::WaitUntil(
                std::time::Instant::now() + std::time::Duration::from_millis(50),
            );
        }
        // IDE-4: a Quit the page didn't hold within a second ends the program.
        if let Some(asked) = desktop.quit_asked {
            let by = asked + std::time::Duration::from_secs(1);
            if std::time::Instant::now() >= by {
                *control_flow = ControlFlow::Exit;
                return;
            }
            let sooner = match *control_flow {
                ControlFlow::WaitUntil(t) if t < by => t,
                _ => by,
            };
            *control_flow = ControlFlow::WaitUntil(sooner);
        }
        match event {
            // One of the stacks' own windows (STA-16).
            #[cfg(target_os = "macos")]
            Event::WindowEvent {
                window_id, event, ..
            } if window_id != desktop.window.id() => {
                let children = &desktop.children;
                let Some(seq) = super::children::seq_of(children, window_id) else {
                    return;
                };
                match event {
                    WindowEvent::CloseRequested => events.stack_window_close_asked(seq, &page),
                    WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
                        let content = super::children::moved(children, window_id);
                        // XT_APP_DEBUG=1: what the person's moves tell the
                        // page, and which the app keeps to itself.
                        if debug {
                            eprintln!("xt-app: window {seq} moved, told: {content:?}");
                        }
                        if let Some(content) = content {
                            events.stack_window_moved(seq, &content, &page);
                        }
                    }
                    WindowEvent::Focused(true) => events.stack_window_focused(seq, &page),
                    _ => {}
                }
            }
            // The IDE's Console only hides (IDE-3); Quit still ends it.
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } if desktop.close_hides => desktop.window.set_visible(false),
            // The page decides, as for Quit (IDE-4).
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                desktop.quit_asked = Some(std::time::Instant::now());
                events.quit_asked(&page);
            }
            // A new size can move the window too, and the screens may have
            // changed while another program was in front.
            Event::WindowEvent {
                event: WindowEvent::Moved(_) | WindowEvent::Resized(_) | WindowEvent::Focused(true),
                ..
            } => {
                if let Some(placed) = desktop.placed() {
                    events.moved(placed, &page);
                }
            }
            // STA-32: nothing is left to save or to go on with, so the
            // program starts again, or ends.
            #[cfg(target_os = "macos")]
            Event::UserEvent(Wake::PageEnded) => {
                let answered = desktop.show_alert(super::Alert {
                    prompt: memory.ended_message(),
                    buttons: vec!["Start Again".into(), "Quit".into()],
                    field: None,
                    kind: "warning".into(),
                });
                if answered.is_some_and(|a| a.button == 0) {
                    start_again();
                }
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(Wake::Message(body)) => {
                // The page has a process by the time it says something.
                #[cfg(target_os = "macos")]
                memory.follow(&webview);
                events.message(&body, &mut desktop, &page);
                if std::mem::take(&mut desktop.print) {
                    if let Err(e) = webview.print() {
                        eprintln!("xt-app: can't print: {e}");
                    }
                }
                if desktop.quit {
                    *control_flow = ControlFlow::Exit;
                }
            }
            #[cfg(not(target_os = "windows"))]
            Event::UserEvent(Wake::Menu(id)) if id == super::menus::QUIT => {
                desktop.quit_asked = Some(std::time::Instant::now());
                events.quit_asked(&page);
            }
            #[cfg(not(target_os = "windows"))]
            Event::UserEvent(Wake::Menu(id)) => events.menu_chosen(&id, &page),
            Event::UserEvent(Wake::Script(script)) => {
                let _ = webview.evaluate_script(&script);
            }
            _ => {}
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_is_served_at_its_address_and_nothing_else() {
        // W-1: the whole page, whatever its size, at `/`.
        let page: &'static [u8] = b"<!DOCTYPE html><p>hi</p>";
        let answer = serve_page("/", page);
        assert_eq!(answer.status(), 200);
        assert_eq!(answer.body().as_ref(), page);
        assert!(answer.headers()["Content-Type"]
            .to_str()
            .unwrap()
            .starts_with("text/html"));
        assert_eq!(serve_page("/other.js", page).status(), 404);
        assert!(page_url().contains(PAGE_SCHEME));
    }
}
