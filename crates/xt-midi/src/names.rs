//! Instruments by name: General MIDI's 128 and the GS drum kits, as the
//! General Music library names them (its gsInstrumentNames, MIT, copyright
//! Paul McClernan).

use crate::sentence::DRUMS;

pub const INSTRUMENTS: [&str; 128] = [
    "Acoustic Grand Piano",
    "Bright Acoustic Piano",
    "Electric Grand Piano",
    "Honkytonk Piano",
    "Rhodes Piano",
    "Chorused Piano",
    "Harpsichord",
    "Clavinet",
    "Celesta",
    "Glockenspiel",
    "Music Box",
    "Vibraphone",
    "Marimba",
    "Xylophone",
    "Tubular Bells",
    "Dulcimer",
    "Hammond Organ",
    "Percussive Organ",
    "Rock Organ",
    "Church Organ",
    "Reed Organ",
    "Accordion",
    "Harmonica",
    "Tango Accordion",
    "Nylon Guitar",
    "Steel Guitar",
    "Jazz Guitar",
    "Clean Electric Guitar",
    "Muted Electric Guitar",
    "Overdrive Guitar",
    "Distorted Guitar",
    "Guitar Harmonics",
    "Acoustic Bass",
    "Fingered Bass",
    "Picked Bass",
    "Fretless Bass",
    "Slap Bass 1",
    "Slap Bass 2",
    "Synth Bass 1",
    "Synth Bass 2",
    "Violin",
    "Viola",
    "Cello",
    "Contrabass",
    "Tremolo Strings",
    "Pizzicato Strings",
    "Orchestral Harp",
    "Timpani",
    "String Ensemble1",
    "String Ensemble2",
    "Synth Strings 1",
    "Synth Strings 2",
    "Choir Aahs",
    "Voice Oohs",
    "Synth Voice",
    "Orchestra Hit",
    "Trumpet",
    "Trombone",
    "Tuba",
    "Muted Trumpet",
    "French Horn",
    "Brass Section",
    "Synth Brass 1",
    "Synth Brass 2",
    "Soprano Sax",
    "Alto Sax",
    "Tenor Sax",
    "Baritone Sax",
    "Oboe",
    "English Horn",
    "Bassoon",
    "Clarinet",
    "Piccolo",
    "Flute",
    "Recorder",
    "Pan Flute",
    "Bottle Blow",
    "Shakuhachi",
    "Whistle",
    "Ocarina",
    "Lead 1 Square",
    "Lead 2 Sawtooth",
    "Lead 3 Calliope",
    "Lead 4 Chiff",
    "Lead 5 Charang",
    "Lead 6 Voice",
    "Lead 7 Fifths",
    "Lead 8 Bass+Lead",
    "Pad 1 New Age",
    "Pad 2 Warm",
    "Pad 3 Polysynth",
    "Pad 4 Choir",
    "Pad 5 Bowed",
    "Pad 6 Metallic",
    "Pad 7 Halo",
    "Pad 8 Sweep",
    "FX 1 Rain",
    "FX 2 Soundtrack",
    "FX 3 Crystal",
    "FX 4 Atmosphere",
    "FX 5 Brightness",
    "FX 6 Goblins",
    "FX 7 Echoes",
    "FX 8 Sci-Fi",
    "Sitar",
    "Banjo",
    "Shamisen",
    "Koto",
    "Kalimba",
    "Bagpipe",
    "Fiddle",
    "Shanai",
    "Tinkle Bell",
    "Agogo",
    "Steel Drums",
    "Woodblock",
    "Taiko Drum",
    "Melodic Tom",
    "Synth Drum",
    "Reverse Cymbal",
    "Guitar Fret Noise",
    "Breath Noise",
    "Seashore",
    "Bird Tweet",
    "Telephone Ring",
    "Helicopter",
    "Applause",
    "Gunshot",
];

/// The kits, by program from 1.
const KITS: [(&str, u32); 10] = [
    ("Standard Kit", 1),
    ("Room Kit", 9),
    ("Power Kit", 17),
    ("Electronic Kit", 25),
    ("TR-808 Kit", 26),
    ("Jazz Kit", 33),
    ("Brush Kit", 41),
    ("Orchestra Kit", 49),
    ("SoundFX Kit", 57),
    ("MT-32 Kit", 128),
];

/// Other names in use for the same ones: General MIDI's own, and voices
/// HyperCard's `play` had.
const ALSO: [(&str, u32); 12] = [
    ("Piano", 1),
    ("Electric Piano 1", 5),
    ("Electric Piano 2", 6),
    ("Clavi", 8),
    ("Drawbar Organ", 17),
    ("Acoustic Guitar (nylon)", 25),
    ("Acoustic Guitar (steel)", 26),
    ("Electric Guitar (jazz)", 27),
    ("Electric Guitar (clean)", 28),
    ("Hypsichord", 7),
    ("HyperFlute", 74),
    ("Drums", DRUMS + 1),
];

/// Letters and digits alone, so `string ensemble 1` finds `String Ensemble1`.
fn plain(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The number of an instrument given by name or number: from 1, or from
/// `DRUMS` for a kit. Part of a name will do, as in the General Music
/// library: the first name with it, so `distorted` is Distorted Guitar. A
/// whole name comes before that, or `Flute` could be no other's part.
pub fn instrument(text: &str) -> Option<u32> {
    let text = text.trim();
    if let Ok(n) = text.parse::<u32>() {
        return Some(n.min(32_767));
    }
    let wanted = plain(text);
    if wanted.is_empty() {
        return None;
    }
    let all: Vec<(String, u32)> = (1..)
        .zip(INSTRUMENTS)
        .map(|(n, name)| (plain(name), n))
        .chain(KITS.iter().map(|(name, kit)| (plain(name), DRUMS + kit)))
        .chain(ALSO.iter().map(|(name, n)| (plain(name), *n)))
        .collect();
    let whole = all.iter().find(|(name, _)| *name == wanted);
    let part = || all.iter().find(|(name, _)| name.contains(&wanted));
    whole.or_else(part).map(|(_, n)| *n)
}

const DRUM_NOTES: [&str; 47] = [
    "Bass Drum 2",
    "Bass Drum 1",
    "Side Stick",
    "Snare Drum 1",
    "Hand Clap",
    "Snare Drum 2",
    "Low Tom 2",
    "Closed Hi-hat",
    "Low Tom 1",
    "Pedal Hi-hat",
    "Mid Tom 2",
    "Open Hi-hat",
    "Mid Tom 1",
    "High Tom 2",
    "Crash Cymbal 1",
    "High Tom 1",
    "Ride Cymbal 1",
    "Chinese Cymbal",
    "Ride Bell",
    "Tambourine",
    "Splash Cymbal",
    "Cowbell",
    "Crash Cymbal 2",
    "Vibra Slap",
    "Ride Cymbal 2",
    "High Bongo",
    "Low Bongo",
    "Mute High Conga",
    "Open High Conga",
    "Low Conga",
    "High Timbale",
    "Low Timbale",
    "High Agogo",
    "Low Agogo",
    "Cabasa",
    "Maracas",
    "Short Whistle",
    "Long Whistle",
    "Short Guiro",
    "Long Guiro",
    "Claves",
    "High Wood Block",
    "Low Wood Block",
    "Mute Cuica",
    "Open Cuica",
    "Mute Triangle",
    "Open Triangle",
];

/// The first drum's note.
const FIRST_DRUM: usize = 35;

/// A note's name, 60 being `C4`; with `flats`, black keys as flats, and
/// with `drums`, what it is in a drum kit.
pub fn note_name(note: u8, option: &str) -> String {
    let note = usize::from(note);
    match option.to_lowercase().as_str() {
        "ch10" | "drums" => note
            .checked_sub(FIRST_DRUM)
            .and_then(|n| DRUM_NOTES.get(n))
            .map_or_else(|| note.to_string(), |n| n.to_string()),
        option => {
            let names = if option == "flats" {
                [
                    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
                ]
            } else {
                [
                    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
                ]
            };
            format!("{}{}", names[note % 12], note as i32 / 12 - 1)
        }
    }
}

/// The note with a name; -1, as the library has it, for none.
pub fn note_number(name: &str) -> i32 {
    let name = name.trim();
    let named = |n: &u8| {
        ["", "flats", "drums"]
            .iter()
            .any(|o| note_name(*n, o).eq_ignore_ascii_case(name))
    };
    (0..128u8).find(named).map_or(-1, i32::from)
}

/// A patch's name, by its number from 0, as MIDI sends it.
pub fn patch_name(program: usize, drums: bool) -> String {
    if !drums {
        return INSTRUMENTS
            .get(program)
            .map(|n| n.to_string())
            .unwrap_or_default();
    }
    let kit = KITS.iter().find(|(_, n)| *n as usize == program + 1);
    kit.map_or_else(|| (program + 1).to_string(), |(n, _)| n.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_of_a_name_finds_the_first_with_it() {
        for (text, number) in [
            ("Nylon Guitar", 25),
            ("nylon", 25),
            ("25", 25),
            ("Distorted", 31),
            ("flute", 74),
            ("Pan Flute", 76),
            ("string ensemble 1", 49),
            ("Jazz Kit", DRUMS + 33),
            ("jazz", 27),
            ("brush", DRUMS + 41),
            ("Drawbar Organ", 17),
        ] {
            assert_eq!(instrument(text), Some(number), "{text}");
        }
        assert_eq!(instrument("no such thing"), None);
        assert_eq!(instrument(" "), None);
    }

    #[test]
    fn notes_and_patches_have_the_librarys_names() {
        assert_eq!((note_name(60, ""), note_number("C4")), ("C4".into(), 60));
        assert_eq!(
            (note_name(61, "flats"), note_number("db4")),
            ("Db4".into(), 61)
        );
        assert_eq!(
            (note_name(36, "drums"), note_number("Bass Drum 1")),
            ("Bass Drum 1".into(), 36)
        );
        assert_eq!(
            (note_name(0, ""), note_name(127, "")),
            ("C-1".into(), "G9".into())
        );
        assert_eq!(
            (patch_name(24, false), patch_name(32, true)),
            ("Nylon Guitar".into(), "Jazz Kit".into())
        );
    }
}
