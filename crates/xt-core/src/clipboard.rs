//! The clipboard's kinds of data (CPY-5): which of the system's names a
//! script's `text`, `html`, and the rest go by. A host gives what is on the
//! system's clipboard by the system's own names, as `rawClipboardData`
//! shows it; `clipboardData` uses the short ones here.

use crate::{Array, Value, XtError};

/// A kind and its names: on macOS, in a web page or Linux (MIME), and in
/// older programs.
const KINDS: &[(&str, &[&str])] = &[
    (
        "text",
        &[
            "public.utf8-plain-text",
            "text/plain;charset=utf-8",
            "text/plain",
        ],
    ),
    ("html", &["public.html", "text/html"]),
    ("rtf", &["public.rtf", "text/rtf", "application/rtf"]),
    ("svg", &["public.svg-image", "image/svg+xml"]),
    ("png", &["public.png", "image/png"]),
    ("jpeg", &["public.jpeg", "image/jpeg"]),
    ("gif", &["com.compuserve.gif", "image/gif"]),
    ("files", &["public.file-url", "text/uri-list"]),
    ("private", &["org.librextalk.private"]),
];

/// The mark an app leaves beside objects copied in the engine, so it can
/// tell when another program has copied something since (CPY-6).
pub const OBJECTS: &str = "org.librextalk.objects";

/// The system's name on macOS for objects copied in OpenXTalk or LiveCode
/// (observed 2026-12-16; CPY-9).
pub const OXT_OBJECTS: &str = "com.runrev.livecode.objects-1";

/// Is this one of the short names?
pub fn is_kind(name: &str) -> bool {
    KINDS.iter().any(|(kind, _)| *kind == name)
}

/// Is this the system's name for one of them?
pub fn is_known_name(name: &str) -> bool {
    let mut all = KINDS.iter().flat_map(|(_, names)| names.iter());
    all.any(|n| n.eq_ignore_ascii_case(name))
}

/// What a host read: each kind's name, a tab, and its data in base64, a
/// line for each.
pub fn read(text: &str) -> Result<Vec<(String, Vec<u8>)>, XtError> {
    let pairs = text.lines().filter_map(|l| l.split_once('\t'));
    pairs
        .map(|(name, data)| Ok((name.to_string(), crate::base64::decode(data)?)))
        .collect()
}

/// The same kinds by their short names, for `the clipboardData` and
/// `the fullClipboardData`. `image` is the first picture there is.
pub fn by_kind(raw: &[(String, Vec<u8>)]) -> Array {
    let mut kinds = Array::new();
    for (kind, names) in KINDS {
        let found = names
            .iter()
            .find_map(|n| raw.iter().find(|(name, _)| name.eq_ignore_ascii_case(n)));
        let Some((_, data)) = found else { continue };
        let value = match *kind {
            "text" | "html" | "svg" => Value::from(String::from_utf8_lossy(data).into_owned()),
            "files" => Value::from(file_paths(&String::from_utf8_lossy(data))),
            _ => Value::from(data.clone()),
        };
        if matches!(*kind, "png" | "jpeg" | "gif") && kinds.get("image").is_none() {
            kinds.set("image", value.clone());
        }
        kinds.set(kind, value);
    }
    kinds
}

/// `file:` addresses, one a line, as the paths scripts use.
fn file_paths(urls: &str) -> String {
    let paths = urls.lines().filter(|l| !l.starts_with('#')).map(|url| {
        let path = url.trim().strip_prefix("file://").unwrap_or(url);
        percent_decoded(path.strip_prefix("localhost").unwrap_or(path))
    });
    paths.collect::<Vec<_>>().join("\n")
}

fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).filter(|_| bytes[i] == b'%');
        let byte = hex.and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        out.push(byte.unwrap_or(bytes[i]));
        i += if byte.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Which picture this is, from its first bytes, for `the
/// clipboardData["image"]`.
pub fn picture_kind(data: &[u8]) -> Option<&'static str> {
    match data {
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [0xFF, 0xD8, ..] => Some("jpeg"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_systems_names_become_the_short_ones() {
        let raw = [
            ("public.utf8-plain-text", "h\u{e9}"),
            ("public.file-url", "file:///a%20b/c.txt\nfile:///d%25"),
            ("com.example.other", "x"),
        ]
        .map(|(n, d)| (n.to_string(), d.as_bytes().to_vec()));
        let kinds = by_kind(&raw);
        let get = |k: &str| kinds.get(k).map(|v| v.text().to_string());
        assert_eq!(get("text").as_deref(), Some("h\u{e9}"));
        assert_eq!(get("files").as_deref(), Some("/a b/c.txt\n/d%"));
        assert_eq!(kinds.len(), 2);
        assert_eq!(picture_kind(b"GIF89a"), Some("gif"));
    }
}
