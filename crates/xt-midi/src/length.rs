//! How long MIDI data plays, for a player that can't say.

/// Take a number of `count` bytes off the front.
fn number(data: &mut &[u8], count: usize) -> Option<u32> {
    let (first, rest) = data.split_at_checked(count)?;
    *data = rest;
    Some(first.iter().fold(0, |n, b| (n << 8) | u32::from(*b)))
}

/// A number written seven bits to a byte, the last byte below 128.
fn variable(data: &mut &[u8]) -> Option<u32> {
    let mut n = 0;
    for _ in 0..4 {
        let byte = number(data, 1)?;
        n = (n << 7) | (byte & 0x7F);
        if byte < 0x80 {
            return Some(n);
        }
    }
    None
}

/// In seconds, to the end of the longest track; none if it isn't MIDI data.
pub fn length(mut data: &[u8]) -> Option<f64> {
    let data = &mut data;
    if number(data, 4)? != u32::from_be_bytes(*b"MThd") {
        return None;
    }
    let mut header = number(data, 4).and_then(|n| data.split_at_checked(n as usize))?;
    *data = header.1;
    number(&mut header.0, 4)?;
    let division = number(&mut header.0, 2)?;
    // Each change of tempo: its time in ticks, microseconds in a quarter.
    let mut tempos: Vec<(u64, u32)> = Vec::new();
    let mut end = 0;
    while let Some(kind) = number(data, 4) {
        let size = number(data, 4)? as usize;
        let (mut track, rest) = data.split_at_checked(size)?;
        *data = rest;
        if kind == u32::from_be_bytes(*b"MTrk") {
            end = end.max(read_track(&mut track, &mut tempos)?);
        }
    }
    // The top bit says film frames in a second and ticks in a frame.
    if division & 0x8000 != 0 {
        let frames = f64::from(-((division >> 8) as u8 as i8 as i32));
        let ticks = frames * f64::from(division & 0xFF);
        return (ticks > 0.0).then_some(end as f64 / ticks);
    }
    if division == 0 {
        return None;
    }
    tempos.sort_by_key(|t| t.0);
    let (mut at, mut tempo, mut micros) = (0, 500_000, 0.0);
    for (when, next) in tempos.into_iter().chain([(end, 0)]) {
        let when = when.min(end);
        micros += (when - at) as f64 * f64::from(tempo) / f64::from(division);
        (at, tempo) = (when, next);
    }
    Some(micros / 1e6)
}

/// The track's length in ticks; its tempos are added.
fn read_track(track: &mut &[u8], tempos: &mut Vec<(u64, u32)>) -> Option<u64> {
    let (mut time, mut status) = (0u64, 0);
    while !track.is_empty() {
        time += u64::from(variable(track)?);
        // Without a status byte, the last one still counts.
        if track.first()? & 0x80 != 0 {
            status = number(track, 1)?;
        }
        let skip = match status {
            0xFF => {
                let kind = number(track, 1)?;
                let size = variable(track)?;
                match kind {
                    0x2F => return Some(time),
                    0x51 if size == 3 => {
                        tempos.push((time, number(track, 3)?));
                        0
                    }
                    _ => size,
                }
            }
            0xF0 | 0xF7 => variable(track)?,
            0xC0..=0xDF => 1,
            0x80..=0xEF => 2,
            _ => return None,
        };
        *track = track.split_at_checked(skip as usize)?.1;
    }
    Some(time)
}

#[cfg(test)]
mod tests {
    use super::length;

    fn file(division: u16, tracks: &[&[u8]]) -> Vec<u8> {
        let mut out = b"MThd\0\0\0\x06\0\x01".to_vec();
        out.extend((tracks.len() as u16).to_be_bytes());
        out.extend(division.to_be_bytes());
        for t in tracks {
            out.extend(b"MTrk");
            out.extend((t.len() as u32).to_be_bytes());
            out.extend(*t);
        }
        out
    }

    #[test]
    fn a_change_of_tempo_counts_for_every_track() {
        // One quarter at 0.5 seconds, then a tempo of 1 second for two more.
        let tempo: &[u8] = &[96, 0xFF, 0x51, 3, 0x0F, 0x42, 0x40, 0, 0xFF, 0x2F, 0];
        // Notes with the status left out the second time; 0x81 0x40 is 192.
        let notes: &[u8] = &[
            0, 0x90, 60, 64, 96, 60, 0, 0x81, 0x40, 0xC0, 5, 0, 0xFF, 0x2F, 0,
        ];
        assert_eq!(length(&file(96, &[tempo, notes])), Some(2.5));
        // 25 frames of 40 ticks: a tick is a millisecond.
        assert_eq!(length(&file(0xE728, &[notes])), Some(0.288));
    }

    #[test]
    fn what_isnt_midi_data_has_no_length() {
        let whole = file(96, &[&[0, 0x90, 60, 64, 96, 0xFF, 0x2F, 0]]);
        assert_eq!(length(&whole), Some(0.5));
        assert_eq!(length(b"RIFF"), None);
        // Cut short anywhere, it never panics.
        for n in 0..whole.len() {
            let _ = length(&whole[..n]);
        }
        assert_eq!(length(&file(0, &[])), None);
    }
}
