//! Writing a song as a Standard MIDI File: format 0, one track.

use crate::sentence::{Song, What, TICKS};

/// A number seven bits to a byte, each but the last with its top bit set.
pub(crate) fn long(n: u32, out: &mut Vec<u8>) {
    for shift in [21, 14, 7] {
        if n >> shift > 0 {
            out.push((n >> shift) as u8 & 0x7F | 0x80);
        }
    }
    out.push(n as u8 & 0x7F);
}

pub(crate) fn meta(kind: u8, data: &[u8], out: &mut Vec<u8>) {
    out.extend([0xFF, kind]);
    long(data.len() as u32, out);
    out.extend(data);
}

pub fn write(song: &Song) -> Vec<u8> {
    let mut track = Vec::new();
    let mut last = 0;
    for event in &song.events {
        long(event.at - last, &mut track);
        last = event.at;
        match &event.what {
            What::Tempo(n) => meta(0x51, &n.to_be_bytes()[1..], &mut track),
            // The lower number as a power of 2; a click each quarter note,
            // which has eight 32nds, as usual.
            What::TimeSignature(upper, lower) => meta(
                0x58,
                &[*upper, lower.trailing_zeros() as u8, 24, 8],
                &mut track,
            ),
            What::Copyright(text) => meta(2, text.as_bytes(), &mut track),
            What::Text(text) => meta(1, text.as_bytes(), &mut track),
            What::Program { channel, program } => track.extend([0xC0 | channel, *program]),
            What::Control {
                channel,
                control,
                value,
            } => track.extend([0xB0 | channel, *control, *value]),
            What::NoteOff { channel, note } => track.extend([0x80 | channel, *note, 64]),
            What::NoteOn {
                channel,
                note,
                velocity,
            } => track.extend([0x90 | channel, *note, *velocity]),
        }
    }
    file(track, TICKS as u16)
}

/// A track with its end, and the headers before it. `ticks` is how many
/// there are in a quarter note.
pub(crate) fn file(mut track: Vec<u8>, ticks: u16) -> Vec<u8> {
    track.push(0);
    meta(0x2F, &[], &mut track);
    let mut file = b"MThd\0\0\0\x06\0\0\0\x01".to_vec();
    file.extend(ticks.to_be_bytes());
    file.extend(b"MTrk");
    file.extend((track.len() as u32).to_be_bytes());
    file.extend(track);
    file
}
