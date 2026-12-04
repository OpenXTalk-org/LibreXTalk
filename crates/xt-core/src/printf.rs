//! The `format` function (FMT-1): C's `printf` rules, as LiveCode's and
//! OpenXTalk's dictionaries describe them.

use crate::error::XtError;
use crate::interp::to_number;

/// A width or precision longer than this is no real layout.
const LONGEST: usize = 10_000;
/// Digits after the decimal point: a number has no more worth showing.
const MOST_DIGITS: usize = 300;

/// `template` with each `%...` replaced by the next value, and C's escapes,
/// such as `\n`, by the characters they stand for.
pub fn format(template: &str, values: &[String]) -> Result<String, XtError> {
    let chars: Vec<char> = template.chars().collect();
    let mut values = values.iter();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '\\' if i + 1 < chars.len() => {
                let (c, used) = escape(&chars[i + 1..]);
                out.push(c);
                i += 1 + used;
            }
            '%' if chars.get(i + 1) == Some(&'%') => {
                out.push('%');
                i += 2;
            }
            '%' => {
                i += 1;
                let start = i;
                while chars.get(i).is_some_and(|c| "-+ 0#".contains(*c)) {
                    i += 1;
                }
                let flags = &chars[start..i];
                let width = digits(&chars, &mut i).unwrap_or(0).min(LONGEST);
                let precision = if chars.get(i) == Some(&'.') {
                    i += 1;
                    Some(digits(&chars, &mut i).unwrap_or(0))
                } else {
                    None
                };
                // C's sizes, as in `%ld`, change nothing here.
                while chars.get(i).is_some_and(|c| "lhLq".contains(*c)) {
                    i += 1;
                }
                let kind = *chars
                    .get(i)
                    .ok_or_else(|| XtError::new("format: a % needs a letter after it"))?;
                i += 1;
                let value = values.next().ok_or_else(|| {
                    XtError::new(format!("format: there is no value for %{kind}"))
                })?;
                let text = one(kind, value, precision, flags)?;
                pad(&mut out, &text, width, flags);
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    Ok(out)
}

/// The number at `i`, which moves past it.
fn digits(chars: &[char], i: &mut usize) -> Option<usize> {
    let start = *i;
    while chars.get(*i).is_some_and(char::is_ascii_digit) {
        *i += 1;
    }
    let text: String = chars[start..*i].iter().collect();
    // More digits than a number holds is far too wide anyway.
    (*i > start).then(|| text.parse().unwrap_or(LONGEST))
}

/// The character an escape stands for, given what follows the backslash, and
/// how many characters of that it used.
fn escape(rest: &[char]) -> (char, usize) {
    // Up to `most` digits of this base, as `\x41` and `\101`.
    let code = |from: usize, most: usize, base: u32| {
        let digits: Vec<u32> = rest[from..]
            .iter()
            .take(most)
            .map_while(|c| c.to_digit(base))
            .collect();
        let n = digits.iter().fold(0, |n, d| n * base + d);
        (char::from_u32(n).unwrap_or('?'), digits.len())
    };
    match rest[0] {
        'a' => ('\u{7}', 1),
        'b' => ('\u{8}', 1),
        'f' => ('\u{c}', 1),
        'n' => ('\n', 1),
        'r' => ('\r', 1),
        't' => ('\t', 1),
        'v' => ('\u{b}', 1),
        'x' if rest.get(1).is_some_and(char::is_ascii_hexdigit) => {
            let (c, used) = code(1, 2, 16);
            (c, used + 1)
        }
        '0'..='7' => code(0, 3, 8),
        other => (other, 1),
    }
}

/// One value, not yet padded.
fn one(
    kind: char,
    value: &str,
    precision: Option<usize>,
    flags: &[char],
) -> Result<String, XtError> {
    let places = precision.unwrap_or(6).min(MOST_DIGITS);
    let whole = || to_number(value).map(|n| n.round() as i64);
    let signed = |text: String| match flags.iter().find(|f| "+ ".contains(**f)) {
        Some(sign) if !text.starts_with('-') => format!("{sign}{text}"),
        _ => text,
    };
    // A negative number is the one C's 32 bits would hold.
    let unsigned = || {
        whole().map(|n| match i32::try_from(n) {
            Ok(small) => u64::from(small as u32),
            Err(_) => n as u64,
        })
    };
    Ok(match kind {
        's' => value
            .chars()
            .take(precision.unwrap_or(usize::MAX))
            .collect(),
        'c' => char::from_u32(whole()?.clamp(0, 0x10_FFFF) as u32)
            .unwrap_or('?')
            .to_string(),
        'd' | 'i' => signed(whole()?.to_string()),
        'u' => unsigned()?.to_string(),
        'o' => format!("{:o}", unsigned()?),
        'x' => format!("{:x}", unsigned()?),
        'X' => format!("{:X}", unsigned()?),
        'f' => signed(format!("{:.places$}", to_number(value)?)),
        'e' => signed(scientific(to_number(value)?, places)),
        'E' => signed(scientific(to_number(value)?, places).to_uppercase()),
        'g' => signed(shortest(to_number(value)?, places)),
        'G' => signed(shortest(to_number(value)?, places).to_uppercase()),
        other => return Err(XtError::new(format!("format doesn't know %{other}"))),
    })
}

/// `2.32e+02`: C writes the sign and at least two digits of the exponent.
fn scientific(n: f64, places: usize) -> String {
    let text = format!("{n:.places$e}");
    match text.split_once('e') {
        Some((number, power)) => {
            let (sign, power) = match power.strip_prefix('-') {
                Some(p) => ('-', p),
                None => ('+', power),
            };
            format!("{number}e{sign}{power:0>2}")
        }
        None => text,
    }
}

/// `%g`: this many digits in all, in the shorter way, without ending zeros.
fn shortest(n: f64, digits: usize) -> String {
    let digits = digits.max(1);
    let long = scientific(n, digits - 1);
    let power: i32 = long
        .split_once('e')
        .and_then(|(_, p)| p.parse().ok())
        .unwrap_or(0);
    let trim = |t: &str| match t.contains('.') {
        true => t.trim_end_matches('0').trim_end_matches('.').to_string(),
        false => t.to_string(),
    };
    if power < -4 || power >= digits as i32 {
        let (number, power) = long.split_once('e').unwrap_or((&long, "+00"));
        return format!("{}e{power}", trim(number));
    }
    let places = (digits as i32 - 1 - power).max(0) as usize;
    trim(&format!("{n:.places$}"))
}

fn pad(out: &mut String, text: &str, width: usize, flags: &[char]) {
    let missing = width.saturating_sub(text.chars().count());
    if flags.contains(&'-') {
        out.push_str(text);
        out.push_str(&" ".repeat(missing));
    } else if flags.contains(&'0') {
        // The zeros go after the sign.
        let sign = usize::from(text.starts_with(['-', '+', ' ']));
        out.push_str(&text[..sign]);
        out.push_str(&"0".repeat(missing));
        out.push_str(&text[sign..]);
    } else {
        out.push_str(&" ".repeat(missing));
        out.push_str(text);
    }
}
