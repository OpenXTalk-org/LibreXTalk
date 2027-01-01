//! `answer` and `ask` as the system's own alerts on macOS (STA-20):
//! `NSAlert`, from `objc2-app-kit`, whose calls used here are all safe.

use objc2::MainThreadMarker;
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSAlertStyle, NSTextField};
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
    // pictures. macOS has two looks: the program's icon, and with a caution
    // sign for the critical style.
    alert.setAlertStyle(if ask.trouble {
        NSAlertStyle::Critical
    } else {
        NSAlertStyle::Informational
    });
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
