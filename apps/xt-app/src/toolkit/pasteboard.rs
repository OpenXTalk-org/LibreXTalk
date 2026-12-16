//! The Mac's clipboard, its general pasteboard (CPY-5, CPY-6).

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSPasteboard, NSPasteboardItem};
use objc2_foundation::{NSArray, NSData, NSString, NSURL};
use xt_core::clipboard::OBJECTS;

use super::Kinds;

const FILE: &str = "public.file-url";

/// Objects copied in the engine stay there; this marks the clipboard as
/// theirs. The process's number tells them from another copy's.
fn mark() -> Vec<u8> {
    std::process::id().to_string().into_bytes()
}

pub fn read() -> Kinds {
    // The engine is told that copied objects would be marked.
    let mut kinds = vec![("marks".to_string(), Vec::new())];
    let board = NSPasteboard::generalPasteboard();
    for name in board.types().iter().flat_map(|t| t.iter()) {
        let Some(data) = board.dataForType(&name) else {
            continue;
        };
        let name = name.to_string();
        // Each copied file is an item of its own: all of them, below.
        if name == FILE || (name == OBJECTS && data.to_vec() != mark()) {
            continue;
        }
        kinds.push((name, data.to_vec()));
    }
    let items = board.pasteboardItems();
    let files = items.iter().flat_map(|i| i.iter()).filter_map(|item| {
        let url = item.stringForType(&NSString::from_str(FILE))?;
        // The Finder gives files by number; scripts need their paths.
        let path = NSURL::URLWithString(&url).and_then(|u| u.filePathURL());
        let url = path.and_then(|u| u.absoluteString()).unwrap_or(url);
        Some(url.to_string())
    });
    let files: Vec<String> = files.collect();
    if !files.is_empty() {
        kinds.push((FILE.to_string(), files.join("\n").into_bytes()));
    }
    kinds
}

pub fn write(kinds: &Kinds) {
    let first = NSPasteboardItem::new();
    let mut items = vec![first.clone()];
    for (kind, data) in kinds {
        let name = match kind.as_str() {
            "text" => "public.utf8-plain-text",
            "html" => "public.html",
            "rtf" => "public.rtf",
            "svg" => "public.svg-image",
            "png" => "public.png",
            "jpeg" => "public.jpeg",
            "gif" => "com.compuserve.gif",
            "private" => "org.librextalk.private",
            "objects" => OBJECTS,
            "files" => {
                add_files(&String::from_utf8_lossy(data), &mut items);
                continue;
            }
            other => other,
        };
        let data = if kind == "objects" { &mark() } else { data };
        first.setData_forType(&NSData::with_bytes(data), &NSString::from_str(name));
    }
    let board = NSPasteboard::generalPasteboard();
    board.clearContents();
    if kinds.is_empty() {
        return;
    }
    let items: Vec<_> = items
        .into_iter()
        .map(ProtocolObject::from_retained)
        .collect();
    board.writeObjects(&NSArray::from_retained_slice(&items));
}

/// One item for each file, the first beside the other kinds.
fn add_files(paths: &str, items: &mut Vec<Retained<NSPasteboardItem>>) {
    for (n, path) in paths.lines().filter(|p| !p.is_empty()).enumerate() {
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        let Some(url) = url.absoluteString() else {
            continue;
        };
        if n > 0 {
            items.push(NSPasteboardItem::new());
        }
        if let Some(item) = items.last() {
            item.setString_forType(&url, &NSString::from_str(FILE));
        }
    }
}
