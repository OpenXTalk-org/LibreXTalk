//! Styled text in fields (STY-1 to STY-5; docs/design/styled-text.md).
//!
//! A field's `text` stays its plain text. Its styling is a list of runs
//! beside it: consecutive characters with the same attributes. A field with
//! no styling has no runs at all. Positions here count characters (Unicode
//! scalar values, as chunks do), never bytes.

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::error::XtError;
use crate::value::{Array, Value};

/// The attributes a run may set, by their canonical (lowercase) property
/// names. An attribute a run doesn't set comes from the field (STY-1).
pub const ATTRIBUTES: &[&str] = &[
    "textfont",
    "textsize",
    "textstyle",
    "forecolor",
    "backcolor",
    "linktext",
    "textshift",
];

/// The text styles, in the order they are written (STY-1).
pub const STYLE_NAMES: &[&str] = &[
    "bold",
    "italic",
    "underline",
    "strikeout",
    "box",
    "threeDBox",
    "link",
    "condensed",
    "expanded",
];

/// Is this a property a chunk of a field can have (STY-3)?
pub fn is_attribute(name: &str) -> bool {
    ATTRIBUTES.contains(&name)
}

/// Is this one of the forms of a field's text and styles together?
pub fn is_form(name: &str) -> bool {
    matches!(name, "htmltext" | "rtftext" | "markdowntext")
}

/// Text and its runs in one of those forms (STY-4, STY-6, STY-7).
pub fn to_form(name: &str, text: &str, runs: &Runs) -> String {
    match name {
        "rtftext" => crate::rtf::to_rtf(text, runs),
        "markdowntext" => crate::markdown::to_markdown(text, runs),
        _ => to_html(text, runs),
    }
}

/// The reverse.
pub fn from_form(name: &str, value: &str) -> Result<(String, Runs), XtError> {
    match name {
        "rtftext" => crate::rtf::from_rtf(value),
        "markdowntext" => Ok(crate::markdown::from_markdown(value)),
        _ => Ok(from_html(value)),
    }
}

/// One run's attributes: canonical name to value, only those it sets.
pub type Style = BTreeMap<String, String>;

/// A field's runs: (number of characters, style), covering its whole text,
/// with no two neighbours alike. Empty for a plain field.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Runs(pub Vec<(usize, Style)>);

impl Runs {
    pub fn is_plain(&self) -> bool {
        self.0.is_empty()
    }

    /// The style of every character, for `len` characters.
    fn per_char(&self, len: usize) -> Vec<Style> {
        let mut out = Vec::with_capacity(len);
        for (n, style) in &self.0 {
            for _ in 0..*n {
                out.push(style.clone());
            }
        }
        out.resize(len, Style::new());
        out.truncate(len);
        out
    }

    /// Runs from (characters, style) pieces in order: neighbours alike are
    /// joined, empty ones dropped, and plain text has none.
    pub fn from_pieces(pieces: impl IntoIterator<Item = (usize, Style)>) -> Runs {
        let mut runs: Vec<(usize, Style)> = Vec::new();
        for (len, style) in pieces {
            match runs.last_mut() {
                _ if len == 0 => {}
                Some((n, last)) if *last == style => *n += len,
                _ => runs.push((len, style)),
            }
        }
        if runs.iter().all(|(_, s)| s.is_empty()) {
            runs.clear();
        }
        Runs(runs)
    }

    /// Runs from one style per character, joined and dropped when plain.
    fn from_chars(chars: Vec<Style>) -> Runs {
        let mut runs: Vec<(usize, Style)> = Vec::new();
        for style in chars {
            match runs.last_mut() {
                Some((n, last)) if *last == style => *n += 1,
                _ => runs.push((1, style)),
            }
        }
        if runs.iter().all(|(_, s)| s.is_empty()) {
            runs.clear();
        }
        Runs(runs)
    }

    /// Keep the styles across a change of the text (STY-2). The old and new
    /// text are compared character by character: characters that stay keep
    /// their styles; text that replaces other text (a `replace`, a word put
    /// over a word) takes the style of the text it replaces; text only
    /// inserted takes the style of the character before it (at the very
    /// start, of the first character after), as typing does.
    pub fn adjust(&self, old: &str, new: &str) -> Runs {
        if self.is_plain() || old == new {
            return self.clone();
        }
        let a: Vec<char> = old.chars().collect();
        let b: Vec<char> = new.chars().collect();
        let styles = self.per_char(a.len());
        // What both share at the ends needs no comparing.
        let prefix = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
        let room = a.len().min(b.len()) - prefix;
        let suffix = a
            .iter()
            .rev()
            .zip(b.iter().rev())
            .take(room)
            .take_while(|(x, y)| x == y)
            .count();
        let (mid_a, mid_b) = (&a[prefix..a.len() - suffix], &b[prefix..b.len() - suffix]);
        // The middle: a real comparison when it is small enough to be
        // quick, else one block replaced by another.
        let edits = diff(mid_a, mid_b, 4000).unwrap_or_else(|| {
            let mut e = vec![Edit::Delete; mid_a.len()];
            e.extend(std::iter::repeat_n(Edit::Insert, mid_b.len()));
            e
        });
        let mut out: Vec<Style> = styles[..prefix].to_vec();
        let mut i = prefix;
        // The style of the first character a block of changes removed.
        let mut replaced: Option<Style> = None;
        for edit in edits {
            match edit {
                Edit::Same => {
                    replaced = None;
                    out.push(styles[i].clone());
                    i += 1;
                }
                Edit::Delete => {
                    if replaced.is_none() {
                        replaced = Some(styles[i].clone());
                    }
                    i += 1;
                }
                Edit::Insert => {
                    let style = replaced
                        .clone()
                        .or_else(|| out.last().cloned())
                        .or_else(|| styles.get(i).cloned())
                        .unwrap_or_default();
                    out.push(style);
                }
            }
        }
        out.extend_from_slice(&styles[a.len() - suffix..]);
        Runs::from_chars(out)
    }

    /// Set one attribute for characters `start..end` of `len` (STY-3). An
    /// empty value, or `plain` for textStyle, removes it.
    pub fn set(&self, len: usize, start: usize, end: usize, key: &str, value: &str) -> Runs {
        let mut chars = self.per_char(len);
        let value = value.trim();
        for style in chars.iter_mut().take(end.min(len)).skip(start) {
            if value.is_empty() {
                style.remove(key);
            } else {
                style.insert(key.to_string(), value.to_string());
            }
        }
        Runs::from_chars(chars)
    }

    /// One attribute of characters `start..end` (STY-3): its value when they
    /// all have the same one, empty when none sets it, `mixed` otherwise. An
    /// empty range (an insertion point) reads the character before it.
    pub fn get(&self, len: usize, start: usize, end: usize, key: &str) -> String {
        let chars = self.per_char(len);
        let (start, end) = if start >= end {
            let at = start.min(len).saturating_sub(1);
            (at, (at + 1).min(len))
        } else {
            (start, end.min(len))
        };
        let mut seen: Option<&str> = None;
        for style in &chars[start..end] {
            let v = style.get(key).map(String::as_str).unwrap_or("");
            match seen {
                None => seen = Some(v),
                Some(s) if s != v => return "mixed".to_string(),
                _ => {}
            }
        }
        seen.unwrap_or("").to_string()
    }

    /// Pieces of text's runs put end to end: (characters, runs) each.
    pub fn join(pieces: &[(usize, Runs)]) -> Runs {
        let mut chars = Vec::new();
        for (len, runs) in pieces {
            chars.extend(runs.per_char(*len));
        }
        Runs::from_chars(chars)
    }

    /// Characters `start..end` with their styles, as runs of their own.
    pub fn slice(&self, len: usize, start: usize, end: usize) -> Runs {
        let chars = self.per_char(len);
        Runs::from_chars(chars[start.min(len)..end.min(len)].to_vec())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Edit {
    Same,
    Delete,
    Insert,
}

/// The shortest edit from `a` to `b` (Myers' algorithm), or None when it
/// needs more than `max` insertions and deletions, which would be slow.
fn diff(a: &[char], b: &[char], max: usize) -> Option<Vec<Edit>> {
    let (n, m) = (a.len() as isize, b.len() as isize);
    let offset = (n + m + 1) as usize;
    let mut v = vec![0isize; 2 * offset + 1];
    let mut trace: Vec<Vec<isize>> = Vec::new();
    let limit = (max as isize).min(n + m);
    let mut found = None;
    'outer: for d in 0..=limit {
        trace.push(v.clone());
        let mut k = -d;
        while k <= d {
            let idx = (k + offset as isize) as usize;
            let mut x = if k == -d || (k != d && v[idx - 1] < v[idx + 1]) {
                v[idx + 1]
            } else {
                v[idx - 1] + 1
            };
            let mut y = x - k;
            while x < n && y < m && a[x as usize] == b[y as usize] {
                x += 1;
                y += 1;
            }
            v[idx] = x;
            if x >= n && y >= m {
                found = Some(d);
                break 'outer;
            }
            k += 2;
        }
    }
    found?;
    // Walk back through the saved steps.
    let mut edits = Vec::new();
    let (mut x, mut y) = (n, m);
    for d in (1..trace.len() as isize).rev() {
        let v = &trace[d as usize];
        let k = x - y;
        let idx = |k: isize| (k + offset as isize) as usize;
        let prev_k = if k == -d || (k != d && v[idx(k - 1)] < v[idx(k + 1)]) {
            k + 1
        } else {
            k - 1
        };
        let prev_x = v[idx(prev_k)];
        let prev_y = prev_x - prev_k;
        while x > prev_x && y > prev_y {
            edits.push(Edit::Same);
            x -= 1;
            y -= 1;
        }
        if x == prev_x {
            edits.push(Edit::Insert);
        } else {
            edits.push(Edit::Delete);
        }
        x = prev_x;
        y = prev_y;
    }
    while x > 0 && y > 0 {
        edits.push(Edit::Same);
        x -= 1;
        y -= 1;
    }
    edits.reverse();
    Some(edits)
}

/// A textStyle value in its usual form (STY-1): known names spelled as
/// LiveCode spells them, in a fixed order, joined by commas; `plain` (or
/// nothing) is empty. An unknown name is an error.
pub fn normalize_style(value: &str) -> Result<String, XtError> {
    let mut on = Vec::new();
    for word in value.split(',').map(str::trim).filter(|w| !w.is_empty()) {
        let lower = word.to_lowercase();
        if lower == "plain" {
            continue;
        }
        let lower = match lower.as_str() {
            "strikethrough" => "strikeout".to_string(),
            "3dbox" => "threedbox".to_string(),
            other => other.to_string(),
        };
        let Some(name) = STYLE_NAMES.iter().find(|n| n.to_lowercase() == lower) else {
            return Err(XtError::new(format!(
                "\"{word}\" isn't a text style. Try plain, {}",
                STYLE_NAMES.join(", ")
            )));
        };
        if !on.contains(name) {
            on.push(*name);
        }
    }
    on.sort_by_key(|n| STYLE_NAMES.iter().position(|s| s == n));
    Ok(on.join(","))
}

// ----- htmlText (STY-4) -----

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            // Kept as a reference: a bare one is a line break in HTML.
            '\r' => out.push_str("&#13;"),
            _ => out.push(c),
        }
    }
    out
}

/// The tags a style is written with, outermost first, as (open, close).
fn tags(style: &Style) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut font = String::new();
    for (attr, key) in [
        ("face", "textfont"),
        ("size", "textsize"),
        ("color", "forecolor"),
        ("bgcolor", "backcolor"),
    ] {
        if let Some(v) = style.get(key) {
            font.push_str(&format!(" {attr}=\"{}\"", escape(v)));
        }
    }
    if !font.is_empty() {
        out.push((format!("<font{font}>"), "</font>".to_string()));
    }
    let styles = style.get("textstyle").map(String::as_str).unwrap_or("");
    let has = |name: &str| styles.split(',').any(|s| s.eq_ignore_ascii_case(name));
    if let Some(link) = style.get("linktext") {
        out.push((format!("<a href=\"{}\">", escape(link)), "</a>".to_string()));
    } else if has("link") {
        out.push(("<a>".to_string(), "</a>".to_string()));
    }
    for (name, tag) in [
        ("bold", "b"),
        ("italic", "i"),
        ("underline", "u"),
        ("strikeout", "strike"),
        ("box", "box"),
        ("threeDBox", "threedbox"),
        ("condensed", "condensed"),
        ("expanded", "expanded"),
    ] {
        if has(name) {
            out.push((format!("<{tag}>"), format!("</{tag}>")));
        }
    }
    if let Some(shift) = style.get("textshift").and_then(|s| s.parse::<f64>().ok()) {
        // A negative shift raises the text, a positive one lowers it.
        if shift < 0.0 {
            out.push(("<sup>".to_string(), "</sup>".to_string()));
        } else if shift > 0.0 {
            out.push(("<sub>".to_string(), "</sub>".to_string()));
        }
    }
    out
}

/// A field's text and runs as htmlText (STY-4): one `<p>` per line, each
/// run inside the tags of its style, lines joined by line feeds.
pub fn to_html(text: &str, runs: &Runs) -> String {
    let chars: Vec<char> = text.chars().collect();
    let styles = runs.per_char(chars.len());
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut i = 0;
    while i <= chars.len() {
        if i == chars.len() || chars[i] == '\n' {
            lines.push(format!("<p>{line}</p>"));
            line.clear();
            i += 1;
            continue;
        }
        let style = &styles[i];
        let mut j = i;
        while j < chars.len() && chars[j] != '\n' && styles[j] == *style {
            j += 1;
        }
        let piece: String = chars[i..j].iter().collect();
        let wrap = tags(style);
        for (open, _) in &wrap {
            line.push_str(open);
        }
        line.push_str(&escape(&piece));
        for (_, close) in wrap.iter().rev() {
            line.push_str(close);
        }
        i = j;
    }
    lines.join("\n")
}

fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{a0}'),
        _ => {
            let n = name.strip_prefix('#')?;
            let code = match n.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => n.parse().ok()?,
            };
            char::from_u32(code)
        }
    }
}

pub(crate) fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        match after.find(';').filter(|&e| e <= 10) {
            Some(end) if entity(&after[..end]).is_some() => {
                out.push(entity(&after[..end]).unwrap_or('&'));
                rest = &after[end + 1..];
            }
            _ => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The attributes of a tag such as `<font face="Courier" size=12>`.
fn attributes(tag: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let chars: Vec<char> = tag.chars().collect();
    let mut i = 0;
    // Skip the tag's name.
    while i < chars.len() && !chars[i].is_whitespace() {
        i += 1;
    }
    loop {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '=' {
            i += 1;
        }
        if start == i {
            break;
        }
        let name: String = chars[start..i].iter().collect::<String>().to_lowercase();
        let mut value = String::new();
        if i < chars.len() && chars[i] == '=' {
            i += 1;
            if i < chars.len() && (chars[i] == '"' || chars[i] == '\'') {
                let q = chars[i];
                i += 1;
                while i < chars.len() && chars[i] != q {
                    value.push(chars[i]);
                    i += 1;
                }
                i += 1;
            } else {
                while i < chars.len() && !chars[i].is_whitespace() {
                    value.push(chars[i]);
                    i += 1;
                }
            }
        }
        out.push((name, unescape(&value)));
    }
    out
}

/// Read htmlText into text and runs (STY-4). `<p>` elements are lines; if
/// there are none, line feeds in the text are. Unknown tags are skipped.
pub fn from_html(html: &str) -> (String, Runs) {
    let paragraphs = html.to_lowercase().contains("<p");
    let mut text = String::new();
    let mut chars: Vec<Style> = Vec::new();
    // Each open tag and the style it changed from.
    let mut stack: Vec<(String, Style)> = Vec::new();
    let mut current = Style::new();
    let mut first_paragraph = true;
    let add = |s: &str, style: &Style, text: &mut String, chars: &mut Vec<Style>| {
        for c in s.chars() {
            text.push(c);
            chars.push(style.clone());
        }
    };
    let mut rest = html;
    while !rest.is_empty() {
        let Some(lt) = rest.find('<') else {
            let piece = if paragraphs {
                unescape(&rest.replace(['\n', '\r'], ""))
            } else {
                unescape(rest)
            };
            add(&piece, &current, &mut text, &mut chars);
            break;
        };
        if lt > 0 {
            let piece = if paragraphs {
                unescape(&rest[..lt].replace(['\n', '\r'], ""))
            } else {
                unescape(&rest[..lt])
            };
            add(&piece, &current, &mut text, &mut chars);
        }
        let Some(gt) = rest[lt..].find('>') else {
            add(&unescape(&rest[lt..]), &current, &mut text, &mut chars);
            break;
        };
        let tag = rest[lt + 1..lt + gt].trim();
        rest = &rest[lt + gt + 1..];
        if tag.starts_with('!') || tag.starts_with('?') {
            continue;
        }
        let closing = tag.starts_with('/');
        let body = tag.trim_start_matches('/').trim_end_matches('/');
        let name = body.split_whitespace().next().unwrap_or("").to_lowercase();
        match (name.as_str(), closing) {
            ("p", false) => {
                if !first_paragraph {
                    add("\n", &Style::new(), &mut text, &mut chars);
                }
                first_paragraph = false;
                current = Style::new();
                stack.clear();
            }
            ("p", true) => {
                current = Style::new();
                stack.clear();
            }
            ("br", _) => add("\n", &current, &mut text, &mut chars),
            (_, true) => {
                // Close the nearest open tag of this name, and any inside it.
                if let Some(at) = stack.iter().rposition(|(n, _)| *n == name) {
                    current = stack[at].1.clone();
                    stack.truncate(at);
                }
            }
            (_, false) => {
                let before = current.clone();
                let on = |style: &str, current: &mut Style| {
                    let old = current.get("textstyle").cloned().unwrap_or_default();
                    let joined = if old.is_empty() {
                        style.to_string()
                    } else {
                        format!("{old},{style}")
                    };
                    if let Ok(v) = normalize_style(&joined) {
                        current.insert("textstyle".into(), v);
                    }
                };
                let known = match name.as_str() {
                    "b" | "strong" => {
                        on("bold", &mut current);
                        true
                    }
                    "i" | "em" => {
                        on("italic", &mut current);
                        true
                    }
                    "u" => {
                        on("underline", &mut current);
                        true
                    }
                    "strike" | "s" | "del" => {
                        on("strikeout", &mut current);
                        true
                    }
                    "box" => {
                        on("box", &mut current);
                        true
                    }
                    "threedbox" => {
                        on("threeDBox", &mut current);
                        true
                    }
                    "condensed" => {
                        on("condensed", &mut current);
                        true
                    }
                    "expanded" => {
                        on("expanded", &mut current);
                        true
                    }
                    "sup" => {
                        current.insert("textshift".into(), "-4".into());
                        true
                    }
                    "sub" => {
                        current.insert("textshift".into(), "4".into());
                        true
                    }
                    "a" => {
                        on("link", &mut current);
                        for (k, v) in attributes(body) {
                            if k == "href" && !v.is_empty() {
                                current.insert("linktext".into(), v);
                            }
                        }
                        true
                    }
                    "font" => {
                        for (k, v) in attributes(body) {
                            let key = match k.as_str() {
                                "face" => "textfont",
                                "size" => "textsize",
                                "color" => "forecolor",
                                "bgcolor" => "backcolor",
                                _ => continue,
                            };
                            if !v.is_empty() {
                                current.insert(key.into(), v);
                            }
                        }
                        true
                    }
                    _ => false,
                };
                // A tag that closes itself (`<b/>`) changes nothing.
                if known && !tag.ends_with('/') {
                    stack.push((name, before));
                } else {
                    current = before;
                }
            }
        }
    }
    (text, Runs::from_chars(chars))
}

// ----- styledText (STY-5) -----

/// styledText's names for the run attributes, as LiveCode's array uses
/// them (as remembered; check against OXT's documentation).
const STYLED_NAMES: &[(&str, &str)] = &[
    ("textfont", "textFont"),
    ("textsize", "textSize"),
    ("forecolor", "textColor"),
    ("backcolor", "backgroundColor"),
    ("linktext", "linkText"),
    ("textshift", "textShift"),
];

fn seq(items: Vec<Value>) -> Value {
    let mut a = Array::new();
    for (i, v) in items.into_iter().enumerate() {
        a.set(&(i + 1).to_string(), v);
    }
    Value::Array(Rc::new(a))
}

/// A field's text and runs as styledText (STY-5): paragraph n's `runs`,
/// each run's `text` and `style`.
pub fn to_styled(text: &str, runs: &Runs) -> Value {
    let chars: Vec<char> = text.chars().collect();
    let styles = runs.per_char(chars.len());
    let mut paragraphs = Vec::new();
    let mut start = 0;
    for end in (0..=chars.len()).filter(|&i| i == chars.len() || chars[i] == '\n') {
        let mut run_values = Vec::new();
        let mut i = start;
        while i < end {
            let mut j = i;
            while j < end && styles[j] == styles[i] {
                j += 1;
            }
            let mut style = Array::new();
            for (key, name) in STYLED_NAMES {
                if let Some(v) = styles[i].get(*key) {
                    style.set(name, v.as_str().into());
                }
            }
            if let Some(v) = styles[i].get("textstyle") {
                let mut on = Array::new();
                for s in v.split(',').filter(|s| !s.is_empty()) {
                    on.set(s, "true".into());
                }
                style.set("textStyle", Value::Array(Rc::new(on)));
            }
            let mut run = Array::new();
            run.set("text", chars[i..j].iter().collect::<String>().into());
            run.set("style", Value::Array(Rc::new(style)));
            run_values.push(Value::Array(Rc::new(run)));
            i = j;
        }
        let mut paragraph = Array::new();
        paragraph.set("runs", seq(run_values));
        paragraphs.push(Value::Array(Rc::new(paragraph)));
        start = end + 1;
    }
    seq(paragraphs)
}

/// The entries of an array in key order, for arrays used as lists.
fn entries(value: &Value) -> Vec<Value> {
    match value {
        Value::Array(a) => a.iter().map(|(_, v)| v.clone()).collect(),
        _ => Vec::new(),
    }
}

/// Read styledText into text and runs (STY-5). Paragraphs become lines; a
/// paragraph may also hold plain `text` instead of `runs`.
pub fn from_styled(value: &Value) -> Result<(String, Runs), XtError> {
    let Value::Array(_) = value else {
        return Err(XtError::new(
            "The styledText of a field must be an array of paragraphs",
        ));
    };
    let mut text = String::new();
    let mut chars: Vec<Style> = Vec::new();
    for (n, paragraph) in entries(value).iter().enumerate() {
        if n > 0 {
            text.push('\n');
            chars.push(Style::new());
        }
        let Value::Array(p) = paragraph else { continue };
        let runs = p.get("runs").map(entries).unwrap_or_default();
        if runs.is_empty() {
            if let Some(t) = p.get("text") {
                for c in t.text().chars().filter(|c| *c != '\n') {
                    text.push(c);
                    chars.push(Style::new());
                }
            }
        }
        for run in runs {
            let Value::Array(r) = &run else { continue };
            let mut style = Style::new();
            if let Some(Value::Array(s)) = r.get("style") {
                for (key, name) in STYLED_NAMES {
                    if let Some(v) = s.get(name) {
                        let v = v.text();
                        if !v.is_empty() {
                            style.insert(key.to_string(), v.to_string());
                        }
                    }
                }
                match s.get("textStyle") {
                    Some(Value::Array(on)) => {
                        let names: Vec<&str> = on
                            .iter()
                            .filter(|(_, v)| v.text().eq_ignore_ascii_case("true"))
                            .map(|(k, _)| k)
                            .collect();
                        let v = normalize_style(&names.join(","))?;
                        if !v.is_empty() {
                            style.insert("textstyle".into(), v);
                        }
                    }
                    Some(v) => {
                        let v = normalize_style(v.text())?;
                        if !v.is_empty() {
                            style.insert("textstyle".into(), v);
                        }
                    }
                    None => {}
                }
            }
            let t = r
                .get("text")
                .map(|v| v.text().to_string())
                .unwrap_or_default();
            for c in t.chars().filter(|c| *c != '\n') {
                text.push(c);
                chars.push(style.clone());
            }
        }
    }
    Ok((text, Runs::from_chars(chars)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bold() -> Style {
        Style::from([("textstyle".to_string(), "bold".to_string())])
    }

    #[test]
    fn styles_survive_edits_around_them() {
        // "hello world" with "world" bold.
        let runs = Runs(vec![(6, Style::new()), (5, bold())]);
        // Typing at the start: new text takes the first character's style.
        let r = runs.adjust("hello world", "oh, hello world");
        assert_eq!(r, Runs(vec![(10, Style::new()), (5, bold())]));
        // Typing after "world" continues it.
        let r = runs.adjust("hello world", "hello worlds");
        assert_eq!(r, Runs(vec![(6, Style::new()), (6, bold())]));
        // Replacing "hello" keeps "world" bold.
        let r = runs.adjust("hello world", "bye world");
        assert_eq!(r, Runs(vec![(4, Style::new()), (5, bold())]));
    }

    #[test]
    fn replacing_keeps_every_style_around_and_in_the_matches() {
        // "a cat and a cat" with each "cat" bold; replace cat with dog.
        let runs = Runs(vec![
            (2, Style::new()),
            (3, bold()),
            (7, Style::new()),
            (3, bold()),
        ]);
        let r = runs.adjust("a cat and a cat", "a dog and a dog");
        assert_eq!(r, runs);
        // Longer replacement text takes the style of what it replaced.
        let r = runs.adjust("a cat and a cat", "a tiger and a tiger");
        assert_eq!(
            r,
            Runs(vec![
                (2, Style::new()),
                (5, bold()),
                (7, Style::new()),
                (5, bold())
            ])
        );
    }

    #[test]
    fn set_and_get_attributes() {
        let runs = Runs::default().set(5, 1, 3, "textstyle", "bold");
        assert_eq!(runs.get(5, 1, 3, "textstyle"), "bold");
        assert_eq!(runs.get(5, 0, 3, "textstyle"), "mixed");
        assert_eq!(runs.get(5, 3, 5, "textstyle"), "");
        // Removing the only style leaves a plain field with no runs.
        assert!(runs.set(5, 0, 5, "textstyle", "").is_plain());
    }

    #[test]
    fn html_round_trips() {
        let html = "<p>A <b>bold</b> <font color=\"#FF0000\"><i>red</i></font></p>\n<p>x &lt; y &amp; <a href=\"http://e.com\">link</a></p>";
        let (text, runs) = from_html(html);
        assert_eq!(text, "A bold red\nx < y & link");
        assert_eq!(to_html(&text, &runs), html);
        assert_eq!(
            from_html("plain\nlines"),
            ("plain\nlines".into(), Runs::default())
        );
        assert_eq!(
            normalize_style("Italic, BOLD,plain").unwrap(),
            "bold,italic"
        );
        assert!(normalize_style("sparkly").is_err());
    }

    #[test]
    fn styled_text_round_trips() {
        let (text, runs) = from_html("<p>A <b>bold</b></p>\n<p><sup>2</sup></p>");
        let styled = to_styled(&text, &runs);
        let (t2, r2) = from_styled(&styled).unwrap();
        assert_eq!((t2, r2), (text, runs));
    }
}
