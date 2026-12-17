//! Graphic effects (FX-1 to FX-4): an object's dropShadow, innerShadow,
//! outerGlow, innerGlow, and colorOverlay, each an array of settings, as
//! OXT-Beyond keeps them (observed 2026-12-17).
//!
//! Setting any one key gives the effect all its keys, at OXT's defaults
//! (FX-2); its color reads back as red,green,blue numbers whatever form it
//! was set in (FX-3); setting the whole effect to empty takes it away. The
//! engine only keeps the settings: a backend draws them (FX-4).

use crate::error::XtError;
use crate::value::{Array, Value};

/// The range of each numeric setting, as OXT's Dictionary gives them; a
/// number outside is brought within it, as OXT does (opacity 999 reads
/// 255, observed 2026-12-17).
fn range(key: &str) -> Option<(f64, f64)> {
    match key {
        "opacity" | "size" | "spread" | "range" => Some((0.0, 255.0)),
        "distance" => Some((0.0, 359.0)),
        "angle" => Some((0.0, 360.0)),
        _ => None,
    }
}

/// The effects, by their lowercase property names.
pub const NAMES: [&str; 5] = [
    "dropshadow",
    "innershadow",
    "outerglow",
    "innerglow",
    "coloroverlay",
];

pub fn is_effect(name: &str) -> bool {
    NAMES.contains(&name)
}

/// An effect's keys and their defaults, in the order OXT lists them. The
/// color has no default: it is the key a script always sets first.
fn defaults(name: &str) -> &'static [(&'static str, &'static str)] {
    match name {
        "dropshadow" => &[
            ("distance", "5"),
            ("size", "5"),
            ("color", "0,0,0"),
            ("filter", "box3pass"),
            ("opacity", "191"),
            ("spread", "0"),
            ("blendmode", "normal"),
            ("angle", "60"),
            ("knockout", "true"),
        ],
        "innershadow" => &[
            ("size", "5"),
            ("color", "0,0,0"),
            ("filter", "box3pass"),
            ("opacity", "191"),
            ("spread", "0"),
            ("blendmode", "normal"),
            ("angle", "60"),
            ("distance", "5"),
        ],
        "outerglow" => &[
            ("size", "5"),
            ("color", "0,0,0"),
            ("filter", "box3pass"),
            ("opacity", "191"),
            ("spread", "0"),
            ("blendmode", "normal"),
            ("range", "255"),
        ],
        "innerglow" => &[
            ("source", "edge"),
            ("size", "5"),
            ("color", "0,0,0"),
            ("filter", "box3pass"),
            ("opacity", "191"),
            ("spread", "0"),
            ("blendmode", "normal"),
            ("range", "255"),
        ],
        "coloroverlay" => &[
            ("blendmode", "normal"),
            ("opacity", "191"),
            ("color", "0,0,0"),
        ],
        _ => &[],
    }
}

/// An effect as it is kept (FX-2, FX-3): every key at its default, then the
/// keys `given` sets (names in any case), the color as red,green,blue.
/// `None` for an empty value: the effect is taken away.
pub fn settle(name: &str, given: &Value) -> Result<Option<Value>, XtError> {
    let set = match given {
        Value::Array(a) => a,
        other if other.text().trim().is_empty() => return Ok(None),
        _ => {
            return Err(XtError::new(format!(
                "The {name} is an array of settings, like the {name}[\"color\"]; set it to empty to take it away"
            )))
        }
    };
    if set.is_empty() {
        return Ok(None);
    }
    let mut out = Array::new();
    for (key, value) in defaults(name) {
        out.set(key, Value::from(*value));
    }
    for (key, value) in set.iter() {
        let key = key.to_lowercase();
        let value = if key == "color" {
            Value::from(rgb_text(value.text())?)
        } else if let Some((low, high)) = range(&key) {
            let n: f64 = value.text().trim().parse().map_err(|_| {
                XtError::new(format!(
                    "The {name}[\"{key}\"] is a number, not \"{}\"",
                    value.text()
                ))
            })?;
            Value::from(crate::interp::format_number(n.clamp(low, high).round()))
        } else {
            value.clone()
        };
        out.set(&key, value);
    }
    Ok(Some(Value::from(out)))
}

/// A color as OXT reads an effect's back: red,green,blue, 0 to 255 (FX-3).
fn rgb_text(text: &str) -> Result<String, XtError> {
    let color = crate::color::parse(text)?
        .ok_or_else(|| XtError::new(format!("\"{}\" isn't a color", text.trim())))?;
    let c = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Ok(format!("{},{},{}", c(color.r), c(color.g), c(color.b)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_key_brings_the_rest_and_the_color_is_numbers() {
        let mut a = Array::new();
        a.set("Color", Value::from("red"));
        let Some(Value::Array(out)) = settle("dropshadow", &Value::from(a)).unwrap() else {
            panic!("an effect");
        };
        assert_eq!(
            out.get("color").map(|v| v.text().to_string()),
            Some("255,0,0".into())
        );
        assert_eq!(
            out.get("angle").map(|v| v.text().to_string()),
            Some("60".into())
        );
        assert_eq!(out.len(), 9);
        assert!(settle("outerglow", &Value::from("")).unwrap().is_none());
        let mut a = Array::new();
        a.set("opacity", Value::from("999"));
        let Some(Value::Array(out)) = settle("innerglow", &Value::from(a)).unwrap() else {
            panic!("an effect");
        };
        assert_eq!(
            out.get("opacity").map(|v| v.text().to_string()),
            Some("255".into())
        );
        assert_eq!(
            out.get("color").map(|v| v.text().to_string()),
            Some("0,0,0".into())
        );
        assert!(settle("outerglow", &Value::from("big")).is_err());
    }
}
