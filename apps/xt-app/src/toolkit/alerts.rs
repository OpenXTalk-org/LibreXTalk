//! `answer` and `ask` as the system's own alerts on macOS (STA-20):
//! `NSAlert`, from `objc2-app-kit`, whose calls used here are safe but one.

use objc2::rc::Retained;
use objc2::{sel, AnyThread, ClassType, MainThreadMarker};
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSAlertStyle, NSImage, NSTextField};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::{Alert, Answered};

/// Show the alert and wait for the person. The system runs its own event
/// loop meanwhile, so the windows behind it still draw, but the app takes
/// no other clicks until it closes: it is app-modal, as `answer` and `ask`
/// are in every xTalk (STA-17).
pub fn show(ask: Alert) -> Option<Answered> {
    // Only the main thread may show windows; the event loop calls us there.
    let mtm = MainThreadMarker::new()?;
    let alert = NSAlert::new(mtm);
    alert.setMessageText(&NSString::from_str(&ask.prompt));
    // DLG-5 (maintainer, 2027-01-01): a system alert has the system's own
    // pictures. AppKit gives only a caution sign, its critical style; the
    // others are read from the system, and where a later macOS hasn't one,
    // the alert shows the program's icon, as any does.
    if ask.kind == "warning" {
        alert.setAlertStyle(NSAlertStyle::Critical);
    }
    if let Some(image) = system_picture(&ask.kind) {
        // SAFETY: the call is marked unsafe as its binding can't say whether
        // no picture (`None`) is allowed; this always gives one, on the main
        // thread, and the alert keeps it.
        unsafe { alert.setIcon(Some(&image)) };
    }
    // NSAlert makes the first button added the default (Return), as the
    // page's dialog does with the first button (DLG-1).
    for label in &ask.buttons {
        alert.addButtonWithTitle(&NSString::from_str(label));
    }
    let field = ask.field.as_deref().map(|text| {
        let field = NSTextField::textFieldWithString(&NSString::from_str(text), mtm);
        field.setFrame(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(260.0, 24.0),
        ));
        alert.setAccessoryView(Some(&field));
        alert.window().setInitialFirstResponder(Some(&field));
        field
    });
    // The buttons answer 1000, 1001, and so on, in the order added.
    let pressed = alert.runModal() - NSAlertFirstButtonReturn;
    Some(Answered {
        button: usize::try_from(pressed).unwrap_or(0),
        text: field.map(|f| f.stringValue().to_string()),
    })
}

/// macOS's picture for a kind of alert: what became of the classic Mac's
/// stop and note alerts, and the question mark of its symbols, which is dark
/// or light as the alert is (the older one can't be seen in dark mode).
fn system_picture(kind: &str) -> Option<Retained<NSImage>> {
    let name = match kind {
        "error" => "AlertStopIcon",
        "information" => "AlertNoteIcon",
        "question" => return symbol("questionmark.circle"),
        _ => return None,
    };
    let path =
        format!("/System/Library/CoreServices/CoreTypes.bundle/Contents/Resources/{name}.icns");
    NSImage::initWithContentsOfFile(NSImage::alloc(), &NSString::from_str(&path))
}

/// One of the system's symbols, which macOS 11 and later have. It is a
/// drawing, so it stays sharp at an alert's size.
fn symbol(name: &str) -> Option<Retained<NSImage>> {
    if !NSImage::class()
        .metaclass()
        .responds_to(sel!(imageWithSystemSymbolName:accessibilityDescription:))
    {
        return None;
    }
    let name = NSString::from_str(name);
    let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(&name, None)?;
    image.setSize(NSSize::new(64.0, 64.0));
    Some(image)
}

#[cfg(test)]
mod tests {
    use super::system_picture;

    #[test]
    fn macos_has_a_picture_for_each_kind() {
        // DLG-5. A warning is the critical style, and a plain alert has none.
        let has = ["error", "information", "question", "warning", ""]
            .map(|kind| system_picture(kind).is_some());
        assert_eq!(has, [true, true, true, false, false]);
    }
}
