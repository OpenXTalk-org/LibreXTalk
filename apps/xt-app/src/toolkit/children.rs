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
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSFloatingWindowLevel, NSModalPanelWindowLevel, NSNormalWindowLevel, NSPopUpMenuWindowLevel,
};
use objc2_app_kit::{NSWindow, NSWindowStyleMask};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event_loop::EventLoopWindowTarget;
use tao::platform::macos::WindowExtMacOS;
use tao::window::{Window, WindowBuilder, WindowId};
use wry::{
    BackgroundThrottlingPolicy, NewWindowFeatures, NewWindowResponse, WebView, WebViewBuilder,
    WebViewBuilderExtMacos, WebViewExtMacOS,
};

use super::{panel, StackWindow, WindowKind};

pub struct Child {
    window: Window,
    webview: WebView,
    /// Where the page asked for it: left, top, width, height.
    asked: [f64; 4],
    /// The page's number for it, once the page has said.
    seq: Option<u64>,
    kind: WindowKind,
    /// Whether it can have a palette's slim title bar (STA-30).
    panel: bool,
    hides: bool,
    floats: bool,
    /// The content's place and size last set or seen, rounded, so a place
    /// the person dragged it to isn't sent back to it.
    content: String,
    /// The places and sizes the person dragged it through and the app told
    /// the page of, oldest first. While a drag goes on, the page answers
    /// each one late; setting the window to one of those would pull it back
    /// against the drag, so they are only remembered as seen (STA-16).
    reported: Vec<String>,
    resizable: bool,
    limits: ([f64; 2], [f64; 2]),
    /// Where the app is putting the window for the page (STA-16).
    placing: Option<Placing>,
    /// Where the page asked for the window while the person was resizing
    /// it: placed once they let go. Placed at once, it fought the drag,
    /// and a stack that fits itself to its contents (the Tools palette)
    /// flickered between its size and the drag's (STA-16).
    held: Option<[f64; 4]>,
}

/// The app putting a window somewhere for the page. The system moves a
/// window at once but sizes it a moment later, so on the way it is at the
/// new place with the old size (or the other way round). That is the app's
/// own doing, not the person's, and isn't reported: it would set the stack
/// back to its old size. Anything else is the person's, and is.
struct Placing {
    /// Where it was and where it goes, as "left,top,width,height".
    from: String,
    to: String,
    since: Instant,
}

/// The windows the app made for the page, shared with the handler `wry`
/// calls when the page opens one.
pub type Children = Rc<RefCell<Vec<Child>>>;

/// Make a window for a `window.open` of the page (STA-12): only for a blank
/// page (STA-13). `wants_panel`: the page said it is for a palette or a
/// menu (STA-30).
pub fn open<T: 'static>(
    target: &EventLoopWindowTarget<T>,
    children: &Children,
    url: &str,
    wants_panel: bool,
    features: NewWindowFeatures,
) -> NewWindowResponse {
    if url != "about:blank" {
        return NewWindowResponse::Deny;
    }
    let size = features.size.unwrap_or(LogicalSize::new(400.0, 300.0));
    let at = features
        .position
        .unwrap_or(LogicalPosition::new(100.0, 100.0));
    let build = || {
        WindowBuilder::new()
            .with_inner_size(LogicalSize::new(size.width, size.height))
            .with_position(LogicalPosition::new(at.x, at.y))
            .build(target)
    };
    let (window, panel) = if wants_panel {
        panel::building(build)
    } else {
        (build(), false)
    };
    let window = match window {
        Ok(window) => window,
        Err(e) => {
            eprintln!("xt-app: can't open a window: {e}");
            return NewWindowResponse::Deny;
        }
    };
    // It must share the page's configuration, so the page can draw in it.
    // The first click on a window behind another presses what it is on, as
    // on a Mac palette, instead of only bringing the window forward.
    let built = WebViewBuilder::new()
        .with_webview_configuration(features.opener.target_configuration)
        .with_background_throttling(BackgroundThrottlingPolicy::Disabled)
        .with_accept_first_mouse(true)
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
        panel,
        hides: false,
        floats: false,
        content: String::new(),
        reported: Vec::new(),
        resizable: true,
        limits: ([0.0; 2], [0.0; 2]),
        placing: None,
        held: None,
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
    if child.kind != w.kind || child.hides != w.hides || child.floats != w.floats {
        // WIN-53: back to the frame, the menu bar, and the Dock it had,
        // before its next kind is set.
        if child.kind == WindowKind::Fullscreen {
            child.window.set_simple_fullscreen(false);
            child.content = String::new();
        }
        child.kind = w.kind;
        child.hides = w.hides;
        child.floats = w.floats;
        set_kind(child);
    }
    if w.kind == WindowKind::Fullscreen {
        // The screen it is on is its place and size. Its limits come back
        // with its next kind.
        child.held = None;
        child.reported.clear();
        return;
    }
    if child.resizable != w.resizable || child.limits != (w.min, w.max) {
        child.resizable = w.resizable;
        child.limits = (w.min, w.max);
        set_limits(child);
    }
    let content = rounded(w.content);
    // The page's latest wish replaces one held during a resize.
    child.held = None;
    if caught_up(&mut child.reported, &content) {
        return;
    }
    if child.webview.ns_window().inLiveResize() {
        child.held = Some(w.content);
        return;
    }
    put(child, w.content);
}

/// Put the window where the page wants it, unless it is there.
fn put(child: &mut Child, rect: [f64; 4]) {
    let content = rounded(rect);
    if content != child.content {
        child.placing = Some(Placing {
            from: child.content.clone(),
            to: content.clone(),
            since: Instant::now(),
        });
        child.content = content;
        place(child, rect);
    }
}

/// Places the windows held during a resize whose person has let go
/// (STA-16). Whether any is still held, so the event loop looks again soon:
/// letting go of a resize sends no event of its own.
pub fn release_held(children: &Children) -> bool {
    let mut children = children.borrow_mut();
    let mut still = false;
    for child in children.iter_mut() {
        let Some(rect) = child.held else { continue };
        if child.webview.ns_window().inLiveResize() {
            still = true;
        } else {
            child.held = None;
            put(child, rect);
        }
    }
    still
}

/// Whether `content`, from the page, is a place the person dragged the
/// window through, which the page has only now caught up with: then it is
/// not sent back to the window, and the places before it are forgotten.
/// Once the page has the last one, the drag is over (STA-16).
fn caught_up(reported: &mut Vec<String>, content: &str) -> bool {
    let Some(at) = reported.iter().position(|r| r == content) else {
        return false;
    };
    reported.drain(..=at);
    true
}

/// How long the app waits for a window it placed to get there. The system
/// may not let it (a size past the screen), and then the person's own moves
/// must be heard again.
const SETTLE: Duration = Duration::from_millis(500);

/// Whether the window at `now` is on its way to where the app is putting
/// it (`placing`): the new place with the old size, or the old place with
/// the new size. Then the move is the app's own and isn't reported.
/// Arriving, anything else (the person moving it), or waiting too long ends
/// the placing.
fn settling(placing: &mut Option<Placing>, now: &str, at: Instant) -> bool {
    let Some(p) = placing else {
        return false;
    };
    // "left,top" and "width,height" of a rounded rect.
    let halves = |r: &str| {
        let parts: Vec<&str> = r.split(',').collect();
        (
            parts.get(..2).map(|p| p.join(",")),
            parts.get(2..).map(|p| p.join(",")),
        )
    };
    let ((now_at, now_size), (from_at, from_size), (to_at, to_size)) =
        (halves(now), halves(&p.from), halves(&p.to));
    // Where it was is never on the way: when only the size (or only the
    // place) changes, "the new place with the old size" is where it was,
    // and the window back there is the person's doing (a drag on an edge
    // the system goes on with), which must be heard.
    let half_way = now != p.from
        && ((now_at == to_at && now_size == from_size)
            || (now_at == from_at && now_size == to_size));
    let on_the_way = half_way && at.duration_since(p.since) < SETTLE;
    let arrived = now == p.to;
    if !on_the_way {
        *placing = None;
    }
    // Arriving is the app's own move too: the page already has that place.
    on_the_way || arrived
}

/// Whether the person may resize the window, and how far (WIN-20): the
/// system stops the drag there, so the stack's geometry never has to undo
/// it.
fn set_limits(child: &Child) {
    let backdrop = child.kind == WindowKind::Backdrop;
    child.window.set_resizable(child.resizable && !backdrop);
    let ([min_w, min_h], [max_w, max_h]) = child.limits;
    let min = (min_w > 0.0 || min_h > 0.0).then(|| LogicalSize::new(min_w, min_h));
    child.window.set_min_inner_size(min);
    // A limit on one side only: the other is as large as any screen.
    let most = |n: f64| if n > 0.0 { n } else { 100_000.0 };
    let max = (max_w > 0.0 || max_h > 0.0).then(|| LogicalSize::new(most(max_w), most(max_h)));
    child.window.set_max_inner_size(max);
}

/// The title bar for the window's kind: none, an ordinary one, or a
/// palette's slim one (STA-30). Set here at once, not with `tao`'s
/// `set_decorations`, which does it a moment later and would take the slim
/// bar away again.
fn set_frame(child: &mut Child, ns: &NSWindow) {
    let bare = matches!(child.kind, WindowKind::Backdrop | WindowKind::Menu);
    let slim = has_slim_bar(child);
    let style = if bare {
        NSWindowStyleMask::Borderless
    } else {
        panel::titled(slim) | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable
    };
    // `set_limits` sees to this one.
    let style = style | (ns.styleMask() & NSWindowStyleMask::Resizable);
    if ns.styleMask() != style {
        ns.setStyleMask(style);
        // A new frame forgets what has the keyboard.
        ns.makeFirstResponder(Some(&child.webview.webview()));
        // The window kept its outer size, so its content has another now.
        child.content = String::new();
    }
}

fn has_slim_bar(child: &Child) -> bool {
    child.panel && child.kind == WindowKind::Palette
}

/// How far a palette's title bar reaches past its content (WIN-16).
pub fn palette_frame(mtm: MainThreadMarker) -> [f64; 4] {
    [0.0, title_height(true, mtm), 0.0, 0.0]
}

fn title_height(slim: bool, mtm: MainThreadMarker) -> f64 {
    let content = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(200.0, 200.0));
    let frame = NSWindow::frameRectForContentRect_styleMask(content, panel::titled(slim), mtm);
    frame.size.height - content.size.height
}

/// The system's side of each kind (STA-17, BDR-1).
fn set_kind(child: &mut Child) {
    let ns = child.webview.ns_window();
    let backdrop = child.kind == WindowKind::Backdrop;
    if child.kind == WindowKind::Fullscreen {
        // WIN-53. At the ordinary level, so palettes, modal stacks, and
        // the system's alerts are still in front of it.
        ns.setLevel(NSNormalWindowLevel);
        ns.setHidesOnDeactivate(false);
        // A stack's largest size mustn't hold it back.
        child.window.set_max_inner_size(None::<LogicalSize<f64>>);
        child.window.set_simple_fullscreen(true);
        ns.makeFirstResponder(Some(&child.webview.webview()));
        return;
    }
    set_frame(child, &ns);
    set_limits(child);
    ns.setHasShadow(!backdrop);
    ns.setMovable(!backdrop);
    let (level, hides) = match child.kind {
        WindowKind::Normal | WindowKind::Fullscreen => (NSNormalWindowLevel, false),
        // Above the stacks while the app is in front; hidden while another
        // program is, so it never covers that program's windows.
        WindowKind::Palette => (NSFloatingWindowLevel, !child.floats),
        WindowKind::Modal => (NSModalPanelWindowLevel, true),
        WindowKind::Menu => (NSPopUpMenuWindowLevel, true),
        // Behind every other window; hidden while another program is in
        // front if the hideBackdrop says so (BDR-2).
        WindowKind::Backdrop => (NSNormalWindowLevel - 1, child.hides),
    };
    ns.setLevel(level);
    ns.setHidesOnDeactivate(hides);
}

/// Put the window's content at `[left, top, width, height]`: the system
/// places the whole window, with its title bar. The bar's height is worked
/// out from the window's kind, not measured: a window just made a menu
/// (MNU-28), or a palette once torn off, still has its old frame for a
/// moment.
fn place(child: &Child, [x, y, width, height]: [f64; 4]) {
    let window = &child.window;
    window.set_inner_size(LogicalSize::new(width, height));
    let above = match child.kind {
        WindowKind::Menu | WindowKind::Backdrop => 0.0,
        _ => title_height(has_slim_bar(child), child.webview.ns_window().mtm()),
    };
    window.set_outer_position(LogicalPosition::new(x, y - above));
}

fn rounded(r: [f64; 4]) -> String {
    r.map(|n| format!("{n:.0}")).join(",")
}

/// The page's number for this system window, if it is one of the stacks'.
pub fn seq_of(children: &Children, id: WindowId) -> Option<u64> {
    let children = children.borrow();
    children.iter().find(|c| c.window.id() == id)?.seq
}

/// The top left corner of a window's content on the screen (MNU-32).
pub fn corner(children: &Children, seq: u64) -> Option<[f64; 2]> {
    let children = children.borrow();
    let child = children.iter().find(|c| c.seq == Some(seq))?;
    let at = child.window.inner_position().ok()?;
    let at = at.to_logical::<f64>(child.window.scale_factor());
    Some([at.x, at.y])
}

/// Where a window's content is now, after the person moved or resized it:
/// remembered, so it isn't sent back, and given as "left,top,width,height".
pub fn moved(children: &Children, id: WindowId) -> Option<String> {
    let mut children = children.borrow_mut();
    let child = children.iter_mut().find(|c| c.window.id() == id)?;
    let scale = child.window.scale_factor();
    let at = child.window.inner_position().ok()?.to_logical::<f64>(scale);
    // The web view's size, not tao's inner size: wry puts its own view in
    // the window in place of tao's, which then never changes size.
    let size = child.webview.bounds().ok()?.size.to_logical::<f64>(scale);
    let now = rounded([at.x, at.y, size.width, size.height]);
    if settling(&mut child.placing, &now, Instant::now()) {
        return None;
    }
    child.content = now;
    // A drag is many reports; a long one keeps only its latest few.
    if child.reported.len() >= 64 {
        child.reported.remove(0);
    }
    child.reported.push(child.content.clone());
    Some(child.content.clone())
}

/// Open the print dialog on a stack's window (PRN-7).
pub fn print(children: &Children, seq: u64) -> Result<(), String> {
    let children = children.borrow();
    let child = children.iter().find(|c| c.seq == Some(seq));
    let child = child.ok_or("that window has closed")?;
    child.webview.print().map_err(|e| e.to_string())
}

/// Close a window, as the page asks once its stack has closed: dropping it
/// closes it. The close box only asks the page (STA-16), so a stack whose
/// `closeStackRequest` doesn't pass keeps its window.
pub fn close(children: &Children, seq: u64) {
    let mut children = children.borrow_mut();
    // WIN-53: or the menu bar and Dock would stay hidden.
    for child in children.iter().filter(|c| c.seq == Some(seq)) {
        child.window.set_simple_fullscreen(false);
    }
    children.retain(|c| c.seq != Some(seq));
}

#[cfg(test)]
mod tests {
    use super::{caught_up, settling, Placing, SETTLE};
    use std::time::Instant;

    fn placing(from: &str, to: &str, since: Instant) -> Option<Placing> {
        Some(Placing {
            from: from.into(),
            to: to.into(),
            since,
        })
    }

    #[test]
    fn the_apps_own_moves_on_the_way_to_a_new_place_arent_reported() {
        // STA-16: the app moves the window from 100,100,512,342 to
        // 820,560,400,240; the system moves it first and sizes it after, so
        // the new place with the old size is seen on the way.
        let start = Instant::now();
        let mut p = placing("100,100,512,342", "820,560,400,240", start);
        assert!(settling(&mut p, "820,560,512,342", start));
        assert!(settling(&mut p, "820,560,400,240", start), "arrived");
        assert!(p.is_none());
        assert!(
            !settling(&mut p, "830,560,400,240", start),
            "the person's move"
        );
        // A place the system won't allow: after a while, moves count again.
        let mut p = placing("10,10,400,240", "10,10,9999,240", start);
        assert!(!settling(&mut p, "10,10,1500,240", start + SETTLE));
        assert!(p.is_none());
    }

    #[test]
    fn the_person_dragging_while_the_app_places_the_window_is_heard() {
        // The Tools palette sets its own width while the person drags it
        // wider: the person's next sizes are reported at once, not lost.
        let start = Instant::now();
        let mut p = placing("0,25,300,682", "0,25,242,682", start);
        assert!(!settling(&mut p, "0,25,320,682", start));
        assert!(p.is_none());
        // The palette fits itself back to its tools while the person drags
        // its left or top edge; the system puts the window back where the
        // person has it: that is heard, not taken for a step on the way.
        let mut p = placing("120,66,122,682", "120,66,242,682", start);
        assert!(!settling(&mut p, "120,66,122,682", start));
        assert!(p.is_none());
    }

    #[test]
    fn the_page_catching_up_with_a_drag_doesnt_pull_the_window_back() {
        // STA-16: the person dragged through a, b, c; the page answers a,
        // then c, late. Neither moves the window; a script's new place does.
        let mut reported = vec!["a".to_string(), "b".into(), "c".into()];
        assert!(caught_up(&mut reported, "a"));
        assert_eq!(reported, ["b", "c"]);
        assert!(caught_up(&mut reported, "c"));
        assert!(reported.is_empty());
        assert!(!caught_up(&mut reported, "a"), "a script moving it back");
    }
}
