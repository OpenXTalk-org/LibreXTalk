//! Calls to code outside the engine (FGN-1): a database now, C libraries
//! later (docs/design/foreign-code.md).
//!
//! A native function (LIB-6) runs inside the engine. That isn't possible
//! for C code in the native app, where the engine is WebAssembly and the C
//! code is in the app around it. So a foreign call is a *request*: the
//! engine works out everything the call needs, hands it to the host, and
//! the script waits until the host answers, at once or later.
//!
//! Only values cross, both ways. The outside code never sees the script's
//! variables, and what it opens stays on its side as a number from
//! [`Handles`], never an address.

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::base64;
use crate::error::XtError;
use crate::value::{Bytes, Kind, Value};

/// The sound bank that is in no file (SBK-13): whatever plays, with the
/// sounds it has itself; the engine's voices where there is nothing else.
pub const INTERNAL_BANK: &str = "internal";

/// One function or command of a library outside the engine, as the engine
/// needs to know it.
#[derive(Debug, Clone, Copy)]
pub struct ForeignFn {
    /// Our own name for it, which the host is given.
    pub name: &'static str,
    /// The same function's name in other xTalks.
    pub synonym: &'static str,
    /// It reaches files, so the script must be allowed to (URL-3).
    pub files: bool,
    /// Which argument (from 0) is a file's path: the engine makes it start
    /// at the default folder (FLD-1).
    pub path: Option<usize>,
    /// The first argument (from 0) that is a variable's *name* (FGN-3). The
    /// host gets the values instead, in order.
    pub variables: Option<usize>,
}

/// A call, ready for the host: every argument is a value.
#[derive(Debug, Clone)]
pub struct ForeignCall {
    pub library: &'static str,
    pub name: &'static str,
    pub args: Vec<Value>,
}

/// What a script has open outside the engine, by number (FGN-2). A number
/// is never used again, so an old one finds nothing instead of something
/// else, and a wrong one is an ordinary error, never a crash.
#[derive(Debug)]
pub struct Handles<T> {
    last: u64,
    open: BTreeMap<u64, T>,
}

impl<T> Default for Handles<T> {
    fn default() -> Self {
        Handles {
            last: 0,
            open: BTreeMap::new(),
        }
    }
}

impl<T> Handles<T> {
    /// Keep something, and give the number it is known by.
    pub fn add(&mut self, item: T) -> u64 {
        self.last += 1;
        self.open.insert(self.last, item);
        self.last
    }

    /// The number the next one will have.
    pub fn next(&self) -> u64 {
        self.last + 1
    }

    pub fn get(&self, number: u64) -> Option<&T> {
        self.open.get(&number)
    }

    pub fn get_mut(&mut self, number: u64) -> Option<&mut T> {
        self.open.get_mut(&number)
    }

    /// How many are open.
    pub fn count(&self) -> usize {
        self.open.len()
    }

    /// Take it out. Rust closes it when the caller is done with it.
    pub fn remove(&mut self, number: u64) -> Option<T> {
        self.open.remove(&number)
    }

    /// Everything open, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = (u64, &T)> {
        self.open.iter().map(|(n, item)| (*n, item))
    }

    /// Close all that `keep` says no to.
    pub fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) {
        self.open.retain(|_, item| keep(item));
    }
}

/// Values as one line of text (FGN-4), for a host in another program: each
/// is a letter for what it is, then its bytes in base64, with commas
/// between. Arrays don't cross yet; none of the calls takes one.
pub fn to_wire(values: &[Value]) -> String {
    let one = |value: &Value| match value {
        Value::Data(bytes) => format!("b{}", coded(bytes.as_bytes())),
        value if value.kind() == Some(Kind::Nothing) => "n".to_string(),
        value => format!("t{}", coded(value.text().as_bytes())),
    };
    values.iter().map(one).collect::<Vec<_>>().join(",")
}

/// The values in a line from [`to_wire`].
pub fn from_wire(line: &str) -> Result<Vec<Value>, XtError> {
    let bad = || XtError::new("A call to outside code was garbled on its way");
    if line.is_empty() {
        return Ok(Vec::new());
    }
    line.split(',')
        .map(|one| {
            // `get`, as a letter outside ASCII is more than one byte.
            let code = one.get(1..).ok_or_else(bad)?;
            let bytes = base64::decode(code)?;
            match &one[..1] {
                "n" => Ok(Value::nothing()),
                "b" => Ok(Value::Data(Rc::new(Bytes::new(bytes)))),
                "t" => Ok(String::from_utf8(bytes).map_err(|_| bad())?.into()),
                _ => Err(bad()),
            }
        })
        .collect()
}

/// A call's answer as a line of text: its value, or `e` and the error that
/// stops the script.
pub fn answer_to_wire(answer: &Result<Value, XtError>) -> String {
    match answer {
        Ok(value) => to_wire(std::slice::from_ref(value)),
        Err(error) => format!("e{}", coded(error.message.as_bytes())),
    }
}

pub fn answer_from_wire(line: &str) -> Result<Value, XtError> {
    if let Some(code) = line.strip_prefix('e') {
        let message = base64::decode(code)?;
        return Err(XtError::new(String::from_utf8_lossy(&message)));
    }
    Ok(from_wire(line)?.pop().unwrap_or_default())
}

fn coded(bytes: &[u8]) -> String {
    base64::encode(bytes).replace('\n', "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fgn_4_values_cross_unchanged() {
        let long = "x".repeat(500);
        let data = Value::Data(Rc::new(Bytes::new(vec![0, 200, 10, 44])));
        let values = ["", "a,b\nc", "é€ \u{1F600}", &long].map(Value::from);
        let mut values = values.to_vec();
        values.extend([data, Value::nothing()]);
        let line = to_wire(&values);
        assert!(!line.contains('\n'));
        let back = from_wire(&line).unwrap();
        assert_eq!(back.len(), values.len());
        for (a, b) in values.iter().zip(&back) {
            assert_eq!(a.text(), b.text());
            assert_eq!(a.is_data(), b.is_data());
        }
        assert_eq!(back[5].kind(), Some(Kind::Nothing));
        assert!(from_wire("").unwrap().is_empty());
        let error = answer_to_wire(&Err(XtError::new("no, \"é\"")));
        assert_eq!(answer_from_wire(&error).unwrap_err().message, "no, \"é\"");
        for bad in ["x", "zYQ==", "é"] {
            assert!(from_wire(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn fgn_2_numbers_are_not_used_again() {
        let mut open = Handles::default();
        let first = open.add("a");
        assert_eq!(open.remove(first), Some("a"));
        assert_ne!(open.add("b"), first);
        assert_eq!(open.get(first), None);
    }
}
