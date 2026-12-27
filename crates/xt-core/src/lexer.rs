//! Turns script text into tokens.
//!
//! There are no keyword tokens. Every identifier is a `Word`, because xTalk
//! has no reserved words (spec LEX-4). The parser decides what a word means.
//! Each line ends with a `Newline` token, because a newline ends a statement
//! (spec LEX-8), unless the line ends with the continuation character `¬`.
//! A semicolon outside a string or comment also ends a statement.

use crate::error::XtError;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    /// A number as written, such as `3.10`. Values are strings (spec VAL-1),
    /// so the original text is kept.
    Number(String),
    /// A string literal without its quotes.
    Str(String),
    /// An identifier in its original spelling.
    Word(String),
    /// A symbol: + - * / & && ( ) , = < > <= >= <>
    Op(String),
    Newline,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    /// Line, counting from 0.
    pub line: usize,
    /// Column of the first character, counting from 0.
    pub col: usize,
    /// Length in characters. Used to tell `foo(1)` from `foo (1)`.
    pub len: usize,
}

pub fn lex(src: &str) -> Result<Vec<Token>, XtError> {
    let mut tokens = Vec::new();
    // Inside a `/* ... */` comment, which may span lines (LEX-9)? Holds
    // the line it began on.
    let mut block: Option<usize> = None;
    for (line_no, text) in src.lines().enumerate() {
        let chars: Vec<char> = text.chars().collect();
        let continued = lex_line(&chars, line_no, &mut tokens, &mut block)?;
        if !continued {
            tokens.push(Token {
                kind: TokenKind::Newline,
                line: line_no,
                col: chars.len(),
                len: 0,
            });
        }
    }
    if let Some(start) = block {
        // Unfinished: the prompt asks for more lines.
        return Err(XtError::incomplete(
            start,
            "This comment is missing its closing */",
        ));
    }
    Ok(tokens)
}

fn push(tokens: &mut Vec<Token>, kind: TokenKind, line: usize, start: usize, end: usize) {
    tokens.push(Token {
        kind,
        line,
        col: start,
        len: end - start,
    });
}

fn two_char_op(c: char, next: Option<char>) -> Option<&'static str> {
    match (c, next) {
        ('&', Some('&')) => Some("&&"),
        ('<', Some('=')) => Some("<="),
        ('>', Some('=')) => Some(">="),
        ('<', Some('>')) => Some("<>"),
        _ => None,
    }
}

/// Lex one line. Returns true if the line continues on the next one.
pub(crate) fn lex_line(
    chars: &[char],
    line: usize,
    tokens: &mut Vec<Token>,
    block: &mut Option<usize>,
) -> Result<bool, XtError> {
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        let next = chars.get(i + 1).copied();

        if block.is_some() {
            // Inside a block comment: skip to its `*/`, if this line has it.
            if c == '*' && next == Some('/') {
                *block = None;
                i += 2;
            } else {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            // `/* ... */` is a comment, here or across lines (LEX-9).
            *block = Some(line);
            i += 2;
        } else if c.is_whitespace() {
            i += 1;
        } else if c == '¬' {
            return Ok(true);
        } else if c == '\\' && rest_is_blank_or_comment(&chars[i + 1..]) {
            // A backslash ending a line continues it too, as in LiveCode and
            // OpenXTalk (LEX-10).
            return Ok(true);
        } else if (c == '-' && next == Some('-'))
            || (c == '#' && !(play_statement(tokens) && glued_to_word(tokens, line, start)))
            || (c == '/' && next == Some('/'))
        {
            // `//` too, equivalent to `--`, as historical LiveCode scripts
            // use it (LEX-11, maintainer 2026-11-29); `--` stays the
            // canonical form, as in HyperCard.
            // A comment runs to the end of the line (spec LEX-7).
            break;
        } else if c.is_ascii_digit() || (c == '.' && next.is_some_and(|d| d.is_ascii_digit())) {
            let mut seen_dot = false;
            let hex = c == '0'
                && matches!(next, Some('x' | 'X'))
                && chars.get(i + 2).is_some_and(|d| d.is_ascii_hexdigit());
            if hex {
                // `0x1F` (VAL-16): hexadecimal, as in LiveCode.
                i += 2;
                while i < chars.len() && chars[i].is_ascii_hexdigit() {
                    i += 1;
                }
            }
            while !hex
                && i < chars.len()
                && (chars[i].is_ascii_digit() || (chars[i] == '.' && !seen_dot))
            {
                if chars[i] == '.' {
                    seen_dot = true;
                }
                i += 1;
            }
            // `1e3`, `2.5E-4` (VAL-16): an exponent, only when digits follow,
            // so a word that starts with `e` after a number stays a word.
            if !hex && matches!(chars.get(i), Some('e' | 'E')) {
                let sign = usize::from(matches!(chars.get(i + 1), Some('+' | '-')));
                let digits_at = i + 1 + sign;
                let ends = |j: usize| {
                    !chars
                        .get(j)
                        .is_some_and(|d| d.is_alphanumeric() || *d == '_')
                };
                if chars.get(digits_at).is_some_and(|d| d.is_ascii_digit()) {
                    let mut j = digits_at;
                    while j < chars.len() && chars[j].is_ascii_digit() {
                        j += 1;
                    }
                    if ends(j) {
                        i = j;
                    }
                }
            }
            let text: String = chars[start..i].iter().collect();
            push(tokens, TokenKind::Number(text), line, start, i);
        } else if c == '"' {
            i += 1;
            let body_start = i;
            // In `format("say \"hi\"")`, and only there, `\"` is a quotation
            // mark (FMT-1), as observed in OpenXTalk.
            let in_format = matches!(tokens[..], [.., Token { kind: TokenKind::Word(ref w), .. }, Token { kind: TokenKind::Op(ref o), .. }]
                if w.eq_ignore_ascii_case("format") && o == "(");
            while i < chars.len() && chars[i] != '"' {
                i += if in_format && chars[i] == '\\' { 2 } else { 1 };
            }
            if i >= chars.len() {
                return Err(XtError::at(
                    line,
                    start,
                    "Missing closing quote for this string",
                ));
            }
            let text: String = chars[body_start..i].iter().collect();
            i += 1; // skip the closing quote
            push(tokens, TokenKind::Str(text), line, start, i);
        } else if c.is_alphabetic() || c == '_' || name_symbol(c) {
            // A dot between letters continues the word, as in LiveCode
            // library handler names: `VersionControl.Merge` (LEX-12).
            // Symbols such as `∆` belong to names (`∆x`), and a `?` may
            // end or join one (`tSuccess?`), as old scripts write (LEX-13).
            // In a `play` statement, `#` (a sharp) and `.` (a dotted note)
            // belong to the word, so `c#4q.` is one note (SND-5).
            // In a `doMenu` statement, dots end a word too, as menu items
            // do in HyperCard stacks: `doMenu Find...` (MNU-17).
            let play = play_statement(tokens);
            let menu = domenu_statement(tokens);
            while i < chars.len()
                && (chars[i].is_alphanumeric()
                    || chars[i] == '_'
                    || chars[i] == '?'
                    || name_symbol(chars[i])
                    || (play && (chars[i] == '#' || chars[i] == '.'))
                    || (menu && chars[i] == '.')
                    || (chars[i] == '.' && chars.get(i + 1).is_some_and(|c| c.is_alphabetic())))
            {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            push(tokens, TokenKind::Word(text), line, start, i);
        } else if c == '$'
            && chars
                .get(i + 1)
                .is_some_and(|c| c.is_alphanumeric() || *c == '_')
        {
            // `$HOME`: an environment variable (ENV-1), one word with its
            // `$`; `$1` is a word of the command line (ENV-3).
            i += 1;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            push(tokens, TokenKind::Word(text), line, start, i);
        } else if c == ';' {
            // A semicolon ends a statement, just as a newline does, so
            // `put 1; put 2` is two statements (spec LEX-8).
            push(tokens, TokenKind::Newline, line, start, start + 1);
            i += 1;
        } else if let Some(op) = two_char_op(c, next) {
            push(
                tokens,
                TokenKind::Op(op.to_string()),
                line,
                start,
                start + 2,
            );
            i += 2;
        } else if "+-*/^&(),=<>[]{}:@".contains(c) {
            push(tokens, TokenKind::Op(c.to_string()), line, start, start + 1);
            i += 1;
        } else if c == '≤' || c == '≥' || c == '≠' {
            let op = match c {
                '≤' => "<=",
                '≥' => ">=",
                _ => "<>",
            };
            push(
                tokens,
                TokenKind::Op(op.to_string()),
                line,
                start,
                start + 1,
            );
            i += 1;
        } else {
            return Err(XtError::at(
                line,
                start,
                format!("Unexpected character '{c}'"),
            ));
        }
    }
    Ok(false)
}

/// Is the statement being lexed a `play` command? Its first word is
/// `play` (SND-5).
fn play_statement(tokens: &[Token]) -> bool {
    let start = tokens
        .iter()
        .rposition(|t| t.kind == TokenKind::Newline)
        .map_or(0, |i| i + 1);
    matches!(tokens.get(start), Some(Token { kind: TokenKind::Word(w), .. }) if w.eq_ignore_ascii_case("play"))
}

/// Is this line a `doMenu` statement so far, at its start or after `then`
/// or `else`? Its words may end in dots (MNU-17).
fn domenu_statement(tokens: &[Token]) -> bool {
    let start = tokens
        .iter()
        .rposition(|t| t.kind == TokenKind::Newline)
        .map_or(0, |i| i + 1);
    tokens[start..]
        .iter()
        .any(|t| matches!(&t.kind, TokenKind::Word(w) if w.eq_ignore_ascii_case("domenu")))
}

/// Does the last token end right where `col` is on `line`, with no space
/// between? A `#` glued to a word is a sharp, not a comment (SND-5).
fn glued_to_word(tokens: &[Token], line: usize, col: usize) -> bool {
    tokens.last().is_some_and(|t| {
        t.line == line
            && t.col + t.len == col
            && matches!(t.kind, TokenKind::Word(_) | TokenKind::Number(_))
    })
}

/// A character outside ASCII that can be part of a name, as `∆` in `∆x`
/// (LEX-13): anything that isn't space, an operator (`≤`, `≥`, `≠`), the
/// continuation mark `¬`, or a typographic quote.
fn name_symbol(c: char) -> bool {
    !c.is_ascii() && !c.is_whitespace() && !"≤≥≠¬“”‘’«»".contains(c)
}

/// After a `\` that continues a line: nothing but spaces, or spaces and a
/// comment, as in `put a & \ -- the rest` (LEX-10).
fn rest_is_blank_or_comment(rest: &[char]) -> bool {
    let text: String = rest.iter().collect();
    let t = text.trim_start();
    t.is_empty() || t.starts_with("--") || t.starts_with('#') || t.starts_with("//")
}
