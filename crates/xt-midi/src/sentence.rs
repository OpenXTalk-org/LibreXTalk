//! Reading a play sentence into timed events.

/// Ticks in a quarter note.
pub const TICKS: u32 = 240;

/// An instrument number from here on is a drum kit, on MIDI's channel 10:
/// this and the kit's own number, from 1.
pub const DRUMS: u32 = 16_384;

/// What happens at a time. Channels count from 0, so drums are 9.
#[derive(Debug, Clone, PartialEq)]
pub enum What {
    /// Microseconds in a quarter note.
    Tempo(u32),
    /// Upper number, and lower.
    TimeSignature(u8, u8),
    Copyright(String),
    Text(String),
    Program {
        channel: u8,
        program: u8,
    },
    Control {
        channel: u8,
        control: u8,
        value: u8,
    },
    NoteOff {
        channel: u8,
        note: u8,
    },
    NoteOn {
        channel: u8,
        note: u8,
        velocity: u8,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// In ticks from the start.
    pub at: u32,
    pub what: What,
}

/// A sentence read: its events in order of time, and the words that
/// couldn't be read, which are left out as `play` leaves them out (SND-4).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Song {
    pub events: Vec<Event>,
    pub skipped: Vec<String>,
}

/// The longest a song gets: what a MIDI file's four bytes of time can hold.
const LAST: u32 = 0x0FFF_FFFF;

/// The letters of a word, taken from the front.
struct Letters<'a>(&'a str);

impl Letters<'_> {
    /// The next one, in lower case: the notation doesn't tell them apart.
    fn peek(&self) -> Option<char> {
        self.0.chars().next().map(|c| c.to_ascii_lowercase())
    }
    fn skip(&mut self) {
        let mut rest = self.0.chars();
        rest.next();
        self.0 = rest.as_str();
    }
    fn take(&mut self, c: char) -> bool {
        let found = self.peek() == Some(c);
        if found {
            self.skip();
        }
        found
    }
    fn number(&mut self) -> Option<u32> {
        let digits = self.0.len()
            - self
                .0
                .trim_start_matches(|c: char| c.is_ascii_digit())
                .len();
        let (number, rest) = self.0.split_at(digits);
        self.0 = rest;
        // A number too long to hold is as large as one can be.
        (digits > 0).then(|| number.parse().unwrap_or(u32::MAX))
    }
    /// 0 to 10 as MIDI's 0 to 127.
    fn tenths(&mut self) -> Option<u8> {
        self.number().map(level)
    }
    /// Durations run together are added, as a tie does. `divided` is
    /// whether each may be a part of a beat (`q3`), which a duration
    /// followed by a level can't be.
    fn duration(&mut self, divided: bool) -> Option<u32> {
        let mut sum = None;
        while let Some(at) = self.peek().and_then(|c| "whqestx".find(c)) {
            self.skip();
            let mut one = (TICKS * 4) >> at;
            let mut half = one / 2;
            while self.take('.') {
                one += half;
                half /= 2;
            }
            if divided {
                if self.take('/') {
                    one /= self.number().unwrap_or(1).max(1);
                } else if let Some(n) = self.peek().and_then(|c| c.to_digit(10)).filter(|&n| n > 1)
                {
                    self.skip();
                    // `q3`: three in the time of two; `q3.`: of three halves.
                    let dotted = self.take('.');
                    let in_time_of = |n: f64| 2f64.powf(n.log2().floor());
                    let (one_f, n) = (f64::from(one), f64::from(n));
                    one = if dotted {
                        one_f * in_time_of(n * 2.0 / 3.0) / n * 1.5
                    } else {
                        one_f * in_time_of(n) / n
                    } as u32;
                }
            }
            sum = Some(sum.unwrap_or(0u32).saturating_add(one.max(1)));
        }
        sum
    }
}

fn level(tenths: u32) -> u8 {
    (f64::from(tenths) * 12.7).min(127.0) as u8
}

/// What a note may say after its pitch.
#[derive(Default, Clone, Copy)]
struct Manner {
    length: Option<u32>,
    gate: Option<u32>,
    velocity: Option<u8>,
}

impl Manner {
    fn read(word: &mut Letters) -> Manner {
        let length = word.duration(true);
        let gate = word
            .take('@')
            .then(|| word.number().unwrap_or(10))
            .filter(|&g| g > 0);
        let velocity = word.take('v').then(|| word.tenths().unwrap_or(127));
        Manner {
            length,
            gate,
            velocity,
        }
    }
}

/// One part, and what its notes carry on from the ones before.
struct Part {
    channel: u8,
    at: u32,
    octave: u32,
    length: u32,
    gate: u32,
    velocity: u8,
    /// Of C to B, as a key signature shifts them.
    signature: [i32; 7],
    transposed: i32,
    modulation: u8,
    expression: u8,
    held: bool,
}

impl Part {
    fn new(channel: u8) -> Part {
        Part {
            channel,
            at: 0,
            octave: 4,
            length: TICKS,
            gate: 10,
            velocity: 127,
            signature: [0; 7],
            transposed: 0,
            modulation: 0,
            expression: 127,
            held: false,
        }
    }

    fn pitch(&mut self, word: &mut Letters) -> Option<u8> {
        const LETTERS: &str = "cdefgab";
        const STEPS: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
        let Some(letter) = word.peek().and_then(|c| LETTERS.find(c)) else {
            return word
                .number()
                .and_then(|n| u8::try_from(n).ok())
                .filter(|&n| n < 128);
        };
        word.skip();
        let mut shift = 0;
        let mut own = false;
        for _ in 0..2 {
            if word.take('#') {
                shift += 1;
            } else if word.take('b') || word.take('_') {
                shift -= 1;
            } else {
                break;
            }
            own = true;
        }
        own |= word.take('^');
        if !own {
            shift = self.signature[letter];
        }
        if let Some(octave) = word.number() {
            self.octave = octave.min(10);
        }
        let note = (self.octave as i32 + 1) * 12 + STEPS[letter] + shift + self.transposed;
        u8::try_from(note).ok().filter(|&n| n < 128)
    }
}

struct Reader {
    song: Song,
    tempo: f64,
    part: Part,
    /// How many parts have begun: none until a note or a `$`.
    parts: u32,
    instrument: u32,
    /// The first part's channel, if it was chosen.
    channel: Option<u8>,
}

impl Reader {
    fn add(&mut self, at: u32, what: What) {
        self.song.events.push(Event {
            at: at.min(LAST),
            what,
        });
    }

    fn control(&mut self, at: u32, control: u8, value: u8) {
        let channel = self.part.channel;
        self.add(
            at,
            What::Control {
                channel,
                control,
                value,
            },
        );
    }

    /// A part on an instrument, 1 being General MIDI's first: a channel for
    /// each, but the tenth for drums. MIDI has 16, so the seventeenth part
    /// shares the first one's.
    fn begin(&mut self, instrument: u32) {
        let drums = instrument >= DRUMS;
        let channel = if drums {
            9
        } else {
            let part = self.parts;
            self.parts += 1;
            // The channels other parts get: not the drums', nor the one the
            // first part chose.
            let free: Vec<u8> = (0..16)
                .filter(|&c| c != 9 && Some(c) != self.channel)
                .collect();
            match self.channel {
                Some(chosen) if part == 0 => chosen,
                chosen => {
                    let n = part as usize - usize::from(chosen.is_some());
                    free[n % free.len()]
                }
            }
        };
        self.part = Part::new(channel);
        let number = if drums {
            instrument - DRUMS
        } else {
            instrument
        }
        .saturating_sub(1);
        let bank = if drums {
            0
        } else {
            (number / 128).min(127) as u8
        };
        self.control(0, 0, bank);
        self.control(0, 32, 0);
        self.add(
            0,
            What::Program {
                channel,
                program: (number % 128) as u8,
            },
        );
        self.control(0, 91, 0);
        self.control(0, 11, 127);
        self.control(0, 10, 64);
    }

    /// The part notes with no `$` before them are in.
    fn need_part(&mut self) {
        if !self
            .song
            .events
            .iter()
            .any(|e| matches!(e.what, What::Program { .. }))
        {
            // What the settings before the first note said stays.
            let before = std::mem::replace(&mut self.part, Part::new(0));
            self.begin(self.instrument);
            self.part = Part {
                channel: self.part.channel,
                ..before
            };
        }
    }

    fn note(&mut self, note: u8, manner: Manner) {
        let part = &self.part;
        let (channel, at) = (part.channel, part.at);
        let length = u64::from(manner.length.unwrap_or(part.length));
        let sounds = length * u64::from(manner.gate.unwrap_or(part.gate)) / 10;
        let velocity = manner.velocity.unwrap_or(part.velocity);
        // In MIDI a note on at no velocity is a note off: it isn't heard.
        if velocity == 0 {
            return;
        }
        let end = u64::from(at) + sounds.max(1);
        self.add(
            at,
            What::NoteOn {
                channel,
                note,
                velocity,
            },
        );
        self.add(
            end.min(u64::from(LAST)) as u32,
            What::NoteOff { channel, note },
        );
    }

    fn keep(&mut self, manner: Manner) {
        self.part.length = manner.length.unwrap_or(self.part.length);
        self.part.gate = manner.gate.unwrap_or(self.part.gate);
        self.part.velocity = manner.velocity.unwrap_or(self.part.velocity);
    }

    fn go_on(&mut self) {
        self.part.at = self.part.at.saturating_add(self.part.length).min(LAST);
    }

    /// A controller led from one value to another, a step about every ten
    /// ticks, but only where it is heard.
    fn lead(&mut self, control: u8, from: u8, to: u8, at: u32, length: u32) {
        let steps = (length / 10).clamp(1, 127);
        let mut last = from;
        for n in 1..=steps {
            let value = f64::from(from)
                + (f64::from(to) - f64::from(from)) * f64::from(n) / f64::from(steps);
            let value = value.round() as u8;
            if value != last {
                let after = u64::from(length) * u64::from(n) / u64::from(steps);
                self.control(at.saturating_add(after as u32), control, value);
                last = value;
            }
        }
    }

    /// The levels a word goes through after its letter, a duration before
    /// each: `Y5q10h0`.
    fn levels(&mut self, word: &mut Letters, control: u8, mut from: u8) -> u8 {
        let mut at = self.part.at;
        while let Some(length) = word.duration(false) {
            let to = word.tenths().unwrap_or(from);
            self.lead(control, from, to, at, length);
            at = at.saturating_add(length);
            from = to;
        }
        from
    }

    /// `#CF`: letters a key signature shifts from now on.
    fn sign(&mut self, word: &mut Letters, shift: i32) -> bool {
        let mut any = false;
        while let Some(letter) = word.peek().and_then(|c| "cdefgab".find(c)) {
            word.skip();
            self.part.signature[letter] = shift;
            any = true;
        }
        any
    }

    /// Any word but a chord. False if it can't be read.
    fn word(&mut self, text: &str) -> bool {
        let mut word = Letters(text);
        let Some(first) = word.peek() else {
            return true;
        };
        let read = match first {
            'c' | 'd' | 'e' | 'f' | 'g' | 'a' | 'b' | '1'..='9' => {
                let octave = self.part.octave;
                let note = self.part.pitch(&mut word);
                let manner = Manner::read(&mut word);
                match note.filter(|_| word.0.is_empty()) {
                    Some(note) => {
                        self.need_part();
                        self.keep(manner);
                        self.note(note, manner);
                        self.go_on();
                        true
                    }
                    None => {
                        self.part.octave = octave;
                        return false;
                    }
                }
            }
            'r' | '0' => {
                word.skip();
                let length = word.duration(true);
                if !word.0.is_empty() {
                    return false;
                }
                self.keep(Manner {
                    length,
                    ..Manner::default()
                });
                self.go_on();
                true
            }
            _ => {
                word.skip();
                self.setting(first, &mut word)
            }
        };
        read && word.0.is_empty()
    }

    fn setting(&mut self, first: char, word: &mut Letters) -> bool {
        match first {
            'o' => self.part.octave = word.number().unwrap_or(4).min(10),
            'l' => self.part.length = word.duration(true).unwrap_or(TICKS),
            '@' => self.part.gate = word.number().filter(|&g| g > 0).unwrap_or(10),
            'v' => self.part.velocity = word.tenths().unwrap_or(127),
            'p' | 'm' | 'y' | 'h' | 'z' => {
                self.need_part();
                self.controller(first, word);
            }
            // The first part's tempo is everyone's.
            't' => {
                let percent = word.number().unwrap_or(100);
                if percent == 0 || self.parts > 1 {
                    return false;
                }
                let at = self.part.at;
                self.add(at, tempo(self.tempo * f64::from(percent) / 100.0));
            }
            '#' => {
                let shift = if word.take('#') { 2 } else { 1 };
                return self.sign(word, shift);
            }
            '_' => {
                let shift = if word.take('_') { -2 } else { -1 };
                return self.sign(word, shift);
            }
            '^' => return self.sign(word, 0),
            '~' => {
                let down = word.take('-');
                let Some(n) = word.number() else { return false };
                let n = n.min(127) as i32;
                self.part.transposed = if down { -n } else { n };
            }
            '$' => {
                let instrument = word.number().unwrap_or(self.instrument);
                self.begin(instrument);
                if word.take('v') {
                    let volume = word.tenths().unwrap_or(127);
                    self.control(0, 7, volume);
                }
            }
            _ => return false,
        }
        true
    }

    fn controller(&mut self, first: char, word: &mut Letters) {
        let at = self.part.at;
        match first {
            'p' => {
                let from = level(word.number().unwrap_or(5));
                self.control(at, 10, from);
                self.levels(word, 10, from);
            }
            'm' => {
                let set = word.tenths();
                if word.0.is_empty() || set.is_some() {
                    self.part.modulation = set.unwrap_or(0);
                    self.control(at, 1, self.part.modulation);
                }
                self.part.modulation = self.levels(word, 1, self.part.modulation);
            }
            'y' => {
                if let Some(set) = word.tenths() {
                    self.part.expression = set;
                }
                self.control(at, 11, self.part.expression);
                self.part.expression = self.levels(word, 11, self.part.expression);
            }
            'z' => {
                let on = word.number() == Some(1);
                self.control(at, 91, if on { 96 } else { 0 });
            }
            _ => {
                let down = word.number().unwrap_or(0) > 0;
                // Pressed again, a pedal comes up first.
                if down && self.part.held {
                    self.control(at, 64, 0);
                }
                self.control(at, 64, if down { 96 } else { 0 });
                self.part.held = down;
                if let Some(length) = word.duration(false) {
                    self.control(at.saturating_add(length), 64, 0);
                    self.part.held = false;
                }
            }
        }
    }

    /// `(C4 E Gv5)h@8`: the notes, then what holds for all of them that
    /// don't say.
    fn chord(&mut self, notes: &str, after: &str) -> bool {
        let mut all = Letters(after);
        let manner = Manner::read(&mut all);
        let octave = self.part.octave;
        let mut chord = Vec::new();
        for text in notes.split_whitespace() {
            let mut word = Letters(text);
            let note = self.part.pitch(&mut word);
            let own = Manner::read(&mut word);
            match note.filter(|_| word.0.is_empty()) {
                Some(note) => chord.push((note, own)),
                None => {
                    self.song.skipped.push(text.to_string());
                }
            }
        }
        if !all.0.is_empty() || chord.is_empty() {
            self.part.octave = octave;
            return false;
        }
        self.need_part();
        self.keep(manner);
        for (note, own) in chord {
            self.note(note, own);
        }
        self.go_on();
        true
    }
}

fn tempo(beats: f64) -> What {
    // Three bytes hold it.
    What::Tempo((60_000_000.0 / beats).round().clamp(1.0, 16_777_215.0) as u32)
}

/// Read a play sentence, at a tempo in quarter notes a minute, on an
/// instrument (1 is General MIDI's first) where it doesn't say its own.
pub fn read(sentence: &str, beats: f64, instrument: u32) -> Song {
    read_on(sentence, beats, instrument, None)
}

/// The same with the first part on a channel, counted from 0.
pub fn read_on(sentence: &str, beats: f64, instrument: u32, channel: Option<u8>) -> Song {
    // Files from other systems end lines in other ways.
    let sentence = sentence.replace("\r\n", "\n").replace('\r', "\n");
    let mut reader = Reader {
        song: Song::default(),
        tempo: beats,
        part: Part::new(0),
        parts: 0,
        instrument,
        channel: channel.filter(|&c| c < 16),
    };
    let mut rest = sentence.as_str();
    // `//pmd,<?>,<tempo>,<instrument>`
    if rest
        .get(..5)
        .is_some_and(|s| s.eq_ignore_ascii_case("//pmd"))
    {
        let line = rest.lines().next().unwrap_or("");
        let item = |n: usize| {
            line.split(',')
                .nth(n)
                .and_then(|s| s.trim().parse::<f64>().ok())
        };
        reader.tempo = item(2)
            .filter(|t| t.is_finite() && *t > 0.0)
            .unwrap_or(beats);
        reader.instrument = item(3).map_or(instrument, |n| n.clamp(0.0, 32_767.0) as u32);
    }
    let start = tempo(reader.tempo);
    reader.add(0, start);
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        if rest.starts_with("//") || rest.starts_with("||") {
            let (line, after) = rest.split_once('\n').unwrap_or((rest, ""));
            comment(&mut reader, line);
            rest = after;
        } else if rest.starts_with("/*") || rest.starts_with("|*") {
            let end = ["*/", "*|"].iter().filter_map(|e| rest[2..].find(e)).min();
            rest = end.map_or("", |at| &rest[at + 4..]);
        } else if let Some(inside) = rest.strip_prefix('(') {
            let Some((notes, after)) = inside.split_once(')') else {
                reader.song.skipped.push(rest.to_string());
                break;
            };
            let end = after.find(char::is_whitespace).unwrap_or(after.len());
            if !reader.chord(notes, &after[..end]) {
                reader
                    .song
                    .skipped
                    .push(format!("({notes}){}", &after[..end]));
            }
            rest = &after[end..];
        } else {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            if !reader.word(&rest[..end]) {
                reader.song.skipped.push(rest[..end].to_string());
            }
            rest = &rest[end..];
        }
    }
    let mut song = reader.song;
    // A note ends before the next begins, even at the same pitch; what is
    // set at a time holds for the notes from then on.
    song.events.sort_by_key(|e| {
        let order = match e.what {
            What::NoteOff { .. } => 0,
            What::NoteOn { .. } => 2,
            _ => 1,
        };
        (e.at, order)
    });
    song
}

/// `//c` a copyright, `//i` a text, `//s 3/4` a time signature.
fn comment(reader: &mut Reader, line: &str) {
    let Some((kind, text)) = line.split_once(' ') else {
        return;
    };
    let text = text.trim();
    match kind {
        "//c" => reader.add(0, What::Copyright(text.to_string())),
        "//i" => reader.add(0, What::Text(text.to_string())),
        "//s" => {
            let numbers = text
                .split_once('/')
                .and_then(|(a, b)| Some((a.trim().parse().ok()?, b.trim().parse().ok()?)));
            match numbers {
                Some((upper, lower)) if upper > 0 && u8::is_power_of_two(lower) => {
                    reader.add(0, What::TimeSignature(upper, lower));
                }
                _ => reader.song.skipped.push(line.to_string()),
            }
        }
        _ => {}
    }
}
