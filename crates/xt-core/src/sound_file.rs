//! Sound and movie files, for `import audioClip` and `import videoClip`
//! (MED-1, MED-2): what kind a file is, from its first bytes, and AIFF and
//! AU sounds as WAV, which every browser plays (Chrome and Firefox play
//! neither AIFF nor AU). The samples are copied as they are, so nothing is
//! lost.
//!
//! Written from the formats' published descriptions: Apple's Audio
//! Interchange File Format 1.3 (and AIFF-C's uncompressed forms), Sun and
//! NeXT's `.snd`/`.au` header, ITU-T G.711 for mu-law and A-law, and
//! Microsoft's RIFF WAVE format.

/// The kind of a sound or movie file, from its first bytes: "wav", "aiff",
/// "au", "mp3", "ogg", "flac", "m4a" (an MP4 or MOV file with sound and no
/// picture), "mp4" (also `.mov`), "webm" (also Matroska), "avi", "mpeg",
/// "midi"; `None` for any other.
pub fn kind(bytes: &[u8]) -> Option<&'static str> {
    let at = |i: usize, s: &[u8]| bytes.get(i..i + s.len()) == Some(s);
    Some(match bytes {
        _ if at(0, b"RIFF") && at(8, b"WAVE") => "wav",
        _ if at(0, b"RIFF") && at(8, b"AVI ") => "avi",
        _ if at(0, b"FORM") && (at(8, b"AIFF") || at(8, b"AIFC")) => "aiff",
        _ if at(0, b".snd") => "au",
        _ if at(0, b"ID3") => "mp3",
        [0xFF, b, ..] if b & 0xE0 == 0xE0 && b & 0x06 != 0 => "mp3",
        _ if at(0, b"OggS") => "ogg",
        _ if at(0, b"fLaC") => "flac",
        _ if (at(4, b"ftyp") || at(4, b"moov") || at(4, b"mdat") || at(4, b"wide"))
            && mp4_is_sound(bytes) =>
        {
            "m4a"
        }
        _ if at(4, b"ftyp") => "mp4",
        _ if at(4, b"moov") || at(4, b"mdat") || at(4, b"wide") => "mp4",
        [0x1A, 0x45, 0xDF, 0xA3, ..] => "webm",
        [0, 0, 1, 0xBA | 0xB3, ..] => "mpeg",
        _ if at(0, b"MThd") => "midi",
        _ => return None,
    })
}

/// Does an MP4 or MOV file hold only sound (MED-4)? Sounds and movies
/// share the format: a file whose main brand is Apple's for sounds (`M4A `,
/// `M4B `) is one, whatever cover picture it carries; any other is one when
/// it has a sound track and no picture track.
fn mp4_is_sound(bytes: &[u8]) -> bool {
    if bytes.get(4..8) == Some(b"ftyp") && matches!(bytes.get(8..12), Some(b"M4A " | b"M4B ")) {
        return true;
    }
    let (mut sound, mut picture) = (false, false);
    for track in boxes(bytes, b"moov")
        .into_iter()
        .flat_map(|moov| boxes(moov, b"trak"))
    {
        for handler in boxes(track, b"mdia")
            .into_iter()
            .flat_map(|media| boxes(media, b"hdlr"))
        {
            // Its version and flags, four bytes more, then what the track is.
            match handler.get(8..12) {
                Some(b"soun") => sound = true,
                Some(b"vide") => picture = true,
                _ => {}
            }
        }
    }
    sound && !picture
}

/// The contents of each box of this type directly in `bytes`, which is a
/// row of them: a 32-bit length (counting its own header), a type of four
/// letters, the contents. A length of 1 means a 64-bit one follows the
/// type; 0, that the box goes on to the end. A damaged length ends the row.
fn boxes<'a>(bytes: &'a [u8], wanted: &[u8; 4]) -> Vec<&'a [u8]> {
    let mut found = Vec::new();
    let mut rest = bytes;
    while let Some((head, _)) = rest.split_first_chunk::<8>() {
        let [a, b, c, d, kind @ ..] = *head;
        let (header, len) = match u32::from_be_bytes([a, b, c, d]) {
            0 => (8, rest.len()),
            1 => match rest[8..].first_chunk::<8>() {
                Some(long) => (
                    16,
                    usize::try_from(u64::from_be_bytes(*long)).unwrap_or(usize::MAX),
                ),
                None => break,
            },
            n => (8, n as usize),
        };
        if len < header || len > rest.len() {
            break;
        }
        if kind == *wanted {
            found.push(&rest[header..len]);
        }
        rest = &rest[len..];
    }
    found
}

/// Is this kind a movie (a videoClip's), rather than a sound?
pub fn is_movie(kind: &str) -> bool {
    matches!(kind, "mp4" | "webm" | "avi" | "mpeg")
}

/// An AIFF or AU sound as a WAV file, or a message saying why it can't be
/// made one (a compressed AIFF-C, an AU encoding that isn't plain samples,
/// mu-law, or A-law). Any other kind is an error: it is kept as it is.
pub fn to_wav(bytes: &[u8]) -> Result<Vec<u8>, String> {
    match kind(bytes) {
        Some("aiff") => aiff(bytes),
        Some("au") => au(bytes),
        Some(other) => Err(format!("a {other} file is kept as it is")),
        None => Err("it isn't a sound file libreXTalk knows".to_string()),
    }
}

fn be16(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_be_bytes(b.get(i..i + 2)?.try_into().ok()?))
}

fn be32(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

/// An AIFF sample rate: an 80-bit IEEE extended number (a sign and 15-bit
/// exponent, then a 64-bit mantissa with its leading 1 written out).
fn extended(b: &[u8]) -> Option<u32> {
    let exponent = i32::from(be16(b, 0)? & 0x7FFF) - 16383;
    let mantissa = u64::from_be_bytes(b.get(2..10)?.try_into().ok()?);
    if mantissa == 0 || !(0..64).contains(&exponent) {
        return None;
    }
    // The value is mantissa × 2^(exponent − 63).
    let rate = (mantissa as f64) * 2f64.powi(exponent - 63);
    (rate >= 1.0 && rate < f64::from(u32::MAX)).then_some(rate.round() as u32)
}

/// A loop in a sound (MED-3): its first frame, its last frame, and whether
/// it plays back and forth rather than over from the start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loop {
    pub start: u32,
    pub end: u32,
    pub back_and_forth: bool,
}

/// MED-3: a WAV file with a `smpl` chunk after its data, saying the MIDI
/// note its samples sound at when played at their rate and its loops, as
/// the RIFF sampler chunk is laid out (Microsoft and IBM, *Multimedia
/// Programming Interface and Data Specifications 1.0*, 1991, and its later
/// sampler addition; docs only): manufacturer and product (0), the sample
/// period in nanoseconds, the MIDI unity note, its fraction (0), the SMPTE
/// format and offset (0), the number of loops, sampler data (0), then each
/// loop: id, type (0 forward, 1 back and forth), first frame, last frame,
/// fraction, and play count (0, for ever). The same as an AIFF file's INST
/// and MARK chunks, or a Mac `snd` header's base note and loop. A WAV that
/// isn't one, or a note outside MIDI's 0 to 127, is given back as it is.
pub fn with_tuning(mut wav: Vec<u8>, note: u8, loops: &[Loop]) -> Vec<u8> {
    if note > 127 || wav.get(..4) != Some(b"RIFF") || wav.len() < 44 {
        return wav;
    }
    let rate = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]).max(1);
    // RIFF chunks are padded to an even length.
    if wav.len() % 2 == 1 {
        wav.push(0);
    }
    let mut chunk: Vec<u32> = vec![0, 0, 1_000_000_000 / rate, u32::from(note), 0, 0, 0];
    chunk.extend([loops.len() as u32, 0]);
    for (id, l) in loops.iter().enumerate() {
        chunk.extend([id as u32, u32::from(l.back_and_forth), l.start, l.end, 0, 0]);
    }
    wav.extend(b"smpl");
    wav.extend((chunk.len() as u32 * 4).to_le_bytes());
    for n in chunk {
        wav.extend(n.to_le_bytes());
    }
    // The RIFF chunk's size counts everything after its first 8 bytes.
    let riff = (wav.len() - 8) as u32;
    wav[4..8].copy_from_slice(&riff.to_le_bytes());
    wav
}

/// AIFF and AIFF-C: the COMM chunk's channels, sample size, and rate, and
/// the SSND chunk's big-endian samples, which WAV keeps little-endian (and
/// 8-bit ones unsigned).
fn aiff(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let wrong = || "this AIFF file can't be read".to_string();
    let compressed = bytes.get(8..12) == Some(b"AIFC");
    let end = bytes
        .len()
        .min(8 + be32(bytes, 4).ok_or_else(wrong)? as usize);
    let (mut format, mut data) = (None, None);
    // MED-3: the instrument's base note and loops, by marker.
    let (mut inst, mut markers): (Option<&[u8]>, Vec<(u16, u32)>) = (None, Vec::new());
    let mut at = 12;
    while at + 8 <= end {
        let id = &bytes[at..at + 4];
        let size = be32(bytes, at + 4).ok_or_else(wrong)? as usize;
        let body = bytes
            .get(at + 8..(at + 8 + size).min(end))
            .ok_or_else(wrong)?;
        match id {
            b"INST" => inst = Some(body),
            b"MARK" => markers = aiff_markers(body),
            b"COMM" => {
                let channels = be16(body, 0).ok_or_else(wrong)?;
                let bits = be16(body, 6).ok_or_else(wrong)?;
                let rate = extended(body.get(8..18).ok_or_else(wrong)?).ok_or_else(wrong)?;
                // AIFF-C names its compression after the rate; "NONE"
                // and "twos" are big-endian samples, "sowt" little-endian.
                let order = match body.get(18..22) {
                    Some(b"NONE" | b"twos") | None => Order::Big,
                    Some(b"sowt") => Order::Little,
                    Some(other) if compressed => {
                        let name = String::from_utf8_lossy(other).trim().to_string();
                        return Err(format!(
                            "its sound is compressed ({name}), which isn't decoded"
                        ));
                    }
                    Some(_) => Order::Big,
                };
                format = Some((channels, bits, rate, order));
            }
            b"SSND" => {
                let offset = be32(body, 0).ok_or_else(wrong)? as usize;
                data = body.get(8 + offset..);
            }
            _ => {}
        }
        // Chunks are padded to an even length.
        at += 8 + size + (size & 1);
    }
    let (channels, bits, rate, order) = format.ok_or_else(wrong)?;
    let data = data.unwrap_or(&[]);
    let wav = pcm_to_wav(data, channels, bits, rate, order, true)?;
    Ok(match inst {
        Some(inst) => {
            let (note, loops) = aiff_tuning(inst, &markers);
            with_tuning(wav, note, &loops)
        }
        None => wav,
    })
}

/// An AIFF MARK chunk's markers (Apple, *Audio Interchange File Format
/// 1.3*, 1989): a count, then each marker's id, its position in frames, and
/// its name (a length byte and text, padded to an even length).
fn aiff_markers(body: &[u8]) -> Vec<(u16, u32)> {
    let mut out = Vec::new();
    let count = be16(body, 0).unwrap_or(0);
    let mut at = 2;
    for _ in 0..count {
        let (Some(id), Some(position), Some(&length)) =
            (be16(body, at), be32(body, at + 2), body.get(at + 6))
        else {
            break;
        };
        out.push((id, position));
        // The name's length byte and text are padded to an even count.
        let name = 1 + usize::from(length);
        at += 6 + name + (name & 1);
    }
    out
}

/// An AIFF INST chunk's base note, and its sustain and release loops
/// (each a play mode, 0 none, 1 forward, 2 back and forth, and the ids of
/// the markers where it begins and ends), as WAV loops: the end marker is
/// the frame after the loop, so its last frame is one before.
fn aiff_tuning(inst: &[u8], markers: &[(u16, u32)]) -> (u8, Vec<Loop>) {
    let note = inst.first().copied().unwrap_or(60);
    let at = |id: u16| markers.iter().find(|(m, _)| *m == id).map(|(_, p)| *p);
    let mut loops = Vec::new();
    for from in [8, 14] {
        let (Some(mode), Some(begin), Some(end)) =
            (be16(inst, from), be16(inst, from + 2), be16(inst, from + 4))
        else {
            continue;
        };
        if let (1 | 2, Some(start), Some(stop)) = (mode, at(begin), at(end)) {
            if stop > start + 1 {
                loops.push(Loop {
                    start,
                    end: stop - 1,
                    back_and_forth: mode == 2,
                });
            }
        }
    }
    (note, loops)
}

/// The order of a sample's bytes.
#[derive(Clone, Copy)]
enum Order {
    Big,
    Little,
}

/// AU (`.snd`): a big-endian header, then the samples. Encodings 2 to 5
/// are 8-, 16-, 24-, and 32-bit samples; 1 is mu-law and 27 A-law, which
/// become 16-bit samples.
fn au(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let wrong = || "this AU file can't be read".to_string();
    let offset = be32(bytes, 4).ok_or_else(wrong)? as usize;
    let size = be32(bytes, 8).ok_or_else(wrong)?;
    let encoding = be32(bytes, 12).ok_or_else(wrong)?;
    let rate = be32(bytes, 16).ok_or_else(wrong)?;
    let channels = u16::try_from(be32(bytes, 20).ok_or_else(wrong)?).map_err(|_| wrong())?;
    let data = bytes.get(offset..).ok_or_else(wrong)?;
    // 0xFFFFFFFF: the length wasn't known when it was written.
    let data = if size == u32::MAX {
        data
    } else {
        &data[..data.len().min(size as usize)]
    };
    match encoding {
        2 => pcm_to_wav(data, channels, 8, rate, Order::Big, true),
        3 => pcm_to_wav(data, channels, 16, rate, Order::Big, true),
        4 => pcm_to_wav(data, channels, 24, rate, Order::Big, true),
        5 => pcm_to_wav(data, channels, 32, rate, Order::Big, true),
        1 | 27 => {
            let decode = if encoding == 1 { mu_law } else { a_law };
            let samples: Vec<u8> = data.iter().flat_map(|&b| decode(b).to_le_bytes()).collect();
            Ok(wav(&samples, channels, 16, rate))
        }
        other => Err(format!(
            "its sound is in encoding {other}, which isn't decoded"
        )),
    }
}

/// Samples of `bits` each as a WAV file: little-endian, and 8-bit ones
/// unsigned, as WAV keeps them. `signed`: 8-bit samples are signed, as
/// AIFF's and AU's are.
fn pcm_to_wav(
    data: &[u8],
    channels: u16,
    bits: u16,
    rate: u32,
    order: Order,
    signed: bool,
) -> Result<Vec<u8>, String> {
    if channels == 0 || !matches!(bits, 1..=32) {
        return Err(format!(
            "{channels} channels of {bits}-bit samples can't be played"
        ));
    }
    // Sizes between whole bytes take the next byte up.
    let width = usize::from(bits.div_ceil(8));
    let mut out = Vec::with_capacity(data.len());
    for sample in data.chunks_exact(width) {
        match (width, order) {
            (1, _) => out.push(if signed { sample[0] ^ 0x80 } else { sample[0] }),
            (_, Order::Big) => out.extend(sample.iter().rev()),
            (_, Order::Little) => out.extend_from_slice(sample),
        }
    }
    Ok(wav(&out, channels, width as u16 * 8, rate))
}

/// A WAV file of these samples, already in WAV's order.
fn wav(samples: &[u8], channels: u16, bits: u16, rate: u32) -> Vec<u8> {
    let block = channels * (bits / 8);
    let len = samples.len() as u32;
    let mut out = Vec::with_capacity(44 + samples.len() + 1);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + len + (len & 1)).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // plain samples
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * u32::from(block)).to_le_bytes());
    out.extend_from_slice(&block.to_le_bytes());
    out.extend_from_slice(&bits.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(samples);
    if len & 1 == 1 {
        out.push(0); // RIFF pads a chunk to an even length
    }
    out
}

/// A G.711 mu-law byte as a 16-bit sample.
fn mu_law(byte: u8) -> i16 {
    let b = !byte;
    let exponent = (b >> 4) & 7;
    let mantissa = i16::from(b & 15);
    let magnitude = (((mantissa << 3) + 0x84) << exponent) - 0x84;
    if b & 0x80 != 0 {
        -magnitude
    } else {
        magnitude
    }
}

/// A G.711 A-law byte as a 16-bit sample.
fn a_law(byte: u8) -> i16 {
    let b = byte ^ 0x55;
    let exponent = (b >> 4) & 7;
    let mantissa = i16::from(b & 15);
    let magnitude = match exponent {
        0 => (mantissa << 4) + 8,
        e => ((mantissa << 4) + 0x108) << (e - 1),
    };
    if b & 0x80 != 0 {
        magnitude
    } else {
        -magnitude
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box of an MP4 file.
    fn mp4_box(kind: &[u8; 4], contents: &[u8]) -> Vec<u8> {
        let mut out = (contents.len() as u32 + 8).to_be_bytes().to_vec();
        out.extend_from_slice(kind);
        out.extend_from_slice(contents);
        out
    }

    /// An MP4 file of this brand with a track for each handler.
    fn mp4_file(brand: &[u8; 4], tracks: &[&[u8; 4]]) -> Vec<u8> {
        let mut out = mp4_box(b"ftyp", brand);
        // The samples often come first; a 64-bit length, as large files have.
        out.extend_from_slice(b"\0\0\0\x01mdat\0\0\0\0\0\0\0\x12xx");
        let tracks: Vec<u8> = tracks
            .iter()
            .flat_map(|t| {
                let handler = [&[0; 8], &t[..], &[0; 12]].concat();
                mp4_box(b"trak", &mp4_box(b"mdia", &mp4_box(b"hdlr", &handler)))
            })
            .collect();
        out.extend(mp4_box(b"moov", &tracks));
        out
    }

    #[test]
    fn med_4_an_mp4_with_only_sound_is_a_sound() {
        // Apple's own brand, even with a cover picture as a track.
        assert_eq!(kind(&mp4_file(b"M4A ", &[b"soun", b"vide"])), Some("m4a"));
        assert_eq!(kind(b"\0\0\0\x20ftypM4A "), Some("m4a"));
        // Any other brand, by its tracks; also a MOV with no `ftyp`.
        assert_eq!(kind(&mp4_file(b"isom", &[b"soun"])), Some("m4a"));
        assert_eq!(kind(&mp4_file(b"isom", &[b"soun"])[12..]), Some("m4a"));
        assert_eq!(kind(&mp4_file(b"isom", &[b"vide", b"soun"])), Some("mp4"));
        assert_eq!(kind(&mp4_file(b"qt  ", &[b"vide"])), Some("mp4"));
        // Cut short anywhere, it is still one or the other, and no panic.
        let whole = mp4_file(b"isom", &[b"soun"]);
        for n in 8..whole.len() {
            assert_eq!(kind(&whole[..n]), Some("mp4"), "{n} bytes");
        }
        assert!(!is_movie("m4a") && is_movie("mp4"));
    }

    /// An 80-bit extended number for a whole rate.
    fn extended_of(rate: u32) -> [u8; 10] {
        let shift = rate.leading_zeros();
        let exponent = 16383 + 31 - shift as u16;
        let mantissa = (u64::from(rate) << shift) << 32;
        let mut out = [0; 10];
        out[..2].copy_from_slice(&exponent.to_be_bytes());
        out[2..].copy_from_slice(&mantissa.to_be_bytes());
        out
    }

    /// MED-3: an AIFF file's base note (INST) and sustain loop, by its
    /// MARK markers, come into the WAV file as a `smpl` chunk; the loop's
    /// end marker is the frame after it.
    #[test]
    fn med_3_an_aiff_files_base_note_and_loop_are_kept() {
        let mut aiff = aiff_of(1, 8, 22050, &[0, 1, 2, 3, 4, 5, 6, 7]);
        // MARK: two markers, id 1 at frame 2 and id 2 at frame 6, named "a"
        // and "bc" (a length byte and text, padded to an even count).
        let mut mark = vec![0, 2];
        mark.extend([0, 1, 0, 0, 0, 2, 1, b'a']);
        mark.extend([0, 2, 0, 0, 0, 6, 2, b'b', b'c', 0]);
        // INST: base note 69, detune, notes, velocities, gain, then the
        // sustain loop (forward, markers 1 to 2) and no release loop.
        let mut inst = vec![69, 0, 0, 127, 1, 127, 0, 0];
        inst.extend([0, 1, 0, 1, 0, 2, 0, 0, 0, 0, 0, 0]);
        for (id, body) in [(b"MARK", mark), (b"INST", inst)] {
            aiff.extend(id);
            aiff.extend((body.len() as u32).to_be_bytes());
            aiff.extend(body);
        }
        let size = (aiff.len() - 8) as u32;
        aiff[4..8].copy_from_slice(&size.to_be_bytes());
        let w = to_wav(&aiff).unwrap();
        let le = |at: usize| u32::from_le_bytes([w[at], w[at + 1], w[at + 2], w[at + 3]]);
        let at = 44 + 8;
        assert_eq!(&w[at..at + 4], b"smpl");
        assert_eq!(le(at + 8 + 12), 69, "the unity note");
        assert_eq!(le(at + 8 + 28), 1, "one loop");
        assert_eq!((le(at + 8 + 36 + 8), le(at + 8 + 36 + 12)), (2, 5));
        assert_eq!(le(4) as usize, w.len() - 8);
        // Without INST, no chunk.
        assert_eq!(to_wav(&aiff_of(1, 8, 22050, &[0, 1])).unwrap().len(), 46);
    }

    fn aiff_of(channels: u16, bits: u16, rate: u32, samples: &[u8]) -> Vec<u8> {
        let mut comm = Vec::new();
        comm.extend_from_slice(&channels.to_be_bytes());
        comm.extend_from_slice(&0u32.to_be_bytes());
        comm.extend_from_slice(&bits.to_be_bytes());
        comm.extend_from_slice(&extended_of(rate));
        let mut body = b"AIFF".to_vec();
        body.extend_from_slice(b"COMM");
        body.extend_from_slice(&(comm.len() as u32).to_be_bytes());
        body.extend_from_slice(&comm);
        body.extend_from_slice(b"SSND");
        body.extend_from_slice(&(8 + samples.len() as u32).to_be_bytes());
        body.extend_from_slice(&[0; 8]);
        body.extend_from_slice(samples);
        let mut out = b"FORM".to_vec();
        out.extend_from_slice(&(body.len() as u32).to_be_bytes());
        out.extend(body);
        out
    }

    #[test]
    fn med_1_kinds_from_first_bytes() {
        assert_eq!(kind(b"RIFF\0\0\0\0WAVEfmt "), Some("wav"));
        assert_eq!(kind(b"RIFF\0\0\0\0AVI LIST"), Some("avi"));
        assert_eq!(kind(&aiff_of(1, 16, 22050, &[])), Some("aiff"));
        assert_eq!(kind(b".snd\0\0\0\x18"), Some("au"));
        assert_eq!(kind(b"ID3\x03"), Some("mp3"));
        assert_eq!(kind(b"\0\0\0\x20ftypisom"), Some("mp4"));
        assert_eq!(kind(&[0x1A, 0x45, 0xDF, 0xA3, 1]), Some("webm"));
        assert_eq!(kind(&[0, 0, 1, 0xBA, 0x44]), Some("mpeg"));
        assert_eq!(kind(b"hello"), None);
        assert!(is_movie("avi") && !is_movie("wav"));
    }

    #[test]
    fn med_1_aiff_becomes_wav_with_the_same_samples() {
        // Two 16-bit stereo frames, big-endian.
        let file = aiff_of(
            2,
            16,
            44100,
            &[0x01, 0x02, 0x03, 0x04, 0xFF, 0xFE, 0x00, 0x10],
        );
        let out = to_wav(&file).unwrap();
        assert_eq!(&out[..4], b"RIFF");
        assert_eq!(u16::from_le_bytes([out[22], out[23]]), 2, "channels");
        assert_eq!(
            u32::from_le_bytes(out[24..28].try_into().unwrap()),
            44100,
            "rate"
        );
        assert_eq!(u16::from_le_bytes([out[34], out[35]]), 16, "bits");
        assert_eq!(
            &out[44..],
            &[0x02, 0x01, 0x04, 0x03, 0xFE, 0xFF, 0x10, 0x00]
        );
        // 8-bit samples: signed in AIFF, unsigned in WAV.
        let out = to_wav(&aiff_of(1, 8, 22050, &[0x00, 0x7F, 0x80])).unwrap();
        assert_eq!(&out[44..47], &[0x80, 0xFF, 0x00]);
        assert_eq!(out.len() % 2, 0, "padded to an even length");
    }

    #[test]
    fn med_1_au_becomes_wav_and_mu_law_is_decoded() {
        let au_of = |encoding: u32, data: &[u8]| {
            let mut out = b".snd".to_vec();
            for n in [24, data.len() as u32, encoding, 8000, 1] {
                out.extend_from_slice(&n.to_be_bytes());
            }
            out.extend_from_slice(data);
            out
        };
        let out = to_wav(&au_of(3, &[0x12, 0x34])).unwrap();
        assert_eq!(&out[44..46], &[0x34, 0x12]);
        let out = to_wav(&au_of(1, &[0xFF, 0x00, 0x80])).unwrap();
        let sample = |i: usize| i16::from_le_bytes([out[44 + 2 * i], out[45 + 2 * i]]);
        // G.711: 0xFF is silence, 0x00 the loudest negative, 0x80 the
        // loudest positive.
        assert_eq!((sample(0), sample(1), sample(2)), (0, -32124, 32124));
        assert!(to_wav(&au_of(23, &[0]))
            .unwrap_err()
            .contains("encoding 23"));
        assert_eq!(a_law(0xD5), 8);
    }

    #[test]
    fn med_1_other_kinds_are_kept_as_they_are() {
        assert!(to_wav(b"ID3\x03\0").unwrap_err().contains("kept"));
        assert!(to_wav(b"nothing").is_err());
    }
}
