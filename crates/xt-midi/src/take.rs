//! A take of live MIDI as a Standard MIDI File (MID-13): format 0, one
//! track, its messages where they were played, to the millisecond.

use xt_core::{Array, Value, XtError};

use crate::smf::{file, long, meta};

/// A number from an event's element, held to `most`.
fn number(event: &Array, key: &str, most: u16) -> u16 {
    let text = event.get(key).map(|v| v.text().trim().to_string());
    let value = text.and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0);
    value.round().clamp(0.0, f64::from(most)) as u16
}

/// A message as a file has it. What its elements say counts, as a script may
/// have changed them, or made the event itself; `bytes` only for a system
/// exclusive message. `None` for the clock and such, which files don't have.
fn message(event: &Array) -> Option<Vec<u8>> {
    let kind = event.get("kind").map(|v| v.text().to_lowercase());
    let status = match kind.as_deref().unwrap_or_default() {
        "noteoff" => 0x80,
        "noteon" => 0x90,
        "polyaftertouch" => 0xA0,
        "controlchange" => 0xB0,
        "programchange" => 0xC0,
        "channelpressure" => 0xD0,
        "pitchbend" => 0xE0,
        "sysex" => {
            let bytes = event.get("bytes")?.bytes().into_owned();
            let rest = bytes.strip_prefix(&[0xF0])?;
            let mut out = vec![0xF0];
            long(rest.len() as u32, &mut out);
            out.extend(rest);
            return Some(out);
        }
        _ => return None,
    };
    let channel = number(event, "channel", 16).max(1) as u8 - 1;
    let data = |key| number(event, key, 127) as u8;
    Some(match status {
        0xC0 | 0xD0 => vec![status | channel, data("data1")],
        0xE0 if event.get("value14").is_some() => {
            let bend = number(event, "value14", 16383);
            vec![status | channel, (bend & 0x7F) as u8, (bend >> 7) as u8]
        }
        _ => vec![status | channel, data("data1"), data("data2")],
    })
}

/// The file. A quarter note gets as many ticks as it lasts milliseconds, so
/// one tick is one millisecond whatever the tempo, and the notes are exactly
/// where they were played. `from_first` leaves out the wait before them.
pub fn write(take: &Value, tempo: f64, from_first: bool) -> Result<Vec<u8>, XtError> {
    let beat = (60_000.0 / tempo).round();
    if !(1.0..=32_767.0).contains(&beat) {
        return Err(XtError::new(format!(
            "The tempo of a take must be 2 to 60000, not {tempo}"
        )));
    }
    let mut events = Vec::new();
    for (key, event) in take.as_array().into_iter().flat_map(Array::iter) {
        let wrong = |what| XtError::new(format!("Message {key} of the take {what}"));
        let event = event.as_array().ok_or_else(|| wrong("isn't an array"))?;
        let time = event.get("time").map(|v| v.text().trim().to_string());
        let time = time.and_then(|t| t.parse::<f64>().ok());
        let time = time
            .filter(|t| (0.0..=f64::from(u32::MAX >> 4)).contains(t))
            .ok_or_else(|| wrong("has no time in milliseconds"))?;
        if let Some(message) = message(event) {
            // At the same time, the order they are numbered in counts.
            let place = key.trim().parse::<f64>().unwrap_or(f64::MAX);
            events.push((time.round() as u32, place, message));
        }
    }
    events.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut last = match from_first {
        true => events.first().map_or(0, |e| e.0),
        false => 0,
    };
    let mut track = vec![0];
    meta(0x51, &(beat as u32 * 1000).to_be_bytes()[1..], &mut track);
    for (time, _, message) in events {
        long(time - last, &mut track);
        last = time;
        track.extend(message);
    }
    Ok(file(track, beat as u16))
}
