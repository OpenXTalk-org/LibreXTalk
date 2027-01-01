//! A take of live MIDI as a Standard MIDI File (MID-13): format 0, one
//! track, its messages where they were played, to the millisecond; and such
//! a file as a take (MID-15).

use xt_core::{base64, Array, Value, XtError};

use crate::smf::{file, long, meta};

/// A number from an event's element, held to `most`.
fn number(event: &Array, key: &str, most: u16) -> u16 {
    let text = event.get(key).map(|v| v.text().trim().to_string());
    let value = text.and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0);
    value.round().clamp(0.0, f64::from(most)) as u16
}

/// A message's bytes. What its elements say counts, as a script may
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
            return Some(bytes).filter(|b| b.first() == Some(&0xF0));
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

/// A take's messages as their time, their number, and their bytes, in the
/// order of the times; at the same time, the order of their numbers counts.
fn messages(take: &Value) -> Result<Vec<(f64, f64, Vec<u8>)>, XtError> {
    if !take.is_array() && !take.text().is_empty() {
        return Err(XtError::new(
            "That isn't a take, as midiStopRecording gives one",
        ));
    }
    let mut events = Vec::new();
    for (key, event) in take.as_array().into_iter().flat_map(Array::iter) {
        let wrong = |what| XtError::new(format!("Message {key} of the take {what}"));
        let event = event.as_array().ok_or_else(|| wrong("isn't an array"))?;
        let time = event.get("time").map(|v| v.text().trim().to_string());
        let time = time.and_then(|t| t.parse::<f64>().ok());
        // No longer than a day.
        let time = time
            .filter(|t| (0.0..=86_400_000.0).contains(t))
            .ok_or_else(|| wrong("has no time in milliseconds"))?;
        if let Some(message) = message(event) {
            let place = key.trim().parse::<f64>().unwrap_or(f64::MAX);
            events.push((time, place, message));
        }
    }
    events.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    Ok(events)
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
    let events = messages(take)?;
    let mut last = match from_first {
        true => events.first().map_or(0, |e| e.0.round() as u32),
        false => 0,
    };
    let mut track = vec![0];
    meta(0x51, &(beat as u32 * 1000).to_be_bytes()[1..], &mut track);
    for (time, _, message) in events {
        let time = time.round() as u32;
        long(time - last, &mut track);
        last = time;
        track.push(message[0]);
        // A file says how long a system exclusive message is.
        if message[0] == 0xF0 {
            long(message.len() as u32 - 1, &mut track);
        }
        track.extend(&message[1..]);
    }
    Ok(file(track, beat as u16))
}

/// The take as lines for a port to play (MID-14): milliseconds, a space, and
/// the message in base64, in the order of their times.
pub fn lines(take: &Value) -> Result<String, XtError> {
    let line = |(time, _, bytes): &(f64, f64, Vec<u8>)| format!("{time} {}", base64::encode(bytes));
    Ok(messages(take)?
        .iter()
        .map(line)
        .collect::<Vec<_>>()
        .join("\n"))
}

/// A file's bytes, read from the front. Every read may find it ends.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(taken)
    }

    fn byte(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }

    /// Seven bits to a byte, at most four of them.
    fn long(&mut self) -> Option<u32> {
        let mut n = 0;
        for _ in 0..4 {
            let byte = self.byte()?;
            n = n << 7 | u32::from(byte & 0x7F);
            if byte < 0x80 {
                return Some(n);
            }
        }
        None
    }

    /// A chunk: its name and what is in it. One cut short, as a file that
    /// didn't come whole has, is what there is of it.
    fn chunk(&mut self) -> Option<(&'a [u8], Reader<'a>)> {
        let name = self.take(4)?;
        let size = u32::from_be_bytes(self.take(4)?.try_into().ok()?) as usize;
        let size = size.min(self.0.len());
        Some((name, Reader(self.take(size)?)))
    }
}

/// What a track has at a tick: a message, or a new tempo.
enum Item {
    Message(Vec<u8>),
    /// Microseconds in a quarter note.
    Tempo(u32),
}

/// A track's items with their ticks. A track that breaks off gives what came
/// before.
fn track(mut data: Reader, into: &mut Vec<(u64, Item)>) {
    let mut at = 0;
    let mut running = 0;
    while let Some(wait) = data.long() {
        at += u64::from(wait);
        let Some(&next) = data.0.first() else { return };
        // A message may leave out its first byte when it is as before.
        let status = match next {
            0x80.. => data.byte().unwrap_or(next),
            _ => running,
        };
        let item = match status {
            0x80..=0xEF => {
                running = status;
                let count = if matches!(status & 0xF0, 0xC0 | 0xD0) {
                    1
                } else {
                    2
                };
                data.take(count).map(|rest| [&[status], rest].concat())
            }
            // A later piece of a system exclusive message (F7) goes on from
            // the one before.
            0xF0 | 0xF7 => {
                let size = data.long();
                let Some(rest) = size.and_then(|n| data.take(n as usize)) else {
                    return;
                };
                if status == 0xF7 {
                    if let Some((_, Item::Message(last))) = into.last_mut() {
                        if last[0] == 0xF0 && last.last() != Some(&0xF7) {
                            last.extend(rest);
                            continue;
                        }
                    }
                }
                match status {
                    0xF0 => Some([&[0xF0], rest].concat()),
                    _ => Some(rest.to_vec()).filter(|r| !r.is_empty()),
                }
            }
            0xFF => {
                let Some(kind) = data.byte() else { return };
                let size = data.long();
                let Some(rest) = size.and_then(|n| data.take(n as usize)) else {
                    return;
                };
                match (kind, rest) {
                    (0x51, &[a, b, c]) => {
                        into.push((at, Item::Tempo(u32::from_be_bytes([0, a, b, c]))));
                    }
                    (0x2F, _) => return,
                    _ => {}
                }
                continue;
            }
            _ => None,
        };
        let Some(message) = item else { return };
        into.push((at, Item::Message(message)));
    }
}

/// A MIDI file as the lines of a take (MID-15), all its tracks together,
/// with the tempos it has worked into the times.
pub fn read(file: &[u8]) -> Result<String, XtError> {
    let bad = || XtError::new("midiTakeFromMIDIData: that isn't the data of a MIDI file");
    let mut file = Reader(file);
    // Some files are wrapped as RIFF, with the MIDI file inside.
    if file.0.starts_with(b"RIFF") {
        let inside = file
            .0
            .windows(4)
            .position(|w| w == b"MThd")
            .ok_or_else(bad)?;
        file.take(inside);
    }
    let Some((b"MThd", mut head)) = file.chunk() else {
        return Err(bad());
    };
    let (Some(format), Some(_), Some(division)) = (head.take(2), head.take(2), head.take(2)) else {
        return Err(bad());
    };
    let separate = format == [0, 2];
    let mut items = Vec::new();
    while let Some((name, data)) = file.chunk() {
        if name == b"MTrk" {
            // Format 2's tracks are pieces of their own, one after another.
            let after = items.last().map_or(0, |(at, _): &(u64, Item)| *at);
            let mut found = Vec::new();
            track(data, &mut found);
            let offset = if separate { after } else { 0 };
            items.extend(found.into_iter().map(|(at, item)| (at + offset, item)));
        }
    }
    // Keeps the tracks' order for what is at the same tick.
    items.sort_by_key(|(at, _)| *at);
    let ticks = f64::from(u16::from_be_bytes([division[0], division[1]]).max(1));
    // Milliseconds a tick: a part of a quarter note, or of a film's frame.
    let frames = match division[0] {
        0x80.. => Some(f64::from(division[0].wrapping_neg()) * f64::from(division[1].max(1))),
        _ => None,
    };
    let mut tick = frames.map_or(500.0 / ticks, |f| 1000.0 / f);
    let (mut last, mut time) = (0, 0.0);
    let mut lines = Vec::new();
    for (at, item) in items {
        time += (at - last) as f64 * tick;
        last = at;
        match item {
            Item::Tempo(beat) if frames.is_none() => tick = f64::from(beat) / 1000.0 / ticks,
            Item::Tempo(_) => {}
            Item::Message(bytes) => {
                let time = (time * 1000.0).round() / 1000.0;
                lines.push(format!("{time} {}", base64::encode(&bytes)));
            }
        }
    }
    Ok(lines.join("\n"))
}
