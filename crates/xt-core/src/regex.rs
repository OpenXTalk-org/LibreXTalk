//! Regular expressions, for `matchText`, `matchChunk`, `replaceText`, and
//! `filter ... matching regex` (REX-1), in the notation Perl made common.
//! Written from that notation's published description (PCRE's pattern
//! manual), not from any engine's source.
//!
//! A pattern is read into a tree, and the tree is made into a short program
//! of steps. Matching runs the program, and at each choice (`a|b`, `x*`)
//! notes the other way on a list, to go back to if this way fails. The list
//! is our own, not the machine's call stack, so a long text can't overflow
//! it (the browser's is small).

/// The most steps one match may take: a pattern such as `(a+)+$` can need
/// longer than anyone would wait.
const MOST_STEPS: usize = 20_000_000;
/// The largest program: `x{1000}{1000}` would fill memory.
const MOST_PROGRAM: usize = 100_000;
/// The deepest nesting of groups, which are read by recursion.
const MOST_DEPTH: usize = 100;

/// The start and end of what was found, in characters; for each group, from
/// 0, the whole match. `None` is a group that took no part.
pub type Found = Vec<Option<(usize, usize)>>;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Flags {
    /// `i`: capitals and small letters match each other.
    ignore_case: bool,
    /// `m`: `^` and `$` match at every line.
    lines: bool,
    /// `s`: `.` matches a line break too.
    dot_all: bool,
    /// `x`: spaces and `# comments` in the pattern are left out.
    spaced: bool,
}

/// A set of characters, `[a-z\d]`.
#[derive(Debug, Clone, PartialEq)]
struct Set {
    not: bool,
    ranges: Vec<(char, char)>,
    /// `\d`, `\W`, `[:alpha:]`: the letter, and whether it is negated.
    classes: Vec<(Class, bool)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Class {
    Digit,
    Word,
    Space,
    /// `\h`: a space or a tab, not a line break.
    Blank,
    /// `\v`: a line break of any kind.
    Break,
    Alpha,
    Alnum,
    Upper,
    Lower,
    Punct,
    Hex,
    Control,
    Graph,
    Print,
    Ascii,
}

impl Class {
    fn has(self, c: char) -> bool {
        match self {
            Class::Digit => c.is_ascii_digit(),
            Class::Word => c.is_alphanumeric() || c == '_',
            Class::Space => c.is_whitespace(),
            Class::Blank => c.is_whitespace() && !Class::Break.has(c),
            Class::Break => matches!(
                c,
                '\n' | '\u{b}' | '\u{c}' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}'
            ),
            Class::Alpha => c.is_alphabetic(),
            Class::Alnum => c.is_alphanumeric(),
            Class::Upper => c.is_uppercase(),
            Class::Lower => c.is_lowercase(),
            Class::Punct => c.is_ascii_punctuation(),
            Class::Hex => c.is_ascii_hexdigit(),
            Class::Control => c.is_control(),
            Class::Graph => !c.is_control() && !c.is_whitespace(),
            Class::Print => !c.is_control(),
            Class::Ascii => c.is_ascii(),
        }
    }

    /// The class of an escape such as `\d`, and whether it is the opposite.
    fn escape(c: char) -> Option<(Class, bool)> {
        let class = match c.to_ascii_lowercase() {
            'd' => Class::Digit,
            'w' => Class::Word,
            's' => Class::Space,
            'h' => Class::Blank,
            'v' => Class::Break,
            _ => return None,
        };
        Some((class, c.is_ascii_uppercase()))
    }

    /// The class named in `[:name:]`.
    fn named(name: &str) -> Option<Class> {
        Some(match name {
            "digit" => Class::Digit,
            "word" => Class::Word,
            "space" => Class::Space,
            "blank" => Class::Blank,
            "alpha" => Class::Alpha,
            "alnum" => Class::Alnum,
            "upper" => Class::Upper,
            "lower" => Class::Lower,
            "punct" => Class::Punct,
            "xdigit" => Class::Hex,
            "cntrl" => Class::Control,
            "graph" => Class::Graph,
            "print" => Class::Print,
            "ascii" => Class::Ascii,
            _ => return None,
        })
    }
}

impl Set {
    fn has(&self, c: char, ignore_case: bool) -> bool {
        let one = |c: char| {
            self.ranges.iter().any(|(a, b)| *a <= c && c <= *b)
                || self.classes.iter().any(|(class, not)| class.has(c) != *not)
        };
        (one(c) || ignore_case && (one(small(c)) || one(capital(c)))) != self.not
    }
}

/// The one small letter of `c`, or `c` itself when it hasn't just one.
fn small(c: char) -> char {
    let mut all = c.to_lowercase();
    match (all.next(), all.next()) {
        (Some(one), None) => one,
        _ => c,
    }
}

fn capital(c: char) -> char {
    let mut all = c.to_uppercase();
    match (all.next(), all.next()) {
        (Some(one), None) => one,
        _ => c,
    }
}

/// A place in the text that a pattern can ask for, taking no characters.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Place {
    Start,
    LineStart,
    /// The end, or before a line break that ends the text.
    End,
    LineEnd,
    /// `\z`: only the very end.
    VeryEnd,
    WordEdge,
    NotWordEdge,
}

/// How a repeat chooses how many: as many as it can, giving some back if the
/// rest fails; as few as it can (`?`); or as many as it can for good (`+`).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Greed {
    Most,
    Least,
    Keep,
}

#[derive(Debug, Clone)]
enum Node {
    Char(char, bool),
    Any(bool),
    Set(Set, bool),
    At(Place),
    /// A group that remembers what it matched, by number.
    Group(usize, Box<Node>),
    BackRef(usize, bool),
    Look {
        behind: bool,
        not: bool,
        inner: Box<Node>,
    },
    /// `(?>...)`: once matched, never tried another way.
    Atomic(Box<Node>),
    Repeat {
        inner: Box<Node>,
        least: usize,
        most: Option<usize>,
        greed: Greed,
    },
    Sequence(Vec<Node>),
    Either(Vec<Node>),
}

impl Node {
    /// How many characters it takes, when that is always the same: what a
    /// lookbehind needs, to know how far back to start.
    fn width(&self) -> Option<usize> {
        match self {
            Node::Char(..) | Node::Any(_) | Node::Set(..) => Some(1),
            Node::At(_) | Node::Look { .. } => Some(0),
            Node::Group(_, inner) | Node::Atomic(inner) => inner.width(),
            Node::BackRef(..) => None,
            Node::Repeat {
                inner, least, most, ..
            } => (Some(*least) == *most).then_some(inner.width()? * least),
            Node::Sequence(all) => all.iter().map(Node::width).sum(),
            Node::Either(all) => {
                let first = all.first()?.width()?;
                all.iter()
                    .all(|n| n.width() == Some(first))
                    .then_some(first)
            }
        }
    }
}

// ---- Reading a pattern ------------------------------------------------

struct Reader {
    chars: Vec<char>,
    pos: usize,
    groups: usize,
    names: Vec<(String, usize)>,
    depth: usize,
}

impl Reader {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    /// Step over `text` if it comes next.
    fn take(&mut self, text: &str) -> bool {
        let len = text.chars().count();
        let here = self.chars.get(self.pos..self.pos + len);
        let found = here.is_some_and(|here| here.iter().copied().eq(text.chars()));
        if found {
            self.pos += len;
        }
        found
    }

    /// The text up to `end`, stepping over both.
    fn until(&mut self, end: char) -> Result<String, String> {
        let mut text = String::new();
        loop {
            match self.next() {
                Some(c) if c == end => return Ok(text),
                Some(c) => text.push(c),
                None => return Err(format!("a \"{end}\" is missing")),
            }
        }
    }

    /// The choices up to a `)` or the end. Flags set inside, as `(?i)`, last
    /// until there.
    fn either(&mut self, mut flags: Flags) -> Result<Node, String> {
        self.depth += 1;
        if self.depth > MOST_DEPTH {
            return Err("its groups are too deeply nested".into());
        }
        let mut choices = Vec::new();
        let mut sequence = Vec::new();
        loop {
            match self.peek() {
                None | Some(')') => break,
                Some('|') => {
                    self.pos += 1;
                    choices.push(Node::Sequence(std::mem::take(&mut sequence)));
                }
                Some(_) => {
                    if let Some(node) = self.piece(&mut flags)? {
                        let node = self.repeats(node, flags)?;
                        sequence.push(node);
                    }
                }
            }
        }
        self.depth -= 1;
        let last = Node::Sequence(sequence);
        if choices.is_empty() {
            return Ok(last);
        }
        choices.push(last);
        Ok(Node::Either(choices))
    }

    /// `*`, `+`, `?`, and `{2,5}` after a piece.
    fn repeats(&mut self, mut node: Node, flags: Flags) -> Result<Node, String> {
        loop {
            if flags.spaced {
                self.skip_spaces();
            }
            let (least, most) = match self.peek() {
                Some('*') => (0, None),
                Some('+') => (1, None),
                Some('?') => (0, Some(1)),
                Some('{') => match self.counts() {
                    Some(counts) => counts,
                    // `{` with no counts after it is itself.
                    None => return Ok(node),
                },
                _ => return Ok(node),
            };
            self.pos += 1;
            if most.is_some_and(|most| most < least) {
                return Err("a repeat's counts are the wrong way round".into());
            }
            let greed = if self.take("?") {
                Greed::Least
            } else if self.take("+") {
                Greed::Keep
            } else {
                Greed::Most
            };
            node = Node::Repeat {
                inner: Box::new(node),
                least,
                most,
                greed,
            };
        }
    }

    /// The counts of `{2}`, `{2,}`, or `{2,5}`, leaving the place on the
    /// `}`; `None`, moving nowhere, when it isn't one.
    fn counts(&mut self) -> Option<(usize, Option<usize>)> {
        let len = self.chars[self.pos..].iter().position(|c| *c == '}')?;
        let text: String = self.chars[self.pos + 1..self.pos + len].iter().collect();
        let number = |s: &str| -> Option<usize> {
            let digits = !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
            // Too long a number fails later, as too large a program.
            digits.then(|| s.parse().unwrap_or(usize::MAX))
        };
        let counts = match text.split_once(',') {
            None => {
                let n = number(&text)?;
                (n, Some(n))
            }
            Some((least, "")) => (number(least)?, None),
            Some((least, most)) => (number(least)?, Some(number(most)?)),
        };
        self.pos += len;
        Some(counts)
    }

    fn skip_spaces(&mut self) {
        while let Some(c) = self.peek() {
            if c == '#' {
                while self.next().is_some_and(|c| c != '\n') {}
            } else if c.is_whitespace() {
                self.pos += 1;
            } else {
                return;
            }
        }
    }

    /// One piece: a character, a set, a group. `None` for what matches
    /// nothing of its own, such as a comment or `(?i)`.
    fn piece(&mut self, flags: &mut Flags) -> Result<Option<Node>, String> {
        if flags.spaced && self.peek().is_some_and(|c| c.is_whitespace() || c == '#') {
            self.skip_spaces();
            return Ok(None);
        }
        let Some(c) = self.next() else {
            return Ok(None);
        };
        Ok(Some(match c {
            '.' => Node::Any(flags.dot_all),
            '^' if flags.lines => Node::At(Place::LineStart),
            '^' => Node::At(Place::Start),
            '$' if flags.lines => Node::At(Place::LineEnd),
            '$' => Node::At(Place::End),
            '[' => Node::Set(self.set()?, flags.ignore_case),
            '(' => return self.group(flags),
            '\\' => return self.escape(*flags).map(Some),
            '*' | '+' | '?' => return Err(format!("there is nothing for its \"{c}\" to repeat")),
            c => Node::Char(c, flags.ignore_case),
        }))
    }

    /// What follows a `(`.
    fn group(&mut self, flags: &mut Flags) -> Result<Option<Node>, String> {
        if !self.take("?") {
            return self.numbered(*flags).map(Some);
        }
        if self.take("#") {
            self.until(')')?;
            return Ok(None);
        }
        let look = [
            ("=", false, false),
            ("!", false, true),
            ("<=", true, false),
            ("<!", true, true),
        ];
        for (sign, behind, not) in look {
            if self.take(sign) {
                let inner = Box::new(self.closed(*flags)?);
                return Ok(Some(Node::Look { behind, not, inner }));
            }
        }
        if self.take(">") {
            return Ok(Some(Node::Atomic(Box::new(self.closed(*flags)?))));
        }
        // `(?<name>...)`, `(?P<name>...)`, `(?'name'...)`.
        for (sign, end) in [("<", '>'), ("P<", '>'), ("'", '\'')] {
            if self.take(sign) {
                let name = self.until(end)?;
                self.names.push((name, self.groups + 1));
                return self.numbered(*flags).map(Some);
            }
        }
        if self.take("P=") {
            let name = self.until(')')?;
            return self.named(&name, *flags).map(Some);
        }
        // `(?i)`, `(?m-i)`, `(?i:...)`, `(?:...)`.
        let (mut new, mut on) = (*flags, true);
        loop {
            match self.next() {
                Some('-') => on = false,
                Some('i') => new.ignore_case = on,
                Some('m') => new.lines = on,
                Some('s') => new.dot_all = on,
                Some('x') => new.spaced = on,
                Some(':') => return self.closed(new).map(Some),
                Some(')') => {
                    *flags = new;
                    return Ok(None);
                }
                Some(c) => return Err(format!("\"(?{c}\" isn't a kind of group it can have")),
                None => return Err("a \")\" is missing".into()),
            }
        }
    }

    fn numbered(&mut self, flags: Flags) -> Result<Node, String> {
        self.groups += 1;
        let number = self.groups;
        Ok(Node::Group(number, Box::new(self.closed(flags)?)))
    }

    /// The inside of a group, and its `)`.
    fn closed(&mut self, flags: Flags) -> Result<Node, String> {
        let inner = self.either(flags)?;
        if !self.take(")") {
            return Err("a \")\" is missing".into());
        }
        Ok(inner)
    }

    fn named(&self, name: &str, flags: Flags) -> Result<Node, String> {
        let group = self.names.iter().find(|(n, _)| n == name);
        let (_, number) = group.ok_or_else(|| format!("it has no group named \"{name}\""))?;
        Ok(Node::BackRef(*number, flags.ignore_case))
    }

    /// What follows a `\`, outside a set.
    fn escape(&mut self, flags: Flags) -> Result<Node, String> {
        let Some(c) = self.next() else {
            return Err("it ends with a \"\\\"".into());
        };
        if let Some(class) = Class::escape(c) {
            let set = Set {
                not: false,
                ranges: Vec::new(),
                classes: vec![class],
            };
            return Ok(Node::Set(set, false));
        }
        let literal = |text: &[char]| {
            let all = text.iter().map(|c| Node::Char(*c, flags.ignore_case));
            Node::Sequence(all.collect())
        };
        Ok(match c {
            'b' => Node::At(Place::WordEdge),
            'B' => Node::At(Place::NotWordEdge),
            'A' => Node::At(Place::Start),
            'Z' => Node::At(Place::End),
            'z' => Node::At(Place::VeryEnd),
            // `\R`: any line break, a return and line feed as one.
            'R' => {
                let set = Set {
                    not: false,
                    ranges: Vec::new(),
                    classes: vec![(Class::Break, false)],
                };
                let both = literal(&['\r', '\n']);
                Node::Atomic(Box::new(Node::Either(vec![both, Node::Set(set, false)])))
            }
            'k' => {
                let end = match self.next() {
                    Some('<') => '>',
                    Some('{') => '}',
                    Some('\'') => '\'',
                    _ => return Err("\"\\k\" needs a group's name".into()),
                };
                let name = self.until(end)?;
                self.named(&name, flags)?
            }
            '1'..='9' => {
                let mut number = c as usize - '0' as usize;
                while let Some(d) = self.peek().and_then(|c| c.to_digit(10)) {
                    // Two digits only when there are that many groups.
                    let longer = number * 10 + d as usize;
                    if longer > self.groups {
                        break;
                    }
                    number = longer;
                    self.pos += 1;
                }
                Node::BackRef(number, flags.ignore_case)
            }
            c => Node::Char(self.character(c)?, flags.ignore_case),
        })
    }

    /// The character an escape stands for, in a set or outside: `\t`,
    /// `\x41`, `\x{1F600}`, or, for `\.` and the like, the sign itself.
    fn character(&mut self, c: char) -> Result<char, String> {
        Ok(match c {
            't' => '\t',
            'n' => '\n',
            'r' => '\r',
            'f' => '\u{c}',
            'a' => '\u{7}',
            'e' => '\u{1b}',
            '0' => '\0',
            'x' => {
                let digits = if self.take("{") {
                    self.until('}')?
                } else {
                    let mut digits = String::new();
                    while digits.len() < 2 && self.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                        digits.extend(self.next());
                    }
                    digits
                };
                let code = if digits.is_empty() {
                    Some(0)
                } else {
                    u32::from_str_radix(&digits, 16).ok()
                };
                code.and_then(char::from_u32)
                    .ok_or_else(|| format!("\"\\x{digits}\" is no character"))?
            }
            c if c.is_ascii_alphanumeric() => {
                return Err(format!("\"\\{c}\" isn't something it can have"))
            }
            c => c,
        })
    }

    /// A set, after its `[`.
    fn set(&mut self) -> Result<Set, String> {
        let mut set = Set {
            not: self.take("^"),
            ranges: Vec::new(),
            classes: Vec::new(),
        };
        let mut first = true;
        loop {
            // A `]` that comes first is itself.
            if self.peek() == Some(']') && !first {
                self.pos += 1;
                return Ok(set);
            }
            first = false;
            let Some(from) = self.set_char(&mut set)? else {
                continue;
            };
            // `a-z`, but not the `-` of `[a-]` or `[a-\d]`.
            let range =
                self.peek() == Some('-') && self.chars.get(self.pos + 1).is_some_and(|c| *c != ']');
            if !range {
                set.ranges.push((from, from));
                continue;
            }
            self.pos += 1;
            match self.set_char(&mut set)? {
                Some(to) if to < from => {
                    return Err(format!("\"{from}-{to}\" is the wrong way round"))
                }
                Some(to) => set.ranges.push((from, to)),
                None => set.ranges.extend([(from, from), ('-', '-')]),
            }
        }
    }

    /// One character of a set; `None` for a class, which is added to it.
    fn set_char(&mut self, set: &mut Set) -> Result<Option<char>, String> {
        let c = self.next().ok_or("a \"]\" is missing")?;
        if c == '[' && self.peek() == Some(':') {
            let rest: String = self.chars[self.pos + 1..].iter().take(12).collect();
            if let Some((name, _)) = rest.split_once(":]") {
                let (not, plain) = match name.strip_prefix('^') {
                    Some(plain) => (true, plain),
                    None => (false, name),
                };
                let class = Class::named(plain)
                    .ok_or_else(|| format!("\"[:{name}:]\" isn't a kind of character"))?;
                set.classes.push((class, not));
                self.pos += name.chars().count() + 3;
                return Ok(None);
            }
        }
        if c != '\\' {
            return Ok(Some(c));
        }
        let c = self.next().ok_or("a \"]\" is missing")?;
        if let Some(class) = Class::escape(c) {
            set.classes.push(class);
            return Ok(None);
        }
        // In a set, `\b` is a backspace.
        if c == 'b' {
            return Ok(Some('\u{8}'));
        }
        self.character(c).map(Some)
    }
}

/// The pattern with what is between `\Q` and `\E`, which stands for itself,
/// written with a `\` before each sign instead.
fn unquoted(pattern: &str) -> Vec<char> {
    let mut out = Vec::new();
    let mut chars = pattern.chars().peekable();
    let mut quoting = false;
    while let Some(c) = chars.next() {
        let next = chars.peek().copied();
        match (quoting, c, next) {
            (true, '\\', Some('E')) | (false, '\\', Some('Q')) => {
                quoting = !quoting;
                chars.next();
            }
            (true, ..) => {
                if !c.is_alphanumeric() {
                    out.push('\\');
                }
                out.push(c);
            }
            (false, '\\', Some(escaped)) => {
                out.extend(['\\', escaped]);
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

// ---- The program ------------------------------------------------------

#[derive(Debug, Clone)]
enum Step {
    Char(char, bool),
    Any(bool),
    Set(Set, bool),
    At(Place),
    /// Remember this place in a slot.
    Mark(usize),
    /// Fail if no character was taken since the slot was marked: a repeat of
    /// nothing would never end.
    Moved(usize),
    BackRef(usize, bool),
    /// Go on at the first; if that fails, at the second.
    Try(usize, usize),
    Jump(usize),
    /// Go back this many characters (in a lookbehind).
    Back(usize),
    /// Match the steps after this one as far as their `Done`, on their own,
    /// then go on at `next`.
    Inner {
        kind: Inner,
        next: usize,
    },
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Inner {
    Atomic,
    Look { not: bool },
}

/// A regular expression, ready to match.
#[derive(Debug)]
pub struct Regex {
    steps: Vec<Step>,
    groups: usize,
    slots: usize,
}

impl Regex {
    /// Read a pattern. The error says what is wrong with it.
    pub fn new(pattern: &str, ignore_case: bool) -> Result<Regex, String> {
        let mut reader = Reader {
            chars: unquoted(pattern),
            pos: 0,
            groups: 0,
            names: Vec::new(),
            depth: 0,
        };
        let tree = reader.either(Flags {
            ignore_case,
            lines: false,
            dot_all: false,
            spaced: false,
        })?;
        if reader.peek().is_some() {
            return Err("it has a \")\" with no \"(\"".into());
        }
        let mut regex = Regex {
            steps: Vec::new(),
            groups: reader.groups,
            slots: 2 * (reader.groups + 1),
        };
        regex.add(&tree)?;
        regex.steps.push(Step::Done);
        Ok(regex)
    }

    fn push(&mut self, step: Step) -> Result<usize, String> {
        if self.steps.len() >= MOST_PROGRAM {
            return Err("it repeats too much to be matched".into());
        }
        self.steps.push(step);
        Ok(self.steps.len() - 1)
    }

    fn add(&mut self, node: &Node) -> Result<(), String> {
        match node {
            Node::Char(c, fold) => {
                self.push(Step::Char(if *fold { small(*c) } else { *c }, *fold))?;
            }
            Node::Any(all) => {
                self.push(Step::Any(*all))?;
            }
            Node::Set(set, fold) => {
                self.push(Step::Set(set.clone(), *fold))?;
            }
            Node::At(place) => {
                self.push(Step::At(*place))?;
            }
            Node::BackRef(group, fold) => {
                if *group > self.groups {
                    return Err(format!("it has no group {group}"));
                }
                self.push(Step::BackRef(*group, *fold))?;
            }
            Node::Group(number, inner) => {
                self.push(Step::Mark(2 * number))?;
                self.add(inner)?;
                self.push(Step::Mark(2 * number + 1))?;
            }
            Node::Sequence(all) => {
                for node in all {
                    self.add(node)?;
                }
            }
            Node::Either(all) => self.add_choices(all.len(), |regex, i| regex.add(&all[i]))?,
            Node::Atomic(inner) => self.add_inner(Inner::Atomic, |regex| regex.add(inner))?,
            Node::Look { behind, not, inner } => {
                let kind = Inner::Look { not: *not };
                if !behind {
                    return self.add_inner(kind, |regex| regex.add(inner));
                }
                // Each choice may be of its own length.
                let choices = match &**inner {
                    Node::Either(all) => all.as_slice(),
                    one => std::slice::from_ref(one),
                };
                self.add_inner(kind, |regex| {
                    regex.add_choices(choices.len(), |regex, i| {
                        let width = choices[i]
                            .width()
                            .ok_or("what it looks behind for could be of different lengths")?;
                        regex.push(Step::Back(width))?;
                        regex.add(&choices[i])
                    })
                })?;
            }
            Node::Repeat {
                inner,
                least,
                most,
                greed,
            } => {
                if *greed == Greed::Keep {
                    let plain = Node::Repeat {
                        inner: inner.clone(),
                        least: *least,
                        most: *most,
                        greed: Greed::Most,
                    };
                    return self.add_inner(Inner::Atomic, |regex| regex.add(&plain));
                }
                self.add_repeat(inner, *least, *most, *greed == Greed::Least)?;
            }
        }
        Ok(())
    }

    /// Steps that try each of `count` choices in order.
    fn add_choices(
        &mut self,
        count: usize,
        mut add: impl FnMut(&mut Regex, usize) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut ends = Vec::new();
        for i in 0..count {
            if i + 1 == count {
                add(self, i)?;
                break;
            }
            let split = self.push(Step::Try(0, 0))?;
            add(self, i)?;
            ends.push(self.push(Step::Jump(0))?);
            self.steps[split] = Step::Try(split + 1, self.steps.len());
        }
        let end = self.steps.len();
        for jump in ends {
            self.steps[jump] = Step::Jump(end);
        }
        Ok(())
    }

    fn add_inner(
        &mut self,
        kind: Inner,
        add: impl FnOnce(&mut Regex) -> Result<(), String>,
    ) -> Result<(), String> {
        let start = self.push(Step::Done)?;
        add(self)?;
        self.push(Step::Done)?;
        let next = self.steps.len();
        self.steps[start] = Step::Inner { kind, next };
        Ok(())
    }

    fn add_repeat(
        &mut self,
        inner: &Node,
        least: usize,
        most: Option<usize>,
        lazy: bool,
    ) -> Result<(), String> {
        // The first way is tried first: again, or on.
        let choice = |again: usize, on: usize| match lazy {
            false => Step::Try(again, on),
            true => Step::Try(on, again),
        };
        for _ in 0..least {
            let before = self.steps.len();
            self.add(inner)?;
            if self.steps.len() == before {
                break; // Nothing, however often: `(?:){99999999}`.
            }
        }
        match most {
            Some(most) => {
                let mut splits = Vec::new();
                for _ in least..most {
                    splits.push(self.push(Step::Done)?);
                    self.add(inner)?;
                }
                let end = self.steps.len();
                for split in splits {
                    self.steps[split] = choice(split + 1, end);
                }
            }
            None => {
                let slot = self.slots;
                self.slots += 1;
                let split = self.push(Step::Done)?;
                self.push(Step::Mark(slot))?;
                self.add(inner)?;
                self.push(Step::Moved(slot))?;
                self.push(Step::Jump(split))?;
                self.steps[split] = choice(split + 1, self.steps.len());
            }
        }
        Ok(())
    }

    /// The first match in `text` at or after `from`. `Err` when it takes too
    /// long to tell. With `not_start`, the text's beginning isn't a place
    /// `^` matches.
    pub fn find(
        &self,
        text: &[char],
        from: usize,
        not_start: bool,
    ) -> Result<Option<Found>, String> {
        let mut run = Run {
            steps: &self.steps,
            text,
            not_start,
            slots: vec![None; self.slots],
            back: Vec::new(),
            taken: 0,
        };
        // A pattern that starts with a character can only match there.
        let first = match self.steps.first() {
            Some(Step::Char(c, false)) => Some(*c),
            _ => None,
        };
        for start in from..=text.len() {
            if first.is_some_and(|c| text.get(start) != Some(&c)) {
                continue;
            }
            run.slots.fill(None);
            if let Some(end) = run.run(0, start)? {
                run.slots[0] = Some(start);
                run.slots[1] = Some(end);
                let groups = 0..=self.groups;
                let place = |g: usize| Some((run.slots[2 * g]?, run.slots[2 * g + 1]?));
                return Ok(Some(groups.map(place).collect()));
            }
        }
        Ok(None)
    }
}

/// What to do when the way being tried fails, latest first.
enum Back {
    /// Go on at this step and place.
    To(usize, usize),
    /// Put a slot back as it was.
    Slot(usize, Option<usize>),
}

struct Run<'a> {
    steps: &'a [Step],
    text: &'a [char],
    not_start: bool,
    slots: Vec<Option<usize>>,
    back: Vec<Back>,
    taken: usize,
}

impl Run<'_> {
    fn set_slot(&mut self, slot: usize, value: Option<usize>) {
        self.back.push(Back::Slot(slot, self.slots[slot]));
        self.slots[slot] = value;
    }

    /// Run from a step and place to `Done`: the place it ended, or `None`
    /// when every way failed, with the slots as they were. It calls itself
    /// only for a group within a group, so no deeper than the pattern.
    fn run(&mut self, step: usize, pos: usize) -> Result<Option<usize>, String> {
        let base = self.back.len();
        let (mut step, mut pos) = (step, pos);
        loop {
            self.taken += 1;
            if self.taken > MOST_STEPS {
                return Err("it takes too long to match this text".into());
            }
            let steps = self.steps;
            let here = self.text.get(pos).copied();
            let go = match &steps[step] {
                Step::Char(c, fold) => here
                    .is_some_and(|h| h == *c || *fold && small(h) == *c)
                    .then_some((step + 1, pos + 1)),
                Step::Any(all) => here
                    .is_some_and(|h| *all || h != '\n')
                    .then_some((step + 1, pos + 1)),
                Step::Set(set, fold) => here
                    .is_some_and(|h| set.has(h, *fold))
                    .then_some((step + 1, pos + 1)),
                Step::At(place) => self.is_at(*place, pos).then_some((step + 1, pos)),
                Step::Mark(slot) => {
                    self.set_slot(*slot, Some(pos));
                    Some((step + 1, pos))
                }
                Step::Moved(slot) => (self.slots[*slot] != Some(pos)).then_some((step + 1, pos)),
                Step::BackRef(group, fold) => {
                    match (self.slots[2 * group], self.slots[2 * group + 1]) {
                        (Some(a), Some(b)) if a <= b => {
                            let text = self.text;
                            let same = text.get(pos..pos + b - a).is_some_and(|there| {
                                there
                                    .iter()
                                    .zip(&text[a..b])
                                    .all(|(x, y)| x == y || *fold && small(*x) == small(*y))
                            });
                            same.then_some((step + 1, pos + b - a))
                        }
                        // A group that took no part can't be found again.
                        _ => None,
                    }
                }
                Step::Try(first, second) => {
                    self.back.push(Back::To(*second, pos));
                    Some((*first, pos))
                }
                Step::Jump(to) => Some((*to, pos)),
                Step::Back(count) => pos.checked_sub(*count).map(|pos| (step + 1, pos)),
                Step::Inner { kind, next } => {
                    let before = self.slots.clone();
                    let end = self.run(step + 1, pos)?;
                    match (kind, end) {
                        (Inner::Look { not: true }, Some(_)) => {
                            self.slots = before;
                            None
                        }
                        (Inner::Look { not: true }, None) => Some((*next, pos)),
                        (_, None) => None,
                        (kind, Some(end)) => {
                            // Its groups stay, until this way fails.
                            for (slot, old) in before.into_iter().enumerate() {
                                if self.slots[slot] != old {
                                    self.back.push(Back::Slot(slot, old));
                                }
                            }
                            let atomic = *kind == Inner::Atomic;
                            Some((*next, if atomic { end } else { pos }))
                        }
                    }
                }
                Step::Done => {
                    self.back.truncate(base);
                    return Ok(Some(pos));
                }
            };
            if let Some(next) = go {
                (step, pos) = next;
                continue;
            }
            loop {
                if self.back.len() == base {
                    return Ok(None);
                }
                match self.back.pop() {
                    Some(Back::Slot(slot, old)) => self.slots[slot] = old,
                    Some(Back::To(to, at)) => {
                        (step, pos) = (to, at);
                        break;
                    }
                    None => return Ok(None),
                }
            }
        }
    }

    fn is_at(&self, place: Place, pos: usize) -> bool {
        let text = self.text;
        let word = |at: Option<usize>| {
            at.and_then(|at| text.get(at))
                .is_some_and(|c| Class::Word.has(*c))
        };
        let edge = word(pos.checked_sub(1)) != word(Some(pos));
        match place {
            Place::Start => pos == 0 && !self.not_start,
            Place::LineStart => pos == 0 && !self.not_start || pos > 0 && text[pos - 1] == '\n',
            Place::End => pos == text.len() || pos + 1 == text.len() && text[pos] == '\n',
            Place::LineEnd => pos == text.len() || text[pos] == '\n',
            Place::VeryEnd => pos == text.len(),
            Place::WordEdge => edge,
            Place::NotWordEdge => !edge,
        }
    }
}

/// `replaceText` (REX-3): each match becomes `with`, as it stands: OpenXTalk
/// gives `\1` and `&` no meaning. Also as there (observed in OXT-Beyond
/// 9.7.1, 2026-12-25), the search after a match sees only the text after it,
/// except that `^` doesn't match there, and a match of nothing ends it.
pub fn replace(regex: &Regex, text: &str, with: &str) -> Result<String, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut rest = chars.as_slice();
    while let Some(found) = regex.find(rest, 0, rest.len() < chars.len())? {
        let Some((start, end)) = found[0].filter(|(a, b)| a < b) else {
            break;
        };
        out.extend(&rest[..start]);
        out.push_str(with);
        rest = &rest[end..];
    }
    out.extend(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The groups found, joined by `|`, a missing one as `-`; "no" for none.
    fn try_it(pattern: &str, text: &str) -> String {
        let chars: Vec<char> = text.chars().collect();
        let regex = match Regex::new(pattern, false) {
            Ok(regex) => regex,
            Err(e) => return format!("bad: {e}"),
        };
        match regex.find(&chars, 0, false) {
            Err(e) => format!("bad: {e}"),
            Ok(None) => "no".into(),
            Ok(Some(found)) => {
                let text = |g: &Option<(usize, usize)>| match g {
                    Some((a, b)) => chars[*a..*b].iter().collect(),
                    None => "-".to_string(),
                };
                found.iter().map(text).collect::<Vec<_>>().join("|")
            }
        }
    }

    #[test]
    fn patterns_match_as_perls_do() {
        // REX-1
        for (pattern, text, want) in [
            ("b", "abc", "b"),
            ("a.c", "a\nc abc", "abc"),
            ("(?s)a.c", "a\nc", "a\nc"),
            ("^b", "a\nb", "no"),
            ("(?m)^b$", "a\nb\nc", "b"),
            ("a$", "a\n", "a"),
            ("a\\z", "a\n", "no"),
            ("(a) (x)?(b)", "a b.c", "a b|a|-|b"),
            ("a|ab", "ab", "a"),
            ("(?:a|ab)c", "abc", "abc"),
            ("a*?b", "aab", "aab"),
            ("a{2}", "aaa", "aa"),
            ("a{2,}", "aaaa", "aaaa"),
            ("a{1,2}?", "aaa", "a"),
            ("a{x", "a{x", "a{x"),
            ("<.+?>", "<a><b>", "<a>"),
            ("a++a", "aaa", "no"),
            ("(?>a|ab)c", "abc", "no"),
            ("(.)\\1", "abccd", "cc|c"),
            ("(?i)(a)\\1", "xAa", "Aa|A"),
            ("(?i)[a-c]+", "xABC", "ABC"),
            ("(?i:A)b", "ab aB", "ab"),
            ("foo(?=bar)", "food foobar", "foo"),
            ("foo(?!bar)", "foobar food", "foo"),
            ("(?<=a|bc)d", "xd bcd", "d"),
            ("(?<!a)b", "ab b", "b"),
            ("(?<y>\\d{4})-\\k<y>", "2025-2025", "2025-2025|2025"),
            ("\\bcat\\b", "concat cat", "cat"),
            ("[^\\d\\s]+", "12 ab3", "ab"),
            ("[[:upper:]_-]+", "ab-C_d", "-C_"),
            ("[]a]+", "x]a", "]a"),
            ("\\x41\\x{e9}", "A\u{e9}", "A\u{e9}"),
            ("\\Qa.b\\E+", "a.bb", "a.bb"),
            ("(?x) a b # both\n c", "abc", "abc"),
            ("^\\w$", "\u{e9}", "\u{e9}"),
            ("(a*)*", "aab", "aa|aa"),
            ("(a*)+b", "aab", "aab|aa"),
            ("(?:)*x", "x", "x"),
            ("", "abc", ""),
            ("(a|(b))+", "ba", "ba|a|b"),
            ("(", "a", "bad: a \")\" is missing"),
            (")", "a", "bad: it has a \")\" with no \"(\""),
            ("*", "a", "bad: there is nothing for its \"*\" to repeat"),
            ("[a", "a", "bad: a \"]\" is missing"),
            ("\\2", "a", "bad: it has no group 2"),
            (
                "(?<=a+)b",
                "ab",
                "bad: what it looks behind for could be of different lengths",
            ),
        ] {
            assert_eq!(try_it(pattern, text), want, "{pattern} in {text:?}");
        }
    }

    #[test]
    fn hard_patterns_stop_instead_of_hanging() {
        // REX-1: too many ways to try, too large, too deep.
        let text = "a".repeat(40);
        assert!(try_it("(a+)+$", &format!("{text}b")).starts_with("bad: it takes too long"));
        assert!(try_it("a{9999}{9999}", "a").starts_with("bad: it repeats too much"));
        assert!(try_it(&"(".repeat(5000), "a").starts_with("bad: its groups"));
        // A long text needs no deep calls.
        let long = "ab".repeat(200_000);
        assert_eq!(try_it("(?:a|b)*", &long), long);
    }

    #[test]
    fn replacing_follows_openxtalk() {
        // REX-3, as observed in OXT-Beyond 9.7.1, 2026-12-25.
        let go = |text, pattern, with| {
            replace(&Regex::new(pattern, false).unwrap(), text, with).unwrap()
        };
        assert_eq!(go("aaXbb", "[ab]+", "<&>"), "<&>X<&>");
        assert_eq!(go("foo bar", "(\\w+) (\\w+)", "\\2 \\1"), "\\2 \\1");
        assert_eq!(go("axb", "x*", "-"), "axb");
        assert_eq!(go("aaa", "^a", "x"), "xaa");
        assert_eq!(go("abab", "\\bab", "-"), "--");
        assert_eq!(go("a1b22", "\\d+", ""), "ab");
    }
}
