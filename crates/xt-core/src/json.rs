//! JSON: writing values as JSON text and reading JSON text into values
//! (JSN-1 to JSN-6, CLAUDE.md 5.20).
//!
//! The mapping (Provisional; check against OXT's JSON library):
//!
//! - An array marked as a sequence, or unmarked with keys exactly 1 to n
//!   (n at least 1), is a JSON array, written by number; any other array,
//!   an unmarked empty one included, is a JSON object, its keys in the order
//!   they were added (ARR-14, ARR-15).
//! - Text that is a valid JSON number is written as that number, and `true`
//!   and `false` as booleans; all other text is a JSON string.
//! - Reading: objects and arrays become arrays (JSON arrays get keys 1 to n),
//!   numbers keep their exact digits as text, booleans become `true` and
//!   `false`, and `null` becomes empty text.
//!
//! Array keys ignore case (VAL-11), so a JSON object with keys that differ
//! only in case, such as `{"a": 1, "A": 2}`, reads as one entry: the last.
//!
//! Hand-written, so the core keeps no third-party dependencies.

use crate::error::XtError;
use crate::value::{Array, Mark, Value};

/// How to lay out the JSON text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Layout {
    /// No spaces or line breaks.
    Minified,
    /// Two spaces of indent, one entry per line.
    Prettified,
    /// Minified, for JavaScript to read: text JavaScript would change as a
    /// number (`0.40`, or more digits than it keeps) goes as a string (BKD-11).
    Page,
}

/// What the outermost value must be, whatever its keys (JSN-3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Root {
    Object,
    Array,
}

/// Deeper nesting than this is refused, so a hostile document cannot
/// exhaust the stack.
const MAX_DEPTH: usize = 500;

// ----- writing -----------------------------------------------------------------

/// Write `value` as JSON (JSN-1, JSN-2).
pub fn to_json(value: &Value, layout: Layout, root: Option<Root>) -> String {
    let mut out = String::new();
    write_value(value, layout, root, 0, &mut out);
    out
}

/// Is this array a JSON array? Its mark decides (ARR-15): one made as a
/// dictionary is an object even with keys 1 to n, and an empty one made as a
/// sequence is `[]`; with no mark, keys 1 to n (n at least 1) make a list.
fn is_sequence(array: &Array) -> bool {
    match array.mark() {
        Mark::Dictionary => false,
        Mark::Sequence => array.is_empty() || array.keys_are_one_to_n(),
        Mark::None => array.keys_are_one_to_n(),
    }
}

fn write_value(value: &Value, layout: Layout, root: Option<Root>, depth: usize, out: &mut String) {
    match value {
        Value::Text(text) | Value::Typed(text, _) => write_text(text, layout, out),
        // Binary data as text, one character per byte (BIN-2).
        Value::Data(data) => write_text(data.text(), layout, out),
        Value::Array(array) => {
            let as_list = match root {
                Some(Root::Array) => true,
                Some(Root::Object) => false,
                None => is_sequence(array),
            };
            let (open, close) = if as_list { ('[', ']') } else { ('{', '}') };
            out.push(open);
            if array.is_empty() {
                out.push(close);
                return;
            }
            // A list's elements go by number, whatever order they were
            // added in (ARR-14); an object's keys go in the order added.
            let entries: Vec<(String, &Value)> = if as_list && array.keys_are_one_to_n() {
                (1..=array.len())
                    .map(|n| n.to_string())
                    .filter_map(|k| array.get(&k).map(|v| (k, v)))
                    .collect()
            } else {
                array.iter().map(|(k, v)| (k.to_string(), v)).collect()
            };
            for (i, (key, item)) in entries.iter().enumerate() {
                let (key, item) = (key.as_str(), *item);
                if i > 0 {
                    out.push(',');
                }
                if layout == Layout::Prettified {
                    out.push('\n');
                    indent(depth + 1, out);
                }
                if !as_list {
                    write_string(key, out);
                    out.push(':');
                    if layout == Layout::Prettified {
                        out.push(' ');
                    }
                }
                write_value(item, layout, None, depth + 1, out);
            }
            if layout == Layout::Prettified {
                out.push('\n');
                indent(depth, out);
            }
            out.push(close);
        }
    }
}

/// A JSON array as an xTalk array: keys 1 to n, marked as a sequence so it
/// writes back as a list, even empty (ARR-15).
fn sequence(items: Vec<Value>) -> Array {
    let mut array = Array::from_list(items);
    array.set_mark(Mark::Sequence);
    array
}

fn indent(depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}

/// Text is a number, a boolean, or a string (JSN-2).
fn write_text(text: &str, layout: Layout, out: &mut String) {
    let number = || is_json_number(text) && (layout != Layout::Page || javascript_keeps(text));
    if text == "true" || text == "false" || number() {
        out.push_str(text);
    } else {
        write_string(text, out);
    }
}

fn write_string(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Would JavaScript, reading this JSON number, write it the same way again?
fn javascript_keeps(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    // Most are short whole numbers, so they are told without reading them.
    if digits.len() <= 15 && digits.bytes().all(|b| b.is_ascii_digit()) {
        return text != "-0";
    }
    // From 1e21, and below 1e-6, JavaScript writes an exponent.
    text.parse::<f64>()
        .is_ok_and(|n| (1e-6..1e21).contains(&n.abs()) && n.to_string() == text)
}

/// Is `text` exactly a JSON number: an optional minus, digits with no
/// leading zero, an optional fraction, an optional exponent?
fn is_json_number(text: &str) -> bool {
    let b = text.as_bytes();
    let mut i = 0;
    if b.get(i) == Some(&b'-') {
        i += 1;
    }
    match b.get(i) {
        Some(b'0') => i += 1,
        Some(c) if c.is_ascii_digit() => {
            while b.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
        }
        _ => return false,
    }
    if b.get(i) == Some(&b'.') {
        i += 1;
        if !b.get(i).is_some_and(u8::is_ascii_digit) {
            return false;
        }
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        if !b.get(i).is_some_and(u8::is_ascii_digit) {
            return false;
        }
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
    }
    i == b.len()
}

// ----- reading -----------------------------------------------------------------

/// Read JSON text into a value (JSN-4). Errors give the line and column.
pub fn from_json(text: &str) -> Result<Value, XtError> {
    let mut reader = Reader {
        text,
        pos: 0,
        depth: 0,
    };
    reader.skip_space();
    let value = reader.value()?;
    reader.skip_space();
    if reader.pos < text.len() {
        return Err(reader.error("more text after the JSON value"));
    }
    Ok(value)
}

struct Reader<'a> {
    text: &'a str,
    pos: usize,
    depth: usize,
}

impl<'a> Reader<'a> {
    /// The text not read yet. It borrows from the input (`'a`), not from
    /// the reader, so the reader can move on while holding it.
    fn rest(&self) -> &'a str {
        &self.text[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn error(&self, what: &str) -> XtError {
        let before = &self.text[..self.pos];
        let line = before.matches('\n').count() + 1;
        let col = before.len() - before.rfind('\n').map_or(0, |i| i + 1) + 1;
        XtError::new(format!(
            "This isn't valid JSON (line {line}, column {col}): {what}"
        ))
    }

    fn skip_space(&mut self) {
        let rest = self.rest();
        let trimmed = rest.trim_start_matches([' ', '\t', '\n', '\r']);
        self.pos += rest.len() - trimmed.len();
    }

    fn expect(&mut self, c: char) -> Result<(), XtError> {
        if self.peek() == Some(c) {
            self.pos += c.len_utf8();
            Ok(())
        } else {
            Err(self.error(&format!("expected '{c}'")))
        }
    }

    fn value(&mut self) -> Result<Value, XtError> {
        match self.peek() {
            Some('{') => self.object(),
            Some('[') => self.list(),
            Some('"') => Ok(Value::Text(self.string()?)),
            Some('t') => self.word("true", "true"),
            Some('f') => self.word("false", "false"),
            Some('n') => self.word("null", ""),
            Some(c) if c == '-' || c.is_ascii_digit() => self.number(),
            Some(_) => Err(self.error("expected a value")),
            None => Err(self.error("the text ended where a value should be")),
        }
    }

    fn word(&mut self, word: &str, value: &str) -> Result<Value, XtError> {
        if self.rest().starts_with(word) {
            self.pos += word.len();
            Ok(Value::from(value))
        } else {
            Err(self.error("expected a value"))
        }
    }

    fn number(&mut self) -> Result<Value, XtError> {
        let rest = self.rest();
        let len = rest
            .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
            .unwrap_or(rest.len());
        let digits = &rest[..len];
        if !is_json_number(digits) {
            return Err(self.error(&format!("\"{digits}\" is not a number")));
        }
        self.pos += len;
        // The exact digits, so 1.50 stays 1.50.
        Ok(Value::from(digits))
    }

    fn string(&mut self) -> Result<String, XtError> {
        self.expect('"')?;
        let mut out = String::new();
        loop {
            let Some(c) = self.peek() else {
                return Err(self.error("a string is never closed"));
            };
            self.pos += c.len_utf8();
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let Some(e) = self.peek() else {
                        return Err(self.error("a string is never closed"));
                    };
                    // C-1 (audit 2026-12-13): step over the whole character,
                    // not one byte, or a backslash before `é` leaves the
                    // reader inside a character and the next slice stops
                    // the program; now it is the "unknown escape" error.
                    self.pos += e.len_utf8();
                    match e {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'b' => out.push('\u{8}'),
                        'f' => out.push('\u{c}'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => out.push(self.unicode_escape()?),
                        _ => return Err(self.error(&format!("unknown escape \\{e}"))),
                    }
                }
                c if (c as u32) < 0x20 => {
                    return Err(self.error("a control character inside a string"))
                }
                c => out.push(c),
            }
        }
    }

    /// After `\u`: four hex digits, or a surrogate pair of two escapes.
    fn unicode_escape(&mut self) -> Result<char, XtError> {
        let first = self.hex4()?;
        if (0xD800..0xDC00).contains(&first) {
            if self.rest().starts_with("\\u") {
                self.pos += 2;
                let second = self.hex4()?;
                if (0xDC00..0xE000).contains(&second) {
                    let code = 0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00);
                    return char::from_u32(code).ok_or_else(|| self.error("a bad \\u escape"));
                }
            }
            return Err(self.error("half of a surrogate pair"));
        }
        char::from_u32(first).ok_or_else(|| self.error("a bad \\u escape"))
    }

    fn hex4(&mut self) -> Result<u32, XtError> {
        let digits = self.rest().get(..4).unwrap_or("");
        let code = u32::from_str_radix(digits, 16)
            .ok()
            .filter(|_| digits.len() == 4 && digits.chars().all(|c| c.is_ascii_hexdigit()))
            .ok_or_else(|| self.error("\\u needs four hex digits"))?;
        self.pos += 4;
        Ok(code)
    }

    fn enter(&mut self) -> Result<(), XtError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.error("nested too deeply"));
        }
        Ok(())
    }

    fn object(&mut self) -> Result<Value, XtError> {
        self.enter()?;
        self.expect('{')?;
        // Marked, so it writes back as an object (ARR-15).
        let mut array = Array::new();
        array.set_mark(Mark::Dictionary);
        self.skip_space();
        if self.peek() == Some('}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(Value::from(array));
        }
        loop {
            self.skip_space();
            if self.peek() != Some('"') {
                return Err(self.error("expected a key in double quotes"));
            }
            let key = self.string()?;
            self.skip_space();
            self.expect(':')?;
            self.skip_space();
            let value = self.value()?;
            array.set(&key, value);
            self.skip_space();
            match self.peek() {
                Some(',') => self.pos += 1,
                Some('}') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(Value::from(array));
                }
                _ => return Err(self.error("expected ',' or '}'")),
            }
        }
    }

    fn list(&mut self) -> Result<Value, XtError> {
        self.enter()?;
        self.expect('[')?;
        let mut items = Vec::new();
        self.skip_space();
        if self.peek() == Some(']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(Value::from(sequence(Vec::new())));
        }
        loop {
            self.skip_space();
            items.push(self.value()?);
            self.skip_space();
            match self.peek() {
                Some(',') => self.pos += 1,
                Some(']') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(Value::from(sequence(items)));
                }
                _ => return Err(self.error("expected ',' or ']'")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(items: &[&str]) -> Value {
        Value::from(Array::from_list(items.iter().map(|s| Value::from(*s))))
    }

    #[test]
    fn numbers_booleans_and_strings() {
        for (text, json) in [
            ("42", "42"),
            ("-1.5e3", "-1.5e3"),
            ("007", "\"007\""),
            ("1.", "\"1.\""),
            ("true", "true"),
            ("True", "\"True\""),
            ("", "\"\""),
            ("a \"q\"\n\\", "\"a \\\"q\\\"\\n\\\\\""),
        ] {
            assert_eq!(
                to_json(&Value::from(text), Layout::Minified, None),
                json,
                "{text:?}"
            );
        }
    }

    #[test]
    fn sequences_are_arrays_and_others_objects() {
        assert_eq!(
            to_json(&list(&["a", "b"]), Layout::Minified, None),
            r#"["a","b"]"#
        );
        let mut gap = Array::new();
        gap.set("1", Value::from("a"));
        gap.set("3", Value::from("c"));
        assert_eq!(
            to_json(&Value::from(gap), Layout::Minified, None),
            r#"{"1":"a","3":"c"}"#
        );
        assert_eq!(
            to_json(&Value::from(Array::new()), Layout::Minified, None),
            "{}"
        );
        assert_eq!(
            to_json(
                &Value::from(Array::new()),
                Layout::Minified,
                Some(Root::Array)
            ),
            "[]"
        );
        assert_eq!(
            to_json(&list(&["x"]), Layout::Minified, Some(Root::Object)),
            r#"{"1":"x"}"#
        );
    }

    #[test]
    fn prettified_layout() {
        let mut a = Array::new();
        a.set("name", Value::from("Ada"));
        a.set("langs", list(&["xTalk", "Rust"]));
        a.set("empty", Value::from(Array::new()));
        let expected = "{\n  \"name\": \"Ada\",\n  \"langs\": [\n    \"xTalk\",\n    \"Rust\"\n  ],\n  \"empty\": {}\n}";
        assert_eq!(to_json(&Value::from(a), Layout::Prettified, None), expected);
    }

    #[test]
    fn reading_keeps_digits_and_maps_null_to_empty() {
        let v =
            from_json(r#" {"n": 1.50, "t": true, "z": null, "s": "é😀", "l": [1, [2]]} "#).unwrap();
        let a = v.as_array().unwrap();
        assert_eq!(a.get("n"), Some(&Value::from("1.50")));
        assert_eq!(a.get("t"), Some(&Value::from("true")));
        assert_eq!(a.get("z"), Some(&Value::from("")));
        assert_eq!(a.get("s"), Some(&Value::from("é😀")));
        let l = a.get("l").and_then(Value::as_array).unwrap();
        assert_eq!(l.get("1"), Some(&Value::from("1")));
        assert!(l.get("2").unwrap().is_array());
    }

    #[test]
    fn round_trips() {
        let text = r#"{"a":[1,2,{"b":"c"}],"d":"e\nf","g":{}}"#;
        let v = from_json(text).unwrap();
        assert_eq!(to_json(&v, Layout::Minified, None), text);
    }

    #[test]
    fn errors_say_where() {
        for (text, what) in [
            ("{\"a\" 1}", "expected ':'"),
            ("[1, 2", "expected ',' or ']'"),
            ("{\"a\": 01}", "is not a number"),
            ("\"open", "never closed"),
            ("1 2", "more text"),
            ("{a: 1}", "key in double quotes"),
            ("", "ended where a value should be"),
        ] {
            let e = from_json(text).unwrap_err();
            assert!(e.message.contains(what), "{text}: {}", e.message);
            assert!(e.message.contains("line 1"), "{text}: {}", e.message);
        }
        let deep = "[".repeat(MAX_DEPTH + 1);
        assert!(from_json(&deep).unwrap_err().message.contains("too deeply"));
        let e = from_json("{\n  \"a\": 1,\n  \"b\" 2\n}").unwrap_err();
        assert!(e.message.contains("line 3, column 7"), "{}", e.message);
    }
}
