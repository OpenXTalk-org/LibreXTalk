//! Coloring scripts where they are edited (IDE-8).
//!
//! Two parts. `words` says what each piece of a script is, with the lexer
//! the engine itself reads scripts with, so the colors show what the engine
//! will see. `ColorSet` is a set of colors for those kinds, in light and in
//! dark, read from plain text so people can write and share their own.
//!
//! Colors are only for drawing: the field's text and styles don't change.

use crate::error::XtError;
use crate::lexer::{self, Token, TokenKind};

/// What a piece of a script is. `KINDS` has their names in a color set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordKind {
    Keyword,
    Command,
    Function,
    Property,
    Message,
    Object,
    Constant,
    Variable,
    Str,
    Number,
    Comment,
}

/// Every kind with its name, in the order a color set lists them.
pub const KINDS: [(WordKind, &str); 11] = [
    (WordKind::Keyword, "keyword"),
    (WordKind::Command, "command"),
    (WordKind::Function, "function"),
    (WordKind::Property, "property"),
    (WordKind::Message, "message"),
    (WordKind::Object, "object"),
    (WordKind::Constant, "constant"),
    (WordKind::Variable, "variable"),
    (WordKind::Str, "string"),
    (WordKind::Number, "number"),
    (WordKind::Comment, "comment"),
];

impl WordKind {
    pub fn name(self) -> &'static str {
        KINDS
            .iter()
            .find(|(k, _)| *k == self)
            .map_or("", |(_, name)| name)
    }
}

/// A piece of a script: where it starts and how long it is, in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub start: usize,
    pub len: usize,
    pub kind: WordKind,
}

/// The words of control structures and declarations, and the operators that
/// are words.
const KEYWORDS: &[&str] = &[
    "on", "function", "command", "getprop", "setprop", "private", "end", "if", "then", "else",
    "repeat", "while", "until", "forever", "each", "exit", "next", "pass", "return", "switch",
    "case", "default", "break", "try", "catch", "finally", "throw", "local", "global", "constant",
    "and", "or", "not", "is", "contains", "div", "mod", "among",
];

/// Small words that join others. They have no color, so the rest stands out.
const JOINING: &[&str] = &[
    "the",
    "a",
    "an",
    "of",
    "to",
    "into",
    "before",
    "after",
    "in",
    "with",
    "without",
    "from",
    "by",
    "as",
    "at",
    "for",
    "down",
    "up",
    "using",
    "within",
    "long",
    "short",
    "abbreviated",
    "abbrev",
    "abbr",
    "effective",
    "there",
    "no",
];

/// Objects and chunks.
const OBJECTS: &[&str] = &[
    "stack",
    "stacks",
    "card",
    "cards",
    "cd",
    "cds",
    "background",
    "backgrounds",
    "bkgnd",
    "bg",
    "group",
    "groups",
    "grp",
    "button",
    "buttons",
    "btn",
    "btns",
    "field",
    "fields",
    "fld",
    "flds",
    "graphic",
    "graphics",
    "grc",
    "image",
    "images",
    "img",
    "scrollbar",
    "scrollbars",
    "player",
    "players",
    "browser",
    "control",
    "controls",
    "part",
    "parts",
    "window",
    "menu",
    "menuitem",
    "url",
    "me",
    "target",
    "it",
    "char",
    "chars",
    "character",
    "characters",
    "word",
    "words",
    "item",
    "items",
    "line",
    "lines",
    "token",
    "tokens",
    "byte",
    "bytes",
    "paragraph",
    "paragraphs",
    "sentence",
    "sentences",
    "first",
    "last",
    "middle",
    "any",
];

/// What an `end`, `exit`, or `next` can name besides a handler.
const STRUCTURES: &[&str] = &["if", "repeat", "switch", "try", "part", "to"];

fn one_of(list: &[&str], word: &str) -> bool {
    list.contains(&word)
}

/// What each piece of a script is. A script being typed is often not yet
/// right, so nothing here is an error: a string with no closing quote runs
/// to the end of its line, and a character that means nothing is left out.
pub fn words(script: &str) -> Vec<Piece> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut comments: Vec<Piece> = Vec::new();
    let mut strings: Vec<Piece> = Vec::new();
    // Where each line starts, in characters.
    let mut starts = Vec::new();
    let mut at = 0;
    let mut block = None;
    for (n, text) in script.split('\n').enumerate() {
        let mut chars: Vec<char> = text.chars().collect();
        starts.push(at);
        let first = tokens.len();
        let continued = loop {
            match lexer::lex_line(&chars, n, &mut tokens, &mut block) {
                Ok(continued) => break continued,
                Err(e) => {
                    // Read the rest of the line as if what was wrong, and
                    // all before it, were blank.
                    let col = e.col.unwrap_or(0).min(chars.len().saturating_sub(1));
                    let quote = chars.get(col) == Some(&'"');
                    if quote {
                        strings.push(Piece {
                            start: at + col,
                            len: chars.len() - col,
                            kind: WordKind::Str,
                        });
                    }
                    let blank = if quote { chars.len() } else { col + 1 };
                    for c in chars.iter_mut().take(blank) {
                        *c = ' ';
                    }
                    if blank == 0 {
                        break false;
                    }
                }
            }
        };
        comments.extend(comments_in(&chars, &tokens[first..], at));
        if !continued {
            tokens.push(Token {
                kind: TokenKind::Newline,
                line: n,
                col: chars.len(),
                len: 0,
            });
        }
        at += chars.len() + 1;
    }
    let mut pieces: Vec<Piece> = tokens
        .iter()
        .enumerate()
        .filter_map(|(i, token)| {
            Some(Piece {
                start: starts[token.line] + token.col,
                len: token.len,
                kind: kind_of(&tokens, i)?,
            })
        })
        .chain(comments)
        .chain(strings)
        .collect();
    pieces.sort_by_key(|p| p.start);
    pieces
}

/// The comments on a line: the lexer makes no token for one, so whatever
/// lies between the tokens, and is neither space nor the mark that carries a
/// line on, is a comment.
fn comments_in(chars: &[char], tokens: &[Token], line_at: usize) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut from = 0;
    let ends = tokens.iter().map(|t| (t.col, t.col + t.len));
    for (gap_end, next) in ends.chain([(chars.len(), chars.len())]) {
        let marks = |c: char| c.is_whitespace() || c == '\\' || c == '¬';
        let mut a = from.min(gap_end);
        let mut b = gap_end;
        while a < b && marks(chars[a]) {
            a += 1;
        }
        while a < b && chars[b - 1].is_whitespace() {
            b -= 1;
        }
        if a < b {
            out.push(Piece {
                start: line_at + a,
                len: b - a,
                kind: WordKind::Comment,
            });
        }
        from = next;
    }
    out
}

fn kind_of(tokens: &[Token], i: usize) -> Option<WordKind> {
    let word = match &tokens[i].kind {
        TokenKind::Number(_) => return Some(WordKind::Number),
        TokenKind::Str(_) => return Some(WordKind::Str),
        TokenKind::Word(w) => w.to_lowercase(),
        _ => return None,
    };
    let word = word.as_str();
    let word_at = |j: Option<usize>| match j.and_then(|j| tokens.get(j)).map(|t| &t.kind) {
        Some(TokenKind::Word(w)) => w.to_lowercase(),
        _ => String::new(),
    };
    let before = word_at(i.checked_sub(1));
    let after = word_at(Some(i + 1));
    // A command can start here: a new statement, or after then and else.
    let starts = i == 0
        || tokens[i - 1].kind == TokenKind::Newline
        || matches!(before.as_str(), "then" | "else");
    // The name a handler is declared, ended, left, or passed by.
    let names_handler = match before.as_str() {
        "on" | "function" | "command" | "getprop" | "setprop" | "pass" => true,
        "end" | "exit" => !one_of(STRUCTURES, word),
        _ => false,
    };
    if names_handler {
        return Some(WordKind::Message);
    }
    let called = matches!(tokens.get(i + 1), Some(t) if t.kind == TokenKind::Op("(".into()));
    if starts && !one_of(KEYWORDS, word) {
        return Some(if one_of(crate::parser::COMMAND_NAMES, word) {
            WordKind::Command
        } else {
            // A handler called by name.
            WordKind::Message
        });
    }
    // `the number of`, `the width of me`, `set itemDelimiter to`.
    let read = matches!(
        before.as_str(),
        "the" | "set" | "long" | "short" | "abbreviated" | "abbrev" | "abbr" | "effective"
    );
    let function = crate::builtins::is_builtin(word)
        || one_of(crate::parser::CALL_FORMS, word)
        || one_of(crate::names::engine_functions(), word);
    if read && !one_of(JOINING, word) && !matches!(word, "target" | "first" | "last") {
        return Some(if function {
            WordKind::Function
        } else {
            WordKind::Property
        });
    }
    if one_of(KEYWORDS, word) {
        return Some(WordKind::Keyword);
    }
    if one_of(JOINING, word) {
        return None;
    }
    if one_of(OBJECTS, word) {
        return Some(WordKind::Object);
    }
    if called {
        return Some(WordKind::Function);
    }
    if after == "of" && (function || crate::parser::known_property_or_function(word)) {
        return Some(if function {
            WordKind::Function
        } else {
            WordKind::Property
        });
    }
    if crate::interp::is_constant(word) {
        return Some(WordKind::Constant);
    }
    Some(WordKind::Variable)
}

/// The colors libreXTalk starts with, as a color set's text.
pub const STANDARD: &str = include_str!("script-colors.txt");

/// A color for each kind, in `KINDS` order: in light and in dark, as
/// #RRGGBB, or empty for the field's own color.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorSet([[String; 2]; KINDS.len()]);

impl ColorSet {
    /// Read a color set's text. Kinds it leaves out are the standard ones'.
    pub fn parse(text: &str) -> Result<Self, XtError> {
        let mut set = ColorSet(Default::default());
        set.read(STANDARD)?;
        set.read(text)?;
        Ok(set)
    }

    fn read(&mut self, text: &str) -> Result<(), XtError> {
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with("--") {
                continue;
            }
            let mut items = line.split(',').map(str::trim);
            let kind = items.next().unwrap_or_default().to_lowercase();
            if kind == "name" {
                continue;
            }
            let wrong =
                |what: String| XtError::new(format!("Line {} of the color set: {what}", n + 1));
            let Some(i) = KINDS.iter().position(|(_, name)| *name == kind) else {
                let names: Vec<&str> = KINDS.iter().map(|(_, name)| *name).collect();
                return Err(wrong(format!(
                    "\"{kind}\" isn't a kind of word; the kinds are {}",
                    names.join(", ")
                )));
            };
            let color = |text: &str| -> Result<String, XtError> {
                if text.eq_ignore_ascii_case("none") {
                    return Ok(String::new());
                }
                match crate::color::parse(text) {
                    Ok(Some(c)) => Ok(c.to_hex()),
                    _ => Err(wrong(format!("\"{text}\" isn't a color"))),
                }
            };
            let light = color(items.next().unwrap_or_default())?;
            let dark = match items.next() {
                Some(text) if !text.is_empty() => color(text)?,
                _ => light.clone(),
            };
            self.0[i] = [light, dark];
        }
        Ok(())
    }

    /// Each kind's name and its color, in light or dark.
    pub fn colors(&self, dark: bool) -> impl Iterator<Item = (&'static str, &str)> {
        KINDS
            .iter()
            .zip(&self.0)
            .map(move |((_, name), pair)| (*name, pair[usize::from(dark)].as_str()))
    }
}
