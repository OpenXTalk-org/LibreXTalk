//! Completing words and inserting snippets where scripts are typed (IDE-9).
//!
//! What is offered, best first: snippets, the words of the script being
//! typed, words from other text the field is given (the other open scripts,
//! the handlers its object can call), and the language's own words. As in
//! the Pulsar editor, the letters typed need only be in a word in order:
//! `bgc` finds `backgroundColor`.
//!
//! Nothing here runs a script or changes anything.

use crate::error::XtError;
use crate::script_colors::{self, WordKind};
use std::collections::HashMap;

/// The language's words, from the dictionary: a line for each kind, its
/// name and its words. A test keeps it in step (DIC-5).
pub const LANGUAGE_WORDS: &str = include_str!("completion-words.txt");

/// The snippets libreXTalk starts with.
pub const STANDARD_SNIPPETS: &str = include_str!("snippets.txt");

/// The most choices offered at once.
const MOST: usize = 40;

/// Something that can be put in the script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    /// What is shown: the word, or a snippet's name.
    pub label: String,
    /// `snippet`, or the kind of word.
    pub kind: String,
    /// A snippet's description, or empty.
    pub note: String,
    /// The text that replaces what was typed.
    pub insert: String,
    /// A snippet's stops, in the order Tab visits them.
    pub stops: Vec<Stop>,
}

/// Where Tab goes in a snippet: its number, and its place in the inserted
/// text, in characters. Stops with one number are filled in together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stop {
    pub number: usize,
    pub start: usize,
    pub len: usize,
}

/// What to offer, and where the word being typed starts, in characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub from: usize,
    pub choices: Vec<Choice>,
}

/// What can complete the word before the caret. Nothing inside a comment or
/// a string, or before two letters are typed.
pub fn offer(script: &str, caret: usize, others: &str, snippets: &[Snippet]) -> Offer {
    let chars: Vec<char> = script.chars().collect();
    let caret = caret.min(chars.len());
    let in_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut from = caret;
    while from > 0 && in_word(chars[from - 1]) {
        from -= 1;
    }
    let none = Offer {
        from,
        choices: Vec::new(),
    };
    // In the middle of a word, the rest of it is there already.
    let inside = chars.get(caret).is_some_and(|c| in_word(*c));
    if caret - from < 2 || chars[from].is_numeric() || inside {
        return none;
    }
    let typed: String = chars[from..caret].iter().collect();
    let pieces = script_colors::words(script);
    let quiet = pieces.iter().any(|p| {
        matches!(p.kind, WordKind::Comment | WordKind::Str)
            && p.start < caret
            && caret <= p.start + p.len
            // Right after a closing quote is outside the string.
            && !(p.kind == WordKind::Str && caret == p.start + p.len && chars[caret - 1] == '"')
    });
    if quiet {
        return none;
    }
    let wanted = wanted_kinds(&chars[..from]);

    // Each choice with how well it fits; the lowest is the best.
    let mut found: Vec<((u8, u8, u8, usize), Choice)> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut add = |source: u8, near: usize, word: &str, kind: &str| {
        let Some(fit) = fit(&typed, word) else {
            return;
        };
        let rank = (fit, u8::from(!wanted.contains(&kind)), source, near);
        let lower = word.to_lowercase();
        if let Some(&i) = seen.get(&lower) {
            if rank < found[i].0 {
                found[i].0 = rank;
            }
            return;
        }
        seen.insert(lower, found.len());
        let choice = Choice {
            label: word.to_string(),
            kind: kind.to_string(),
            note: String::new(),
            insert: word.to_string(),
            stops: Vec::new(),
        };
        found.push((rank, choice));
    };
    let named = |kind: WordKind| match kind {
        WordKind::Message => "handler",
        other => other.name(),
    };
    let is_word = |kind: WordKind| {
        !matches!(
            kind,
            WordKind::Comment | WordKind::Str | WordKind::Number | WordKind::Keyword
        )
    };
    for p in pieces.iter().filter(|p| is_word(p.kind)) {
        // The word being typed isn't its own completion.
        if p.start == from {
            continue;
        }
        let word: String = chars[p.start..p.start + p.len].iter().collect();
        add(1, p.start.abs_diff(from), &word, named(p.kind));
    }
    let other_chars: Vec<char> = others.chars().collect();
    for p in script_colors::words(others)
        .iter()
        .filter(|p| is_word(p.kind))
    {
        let word: String = other_chars[p.start..p.start + p.len].iter().collect();
        add(2, 0, &word, named(p.kind));
    }
    for line in LANGUAGE_WORDS.lines() {
        let mut words = line.split_whitespace();
        let kind = words.next().unwrap_or_default();
        for word in words {
            add(3, word.len(), word, kind);
        }
    }
    // A word typed to its end needs no completing; only longer words that
    // start with it are still of use.
    if seen.contains_key(&typed.to_lowercase()) {
        found.retain(|(rank, c)| rank.0 <= 2 && !c.label.eq_ignore_ascii_case(&typed));
    }
    let indent = indent_before(&chars, from);
    for snippet in snippets {
        if let Some(fit) = fit(&typed, &snippet.name) {
            let whole = snippet.name.eq_ignore_ascii_case(&typed);
            // First where a statement starts; elsewhere, after the words
            // that can be there.
            let here = wanted.contains(&"snippet");
            let rank = (if whole && here { 0 } else { fit }, u8::from(!here), 0, 0);
            found.push((rank, snippet.choice(&indent)));
        }
    }
    found.sort_by(|a, b| {
        let name = |c: &Choice| c.label.to_lowercase();
        (a.0, name(&a.1)).cmp(&(b.0, name(&b.1)))
    });
    Offer {
        from,
        choices: found.into_iter().take(MOST).map(|(_, c)| c).collect(),
    }
}

/// The kinds of word that can come after what is before the caret: after
/// `the`, a property or a function; where a statement starts, a command.
fn wanted_kinds(before: &[char]) -> &'static [&'static str] {
    let line: String = before
        .iter()
        .rev()
        .take_while(|c| **c != '\n')
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let last = line.split_whitespace().last().unwrap_or("").to_lowercase();
    match last.as_str() {
        "" | "then" | "else" => &["command", "keyword", "control", "handler", "snippet"],
        "the" | "set" | "long" | "short" | "effective" => &["property", "function"],
        "on" | "end" | "pass" | "send" => &["message", "handler"],
        _ => &["variable", "function", "constant", "object", "chunk"],
    }
}

/// How well what was typed fits a word, lowest best: it starts the word (in
/// the same capitals, or not), it is the starts of the word's parts (`bgc`
/// for `backGroundColor`), or its letters are in the word in order. The
/// first letter must match, or too much would.
fn fit(typed: &str, word: &str) -> Option<u8> {
    if word.starts_with(typed) {
        return Some(1);
    }
    let lower = |c: char| c.to_lowercase().next().unwrap_or(c);
    let typed: Vec<char> = typed.chars().map(lower).collect();
    let word: Vec<char> = word.chars().collect();
    let same: Vec<char> = word.iter().copied().map(lower).collect();
    if same.starts_with(&typed) {
        return Some(2);
    }
    if same.first() != typed.first() {
        return None;
    }
    let mut parts = word
        .iter()
        .enumerate()
        .filter(|(i, c)| *i == 0 || c.is_uppercase())
        .map(|(i, _)| same[i]);
    if typed.iter().all(|t| parts.by_ref().any(|p| p == *t)) {
        return Some(3);
    }
    let mut letters = same.iter();
    typed.iter().all(|t| letters.any(|l| l == t)).then_some(4)
}

/// The spaces and tabs that start the line at `at`.
fn indent_before(chars: &[char], at: usize) -> String {
    let start = chars[..at]
        .iter()
        .rposition(|c| *c == '\n')
        .map_or(0, |i| i + 1);
    chars[start..at]
        .iter()
        .take_while(|c| c.is_whitespace())
        .collect()
}

/// A snippet, as written in a snippets file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snippet {
    pub name: String,
    pub note: String,
    /// The kinds of object it is for; none for every kind.
    pub kinds: Vec<String>,
    pub body: String,
}

/// Read snippets from plain text:
///
/// ```text
/// snippet rep, Repeat with a counter
/// repeat with ${1:i} = 1 to ${2:10}
///   $0
/// end repeat
/// end snippet
/// ```
///
/// The first line has the snippet's name, what it is, and, if it is only
/// for some objects, their kinds (`button field`). Of two with one name the
/// first counts, so a person's own, given first, take the place of the
/// IDE's. Lines between snippets are blank or `--` comments.
pub fn parse_snippets(text: &str) -> Result<Vec<Snippet>, XtError> {
    let mut all: Vec<Snippet> = Vec::new();
    let mut open: Option<(usize, Snippet)> = None;
    let wrong = |n: usize, what: &str| XtError::new(format!("Line {n} of the snippets: {what}"));
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        let trimmed = line.trim();
        if let Some((_, snippet)) = &mut open {
            if trimmed.eq_ignore_ascii_case("end snippet") {
                snippet.body.pop(); // the last return
                let done = open.take().map(|(_, s)| s);
                all.extend(done.filter(|s| !all.iter().any(|a| same_snippet(a, s))));
            } else {
                snippet.body.push_str(line);
                snippet.body.push('\n');
            }
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with("--") {
            continue;
        }
        let head = trimmed
            .split_once(char::is_whitespace)
            .filter(|(word, _)| word.eq_ignore_ascii_case("snippet"))
            .map(|(_, rest)| rest)
            .ok_or_else(|| wrong(n, "expected `snippet <name>, <what it is>`"))?;
        let mut items = head.split(',').map(str::trim);
        let name = items.next().unwrap_or_default().to_string();
        if name.is_empty() || name.contains(char::is_whitespace) {
            return Err(wrong(n, "a snippet's name is one word"));
        }
        let snippet = Snippet {
            name,
            note: items.next().unwrap_or_default().to_string(),
            kinds: items
                .next()
                .unwrap_or_default()
                .split_whitespace()
                .map(str::to_lowercase)
                .collect(),
            body: String::new(),
        };
        open = Some((n, snippet));
    }
    match open {
        Some((n, s)) => Err(wrong(
            n,
            &format!("the snippet \"{}\" has no `end snippet`", s.name),
        )),
        None => Ok(all),
    }
}

fn same_snippet(a: &Snippet, b: &Snippet) -> bool {
    a.name.eq_ignore_ascii_case(&b.name)
}

/// The snippets for an object's kind: those for every kind, and its own.
pub fn snippets_for(text: &str, kind: &str) -> Vec<Snippet> {
    let mut all = parse_snippets(text).unwrap_or_default();
    let kind = kind.to_lowercase();
    all.retain(|s| s.kinds.is_empty() || s.kinds.contains(&kind));
    all
}

/// The snippet with a name, as it goes in at `caret` of a script.
pub fn snippet_named(
    script: &str,
    caret: usize,
    snippets: &[Snippet],
    name: &str,
) -> Option<Choice> {
    let chars: Vec<char> = script.chars().collect();
    let indent = indent_before(&chars, caret.min(chars.len()));
    let found = snippets
        .iter()
        .find(|s| s.name.eq_ignore_ascii_case(name))?;
    Some(found.choice(&indent))
}

impl Snippet {
    /// Its text and stops. `$1` is a stop, `${1:text}` one that starts with
    /// text, which typing replaces; `$0` is where the caret ends up, the
    /// end of the snippet if it has none; `\$` is a dollar sign.
    fn choice(&self, indent: &str) -> Choice {
        let body: Vec<char> = self.body.chars().collect();
        // A stop with no text of its own starts with the text of another
        // with its number: `end $1` after `on ${1:name}`.
        let mut texts: HashMap<usize, Vec<char>> = HashMap::new();
        for i in (0..body.len()).filter(|i| body[*i] == '$') {
            if let Some((number, text, _)) = stop_at(&body, i) {
                if !text.is_empty() {
                    texts.entry(number).or_insert(text);
                }
            }
        }
        let mut out: Vec<char> = Vec::new();
        let mut stops: Vec<Stop> = Vec::new();
        let mut i = 0;
        while i < body.len() {
            let c = body[i];
            if c == '\\' && body.get(i + 1) == Some(&'$') {
                out.push('$');
                i += 2;
                continue;
            }
            if c == '$' {
                if let Some((number, mut text, next)) = stop_at(&body, i) {
                    if text.is_empty() {
                        text = texts.get(&number).cloned().unwrap_or_default();
                    }
                    stops.push(Stop {
                        number,
                        start: out.len(),
                        len: text.len(),
                    });
                    out.extend(text);
                    i = next;
                    continue;
                }
            }
            out.push(c);
            if c == '\n' {
                out.extend(indent.chars());
            }
            i += 1;
        }
        if !stops.iter().any(|s| s.number == 0) {
            stops.push(Stop {
                number: 0,
                start: out.len(),
                len: 0,
            });
        }
        // The first with a number is the one typed in; the others follow it.
        stops.sort_by_key(|s| (s.number == 0, s.number, s.start));
        Choice {
            label: self.name.clone(),
            kind: "snippet".to_string(),
            note: self.note.clone(),
            insert: out.into_iter().collect(),
            stops,
        }
    }
}

/// The stop at a `$`: its number, its text, and what follows it.
fn stop_at(body: &[char], at: usize) -> Option<(usize, Vec<char>, usize)> {
    let braced = body.get(at + 1) == Some(&'{');
    let digits = at + 1 + usize::from(braced);
    let mut end = digits;
    while body.get(end).is_some_and(char::is_ascii_digit) {
        end += 1;
    }
    let number: String = body[digits..end].iter().collect();
    let number = number.parse().ok()?;
    if !braced {
        return Some((number, Vec::new(), end));
    }
    let close = end + body[end..].iter().position(|c| *c == '}')?;
    let text = match body[end] {
        ':' => body[end + 1..close].to_vec(),
        '}' => Vec::new(),
        _ => return None,
    };
    Some((number, text, close + 1))
}
