//! `binaryEncode` and `binaryDecode` (BIN-10, BIN-11), as LiveCode's
//! dictionary documents them (docs only; see CLEANROOM.md). A format list
//! is a run of letters, each with an optional amount (a whole number or
//! `*`):
//!
//! | letter | encodes / decodes |
//! |---|---|
//! | `a`, `A` | text: padded with nulls (`a`) or spaces (`A`); decoding `A` drops trailing spaces and nulls |
//! | `b`, `B` | bits as `0`/`1` text, low bit (`b`) or high bit (`B`) first in each byte |
//! | `h`, `H` | hex digits, low (`h`) or high (`H`) nibble first in each byte |
//! | `c`, `C` | 1-byte integer, signed / unsigned |
//! | `s`, `S` | 2-byte integer, signed / unsigned, the machine's byte order |
//! | `i`, `I` | 4-byte integer, signed / unsigned, the machine's byte order |
//! | `n`, `m` | 2-byte integer, signed / unsigned, big-endian (network order) |
//! | `N`, `M` | 4-byte integer, signed / unsigned, big-endian |
//! | `f`, `d` | 4- / 8-byte floating point, the machine's byte order |
//! | `x` | a null byte (encoding), a skipped byte (decoding) |
//!
//! The documentation leaves some cases open; the choices here are
//! Provisional: a number too big for its field keeps its low bits;
//! text where a number is needed is an error; encoding with too few values
//! is an error; decoding stops where the data runs out. For decoding, a
//! numeric or hex entry with an amount fills that many variables, one value
//! each (the documentation's rule; its example disagrees), and the result
//! counts the variables filled.

use crate::error::XtError;
use crate::value::Value;

/// One entry of a format list: its letter and amount (`None` for `*`).
struct Entry {
    letter: char,
    amount: Option<usize>,
}

fn parse(formats: &str) -> Result<Vec<Entry>, XtError> {
    let mut out = Vec::new();
    let mut chars = formats.chars().filter(|c| !c.is_whitespace()).peekable();
    while let Some(letter) = chars.next() {
        if !"aAbBhHcCsSiInNmMfdx".contains(letter) {
            return Err(XtError::new(format!(
                "\"{letter}\" is not a binary format letter"
            )));
        }
        let amount = if chars.peek() == Some(&'*') {
            chars.next();
            None
        } else {
            let mut digits = String::new();
            while let Some(d) = chars.peek().filter(|c| c.is_ascii_digit()) {
                digits.push(*d);
                chars.next();
            }
            // No amount means 1.
            Some(digits.parse().unwrap_or(1))
        };
        out.push(Entry { letter, amount });
    }
    Ok(out)
}

/// The byte width of a numeric letter.
fn width(letter: char) -> usize {
    match letter {
        'c' | 'C' => 1,
        's' | 'S' | 'n' | 'm' => 2,
        'i' | 'I' | 'N' | 'M' | 'f' => 4,
        _ => 8,
    }
}

fn big_endian(letter: char) -> bool {
    match letter {
        'n' | 'm' | 'N' | 'M' => true,
        // `c` and `C` have one byte; the rest use the machine's order.
        _ => cfg!(target_endian = "big"),
    }
}

/// The next value to encode, or an error naming the letter that needed it.
fn take<'a>(next: &mut std::slice::Iter<'a, Value>, what: char) -> Result<&'a Value, XtError> {
    next.next()
        .ok_or_else(|| XtError::new(format!("binaryEncode needs another value for \"{what}\"")))
}

/// `binaryEncode(formats, value1, value2, ...)` (BIN-10).
pub fn encode(formats: &str, values: &[Value]) -> Result<Vec<u8>, XtError> {
    let mut out = Vec::new();
    let mut next = values.iter();
    for e in parse(formats)? {
        match e.letter {
            'x' => {
                // A value is still given for `x`, and ignored.
                take(&mut next, 'x')?;
                out.extend(std::iter::repeat_n(0, e.amount.unwrap_or(1)));
            }
            'a' | 'A' => {
                let bytes = take(&mut next, e.letter)?.bytes().into_owned();
                let n = e.amount.unwrap_or(bytes.len());
                let pad = if e.letter == 'a' { 0 } else { b' ' };
                out.extend((0..n).map(|i| *bytes.get(i).unwrap_or(&pad)));
            }
            'b' | 'B' => {
                let text = take(&mut next, e.letter)?.text().to_string();
                let bits: Vec<bool> = text.chars().map(|c| c == '1').collect();
                let n = e.amount.unwrap_or(bits.len());
                for chunk in (0..n).collect::<Vec<_>>().chunks(8) {
                    let mut byte = 0u8;
                    for (k, &i) in chunk.iter().enumerate() {
                        if *bits.get(i).unwrap_or(&false) {
                            byte |= if e.letter == 'B' { 0x80 >> k } else { 1 << k };
                        }
                    }
                    out.push(byte);
                }
            }
            'h' | 'H' => {
                let text = take(&mut next, e.letter)?.text().to_string();
                let digits: Vec<u8> = text
                    .chars()
                    .map(|c| c.to_digit(16).unwrap_or(0) as u8)
                    .collect();
                let n = e.amount.unwrap_or(digits.len());
                for pair in (0..n).collect::<Vec<_>>().chunks(2) {
                    let first = *digits.get(pair[0]).unwrap_or(&0);
                    let second = pair.get(1).map_or(0, |&i| *digits.get(i).unwrap_or(&0));
                    out.push(if e.letter == 'H' {
                        (first << 4) | second
                    } else {
                        first | (second << 4)
                    });
                }
            }
            letter => {
                // Numbers: the amount is how many values; `*` is all the rest.
                let count = match e.amount {
                    Some(n) => n,
                    None => usize::MAX,
                };
                let mut done = 0;
                while done < count {
                    let value = if e.amount.is_none() {
                        match next.next() {
                            Some(v) => v,
                            None => break,
                        }
                    } else {
                        take(&mut next, letter)?
                    };
                    let n = crate::interp::to_number(value.text())?;
                    out.extend(number_bytes(letter, n));
                    done += 1;
                }
            }
        }
    }
    Ok(out)
}

fn number_bytes(letter: char, n: f64) -> Vec<u8> {
    let mut bytes = match letter {
        'f' => (n as f32).to_le_bytes().to_vec(),
        'd' => n.to_le_bytes().to_vec(),
        _ => {
            // Integers keep their low bits, as `numToByte` does.
            let whole = n.trunc() as i64;
            whole.to_le_bytes()[..width(letter)].to_vec()
        }
    };
    if big_endian(letter) {
        bytes.reverse();
    }
    bytes
}

/// `binaryDecode(formats, data, variables...)` (BIN-11): the value for
/// each variable (`None` leaves it unchanged), and how many were filled.
pub fn decode(
    formats: &str,
    data: &[u8],
    slots: usize,
) -> Result<(Vec<Option<Value>>, usize), XtError> {
    let mut out: Vec<Option<Value>> = Vec::new();
    let mut at = 0;
    let mut filled = 0;
    'entries: for e in parse(formats)? {
        if out.len() >= slots {
            break;
        }
        let rest = &data[at.min(data.len())..];
        match e.letter {
            'x' => {
                at += e.amount.unwrap_or(rest.len());
                out.push(None);
            }
            'a' | 'A' => {
                if rest.is_empty() {
                    break;
                }
                let n = e.amount.unwrap_or(rest.len()).min(rest.len());
                let mut bytes = &rest[..n];
                if e.letter == 'A' {
                    while let Some((&last, init)) = bytes.split_last() {
                        if last == b' ' || last == 0 {
                            bytes = init;
                        } else {
                            break;
                        }
                    }
                }
                out.push(Some(Value::from(crate::value::latin1_text(bytes))));
                filled += 1;
                at += n;
            }
            'b' | 'B' => {
                if rest.is_empty() {
                    break;
                }
                let n = e.amount.unwrap_or(rest.len() * 8).min(rest.len() * 8);
                let bits: String = (0..n)
                    .map(|i| {
                        let byte = rest[i / 8];
                        let k = i % 8;
                        let on = if e.letter == 'B' {
                            byte & (0x80 >> k)
                        } else {
                            byte & (1 << k)
                        };
                        if on != 0 {
                            '1'
                        } else {
                            '0'
                        }
                    })
                    .collect();
                out.push(Some(Value::from(bits)));
                filled += 1;
                at += n.div_ceil(8);
            }
            'h' | 'H' => {
                // One variable for all the digits, as OXT-Beyond fills it
                // (observed 2026-12-25). An amount past the data's end
                // fills none; no amount is one digit.
                let n = e.amount.unwrap_or(rest.len() * 2);
                if out.len() >= slots || n.div_ceil(2) > rest.len() {
                    break 'entries;
                }
                let high_first = e.letter == 'H';
                let digits: String = (0..n)
                    .map(|i| {
                        let high = (i % 2 == 0) == high_first;
                        let nibble = if high {
                            rest[i / 2] >> 4
                        } else {
                            rest[i / 2] & 0x0F
                        };
                        char::from(b"0123456789abcdef"[usize::from(nibble)])
                    })
                    .collect();
                out.push(Some(Value::from(digits)));
                filled += 1;
                at += n.div_ceil(2);
            }
            letter => {
                // One variable per number; `*` is as many as the data holds.
                let w = width(letter);
                let n = e.amount.unwrap_or(rest.len() / w);
                for i in 0..n {
                    let start = i * w;
                    if out.len() >= slots || start + w > rest.len() {
                        break 'entries;
                    }
                    out.push(Some(Value::from(number_text(
                        letter,
                        &rest[start..start + w],
                    ))));
                    filled += 1;
                }
                at += n * w;
            }
        }
    }
    Ok((out, filled))
}

fn number_text(letter: char, bytes: &[u8]) -> String {
    let mut le = bytes.to_vec();
    if big_endian(letter) {
        le.reverse();
    }
    let mut buf = [0u8; 8];
    buf[..le.len()].copy_from_slice(&le);
    let raw = u64::from_le_bytes(buf);
    let bits = 8 * le.len() as u32;
    match letter {
        'f' => crate::interp::format_number(f64::from(f32::from_le_bytes([
            le[0], le[1], le[2], le[3],
        ]))),
        'd' => crate::interp::format_number(f64::from_le_bytes(buf)),
        'c' | 's' | 'i' | 'n' | 'N' => {
            // Signed: extend the sign from the top bit.
            let shift = 64 - bits;
            (((raw << shift) as i64) >> shift).to_string()
        }
        _ => raw.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enc(f: &str, vals: &[&str]) -> Vec<u8> {
        let values: Vec<Value> = vals.iter().map(|v| Value::from(*v)).collect();
        encode(f, &values).unwrap()
    }

    #[test]
    fn the_documented_examples() {
        assert_eq!(enc("a", &["Q"]), b"Q");
        assert_eq!(enc("A5", &["QED"]), b"QED  ");
        assert_eq!(enc("B*", &["01111111"]), vec![127]);
        assert_eq!(enc("H", &["3"]), vec![0x30]);
    }

    #[test]
    fn integers_in_every_size_and_order() {
        assert_eq!(enc("n", &["-2"]), vec![0xFF, 0xFE]);
        assert_eq!(enc("M", &["16909060"]), vec![1, 2, 3, 4]);
        assert_eq!(enc("C2", &["255", "256"]), vec![255, 0], "low bits kept");
        assert_eq!(enc("m*", &["1", "2"]), vec![0, 1, 0, 2]);
        let (vals, n) = decode("nMC", &[0xFF, 0xFE, 1, 2, 3, 4, 200], 3).unwrap();
        let shown: Vec<String> = vals.into_iter().map(|v| v.unwrap().into_text()).collect();
        assert_eq!(shown, vec!["-2", "16909060", "200"]);
        assert_eq!(n, 3);
    }

    #[test]
    fn floats_round_trip() {
        let bytes = enc("dfx", &["1.5", "-0.25", ""]);
        assert_eq!(bytes.len(), 13);
        let (vals, _) = decode("df", &bytes, 2).unwrap();
        assert_eq!(vals[0].clone().unwrap().into_text(), "1.5");
        assert_eq!(vals[1].clone().unwrap().into_text(), "-0.25");
    }

    #[test]
    fn decoding_text_bits_hex_and_skips() {
        let data = b"AB  \x0F\xF0";
        let (vals, n) = decode("A4xh2", data, 3).unwrap();
        assert_eq!(vals[0].clone().unwrap().into_text(), "AB");
        assert!(vals[1].is_none(), "x leaves its variable alone");
        assert_eq!(
            vals[2].clone().unwrap().into_text(),
            "0f",
            "low nibble of F0 first, both in one"
        );
        assert_eq!(n, 2);
        let (vals, _) = decode("B8", &[0b1000_0001], 1).unwrap();
        assert_eq!(vals[0].clone().unwrap().into_text(), "10000001");
    }

    #[test]
    fn running_out_and_bad_input() {
        let (vals, n) = decode("NN", &[0, 0, 0, 1, 0], 2).unwrap();
        assert_eq!((vals.len(), n), (1, 1), "stops where the data runs out");
        assert!(encode("n", &[]).is_err());
        assert!(encode("n", &[Value::from("x")]).is_err());
        assert!(encode("q", &[Value::from("1")]).is_err());
    }
}
