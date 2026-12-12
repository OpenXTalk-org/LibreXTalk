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
enum Wake {
    Message(String),
    #[cfg(not(target_os = "windows"))]
    Menu(String),
    Script(String),
}

struct Desktop {
    window: Window,
    #[cfg(not(target_os = "windows"))]
    menus: super::menus::MenuBar,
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
        Some(Placed {
            x: at.x,
            y: at.y,
            frame: [
                left,
                top,
                outer_size.width - size.width - left,
                outer_size.height - size.height - top,
            ],
            screens: screens::all(&self.window),
        })
    }

    #[cfg(not(target_os = "windows"))]
    fn show_menus(&mut self, menus: &[Menu]) {
        if let Err(e) = self.menus.show(menus, &self.window) {
            eprintln!("xt-app: can't show the menus: {e}");
        }
    }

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
}

/// Open a window showing `html`, and pass on what happens until it closes.
pub fn run(html: String, mut events: impl Events + 'static) -> Result<(), String> {
    let debug = std::env::var_os("XT_APP_DEBUG").is_some();
    let event_loop = EventLoopBuilder::<Wake>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("libreXTalk")
        .with_inner_size(LogicalSize::new(800.0, 600.0))
        .build(&event_loop)
        .map_err(|e| format!("can't open a window: {e}"))?;

    // A covered window's scripts keep their speed (TMR-6).
    let mut builder =
        WebViewBuilder::new().with_background_throttling(BackgroundThrottlingPolicy::Disabled);
    // XT_APP_DEBUG=1 also passes the page's script errors here, for
    // checking a build where no browser console is at hand.
    if debug {
        builder = builder.with_initialization_script(
            "window.addEventListener('error', (e) => window.ipc.postMessage('log\\n' + e.message));\n\
             window.addEventListener('unhandledrejection', (e) => window.ipc.postMessage('log\\n' + e.reason));\n\
             { const before = console.error; console.error = (...a) => { window.ipc.postMessage('log\\n' + a.join(' ')); before(...a); }; }",
        );
    }
    // Proof of concept (one native window per stack): the page may open
    // blank windows with `window.open`, which wry gives a real window and a
    // web view sharing the page's scripts, so the page draws a stack into
    // it. Nothing else may open a window (a site in a browser part, say).
    let builder = builder.with_new_window_req_handler(|url, _| {
        if url == "about:blank" {
            wry::NewWindowResponse::Allow
        } else {
            wry::NewWindowResponse::Deny
        }
    });
    let proxy = event_loop.create_proxy();
    let builder = builder.with_html(html).with_ipc_handler(move |request| {
        // XT_APP_DEBUG=1 shows what the page says, for checking a build.
        if debug {
            eprintln!("xt-app: page says {:?}", request.body());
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
    };
    // The standard menus (on a Mac), until the page sends the stack's.
    desktop.show_menus(&[]);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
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
            Event::UserEvent(Wake::Message(body)) => events.message(&body, &mut desktop, &page),
            #[cfg(not(target_os = "windows"))]
            Event::UserEvent(Wake::Menu(id)) => events.menu_chosen(&id, &page),
            Event::UserEvent(Wake::Script(script)) => {
                let _ = webview.evaluate_script(&script);
            }
            _ => {}
        }
    })
}
