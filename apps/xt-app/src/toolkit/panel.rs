//! The slim title bar of a palette on macOS (STA-30).
//!
//! A Mac palette has a lower title bar with smaller buttons than a document
//! window has. AppKit gives it only to its own kind of window for that, an
//! `NSPanel`, and `tao` makes every window an `NSWindow`.
//!
//! Every Objective-C object starts with a message to its class, `alloc`,
//! which gives the empty object, and one to that object, `init`, which fills
//! it in. This module answers `alloc` for `tao`'s window class: while
//! `building` makes a palette, with an empty panel. All that follows, in
//! `tao` and in AppKit, is as for any window. (Changing the class of a
//! window already made is the usual trick, but it crashes when the window
//! closes: AppKit has by then noted what it watches under the first class.)
//!
//! This is the app's one file with `unsafe`: Rust can't check that the
//! object given is what `tao` takes it for. `ready` checks what can be
//! checked, and otherwise palettes keep the ordinary title bar. **Look at
//! this file again when `tao` is updated** (it is pinned in `Cargo.toml`).

use std::cell::{Cell, OnceCell};
use std::ffi::CStr;
use std::sync::atomic::AtomicBool;

use objc2::ffi::class_addMethod;
use objc2::runtime::{AnyClass, AnyObject, Imp, NSZone, Sel};
use objc2::{define_class, msg_send, sel, ClassType};
use objc2_app_kit::{NSPanel, NSResponder, NSWindow, NSWindowStyleMask};
use objc2_foundation::NSObject;

/// The name `tao` gives its window class.
const TAO_WINDOW: &CStr = c"TaoWindow";

define_class!(
    // SAFETY: NSPanel allows subclasses, and this one isn't dropped.
    #[unsafe(super(NSPanel, NSWindow, NSResponder, NSObject))]
    #[thread_kind = objc2::MainThreadOnly]
    #[name = "XTPalettePanel"]
    // `tao` keeps one such flag at the end of its window objects, which
    // stays there: this class must have room for it.
    #[ivars = AtomicBool]
    struct PalettePanel;

    impl PalettePanel {
        // As `tao`'s windows: a palette's fields can be typed in.
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool {
            true
        }

        // A palette that a script made an ordinary window is still a panel.
        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main(&self) -> bool {
            true
        }
    }
);

thread_local! {
    /// Whether the next window is to be a panel.
    static WANTED: Cell<bool> = const { Cell::new(false) };
    /// Whether `tao`'s class was as expected and now asks `alloc`.
    static READY: OnceCell<bool> = const { OnceCell::new() };
}

/// Run `build`, which makes one window with `tao`, so that it is a panel.
/// Whether it is comes with it.
pub fn building<T>(build: impl FnOnce() -> T) -> (T, bool) {
    if !READY.with(|r| *r.get_or_init(ready)) {
        return (build(), false);
    }
    WANTED.set(true);
    let built = build();
    // `alloc` takes the wish when it grants it.
    let granted = !WANTED.replace(false);
    (built, granted)
}

/// See that `tao`'s window class is what this module expects, and have it
/// ask `alloc` here from now on. The app's first window is made before this,
/// so the class is there.
fn ready() -> bool {
    let panel = PalettePanel::class();
    let known = AnyClass::get(TAO_WINDOW).filter(|tao| {
        tao.superclass() == Some(NSWindow::class())
            && tao.instance_size() == panel.instance_size()
            && flag_place(tao).is_some_and(|at| Some(at) == flag_place(panel))
    });
    let Some(tao) = known else {
        eprintln!("xt-app: palettes keep an ordinary title bar: tao's windows aren't as expected");
        return false;
    };
    type Alloc = unsafe extern "C-unwind" fn(&AnyClass, Sel) -> *mut AnyObject;
    let class_methods: *const AnyClass = tao.metaclass();
    // SAFETY: `alloc` below has the signature every `alloc` has ("@@:": an
    // object back, for a class and a selector), and an `Imp` is a function
    // pointer whose signature is told so. The class has no `alloc` of its
    // own yet, or this adds nothing and gives false.
    unsafe {
        let imp = std::mem::transmute::<Alloc, Imp>(alloc);
        class_addMethod(class_methods.cast_mut(), sel!(alloc), imp, c"@@:".as_ptr()).as_bool()
    }
}

/// Where a class made with `define_class!` keeps what it adds: `tao`'s one
/// flag, and the room for it here. AppKit's own parts of the object come
/// first, so the same place in both means a panel has nothing where `tao`
/// writes. (The sizes alone don't say so: they are rounded up, and small
/// parts fit in what the rounding leaves, as on macOS 26.)
fn flag_place(class: &AnyClass) -> Option<isize> {
    Some(class.instance_variable(c"ivars")?.offset())
}

/// `alloc` for `tao`'s window class.
///
/// SAFETY of the empty panel in place of the empty window: a panel is a
/// window with nothing more in the object, and `PalettePanel` has room for
/// `tao`'s one flag in the same place (`ready` checked), so every
/// method `tao` and `wry` call is there and finds what it needs. `tao`'s own
/// methods for the class only say whether the window can have the keyboard,
/// as `PalettePanel`'s do, and let its background drag it, which no window
/// here uses. The flag has nothing to free when the window goes.
unsafe extern "C-unwind" fn alloc(class: &AnyClass, _: Sel) -> *mut AnyObject {
    if WANTED.replace(false) {
        // SAFETY: as above.
        return unsafe { msg_send![PalettePanel::class(), alloc] };
    }
    // What NSObject's `alloc` does.
    let zone: *mut NSZone = std::ptr::null_mut();
    // SAFETY: an empty object of the class asked for.
    unsafe { msg_send![class, allocWithZone: zone] }
}

/// The title bar's style, slim or not.
pub fn titled(slim: bool) -> NSWindowStyleMask {
    let utility = if slim {
        NSWindowStyleMask::UtilityWindow
    } else {
        NSWindowStyleMask::empty()
    };
    NSWindowStyleMask::Titled | utility
}

#[cfg(test)]
mod tests {
    use super::*;

    define_class!(
        // SAFETY: NSWindow allows subclasses, and this one isn't dropped.
        #[unsafe(super(NSWindow, NSResponder, NSObject))]
        #[thread_kind = objc2::MainThreadOnly]
        #[name = "XTWindowAsTaoMakesIt"]
        #[ivars = AtomicBool]
        struct AsTao;
    );

    #[test]
    fn a_panel_has_room_for_the_flag_where_tao_keeps_it() {
        // STA-30: or `ready` would leave every palette as it was.
        let (window, panel) = (AsTao::class(), PalettePanel::class());
        assert!(flag_place(window).is_some());
        assert_eq!(flag_place(window), flag_place(panel));
        assert_eq!(window.instance_size(), panel.instance_size());
    }
}
