//! Built-in functions that take whole values, arrays and data, where those
//! in `builtins` take text: matrices (ARR-20), the set commands on arrays
//! (ARR-21), digests (DIG-1), and matching without variables (REX-2).

use crate::digest::digest;
use crate::error::XtError;
use crate::interp::{to_number, NumberFormat};
use crate::regex::Regex;
use crate::value::{Array, Kind, Value};
use std::rc::Rc;

/// The inner names of the set commands' work, which no script can write.
pub const UNION: &str = "$union";
pub const INTERSECT: &str = "$intersect";
pub const DIFFERENCE: &str = "$difference";
pub const SYMMETRIC: &str = "$symmetric";

/// Call one of these; `None` for any other name.
pub fn call(name: &str, args: &[Value], format: &NumberFormat) -> Result<Option<Value>, XtError> {
    let want = |n: usize| -> Result<(), XtError> {
        if args.len() == n {
            return Ok(());
        }
        Err(XtError::new(format!(
            "{name} expects {n} argument(s) but got {}",
            args.len()
        )))
    };
    Ok(Some(match name.to_lowercase().as_str() {
        "matchtext" | "matchchunk" => {
            if args.len() > 2 {
                return Err(XtError::new(format!(
                    "{name} needs a text, a pattern, and then variable names to put what it finds in"
                )));
            }
            want(2)?;
            let regex = pattern(args[1].text(), false)?;
            let text: Vec<char> = args[0].text().chars().collect();
            let found = regex.find(&text, 0, false).map_err(bad_pattern)?;
            Value::typed(found.is_some().to_string(), Kind::Boolean)
        }
        "replacetext" => {
            want(3)?;
            let regex = pattern(args[1].text(), false)?;
            let changed = crate::regex::replace(&regex, args[0].text(), args[2].text());
            Value::from(changed.map_err(bad_pattern)?)
        }
        "arrayencode" => {
            // ARR-22: OpenXTalk's second parameter is the version whose form
            // to write; "7.0" and none give the same, the one written here.
            if args.len() != 2 {
                want(1)?;
            }
            Value::from(crate::array_code::encode(&args[0])?)
        }
        "arraydecode" => {
            want(1)?;
            crate::array_code::decode(&args[0].bytes())?
        }
        "md5digest" => {
            want(1)?;
            Value::from(crate::digest::md5(&args[0].bytes()))
        }
        "sha1digest" => {
            want(1)?;
            Value::from(crate::digest::sha1(&args[0].bytes()))
        }
        "messagedigest" => {
            want(2)?;
            let kind = args[1].text();
            let made = digest(kind.trim(), &args[0].bytes());
            Value::from(made.ok_or_else(|| {
                XtError::new(format!(
                    "messageDigest has no \"{kind}\". Use MD5, SHA-1, SHA-224, SHA-256, SHA-384, SHA-512, SHA3-224, SHA3-256, SHA3-384, or SHA3-512"
                ))
            })?)
        }
        "extents" => {
            want(1)?;
            Value::from(extents(&args[0]).unwrap_or_default())
        }
        "transpose" => {
            want(1)?;
            let mut turned = Array::new();
            for (key, value) in args[0].as_array().into_iter().flat_map(Array::iter) {
                match key.split_once(',') {
                    Some((row, column)) => turned.set(&format!("{column},{row}"), value.clone()),
                    None => turned.set(key, value.clone()),
                }
            }
            Value::Array(Rc::new(turned))
        }
        "matrixmultiply" => {
            want(2)?;
            let product = multiply(&args[0], &args[1], format)?;
            product.map_or_else(Value::default, |array| Value::Array(Rc::new(array)))
        }
        "vectordotproduct" => {
            want(2)?;
            let mut sum = 0.0;
            for (key, value) in args[0].as_array().into_iter().flat_map(Array::iter) {
                if let Some(other) = args[1].as_array().and_then(|b| b.get(key)) {
                    sum += to_number(value.text())? * to_number(other.text())?;
                }
            }
            Value::from(format.format(sum))
        }
        UNION | INTERSECT | DIFFERENCE | SYMMETRIC => {
            let deep = args.get(2).is_some_and(|deep| deep.text() == "true");
            match (args[0].as_array(), args[1].as_array()) {
                (None, None) => args[0].clone(),
                (a, b) => {
                    let (a, b) = (a.cloned().unwrap_or_default(), b.cloned());
                    let made = combine(name, a, &b.unwrap_or_default(), deep);
                    Value::Array(Rc::new(made))
                }
            }
        }
        _ => return Ok(None),
    }))
}

/// A pattern ready to match, or an error that shows what is wrong with it.
pub fn pattern(text: &str, ignore_case: bool) -> Result<Regex, XtError> {
    Regex::new(text, ignore_case).map_err(|why| {
        XtError::new(format!(
            "The regular expression \"{text}\" can't be used: {why}"
        ))
    })
}

pub fn bad_pattern(why: String) -> XtError {
    XtError::new(format!("The regular expression can't be used: {why}"))
}

/// ARR-21: the set commands look only at the keys; an element of the first
/// array keeps its value. With `deep`, arrays under the same key are
/// combined in the same way.
fn combine(how: &str, mut a: Array, b: &Array, deep: bool) -> Array {
    if how == UNION || how == INTERSECT {
        let shared: Vec<String> = a.keys().map(str::to_string).collect();
        for key in shared {
            let Some(other) = b.get(&key) else {
                if how == INTERSECT {
                    a.remove(&key);
                }
                continue;
            };
            let inner = a.get(&key).and_then(Value::as_array).cloned();
            if let (true, Some(inner), Some(other)) = (deep, inner, other.as_array()) {
                let both = combine(how, inner, other, deep);
                a.set(&key, Value::Array(Rc::new(both)));
            }
        }
    }
    if how == INTERSECT {
        return a;
    }
    for (key, value) in b.iter() {
        match a.get(key) {
            Some(_) if how != UNION => {
                a.remove(key);
            }
            None if how != DIFFERENCE => a.set(key, value.clone()),
            _ => {}
        }
    }
    a
}

/// The first and last number each part of the keys has, one part a line:
/// `1,2` and `1,3` for a matrix of two rows and three columns. `None` when
/// a key isn't of whole numbers.
fn extents(value: &Value) -> Option<String> {
    let mut ends: Vec<(i64, i64)> = Vec::new();
    for key in value.as_array()?.keys() {
        let parts: Option<Vec<i64>> = key.split(',').map(|p| p.trim().parse().ok()).collect();
        let parts = parts?;
        if ends.is_empty() {
            ends = parts.iter().map(|n| (*n, *n)).collect();
        }
        if parts.len() != ends.len() {
            return None;
        }
        for ((low, high), n) in ends.iter_mut().zip(parts) {
            (*low, *high) = ((*low).min(n), (*high).max(n));
        }
    }
    let lines: Vec<String> = ends.iter().map(|(a, b)| format!("{a},{b}")).collect();
    Some(lines.join("\n"))
}

/// The matrix product (ARR-20), or `None` when these aren't two matrices, or
/// the first hasn't as many columns as the second has rows: OpenXTalk gives
/// empty for that.
fn multiply(a: &Value, b: &Value, format: &NumberFormat) -> Result<Option<Array>, XtError> {
    let ends = |value: &Value| -> Option<[i64; 4]> {
        let all: Result<Vec<i64>, _> = extents(value)?.split([',', '\n']).map(str::parse).collect();
        <[i64; 4]>::try_from(all.ok()?).ok()
    };
    let (Some([top, bottom, from, to]), Some([row, last_row, left, right])) = (ends(a), ends(b))
    else {
        return Ok(None);
    };
    let (Some(first), Some(second)) = (a.as_array(), b.as_array()) else {
        return Ok(None);
    };
    if (from, to) != (row, last_row) {
        return Ok(None);
    }
    // Missing elements count as 0, but a few far apart don't make a matrix.
    let size = |a: i64, b: i64| b.saturating_sub(a).saturating_add(1);
    let cells = size(top, bottom).saturating_mul(size(left, right));
    if cells.saturating_mul(size(from, to)) > 100_000_000 {
        return Err(XtError::new("matrixMultiply: these arrays are too large"));
    }
    let number = |array: &Array, r: i64, c: i64| match array.get(&format!("{r},{c}")) {
        Some(value) => to_number(value.text()),
        None => Ok(0.0),
    };
    let mut product = Array::new();
    for r in top..=bottom {
        for c in left..=right {
            let mut sum = 0.0;
            for k in from..=to {
                sum += number(first, r, k)? * number(second, k, c)?;
            }
            product.set(&format!("{r},{c}"), Value::from(format.format(sum)));
        }
    }
    Ok(Some(product))
}
