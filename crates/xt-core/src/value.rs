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
use std::collections::HashMap;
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
/// first stored with.
///
/// **Keys come back in the order they were added** (ARR-14, maintainer
/// 2026-12-11), as SenseTalk and Lingo keep them; OpenXTalk promises no
/// order, so no script written for it can depend on another one.
///
/// **Storage, for fast lookups:** the entries are one list, in order. While
/// the keys are exactly 1 to N (a sequence, LiveCode 11's list), a key is
/// found by its number, straight from the list, with no hashing and no extra
/// memory. The first other key builds a hash index of folded keys to
/// positions, so a dictionary's lookups take constant time too.
///
/// **A mark** (LiveCode 11's, ARR-15) says whether the array was made as a
/// sequence (`[...]`, `as a sequence`) or a dictionary (`{...}`, `as a
/// dictionary`), for `is strictly` and JSON; it doesn't change lookups.
#[derive(Debug, Clone)]
pub struct Array {
    /// The key as first written, and its value, in the order added.
    entries: Vec<(String, Value)>,
    /// Folded key to position in `entries`. Empty while `numbered` holds.
    index: HashMap<String, usize>,
    /// True while the keys are exactly "1" to "N", in order: then a key is
    /// found by its number and `index` isn't needed. An empty array is.
    numbered: bool,
    mark: Mark,
}

/// An empty array: numbered, so its first key 1 starts a sequence.
impl Default for Array {
    fn default() -> Self {
        Array {
            entries: Vec::new(),
            index: HashMap::new(),
            numbered: true,
            mark: Mark::None,
        }
    }
}

/// How an array was made (ARR-15), as LiveCode 11 marks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mark {
    #[default]
    None,
    Sequence,
    Dictionary,
}

/// Arrays are equal when they hold the same keys with equal values, in any
/// order and whatever their marks, as comparing with `is` does in LiveCode.
impl PartialEq for Array {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len()
            && self
                .iter()
                .all(|(key, value)| other.get(key).is_some_and(|v| v == value))
    }
}

/// The form of a key used to find it: keys ignore case. Most keys have no
/// capitals, so they aren't copied.
fn fold(key: &str) -> Cow<'_, str> {
    if key.chars().any(char::is_uppercase) {
        Cow::Owned(key.to_lowercase())
    } else {
        Cow::Borrowed(key)
    }
}

/// The key's number if it is a whole number from 1 written the usual way
/// ("12"; not "012", "1.0" or "+1", which are text keys).
fn position_key(key: &str) -> Option<usize> {
    let n: usize = key.parse().ok()?;
    (n >= 1 && !key.starts_with(['0', '+'])).then_some(n)
}

impl Array {
    pub fn new() -> Self {
        Self::default()
    }

    /// A numbered list: keys 1, 2, 3, ... (VAL-14).
    pub fn from_list(values: impl IntoIterator<Item = Value>) -> Self {
        let entries: Vec<(String, Value)> = values
            .into_iter()
            .enumerate()
            .map(|(i, value)| ((i + 1).to_string(), value))
            .collect();
        Array {
            entries,
            ..Array::default()
        }
    }

    /// Where `key` is in `entries`, if it is there.
    fn position(&self, key: &str) -> Option<usize> {
        if self.numbered {
            position_key(key)
                .filter(|&n| n <= self.entries.len())
                .map(|n| n - 1)
        } else {
            self.index.get(fold(key).as_ref()).copied()
        }
    }

    /// Stop finding keys by number: build the hash index.
    fn unnumber(&mut self) {
        if self.numbered {
            self.numbered = false;
            self.reindex(0);
        }
    }

    /// Point the index at the entries from `from` on, after they moved.
    fn reindex(&mut self, from: usize) {
        for (i, (key, _)) in self.entries.iter().enumerate().skip(from) {
            self.index.insert(fold(key).into_owned(), i);
        }
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.position(key).map(|i| &self.entries[i].1)
    }

    /// Store `value` under `key`, replacing any value already there. An
    /// existing key keeps its first spelling; a new one goes at the end.
    pub fn set(&mut self, key: &str, value: Value) {
        *self.entry_mut(key) = value;
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        self.position(key).map(|i| &mut self.entries[i].1)
    }

    /// The value under `key`, made empty first if there is none, for
    /// storing into nested elements without looking them up twice.
    pub fn entry_mut(&mut self, key: &str) -> &mut Value {
        let i = match self.position(key) {
            Some(i) => i,
            None => {
                // The next number keeps a sequence numbered; any other key
                // needs the index.
                if self.numbered && position_key(key) != Some(self.entries.len() + 1) {
                    self.unnumber();
                }
                if !self.numbered {
                    self.index
                        .insert(fold(key).into_owned(), self.entries.len());
                }
                self.entries.push((key.to_string(), Value::default()));
                self.entries.len() - 1
            }
        };
        &mut self.entries[i].1
    }

    /// Remove an entry. Returns the value it held, if there was one. The
    /// entries after it keep their order.
    pub fn remove(&mut self, key: &str) -> Option<Value> {
        let i = self.position(key)?;
        if self.numbered && i + 1 != self.entries.len() {
            // A gap in the numbers: no longer found by number.
            self.unnumber();
        }
        let (_, value) = self.entries.remove(i);
        if !self.numbered {
            self.index.remove(fold(key).as_ref());
            self.reindex(i);
        }
        if self.entries.is_empty() {
            self.index.clear();
            self.numbered = true;
        }
        Some(value)
    }

    /// The keys, as first written, in the order they were added.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(key, _)| key.as_str())
    }

    /// The entries, in the order of `keys`.
    /// Each key with its value, to change the values in place.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&str, &mut Value)> {
        self.entries.iter_mut().map(|(k, v)| (&**k, v))
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.entries
            .iter()
            .map(|(key, value)| (key.as_str(), value))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn mark(&self) -> Mark {
        self.mark
    }

    pub fn set_mark(&mut self, mark: Mark) {
        self.mark = mark;
    }

    /// Are the keys exactly 1 to N, in any order, with at least one?
    pub fn keys_are_one_to_n(&self) -> bool {
        if self.numbered {
            return !self.entries.is_empty();
        }
        let n = self.entries.len();
        n > 0
            && self
                .entries
                .iter()
                .all(|(key, _)| position_key(key).is_some_and(|k| k <= n))
    }

    /// The values in position order (ARR-17): by number when the keys are
    /// 1 to N, whatever order they were added in; otherwise in the order
    /// added.
    pub fn values_in_position_order(&self) -> Vec<&Value> {
        if self.keys_are_one_to_n() && !self.numbered {
            let mut by_number: Vec<(usize, &Value)> = self
                .entries
                .iter()
                .filter_map(|(key, value)| position_key(key).map(|n| (n, value)))
                .collect();
            by_number.sort_unstable_by_key(|(n, _)| *n);
            by_number.into_iter().map(|(_, value)| value).collect()
        } else {
            self.entries.iter().map(|(_, value)| value).collect()
        }
    }

    /// The value in position `p`, counted from 1 (ARR-17).
    pub fn at_position(&self, p: usize) -> Option<&Value> {
        if self.keys_are_one_to_n() {
            self.get(&p.to_string())
        } else {
            p.checked_sub(1)
                .and_then(|i| self.entries.get(i))
                .map(|(_, value)| value)
        }
    }

    /// Replace positions `from` to `to` (from 1; `to` may be `from - 1` to
    /// replace none) with `with`, if given (ARR-17). A list (keys 1 to N, or
    /// empty) is renumbered, and a position past its end is reached by
    /// adding empty elements, as SenseTalk does; it keeps its mark. Any
    /// other array can only have an element's value replaced, or elements
    /// removed: there is no number to give an element added in between.
    pub fn splice(&mut self, from: usize, to: usize, with: Option<Value>) -> Result<(), String> {
        let from = from.max(1);
        let n = self.entries.len();
        // The common changes, made in place: replacing one element of a
        // list kept in order, adding one at its end, removing its last.
        if self.numbered {
            return match with {
                Some(value) if from == to && to <= n => {
                    self.entries[from - 1].1 = value;
                    Ok(())
                }
                Some(value) if from == n + 1 && (to == n || to == n + 1) => {
                    self.set(&from.to_string(), value);
                    Ok(())
                }
                None if from == n && to >= n => {
                    self.entries.pop();
                    Ok(())
                }
                with => {
                    self.splice_list(from, to, with);
                    Ok(())
                }
            };
        }
        if self.keys_are_one_to_n() {
            self.splice_list(from, to, with);
            return Ok(());
        }
        match with {
            Some(value) if from == to => match self.entries.get_mut(from - 1) {
                Some((_, slot)) => {
                    *slot = value;
                    Ok(())
                }
                None => Err(format!("This array has no element {from}")),
            },
            Some(_) => Err(
                "Only a list (an array keyed 1 to N) can have elements put before or after others"
                    .to_string(),
            ),
            None => {
                let keys: Vec<String> = self
                    .entries
                    .iter()
                    .skip(from - 1)
                    .take((to + 1).saturating_sub(from))
                    .map(|(key, _)| key.clone())
                    .collect();
                for key in keys {
                    self.remove(&key);
                }
                Ok(())
            }
        }
    }

    /// `splice` for a list (keys 1 to N, or none): rebuilt in position
    /// order and renumbered, keeping its mark.
    fn splice_list(&mut self, from: usize, to: usize, with: Option<Value>) {
        let mut values: Vec<Value> = self
            .values_in_position_order()
            .into_iter()
            .cloned()
            .collect();
        while values.len() < from - 1 {
            values.push(Value::default());
        }
        let end = to.min(values.len());
        let removed = end.saturating_sub(from - 1);
        values.splice(from - 1..from - 1 + removed, with);
        let mark = self.mark;
        *self = Array::from_list(values);
        self.mark = mark;
    }

    /// Are the keys whole numbers with none missing between the smallest and
    /// the largest, from any start (`is a numeric sequence`, ARR-16)?
    pub fn keys_are_numeric_run(&self) -> bool {
        if self.keys_are_one_to_n() {
            return true;
        }
        let mut numbers: Vec<i64> = Vec::with_capacity(self.entries.len());
        for (key, _) in &self.entries {
            match key.parse::<i64>() {
                Ok(n) if n.to_string() == *key => numbers.push(n),
                _ => return false,
            }
        }
        numbers.sort_unstable();
        !numbers.is_empty() && numbers.windows(2).all(|w| w[1] == w[0] + 1)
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
    fn keys_come_back_in_the_order_added() {
        // ARR-14.
        let mut a = Array::new();
        for key in ["b", "C", "a"] {
            a.set(key, Value::from(key));
        }
        assert_eq!(a.keys().collect::<Vec<_>>(), vec!["b", "C", "a"]);
        let b = Array::from_list((1..=11).map(|n| Value::from(n.to_string())));
        let keys: Vec<&str> = b.keys().collect();
        assert_eq!(
            keys,
            vec!["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]
        );
    }

    #[test]
    fn a_sequence_is_found_by_number_until_another_key_comes() {
        // ARR-14: keys 1 to N need no index; the first other key builds one,
        // and every key is still found, ignoring case.
        let mut a = Array::from_list(["x", "y", "z"].map(Value::from));
        assert!(a.numbered && a.index.is_empty());
        a.set("4", Value::from("w"));
        assert!(a.numbered, "the next number keeps it numbered");
        assert!(a.keys_are_one_to_n());
        a.set("Name", Value::from("n"));
        assert!(!a.numbered);
        assert_eq!(a.get("2"), Some(&Value::from("y")));
        assert_eq!(a.get("NAME"), Some(&Value::from("n")));
        assert!(!a.keys_are_one_to_n());
        assert_eq!(a.get("01"), None, "01 is a text key, not 1");
    }

    #[test]
    fn removing_keeps_the_order_and_the_index_right() {
        // ARR-14.
        let mut a = Array::from_list(["a", "b", "c", "d"].map(Value::from));
        assert_eq!(a.remove("4"), Some(Value::from("d")));
        assert!(a.numbered, "removing the last number keeps it numbered");
        assert_eq!(a.remove("2"), Some(Value::from("b")));
        assert!(!a.numbered);
        assert_eq!(a.keys().collect::<Vec<_>>(), vec!["1", "3"]);
        assert_eq!(a.get("3"), Some(&Value::from("c")));
        assert_eq!(a.get("2"), None);
        a.set("k", Value::from("v"));
        assert_eq!(a.remove("1"), Some(Value::from("a")));
        assert_eq!(a.get("3"), Some(&Value::from("c")));
        assert_eq!(a.get("K"), Some(&Value::from("v")));
        assert!(!a.keys_are_numeric_run());
        a.remove("3");
        a.remove("k");
        assert!(
            a.is_empty() && a.numbered,
            "empty starts over as a sequence"
        );
        a.set("1", Value::from("again"));
        assert!(a.numbered);
    }

    #[test]
    fn numeric_runs_can_start_anywhere() {
        // ARR-16.
        let mut a = Array::new();
        for key in ["0", "1", "-1"] {
            a.set(key, Value::default());
        }
        assert!(a.keys_are_numeric_run());
        assert!(!a.keys_are_one_to_n());
        a.set("3", Value::default());
        assert!(!a.keys_are_numeric_run());
    }

    #[test]
    fn arrays_are_equal_whatever_their_order_and_mark() {
        let mut a = Array::new();
        a.set("x", Value::from("1"));
        a.set("y", Value::from("2"));
        let mut b = Array::new();
        b.set("Y", Value::from("2"));
        b.set("x", Value::from("1"));
        b.set_mark(Mark::Dictionary);
        assert_eq!(a, b);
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
