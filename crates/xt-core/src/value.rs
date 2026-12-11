//! Values: text, or an array of values (VAL-10 to VAL-14).
//!
//! xTalk began with "every value is a string", and most of the engine still
//! works on text. Arrays are the one other kind of value. As in LiveCode
//! Script, an array is associative: it maps text keys to values, and a
//! numbered list is just an array whose keys are 1, 2, 3, and so on.
//!
//! Arrays behave like values, not like shared objects: putting an array
//! into another variable, or passing it to a handler, makes a copy, so a
//! change to one never shows up in the other (VAL-13). Copying is cheap
//! anyway, because the entries sit behind a reference-counted pointer (`Rc`)
//! that is only duplicated when one of the copies is changed (`Rc::make_mut`).

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// A value: text, an array, or binary data (BIN-1).
#[derive(Debug, Clone)]
pub enum Value {
    Text(String),
    Array(Rc<Array>),
    Data(Rc<Bytes>),
    /// Text that remembers how it was made (TYP-3): what `is strictly`
    /// asks. Everywhere else it is plain text.
    Typed(String, Kind),
}

/// How a value was made, as `is strictly` sees it (TYP-3), as OpenXTalk
/// tags its values (observed in OXT-Beyond 9.7.1, 2026-12-11). Plain text,
/// even `5`, is a string; arrays and binary data are their own variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A variable never set, or a handler that returned nothing.
    Nothing,
    /// `true`, `false`, and what comparisons and `and`/`or`/`not` give.
    Boolean,
    /// Counts and positions: `the length`, `the number of`, `offset`.
    Integer,
    /// Arithmetic and the math functions, even `2 + 3`.
    Real,
}

/// Values are equal when they read the same: how a value was made doesn't
/// matter here, only to `is strictly`.
impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Array(a), Value::Array(b)) => a == b,
            (Value::Data(a), Value::Data(b)) => a == b,
            (Value::Array(_) | Value::Data(_), _) | (_, Value::Array(_) | Value::Data(_)) => false,
            _ => self.text() == other.text(),
        }
    }
}

/// Binary data: bytes (BIN-1). Used where text is expected, each byte is
/// one character, 0 to 255 (Latin-1), as LiveCode treats binary strings,
/// so `the length` counts bytes and text functions lose nothing. The text
/// is made the first time it is needed and kept.
#[derive(Debug, Clone, Default)]
pub struct Bytes {
    bytes: Vec<u8>,
    text: OnceCell<String>,
}

impl Bytes {
    pub fn new(bytes: Vec<u8>) -> Self {
        Bytes {
            bytes,
            text: OnceCell::new(),
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The bytes as text, one character per byte.
    pub fn text(&self) -> &str {
        self.text.get_or_init(|| latin1_text(&self.bytes))
    }
}

impl PartialEq for Bytes {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

/// Bytes as text, one character per byte (BIN-2).
pub fn latin1_text(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| char::from(b)).collect()
}

/// Text as bytes (BIN-3): one byte per character when every character is
/// 0 to 255, so data that became text becomes the same data again;
/// otherwise UTF-8.
pub fn text_bytes(text: &str) -> Cow<'_, [u8]> {
    if text.is_ascii() {
        Cow::Borrowed(text.as_bytes())
    } else if text.chars().all(|c| (c as u32) <= 0xFF) {
        Cow::Owned(text.chars().map(|c| c as u32 as u8).collect())
    } else {
        Cow::Borrowed(text.as_bytes())
    }
}

impl Default for Value {
    /// Empty text, the value of anything never set.
    fn default() -> Self {
        Value::Text(String::new())
    }
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        Value::Text(text)
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Value::Text(text.to_string())
    }
}

impl From<Array> for Value {
    fn from(array: Array) -> Self {
        Value::Array(Rc::new(array))
    }
}

impl From<Vec<u8>> for Value {
    fn from(bytes: Vec<u8>) -> Self {
        Value::Data(Rc::new(Bytes::new(bytes)))
    }
}

impl Value {
    /// The value as text. An array used where text is expected is empty, as
    /// in LiveCode (VAL-12): `put tArray & "x"` shows `x`.
    pub fn text(&self) -> &str {
        match self {
            Value::Text(text) | Value::Typed(text, _) => text,
            Value::Array(_) => "",
            Value::Data(data) => data.text(),
        }
    }

    /// Like `text`, but takes the value and so can avoid a copy.
    pub fn into_text(self) -> String {
        match self {
            Value::Text(text) | Value::Typed(text, _) => text,
            Value::Array(_) => String::new(),
            Value::Data(data) => data.text().to_string(),
        }
    }

    pub fn is_data(&self) -> bool {
        matches!(self, Value::Data(_))
    }

    /// The value as bytes (BIN-3): binary data as it is, text by
    /// `text_bytes`, an array as nothing.
    pub fn bytes(&self) -> Cow<'_, [u8]> {
        match self {
            Value::Data(data) => Cow::Borrowed(data.as_bytes()),
            Value::Text(text) | Value::Typed(text, _) => text_bytes(text),
            Value::Array(_) => Cow::Borrowed(&[]),
        }
    }

    pub fn is_array(&self) -> bool {
        matches!(self, Value::Array(_))
    }

    /// The array, if this value is one.
    pub fn as_array(&self) -> Option<&Array> {
        match self {
            Value::Array(array) => Some(array),
            Value::Text(_) | Value::Data(_) | Value::Typed(..) => None,
        }
    }

    /// Text made a particular way (TYP-3).
    pub fn typed(text: impl Into<String>, kind: Kind) -> Value {
        Value::Typed(text.into(), kind)
    }

    /// A variable never set, or a handler's missing return value.
    pub fn nothing() -> Value {
        Value::Typed(String::new(), Kind::Nothing)
    }

    /// How it was made, for `is strictly` (TYP-3): `None` for plain text.
    pub fn kind(&self) -> Option<Kind> {
        match self {
            Value::Typed(_, kind) => Some(*kind),
            _ => None,
        }
    }
}

/// An array: text keys to values (VAL-11).
///
/// **Keys ignore case** (Provisional, as in LiveCode by default): `a["Name"]`
/// and `a["NAME"]` are the same entry, and the key keeps the spelling it was
/// first stored with. Keys are kept in a sorted map, so `keys` comes back in
/// the same order every time (Provisional; LiveCode promises no order), in
/// **natural order**: whole-number keys first, by value, so a sequence
/// `[a, b, ..., j, k]` walks 1, 2, ..., 10, 11 and not 1, 10, 11, 2; then
/// every other key, alphabetically without regard to case (VAL-11).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Array {
    /// By folded key: the key as first written, and its value.
    entries: BTreeMap<Folded, (String, Value)>,
}

/// A key as it is looked up: lowercase, and ordered naturally.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Folded(String);

impl Folded {
    /// The key's value if it is a whole number written the usual way
    /// ("12", "-3"; not "012" or "1.0", which stay text keys).
    fn number(&self) -> Option<i64> {
        let n: i64 = self.0.parse().ok()?;
        (n.to_string() == self.0).then_some(n)
    }
}

impl Ord for Folded {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        match (self.number(), other.number()) {
            (Some(a), Some(b)) => a.cmp(&b),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => self.0.cmp(&other.0),
        }
    }
}

impl PartialOrd for Folded {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// The form of a key used to find it: keys ignore case.
fn fold(key: &str) -> Folded {
    Folded(key.to_lowercase())
}

impl Array {
    pub fn new() -> Self {
        Self::default()
    }

    /// A numbered list: keys 1, 2, 3, ... (VAL-14).
    pub fn from_list(values: impl IntoIterator<Item = Value>) -> Self {
        let mut array = Array::new();
        for (i, value) in values.into_iter().enumerate() {
            array.set(&(i + 1).to_string(), value);
        }
        array
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.entries.get(&fold(key)).map(|(_, value)| value)
    }

    /// Store `value` under `key`, replacing any value already there. An
    /// existing key keeps its first spelling.
    pub fn set(&mut self, key: &str, value: Value) {
        match self.entries.get_mut(&fold(key)) {
            Some(entry) => entry.1 = value,
            None => {
                self.entries.insert(fold(key), (key.to_string(), value));
            }
        }
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        self.entries.get_mut(&fold(key)).map(|(_, value)| value)
    }

    /// The value under `key`, made empty first if there is none, for
    /// storing into nested elements without looking them up twice.
    pub fn entry_mut(&mut self, key: &str) -> &mut Value {
        &mut self
            .entries
            .entry(fold(key))
            .or_insert_with(|| (key.to_string(), Value::default()))
            .1
    }

    /// Remove an entry. Returns the value it held, if there was one.
    pub fn remove(&mut self, key: &str) -> Option<Value> {
        self.entries.remove(&fold(key)).map(|(_, value)| value)
    }

    /// The keys, as first written, in natural order (see `Array`).
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.values().map(|(key, _)| key.as_str())
    }

    /// The entries, in the order of `keys`.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.entries
            .values()
            .map(|(key, value)| (key.as_str(), value))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_ignore_case_and_keep_their_first_spelling() {
        let mut a = Array::new();
        a.set("Name", Value::from("Ada"));
        a.set("NAME", Value::from("Grace"));
        assert_eq!(a.len(), 1);
        assert_eq!(a.get("name"), Some(&Value::from("Grace")));
        assert_eq!(a.keys().collect::<Vec<_>>(), vec!["Name"]);
    }

    #[test]
    fn keys_come_back_sorted_without_regard_to_case() {
        let mut a = Array::new();
        for key in ["b", "C", "a"] {
            a.set(key, Value::from(key));
        }
        assert_eq!(a.keys().collect::<Vec<_>>(), vec!["a", "b", "C"]);
    }

    #[test]
    fn number_keys_come_first_in_numeric_order() {
        let a = Array::from_list((1..=11).map(|n| Value::from(n.to_string())));
        let keys: Vec<&str> = a.keys().collect();
        assert_eq!(
            keys,
            vec!["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]
        );
        let mut b = Array::new();
        for key in ["b", "10", "A", "-1", "2", "01"] {
            b.set(key, Value::default());
        }
        // "01" is not written the usual way, so it is a text key.
        assert_eq!(
            b.keys().collect::<Vec<_>>(),
            vec!["-1", "2", "10", "01", "A", "b"]
        );
    }

    #[test]
    fn a_list_is_an_array_numbered_from_one() {
        let a = Array::from_list(["red", "green"].map(Value::from));
        assert_eq!(a.get("1"), Some(&Value::from("red")));
        assert_eq!(a.get("2"), Some(&Value::from("green")));
        assert_eq!(a.get("0"), None);
    }

    #[test]
    fn an_array_as_text_is_empty() {
        let v = Value::from(Array::from_list([Value::from("x")]));
        assert!(v.is_array());
        assert_eq!(v.text(), "");
        assert_eq!(Value::from("hi").text(), "hi");
    }

    #[test]
    fn a_copy_is_independent() {
        let mut original = Array::new();
        original.set("k", Value::from("one"));
        let first = Value::from(original);
        let mut second = first.clone();
        // Change the copy through `Rc::make_mut`, as the VM will.
        if let Value::Array(rc) = &mut second {
            Rc::make_mut(rc).set("k", Value::from("two"));
        }
        assert_eq!(
            first.as_array().unwrap().get("k"),
            Some(&Value::from("one"))
        );
        assert_eq!(
            second.as_array().unwrap().get("k"),
            Some(&Value::from("two"))
        );
    }

    #[test]
    fn nested_arrays_are_values_too() {
        let mut inner = Array::new();
        inner.set("version", Value::from("2"));
        let mut outer = Array::new();
        outer.set("meta", Value::from(inner));
        let meta = outer.get("META").and_then(Value::as_array).unwrap();
        assert_eq!(meta.get("Version"), Some(&Value::from("2")));
    }
}
