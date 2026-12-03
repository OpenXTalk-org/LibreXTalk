//! What the program does for the stack's page (STA-5, STA-6), whatever the
//! toolkit. `web/native.mjs` is the page's half.
//!
//! The page sends JSON, such as `{"key": ..., "id": 3, "op": "read",
//! "path": "/tmp/a.txt"}`, and is answered by running
//! `xtNative.reply(3, {ok: true, value: ...})` in it.
//!
//! **The key:** a browser part can show any web site, and a site shown in
//! one can also post messages to this program. So the program makes up a key
//! each time it starts and writes it into the stack's own page, where a
//! browser part (a sandboxed frame) can't read it. Requests without the key
//! are ignored.

use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::thread;

use xt_core::Value;

use crate::json::{field, js_array, js_string, list};
use crate::toolkit::{Dialog, DialogKind, Events, Page, Toolkit, MENUS};
use crate::{files, fonts, menu};

/// A key nobody can guess. Rust seeds its hash maps from the system's random
/// numbers, so two of those hashers give it without another crate.
pub fn new_key() -> String {
    let part = || {
        std::collections::hash_map::RandomState::new()
            .build_hasher()
            .finish()
    };
    format!("{:016x}{:016x}", part(), part())
}

/// Write the key into the stack's page, before any of its own scripts.
pub fn give_key(page: &str, key: &str) -> String {
    let script =
        format!("<head><script>window.xtNativeApp={{key:\"{key}\",menus:\"{MENUS}\"}};</script>");
    page.replacen("<head>", &script, 1)
}

/// The script that gives the page its answer. `Ok` holds JavaScript.
fn reply(id: u64, answer: Result<String, String>) -> String {
    let answer = match answer {
        Ok(value) => format!("{{ok:true,value:{value}}}"),
        Err(e) => format!("{{ok:false,error:{}}}", js_string(&e)),
    };
    format!("window.xtNative?.reply({id},{answer})")
}

/// `fit`, the title, the width, the height, each on its own line.
fn read_fit(body: &str) -> Option<(&str, f64, f64)> {
    let mut lines = body.strip_prefix("fit\n")?.lines();
    let title = lines.next()?;
    let width = lines.next()?.trim().parse().ok()?;
    let height = lines.next()?.trim().parse().ok()?;
    Some((title, width, height))
}

/// The dialog a request describes: `answer file` and its relatives (DLG-1).
fn read_dialog(request: &Value, is_folder: impl Fn(&Path) -> bool) -> Option<Dialog> {
    let kind = match field(request, "form") {
        "answer file" => DialogKind::File,
        "answer files" => DialogKind::Files,
        "answer folder" => DialogKind::Folder,
        "ask file" => DialogKind::Save,
        _ => return None,
    };
    // The suggestion is a folder to start in, a file there, or just a name.
    let default = files::local_path(field(request, "default"));
    let (folder, name) = if is_folder(&default) {
        (Some(default), None)
    } else {
        let name = default.file_name().map(|n| n.to_string_lossy().into());
        let folder = default.parent().filter(|p| is_folder(p));
        (folder.map(PathBuf::from), name)
    };
    let types = list(request.as_array().and_then(|a| a.get("types")));
    Some(Dialog {
        kind,
        prompt: field(request, "prompt").to_string(),
        folder,
        name: name.filter(|_| kind == DialogKind::Save),
        types: types.iter().map(|t| t.text().to_string()).collect(),
    })
}

pub struct App {
    pub key: String,
}

impl App {
    fn request(&self, body: &str, request: Value, toolkit: &mut dyn Toolkit, page: &Page) {
        let id = field(&request, "id").parse().unwrap_or(0);
        let page = page.clone();
        match field(&request, "op") {
            "menubar" => {
                let menus = list(request.as_array().and_then(|a| a.get("menus")));
                toolkit.show_menus(&menu::read(&menus));
            }
            "dialog" => match read_dialog(&request, Path::is_dir) {
                Some(dialog) => toolkit.show_dialog(
                    dialog,
                    Box::new(move |paths| {
                        // The paths, one a line; null when cancelled.
                        let value = match paths {
                            Some(all) => {
                                let all: Vec<String> =
                                    all.iter().map(|p| files::script_path(p)).collect();
                                js_string(&all.join("\n"))
                            }
                            None => "null".to_string(),
                        };
                        page(reply(id, Ok(value)));
                    }),
                ),
                None => page(reply(id, Err("This app can't show that dialog".into()))),
            },
            // On another thread, so a slow disk doesn't hold up the window.
            // The engine's values can't move between threads, so that thread
            // gets the text and reads it again.
            op if files::handles(op) => {
                let body = body.to_string();
                thread::spawn(move || {
                    let answer = xt_core::json::from_json(&body)
                        .map_err(|e| e.to_string())
                        .and_then(|request| files::answer(&request));
                    page(reply(id, answer));
                });
            }
            op => page(reply(id, Err(format!("This app can't do \"{op}\"")))),
        }
    }
}

impl Events for App {
    fn message(&mut self, body: &str, toolkit: &mut dyn Toolkit, page: &Page) {
        if let Some((title, width, height)) = read_fit(body) {
            toolkit.fit(title, width, height);
        } else if body == "fonts" {
            // The page wants the installed fonts (FNT-1).
            let page = page.clone();
            thread::spawn(move || {
                page(format!("window.xtSetFonts?.({})", js_array(&fonts::load())));
            });
        } else if let Ok(request) = xt_core::json::from_json(body) {
            if field(&request, "key") == self.key {
                self.request(body, request, toolkit, page);
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn menu_chosen(&mut self, id: &str, page: &Page) {
        if let Some((menu, line)) = menu::chosen(id) {
            let (menu, line) = (js_string(menu), js_string(line));
            page(format!("window.xtNative?.menu({menu},{line})"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolkit::Chosen;
    use std::sync::{Arc, Mutex};

    /// A toolkit that only writes down what it was asked (TLK-1).
    #[derive(Default)]
    struct Fake(Vec<String>);

    impl Toolkit for Fake {
        fn fit(&mut self, title: &str, width: f64, height: f64) {
            self.0.push(format!("fit {title} {width} {height}"));
        }
        fn show_menus(&mut self, menus: &[menu::Menu]) {
            self.0.push(format!("menus {}", menus.len()));
        }
        fn show_dialog(&mut self, dialog: Dialog, chosen: Chosen) {
            self.0.push(format!("dialog {:?}", dialog.kind));
            chosen(Some(vec!["/a".into(), "/b".into()]));
        }
    }

    /// What the toolkit was asked, and the scripts run in the page.
    fn send(body: &str) -> (Vec<String>, Vec<String>) {
        let scripts = Arc::new(Mutex::new(Vec::new()));
        let seen = scripts.clone();
        let page: Page = Arc::new(move |s| seen.lock().unwrap().push(s));
        let mut fake = Fake::default();
        App { key: "k".into() }.message(body, &mut fake, &page);
        let scripts = scripts.lock().unwrap().clone();
        (fake.0, scripts)
    }

    #[test]
    fn the_page_fit_message() {
        assert_eq!(send("fit\nGame\n320\n240").0, ["fit Game 320 240"]);
        assert!(send("fit\nGame\nwide\n240").0.is_empty());
        assert!(send("other").0.is_empty());
    }

    #[test]
    fn only_requests_with_the_key_are_answered() {
        let dialog = r#"{"key":"k","id":3,"op":"dialog","form":"answer files"}"#;
        let (asked, scripts) = send(dialog);
        assert_eq!(asked, ["dialog Files"]);
        assert_eq!(
            scripts,
            [r#"window.xtNative?.reply(3,{ok:true,value:"/a\u000a/b"})"#]
        );
        let (asked, scripts) = send(&dialog.replace("\"k\"", "\"guess\""));
        assert!(asked.is_empty() && scripts.is_empty());
        let (asked, scripts) = send(&dialog.replace("\"key\":\"k\",", ""));
        assert!(asked.is_empty() && scripts.is_empty());
        assert_ne!(new_key(), new_key());
    }

    #[test]
    fn menus_and_unknown_requests() {
        let menus = r#"{"key":"k","op":"menubar","menus":[{"title":"File","items":[]}]}"#;
        assert_eq!(send(menus).0, ["menus 1"]);
        let (_, scripts) = send(r#"{"key":"k","id":4,"op":"explode"}"#);
        assert!(scripts[0].contains("reply(4,{ok:false"));
    }

    #[test]
    fn the_page_gets_the_key_before_its_scripts() {
        let page = give_key("<html><head><script>x</script></head></html>", "abc");
        assert!(page.starts_with("<html><head><script>window.xtNativeApp={key:\"abc\""));
    }

    #[test]
    fn dialogs_start_at_the_suggested_place() {
        let start = |form: &str, default: &str| {
            let json = format!(r#"{{"form":"{form}","default":"{default}"}}"#);
            let request = xt_core::json::from_json(&json).unwrap();
            let d = read_dialog(&request, |p| p == Path::new("/docs")).unwrap();
            (d.folder, d.name)
        };
        let docs = || Some(PathBuf::from("/docs"));
        assert_eq!(start("ask file", ""), (None, None));
        assert_eq!(start("answer folder", "/docs"), (docs(), None));
        assert_eq!(
            start("ask file", "/docs/a.txt"),
            (docs(), Some("a.txt".into()))
        );
        assert_eq!(start("ask file", "a.txt"), (None, Some("a.txt".into())));
        assert_eq!(start("answer file", "/docs/a.txt"), (docs(), None));
    }
}
