//! SBK-2: a bank plays MIDI data. The bank, `sine.sf2`, is our own: one
//! instrument, a sine wave whose root is the A of 440 Hz, made here from the
//! published SoundFont 2.04 specification. The tests of the page and of the
//! players use the same file.

use xt_synth::{is_sound_font, Bank, Performance};

const RATE: u32 = 44_100;

fn chunk(name: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut out = name.to_vec();
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    // Chunks start at even places.
    out.resize(out.len().next_multiple_of(2), 0);
    out
}

fn list(kind: &[u8; 4], chunks: &[Vec<u8>]) -> Vec<u8> {
    let mut data = kind.to_vec();
    data.extend(chunks.concat());
    chunk(b"LIST", &data)
}

fn name(text: &str) -> Vec<u8> {
    let mut out = text.as_bytes().to_vec();
    out.resize(20, 0);
    out
}

fn words(all: &[u16]) -> Vec<u8> {
    all.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn longs(all: &[u32]) -> Vec<u8> {
    all.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// One period is 100 samples at 44,000 a second, so it loops exactly.
fn sine_bank() -> Vec<u8> {
    let mut wave: Vec<u8> = (0..800)
        .map(|i| (f64::from(i) * std::f64::consts::TAU / 100.0).sin())
        .flat_map(|s| ((s * 16_000.0).round() as i16).to_le_bytes())
        .collect();
    // The specification asks for 46 silent samples after each sound.
    wave.extend([0; 92]);
    let preset = |n: &str, bag| [name(n), words(&[0, 0, bag]), longs(&[0, 0, 0])].concat();
    let instrument = |n: &str, bag| [name(n), words(&[bag])].concat();
    let sample = |n: &str, about: &[u32], key: u8, kind: u16| {
        [name(n), longs(about), vec![key, 0], words(&[0, kind])].concat()
    };
    let info = list(
        b"INFO",
        &[
            chunk(b"ifil", &words(&[2, 4])),
            chunk(b"isng", b"EMU8000\0"),
            chunk(b"INAM", b"libreXTalk test sine\0\0"),
        ],
    );
    let sound = list(b"sdta", &[chunk(b"smpl", &wave)]);
    let parts = list(
        b"pdta",
        &[
            chunk(b"phdr", &[preset("Sine", 0), preset("EOP", 1)].concat()),
            chunk(b"pbag", &words(&[0, 0, 1, 0])),
            chunk(b"pmod", &[0; 10]),
            // 41: which instrument.
            chunk(b"pgen", &words(&[41, 0, 0, 0])),
            chunk(
                b"inst",
                &[instrument("Sine", 0), instrument("EOI", 1)].concat(),
            ),
            chunk(b"ibag", &words(&[0, 0, 2, 0])),
            chunk(b"imod", &[0; 10]),
            // 54: it loops; 53: which sample.
            chunk(b"igen", &words(&[54, 1, 53, 0, 0, 0])),
            chunk(
                b"shdr",
                &[
                    sample("Sine", &[0, 800, 100, 700, 44_000], 69, 1),
                    sample("EOS", &[0; 5], 0, 0),
                ]
                .concat(),
            ),
        ],
    );
    chunk(b"RIFF", &[b"sfbk".to_vec(), info, sound, parts].concat())
}

/// Half notes A and the A above, at 120 a minute: a second each.
fn midi() -> Vec<u8> {
    let track = [
        0x00, 0x90, 69, 100, 0x81, 0x40, 0x80, 69, 0, 0x00, 0x90, 81, 100, 0x81, 0x40, 0x80, 81, 0,
        0x00, 0xFF, 0x2F, 0x00,
    ];
    let mut out = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk".to_vec();
    out.extend((track.len() as u32).to_be_bytes());
    out.extend(track);
    out
}

/// How often the wave goes up through zero in a second.
fn pitch(samples: &[f32]) -> f64 {
    let ups = samples.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0);
    ups.count() as f64 * f64::from(RATE) / samples.len() as f64
}

fn listen(music: &mut Performance, seconds: f64) -> Vec<f32> {
    let frames = (seconds * f64::from(RATE)) as usize;
    let (mut left, mut right) = (vec![0.0; frames], vec![0.0; frames]);
    music.render(&mut left, &mut right);
    left
}

fn loud(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |top, s| top.max(s.abs()))
}

#[test]
fn the_test_bank_is_the_one_made_here() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/sine.sf2");
    // To write it anew: XT_WRITE_BANK=1 cargo test -p xt-synth
    if std::env::var_os("XT_WRITE_BANK").is_some() {
        std::fs::write(path, sine_bank()).unwrap();
    }
    assert_eq!(std::fs::read(path).unwrap(), sine_bank());
}

#[test]
fn sbk_2_notes_have_their_pitch_and_end() {
    let bank = Bank::read(&sine_bank()).unwrap();
    let mut music = Performance::new(&bank, &midi(), RATE, false).unwrap();
    let first = listen(&mut music, 0.9);
    assert!((pitch(&first[4410..]) - 440.0).abs() < 5.0);
    let top = loud(&first);
    assert!((0.05..1.0).contains(&top), "{top}");
    listen(&mut music, 0.2);
    let second = listen(&mut music, 0.8);
    assert!((pitch(&second) - 880.0).abs() < 8.0);
    listen(&mut music, 0.2);
    assert!(music.is_over());
    listen(&mut music, 3.0);
    assert!(loud(&listen(&mut music, 0.5)) < 0.001);
}

#[test]
fn sbk_2_music_loops_speeds_up_and_starts_anywhere() {
    let bank = Bank::read(&sine_bank()).unwrap();
    let mut music = Performance::new(&bank, &midi(), RATE, true).unwrap();
    music.skip(2.2);
    assert!((pitch(&listen(&mut music, 0.6)) - 440.0).abs() < 8.0);
    assert!(!music.is_over());
    let mut music = Performance::new(&bank, &midi(), RATE, false).unwrap();
    music.skip(1.2);
    assert!((pitch(&listen(&mut music, 0.6)) - 880.0).abs() < 8.0);
    let mut music = Performance::new(&bank, &midi(), RATE, false).unwrap();
    music.set_speed(2.0);
    music.skip(0.6);
    assert!((pitch(&listen(&mut music, 0.3)) - 880.0).abs() < 12.0);
}

#[test]
fn sbk_2_what_isnt_a_bank_or_music_is_an_error() {
    let whole = sine_bank();
    assert!(is_sound_font(&whole) && !is_sound_font(b"RIFF\0\0\0\0DLS "));
    assert!(Bank::read(b"RIFF\0\0\0\0DLS colh")
        .err()
        .unwrap()
        .contains("DLS"));
    assert!(Bank::read(b"no").is_err());
    // Cut short anywhere, it is refused and not a crash.
    for end in (0..whole.len() - 46).step_by(7) {
        assert!(Bank::read(&whole[..end]).is_err(), "{end}");
    }
    let bank = Bank::read(&whole).unwrap();
    for bad in [&b""[..], b"not music", &midi()[..30]] {
        assert!(Performance::new(&bank, bad, RATE, false).is_err());
    }
}
