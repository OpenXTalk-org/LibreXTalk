//! Gradients (GRD-1 to GRD-6): a graphic's fillGradient and strokeGradient,
//! as OXT-Beyond keeps them (observed 2026-12-17), and a gradient for each
//! of the eight color slots of any object (backGradient, foreGradient, ...),
//! libreXTalk's own, with the same keys (maintainer, 2026-12-17).
//!
//! A gradient is an array: type, ramp, from, to, via, repeat, mirror, wrap,
//! quality. Setting any key gives it all of them, the points placed in the
//! object's rect as OXT places them (GRD-2); each key is checked and written
//! as OXT reads it back (GRD-3); the points move and stretch with the rect
//! (GRD-4). The engine only keeps the settings: a backend draws them.

use crate::error::XtError;
use crate::interp::format_number;
use crate::value::{Array, Value};

/// The gradient for each color slot, by its lowercase name (GRD-1).
pub const SLOTS: [&str; 8] = [
    "foregradient",
    "backgradient",
    "hilitegradient",
    "bordergradient",
    "topgradient",
    "bottomgradient",
    "shadowgradient",
    "focusgradient",
];

/// The types OXT draws, in its Dictionary's order.
pub const TYPES: [&str; 7] = [
    "linear", "radial", "conical", "diamond", "spiral", "xy", "sqrtxy",
];

/// Where a gradient named `key` is kept on an object, or `None` when the
/// name isn't a gradient's. On a graphic, backGradient is its fillGradient
/// and foreGradient its strokeGradient (GRD-1); only a graphic has those
/// two, as in OXT, where a button's fillGradient is an error.
pub fn stored_name(is_graphic: bool, key: &str) -> Option<Result<&'static str, XtError>> {
    let name = match key {
        "fillgradient" | "strokegradient" if !is_graphic => {
            return Some(Err(XtError::new(format!(
                "Only a graphic has a {key}; other objects have a backGradient and the other color slots' gradients"
            ))))
        }
        "fillgradient" => "fillgradient",
        "strokegradient" => "strokegradient",
        "backgradient" if is_graphic => "fillgradient",
        "foregradient" if is_graphic => "strokegradient",
        _ => *SLOTS.iter().find(|s| **s == key)?,
    };
    Some(Ok(name))
}

/// The keys in the order OXT lists them, with their defaults for `rect`
/// (left, top, right, bottom): from the middle to seven eighths across,
/// via seven eighths down (GRD-2).
fn defaults(rect: [f64; 4]) -> Vec<(&'static str, String)> {
    let [left, top, right, bottom] = rect;
    let (w, h) = (right - left, bottom - top);
    let point =
        |x: f64, y: f64| format!("{},{}", format_number(x.round()), format_number(y.round()));
    let (cx, cy) = (left + w / 2.0, top + h / 2.0);
    vec![
        ("quality", "normal".into()),
        ("ramp", "0.00000,255,255,255\n1.00000,0,0,0,0".into()),
        ("via", point(cx, top + h * 0.875)),
        ("mirror", "false".into()),
        ("wrap", "false".into()),
        ("from", point(cx, cy)),
        ("to", point(left + w * 0.875, cy)),
        ("repeat", "1".into()),
        ("type", "linear".into()),
    ]
}

/// A gradient as it is kept (GRD-2, GRD-3): every key, the ones `given` sets
/// (names in any case) checked and written as OXT reads them. `None` for an
/// empty value: the gradient is taken away.
pub fn settle(name: &str, given: &Value, rect: [f64; 4]) -> Result<Option<Value>, XtError> {
    let set = match given {
        Value::Array(a) => a,
        other if other.text().trim().is_empty() => return Ok(None),
        _ => {
            return Err(XtError::new(format!(
                "The {name} is an array of settings, like the {name}[\"type\"]; set it to empty to take it away"
            )))
        }
    };
    if set.is_empty() {
        return Ok(None);
    }
    let mut out = Array::new();
    for (key, value) in defaults(rect) {
        out.set(key, Value::from(value));
    }
    for (key, value) in set.iter() {
        let key = key.to_lowercase();
        let text = value.text().trim().to_string();
        let checked = match key.as_str() {
            "type" => {
                let t = text.to_lowercase();
                if !TYPES.contains(&t.as_str()) {
                    return Err(XtError::new(format!(
                        "A gradient's type is linear, radial, conical, diamond, spiral, xy, or sqrtxy, not \"{text}\""
                    )));
                }
                t
            }
            "quality" => match text.to_lowercase().as_str() {
                q @ ("normal" | "good") => q.to_string(),
                _ => {
                    return Err(XtError::new(format!(
                        "A gradient's quality is normal or good, not \"{text}\""
                    )))
                }
            },
            "mirror" | "wrap" => match text.to_lowercase().as_str() {
                b @ ("true" | "false") => b.to_string(),
                _ => {
                    return Err(XtError::new(format!(
                        "A gradient's {key} is true or false, not \"{text}\""
                    )))
                }
            },
            "repeat" => {
                let n = number(&key, &text)?;
                format_number(n.round().clamp(1.0, 255.0))
            }
            "from" | "to" | "via" => {
                let parts: Vec<&str> = text.split(',').collect();
                if parts.len() != 2 {
                    return Err(XtError::new(format!(
                        "A gradient's {key} is a point (two numbers), not \"{text}\""
                    )));
                }
                let x = number(&key, parts[0])?;
                let y = number(&key, parts[1])?;
                format!("{},{}", format_number(x), format_number(y))
            }
            "ramp" => ramp(&text)?,
            _ => {
                out.set(&key, value.clone());
                continue;
            }
        };
        out.set(&key, Value::from(checked));
    }
    Ok(Some(Value::from(out)))
}

fn number(key: &str, text: &str) -> Result<f64, XtError> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .ok_or_else(|| {
            XtError::new(format!(
                "A gradient's {key} needs numbers, not \"{}\"",
                text.trim()
            ))
        })
}

/// A ramp's stops, one a line: position (0 to 1, five decimals), red, green,
/// blue, and an alpha when one is given, as OXT writes them (GRD-3).
fn ramp(text: &str) -> Result<String, XtError> {
    let mut lines = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let items: Vec<&str> = line.split(',').collect();
        if !(4..=5).contains(&items.len()) {
            return Err(XtError::new(format!(
                "A gradient stop is position,red,green,blue and maybe an alpha, not \"{line}\""
            )));
        }
        let position = number("ramp", items[0])?.clamp(0.0, 1.0);
        let mut stop = format!("{position:.5}");
        for item in &items[1..] {
            let n = number("ramp", item)?.round().clamp(0.0, 255.0);
            stop.push(',');
            stop.push_str(&format_number(n));
        }
        lines.push(stop);
    }
    Ok(lines.join("\n"))
}

/// A gradient's points moved and stretched from the rect `old` to `new`, as
/// OXT moves them with its object (GRD-4).
pub fn remap(gradient: &Array, old: [f64; 4], new: [f64; 4]) -> Array {
    let mut out = gradient.clone();
    let along = |v: f64, o0: f64, o1: f64, n0: f64, n1: f64| {
        let span = o1 - o0;
        if span.abs() < f64::EPSILON {
            v - o0 + n0
        } else {
            n0 + (v - o0) * (n1 - n0) / span
        }
    };
    for key in ["from", "to", "via"] {
        let Some(text) = gradient.get(key).map(|v| v.text().to_string()) else {
            continue;
        };
        let mut parts = text.split(',').map(|p| p.trim().parse::<f64>());
        if let (Some(Ok(x)), Some(Ok(y))) = (parts.next(), parts.next()) {
            let x = along(x, old[0], old[2], new[0], new[2]).round();
            let y = along(y, old[1], old[3], new[1], new[3]).round();
            out.set(
                key,
                Value::from(format!("{},{}", format_number(x), format_number(y))),
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(v: &Value, k: &str) -> String {
        match v {
            Value::Array(a) => a.get(k).map(|v| v.text().to_string()).unwrap_or_default(),
            _ => String::new(),
        }
    }

    #[test]
    fn one_key_places_the_rest_in_the_rect() {
        let mut a = Array::new();
        a.set("Type", Value::from("Radial"));
        let g = settle("fillgradient", &Value::from(a), [64.0, 64.0, 192.0, 192.0])
            .unwrap()
            .unwrap();
        assert_eq!(key(&g, "from"), "128,128");
        assert_eq!(key(&g, "to"), "176,128");
        assert_eq!(key(&g, "via"), "128,176");
        assert_eq!(key(&g, "type"), "radial");
        let Value::Array(a) = &g else { panic!() };
        let moved = remap(a, [64.0, 64.0, 192.0, 192.0], [100.0, 100.0, 356.0, 228.0]);
        assert_eq!(moved.get("from").unwrap().text(), "228,164");
        assert_eq!(moved.get("to").unwrap().text(), "324,164");
        assert_eq!(moved.get("via").unwrap().text(), "228,212");
        assert_eq!(
            ramp("0,255,0,0\n0.5,0,255,0,128\n1,0,0,255").unwrap(),
            "0.00000,255,0,0\n0.50000,0,255,0,128\n1.00000,0,0,255"
        );
    }
}
