//! `arrayEncode` and `arrayDecode` (ARR-22, ARR-23): an array as bytes, in
//! OpenXTalk's own form, so the two programs can read each other's.
//!
//! The form was worked out from what OXT-Beyond 9.7.1's `arrayEncode` gave
//! for small arrays (2026-12-25), and it is the one custom properties have
//! in stack files of format 7000 and later, which `xt-stackfile` reads
//! (OXT-3). A 6 comes first, then one value: a byte that tells its type,
//! and what it holds. Counts are big-endian; a real alone is little-endian.
//!
//! | Type | Value |
//! |---|---|
//! | 0, 5, 7, 9 | empty |
//! | 1, 2 | false, true |
//! | 3 | a whole number, 4 bytes |
//! | 4 | a real, 8 bytes |
//! | 6, 8 | a string: its length in bytes, then UTF-8 |
//! | 10 | binary data: a 4-byte length, then the bytes |
//! | 11, 14 | an empty array |
//! | 12, 15 | an array with the keys 1 to n: a 4-byte count, then the values |
//! | 13 | an array: a 4-byte count, then each key, as a string without a type, and its value |

use crate::error::XtError;
use crate::interp::format_number;
use crate::value::{Array, Kind, Value};

/// What encoded arrays start with.
const START: u8 = 6;

/// Deepest nesting written or read. Both go into arrays by calling
/// themselves, so damaged or hostile data mustn't choose how deep.
const MAX_DEPTH: usize = 100;

fn too_deep(name: &str) -> XtError {
    XtError::new(format!("{name}: the array is nested too deeply"))
}

/// The bytes of an array; anything else is an empty one, as in OpenXTalk.
pub fn encode(value: &Value) -> Result<Vec<u8>, XtError> {
    let mut out = vec![START];
    match value.as_array() {
        Some(_) => write(&mut out, value, 0)?,
        None => out.push(11),
    }
    Ok(out)
}

fn write(out: &mut Vec<u8>, value: &Value, depth: usize) -> Result<(), XtError> {
    if let Some(array) = value.as_array() {
        if depth >= MAX_DEPTH {
            return Err(too_deep("arrayEncode"));
        }
        let count = u32::try_from(array.len())
            .map_err(|_| XtError::new("arrayEncode: the array has too many elements"))?;
        if array.is_empty() {
            out.push(11);
        } else if array.keys_are_one_to_n() {
            out.push(12);
            out.extend(count.to_be_bytes());
            for value in array.values_in_position_order() {
                write(out, value, depth + 1)?;
            }
        } else {
            out.push(13);
            out.extend(count.to_be_bytes());
            for (key, value) in array.iter() {
                write_string(out, key)?;
                write(out, value, depth + 1)?;
            }
        }
        return Ok(());
    }
    if value.is_data() {
        let bytes = value.bytes();
        let count = u32::try_from(bytes.len())
            .map_err(|_| XtError::new("arrayEncode: a value is too long"))?;
        out.push(10);
        out.extend(count.to_be_bytes());
        out.extend(bytes.iter());
        return Ok(());
    }
    let text = value.text();
    // A value a calculation made keeps its type (TYP-3), as OpenXTalk's do.
    match (value.kind(), text.parse::<f64>()) {
        (Some(Kind::Boolean), _) if text == "true" => out.push(2),
        (Some(Kind::Boolean), _) if text == "false" => out.push(1),
        // Only when it reads back as the same number.
        (Some(Kind::Integer | Kind::Real), Ok(n)) if n.is_finite() && format_number(n) == text => {
            out.push(4);
            out.extend(n.to_le_bytes());
        }
        _ if text.is_empty() => out.push(7),
        _ => {
            out.push(8);
            write_string(out, text)?;
        }
    }
    Ok(())
}

/// A string: its length, in two bytes or, from 32,768, in four, the second
/// pair holding the high bits; then its UTF-8.
fn write_string(out: &mut Vec<u8>, text: &str) -> Result<(), XtError> {
    let n = text.len();
    if n < 0x8000 {
        out.extend((n as u16).to_be_bytes());
    } else if n < 0x8000_0000 {
        out.extend(((n & 0x7FFF) as u16 | 0x8000).to_be_bytes());
        out.extend(((n >> 15) as u16).to_be_bytes());
    } else {
        return Err(XtError::new("arrayEncode: a text is too long"));
    }
    out.extend(text.as_bytes());
    Ok(())
}

/// The array that `arrayEncode` made these bytes from.
pub fn decode(bytes: &[u8]) -> Result<Value, XtError> {
    let mut data = Data { left: bytes };
    if data.take(1)? != [START] {
        return Err(damaged());
    }
    let value = data.value(0)?;
    match value.is_array() {
        true => Ok(value),
        false => Err(damaged()),
    }
}

fn damaged() -> XtError {
    XtError::new("arrayDecode: this isn't an array made by arrayEncode, or it is damaged")
}

/// The bytes not read yet.
struct Data<'a> {
    left: &'a [u8],
}

impl<'a> Data<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], XtError> {
        if n > self.left.len() {
            return Err(damaged());
        }
        let (taken, left) = self.left.split_at(n);
        self.left = left;
        Ok(taken)
    }

    /// A big-endian number of `n` bytes.
    fn number(&mut self, n: usize) -> Result<usize, XtError> {
        let bytes = self.take(n)?;
        Ok(bytes.iter().fold(0, |all, b| all << 8 | usize::from(*b)))
    }

    fn string(&mut self) -> Result<String, XtError> {
        let mut n = self.number(2)?;
        if n & 0x8000 != 0 {
            n = (n & 0x7FFF) | (self.number(2)? << 15);
        }
        Ok(String::from_utf8_lossy(self.take(n)?).into_owned())
    }

    /// Nothing is made ready for a count the data claims: each value takes
    /// at least a byte, so what is made can't outgrow what is there.
    fn value(&mut self, depth: usize) -> Result<Value, XtError> {
        if depth > MAX_DEPTH {
            return Err(too_deep("arrayDecode"));
        }
        let kind = self.take(1)?[0];
        Ok(match kind {
            0 | 5 | 7 | 9 => Value::default(),
            1 => Value::typed("false", Kind::Boolean),
            2 => Value::typed("true", Kind::Boolean),
            3 => {
                let n = self.number(4)? as u32 as i32;
                Value::typed(n.to_string(), Kind::Integer)
            }
            4 => {
                let mut bytes = [0; 8];
                bytes.copy_from_slice(self.take(8)?);
                Value::typed(format_number(f64::from_le_bytes(bytes)), Kind::Real)
            }
            6 | 8 => Value::from(self.string()?),
            10 => {
                let n = self.number(4)?;
                Value::from(self.take(n)?.to_vec())
            }
            11 | 14 => Value::from(Array::new()),
            12 | 15 => {
                let mut array = Array::new();
                for i in 1..=self.number(4)? {
                    array.set(&i.to_string(), self.value(depth + 1)?);
                }
                Value::from(array)
            }
            13 => {
                let mut array = Array::new();
                for _ in 0..self.number(4)? {
                    let key = self.string()?;
                    array.set(&key, self.value(depth + 1)?);
                }
                Value::from(array)
            }
            _ => return Err(damaged()),
        })
    }
}
