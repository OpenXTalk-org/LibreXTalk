//! `snd ` resources as WAV files (MHC-18), so a stack's sounds become its
//! audioClips and `play "Boing"` finds them.
//!
//! The layout is from Apple's *Inside Macintosh: Sound* (1994, "Sound
//! Resources" and "Sound Headers"); docs only, see CLEANROOM.md. A format 1
//! resource lists data formats and then sound commands; a format 2 one only
//! commands. The command that matters is `bufferCmd` (81, or 0x8051 with
//! its "the offset is in this resource" bit), whose second parameter is
//! where the sound header starts. The header says the sample rate (16.16
//! fixed point), the encoding, and where the samples are:
//!
//! - standard (encoding 0): 8-bit, one channel, unsigned;
//! - extended (0xFF): any number of channels, 8-bit unsigned or 16-bit
//!   signed big-endian, interleaved;
//! - compressed (0xFE): a codec named by four letters. Mu-law (`ulaw`) and
//!   the plain forms (`raw `, `twos`, `sowt`) are read; MACE (`MAC3`,
//!   `MAC6`), IMA (`ima4`), and others are reported, never guessed: their
//!   decoders aren't here, and ffmpeg is never bundled (CLAUDE.md 4).

/// A sound resource as a WAV file, or why it can't be one.
pub fn to_wav(data: &[u8]) -> Result<Vec<u8>, String> {
    let header = header_at(data)?;
    let short = || "its data ends early".to_string();
    let u32_at = |at: usize| -> Result<u32, String> {
        let s = data.get(at..at + 4).ok_or_else(short)?;
        Ok(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
    };
    let pointer = u32_at(header)?;
    if pointer != 0 {
        return Err("its samples are somewhere else in memory, not in the resource".to_string());
    }
    // The rate's whole part, rounded: WAV keeps whole samples a second.
    // 22,254.54 (the classic Mac rate) becomes 22,255.
    let rate = (u64::from(u32_at(header + 8)?) + 0x8000) >> 16;
    let rate = u32::try_from(rate).map_err(|_| "its sample rate is impossible".to_string())?;
    if rate == 0 {
        return Err("its sample rate is 0".to_string());
    }
    let encoding = *data.get(header + 20).ok_or_else(short)?;
    // MHC-29: the note it sounds at unshifted, and its loop, kept in the
    // WAV file's `smpl` chunk.
    let tuning = Tuning {
        base_note: *data.get(header + 21).ok_or_else(short)?,
        loop_start: u32_at(header + 12)?,
        loop_end: u32_at(header + 16)?,
    };
    let wav = match encoding {
        // Standard: the second word is the number of bytes.
        0x00 => {
            let n = u32_at(header + 4)? as usize;
            let samples = data.get(header + 22..header + 22 + n).ok_or_else(short)?;
            Ok(wav(samples, 1, rate, 8))
        }
        // Extended: channels, frames, and sample size.
        0xFF => {
            let channels = u32_at(header + 4)?;
            let frames = u32_at(header + 22)? as usize;
            let bits = u16::from_be_bytes([
                *data.get(header + 48).ok_or_else(short)?,
                *data.get(header + 49).ok_or_else(short)?,
            ]);
            let channels = u16::try_from(channels)
                .ok()
                .filter(|c| (1..=8).contains(c))
                .ok_or_else(|| format!("it has {channels} channels"))?;
            let n = frames * usize::from(channels) * usize::from(bits / 8);
            let samples = data.get(header + 64..header + 64 + n).ok_or_else(short)?;
            match bits {
                8 => Ok(wav(samples, channels, rate, 8)),
                16 => Ok(wav(&swap16(samples), channels, rate, 16)),
                _ => Err(format!("its samples are {bits} bits, which isn't read")),
            }
        }
        // Compressed: the codec's four letters at 40.
        0xFE => {
            let channels = u32_at(header + 4)?;
            let channels = u16::try_from(channels)
                .ok()
                .filter(|c| (1..=8).contains(c))
                .ok_or_else(|| format!("it has {channels} channels"))?;
            let frames = u32_at(header + 22)? as usize;
            let codec = data.get(header + 40..header + 44).ok_or_else(short)?;
            let id = i16::from_be_bytes([
                *data.get(header + 56).ok_or_else(short)?,
                *data.get(header + 57).ok_or_else(short)?,
            ]);
            let count = frames * usize::from(channels);
            let at = header + 64;
            match codec {
                b"ulaw" => {
                    let bytes = data.get(at..at + count).ok_or_else(short)?;
                    let samples: Vec<u8> =
                        bytes.iter().flat_map(|b| mulaw(*b).to_le_bytes()).collect();
                    Ok(wav(&samples, channels, rate, 16))
                }
                b"raw " => Ok(wav(
                    data.get(at..at + count).ok_or_else(short)?,
                    channels,
                    rate,
                    8,
                )),
                b"twos" => Ok(wav(
                    &swap16(data.get(at..at + count * 2).ok_or_else(short)?),
                    channels,
                    rate,
                    16,
                )),
                b"sowt" => Ok(wav(
                    data.get(at..at + count * 2).ok_or_else(short)?,
                    channels,
                    rate,
                    16,
                )),
                _ => {
                    // Before named codecs, the compression id said MACE.
                    let name = match (codec, id) {
                        (_, 3) | (b"MAC3", _) => "MACE 3:1".to_string(),
                        (_, 4) | (b"MAC6", _) => "MACE 6:1".to_string(),
                        _ => format!("\"{}\"", String::from_utf8_lossy(codec)),
                    };
                    Err(format!(
                        "it is compressed as {name}, which libreXTalk doesn't decode"
                    ))
                }
            }
        }
        other => Err(format!(
            "its sound header's encoding, {other:#04x}, is unknown"
        )),
    }?;
    Ok(tuning.add_to(wav))
}

/// MHC-29: what a sound header says about playing its samples as notes
/// (*Inside Macintosh: Sound*, "Sound Headers"): `baseFrequency`, the MIDI
/// note the samples sound at when played at their rate, and the loop's
/// start and end, in frames (the end is the frame after it). A loop of one
/// frame or none, as most sounds have (start and end side by side), isn't
/// a loop, so isn't kept.
struct Tuning {
    base_note: u8,
    loop_start: u32,
    loop_end: u32,
}

impl Tuning {
    /// The WAV file with the note and loop in a `smpl` chunk (MED-3).
    fn add_to(&self, wav: Vec<u8>) -> Vec<u8> {
        let looped = self.loop_end > self.loop_start + 1;
        let loops: Vec<xt_core::sound_file::Loop> = if looped {
            vec![xt_core::sound_file::Loop {
                start: self.loop_start,
                end: self.loop_end - 1,
                back_and_forth: false,
            }]
        } else {
            Vec::new()
        };
        xt_core::sound_file::with_tuning(wav, self.base_note, &loops)
    }
}

/// Where the sound header is: the first `bufferCmd` or `soundCmd`'s
/// offset, after the format's own fields.
fn header_at(data: &[u8]) -> Result<usize, String> {
    let short = || "its data ends early".to_string();
    let u16_at = |at: usize| -> Result<usize, String> {
        let s = data.get(at..at + 2).ok_or_else(short)?;
        Ok(usize::from(u16::from_be_bytes([s[0], s[1]])))
    };
    let commands_at = match u16_at(0)? {
        1 => 4 + u16_at(2)? * 6,
        2 => 4,
        other => return Err(format!("it is a format {other} sound resource, not 1 or 2")),
    };
    let count = u16_at(commands_at)?;
    for i in 0..count {
        let at = commands_at + 2 + i * 8;
        let cmd = u16_at(at)?;
        // bufferCmd 81 and soundCmd 80, with the high bit saying the
        // offset counts from the resource's start.
        if cmd == 0x8051 || cmd == 0x8050 {
            let s = data.get(at + 4..at + 8).ok_or_else(short)?;
            return Ok(u32::from_be_bytes([s[0], s[1], s[2], s[3]]) as usize);
        }
    }
    Err("it has no sound in it, only commands".to_string())
}

/// 16-bit samples from high byte first (the Mac's) to low byte first
/// (WAV's).
fn swap16(bytes: &[u8]) -> Vec<u8> {
    bytes
        .as_chunks::<2>()
        .0
        .iter()
        .flat_map(|b| [b[1], b[0]])
        .collect()
}

/// A mu-law byte as a 16-bit sample (ITU-T G.711).
fn mulaw(byte: u8) -> i16 {
    let b = !byte;
    let exponent = (b >> 4) & 7;
    let mantissa = i32::from(b & 0x0F);
    let magnitude = ((mantissa << 3) + 0x84) << exponent;
    let value = magnitude - 0x84;
    (if b & 0x80 != 0 { -value } else { value }) as i16
}

/// Samples, already in WAV's order, with a WAV file's header.
fn wav(data: &[u8], channels: u16, rate: u32, bits: u16) -> Vec<u8> {
    let block = channels * (bits / 8);
    let len = data.len() as u32;
    let mut out = Vec::with_capacity(data.len() + 44);
    out.extend(b"RIFF");
    out.extend((36 + len).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes()); // linear PCM
    out.extend(channels.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * u32::from(block)).to_le_bytes());
    out.extend(block.to_le_bytes());
    out.extend(bits.to_le_bytes());
    out.extend(b"data");
    out.extend(len.to_le_bytes());
    out.extend(data);
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A format 1 sound resource: one data format (sampled), one bufferCmd
    /// pointing at a header right after it.
    pub fn format1(header: &[u8]) -> Vec<u8> {
        let mut d = vec![0, 1, 0, 1, 0, 5, 0, 0, 0, 0x80]; // format 1, 1 format
        d.extend([0, 1]); // one command
        let header_at = d.len() as u32 + 8;
        d.extend([0x80, 0x51, 0, 0]);
        d.extend(header_at.to_be_bytes());
        d.extend(header);
        d
    }

    /// A standard header: 8-bit mono at 22,254.54 samples a second.
    pub fn standard(samples: &[u8]) -> Vec<u8> {
        let mut h = vec![0, 0, 0, 0];
        h.extend((samples.len() as u32).to_be_bytes());
        h.extend(0x56EE_8BA3u32.to_be_bytes());
        h.extend([0; 8]); // loop
        h.extend([0, 60]); // encoding, base note
        h.extend(samples);
        h
    }

    /// A WAV file's samples: its data chunk, which comes first.
    fn data(w: &[u8]) -> &[u8] {
        &w[44..44 + le32(w, 40) as usize]
    }
    fn le32(b: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
    }
    fn le16(b: &[u8], at: usize) -> u16 {
        u16::from_le_bytes(b[at..at + 2].try_into().unwrap())
    }

    /// MHC-29: the header's base note, and a loop longer than a frame,
    /// are kept in a `smpl` chunk after the data; a loop of start and end
    /// side by side isn't written.
    #[test]
    fn mhc_29_a_sounds_base_note_and_loop_are_kept() {
        // The standard header with base note 72 and a loop from 1 to 3.
        let mut h = standard(&[0x80, 0xFF, 0x00, 0x7F, 0x01]);
        h[12..16].copy_from_slice(&1u32.to_be_bytes());
        h[16..20].copy_from_slice(&3u32.to_be_bytes());
        h[21] = 72;
        let w = to_wav(&format1(&h)).unwrap();
        assert_eq!(&w[44..49], [0x80, 0xFF, 0x00, 0x7F, 0x01]);
        // Five bytes of samples, a pad byte, then the chunk.
        let at = 44 + 5 + 1;
        assert_eq!(&w[at..at + 4], b"smpl");
        assert_eq!(le32(&w, at + 4), 60);
        assert_eq!(le32(&w, at + 8 + 12), 72, "the unity note");
        assert_eq!(le32(&w, at + 8 + 28), 1, "one loop");
        assert_eq!(le32(&w, at + 8 + 36 + 8), 1, "loop start");
        assert_eq!(le32(&w, at + 8 + 36 + 12), 2, "loop end, the last frame");
        assert_eq!(le32(&w, 4) as usize, w.len() - 8);
        // No loop (as the Monty Python stacks' sounds have): the note only.
        let mut h = standard(&[1, 2]);
        h[12..16].copy_from_slice(&1u32.to_be_bytes());
        h[16..20].copy_from_slice(&2u32.to_be_bytes());
        let w = to_wav(&format1(&h)).unwrap();
        assert_eq!(le32(&w, 44 + 2 + 4), 36);
        assert_eq!(le32(&w, 44 + 2 + 8 + 12), 60);
        assert_eq!(le32(&w, 44 + 2 + 8 + 28), 0);
    }

    #[test]
    fn mhc_18_a_standard_sound_becomes_8_bit_wav() {
        let w = to_wav(&format1(&standard(&[0x80, 0xFF, 0x00]))).unwrap();
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!((le16(&w, 22), le32(&w, 24), le16(&w, 34)), (1, 22255, 8));
        assert_eq!(data(&w), [0x80, 0xFF, 0x00]);
        // Format 2: no data formats.
        let mut f2 = vec![0, 2, 0, 0, 0, 1, 0x80, 0x51, 0, 0, 0, 0, 0, 14];
        f2.extend(standard(&[1, 2]));
        assert_eq!(data(&to_wav(&f2).unwrap()), [1, 2]);
    }

    #[test]
    fn mhc_18_extended_and_compressed_headers() {
        // Extended: 2 channels, 1 frame, 16 bits: the bytes are swapped.
        let mut h = vec![0, 0, 0, 0, 0, 0, 0, 2];
        h.extend((44100u32 << 16).to_be_bytes());
        h.extend([0; 8]);
        h.extend([0xFF, 60]);
        h.extend(1u32.to_be_bytes()); // frames, at 22
        h.resize(48, 0);
        h.extend(16u16.to_be_bytes()); // sample size, at 48
        h.resize(64, 0);
        h.extend([0x12, 0x34, 0xAB, 0xCD]);
        let w = to_wav(&format1(&h)).unwrap();
        assert_eq!((le16(&w, 22), le32(&w, 24), le16(&w, 34)), (2, 44100, 16));
        assert_eq!(data(&w), [0x34, 0x12, 0xCD, 0xAB]);

        // Compressed as mu-law: 0xFF is silence, 0x00 the loudest negative.
        let mut c = h[..20].to_vec();
        c[7] = 1; // one channel
        c.extend([0xFE, 60]);
        c.extend(2u32.to_be_bytes());
        c.resize(40, 0);
        c.extend(b"ulaw");
        c.resize(64, 0);
        c.extend([0xFF, 0x00]);
        let w = to_wav(&format1(&c)).unwrap();
        assert_eq!(le16(&w, 34), 16);
        assert_eq!(i16::from_le_bytes([w[44], w[45]]), 0);
        assert_eq!(i16::from_le_bytes([w[46], w[47]]), -32124);

        // MACE is reported, never guessed.
        c[40..44].copy_from_slice(b"MAC3");
        let err = to_wav(&format1(&c)).unwrap_err();
        assert!(err.contains("MACE 3:1"), "{err}");
    }

    #[test]
    fn mhc_18_damaged_sounds_say_why() {
        assert!(to_wav(&[0, 3]).unwrap_err().contains("format 3"));
        let cut = format1(&standard(&[1, 2, 3, 4]));
        assert!(to_wav(&cut[..cut.len() - 2])
            .unwrap_err()
            .contains("ends early"));
        assert!(to_wav(&[0, 2, 0, 0, 0, 0])
            .unwrap_err()
            .contains("no sound"));
    }
}
