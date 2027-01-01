//! The WAV file a recorder leaves, made plain.

/// The same sound with only the two parts a WAV file needs, and their true
/// sizes. A recording program that was stopped may not have gone back to
/// write the sizes, and Apple's leaves a gap before the sound. `None` if
/// there is no sound in it.
pub fn tidy_wav(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let mut at = 12;
    let mut format: Option<&[u8]> = None;
    loop {
        let name = bytes.get(at..at + 4)?;
        let size = u32::from_le_bytes(bytes.get(at + 4..at + 8)?.try_into().ok()?) as usize;
        let rest = bytes.get(at + 8..)?;
        if name == b"data" {
            let format = format?;
            // An unfinished file says 0, or more than there is.
            let size = if size == 0 { rest.len() } else { size };
            // Whole samples only, for every channel (the block alignment).
            let block = u16::from_le_bytes(format.get(12..14)?.try_into().ok()?).max(1);
            let size = size.min(rest.len());
            let size = size - size % usize::from(block);
            if size == 0 {
                return None;
            }
            return Some(write(format, &rest[..size]));
        }
        if name == b"fmt " {
            format = Some(rest.get(..size)?);
        }
        // Parts start at even places.
        at = at
            .checked_add(8)?
            .checked_add(size)?
            .checked_add(size % 2)?;
    }
}

fn write(format: &[u8], sound: &[u8]) -> Vec<u8> {
    let padded = |n: usize| n + n % 2;
    let whole = 4 + 8 + padded(format.len()) + 8 + padded(sound.len());
    let mut out = Vec::with_capacity(whole + 8);
    out.extend(b"RIFF");
    out.extend((whole as u32).to_le_bytes());
    out.extend(b"WAVE");
    for (name, part) in [(b"fmt ", format), (b"data", sound)] {
        out.extend(name);
        out.extend((part.len() as u32).to_le_bytes());
        out.extend(part);
        out.resize(padded(out.len()), 0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 8-bit mono at 8000, with `gap` before the sound and `said` as its size.
    fn file(gap: bool, said: u32, sound: &[u8]) -> Vec<u8> {
        let mut out = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
        out.extend(8000u32.to_le_bytes());
        out.extend(8000u32.to_le_bytes());
        out.extend([1, 0, 8, 0]);
        if gap {
            out.extend(b"FLLR\x03\0\0\0abc\0");
        }
        out.extend(b"data");
        out.extend(said.to_le_bytes());
        out.extend(sound);
        out
    }

    #[test]
    fn rec_6_a_recording_is_made_plain() {
        let good = tidy_wav(&file(false, 4, b"wxyz")).unwrap();
        assert_eq!(good.len(), 48);
        assert_eq!(good[4..8], 40u32.to_le_bytes());
        assert!(good.ends_with(b"data\x04\0\0\0wxyz"));
        // Sizes that were never written, or are too large, and a gap.
        for (gap, said) in [(false, 0), (false, u32::MAX), (true, 4)] {
            assert_eq!(tidy_wav(&file(gap, said, b"wxyz")).as_ref(), Some(&good));
        }
        // An odd length is padded, and the padding isn't sound.
        assert!(tidy_wav(&file(false, 3, b"wxy"))
            .unwrap()
            .ends_with(b"\x03\0\0\0wxy\0"));
    }

    #[test]
    fn rec_6_no_sound_is_none() {
        assert_eq!(tidy_wav(&file(false, 0, b"")), None);
        assert_eq!(tidy_wav(b""), None);
        assert_eq!(tidy_wav(b"RIFF\0\0\0\0WAVEfmt \xff\xff\xff\xff"), None);
    }
}
