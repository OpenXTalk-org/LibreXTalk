//! The system's file dialogs (STA-5): `rfd`.

use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;
use std::task::{Context, Poll, Wake};
use std::thread::{self, Thread};

use rfd::{
    AsyncFileDialog, AsyncMessageDialog, FileHandle, MessageButtons, MessageDialogResult,
    MessageLevel,
};
use tao::window::Window;

use super::{Chosen, Dialog, DialogKind};

/// W-2: a program that can't start says why in the system's own dialog,
/// before any window exists; it waits for OK, then the program ends.
pub fn fatal(text: &str) {
    rfd::MessageDialog::new()
        .set_level(MessageLevel::Error)
        .set_title("libreXTalk")
        .set_description(text)
        .set_buttons(MessageButtons::Ok)
        .show();
}

/// SHL-2: a warning with Yes and No, in the system's own dialog, waited
/// for on another thread as the file dialogs are. Only Yes gives true.
pub fn confirm(title: &str, text: &str, window: &Window, done: Box<dyn FnOnce(bool) + Send>) {
    let answer = AsyncMessageDialog::new()
        .set_level(MessageLevel::Warning)
        .set_title(title)
        .set_description(text)
        .set_buttons(MessageButtons::YesNo)
        .set_parent(window)
        .show();
    thread::spawn(move || done(wait_for(answer) == MessageDialogResult::Yes));
}

/// Called on the main thread, as the systems require, but it doesn't wait
/// there: the window has to keep drawing while its dialog is open. `rfd`
/// gives a *future*, a value that will be ready later, and another thread
/// waits for that.
pub fn show(ask: Dialog, window: &Window, chosen: Chosen) {
    let mut dialog = AsyncFileDialog::new().set_parent(window);
    if !ask.prompt.is_empty() {
        dialog = dialog.set_title(ask.prompt);
    }
    if !ask.types.is_empty() {
        dialog = dialog.add_filter(ask.types.join(", "), &ask.types);
    }
    if let Some(folder) = ask.folder {
        dialog = dialog.set_directory(folder);
    }
    if let Some(name) = ask.name {
        dialog = dialog.set_file_name(name);
    }
    let one = |f: FileHandle| vec![f.path().to_path_buf()];
    match ask.kind {
        DialogKind::File => finish(dialog.pick_file(), one, chosen),
        DialogKind::Folder => finish(dialog.pick_folder(), one, chosen),
        DialogKind::Save => finish(dialog.save_file(), one, chosen),
        DialogKind::Files => finish(
            dialog.pick_files(),
            |all| all.iter().map(|f| f.path().to_path_buf()).collect(),
            chosen,
        ),
    }
}

fn finish<T: 'static>(
    answer: impl Future<Output = Option<T>> + Send + 'static,
    paths: impl Fn(T) -> Vec<PathBuf> + Send + 'static,
    chosen: Chosen,
) {
    thread::spawn(move || chosen(wait_for(answer).map(paths)));
}

/// Wait for a future on this thread, which sleeps until it is woken.
fn wait_for<F: Future>(future: F) -> F::Output {
    struct Unpark(Thread);
    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let mut future = std::pin::pin!(future);
    let waker = Arc::new(Unpark(thread::current())).into();
    let mut context = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
        thread::park();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_future_is_waited_for() {
        assert_eq!(super::wait_for(async { 7 }), 7);
    }
}
