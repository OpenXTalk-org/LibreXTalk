//! The computer's screens, and the part of each the system leaves free.
//!
//! `tao` knows the screens but not what a menu bar, dock, or taskbar takes,
//! so each system is asked itself. The main screen comes first, and places
//! are from its top left corner.

use tao::window::Window;

use super::Screen;

#[cfg(target_os = "macos")]
pub fn all(_: &Window) -> Vec<Screen> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSScreen;
    use objc2_foundation::NSRect;

    // AppKit answers only on the main thread, where the window lives too.
    let Some(main_thread) = MainThreadMarker::new() else {
        return Vec::new();
    };
    let screens = NSScreen::screens(main_thread);
    // AppKit measures up from the main screen's bottom; scripts measure down
    // from its top.
    let height = screens.iter().next().map_or(0.0, |s| s.frame().size.height);
    let rect = |r: NSRect| {
        let bottom = height - r.origin.y;
        [
            r.origin.x,
            bottom - r.size.height,
            r.origin.x + r.size.width,
            bottom,
        ]
    };
    screens
        .iter()
        .map(|s| Screen {
            rect: rect(s.frame()),
            working: Some(rect(s.visibleFrame())),
            scale: s.backingScaleFactor(),
        })
        .collect()
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn all(window: &Window) -> Vec<Screen> {
    use gtk::gdk::{prelude::MonitorExt, Rectangle};
    use tao::platform::unix::MonitorHandleExtUnix;

    let rect = |r: Rectangle| {
        [
            f64::from(r.x()),
            f64::from(r.y()),
            f64::from(r.x() + r.width()),
            f64::from(r.y() + r.height()),
        ]
    };
    let mut monitors: Vec<_> = window.available_monitors().collect();
    // `false` sorts first.
    monitors.sort_by_key(|m| !m.gdk_monitor().is_primary());
    monitors
        .iter()
        .map(|m| Screen {
            rect: rect(m.gdk_monitor().geometry()),
            working: Some(rect(m.gdk_monitor().workarea())),
            scale: f64::from(m.gdk_monitor().scale_factor()),
        })
        .collect()
}

/// Windows tells what its taskbar takes only through an `unsafe` call, so the
/// page fills that in for the screen it is on.
#[cfg(target_os = "windows")]
pub fn all(window: &Window) -> Vec<Screen> {
    let main = window.primary_monitor();
    let mut monitors: Vec<_> = window.available_monitors().collect();
    monitors.sort_by_key(|m| main.as_ref() != Some(m));
    monitors
        .iter()
        .map(|m| {
            let scale = m.scale_factor();
            let at = m.position().to_logical::<f64>(scale);
            let size = m.size().to_logical::<f64>(scale);
            Screen {
                rect: [at.x, at.y, at.x + size.width, at.y + size.height],
                working: None,
                scale,
            }
        })
        .collect()
}
