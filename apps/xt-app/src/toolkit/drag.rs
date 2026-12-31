//! What follows the pointer in a drag on macOS (DRG-10): a small window of
//! its own, over every window, which the mouse goes through. A stack's own
//! window could only show it inside itself.
//!
//! One window is made at the first drag and kept for the next ones.

use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSCursor, NSEvent, NSImage, NSImageView, NSPopUpMenuWindowLevel,
    NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{NSData, NSPoint, NSRect, NSSize};

use super::DragImage;

/// How far from the pointer the picture is, as the page has it.
const BESIDE: f64 = 10.0;

#[derive(Default)]
pub struct DragWindow(Option<Retained<NSWindow>>);

impl DragWindow {
    pub fn update(&mut self, what: DragImage) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        match what {
            DragImage::Show { png, size } => self.show(&png, size, mtm),
            DragImage::Follow { cursor } => {
                self.follow();
                // The web view sets it only over its own window.
                if let Some(cursor) = named(&cursor) {
                    cursor.set();
                }
            }
            DragImage::End => {
                if let Some(window) = &self.0 {
                    window.orderOut(None);
                }
                NSCursor::arrowCursor().set();
            }
        }
    }

    fn show(&mut self, png: &[u8], [width, height]: [f64; 2], mtm: MainThreadMarker) {
        let size = NSSize::new(width, height);
        let Some(image) = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(png)) else {
            return;
        };
        // Its pixels are for a sharp screen: more of them than its size.
        image.setSize(size);
        let window = self.0.get_or_insert_with(|| blank(mtm));
        window.setContentSize(size);
        window.setContentView(Some(&NSImageView::imageViewWithImage(&image, mtm)));
        self.follow();
        if let Some(window) = &self.0 {
            window.orderFrontRegardless();
        }
    }

    /// To where the pointer is by now, which is later than where the page
    /// heard it was.
    fn follow(&self) {
        if let Some(window) = &self.0 {
            // The Mac counts from the bottom of the screen up.
            let at = NSEvent::mouseLocation();
            window.setFrameTopLeftPoint(NSPoint::new(at.x + BESIDE, at.y - BESIDE));
        }
    }
}

/// A see-through window with no frame, which takes no clicks.
fn blank(mtm: MainThreadMarker) -> Retained<NSWindow> {
    let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
    // SAFETY: an ordinary `init` of a window just allocated, on the main
    // thread (`mtm`), with values of the types it declares.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            rect,
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            true,
        )
    };
    // SAFETY: only `Retained` frees it then, once, if it is ever closed.
    unsafe { window.setReleasedWhenClosed(false) };
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setHasShadow(false);
    window.setIgnoresMouseEvents(true);
    window.setAlphaValue(0.85);
    window.setLevel(NSPopUpMenuWindowLevel);
    window
}

/// The Mac's cursor for a CSS one's name (DRG-11); none for a picture, which
/// the web view shows over its own window.
fn named(css: &str) -> Option<Retained<NSCursor>> {
    Some(match css {
        "copy" => NSCursor::dragCopyCursor(),
        "alias" => NSCursor::dragLinkCursor(),
        "not-allowed" => NSCursor::operationNotAllowedCursor(),
        "grabbing" => NSCursor::closedHandCursor(),
        "crosshair" => NSCursor::crosshairCursor(),
        "pointer" => NSCursor::pointingHandCursor(),
        "text" => NSCursor::IBeamCursor(),
        "default" => NSCursor::arrowCursor(),
        _ => return None,
    })
}
