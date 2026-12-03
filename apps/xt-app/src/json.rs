//! Reading the page's JSON, and writing JavaScript back to it.

use xt_core::Value;

/// A named entry's text, or empty.
pub fn field<'a>(value: &'a Value, name: &str) -> &'a str {
    let entry = value.as_array().and_then(|a| a.get(name));
    entry.map(Value::text).unwrap_or_default()
}

/// The elements of a JSON array, in order.
pub fn list(value: Option<&Value>) -> Vec<&Value> {
    let Some(array) = value.and_then(Value::as_array) else {
        return Vec::new();
    };
    (1..=array.len())
        .filter_map(|i| array.get(&i.to_string()))
        .collect()
}

/// Text as a JavaScript string, quotes included. (Not `xt_core::json`, which
/// writes text that looks like a number as a number.)
pub fn js_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            // Control characters, and the two line separators that older
            // JavaScript doesn't allow in a string.
            c if c.is_control() || c == '\u{2028}' || c == '\u{2029}' => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn js_array(items: &[String]) -> String {
    let items: Vec<String> = items.iter().map(|s| js_string(s)).collect();
    format!("[{}]", items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_becomes_javascript() {
        assert_eq!(js_string("a \"b\"\\\n"), r#""a \"b\"\\\u000a""#);
        // Text that looks like a number stays text.
        assert_eq!(js_array(&["1e10".into(), "C".into()]), r#"["1e10","C"]"#);
    }
}
