//! The stacks' own system windows on macOS (STA-11, STA-17, BDR-1).
//!
//! The page opens a window for each stack with `window.open`. Rather than
//! let `wry` make that window, the app makes it here, a `tao` window with a
//! web view sharing the page's scripts, and keeps it, so it can set what
//! kind of window it is: a palette floats above the stacks while the app is
//! in front and hides while another program is, as Mac palettes do; a
//! modal window is above those; the backdrop stays behind every window.
//!
//! The page and the app each number nothing at first: the page tells the
//! app where it opened a window and the number it gives it (`seq`), and the
//! app finds the window it made there.

use std::cell::RefCell;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2_app_kit::{NSFloatingWindowLevel, NSModalPanelWindowLevel, NSNormalWindowLevel};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event_loop::EventLoopWindowTarget;
use tao::window::{Window, WindowBuilder, WindowId};
use wry::{
    BackgroundThrottlingPolicy, NewWindowFeatures, NewWindowResponse, WebView, WebViewBuilder,
    WebViewBuilderExtMacos, WebViewExtMacOS,
};

use super::{StackWindow, WindowKind};

pub struct Child {
    window: Window,
    webview: WebView,
    /// Where the page asked for it: left, top, width, height.
    asked: [f64; 4],
    /// The page's number for it, once the page has said.
    seq: Option<u64>,
    kind: WindowKind,
    hides: bool,
    /// The content's place and size last set or seen, rounded, so a place
    /// the person dragged it to isn't sent back to it.
    content: String,
}

/// The windows the app made for the page, shared with the handler `wry`
/// calls when the page opens one.
pub type Children = Rc<RefCell<Vec<Child>>>;

/// Make a window for a `window.open` of the page (STA-12): only for a blank
/// page (STA-13).
pub fn open<T: 'static>(
    target: &EventLoopWindowTarget<T>,
    children: &Children,
    url: &str,
    features: NewWindowFeatures,
) -> NewWindowResponse {
    if url != "about:blank" {
        return NewWindowResponse::Deny;
    }
    let size = features.size.unwrap_or(LogicalSize::new(400.0, 300.0));
    let at = features
        .position
        .unwrap_or(LogicalPosition::new(100.0, 100.0));
    let window = match WindowBuilder::new()
        .with_inner_size(LogicalSize::new(size.width, size.height))
        .with_position(LogicalPosition::new(at.x, at.y))
        .build(target)
    {
        Ok(window) => window,
        Err(e) => {
            eprintln!("xt-app: can't open a window: {e}");
            return NewWindowResponse::Deny;
        }
    };
    // It must share the page's configuration, so the page can draw in it.
    let built = WebViewBuilder::new()
        .with_webview_configuration(features.opener.target_configuration)
        .with_background_throttling(BackgroundThrottlingPolicy::Disabled)
        .build(&window);
    let webview = match built {
        Ok(webview) => webview,
        Err(e) => {
            eprintln!("xt-app: can't start a web view: {e}");
            return NewWindowResponse::Deny;
        }
    };
    let answer = Retained::into_super(webview.webview());
    children.borrow_mut().push(Child {
        window,
        webview,
        asked: [at.x, at.y, size.width, size.height],
        seq: None,
        kind: WindowKind::Normal,
        hides: false,
        content: String::new(),
    });
    NewWindowResponse::Create { webview: answer }
}

/// What the page says a window is now: find it, and set its title, kind,
/// place, and size.
pub fn update(children: &Children, w: StackWindow) {
    let mut children = children.borrow_mut();
    let near = |a: [f64; 4], b: [f64; 4]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1.0);
    let found = children
        .iter()
        .position(|c| c.seq == Some(w.seq))
        .or_else(|| {
            children
                .iter()
                .position(|c| c.seq.is_none() && near(c.asked, w.asked))
        });
    let Some(child) = found.map(|i| &mut children[i]) else {
        return;
    };
    child.seq = Some(w.seq);
    if child.window.title() != w.title {
        child.window.set_title(&w.title);
    }
    if child.kind != w.kind || child.hides != w.hides {
        child.kind = w.kind;
        child.hides = w.hides;
        set_kind(child);
    }
    let content = rounded(w.content);
    if content != child.content {
        child.content = content;
        place(&child.window, w.content);
    }
}

/// The system's side of each kind (STA-17, BDR-1).
fn set_kind(child: &Child) {
    let ns = child.webview.ns_window();
    let backdrop = child.kind == WindowKind::Backdrop;
    child.window.set_decorations(!backdrop);
    child.window.set_resizable(!backdrop);
    ns.setHasShadow(!backdrop);
    ns.setMovable(!backdrop);
    let (level, hides) = match child.kind {
        WindowKind::Normal => (NSNormalWindowLevel, false),
        // Above the stacks while the app is in front; hidden while another
        // program is, so it never covers that program's windows.
        WindowKind::Palette => (NSFloatingWindowLevel, true),
        WindowKind::Modal => (NSModalPanelWindowLevel, true),
        // Behind every other window; hidden while another program is in
        // front if the hideBackdrop says so (BDR-2).
        WindowKind::Backdrop => (NSNormalWindowLevel - 1, child.hides),
    };
    ns.setLevel(level);
    ns.setHidesOnDeactivate(hides);
}

/// Put the window's content at `[left, top, width, height]`: the system
/// places the whole window, with its title bar.
fn place(window: &Window, [x, y, width, height]: [f64; 4]) {
    window.set_inner_size(LogicalSize::new(width, height));
    let scale = window.scale_factor();
    let (Ok(inner), Ok(outer)) = (window.inner_position(), window.outer_position()) else {
        return;
    };
    let left = f64::from(inner.x - outer.x) / scale;
    let above = f64::from(inner.y - outer.y) / scale;
    window.set_outer_position(LogicalPosition::new(x - left, y - above));
}

fn rounded(r: [f64; 4]) -> String {
    r.map(|n| format!("{n:.0}")).join(",")
}

/// The page's number for this system window, if it is one of the stacks'.
pub fn seq_of(children: &Children, id: WindowId) -> Option<u64> {
    let children = children.borrow();
    children.iter().find(|c| c.window.id() == id)?.seq
}

/// Where a window's content is now, after the person moved or resized it:
/// remembered, so it isn't sent back, and given as "left,top,width,height".
pub fn moved(children: &Children, id: WindowId) -> Option<String> {
    let mut children = children.borrow_mut();
    let child = children.iter_mut().find(|c| c.window.id() == id)?;
    let scale = child.window.scale_factor();
    let at = child.window.inner_position().ok()?.to_logical::<f64>(scale);
    let size = child.window.inner_size().to_logical::<f64>(scale);
    child.content = rounded([at.x, at.y, size.width, size.height]);
    Some(child.content.clone())
}

/// Close a window, as the page asks once its stack has closed: dropping it
/// closes it. The close box only asks the page (STA-16), so a stack whose
/// `closeStackRequest` doesn't pass keeps its window.
pub fn close(children: &Children, seq: u64) {
    children.borrow_mut().retain(|c| c.seq != Some(seq));
}
