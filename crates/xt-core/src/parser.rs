//! A hand-written recursive-descent parser.
//!
//! It works on the whole token stream, one statement per line. Binary
//! operators are handled by one function driven by the LEVELS table
//! (spec section 6). Words have no fixed meaning: the parser decides from
//! context (spec section 4).

use std::collections::HashMap;

use crate::ast::*;
use crate::builtins;
use crate::error::XtError;
use crate::history::Step;
use crate::interp::is_constant;
use crate::lexer::{lex, Token, TokenKind};
use crate::objects::{kind_of_word, MARKED};
use crate::shell;

/// Parse a whole script: handler definitions plus loose statements.
pub fn parse_script(src: &str) -> Result<Script, XtError> {
    parse_script_with(src, &[])
}

/// Parse a script that may use scripted kinds (PRT-2): `known` lists the
/// registered ones, as (name, plural). Kinds the script itself defines with
/// `part ... end part` are known too, wherever they are in it.
pub fn parse_script_with(src: &str, known: &[(String, String)]) -> Result<Script, XtError> {
    parse_script_hc(src, known, false)
}

/// As `parse_script_with`, for a script of a stack with HyperCard's
/// addressing (`hc_words`, HCW-1): a chunk word with nothing after it
/// that could make it a chunk names an object as a variable would, as
/// HyperCard read it (`go cd LINE`).
pub fn parse_script_hc(
    src: &str,
    known: &[(String, String)],
    hc_words: bool,
) -> Result<Script, XtError> {
    parse_noting_music(src, known, hc_words).map(|(script, _)| script)
}

/// A part of a script's text: the line and column where it begins and
/// where it ends, counting from 0.
pub type Span = ((usize, usize), (usize, usize));

/// A `play` with an instrument, a sound bank, or a channel (PLY-15): where
/// the statement and each of its parts are, for a save in the format of
/// another xTalk, which says them another way (OXT-35).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MusicForm {
    pub whole: Span,
    pub notes: Span,
    pub tempo: Option<Span>,
    pub instrument: Option<Span>,
    pub bank: Option<Span>,
    pub channel: Option<Span>,
    pub looping: bool,
}

/// The `play` statements of this kind in a script, in order. `known` is as
/// for `parse_script_with`.
pub fn music_forms(src: &str, known: &[(String, String)]) -> Result<Vec<MusicForm>, XtError> {
    parse_noting_music(src, known, false).map(|(_, music)| music)
}

fn parse_noting_music(
    src: &str,
    known: &[(String, String)],
    hc_words: bool,
) -> Result<(Script, Vec<MusicForm>), XtError> {
    let mut tokens = lex(src)?;
    say_it_our_way(&mut tokens);
    // `line 2 of of x` is `line 2 of x`, as OpenXTalk reads it (CHK-19,
    // observed in OXT-Beyond 2026-12-17; MetaCard's IDE has it). Two `of`s
    // in a row mean nothing else.
    let is_of = |t: &Token| matches!(&t.kind, TokenKind::Word(w) if w.eq_ignore_ascii_case("of"));
    tokens.dedup_by(|b, a| is_of(a) && is_of(b));
    let mut parts = HashMap::new();
    for (name, plural) in known.iter().cloned().chain(defined_parts(&tokens)) {
        parts.insert(plural.to_lowercase(), (name.clone(), true));
        parts.insert(name.to_lowercase(), (name, false));
    }
    let mut p = Parser {
        tokens,
        pos: 0,
        loop_depth: 0,
        switch_depth: 0,
        try_depth: 0,
        nesting: 0,
        closed_by_else: false,
        else_if_ends: false,
        from_ends_object: false,
        lenient: true,
        hc_words,
        parts,
        space_args: 0,
        comma_values: false,
        in_selector: false,
        constants: HashMap::new(),
        music: Vec::new(),
    };
    let mut script = Script {
        handlers: Vec::new(),
        main: Vec::new(),
        parts: Vec::new(),
    };
    loop {
        p.skip_newlines();
        if p.at_end() {
            break;
        }
        // A `*/` alone on its line, outside any handler, is ignored
        // (TOL-12); inside a handler it is an error.
        if p.lenient
            && p.is_op("*")
            && p.is_op_at(1, "/")
            && p.tokens
                .get(p.pos + 2)
                .is_none_or(|t| t.kind == TokenKind::Newline)
        {
            p.pos += 2;
            continue;
        }
        // `part Counter extends group ... end part` (PRT-1). No statement
        // starts with `part`, so this can't be anything else.
        if p.is_word("part") && p.word_at(1).is_some() {
            script.parts.push(p.parse_part_def()?);
            continue;
        }
        // `command` is LiveCode's and OpenXTalk's synonym for `on` (HND-13).
        if p.at_handler_start() {
            script.handlers.push(p.parse_handler()?);
        } else {
            script.main.push(p.parse_statement()?);
        }
    }
    Ok((script, p.music))
}

/// Operators from loosest to tightest binding. An entry's text may be several
/// words, such as "is not in". Within a level, longer spellings come first.
const LEVELS: &[&[(&str, BinOp)]] = &[
    &[("or", BinOp::Or)],
    &[("and", BinOp::And)],
    &[
        // In words, as OpenXION has them (OPR-7).
        ("is not equal to", BinOp::Ne),
        ("is equal to", BinOp::Eq),
        ("does not equal", BinOp::Ne),
        ("is not", BinOp::Ne),
        ("is", BinOp::Eq),
        ("=", BinOp::Eq),
        ("<>", BinOp::Ne),
    ],
    &[
        ("is not in", BinOp::IsNotIn),
        ("is in", BinOp::IsIn),
        ("contains", BinOp::Contains),
        // LiveCode's (OPR-2).
        ("begins with", BinOp::BeginsWith),
        ("ends with", BinOp::EndsWith),
        // The same comparisons as `<` and `>`, in words (OPR-7).
        ("is not greater than", BinOp::Le),
        ("is not more than", BinOp::Le),
        ("is not bigger than", BinOp::Le),
        ("is not less than", BinOp::Ge),
        ("is not fewer than", BinOp::Ge),
        ("is not smaller than", BinOp::Ge),
        ("is greater than", BinOp::Gt),
        ("is more than", BinOp::Gt),
        ("is bigger than", BinOp::Gt),
        ("is less than", BinOp::Lt),
        ("is fewer than", BinOp::Lt),
        ("is smaller than", BinOp::Lt),
        ("is not before", BinOp::Ge),
        ("is not after", BinOp::Le),
        ("is before", BinOp::Lt),
        ("is after", BinOp::Gt),
        ("comes before", BinOp::Lt),
        ("comes after", BinOp::Gt),
        ("<=", BinOp::Le),
        (">=", BinOp::Ge),
        ("<", BinOp::Lt),
        (">", BinOp::Gt),
    ],
    &[("&&", BinOp::ConcatSpace), ("&", BinOp::Concat)],
    &[("+", BinOp::Add), ("-", BinOp::Sub)],
    &[
        ("*", BinOp::Mul),
        ("/", BinOp::Div),
        ("div", BinOp::IntDiv),
        ("mod", BinOp::Mod),
    ],
    // Powers bind tighter than `*`, and looser than unary minus and `not`,
    // as in HyperTalk: `-2^2` is 4. Like every xTalk operator, a chain runs
    // left to right: `2^3^2` is 64 (OPR-1).
    &[("^", BinOp::Pow)],
];

/// C-2, LIM-1: the deepest nesting of parentheses, unary operators, and blocks a
/// script may have. Real scripts stay far below it; it is set well under
/// what the browser engine's stack holds (about 180 parentheses overflowed it).
const MAX_NESTING: usize = 64;

/// The level of `LEVELS` that holds `is` and `=`.
const EQUALITY_LEVEL: usize = 2;

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    /// How many `repeat` loops we are inside, for `exit repeat` and `next repeat`.
    loop_depth: usize,
    /// How many `switch` blocks enclose the statement being parsed, so
    /// `case`, `default`, and `break` mean something only inside one.
    switch_depth: usize,
    /// Open `try` blocks, so `finally` ends a block only inside one (CTL-14).
    try_depth: usize,
    /// How deeply expressions and blocks are nested right now (C-2).
    nesting: usize,
    /// Set when a block `if` ended at a one-line `else` (CTL-16), so an
    /// `else if` chain knows no `end if` follows.
    closed_by_else: bool,
    /// Reading a handler by OpenXTalk's rule for `else if` (CTL-18).
    else_if_ends: bool,
    /// While reading the object of `move`, `from` starts the move's start
    /// point instead of naming an owner (MOV-1).
    from_ends_object: bool,
    /// Read the slips real stacks contain (TOL-1 to TOL-9): doubled
    /// words, a missing `of`, `put ... to`, and the like. Always on for
    /// now; it is the switch a strict mode (5.7, paused) will turn off.
    lenient: bool,
    /// HCW-1: chunk words may be variables' names, as in HyperCard.
    hc_words: bool,
    /// Scripted kinds by lowercase singular and plural: (name, is plural).
    parts: HashMap<String, (String, bool)>,
    /// Inside a space-style argument list, where `f (x)` is two arguments,
    /// not a call (HND-15).
    space_args: usize,
    /// In an `if` condition, where `tColor is 0,0,0` compares with the
    /// whole comma list (OPR-5). Off again inside parentheses, brackets,
    /// and argument lists, where commas separate.
    comma_values: bool,
    /// Reading the index of a chunk or object (`line i of ...`, `button i
    /// of ...`), where `i of` must not read as a property (EXP-10).
    in_selector: bool,
    /// Constants the script declared (CST-1), by lowercase name: those of
    /// the whole script, and inside a handler its own as well.
    constants: HashMap<String, String>,
    /// The `play` statements for a synthesizer so far (OXT-35).
    music: Vec<MusicForm>,
}

/// The plural of a kind's name when its definition doesn't give one
/// (PRT-1): `Counter` to `Counters`, `Box` to `Boxes`, `Story` to `Stories`.
pub fn default_plural(name: &str) -> String {
    let lower = name.to_lowercase();
    if ["s", "x", "z", "ch", "sh"]
        .iter()
        .any(|e| lower.ends_with(e))
    {
        return format!("{name}es");
    }
    let mut chars = lower.chars().rev();
    if chars.next() == Some('y') && chars.next().is_some_and(|c| !"aeiou".contains(c)) {
        return format!("{}ies", &name[..name.len() - 1]);
    }
    format!("{name}s")
}

/// Does the script define a command handler of this name (`on name`,
/// `command name`, or `private command name`, at the start of a line)?
/// A few commands step aside for a script's own handler (SEL-7).
fn defines_command(tokens: &[Token], name: &str) -> bool {
    let word = |i: usize| match tokens.get(i).map(|t| &t.kind) {
        Some(TokenKind::Word(w)) => Some(w.as_str()),
        _ => None,
    };
    (0..tokens.len()).any(|i| {
        let line_start = i == 0 || matches!(tokens[i - 1].kind, TokenKind::Newline);
        let mut j = i;
        if line_start && word(j).is_some_and(|w| w.eq_ignore_ascii_case("private")) {
            j += 1;
        }
        line_start
            && word(j)
                .is_some_and(|w| w.eq_ignore_ascii_case("on") || w.eq_ignore_ascii_case("command"))
            && word(j + 1).is_some_and(|w| w.eq_ignore_ascii_case(name))
    })
}

/// The kinds a script defines: each `part <Name> [plural <Word>]` at the
/// start of a line, with its plural.
fn defined_parts(tokens: &[Token]) -> Vec<(String, String)> {
    let word = |i: usize| match tokens.get(i).map(|t| &t.kind) {
        Some(TokenKind::Word(w)) => Some(w.as_str()),
        _ => None,
    };
    let mut found = Vec::new();
    for i in 0..tokens.len() {
        let line_start = i == 0 || matches!(tokens[i - 1].kind, TokenKind::Newline);
        if !line_start || !word(i).is_some_and(|w| w.eq_ignore_ascii_case("part")) {
            continue;
        }
        let Some(name) = word(i + 1) else { continue };
        let mut plural = default_plural(name);
        let mut j = i + 2;
        while let Some(w) = word(j) {
            if w.eq_ignore_ascii_case("plural") {
                if let Some(p) = word(j + 1) {
                    plural = p.to_string();
                }
            }
            j += 1;
        }
        found.push((name.to_string(), plural));
    }
    found
}

/// Two of MetaCard's words are others here: `the number of layers` is of
/// controls (OBJ-36), and `menuItem 2 of button "Edit"` is a line of the
/// button's text (BTN-3), except where a command works on the menu item.
fn say_it_our_way(tokens: &mut Vec<Token>) {
    let word = |t: &[Token], i: usize| match t.get(i).map(|t| &t.kind) {
        Some(TokenKind::Word(w)) => w.to_lowercase(),
        _ => String::new(),
    };
    // `first marked card`, `the number of marked cards`: a kind of card, read
    // as one word (MRK-1).
    for i in (1..tokens.len()).rev() {
        let card = word(tokens, i);
        let plural = matches!(card.as_str(), "cards" | "cds");
        if word(tokens, i - 1) == "marked" && (plural || matches!(card.as_str(), "card" | "cd")) {
            let name = format!("{MARKED}{}", if plural { "s" } else { "" });
            tokens[i - 1].kind = TokenKind::Word(name);
            tokens.remove(i);
        }
    }
    // `the number words in x`: the `of` left out (TOL-2).
    for i in (2..tokens.len()).rev() {
        let plural = word(tokens, i);
        if word(tokens, i - 1) == "number"
            && word(tokens, i - 2) == "the"
            && plural.ends_with('s')
            && chunk_kind_of(&plural).is_some()
        {
            let mut of = tokens[i].clone();
            of.kind = TokenKind::Word("of".to_string());
            tokens.insert(i, of);
        }
    }
    for i in 0..tokens.len() {
        let before = if i > 0 {
            word(tokens, i - 1)
        } else {
            String::new()
        };
        match word(tokens, i).as_str() {
            "layers" if before == "of" && i > 1 && word(tokens, i - 2) == "number" => {
                tokens[i].kind = TokenKind::Word("controls".to_string());
            }
            "menuitem"
                if !matches!(
                    before.as_str(),
                    "enable" | "disable" | "delete" | "select" | "of"
                ) =>
            {
                let line = tokens[i..]
                    .iter()
                    .take_while(|t| t.kind != TokenKind::Newline);
                let of = (i..i + line.count())
                    .find(|j| matches!(word(tokens, *j).as_str(), "of" | "in"));
                if of.is_some_and(|j| matches!(word(tokens, j + 1).as_str(), "button" | "btn")) {
                    tokens[i].kind = TokenKind::Word("line".to_string());
                }
            }
            _ => {}
        }
    }
}

impl Parser {
    // ----- token helpers -------------------------------------------------

    /// Where the tokens from this one to the last one read are.
    fn span_from(&self, start: usize) -> Span {
        let place = |t: &Token| (t.line, t.col);
        let from = self.tokens.get(start).map_or((0, 0), place);
        let last = self.pos.checked_sub(1).and_then(|n| self.tokens.get(n));
        (from, last.map_or(from, |t| (t.line, t.col + t.len)))
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    fn is_newline(&self) -> bool {
        matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Newline))
    }

    fn is_line_end(&self) -> bool {
        self.at_end() || self.is_newline()
    }

    fn skip_newlines(&mut self) {
        while self.is_newline() {
            self.pos += 1;
        }
    }

    fn word_at(&self, offset: usize) -> Option<&str> {
        match self.tokens.get(self.pos + offset).map(|t| &t.kind) {
            Some(TokenKind::Word(w)) => Some(w.as_str()),
            _ => None,
        }
    }

    fn token_text_at(&self, offset: usize) -> Option<&str> {
        match self.tokens.get(self.pos + offset).map(|t| &t.kind) {
            Some(TokenKind::Word(w)) => Some(w.as_str()),
            Some(TokenKind::Op(o)) => Some(o.as_str()),
            _ => None,
        }
    }

    fn is_word(&self, word: &str) -> bool {
        self.word_at(0)
            .is_some_and(|w| w.eq_ignore_ascii_case(word))
    }

    fn is_op(&self, op: &str) -> bool {
        matches!(
            self.peek().map(|t| &t.kind),
            Some(TokenKind::Op(o)) if o.as_str() == op
        )
    }

    /// Is the token at `offset` this operator?
    fn is_op_at(&self, offset: usize, op: &str) -> bool {
        matches!(
            self.tokens.get(self.pos + offset).map(|t| &t.kind),
            Some(TokenKind::Op(o)) if o.as_str() == op
        )
    }

    fn is_word_at(&self, offset: usize, word: &str) -> bool {
        self.word_at(offset)
            .is_some_and(|w| w.eq_ignore_ascii_case(word))
    }

    fn chunk_kind_at(&self, offset: usize) -> Option<ChunkKind> {
        self.word_at(offset).and_then(chunk_kind_of)
    }

    fn ordinal_at(&self, offset: usize) -> Option<Ordinal> {
        self.word_at(offset).and_then(ordinal_of)
    }

    /// A kind of object at this position, and whether the word was a plural.
    fn object_kind_at(&self, offset: usize) -> Option<(ObjKind, bool)> {
        self.word_at(offset).and_then(kind_of_word)
    }

    /// A built-in kind, or a scripted one (PRT-2): the kind (`Part` for a
    /// scripted one), whether the word was plural, and the scripted kind's
    /// name.
    fn kind_or_part_at(&self, offset: usize) -> Option<(ObjKind, bool, Option<String>)> {
        if let Some((kind, plural)) = self.object_kind_at(offset) {
            return Some((kind, plural, None));
        }
        let word = self.word_at(offset)?.to_lowercase();
        if let Some(end) = word.strip_prefix(MARKED) {
            return Some((ObjKind::Card, end == "s", Some(MARKED.to_string())));
        }
        let (name, plural) = self.parts.get(&word)?;
        Some((ObjKind::Part, *plural, Some(name.clone())))
    }

    /// `part Counter [plural Counters] [kind "org.example.counter"]
    /// [extends group]`, then `property` lines, a `contains ... end
    /// contains` block, and handlers, then `end part` (PRT-1, PRT-14).
    fn parse_part_def(&mut self) -> Result<PartDefAst, XtError> {
        let line = self.current_line();
        self.pos += 1; // `part`
        let name = self.take_word()?;
        let mut plural = None;
        let mut plural_synonyms = Vec::new();
        let mut synonyms = Vec::new();
        let mut extends = "part".to_string();
        let mut kind_id = None;
        while !self.is_line_end() {
            if self.is_word("plural") {
                self.pos += 1;
                plural = Some(self.take_word()?);
                while self.is_op(",") {
                    self.pos += 1;
                    plural_synonyms.push(self.take_word()?);
                }
            } else if self.is_word("synonyms") {
                self.pos += 1;
                synonyms.push(self.take_word()?);
                while self.is_op(",") {
                    self.pos += 1;
                    synonyms.push(self.take_word()?);
                }
            } else if self.is_word("extends") {
                self.pos += 1;
                extends = self.take_word()?;
            } else if self.is_word("kind") {
                // The identifier it is registered by (PRT-14): `create
                // widget "x" as "org.example.counter"` makes one, and a
                // widget saved with that kind opens as one (WID-3).
                self.pos += 1;
                kind_id = Some(self.parse_decl_literal()?);
            } else {
                return Err(self.err_here(
                    "After the part's name, expected plural, synonyms, kind, or extends",
                ));
            }
        }
        let mut def = PartDefAst {
            name,
            plural,
            plural_synonyms,
            synonyms,
            extends,
            props: Vec::new(),
            messages: Vec::new(),
            contains: Vec::new(),
            handlers: Vec::new(),
            locals: Vec::new(),
            line,
        };
        // The identifier is the widgetKind property's default, as a stand-in
        // declares it (WID-3); a `property widgetKind` line below wins.
        if let Some(id) = kind_id {
            def.props.push(PropDecl {
                name: "widgetkind".to_string(),
                shown: "widgetKind".to_string(),
                default: id,
                ty: "text".to_string(),
                choices: String::new(),
            });
        }
        // The part's own constants end with it, as a handler's do (CST-1).
        let outer_constants = self.constants.clone();
        loop {
            self.skip_newlines();
            if self.at_end() {
                return Err(self.incomplete(format!("The part {} has no `end part`", def.name)));
            }
            if self.is_word("end") && self.is_word_at(1, "part") {
                self.pos += 2;
                self.expect_line_end()?;
                self.constants = outer_constants;
                return Ok(def);
            }
            if self.is_word("property") {
                self.pos += 1;
                def.props.push(self.parse_prop_decl()?);
            } else if self.is_word("messages") {
                // PRT-16: `messages mouseUp, mouseDown`, on as many lines
                // as it takes.
                self.pos += 1;
                def.messages.push(self.take_word()?);
                while self.is_op(",") {
                    self.pos += 1;
                    def.messages.push(self.take_word()?);
                }
                self.expect_line_end()?;
            } else if self.is_word("contains") && self.is_line_end_at(1) {
                self.pos += 1;
                loop {
                    self.skip_newlines();
                    if self.at_end() {
                        return Err(self.incomplete("The contains block has no `end contains`"));
                    }
                    if self.is_word("end") && self.is_word_at(1, "contains") {
                        self.pos += 2;
                        self.expect_line_end()?;
                        break;
                    }
                    def.contains.push(self.parse_child_decl()?);
                }
            } else if self.at_handler_start() {
                def.handlers.push(self.parse_handler()?);
            } else if self.is_word("local") || self.is_word("constant") {
                // A constant needs nothing more: the parser puts its value
                // in place wherever it is named.
                if let StmtKind::Local(names) = self.parse_statement()?.kind {
                    def.locals.extend(names);
                }
            } else {
                return Err(self.err_here(
                    "Inside a part, expected property, messages, contains, local, constant, a handler, or end part",
                ));
            }
        }
    }

    /// One literal value in a part definition: quoted text, a number
    /// (perhaps negative), or a word (`true`, `empty`).
    fn parse_decl_literal(&mut self) -> Result<String, XtError> {
        let negative = self.is_op("-");
        if negative {
            self.pos += 1;
        }
        let value = match self.peek().map(|t| t.kind.clone()) {
            Some(TokenKind::Str(s)) if !negative => s,
            Some(TokenKind::Number(n)) => {
                if negative {
                    format!("-{n}")
                } else {
                    n
                }
            }
            Some(TokenKind::Word(w)) if !negative => {
                if w.eq_ignore_ascii_case("empty") {
                    String::new()
                } else {
                    w
                }
            }
            _ => return Err(self.err_here("Expected quoted text, a number, or a word here")),
        };
        self.pos += 1;
        Ok(value)
    }

    /// `property <name> [default <value>] [type <type>] [choices "a,b"]`
    /// (PRT-3, PRT-22).
    fn parse_prop_decl(&mut self) -> Result<PropDecl, XtError> {
        let shown = self.take_word()?;
        let mut decl = PropDecl {
            name: shown.to_lowercase(),
            shown,
            default: String::new(),
            ty: "text".to_string(),
            choices: String::new(),
        };
        while !self.is_line_end() {
            if self.is_word("default") {
                self.pos += 1;
                decl.default = self.parse_decl_literal()?;
            } else if self.is_word("type") {
                self.pos += 1;
                decl.ty = self.take_word()?.to_lowercase();
            } else if self.is_word("choices") {
                // PRT-22: the values an IDE offers, separated by commas.
                self.pos += 1;
                decl.choices = self.parse_decl_literal()?;
            } else {
                return Err(
                    self.err_here("After a property's name, expected default, type, or choices")
                );
            }
        }
        Ok(decl)
    }

    /// Two numbers with a comma: `92,0`.
    fn parse_number_pair(&mut self) -> Result<(f64, f64), XtError> {
        let a = self.parse_decl_literal()?;
        if !self.is_op(",") {
            return Err(self.err_here("Expected a comma and a second number here"));
        }
        self.pos += 1;
        let b = self.parse_decl_literal()?;
        match (a.parse::<f64>(), b.parse::<f64>()) {
            (Ok(x), Ok(y)) => Ok((x, y)),
            _ => Err(self.err_here("Expected two numbers")),
        }
    }

    /// `button "plus" at 92,0 size 24,24 with label "+", textSize 14`
    /// (PRT-4).
    fn parse_child_decl(&mut self) -> Result<ChildDecl, XtError> {
        let kind = self.take_word()?;
        let mut child = ChildDecl {
            kind,
            name: String::new(),
            at: None,
            size: None,
            with: Vec::new(),
        };
        if let Some(TokenKind::Str(s)) = self.peek().map(|t| t.kind.clone()) {
            child.name = s;
            self.pos += 1;
        }
        while !self.is_line_end() {
            if self.is_word("at") {
                self.pos += 1;
                child.at = Some(self.parse_number_pair()?);
            } else if self.is_word("size") {
                self.pos += 1;
                child.size = Some(self.parse_number_pair()?);
            } else if self.is_word("with") {
                self.pos += 1;
                loop {
                    let prop = self.take_word()?.to_lowercase();
                    let value = self.parse_decl_literal()?;
                    child.with.push((prop, value));
                    if !self.is_op(",") {
                        break;
                    }
                    self.pos += 1;
                }
            } else {
                return Err(self.err_here("In contains, expected at, size, or with"));
            }
        }
        Ok(child)
    }

    /// `first`, `last`, `next`, and the like, as a way to pick an object.
    fn object_ordinal_at(&self, offset: usize) -> Option<ObjSel> {
        let word = self.word_at(offset)?.to_lowercase();
        match word.as_str() {
            "next" => Some(ObjSel::Next),
            "previous" | "prev" => Some(ObjSel::Prev),
            "recent" => Some(ObjSel::Recent),
            _ => ordinal_of(&word).map(ObjSel::Ordinal),
        }
    }

    /// Could the token at `offset` begin the number or name of an object?
    /// HCW-1: whether the token at `offset` can't go on a value, so a chunk
    /// word before it is a variable's name, not `line 2 of ...`: the end of
    /// the line, a closing bracket, a comma or an operator, or a word that
    /// follows a value (`of`, `into`, `then`).
    fn ends_value_at(&self, offset: usize) -> bool {
        match self.tokens.get(self.pos + offset).map(|t| &t.kind) {
            None | Some(TokenKind::Newline) => true,
            Some(TokenKind::Op(o)) => !matches!(o.as_str(), "(" | "-" | "+"),
            Some(TokenKind::Word(w)) => matches!(
                w.to_lowercase().as_str(),
                "of" | "in"
                    | "into"
                    | "after"
                    | "before"
                    | "to"
                    | "then"
                    | "else"
                    | "and"
                    | "or"
                    | "is"
                    | "with"
                    | "from"
                    | "contains"
            ),
            _ => false,
        }
    }

    /// The picture an `answer` or `ask` shows, if a word says so (DLG-5). A
    /// variable may have such a name: `answer error & "!"`.
    fn dialog_icon(&mut self) -> Option<DialogIcon> {
        let icon = match () {
            _ if self.is_word("error") => DialogIcon::Error,
            _ if self.is_word("warning") => DialogIcon::Warning,
            _ if self.is_word("information") => DialogIcon::Information,
            _ if self.is_word("question") => DialogIcon::Question,
            _ if self.lenient && self.is_word("info") => DialogIcon::Information,
            _ => return None,
        };
        if self.is_line_end_at(1)
            || self.operator_at(1)
            || self.is_op_at(1, "&")
            || self.is_op_at(1, "&&")
        {
            return None;
        }
        self.pos += 1;
        Some(icon)
    }

    /// What names an object after `id`: also a number below 0, as the
    /// resources of the classic Mac had (IMG-25): `image id -16491`.
    fn starts_id(&self, offset: usize) -> bool {
        let kind = |n: usize| self.tokens.get(self.pos + n).map(|t| &t.kind);
        self.starts_selector(offset)
            || (matches!(kind(offset), Some(TokenKind::Op(o)) if o.as_str() == "-")
                && matches!(kind(offset + 1), Some(TokenKind::Number(_))))
    }

    fn parse_id(&mut self) -> Result<Expr, XtError> {
        if self.is_op("-") {
            self.pos += 1;
            let number = self.selector(Self::parse_primary)?;
            return Ok(Expr::Neg(Box::new(number)));
        }
        self.selector(Self::parse_primary)
    }

    fn starts_selector(&self, offset: usize) -> bool {
        match self.tokens.get(self.pos + offset).map(|t| &t.kind) {
            Some(TokenKind::Str(_)) | Some(TokenKind::Number(_)) => true,
            Some(TokenKind::Op(o)) => o.as_str() == "(",
            // A bare word names the object too, as in HyperTalk and
            // LiveCode: a variable's value, or the word itself when it
            // isn't one (`stack revTools`) (OBJ-19). Not a word that can
            // follow an object in the grammar.
            Some(TokenKind::Word(w)) => {
                !self.operator_at(offset)
                    && kind_of_word(w).is_none()
                    && (chunk_kind_of(w).is_none()
                        || (self.hc_words && self.ends_value_at(offset + 1)))
                    && !is_constant(w)
                    && !matches!(
                        w.to_lowercase().as_str(),
                        "of" | "in"
                            | "from"
                            | "into"
                            | "after"
                            | "before"
                            | "to"
                            | "then"
                            | "else"
                            | "and"
                            | "or"
                            | "not"
                            | "is"
                            | "contains"
                            | "div"
                            | "mod"
                            | "with"
                            | "without"
                            | "by"
                            | "as"
                            | "at"
                            | "for"
                            | "until"
                            | "while"
                            | "using"
                            | "end"
                            | "id"
                            | "me"
                            | "times"
                            | "seconds"
                            | "second"
                            | "ticks"
                            | "tick"
                            | "milliseconds"
                            | "millisecond"
                            | "millisecs"
                            | "millisec"
                            | "ms"
                            | "microseconds"
                            | "microsecond"
                            | "microsecs"
                            | "microsec"
                            | "secs"
                            | "sec"
                    )
            }
            _ => false,
        }
    }

    fn is_line_end_at(&self, offset: usize) -> bool {
        matches!(
            self.tokens.get(self.pos + offset).map(|t| &t.kind),
            None | Some(TokenKind::Newline)
        )
    }

    /// `the text of`, which `select` reads as `text of` (SEL-25).
    fn names_the_text(&self, offset: usize) -> bool {
        self.is_word_at(offset, "the")
            && self.is_word_at(offset + 1, "text")
            && self.is_word_at(offset + 2, "of")
    }

    /// `audioClip`, `videoClip`, or their short names `ac` and `vc`.
    fn is_clip_word(&self, offset: usize) -> bool {
        ["audioclip", "videoclip", "ac", "vc"]
            .iter()
            .any(|w| self.is_word_at(offset, w))
    }

    /// CHK-20: OpenXTalk reads `char x theBits` as `char x of theBits`
    /// (observed in OXT-Beyond, 2026-12-23; the maintainer's generalmusic
    /// library writes it). Here the `of` may be left out only before a
    /// string or a plain name that is no keyword, so `put char 1 into x`
    /// and `char 2 is "a"` still read as before.
    fn is_bare_container(&self) -> bool {
        const NOT_A_CONTAINER: &[&str] = &[
            "after",
            "and",
            "as",
            "at",
            "before",
            "by",
            "contains",
            "div",
            "each",
            "else",
            "end",
            "for",
            "from",
            "in",
            "into",
            "is",
            "mod",
            "not",
            "of",
            "on",
            "or",
            "the",
            "then",
            "times",
            "to",
            "until",
            "while",
            "with",
            "where",
            "wrap",
            "a",
            "an",
            "ascending",
            "descending",
            "numeric",
            "text",
            "datetime",
            "international",
            "among",
            "there",
            "me",
        ];
        match self.tokens.get(self.pos).map(|t| &t.kind) {
            Some(TokenKind::Str(_)) => true,
            Some(TokenKind::Word(w)) => {
                let w = w.to_lowercase();
                !NOT_A_CONTAINER.contains(&w.as_str())
                    && self.chunk_kind_at(0).is_none()
                    && self.ordinal_at(0).is_none()
                    // `char 1 foo(x)`: a call isn't a plain name.
                    && !self.is_op_at(1, "(")
            }
            _ => false,
        }
    }

    /// `of`, `in`, and `from` are interchangeable (spec CHK-10).
    fn is_prep(&self) -> bool {
        // `on` too, as in `the number of buttons on this card` (CHK-11).
        self.is_word("of")
            || self.is_word("in")
            || (self.is_word("from") && !self.from_ends_object)
            || self.is_word("on")
    }

    fn take_word(&mut self) -> Result<String, XtError> {
        match self.word_at(0).map(|w| w.to_string()) {
            Some(w) => {
                self.pos += 1;
                Ok(w)
            }
            None => Err(self.err_here("Expected a name here")),
        }
    }

    /// True if `word` is immediately followed by `(` with no space, as in `foo(1)`.
    /// `sha256 (x)`: a call written with a space before its parenthesis,
    /// as LiveCode allows. Only outside space-style arguments, where `f (x)`
    /// means two arguments (HND-15).
    fn spaced_call(&self) -> bool {
        if self.space_args > 0 {
            return false;
        }
        let Some(TokenKind::Word(w)) = self.tokens.get(self.pos).map(|t| &t.kind) else {
            return false;
        };
        let lower = w.to_lowercase();
        matches!(self.tokens.get(self.pos + 1).map(|t| &t.kind), Some(TokenKind::Op(o)) if o == "(")
            && self.tokens.get(self.pos + 1).map(|t| t.line)
                == self.tokens.get(self.pos).map(|t| t.line)
            && is_identifier(w)
            && !is_constant(w)
            && kind_of_word(w).is_none()
            && chunk_kind_of(w).is_none()
            && !matches!(
                lower.as_str(),
                "the" | "me" | "not" | "there" | "url" | "id" | "of" | "in" | "and" | "or"
            )
    }

    fn adjacent_paren(&self) -> bool {
        match (self.tokens.get(self.pos), self.tokens.get(self.pos + 1)) {
            (Some(word), Some(paren)) => {
                matches!(word.kind, TokenKind::Word(_))
                    && matches!(&paren.kind, TokenKind::Op(o) if o.as_str() == "(")
                    && paren.line == word.line
                    && paren.col == word.col + word.len
            }
            _ => false,
        }
    }

    /// `setHome -100,50`: a word, a space, then a minus sign stuck to a
    /// number is a command with a negative first argument, not a
    /// subtraction (HND-17). `x - 1` and `x-1` stay expressions.
    fn negative_argument(&self) -> bool {
        match (
            self.tokens.get(self.pos),
            self.tokens.get(self.pos + 1),
            self.tokens.get(self.pos + 2),
        ) {
            (Some(word), Some(minus), Some(number)) => {
                matches!(word.kind, TokenKind::Word(_))
                    && matches!(&minus.kind, TokenKind::Op(o) if o.as_str() == "-")
                    && matches!(number.kind, TokenKind::Number(_) | TokenKind::Word(_))
                    && minus.line == word.line
                    && number.line == minus.line
                    && minus.col > word.col + word.len
                    && number.col == minus.col + 1
            }
            _ => false,
        }
    }

    /// Could the token at `offset` begin an argument written in the space style?
    fn starts_plain_operand(&self, offset: usize) -> bool {
        match self.tokens.get(self.pos + offset).map(|t| &t.kind) {
            Some(TokenKind::Word(w)) => !w.eq_ignore_ascii_case("else"),
            Some(TokenKind::Str(_)) | Some(TokenKind::Number(_)) => true,
            // `(` starts a grouped expression; `{` starts an array literal.
            Some(TokenKind::Op(o)) => o.as_str() == "(" || o.as_str() == "{",
            _ => false,
        }
    }

    fn starts_operand(&self, offset: usize) -> bool {
        self.starts_plain_operand(offset)
            || matches!(
                self.tokens.get(self.pos + offset).map(|t| &t.kind),
                Some(TokenKind::Op(o)) if o.as_str() == "-"
            )
    }

    // ----- errors --------------------------------------------------------

    fn current_line(&self) -> usize {
        match self.tokens.get(self.pos).or_else(|| self.tokens.last()) {
            Some(t) => t.line,
            None => 0,
        }
    }

    fn err_here(&self, message: impl Into<String>) -> XtError {
        match self.tokens.get(self.pos) {
            Some(t) => XtError::at(t.line, t.col, message),
            None => {
                let (line, col) = self
                    .tokens
                    .last()
                    .map_or((0, 0), |t| (t.line, t.col + t.len));
                XtError::at(line, col, message)
            }
        }
    }

    fn unexpected_here(&self) -> XtError {
        match self.tokens.get(self.pos) {
            Some(t) => XtError::at(
                t.line,
                t.col,
                format!("Unexpected {} here", describe(&t.kind)),
            ),
            None => self.err_here("Unexpected end of script"),
        }
    }

    fn incomplete(&self, message: impl Into<String>) -> XtError {
        XtError::incomplete(self.tokens.last().map_or(0, |t| t.line), message)
    }

    fn expect_line_end(&mut self) -> Result<(), XtError> {
        if self.at_end() {
            return Ok(());
        }
        if self.is_newline() {
            self.pos += 1;
            return Ok(());
        }
        Err(self.unexpected_here())
    }

    /// Consume `end <what>`.
    fn expect_end_word(&mut self, what: &str) -> Result<(), XtError> {
        if self.at_end() {
            return Err(self.incomplete(format!("Missing 'end {what}'")));
        }
        let found = self.is_word("end")
            && self
                .word_at(1)
                .is_some_and(|w| w.eq_ignore_ascii_case(what));
        if found {
            self.pos += 2;
            Ok(())
        } else {
            Err(self.err_here(format!("Expected 'end {what}' here")))
        }
    }

    // ----- handlers and blocks -------------------------------------------

    /// After `lock` or `unlock`: what is locked, and how many words name
    /// it (LCK-1, LCK-2).
    fn lock_what_at(&self, offset: usize) -> Option<(String, usize)> {
        let word = self.word_at(offset)?.to_lowercase();
        // `lock the clipboard` (CPY-6).
        if word == "the" && self.is_word_at(offset + 1, "clipboard") {
            return Some(("clipboard".to_string(), 2));
        }
        if word == "error" && self.is_word_at(offset + 1, "dialogs") {
            return Some(("errordialogs".to_string(), 2));
        }
        matches!(
            word.as_str(),
            "messages" | "moves" | "cursor" | "recent" | "menus" | "colormap" | "clipboard"
        )
        .then_some((word, 1))
    }

    /// After `go`: a way through the cards visited (HIS-2, HIS-3). `start`,
    /// `finish`, and `recent` only alone or with `card`, as a script may have a
    /// variable with such a name.
    fn history_step(&self) -> Option<Step> {
        let card = matches!(self.object_kind_at(1), Some((ObjKind::Card, _)));
        let alone = self.is_line_end_at(1) || self.is_word_at(1, "with") || card;
        match self.word_at(0)?.to_lowercase().as_str() {
            "back" | "backward" => Some(Step::Back),
            // One step back, not a visit to that card (HIS-3).
            "recent" if alone => Some(Step::Back),
            "forth" | "forward" => Some(Step::Forth),
            "start" if alone => Some(Step::Start),
            "finish" if alone => Some(Step::Finish),
            _ => None,
        }
    }

    /// A constant's value (CST-1): quoted text, a number (perhaps
    /// negative), or one of the built-in constants (`empty`, `true`, `tab`).
    fn parse_constant_value(&mut self) -> Result<String, XtError> {
        let negative = self.is_op("-");
        if negative {
            self.pos += 1;
        }
        let value = match self.peek().map(|t| t.kind.clone()) {
            Some(TokenKind::Str(s)) if !negative => s,
            Some(TokenKind::Number(n)) => {
                if negative {
                    format!("-{n}")
                } else {
                    n
                }
            }
            Some(TokenKind::Word(w)) if !negative && is_constant(&w) => {
                crate::interp::constant(&w).unwrap_or_default()
            }
            Some(TokenKind::Word(w))
                if !negative && self.constants.contains_key(&w.to_lowercase()) =>
            {
                self.constants[&w.to_lowercase()].clone()
            }
            _ => {
                return Err(self.err_here(
                    "A constant's value must be quoted text, a number, or another constant",
                ))
            }
        };
        self.pos += 1;
        Ok(value)
    }

    /// After `filter`: the rest of the command (FLT-1 to FLT-4), or `None`
    /// if it isn't shaped like one.
    fn parse_filter(&mut self) -> Result<Option<StmtKind>, XtError> {
        let mut what = FilterWhat::Chunk(ChunkKind::Line);
        if self.is_word_at(1, "of") {
            let named = match self.word_at(0).map(str::to_lowercase).as_deref() {
                Some("lines") => Some(what),
                Some("items") => Some(FilterWhat::Chunk(ChunkKind::Item)),
                Some("keys") => Some(FilterWhat::Keys),
                Some("elements") => Some(FilterWhat::Elements),
                _ => None,
            };
            if let Some(named) = named {
                what = named;
                self.pos += 2;
            }
        }
        // A container, or else any expression, whose result goes into `it`
        // unless `into` names another place (FLT-4).
        // Parentheses make one an expression, as in OpenXTalk.
        let start = self.pos;
        let in_parentheses = self.is_op("(");
        let container = match self.parse_container() {
            Ok((target, _, _)) if !in_parentheses && self.filter_test_next() => Some(target),
            _ => None,
        };
        let source = match &container {
            Some(target) => target_to_expr(target),
            None => {
                self.pos = start;
                match self.parse_expr() {
                    Ok(value) if self.filter_test_next() => value,
                    _ => return Ok(None),
                }
            }
        };
        let test = if self.is_word("where") {
            self.pos += 1;
            FilterTest::Where(Box::new(self.parse_expr()?))
        } else {
            let not = self.is_word("not");
            let keep = !not && !self.is_word("without");
            self.pos += 1 + usize::from(not);
            let regex = self.is_word("regex");
            if regex || self.is_word("wildcard") {
                self.pos += 1;
            }
            if self.is_word("pattern") && !self.is_line_end_at(1) && !self.is_word_at(1, "into") {
                self.pos += 1;
            }
            FilterTest::Pattern {
                pattern: Box::new(self.parse_expr()?),
                keep,
                regex,
            }
        };
        let target = if self.is_word("into") {
            self.pos += 1;
            self.parse_container()?.0
        } else {
            container.unwrap_or_else(|| Target::Var("it".to_string()))
        };
        Ok(Some(StmtKind::Put {
            value: Expr::Filter {
                source: Box::new(source),
                what,
                test,
            },
            target: Some((Placement::Into, target)),
        }))
    }

    /// `rename [file|folder|directory] <path> to <new path>` (SYS-2);
    /// `None` when it hasn't that shape. The word for what it is may be
    /// left out, and may itself be a variable: `rename file to tNew`.
    fn parse_rename(&mut self) -> Result<Option<StmtKind>, XtError> {
        self.pos += 1;
        let kind = ["file", "folder", "directory"]
            .iter()
            .any(|w| self.is_word(w));
        if kind && !self.is_word_at(1, "to") {
            self.pos += 1;
        }
        let Ok(from) = self.parse_expr() else {
            return Ok(None);
        };
        if !self.is_word("to") {
            return Ok(None);
        }
        self.pos += 1;
        let to = self.parse_expr()?;
        Ok(Some(StmtKind::RenamePath { from, to }))
    }

    /// Does the test of a `filter` come next?
    fn filter_test_next(&self) -> bool {
        let one = ["with", "without", "matching", "where"];
        one.iter().any(|w| self.is_word(w))
            || (self.is_word("not") && self.is_word_at(1, "matching"))
    }

    /// `relayer <control> before|after <object>`, `relayer <control> to
    /// front|back of <object>` (LYR-1), where the object may also be `layer
    /// <number>`; `None` when it hasn't that shape, so a handler named
    /// `relayer` still works.
    fn parse_relayer(&mut self) -> Result<Option<StmtKind>, XtError> {
        self.pos += 1;
        let Ok(control) = self.parse_object_operand() else {
            return Ok(None);
        };
        let place = if self.is_word("before") {
            self.pos += 1;
            LayerPlace::Before
        } else if self.is_word("after") {
            self.pos += 1;
            LayerPlace::After
        } else if self.is_word("to") && (self.is_word_at(1, "front") || self.is_word_at(1, "back"))
        {
            let front = self.is_word_at(1, "front");
            self.pos += 2;
            if !self.is_word("of") {
                return Err(self.err_here(
                    "Expected 'of' here, as in: relayer button 1 to front of this card",
                ));
            }
            self.pos += 1;
            if front {
                LayerPlace::Front
            } else {
                LayerPlace::Back
            }
        } else {
            return Ok(None);
        };
        let target = if self.is_word("layer") && !self.is_line_end_at(1) {
            self.pos += 1;
            LayerTarget::Layer(self.parse_expr()?)
        } else {
            LayerTarget::Object(self.parse_object_operand()?)
        };
        Ok(Some(StmtKind::Relayer {
            control,
            place,
            target,
        }))
    }

    /// `union tA with tB [recursively] [into tC]` and the like (ARR-21);
    /// `None` when it hasn't that shape.
    fn parse_array_sets(&mut self, word: &str) -> Result<Option<StmtKind>, XtError> {
        use crate::functions::{DIFFERENCE, INTERSECT, SYMMETRIC, UNION};
        self.pos += if word == "symmetric" { 2 } else { 1 };
        let Ok(first) = self.parse_expr() else {
            return Ok(None);
        };
        if !self.is_word("with") {
            return Ok(None);
        }
        self.pos += 1;
        let second = self.parse_expr()?;
        // OpenXTalk takes `recursively` for these two only.
        let deep = matches!(word, "union" | "intersect") && self.is_word("recursively");
        if deep {
            self.pos += 1;
        }
        let target = if self.is_word("into") {
            self.pos += 1;
            self.parse_container()?.0
        } else {
            let same = expr_to_target(first.clone());
            same.ok_or_else(|| self.err_here("Expected into and a container here"))?
        };
        let name = match word {
            "union" => UNION,
            "intersect" => INTERSECT,
            "difference" => DIFFERENCE,
            _ => SYMMETRIC,
        };
        Ok(Some(StmtKind::Put {
            value: Expr::Call {
                name: name.to_string(),
                args: vec![first, second, Expr::Literal(deep.to_string())],
            },
            target: Some((Placement::Into, target)),
        }))
    }

    /// An unquoted play sentence from here to the end of the line (SND-5):
    /// only words and numbers, which the lexer kept whole on a `play` line
    /// (`c#4q.`). Tokens with no space between them are one note (`60q`).
    /// Not a sentence: quoted text, parentheses, operators, or one word
    /// that isn't a note, which is a variable holding notes.
    fn play_sentence(&mut self) -> Option<String> {
        let start = self.pos;
        let mut end = start;
        while let Some(t) = self.tokens.get(end) {
            match t.kind {
                TokenKind::Word(_) | TokenKind::Number(_) => end += 1,
                TokenKind::Newline => break,
                _ => return None,
            }
        }
        let mut text = String::new();
        let mut words = 0;
        for (i, t) in self.tokens[start..end].iter().enumerate() {
            let glued = i > 0 && {
                let prev = &self.tokens[start + i - 1];
                prev.line == t.line && prev.col + prev.len == t.col
            };
            if i > 0 && !glued {
                text.push(' ');
                words += 1;
            }
            match &t.kind {
                TokenKind::Word(w) | TokenKind::Number(w) => text.push_str(w),
                _ => {}
            }
        }
        if end == start || (words == 0 && !crate::music::is_note(&text)) {
            return None;
        }
        self.pos = end;
        Some(text)
    }

    /// Does a handler start here? `on`, `command`, `function`, `getProp`,
    /// or `setProp` and a name; the first three may follow `private`, as in
    /// LiveCode (HND-19).
    fn at_handler_start(&self) -> bool {
        let private = self.is_word("private");
        let k = usize::from(private);
        let handler_word = ["on", "command", "function"]
            .iter()
            .any(|w| self.is_word_at(k, w))
            || (!private && (self.is_word("getprop") || self.is_word("setprop")));
        handler_word && self.word_at(k + 1).is_some()
    }

    fn parse_handler(&mut self) -> Result<HandlerDef, XtError> {
        let line = self.current_line();
        // `private command f`, `private function f` (HND-19): only code in
        // the same script can call it.
        let private = self.is_word("private");
        if private {
            self.pos += 1;
        }
        let is_function = self.is_word("function");
        let prop = if self.is_word("getprop") {
            Some(PropHandler::Get)
        } else if self.is_word("setprop") {
            Some(PropHandler::Set)
        } else {
            None
        };
        self.pos += 1; // `on` (or `command`), `function`, `getProp`, or `setProp`
        let name = self.take_word()?;

        // Parameter names may be separated by commas, spaces, or both (spec HND-11).
        let mut params = Vec::new();
        // `setProp mySet[pKey] pValue` (PRP-11): a property handler for the
        // keys of a property set names the key in brackets.
        let keyed = prop.is_some() && self.is_op("[");
        if keyed {
            self.pos += 1;
            params.push(self.take_word()?);
            if !self.is_op("]") {
                return Err(
                    self.err_here("Expected ']' after the key's name: setProp mySet[pKey] pValue")
                );
            }
            self.pos += 1;
        }
        loop {
            if self.is_op(",") {
                self.pos += 1;
                continue;
            }
            // `@pVar`: a reference parameter (HND-16). The name is kept
            // with its `@`, so the VM knows to copy the value back.
            if self.is_op("@") {
                self.pos += 1;
                let w = self.take_word()?;
                params.push(format!("@{w}"));
                continue;
            }
            match self.word_at(0).map(|w| w.to_string()) {
                Some(w) => {
                    self.pos += 1;
                    params.push(w);
                }
                None => break,
            }
        }
        self.expect_line_end()?;

        let start = self.pos;
        let mut read = self.handler_body(&name);
        // OpenXTalk ends an `if` at a one-line `else if`, with no `end if`
        // (CTL-18). Ours wants one, so a handler that doesn't read our way
        // is read again that way.
        if read.is_err() && self.lenient && !self.else_if_ends {
            let after = self.pos;
            self.pos = start;
            self.else_if_ends = true;
            let again = self.handler_body(&name);
            self.else_if_ends = false;
            if again.is_ok() {
                read = again;
            } else {
                self.pos = after;
            }
        }
        let body = read?;
        Ok(HandlerDef {
            name,
            private,
            is_function,
            prop,
            params,
            keyed,
            body,
            line,
        })
    }

    /// A handler's statements and its `end` line.
    fn handler_body(&mut self, name: &str) -> Result<Vec<Stmt>, XtError> {
        let saved = (self.loop_depth, self.switch_depth);
        (self.loop_depth, self.switch_depth) = (0, 0);
        // A handler's own constants end with it (CST-1).
        let script_constants = self.constants.clone();
        let body = self.parse_block();
        self.constants = script_constants;
        (self.loop_depth, self.switch_depth) = saved;
        let body = body?;
        self.expect_end_word(name)?;
        // `end menuPick which`: OpenXTalk takes no notice of words there.
        while self.lenient && self.word_at(0).is_some() {
            self.pos += 1;
        }
        self.expect_line_end()?;
        Ok(body)
    }

    /// `switch [expr]`, then `case <expr>` and `default` sections, then
    /// `end switch` (CTL-9). With no subject, each case is a condition.
    fn parse_switch(&mut self, line: usize) -> Result<Stmt, XtError> {
        self.pos += 1;
        let subject = if self.is_line_end() {
            None
        } else {
            Some(self.parse_expr()?)
        };
        self.expect_line_end()?;
        self.switch_depth += 1;
        let mut cases = Vec::new();
        let mut seen_default = false;
        let outcome = loop {
            self.skip_newlines();
            if self.at_end() {
                break Err(self.incomplete("Missing 'end switch'"));
            }
            if self.is_word("end") {
                break self.expect_end_word("switch");
            }
            let value = if self.is_word("case") {
                self.pos += 1;
                match self.parse_expr() {
                    Ok(e) => Some(e),
                    Err(e) => break Err(e),
                }
            } else if self.is_word("default") {
                if seen_default {
                    break Err(self.err_here("A switch can only have one 'default'"));
                }
                seen_default = true;
                self.pos += 1;
                None
            } else {
                break Err(self.err_here("Expected 'case', 'default', or 'end switch' here"));
            };
            if let Err(e) = self.expect_line_end() {
                break Err(e);
            }
            match self.parse_block() {
                Ok(body) => cases.push((value, body)),
                Err(e) => break Err(e),
            }
        };
        self.switch_depth -= 1;
        outcome?;
        self.expect_line_end()?;
        Ok(Stmt {
            line,
            kind: StmtKind::Switch { subject, cases },
        })
    }

    /// After the word `url`: does a url value follow (URL-1)? A string,
    /// a parenthesis, or a variable name; not an operator or a word that
    /// ends the expression, so `put url into x` still means a variable.
    fn url_follows(&self) -> bool {
        self.url_follows_at(1)
    }

    /// `url_follows`, for the word `url` at `offset - 1`.
    fn url_follows_at(&self, offset: usize) -> bool {
        match self.tokens.get(self.pos + offset).map(|t| &t.kind) {
            Some(TokenKind::Str(_)) => true,
            Some(TokenKind::Op(o)) => o == "(",
            Some(TokenKind::Word(w)) => {
                !self.operator_at(offset)
                    && !matches!(
                        w.to_lowercase().as_str(),
                        "into" | "after" | "before" | "then" | "else" | "of" | "to" | "in" | "with"
                    )
            }
            _ => false,
        }
    }

    /// `with visual [effect] <effect>` at the end of a `go` or `unlock
    /// screen`, read into its plain form (VFX-1).
    fn with_visual_effect(&mut self) -> Result<Option<Effect>, XtError> {
        if self.is_word("with") && self.is_word_at(1, "visual") {
            self.pos += 2;
        } else if self.lenient
            && self.is_word("with")
            && self
                .word_at(1)
                .is_some_and(|w| crate::effects::parse(w).is_ok() || w.eq_ignore_ascii_case("barn"))
        {
            // `unlock screen with push right`: `visual effect` left out
            // (TOL-9).
            self.pos += 1;
        } else if self.is_word("with") && self.word_at(1).is_some_and(|w| self.holds_value(w)) {
            // VFX-13: `unlock screen with theEffect`, the effect in a
            // variable, as OXT-Beyond 9.7.1 compiles it (2026-12-24).
            self.pos += 1;
        } else {
            return Ok(None);
        }
        self.read_effect().map(Some)
    }

    /// VFX-11, VFX-13: whether a bare word in an effect is a value: `it`,
    /// or a variable the script uses before this point.
    fn holds_value(&self, word: &str) -> bool {
        word.eq_ignore_ascii_case("it")
            || self.tokens[..self.pos]
                .iter()
                .any(|t| matches!(&t.kind, TokenKind::Word(u) if u.eq_ignore_ascii_case(word)))
    }

    /// An effect, to the end of the line (VFX-1). One worked out when the
    /// script runs is an expression, then plain words: `tEffect very fast`
    /// (VFX-11). A bare word counts as a variable only if the script uses it
    /// earlier (`put ... into tEffect`), so a typo such as `dissolv` is still
    /// caught here.
    fn read_effect(&mut self) -> Result<Effect, XtError> {
        while self.is_word("visual") || self.is_word("effect") {
            self.pos += 1;
        }
        let start = self.pos;
        let text = self.rest_of_line_words();
        let error = match crate::effects::parse(&text) {
            Ok(effect) => return Ok(Effect::Fixed(effect)),
            Err(e) => self.err_here(e.message),
        };
        let joined = self.tokens[start..self.pos]
            .iter()
            .any(|t| matches!(&t.kind, TokenKind::Op(o) if o.starts_with('&')));
        let (quoted, computed) = match self.tokens.get(start).map(|t| &t.kind) {
            Some(TokenKind::Str(_)) => (true, joined),
            Some(TokenKind::Op(o)) => (false, o == "("),
            Some(TokenKind::Word(w)) => {
                let used =
                    |t: &Token| matches!(&t.kind, TokenKind::Word(u) if u.eq_ignore_ascii_case(w));
                let value = ["it", "the", "my"]
                    .iter()
                    .any(|v| w.eq_ignore_ascii_case(v));
                (
                    false,
                    value || joined || self.tokens[..start].iter().any(used),
                )
            }
            _ => (false, false),
        };
        if computed {
            let end = self.pos;
            self.pos = start;
            if let Ok(name) = self.parse_expr() {
                let words = self.rest_of_line_words();
                return Ok(Effect::Computed(Box::new(name), words));
            }
            self.pos = end;
        }
        // VFX-13: in a HyperCard stack, a variable among the words is its
        // value, as HyperCard reads them: `wipe whichWay`. OXT doesn't
        // compile that ("not a visual name").
        if self.hc_words {
            let end = self.pos;
            let mut parts = Vec::new();
            let mut any = false;
            for i in start..end {
                let (text, var) = match &self.tokens[i].kind {
                    TokenKind::Word(w) => {
                        self.pos = i;
                        let var = !w.eq_ignore_ascii_case("visual") && self.holds_value(w);
                        (w.clone(), var)
                    }
                    TokenKind::Number(n) => (n.clone(), false),
                    TokenKind::Str(s) => (s.clone(), false),
                    _ => {
                        any = false;
                        break;
                    }
                };
                any |= var;
                parts.push(if var {
                    Expr::Var(text)
                } else {
                    Expr::Literal(text)
                });
            }
            self.pos = end;
            if any {
                let joined = parts.into_iter().reduce(|left, right| Expr::Binary {
                    op: BinOp::ConcatSpace,
                    left: Box::new(left),
                    right: Box::new(right),
                });
                if let Some(name) = joined {
                    return Ok(Effect::Computed(Box::new(name), String::new()));
                }
            }
        }
        // In lenient reading, an unknown effect in quotes plays as plain
        // instead of stopping the script from loading (TOL-9).
        if self.lenient && quoted {
            return Ok(Effect::Fixed("plain".to_string()));
        }
        Err(error)
    }

    /// The words to the end of the line, joined by spaces.
    fn rest_of_line_words(&mut self) -> String {
        let mut words = Vec::new();
        while !self.is_line_end() {
            match &self.tokens[self.pos].kind {
                TokenKind::Word(w) => words.push(w.clone()),
                TokenKind::Number(n) => words.push(n.clone()),
                TokenKind::Str(s) => words.push(s.clone()),
                TokenKind::Op(o) => words.push(o.clone()),
                TokenKind::Newline => break,
            }
            self.pos += 1;
        }
        words.join(" ")
    }

    /// An optional unit of time after an amount: seconds, ticks (a 60th of
    /// a second, the default), milliseconds, or microseconds (SYN-2).
    fn parse_time_unit(&mut self) -> WaitUnit {
        let unit = match self.word_at(0).map(str::to_lowercase).as_deref() {
            Some("seconds" | "second" | "secs" | "sec") => WaitUnit::Seconds,
            Some("ticks" | "tick") => WaitUnit::Ticks,
            Some("milliseconds" | "millisecond" | "millisecs" | "millisec" | "ms") => {
                WaitUnit::Milliseconds
            }
            Some(w) if is_microseconds_word(w) => WaitUnit::Microseconds,
            _ => return WaitUnit::Ticks,
        };
        self.pos += 1;
        unit
    }

    /// Parse statements until a line starts with `end` or `else`.
    /// C-2 (audit 2026-12-13), LIM-1: run `inner` one level deeper, or say the
    /// script is nested too deeply. The parser calls itself for each
    /// parenthesis, `not`, `-`, and block, and with no limit about 180
    /// parentheses used up the browser engine's stack and stopped it,
    /// losing unsaved work; an error the script's author can read is better.
    fn nested<T>(
        &mut self,
        inner: impl FnOnce(&mut Self) -> Result<T, XtError>,
    ) -> Result<T, XtError> {
        if self.nesting >= MAX_NESTING {
            return Err(self.err_here(format!(
                "This is nested too deeply (more than {MAX_NESTING} levels of parentheses or blocks)"
            )));
        }
        self.nesting += 1;
        let result = inner(self);
        self.nesting -= 1;
        result
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, XtError> {
        self.nested(Self::parse_block_inner)
    }

    fn parse_block_inner(&mut self) -> Result<Vec<Stmt>, XtError> {
        let mut stmts = Vec::new();
        loop {
            self.skip_newlines();
            if self.at_end() {
                return Err(self.incomplete("This block is missing its 'end' line"));
            }
            if self.is_word("end") || self.is_word("else") || self.is_word("catch") {
                break;
            }
            if self.try_depth > 0 && self.is_word("finally") && self.is_line_end_at(1) {
                break;
            }
            if self.switch_depth > 0 && (self.is_word("case") || self.is_word("default")) {
                break;
            }
            stmts.push(self.parse_statement()?);
        }
        Ok(stmts)
    }

    // ----- statements ----------------------------------------------------

    /// Parse one statement, including the end of its line.
    fn parse_statement(&mut self) -> Result<Stmt, XtError> {
        let line = self.current_line();
        if self.is_word("end") || self.is_word("else") || self.is_word("catch") {
            let w = self.word_at(0).unwrap_or("").to_string();
            return Err(self.err_here(format!("Unexpected '{w}' here")));
        }
        if self.is_word("switch") {
            return self.parse_switch(line);
        }
        if self.is_word("break") && self.switch_depth > 0 && self.is_line_end_at(1) {
            self.pos += 1;
            self.expect_line_end()?;
            return Ok(Stmt {
                line,
                kind: StmtKind::Break,
            });
        }
        if self.is_word("try") {
            self.pos += 1;
            self.expect_line_end()?;
            self.try_depth += 1;
            let body = self.parse_block();
            self.try_depth -= 1;
            let body = body?;
            // `catch` and `finally` are both optional, as in LiveCode
            // (CTL-14): with no catch, an error in the body is ignored.
            let mut var = None;
            let mut catch_body = Vec::new();
            if self.is_word("catch") {
                self.pos += 1;
                var = if self.is_line_end() {
                    None
                } else {
                    Some(self.take_word()?)
                };
                self.expect_line_end()?;
                self.try_depth += 1;
                let block = self.parse_block();
                self.try_depth -= 1;
                catch_body = block?;
            }
            let mut finally_body = Vec::new();
            if self.is_word("finally") {
                self.pos += 1;
                self.expect_line_end()?;
                finally_body = self.parse_block()?;
            }
            if !self.is_word("end") {
                return Err(self.err_here("Expected 'catch', 'finally', or 'end try' here"));
            }
            self.expect_end_word("try")?;
            self.expect_line_end()?;
            return Ok(Stmt {
                line,
                kind: StmtKind::Try {
                    body,
                    var,
                    catch_body,
                    finally_body,
                },
            });
        }
        if self.is_word("if") {
            self.pos += 1;
            let (kind, block) = self.parse_if_tail()?;
            if block {
                self.expect_end_word("if")?;
            }
            self.expect_line_end()?;
            return Ok(Stmt { line, kind });
        }
        if self.is_word("repeat") {
            self.pos += 1;
            let kind = self.parse_repeat()?;
            return Ok(Stmt { line, kind });
        }
        let kind = self.parse_simple()?;
        self.check_unquoted_font(&kind)?;
        self.expect_line_end()?;
        Ok(Stmt { line, kind })
    }

    /// `set the textFont to New York`: a font name of more than one word
    /// must be quoted, so say so instead of "Unexpected word" (FNT-3). Only
    /// when a font property got one bare word and more words follow.
    fn check_unquoted_font(&self, kind: &StmtKind) -> Result<(), XtError> {
        let (prop, value) = match kind {
            StmtKind::Set { prop, value } => (prop, value),
            StmtKind::SetObjProp { prop, value, .. } => (prop, value),
            StmtKind::SetChunkProp { prop, value, .. } => (prop, value),
            _ => return Ok(()),
        };
        let Expr::Var(first) = value else {
            return Ok(());
        };
        let font_prop = prop.to_lowercase().ends_with("font");
        let more = matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Word(w)) if !w.eq_ignore_ascii_case("else"));
        if !(font_prop && more) {
            return Ok(());
        }
        let mut words = vec![first.clone()];
        let mut at = 0;
        while let Some(w) = self.word_at(at) {
            if w.eq_ignore_ascii_case("else") {
                break;
            }
            words.push(w.to_string());
            at += 1;
        }
        let name = words.join(" ");
        Err(self.err_here(format!(
            "A font name of more than one word needs quotes, as in \"{name}\""
        )))
    }

    /// After `if`: the condition and either the one-line or the block form.
    /// Returns true as the second value for the block form, whose `end if`
    /// the caller must consume.
    fn parse_if_tail(&mut self) -> Result<(StmtKind, bool), XtError> {
        let saved = std::mem::replace(&mut self.comma_values, true);
        let cond = self.parse_expr();
        self.comma_values = saved;
        let cond = cond?;
        // `then` may start the next line, as LiveCode allows (CTL-13), even
        // after comment or empty lines, as HyperCard allows (CTL-19).
        if self.is_newline() {
            let mut next = self.pos;
            while matches!(
                self.tokens.get(next).map(|t| &t.kind),
                Some(TokenKind::Newline)
            ) {
                next += 1;
            }
            if matches!(self.tokens.get(next).map(|t| &t.kind), Some(TokenKind::Word(w)) if w.eq_ignore_ascii_case("then"))
            {
                self.pos = next;
            }
        }
        if !self.is_word("then") {
            return Err(self.err_here("Expected 'then' here"));
        }
        self.pos += 1;

        if self.is_line_end() {
            // Block form.
            self.expect_line_end()?;
            let then_body = self.parse_block()?;
            let mut else_body = Vec::new();
            let mut needs_end = true;
            if self.is_word("else") {
                let else_line = self.current_line();
                self.pos += 1;
                if self.is_word("if") {
                    // `else if ...` continues the chain and shares the final
                    // `end if`, unless the chain ends with a one-line else
                    // after a block (CTL-16).
                    self.pos += 1;
                    self.closed_by_else = false;
                    let (kind, block) = self.parse_if_tail()?;
                    let closed = std::mem::take(&mut self.closed_by_else);
                    needs_end = block || !(closed || self.else_if_ends);
                    self.closed_by_else = !needs_end;
                    // A one-line `else if b then put 1` leaves the line
                    // break before the shared `end if`.
                    if needs_end {
                        self.skip_newlines();
                    }
                    else_body.push(Stmt {
                        line: else_line,
                        kind,
                    });
                } else if !self.is_line_end() {
                    // `else exit repeat` after a block: one statement, and
                    // the if ends there, with no `end if`, as HyperTalk and
                    // LiveCode read it (CTL-16).
                    let line = self.current_line();
                    else_body.push(Stmt {
                        line,
                        kind: self.parse_inline_statement()?,
                    });
                    self.closed_by_else = true;
                    return Ok((
                        StmtKind::If {
                            cond,
                            then_body,
                            else_body,
                        },
                        false,
                    ));
                } else {
                    self.expect_line_end()?;
                    else_body = self.parse_else_block()?;
                }
            }
            return Ok((
                StmtKind::If {
                    cond,
                    then_body,
                    else_body,
                },
                needs_end,
            ));
        }

        // One-line form: if cond then statement [else statement]
        let line = self.current_line();
        let then_stmt = Stmt {
            line,
            kind: self.parse_inline_statement()?,
        };
        let mut else_body = Vec::new();
        // HyperTalk also allows the `else` on the next line (CTL-7):
        //   if x then put 1
        //   else put 2
        // A line never starts with `else` otherwise, so looking ahead past
        // the line break is safe.
        let mut needs_end = false;
        if !self.is_word("else") && self.is_newline() {
            let save = self.pos;
            self.skip_newlines();
            if !self.is_word("else") {
                self.pos = save;
            }
        }
        if self.is_word("else") {
            let else_line = self.current_line();
            self.pos += 1;
            if self.is_word("if") {
                // `else if ...`: the chain goes on.
                self.pos += 1;
                let (kind, chained_end) = self.parse_if_tail()?;
                else_body.push(Stmt {
                    line: else_line,
                    kind,
                });
                needs_end = chained_end;
            } else if self.is_line_end() {
                // `else` alone: a block, closed by `end if`.
                self.expect_line_end()?;
                else_body = self.parse_else_block()?;
                needs_end = true;
            } else {
                let line = self.current_line();
                else_body.push(Stmt {
                    line,
                    kind: self.parse_inline_statement()?,
                });
            }
        }
        Ok((
            StmtKind::If {
                cond,
                then_body: vec![then_stmt],
                else_body,
            },
            needs_end,
        ))
    }

    /// The block after `else` alone on its line, up to `end if`. A second
    /// `else` alone on its line in it is skipped, and the block goes on,
    /// as OpenXTalk reads it (CTL-22, observed in OXT-Beyond 2026-12-17;
    /// MetaCard's Script Editor has one).
    fn parse_else_block(&mut self) -> Result<Vec<Stmt>, XtError> {
        let mut body = self.parse_block()?;
        while self.is_word("else") && self.is_line_end_at(1) {
            self.pos += 1;
            self.expect_line_end()?;
            body.extend(self.parse_block()?);
        }
        Ok(body)
    }

    /// The statement after `then` or `else` on the same line.
    fn parse_inline_statement(&mut self) -> Result<StmtKind, XtError> {
        // `if it is empty then break`, also before `else` (CTL-9).
        if self.is_word("break")
            && self.switch_depth > 0
            && (self.is_line_end_at(1) || self.is_word_at(1, "else"))
        {
            self.pos += 1;
            return Ok(StmtKind::Break);
        }
        if self.is_word("if") {
            self.pos += 1;
            let (kind, block) = self.parse_if_tail()?;
            // `if a then if b then`, a block, and `end if`: the inner `if`
            // is the block and owns the `end if`, as HyperCard reads it
            // (CTL-20).
            if block {
                self.expect_end_word("if")?;
            }
            return Ok(kind);
        }
        // `else repeat until ...`, its lines, and `end repeat`: a repeat
        // block may start after `then` or `else`, as in HyperCard (CTL-21).
        if self.is_word("repeat") {
            self.pos += 1;
            let kind = self.parse_repeat()?;
            // `parse_repeat` takes the line break after `end repeat`; a
            // statement here leaves it for the `if` that holds it.
            if self.pos > 0
                && matches!(
                    self.tokens.get(self.pos - 1).map(|t| &t.kind),
                    Some(TokenKind::Newline)
                )
            {
                self.pos -= 1;
            }
            return Ok(kind);
        }
        if self.is_word("try") {
            return Err(self.err_here("A 'try' block needs its own lines"));
        }
        let kind = self.parse_simple()?;
        self.check_unquoted_font(&kind)?;
        Ok(kind)
    }

    /// After `repeat`: the header, the body, and `end repeat`.
    fn parse_repeat(&mut self) -> Result<StmtKind, XtError> {
        let kind = if self.is_word("forever") {
            self.pos += 1;
            RepeatKind::Forever
        } else if self.is_line_end() {
            // A bare `repeat` repeats forever, as in LiveCode (CTL-11).
            RepeatKind::Forever
        } else if self.is_word("while") {
            self.pos += 1;
            RepeatKind::While(self.parse_expr()?)
        } else if self.is_word("until") {
            self.pos += 1;
            RepeatKind::Until(self.parse_expr()?)
        } else if self.is_word("with") {
            self.pos += 1;
            if self.word_at(0).is_some_and(is_constant) {
                return Err(self.err_here("That name is a constant and can't be a loop variable"));
            }
            let var = self.take_word()?;
            if !self.is_op("=") {
                return Err(self.err_here("Expected '=' here"));
            }
            self.pos += 1;
            let from = self.parse_expr()?;
            let down = if self.is_word("down") {
                self.pos += 1;
                true
            } else {
                false
            };
            if !self.is_word("to") {
                return Err(self.err_here("Expected 'to' here"));
            }
            self.pos += 1;
            let to = self.parse_expr()?;
            let step = if self.is_word("step") {
                self.pos += 1;
                Some(self.parse_expr()?)
            } else {
                None
            };
            RepeatKind::With {
                var,
                from,
                to,
                down,
                step,
            }
        } else if self.is_word("for") && self.is_word_at(1, "each") {
            // `repeat for each key k in a`, `repeat for each element e in a`
            self.pos += 2;
            let what = if self.is_word("key") {
                EachWhat::Key
            } else if self.is_word("element") {
                EachWhat::Element
            } else if let Some(kind) = self.word_at(0).and_then(chunk_kind_of) {
                EachWhat::Chunk(kind)
            } else {
                return Err(self.err_here(
                    "Expected key, element, line, word, item, or char here, as in: repeat for each line tLine in tText",
                ));
            };
            self.pos += 1;
            if self.word_at(0).is_some_and(is_constant) {
                return Err(self.err_here("That name is a constant and can't be a loop variable"));
            }
            let var = self.take_word()?;
            if !self.is_word("in") && !self.is_word("of") {
                return Err(
                    self.err_here("Expected 'in' here, as in: repeat for each key k in tArray")
                );
            }
            self.pos += 1;
            // `in a, b, c`: a comma list is one value (CTL-17).
            let of = self.parse_value_list()?;
            RepeatKind::Each { what, var, of }
        } else {
            if self.is_word("for") {
                self.pos += 1;
            }
            let count = self.parse_expr()?;
            if self.is_word("times") {
                self.pos += 1;
            }
            RepeatKind::Times(count)
        };
        self.expect_line_end()?;

        self.loop_depth += 1;
        let body = self.parse_block()?;
        self.loop_depth -= 1;

        self.expect_end_word("repeat")?;
        self.expect_line_end()?;
        Ok(StmtKind::Repeat { kind, body })
    }

    /// A statement that fits on one line, without consuming the end of the line.
    fn parse_simple(&mut self) -> Result<StmtKind, XtError> {
        let word = self.word_at(0).unwrap_or("").to_lowercase();
        match word.as_str() {
            "put" => {
                self.pos += 1;
                // A comma list is one value, as in LiveCode: `put x,y into tLoc`.
                let value = self.parse_value_list()?;
                // `put ... into url "file:x"`, `put ... after url ...` (URL-2)
                if (self.is_word("into") || self.is_word("after") || self.is_word("before"))
                    && self.is_word_at(1, "url")
                    && self.url_follows_at(2)
                {
                    if self.is_word("before") {
                        return Err(self.err_here("A url can be put into or after, not before"));
                    }
                    let append = self.is_word("after");
                    self.pos += 2;
                    let url = self.parse_primary()?;
                    return Ok(StmtKind::PutUrl { value, url, append });
                }
                // `put x into msg`, `put x after the message box` (MSG-2): the
                // message box, as a `put` with no container shows it.
                if self.is_word("into") || self.is_word("before") || self.is_word("after") {
                    if let Some(len) = self.message_box_at(1, true) {
                        if self.is_line_end_at(1 + len) || self.is_word_at(1 + len, "else") {
                            let current = Expr::The("messagebox".to_string());
                            let concat = |left, right| Expr::Binary {
                                op: BinOp::Concat,
                                left: Box::new(left),
                                right: Box::new(right),
                            };
                            let value = if self.is_word("after") {
                                concat(current, value)
                            } else if self.is_word("before") {
                                concat(value, current)
                            } else {
                                value
                            };
                            self.pos += 1 + len;
                            return Ok(StmtKind::Put {
                                value,
                                target: None,
                            });
                        }
                    }
                }
                // `put x into the clipboard`, as HyperCard stacks write it
                // (CPY-4): the clipboard's text, `the clipboardData["text"]`.
                if (self.is_word("into") || self.is_word("before") || self.is_word("after"))
                    && self.is_word_at(1, "the")
                    && self.is_word_at(2, "clipboard")
                    && self.is_line_end_at(3)
                {
                    let current = || Expr::TheKey {
                        name: "clipboardData".to_string(),
                        key: Box::new(Expr::Literal("text".to_string())),
                    };
                    let concat = |left, right| Expr::Binary {
                        op: BinOp::Concat,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                    let value = if self.is_word("after") {
                        concat(current(), value)
                    } else if self.is_word("before") {
                        concat(value, current())
                    } else {
                        value
                    };
                    self.pos += 3;
                    return Ok(StmtKind::SetTheKey {
                        prop: "clipboardData".to_string(),
                        key: Expr::Literal("text".to_string()),
                        value,
                    });
                }
                // `put tab into the selection`, `put x into the
                // selectedText` (SEL-6): replaces what is selected.
                if (self.is_word("into") || self.is_word("before") || self.is_word("after"))
                    && self.is_word_at(1, "the")
                    && ["selection", "selectedtext", "selectedchunk"]
                        .iter()
                        .any(|w| self.is_word_at(2, w))
                    && self.is_line_end_at(3)
                {
                    let placement = if self.is_word("into") {
                        Placement::Into
                    } else if self.is_word("before") {
                        Placement::Before
                    } else {
                        Placement::After
                    };
                    self.pos += 3;
                    return Ok(StmtKind::PutSelection { value, placement });
                }
                // `put ... into menu "Tools"` (MNU-6)
                if (self.is_word("into") || self.is_word("before") || self.is_word("after"))
                    && (self.is_word_at(1, "menu") || self.is_word_at(1, "menuitem"))
                {
                    let placement = if self.is_word("into") {
                        Placement::Into
                    } else if self.is_word("before") {
                        Placement::Before
                    } else {
                        Placement::After
                    };
                    self.pos += 1;
                    let (item, menu) = self.parse_menu_target()?;
                    // `with menuMsg`, as HyperCard writes it (MNU-18).
                    let messages = if self.is_word("with")
                        && ["menumessages", "menumessage", "menumsgs", "menumsg"]
                            .iter()
                            .any(|w| self.is_word_at(1, w))
                    {
                        self.pos += 2;
                        Some(self.parse_expr()?)
                    } else {
                        None
                    };
                    return Ok(StmtKind::Menu(MenuCmd::Put {
                        value,
                        placement,
                        item,
                        menu,
                        messages,
                    }));
                }
                let target = self.parse_put_target()?;
                Ok(StmtKind::Put { value, target })
            }
            // `push card`, `push this card`, `push card "Start"` (PSH-1):
            // the card's long id goes on the standard library's list. Only
            // with a card next, so a script's own `push` handler still runs.
            "push"
                if self.is_word_at(1, "card")
                    || self.is_word_at(1, "cd")
                    || (self.is_word_at(1, "this") || self.object_ordinal_at(1).is_some())
                        && (self.is_word_at(2, "card") || self.is_word_at(2, "cd")) =>
            {
                self.pos += 1;
                let bare = (self.is_word("card") || self.is_word("cd")) && self.is_line_end_at(1);
                let spec = if bare {
                    self.pos += 1;
                    ObjSpec::This(ObjKind::Card, None)
                } else {
                    match self.try_parse_object()? {
                        Some(spec) => spec,
                        None => return Err(self.err_here("Expected a card here")),
                    }
                };
                Ok(StmtKind::Call {
                    name: "xtPushCard".to_string(),
                    args: vec![Expr::Prop {
                        name: "long id".to_string(),
                        of: spec,
                    }],
                })
            }
            // `pop card` goes to the card pushed last; `pop card into x`
            // (before, after) puts its long id there instead (PSH-2).
            "pop" if self.is_word_at(1, "card") || self.is_word_at(1, "cd") => {
                self.pos += 2;
                if self.is_line_end() || self.is_word("else") {
                    return Ok(StmtKind::Call {
                        name: "xtPopCardGo".to_string(),
                        args: Vec::new(),
                    });
                }
                let value = Expr::Call {
                    name: "xtPopCard".to_string(),
                    args: Vec::new(),
                };
                let target = self.parse_put_target()?;
                if target.is_none() {
                    return Err(self.err_here("Expected into, before, or after here"));
                }
                Ok(StmtKind::Put { value, target })
            }
            // `enable menu "Tools"`, `disable menuItem 2 of menu "Tools"`
            // (MNU-7); only with `menu` or `menuItem` next, so handlers with
            // these names still work.
            "enable" | "disable"
                if self.is_word_at(1, "menu") || self.is_word_at(1, "menuitem") =>
            {
                self.pos += 1;
                let (item, menu) = self.parse_menu_target()?;
                Ok(StmtKind::Menu(MenuCmd::Enable {
                    on: word == "enable",
                    item,
                    menu,
                }))
            }
            // `edit [the] script of <object>` (IDE-6, HyperCard 1.0 and
            // OpenXTalk): opens the object's script in the Script Editor,
            // the IDE library's `xtEditScript`, which can be overridden. A
            // handler of a script's own named `edit` is still called when
            // `script of` doesn't follow.
            "edit"
                if self.is_word_at(1, "script") && self.is_word_at(2, "of")
                    || self.is_word_at(1, "the")
                        && self.is_word_at(2, "script")
                        && self.is_word_at(3, "of") =>
            {
                self.pos += if self.is_word_at(1, "the") { 4 } else { 3 };
                // An object, or a value holding a reference to one (`edit
                // the script of tObj`): xtEditScript takes its long id.
                let target = match self.try_parse_object()? {
                    Some(spec) => Expr::Prop {
                        name: "long id".to_string(),
                        of: spec,
                    },
                    None => self.parse_expr()?,
                };
                Ok(StmtKind::Call {
                    name: "xtEditScript".to_string(),
                    args: vec![target],
                })
            }
            // `doMenu "Copy"`, `doMenu "Copy", "Edit"` (MNU-9)
            "domenu" if !self.is_line_end_at(1) => {
                self.pos += 1;
                let item = self.parse_menu_item_name()?;
                let menu = if self.is_op(",") {
                    self.pos += 1;
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                Ok(StmtKind::Menu(MenuCmd::DoMenu { item, menu }))
            }
            "get" => {
                self.pos += 1;
                // A comma list is one value, as `put` takes it (SET-1).
                Ok(StmtKind::Get(self.parse_value_list()?))
            }
            "return" => {
                self.pos += 1;
                if self.args_done(None) {
                    Ok(StmtKind::Return(None))
                } else {
                    let value = self.parse_value_list()?;
                    // HND-18: LiveCode's and OpenXTalk's `return x for
                    // error` and `return x for value`.
                    if self.is_word("for")
                        && (self.is_word_at(1, "error") || self.is_word_at(1, "value"))
                    {
                        let error = self.is_word_at(1, "error");
                        self.pos += 2;
                        return Ok(StmtKind::ReturnFor { value, error });
                    }
                    Ok(StmtKind::Return(Some(value)))
                }
            }
            "exit" => {
                self.pos += 1;
                if self.is_word("repeat") {
                    if self.loop_depth == 0 {
                        return Err(
                            self.err_here("'exit repeat' can only be used inside a repeat loop")
                        );
                    }
                    self.pos += 1;
                    Ok(StmtKind::Exit(ExitKind::Repeat))
                } else if self.is_word("to") {
                    self.pos += 1;
                    // `exit to HyperCard`, `exit to MetaCard`, and the
                    // other products' names mean `exit to top` (CTL-12).
                    if self.is_word("top")
                        || self.is_word("hypercard")
                        || self.is_word("metacard")
                        || self.is_word("revolution")
                        || self.is_word("livecode")
                    {
                        self.pos += 1;
                        Ok(StmtKind::Exit(ExitKind::ToTop))
                    } else {
                        Err(self.err_here("Expected 'top' here"))
                    }
                } else {
                    // `exit handlerName`, or `exit "handlerName"` as some
                    // scripts write it.
                    if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Str(_))) {
                        self.pos += 1;
                    } else {
                        self.take_word()?;
                    }
                    Ok(StmtKind::Exit(ExitKind::Handler))
                }
            }
            "next" => {
                self.pos += 1;
                if !self.is_word("repeat") {
                    return Err(self.err_here("Expected 'repeat' after 'next'"));
                }
                if self.loop_depth == 0 {
                    return Err(
                        self.err_here("'next repeat' can only be used inside a repeat loop")
                    );
                }
                self.pos += 1;
                Ok(StmtKind::NextRepeat)
            }
            // `local a, b = 5` (VAR-1); only when a name follows, so a
            // handler named `local` can still be called with no arguments.
            "local" if self.word_at(1).is_some() => {
                self.pos += 1;
                let mut names = Vec::new();
                loop {
                    if self.word_at(0).is_some_and(is_constant) {
                        return Err(
                            self.err_here("That name is a constant and can't be a variable")
                        );
                    }
                    let name = self.take_word()?;
                    let init = if self.is_op("=") {
                        self.pos += 1;
                        Some(self.parse_expr()?)
                    } else {
                        None
                    };
                    names.push((name, init));
                    if self.is_op(",") {
                        self.pos += 1;
                        // `local a, b,`: a comma at the end of the line
                        // is left over from editing, and ends the list (VAR-3).
                        if self.is_line_end() {
                            break;
                        }
                        continue;
                    }
                    break;
                }
                Ok(StmtKind::Local(names))
            }
            "global" => {
                self.pos += 1;
                let mut names = Vec::new();
                loop {
                    if self.is_op(",") {
                        self.pos += 1;
                        continue;
                    }
                    match self.word_at(0).map(|w| w.to_string()) {
                        Some(w) => {
                            self.pos += 1;
                            names.push(w);
                        }
                        None => break,
                    }
                }
                if names.is_empty() {
                    return Err(self.err_here("Expected a variable name here"));
                }
                Ok(StmtKind::Global(names))
            }
            "wait" => {
                self.pos += 1;
                let kind = if self.is_word("until") {
                    self.pos += 1;
                    WaitKind::Until(self.parse_expr()?)
                } else if self.is_word("while") {
                    self.pos += 1;
                    WaitKind::While(self.parse_expr()?)
                } else {
                    if self.is_word("for") {
                        self.pos += 1;
                    }
                    let amount = self.parse_expr()?;
                    let unit = self.parse_time_unit();
                    WaitKind::For(amount, unit)
                };
                // `with messages` (LiveCode, CTL-14): the person's clicks
                // and other events are handled while the script waits;
                // without it they wait for the script, as in LiveCode.
                if self.is_word("with") && self.is_word_at(1, "messages") {
                    self.pos += 2;
                    return Ok(StmtKind::WaitWithMessages(kind));
                }
                Ok(StmtKind::Wait(kind))
            }
            "add" => {
                self.pos += 1;
                let operand = self.parse_expr()?;
                if !self.is_word("to") {
                    return Err(self.err_here("Expected 'to' here"));
                }
                self.pos += 1;
                let (target, _, _) = self.parse_container()?;
                Ok(arithmetic_put(target, BinOp::Add, operand))
            }
            // `filter [lines | items | keys | elements of] <source>
            // with|without|matching|not matching [wildcard | regex]
            // [pattern] <pattern> [into <container>]`, or `where
            // <expression>` for the test (FLT-1 to FLT-4). A command only when that shape follows, so a handler
            // named `filter` still works.
            "filter" if !self.is_line_end_at(1) => {
                let start = self.pos;
                self.pos += 1;
                match self.parse_filter()? {
                    Some(stmt) => Ok(stmt),
                    None => {
                        self.pos = start;
                        self.parse_call_or_eval()
                    }
                }
            }
            "relayer" if !self.is_line_end_at(1) => {
                let start = self.pos;
                match self.parse_relayer()? {
                    Some(stmt) => Ok(stmt),
                    None => {
                        self.pos = start;
                        self.parse_call_or_eval()
                    }
                }
            }
            // `constant kName = "value", kMax = 10` (CST-1): a name that
            // reads as its value from here to the end of the handler, or of
            // the script when outside handlers, and can't be changed.
            "constant" if self.word_at(1).is_some() && self.is_op_at(2, "=") => {
                self.pos += 1;
                loop {
                    let name = self.take_word()?;
                    if is_constant(&name) {
                        return Err(self.err_here("That name is already a constant"));
                    }
                    if !self.is_op("=") {
                        return Err(self.err_here("Expected '=' here, as in: constant kMax = 10"));
                    }
                    self.pos += 1;
                    let value = self.parse_constant_value()?;
                    self.constants.insert(name.to_lowercase(), value);
                    if !self.is_op(",") {
                        break;
                    }
                    self.pos += 1;
                }
                Ok(StmtKind::Nothing)
            }
            // `replace "a" with "b" in tText` (TXT-1): a command only when
            // `with` follows the first expression, so a handler named
            // `replace` still works.
            "replace" => {
                let start = self.pos;
                self.pos += 1;
                let old = self.parse_expr();
                if old.is_err() || !self.is_word("with") {
                    self.pos = start;
                    return self.parse_call_or_eval();
                }
                let old = old?;
                self.pos += 1;
                let new = self.parse_expr()?;
                // OpenXTalk takes `on` too, and real stacks have it.
                if !(self.is_word("in") || self.is_word("on")) {
                    return Err(self
                        .err_here("Expected 'in' here, as in: replace \"a\" with \"b\" in tText"));
                }
                self.pos += 1;
                let (target, _, _) = self.parse_container()?;
                let text = target_to_expr(&target);
                Ok(StmtKind::Put {
                    value: Expr::Replace {
                        text: Box::new(text),
                        old: Box::new(old),
                        new: Box::new(new),
                    },
                    target: Some((Placement::Into, target)),
                })
            }
            // `sort [lines | items of] tList [ascending | descending]
            // [text | numeric | international | datetime] [by <key>]`
            // (TXT-2).
            "sort" if !self.is_line_end_at(1) => {
                self.pos += 1;
                let mut kind = ChunkKind::Line;
                if self.is_word("lines") || self.is_word("items") {
                    if self.is_word("items") {
                        kind = ChunkKind::Item;
                    }
                    self.pos += 1;
                    if !self.is_prep() {
                        return Err(self.err_here("Expected 'of' here, as in: sort lines of tList"));
                    }
                    self.pos += 1;
                }
                let (target, _, _) = self.parse_container()?;
                let mut descending = false;
                let mut by = SortType::Text;
                loop {
                    match self.word_at(0).map(str::to_lowercase).as_deref() {
                        Some("ascending") => descending = false,
                        Some("descending") => descending = true,
                        Some("text" | "international") => by = SortType::Text,
                        Some("numeric") => by = SortType::Numeric,
                        Some("datetime") => by = SortType::DateTime,
                        _ => break,
                    }
                    self.pos += 1;
                }
                let key = if self.is_word("by") {
                    self.pos += 1;
                    Some(Box::new(self.parse_expr()?))
                } else {
                    None
                };
                let text = target_to_expr(&target);
                Ok(StmtKind::Put {
                    value: Expr::Sort {
                        text: Box::new(text),
                        kind,
                        descending,
                        by,
                        key,
                    },
                    target: Some((Placement::Into, target)),
                })
            }
            // `convert tDate [from <format> [and <format>]] to <format>
            // [and <format>]` (DAT-2). The `from` formats are accepted and
            // not needed: the engine recognizes every format it writes.
            "convert" if !self.is_line_end_at(1) => {
                self.pos += 1;
                let (target, _, _) = self.parse_container()?;
                if self.is_word("from") {
                    self.pos += 1;
                    self.parse_date_formats()?;
                }
                if !self.is_word("to") {
                    return Err(
                        self.err_here("Expected 'to' here, as in: convert tDate to long date")
                    );
                }
                self.pos += 1;
                let to = self.parse_date_formats()?;
                let text = target_to_expr(&target);
                Ok(StmtKind::Put {
                    value: Expr::Convert {
                        text: Box::new(text),
                        to,
                    },
                    target: Some((Placement::Into, target)),
                })
            }
            // `split tText by comma`, `split tText by return and ":"`, and
            // `combine` (ARR-10, ARR-11). They are commands only when `by`,
            // `using`, or `with` follows the container, so a handler named
            // `split` can still be called.
            "split" | "combine" => {
                let start = self.pos;
                self.pos += 1;
                let container = self.parse_container().ok();
                let delim_word =
                    self.is_word("by") || self.is_word("using") || self.is_word("with");
                let Some((target, _, _)) = container.filter(|_| delim_word) else {
                    self.pos = start;
                    return self.parse_call_or_eval();
                };
                self.pos += 1;
                // `split x by row`, `combine x with column` (DLM-2), as in
                // OpenXTalk: by the rowDelimiter or columnDelimiter.
                if (self.is_word("row") || self.is_word("column")) && self.is_line_end_at(1) {
                    let column = self.is_word("column");
                    self.pos += 1;
                    let current = Box::new(target_to_expr(&target));
                    let value = if word == "split" {
                        Expr::SplitTable {
                            text: current,
                            column,
                        }
                    } else {
                        Expr::CombineTable {
                            array: current,
                            column,
                        }
                    };
                    return Ok(StmtKind::Put {
                        value,
                        target: Some((Placement::Into, target)),
                    });
                }
                // Level 2 skips `and`, which separates the two delimiters.
                let primary = Box::new(self.parse_binary(2)?);
                let secondary = if self.is_word("and") {
                    self.pos += 1;
                    Some(Box::new(self.parse_binary(2)?))
                } else {
                    None
                };
                // `split tList by return as set` (ARR-12).
                let as_set = word == "split"
                    && secondary.is_none()
                    && self.is_word("as")
                    && self.is_word_at(1, "set");
                if as_set {
                    self.pos += 2;
                }
                let current = Box::new(target_to_expr(&target));
                let value = if word == "split" {
                    Expr::Split {
                        text: current,
                        primary,
                        secondary,
                        as_set,
                    }
                } else {
                    Expr::Combine {
                        array: current,
                        primary,
                        secondary,
                    }
                };
                Ok(StmtKind::Put {
                    value,
                    target: Some((Placement::Into, target)),
                })
            }
            // `rename file tOld to tNew` (SYS-2). A command only when `to`
            // follows the path, so a handler named rename still works.
            "rename" if !self.is_line_end_at(1) => {
                let start = self.pos;
                match self.parse_rename()? {
                    Some(stmt) => Ok(stmt),
                    None => {
                        self.pos = start;
                        self.parse_call_or_eval()
                    }
                }
            }
            // `union`, `intersect`, `difference`, and `symmetric difference`
            // of arrays (ARR-21). Commands only when `with` follows the
            // first array, so handlers with these names still work.
            "union" | "intersect" | "difference" | "symmetric"
                if !self.is_line_end_at(1)
                    && (word != "symmetric" || self.is_word_at(1, "difference")) =>
            {
                let start = self.pos;
                match self.parse_array_sets(&word)? {
                    Some(stmt) => Ok(stmt),
                    None => {
                        self.pos = start;
                        self.parse_call_or_eval()
                    }
                }
            }
            // `disable button "OK"`, `enable group "Pager"` (ENB-1), only
            // before an object; menus and their items are above (MNU-7).
            "enable" | "disable" if !self.is_line_end_at(1) => {
                let start = self.pos;
                self.pos += 1;
                match self.try_parse_object()? {
                    Some(target) if self.is_line_end() => Ok(StmtKind::SetObjProp {
                        prop: "enabled".to_string(),
                        target,
                        value: Expr::Var((word == "enable").to_string()),
                    }),
                    _ => {
                        self.pos = start;
                        self.parse_call_or_eval()
                    }
                }
            }
            // `hilite button "OK"` and its opposites (BTN-17), only before an
            // object, so handlers with these names still work.
            "hilite" | "highlight" | "unhilite" | "unhighlight" | "dehilite" | "dehighlight"
                if !self.is_line_end_at(1) =>
            {
                let start = self.pos;
                self.pos += 1;
                match self.try_parse_object()? {
                    Some(target) if self.is_line_end() => {
                        let on = !word.starts_with("un") && !word.starts_with("de");
                        Ok(StmtKind::SetObjProp {
                            prop: "hilite".to_string(),
                            target,
                            value: Expr::Var(on.to_string()),
                        })
                    }
                    _ => {
                        self.pos = start;
                        self.parse_call_or_eval()
                    }
                }
            }
            "subtract" => {
                self.pos += 1;
                // `subtract the width of button i from x` (CHK-10): here
                // `from` ends the operand, not `button i from x`.
                let was = self.from_ends_object;
                self.from_ends_object = true;
                let operand = self.parse_expr();
                self.from_ends_object = was;
                let operand = operand?;
                if !self.is_word("from") {
                    return Err(self.err_here("Expected 'from' here"));
                }
                self.pos += 1;
                let (target, _, _) = self.parse_container()?;
                Ok(arithmetic_put(target, BinOp::Sub, operand))
            }
            "multiply" | "divide" => {
                self.pos += 1;
                let (target, _, _) = self.parse_container()?;
                if !self.is_word("by") {
                    return Err(self.err_here("Expected 'by' here"));
                }
                self.pos += 1;
                let operand = self.parse_expr()?;
                let op = if word == "multiply" {
                    BinOp::Mul
                } else {
                    BinOp::Div
                };
                Ok(arithmetic_put(target, op, operand))
            }
            // `delete file tPath`, `delete folder tPath` (URL-9): only with
            // something after the word, as for `create folder`.
            "delete"
                if (self.is_word_at(1, "file") || self.is_word_at(1, "folder"))
                    && !self.is_line_end_at(2) =>
            {
                let folder = self.is_word_at(1, "folder");
                self.pos += 2;
                Ok(StmtKind::DeletePath {
                    path: self.parse_expr()?,
                    folder,
                })
            }
            // `delete url tAddress` (URL-13).
            "delete" if self.is_word_at(1, "url") && !self.is_line_end_at(2) => {
                self.pos += 2;
                Ok(StmtKind::DeleteUrl(self.parse_expr()?))
            }
            // `post tData to url tAddress` (URL-13); otherwise `post` is a
            // handler's name like any other.
            "post" if self.posts_to_url() => {
                self.pos += 1;
                let data = self.parse_expr()?;
                self.pos += 2; // `to url`, which posts_to_url found
                Ok(StmtKind::PostUrl {
                    data,
                    url: self.parse_expr()?,
                })
            }
            // `delete menu "Tools"`, `delete menuItem 2 of menu "Tools"` (MNU-5)
            "delete" if self.is_word_at(1, "menu") || self.is_word_at(1, "menuitem") => {
                self.pos += 1;
                let (item, menu) = self.parse_menu_target()?;
                Ok(StmtKind::Menu(MenuCmd::Delete { item, menu }))
            }
            // `clear` (SEL-20): what is selected goes, and not to the
            // clipboard; `clear button 1` is `delete button 1` (observed).
            "clear" if self.is_line_end_at(1) => {
                self.pos += 1;
                Ok(StmtKind::ClearSelected)
            }
            "delete" | "clear" if word == "delete" || self.clears_object()? => {
                self.pos += 1;
                // `delete variable a` / `delete variable a["k"]` (ARR-3).
                // `delete a["k"]` means the same: an element is no chunk.
                // `delete global g` and `delete local l` mean the same
                // (ARR-3), as in LiveCode.
                let says_variable =
                    (self.is_word("variable") || self.is_word("global") || self.is_word("local"))
                        && self.word_at(1).is_some();
                if says_variable {
                    self.pos += 1;
                }
                if says_variable || (self.word_at(0).is_some() && self.is_op_at(1, "[")) {
                    let (target, line, col) = self.parse_container()?;
                    return match target {
                        Target::Var(_) | Target::Element { .. } => Ok(StmtKind::DeleteVar(target)),
                        _ => Err(XtError::at(
                            line,
                            col,
                            "delete variable needs a variable or an element, such as: delete variable tArray[\"key\"]",
                        )),
                    };
                }
                // `delete the selection`, or `delete` alone: the selected
                // text of a field (SEL-6).
                if self.is_line_end()
                    || (self.is_word("the")
                        && self.is_word_at(1, "selection")
                        && self.is_line_end_at(2))
                {
                    if !self.is_line_end() {
                        self.pos += 2;
                    }
                    return Ok(StmtKind::PutSelection {
                        value: Expr::Literal(String::new()),
                        placement: Placement::Into,
                    });
                }
                if let Some(spec) = self.try_parse_object()? {
                    return Ok(StmtKind::DeleteObj(spec));
                }
                // `delete the selectedObjects`: each of them (SEL-8).
                let selected = [
                    "selectedobject",
                    "selectedobjects",
                    "selobj",
                    "selobjs",
                    "selectedgraphic",
                ];
                if self.is_word("the") && selected.iter().any(|w| self.is_word_at(1, w)) {
                    let spec = self.parse_object_operand()?;
                    return Ok(StmtKind::DeleteObj(spec));
                }
                let (target, line, col) = self.parse_container()?;
                if matches!(target, Target::Chunk { .. } | Target::Position { .. }) {
                    Ok(StmtKind::Delete(target))
                } else if let Target::Var(name) = target {
                    // `delete tObject`: the object the variable refers to,
                    // as LiveCode reads it (OBJ-23).
                    Ok(StmtKind::DeleteObj(ObjSpec::Value(Box::new(Expr::Var(
                        name,
                    )))))
                } else {
                    Err(XtError::at(
                        line,
                        col,
                        "delete needs a chunk, such as: delete word 2 of x",
                    ))
                }
            }
            "debugdo" if !self.is_line_end_at(1) => {
                self.pos += 1;
                Ok(StmtKind::DebugDo(self.parse_value_list()?))
            }
            "do" => {
                self.pos += 1;
                // A comma list is one text, as for `set` (DO-5).
                let script = self.parse_value_list()?;
                // `do tJS in widget "Browser"`: JavaScript in a browser
                // part, as LiveCode's browser widget takes it (JS-2).
                if self.is_word("in") {
                    self.pos += 1;
                    let target = Some(self.parse_object_operand()?);
                    return Ok(StmtKind::DoJavaScript { script, target });
                }
                if !self.is_word("as") {
                    // `do tScript`: xTalk statements (DO-1).
                    return Ok(StmtKind::DoScript(script));
                }
                self.pos += 1;
                // `do tJS as javascript [in control "x"]` (JS-1)
                if self.is_word("javascript") || self.is_word("js") {
                    self.pos += 1;
                    let target = if self.is_word("in") {
                        self.pos += 1;
                        Some(self.parse_object_operand()?)
                    } else {
                        None
                    };
                    return Ok(StmtKind::DoJavaScript { script, target });
                }
                // `as "AppleScript"`: the language's name in quotes, as
                // LiveCode scripts often write it (DO-4).
                if let Some(TokenKind::Str(name)) = self.tokens.get(self.pos).map(|t| &t.kind) {
                    let name = name.to_lowercase();
                    if name == "javascript" || name == "js" {
                        self.pos += 1;
                        return Ok(StmtKind::DoJavaScript {
                            script,
                            target: None,
                        });
                    }
                    if shell::is_shell_name(&name) {
                        self.pos += 1;
                        return Ok(StmtKind::Do {
                            script,
                            language: name,
                        });
                    }
                }
                if !self.word_at(0).is_some_and(shell::is_shell_name) {
                    return Err(self.err_here(
                        "Unknown language. Use javascript, or a shell: shell, sh, bash, zsh, dash, ksh, fish, csh, tcsh, powershell, pwsh, or cmd",
                    ));
                }
                let language = self.take_word()?.to_lowercase();
                Ok(StmtKind::Do { script, language })
            }
            // `start using font file "x.ttf" [globally]` (FNT-8)
            "start" | "stop"
                if self.is_word_at(1, "using")
                    && self.is_word_at(2, "font")
                    && self.is_word_at(3, "file") =>
            {
                let start = self.is_word("start");
                self.pos += 4;
                let path = self.parse_expr()?;
                let globally = self.is_word("globally");
                if globally {
                    self.pos += 1;
                }
                Ok(StmtKind::UsingFont {
                    path,
                    start,
                    globally,
                })
            }
            // `start using file "x.xtpart"`, `stop using file ...` (PRT-7)
            // `start using stack "Lib"` (LIB-7)
            "start" | "stop" if self.is_word_at(1, "using") && !self.is_word_at(2, "file") => {
                let start = self.is_word("start");
                self.pos += 2;
                let target = self.parse_object_operand()?;
                Ok(StmtKind::UsingStack { target, start })
            }
            // `start editing group 1`, `stop editing [group 1]`: new parts go
            // in that group meanwhile (EDT-1).
            "start" | "stop" if self.is_word_at(1, "editing") => {
                let start = self.is_word("start");
                self.pos += 2;
                let target = if !self.is_line_end() && !self.is_word("else") {
                    Some(self.parse_object_operand()?)
                } else if start {
                    return Err(self.err_here("Expected a group to edit"));
                } else {
                    None
                };
                Ok(StmtKind::EditGroup { target, start })
            }
            // `choose (the short name of the target) tool` (TL-2), as
            // MetaCard's tools palette writes it: the tool's name worked out.
            "choose" if self.is_op_at(1, "(") => {
                self.pos += 1;
                let name = self.parse_primary()?;
                if !self.is_word("tool") {
                    return Err(self.err_here("Expected the word 'tool' after the tool's name"));
                }
                self.pos += 1;
                Ok(StmtKind::ChooseValue(name))
            }
            // `choose browse tool`, `choose pointer tool` (TL-1)
            "choose" if (1..4).any(|k| self.is_word_at(k, "tool")) => {
                self.pos += 1;
                let mut words = Vec::new();
                while !self.is_word("tool") {
                    words.push(self.take_word()?.to_lowercase());
                }
                self.pos += 1;
                Ok(StmtKind::Choose(format!("{} tool", words.join(" "))))
            }
            "start" | "stop" if self.is_word_at(1, "using") && self.is_word_at(2, "file") => {
                let start = self.is_word("start");
                self.pos += 3;
                let path = self.parse_expr()?;
                Ok(StmtKind::UsingFile { path, start })
            }
            // `stop playing [audioClip "x"]`, LiveCode's form of `play stop`
            // (SND-6). One sound plays at a time, so naming a clip stops
            // the sound that is playing.
            // `stop moving <object>` (MOV-2): the standard library's
            // xtStopMoving cancels its next step.
            "stop" if self.is_word_at(1, "moving") => {
                self.pos += 2;
                let Some(spec) = self.try_parse_object()? else {
                    return Err(
                        self.err_here("Expected an object here, as in: stop moving button 1")
                    );
                };
                Ok(StmtKind::Call {
                    name: "xtStopMoving".to_string(),
                    args: vec![Expr::Prop {
                        name: "long id".to_string(),
                        of: spec,
                    }],
                })
            }
            // REC-1, REC-3: recording; the standard library does the work
            // (stdlib/recording.xt). Statements only in these forms, so a
            // script's own `record` still works.
            "record" if self.is_word_at(1, "sound") && !self.is_line_end_at(2) => {
                self.pos += 2;
                let file = self.is_word("file");
                if file {
                    self.pos += 1;
                }
                let kind = if file { "file" } else { "clip" };
                let name = self.parse_expr()?;
                Ok(StmtKind::Call {
                    name: "xtRecordSound".to_string(),
                    args: vec![Expr::Literal(kind.to_string()), name],
                })
            }
            // REC-7: choices for the settings.
            "answer" if self.is_word_at(1, "record") && self.is_line_end_at(2) => {
                self.pos += 2;
                Ok(StmtKind::Call {
                    name: "xtAnswerRecord".to_string(),
                    args: Vec::new(),
                })
            }
            "stop" if self.is_word_at(1, "recording") => {
                self.pos += 2;
                Ok(StmtKind::Call {
                    name: "xtStopRecording".to_string(),
                    args: Vec::new(),
                })
            }
            "stop" if self.is_word_at(1, "playing") => {
                self.pos += 2;
                // `stop playing videoClip tName`, `stop playing vc tName`
                // (OXT's Dictionary, `stop [playing] videoClip|audioClip`):
                // a clip by its name, any expression.
                if self.is_clip_word(0) {
                    self.pos += 1;
                    if !self.is_line_end() {
                        self.parse_expr()?;
                    }
                } else if !self.is_line_end() {
                    self.parse_object_operand()?;
                }
                Ok(StmtKind::Play(PlayStmt::Stop))
            }
            // `start player "x"`, `stop player "x"` (PRT-11)
            "start" | "stop" if !self.is_word_at(1, "using") && self.word_at(1).is_some() => {
                let start = self.is_word("start");
                self.pos += 1;
                let target = self.parse_object_operand()?;
                Ok(StmtKind::StartStop { target, start })
            }
            // Images and their files (IMG-5 to IMG-11); the standard library
            // does the work (stdlib/images.xt). Each is a statement only in
            // its own form, so handlers of these names still work.
            "export" | "import" | "prepare" | "resolve" | "crop" | "flip" | "rotate"
                if self.image_command_next() =>
            {
                self.parse_image_command()
            }
            // `embed font file <path> [in <stack>]`, `remove font file <name>
            // [from <stack>]` (FNT-10): the standard library does the work.
            word @ ("embed" | "remove")
                if self.is_word_at(1, "font") && self.is_word_at(2, "file") =>
            {
                let (name, joint) = match word {
                    "embed" => ("xtEmbedFont", "in"),
                    _ => ("xtRemoveFont", "from"),
                };
                self.pos += 3;
                let path = self.parse_expr()?;
                let mut args = vec![path];
                if self.is_word(joint) {
                    self.pos += 1;
                    args.push(Expr::Prop {
                        name: "long id".to_string(),
                        of: self.parse_object_operand()?,
                    });
                }
                Ok(StmtKind::Call {
                    name: name.to_string(),
                    args,
                })
            }
            // `embed <object> from file <path>` (MED-7) and `reference
            // <object> from file <path>` (MED-8): only in this form, so
            // handlers of these names still work; `embed <object>` is one,
            // in the standard library, which does the work (media.xt).
            word @ ("embed" | "reference") if self.media_from().is_some() => {
                let name = if word == "embed" {
                    "xtEmbedFrom"
                } else {
                    "xtReference"
                };
                // `from` also means `of`, so the object would take it for
                // where it is. Read it as `into`, which ends the object.
                if let Some(at) = self.media_from() {
                    self.tokens[at].kind = TokenKind::Word("into".to_string());
                }
                self.pos += 1;
                let of = self.parse_object_operand()?;
                if !self.is_word("into") {
                    return Err(self.err_here("Expected from file and its path here"));
                }
                self.pos += 2;
                let path = self.parse_expr()?;
                let object = Expr::Prop {
                    name: "long id".to_string(),
                    of,
                };
                Ok(StmtKind::Call {
                    name: name.to_string(),
                    args: vec![object, path],
                })
            }
            // Packages (PKG-5, PKG-16): `load package|extension from
            // file|data <x> [with resource path <p>]` and `unload
            // package|extension <id>`, OpenXTalk's words and our own; the
            // standard library does the work (stdlib/packages.xt). Only in
            // these forms, so handlers named load or unload still work.
            "load"
                if (self.is_word_at(1, "extension") || self.is_word_at(1, "package"))
                    && self.is_word_at(2, "from") =>
            {
                self.pos += 3;
                let from = self.take_word()?.to_lowercase();
                if from != "file" && from != "data" {
                    return Err(XtError::new(
                        "Expected `from file` or `from data` after load extension",
                    ));
                }
                let what = self.parse_expr()?;
                let mut args = vec![Expr::Literal(from), what];
                if self.is_word("with")
                    && self.is_word_at(1, "resource")
                    && self.is_word_at(2, "path")
                {
                    self.pos += 3;
                    args.push(self.parse_expr()?);
                }
                Ok(StmtKind::Call {
                    name: "xtLoadPackage".to_string(),
                    args,
                })
            }
            // `load [url] <address> [with message <name>]`, `unload [url]
            // <address>` (URL-17, URL-18): calls, so a stack may have its
            // own `load`. Without `url`, `load x` is such a call anyway.
            "load" | "unload" if self.loads_url() => {
                self.pos += 1;
                if self.is_word("url") {
                    self.pos += 1;
                }
                let mut args = vec![self.parse_expr()?];
                if word == "load" && self.is_word("with") && self.is_word_at(1, "message") {
                    self.pos += 2;
                    args.push(self.parse_expr()?);
                }
                Ok(StmtKind::Call { name: word, args })
            }
            "unload"
                if (self.is_word_at(1, "extension") || self.is_word_at(1, "package"))
                    && !self.is_line_end_at(2) =>
            {
                self.pos += 2;
                let id = self.parse_expr()?;
                Ok(StmtKind::Call {
                    name: "xtUnloadPackage".to_string(),
                    args: vec![id],
                })
            }
            "create" if self.is_word_at(1, "menu") => {
                self.pos += 2;
                Ok(StmtKind::Menu(MenuCmd::Create(self.parse_primary()?)))
            }
            // `create folder tPath` (URL-5): only with something after
            // `folder`, so a part kind named `folder` would still be read.
            "create" if self.is_word_at(1, "folder") && !self.is_line_end_at(2) => {
                self.pos += 2;
                Ok(StmtKind::CreateFolder(self.parse_expr()?))
            }
            // `insert the script of me into front`, `remove script of me from
            // back` (LIB-8).
            word @ ("insert" | "remove")
                if self.is_word_at(1, "script")
                    || (self.is_word_at(1, "the") && self.is_word_at(2, "script")) =>
            {
                let insert = word == "insert";
                self.pos += if self.is_word_at(1, "the") { 3 } else { 2 };
                if !self.is_word("of") {
                    return Err(self.err_here("Expected \"of\" and an object"));
                }
                self.pos += 1;
                // `from` also means `of`, so the object would take `from back`
                // for where it is. Read it as `into`, which ends the object.
                let mut end = 0;
                while !self.is_line_end_at(end) {
                    end += 1;
                }
                if !insert && end > 2 && self.is_word_at(end - 2, "from") {
                    let at = self.pos + end - 2;
                    self.tokens[at].kind = TokenKind::Word("into".to_string());
                }
                let target = self.parse_object_operand()?;
                let front = self.is_word_at(1, "front");
                if !self.is_word("into") || !(front || self.is_word_at(1, "back")) {
                    let joint = if insert { "into" } else { "from" };
                    return Err(
                        self.err_here(format!("Expected \"{joint} front\" or \"{joint} back\""))
                    );
                }
                self.pos += 2;
                Ok(StmtKind::PathScript {
                    target,
                    front,
                    insert,
                })
            }
            // `place group "Nav" onto card 3`, `remove group "Nav" from card 3`
            // (OBJ-33). Only with a group next, so a handler named `place` or
            // `remove` still works.
            word @ ("place" | "remove") if matches!(self.object_kind_at(1), Some((k, _)) if crate::objects::is_group(k)) =>
            {
                let on = word == "place";
                let joint = if on { "onto" } else { "from" };
                self.pos += 1;
                let group = self.parse_object_operand()?;
                // `from` also means `of`, so the card was read as where the
                // group is, which is right too.
                if let ObjSpec::Find { of: Some(card), .. } = &group {
                    if !on {
                        let card = (**card).clone();
                        return Ok(StmtKind::PlaceGroup(group, card, on));
                    }
                }
                if !self.is_word(joint) {
                    return Err(self.err_here(format!("Expected \"{joint}\" and a card")));
                }
                self.pos += 1;
                let card = self.parse_object_operand()?;
                Ok(StmtKind::PlaceGroup(group, card, on))
            }
            // `reset the templateButton` (TPL-2); any other reset is a
            // handler's.
            "reset"
                if self.is_word_at(1, "the")
                    && self
                        .word_at(2)
                        .and_then(crate::objects::template_kind)
                        .is_some()
                    && self.is_line_end_at(3) =>
            {
                let kind = self.word_at(2).and_then(crate::objects::template_kind);
                self.pos += 3;
                match kind {
                    Some(kind) => Ok(StmtKind::ResetTemplate(kind)),
                    None => Err(self.err_here("Expected a template, such as the templateButton")),
                }
            }
            "create" => {
                self.pos += 1;
                // `create invisible button "x"`: made hidden (OBJ-22).
                // `inv` is its short form, as MetaCard's IDE writes it.
                let invisible =
                    (self.is_word("invisible") || self.is_word("inv")) && self.word_at(1).is_some();
                if invisible {
                    self.pos += 1;
                }
                let (kind, part) = match self.kind_or_part_at(0) {
                    Some((kind, false, part)) => (kind, part),
                    // Not known yet: a scripted kind, looked up when the
                    // script runs (PRT-2).
                    None if self.word_at(0).is_some_and(is_identifier)
                        && (self.is_line_end_at(1)
                            || matches!(
                                self.tokens.get(self.pos + 1).map(|t| &t.kind),
                                Some(TokenKind::Str(_))
                            )) =>
                    {
                        (ObjKind::Part, self.word_at(0).map(str::to_string))
                    }
                    _ => {
                        return Err(self.err_here(
                            "Expected a kind of object here: stack, background, card, group, button, field, scrollbar, image, graphic, or a kind a part definition made",
                        ))
                    }
                };
                self.pos += 1;
                // The name is optional: `create widget as pKind` (OXT-9).
                // It is any expression, `create graphic "Screen " & tN`
                // (OBJ-44), as in LiveCode; it ends at `in` or `as`.
                let name = if self.is_line_end() || self.is_prep() || self.is_word("as") {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                // `create widget "x" as "com.livecode.widget.svgpath"`: a
                // part that keeps the widget's kind (OXT-9), with `as`
                // before `in group "g"`, as OpenXTalk writes it, or after.
                let mut as_kind = None;
                if self.is_word("as") {
                    self.pos += 1;
                    as_kind = Some(self.parse_expr()?);
                }
                let parent = if self.is_prep() {
                    self.pos += 1;
                    Some(self.parse_object_operand()?)
                } else {
                    None
                };
                if as_kind.is_none() && self.is_word("as") {
                    self.pos += 1;
                    as_kind = Some(self.parse_expr()?);
                }
                Ok(StmtKind::Create {
                    invisible,
                    kind,
                    name,
                    parent,
                    part,
                    as_kind,
                })
            }
            "go" => {
                self.pos += 1;
                // `go invisible to stack "x"`, or `go inv stack "x"` as
                // MetaCard's IDE writes it: shown as usual for now (GO-2).
                if self.is_word("invisible") || self.is_word("inv") || self.is_word("visible") {
                    self.pos += 1;
                }
                if self.is_word("to") {
                    self.pos += 1;
                }
                // `go back`, `go forth 2 cards`, `go start card` (HIS-2,
                // HIS-3): in the cards visited.
                if let Some(step) = self.history_step() {
                    let one_way =
                        self.is_word("recent") || matches!(step, Step::Start | Step::Finish);
                    self.pos += 1;
                    let plain = one_way
                        || self.is_line_end()
                        || self.is_word("with")
                        || matches!(self.object_kind_at(0), Some((ObjKind::Card, _)));
                    let count = match plain {
                        true => None,
                        false => Some(self.parse_expr()?),
                    };
                    if matches!(self.object_kind_at(0), Some((ObjKind::Card, _))) {
                        self.pos += 1;
                    }
                    let effect = self.with_visual_effect()?;
                    return Ok(StmtKind::GoHistory(step, count, effect));
                }
                // `go next`, `go first`: a card, picked by position
                let bare = if self.object_kind_at(1).is_none()
                    && (self.is_line_end_at(1) || self.is_word_at(1, "with"))
                {
                    self.object_ordinal_at(0)
                } else {
                    None
                };
                let spec = match bare {
                    Some(sel) => {
                        self.pos += 1;
                        ObjSpec::Find {
                            kind: ObjKind::Card,
                            sel,
                            of: None,
                            part: None,
                            layer: None,
                        }
                    }
                    None => self.parse_object_operand()?,
                };
                // `go to card tCard - 1 of stack "x"`: arithmetic without
                // parentheses, in `go` only (GO-3), as observed in OpenXTalk.
                let sum = [("+", BinOp::Add), ("-", BinOp::Sub)];
                let sum = sum
                    .into_iter()
                    .find(|(o, _)| self.is_op(o))
                    .map(|(_, op)| op);
                let spec = match (spec, sum) {
                    (
                        ObjSpec::Find {
                            kind,
                            sel: ObjSel::At(left),
                            of: None,
                            part,
                            layer,
                        },
                        Some(op),
                    ) => {
                        self.pos += 1;
                        let right = Box::new(self.parse_primary()?);
                        ObjSpec::Find {
                            kind,
                            sel: ObjSel::At(Box::new(Expr::Binary { op, left, right })),
                            of: self.parse_object_of()?,
                            part,
                            layer,
                        }
                    }
                    (spec, _) => spec,
                };
                // `go to card "cd" & tName`: the name joined on without
                // parentheses (TOL-10).
                let spec = match spec {
                    ObjSpec::Find {
                        kind,
                        sel: ObjSel::At(name),
                        of: None,
                        part,
                        layer,
                    } if self.lenient && (self.is_op("&") || self.is_op("&&")) => {
                        let op = if self.is_op("&&") {
                            BinOp::ConcatSpace
                        } else {
                            BinOp::Concat
                        };
                        self.pos += 1;
                        let rest = self.parse_expr()?;
                        ObjSpec::Find {
                            kind,
                            sel: ObjSel::At(Box::new(Expr::Binary {
                                op,
                                left: name,
                                right: Box::new(rest),
                            })),
                            of: None,
                            part,
                            layer,
                        }
                    }
                    other => other,
                };
                // `go stack "x" in a new window`, as HyperCard stacks write it
                // (GO-4): each stack has its own window here already, so it
                // means the same as `go stack "x"`.
                if self.is_word("in") {
                    let article = usize::from(self.is_word_at(1, "a"));
                    if self.is_word_at(1 + article, "new") && self.is_word_at(2 + article, "window")
                    {
                        self.pos += 3 + article;
                    }
                }
                // `go stack "x" as modal` (WIN-2)
                if self.is_word("as") {
                    let mode = self.word_at(1).map(str::to_lowercase).unwrap_or_default();
                    if sheet_mode(&mode) != mode {
                        self.pos += 2; // WIN-48
                        self.sheet_or_drawer_place(&mode)?;
                        let mode = sheet_mode(&mode).to_string();
                        return Ok(StmtKind::StackMode { target: spec, mode });
                    }
                    if !crate::objects::MODES.contains(&mode.as_str()) {
                        return Err(self.err_here(
                            "Expected a mode after 'as': toplevel, modeless, palette, modal, popup, pulldown, or option",
                        ));
                    }
                    self.pos += 2;
                    return Ok(StmtKind::StackMode { target: spec, mode });
                }
                let effect = self.with_visual_effect()?;
                Ok(StmtKind::Go(spec, effect))
            }
            // `dispatch [function] "msg" [to obj] [with a, b]` (DSP-1)
            "dispatch" => {
                self.pos += 1;
                let function = self.is_word("function");
                if function || self.is_word("command") {
                    self.pos += 1;
                }
                let message = self.parse_expr()?;
                let target = if self.is_word("to") {
                    self.pos += 1;
                    Some(self.parse_object_operand()?)
                } else {
                    None
                };
                let mut args = Vec::new();
                if self.is_word("with") {
                    self.pos += 1;
                    loop {
                        args.push(self.parse_expr()?);
                        if !self.is_op(",") {
                            break;
                        }
                        self.pos += 1;
                    }
                }
                Ok(StmtKind::Dispatch {
                    function,
                    message,
                    target,
                    args,
                })
            }
            // `call "handler args" [of <object>]` (CAL-1), as OpenXTalk
            // writes it.
            "call" => {
                self.pos += 1;
                let message = self.parse_expr()?;
                let target = if self.is_word("of") {
                    self.pos += 1;
                    Some(self.parse_object_operand()?)
                } else {
                    None
                };
                Ok(StmtKind::CallHandler { message, target })
            }
            "send" => {
                self.pos += 1;
                let mut message = self.parse_expr()?;
                // `send "startDebug" && x, empty, y to card 1`: the values
                // after commas are more parameters, as if the message text
                // were joined with commas (HND-23, observed in OXT-Beyond
                // 2026-12-17; MetaCard's IDE has it).
                while self.is_op_at(0, ",") {
                    self.pos += 1;
                    let next = self.parse_expr()?;
                    let comma = Expr::Binary {
                        op: BinOp::Concat,
                        left: Box::new(message),
                        right: Box::new(Expr::Literal(",".to_string())),
                    };
                    message = Expr::Binary {
                        op: BinOp::Concat,
                        left: Box::new(comma),
                        right: Box::new(next),
                    };
                }
                // HND-31: without `to`, the message goes to the object whose
                // handler sends it, as OpenXTalk's dictionary has it
                // (HyperCard stacks write `send "tabKey"`).
                if self.is_line_end_at(0) || self.is_word("else") {
                    return Ok(StmtKind::Send {
                        message,
                        target: ObjSpec::Me,
                        delay: None,
                    });
                }
                if !self.is_word("to") {
                    return Err(
                        self.err_here("Expected 'to' here, as in: send mouseUp to button 1")
                    );
                }
                self.pos += 1;
                // HND-30: `send "show menuBar" to HyperCard`, HyperCard's way
                // past the stack's own handler of a command to the built-in
                // one. Built-in commands aren't on libreXTalk's message path,
                // so it is `do`.
                if self.is_word("hypercard")
                    && (self.is_line_end_at(1) || self.is_word_at(1, "else"))
                {
                    self.pos += 1;
                    return Ok(StmtKind::DoScript(message));
                }
                let target = self.parse_object_operand()?;
                // `send ... to ... in 2 seconds` (TMR-1)
                let delay = if self.is_word("in") {
                    self.pos += 1;
                    let amount = self.parse_expr()?;
                    Some((amount, self.parse_time_unit()))
                } else {
                    None
                };
                Ok(StmtKind::Send {
                    message,
                    target,
                    delay,
                })
            }
            // `select empty`, `select text of field 1`, `select [before |
            // after] char 2 to 5 of field 1` (SEL-1). Only with one of those
            // next, so a handler named `select` still works.
            "select"
                if self.is_word_at(1, "empty")
                    || self.is_word_at(1, "text")
                    || self.is_word_at(1, "before")
                    || self.is_word_at(1, "after")
                    || self.names_the_text(1)
                    || self.word_at(1).and_then(chunk_kind_of).is_some() =>
            {
                self.pos += 1;
                if self.is_word("empty") {
                    self.pos += 1;
                    return Ok(StmtKind::Select(None));
                }
                let point = if self.is_word("before") {
                    self.pos += 1;
                    Some(false)
                } else if self.is_word("after") {
                    self.pos += 1;
                    Some(true)
                } else {
                    None
                };
                // `select the text of field 1` (SEL-25).
                if self.names_the_text(0) {
                    self.pos += 1;
                }
                // `select before field "x"`: the same as `before text of`
                // (SEL-1).
                let names_text =
                    self.is_word("text") || self.word_at(0).and_then(chunk_kind_of).is_some();
                if point.is_some() && !names_text {
                    let field = self.parse_object_operand()?;
                    return Ok(StmtKind::Select(Some(SelectWhat {
                        chunk: None,
                        field,
                        point,
                    })));
                }
                // `select word 2 of line 3 of field 1`: a chunk within one.
                let save = self.pos;
                if let Some(target) = self.try_field_chunk()? {
                    if matches!(&target, Target::Chunk { of, .. } if matches!(**of, Target::Chunk { .. }))
                    {
                        return Ok(StmtKind::SelectChunk { target, point });
                    }
                }
                self.pos = save;
                let chunk = if self.is_word("text") {
                    self.pos += 1;
                    None
                } else {
                    let kind = self.word_at(0).and_then(chunk_kind_of).ok_or_else(|| {
                        self.err_here("Expected text, char, word, item, or line here")
                    })?;
                    self.pos += 1;
                    // `select line -1 of field 1`: from the end (CHK-12).
                    // A sum is fine, as in any chunk: `char a to a + 1 of`.
                    let from = self.selector(Self::parse_expr)?;
                    let to = if self.is_word("to") {
                        self.pos += 1;
                        Some(self.selector(Self::parse_expr)?)
                    } else {
                        None
                    };
                    Some((kind, from, to))
                };
                if !self.is_prep() {
                    return Err(
                        self.err_here("Expected 'of' here, as in: select word 2 of field 1")
                    );
                }
                self.pos += 1;
                // `select char 1 to 3 of the text of field 1` (SEL-25).
                if self.names_the_text(0) {
                    self.pos += 3;
                }
                let field = self.parse_object_operand()?;
                Ok(StmtKind::Select(Some(SelectWhat {
                    chunk,
                    field,
                    point,
                })))
            }
            // `select last line of button 1`, `select the first word of
            // field 1` (SEL-23). A chunk of anything else may name an
            // object, so it goes on below.
            "select"
                if {
                    let at = 1 + usize::from(self.is_word_at(1, "the"));
                    self.ordinal_at(at).is_some() && self.chunk_kind_at(at + 1).is_some()
                } && !defines_command(&self.tokens, "select") =>
            {
                self.pos += 1;
                match self.try_field_chunk()? {
                    Some(target) => Ok(StmtKind::SelectChunk {
                        target,
                        point: None,
                    }),
                    None => Ok(StmtKind::SelectObjects(self.parse_objects()?)),
                }
            }
            // `select button 1 and button 2` (SEL-8), unless the script has
            // its own `on select`.
            "select" if !self.is_line_end_at(1) && !defines_command(&self.tokens, "select") => {
                self.pos += 1;
                Ok(StmtKind::SelectObjects(self.parse_objects()?))
            }
            // `group button 1 and button 2`, `ungroup group 1`: without an
            // object, what is selected (GRP-1, GRP-2).
            "group" if !defines_command(&self.tokens, "group") => {
                self.pos += 1;
                Ok(StmtKind::Group(if self.is_line_end() {
                    Vec::new()
                } else {
                    self.parse_objects()?
                }))
            }
            "ungroup" if !defines_command(&self.tokens, "ungroup") => {
                self.pos += 1;
                Ok(StmtKind::Ungroup(self.parse_object_if_any()?))
            }
            "clone" if !self.is_line_end_at(1) && !defines_command(&self.tokens, "clone") => {
                self.pos += 1;
                let invisible = self.is_word("invisible") || self.is_word("inv");
                self.pos += usize::from(invisible);
                let object = self.parse_object_operand()?;
                let name = if self.is_word("as") {
                    self.pos += 1;
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                Ok(StmtKind::CloneObj {
                    object,
                    invisible,
                    name,
                })
            }
            word @ ("copy" | "cut") if !defines_command(&self.tokens, word) => {
                let cut = word == "cut";
                self.pos += 1;
                // `copy line 2 of field "f"`, `cut char 1 to 4 of field
                // "f"` (CPY-12, MetaCard's Script Editor): the chunk's text
                // goes on the clipboard as `set the clipboardData["text"]`
                // puts it there, and `cut` then deletes it.
                if self.word_at(0).and_then(chunk_kind_of).is_some() {
                    let line = self.current_line();
                    let (target, _, _) = self.parse_container()?;
                    let mut steps = vec![Stmt {
                        line,
                        kind: StmtKind::SetTheKey {
                            prop: "clipboardData".to_string(),
                            key: Expr::Literal("text".to_string()),
                            value: target_to_expr(&target),
                        },
                    }];
                    if cut {
                        steps.push(Stmt {
                            line,
                            kind: StmtKind::Delete(target),
                        });
                    }
                    return Ok(StmtKind::Seq(steps));
                }
                if self.is_word("text") {
                    return Err(self.err_here("libreXTalk can't copy text yet, only objects"));
                }
                let objects = if self.is_line_end() {
                    Vec::new()
                } else {
                    self.parse_objects()?
                };
                let to = if !cut && self.is_word("to") {
                    self.pos += 1;
                    Some(self.parse_object_operand()?)
                } else {
                    None
                };
                Ok(StmtKind::CopyObj { objects, to, cut })
            }
            "paste" if self.is_line_end_at(1) && !defines_command(&self.tokens, "paste") => {
                self.pos += 1;
                Ok(StmtKind::Paste)
            }
            // `grab me`, `grab button "x"` (EVT-21). Only with an object
            // next, so a handler named `grab` still works.
            "grab"
                if self.object_kind_at(1).is_some()
                    || self.is_word_at(1, "me")
                    || (self.is_word_at(1, "the") && self.is_word_at(2, "target")) =>
            {
                self.pos += 1;
                Ok(StmtKind::Grab(self.parse_object_operand()?))
            }
            // `focus on field 1`, `focus field 1`, `focus on nothing`
            // (SEL-5). Only with an object or `nothing` next, so a handler
            // named `focus` still works.
            "focus"
                if self.is_word_at(1, "on")
                    || self.is_word_at(1, "nothing")
                    || self.object_kind_at(1).is_some()
                    || self.is_word_at(1, "me") =>
            {
                self.pos += 1;
                if self.is_word("on") {
                    self.pos += 1;
                }
                if self.is_word("nothing") {
                    self.pos += 1;
                    return Ok(StmtKind::Focus(None));
                }
                Ok(StmtKind::Focus(Some(self.parse_object_operand()?)))
            }
            // `find [whole | string | chars | word | words | normal] <text>
            // [in <field>]` (FND-1).
            "find" if !self.is_line_end_at(1) => {
                self.pos += 1;
                let (mode, text, field) = self.parse_finding()?;
                Ok(StmtKind::Find { mode, text, field })
            }
            // `beep` or `beep 3` (SND-1).
            // `type "hello" [with commandKey]`: HyperCard's typing into
            // the selection, the same as `put ... into the selection`
            // (SEL-7). Modifier keys are read and set aside for now.
            "type" if !self.is_line_end_at(1) && !defines_command(&self.tokens, "type") => {
                self.pos += 1;
                let value = self.parse_expr()?;
                if self.is_word("with") {
                    self.pos += 1;
                    while !self.is_line_end() {
                        self.pos += 1;
                    }
                }
                Ok(StmtKind::PutSelection {
                    value,
                    placement: Placement::Into,
                })
            }
            // `click at 100,200`, `drag from 10,10 to 50,60`, with keys
            // held down (EVT-7, EVT-8), as HyperCard and LiveCode scripts
            // write them. Only with `at` or `from` next, so handlers named
            // `click` or `drag` still work.
            "click" if self.is_word_at(1, "at") => {
                self.pos += 2;
                let loc = self.parse_value_list()?;
                let keys = self.parse_held_keys()?;
                Ok(StmtKind::ClickAt { loc, keys })
            }
            "drag" if self.is_word_at(1, "from") => {
                self.pos += 2;
                let from = self.parse_value_list()?;
                if !self.is_word("to") {
                    return Err(
                        self.err_here("Expected 'to' here, as in: drag from 10,10 to 50,60")
                    );
                }
                self.pos += 1;
                let to = self.parse_value_list()?;
                let keys = self.parse_held_keys()?;
                Ok(StmtKind::Drag { from, to, keys })
            }
            // `quit [exitCode]` (QIT-1): HyperCard's, MetaCard's, and
            // LiveCode's.
            "quit" => {
                self.pos += 1;
                if self.is_line_end() {
                    Ok(StmtKind::Quit(None))
                } else {
                    Ok(StmtKind::Quit(Some(self.parse_expr()?)))
                }
            }
            "beep" => {
                self.pos += 1;
                if self.is_line_end() {
                    Ok(StmtKind::Beep(None))
                } else {
                    Ok(StmtKind::Beep(Some(self.parse_expr()?)))
                }
            }
            // `lock screen`, `unlock screen [with visual effect ...]`
            // (SCR-1). Only with `screen` next, so handlers named `lock`
            // still work. A visual effect is read and not shown yet.
            // `lock messages`, `unlock moves`, ... (LCK-1, LCK-2). Only
            // with one of these words next, so a handler named `lock`
            // still works.
            "lock" | "unlock" if self.lock_what_at(1).is_some() => {
                let (what, width) = self.lock_what_at(1).unwrap_or_default();
                self.pos += 1 + width;
                Ok(StmtKind::Lock {
                    what,
                    on: word == "lock",
                })
            }
            "lock" | "unlock" if self.is_word_at(1, "screen") => {
                self.pos += 2;
                // `lock screen for visual effect [in rect r]`: LiveCode's
                // way to ready an effect (VFX-5), on that part of the card
                // (VFX-16).
                if word == "lock" && self.is_word("for") {
                    while !self.is_line_end() && !self.is_word("in") {
                        self.pos += 1;
                    }
                    if self.is_word("in") {
                        self.pos += 1;
                        if self.is_word("rect") || self.is_word("rectangle") {
                            self.pos += 1;
                        }
                        return Ok(StmtKind::LockScreenIn(self.parse_value_list()?));
                    }
                }
                let effect = if word == "unlock" {
                    self.with_visual_effect()?
                } else {
                    None
                };
                Ok(StmtKind::LockScreen(word == "lock", effect))
            }
            // `visual [effect] dissolve`, `visual effect wipe left fast`
            // (VFX-2): for the next card change.
            "visual" if !self.is_line_end_at(1) => {
                self.pos += 1;
                Ok(StmtKind::VisualEffect(self.read_effect()?))
            }
            // `cancel 3`: a message sent `in` some time (TMR-3). Only with
            // something after it, so a handler named `cancel` still works.
            "cancel"
                if !self.is_line_end_at(1)
                    && !(self.is_word_at(1, "printing") && self.is_line_end_at(2)) =>
            {
                self.pos += 1;
                Ok(StmtKind::Cancel(self.parse_expr()?))
            }
            "pass" => {
                self.pos += 1;
                let name = self.take_word()?;
                Ok(StmtKind::Pass(name))
            }
            // `move <object> [from <point>] to <points> | relative <dx,dy>
            // [in <time>] [without waiting]` (MOV-1): the standard library's
            // xtMove does the moving. Only with an object next, so a handler
            // named `move` still works.
            "move"
                if {
                    let save = self.pos;
                    self.pos += 1;
                    self.from_ends_object = true;
                    let found = matches!(self.try_parse_object(), Ok(Some(_)));
                    self.from_ends_object = false;
                    self.pos = save;
                    found
                } =>
            {
                self.pos += 1;
                self.from_ends_object = true;
                let spec = self.try_parse_object();
                self.from_ends_object = false;
                let Some(spec) = spec? else {
                    return Err(self.err_here("Expected an object here"));
                };
                let obj = Expr::Prop {
                    name: "long id".to_string(),
                    of: spec,
                };
                let empty = || Expr::Literal(String::new());
                let from = if self.is_word("from") {
                    self.pos += 1;
                    self.parse_value_list()?
                } else {
                    empty()
                };
                let relative = self.is_word("relative");
                if !relative && !self.is_word("to") {
                    return Err(self.err_here(
                        "Expected 'to' or 'relative' here, as in: move button 1 to 100,200",
                    ));
                }
                self.pos += 1;
                let to = self.parse_value_list()?;
                let ticks = if self.is_word("in") {
                    self.pos += 1;
                    let amount = self.parse_expr()?;
                    let per = match self.parse_time_unit() {
                        WaitUnit::Ticks => "1",
                        WaitUnit::Seconds => "60",
                        WaitUnit::Milliseconds => "0.06",
                        WaitUnit::Microseconds => "0.00006",
                    };
                    Expr::Binary {
                        op: BinOp::Mul,
                        left: Box::new(amount),
                        right: Box::new(Expr::Literal(per.to_string())),
                    }
                } else {
                    empty()
                };
                // `without waiting` and `without messages` (MOV-2), in
                // either order.
                let (mut wait, mut messages) = ("true", "true");
                while self.is_word("without")
                    && (self.is_word_at(1, "waiting") || self.is_word_at(1, "messages"))
                {
                    if self.is_word_at(1, "waiting") {
                        wait = "false";
                    } else {
                        messages = "false";
                    }
                    self.pos += 2;
                }
                Ok(StmtKind::Call {
                    name: "xtMove".to_string(),
                    args: vec![
                        obj,
                        from,
                        to,
                        Expr::Literal(relative.to_string()),
                        ticks,
                        Expr::Literal(wait.to_string()),
                        Expr::Literal(messages.to_string()),
                    ],
                })
            }
            // `mark this card`, `unmark all cards` (MRK-2)
            "mark" | "unmark" if !self.is_line_end_at(1) && !self.is_op_at(1, "(") => {
                self.pos += 1;
                let on = word == "mark";
                let all = self.is_word("all");
                let cards = usize::from(all);
                if matches!(self.object_kind_at(cards), Some((ObjKind::Card, true))) {
                    self.pos += cards + 1;
                    if self.is_word("where") {
                        self.pos += 1;
                        return Ok(StmtKind::MarkWhere(on, self.parse_expr()?));
                    }
                    if self.is_word("by") && self.is_word_at(1, "finding") {
                        self.pos += 2;
                        let (mode, text, field) = self.parse_finding()?;
                        return Ok(StmtKind::MarkFinding {
                            on,
                            mode,
                            text,
                            field,
                        });
                    }
                    if all {
                        return Ok(StmtKind::MarkAll(on));
                    }
                    return Err(self.err_here("Expected where or by finding"));
                }
                Ok(StmtKind::SetObjProp {
                    prop: "marked".to_string(),
                    target: self.parse_object_operand()?,
                    value: Expr::Literal(on.to_string()),
                })
            }
            "show" | "hide" => {
                self.pos += 1;
                // SHC-1: `show all cards`, `show marked cards`, `show 15
                // cards`, `show (n) cards`: the standard library flips
                // through them. Tried first and given up unless `cards`
                // ends the statement, so `show button 1` reads as before.
                if word == "show" {
                    let cards_at = |p: &Self, at: usize| {
                        (p.is_word_at(at, "cards") || p.is_word_at(at, "cds"))
                            && (p.is_line_end_at(at + 1) || p.is_word_at(at + 1, "else"))
                    };
                    // `marked cards` is one word by now (MRK-1).
                    let marked = format!("{MARKED}s");
                    let how = if self.is_word("all") && cards_at(self, 1) {
                        Some(("all", 2))
                    } else if self.is_word(&marked)
                        && (self.is_line_end_at(1) || self.is_word_at(1, "else"))
                    {
                        Some(("marked", 1))
                    } else {
                        None
                    };
                    if let Some((how, len)) = how {
                        self.pos += len;
                        return Ok(StmtKind::Call {
                            name: "xtShowCards".to_string(),
                            args: vec![Expr::Literal(how.to_string())],
                        });
                    }
                    let save = self.pos;
                    if let Ok(count) = self.parse_primary() {
                        if cards_at(self, 0) {
                            self.pos += 1;
                            return Ok(StmtKind::Call {
                                name: "xtShowCards".to_string(),
                                args: vec![count],
                            });
                        }
                    }
                    self.pos = save;
                }
                // `show msg [at x,y]`, `hide the message box` (MSG-3): the
                // library's message box stack.
                if let Some(len) = self.message_box_at(0, true) {
                    if self.is_line_end_at(len)
                        || self.is_word_at(len, "at")
                        || self.is_word_at(len, "else")
                    {
                        self.pos += len;
                        let mut args = Vec::new();
                        if word == "show" && self.is_word("at") {
                            self.pos += 1;
                            args.push(self.parse_value_list()?);
                        }
                        let name = if word == "show" {
                            "showMessageBox"
                        } else {
                            "hideMessageBox"
                        };
                        return Ok(StmtKind::Call {
                            name: name.to_string(),
                            args,
                        });
                    }
                }
                // MNU-40: `show menubar`, `hide menubar`, HyperCard's and
                // OpenXTalk's (where only macOS hides it): the standard
                // library's stand-ins, which do nothing yet.
                if (self.is_word("menubar") || self.is_word("the") && self.is_word_at(1, "menubar"))
                    && {
                        let at = usize::from(self.is_word("the")) + 1;
                        self.is_line_end_at(at) || self.is_word_at(at, "else")
                    }
                {
                    self.pos += usize::from(self.is_word("the")) + 1;
                    let name = if word == "show" {
                        "xtShowMenubar"
                    } else {
                        "xtHideMenubar"
                    };
                    return Ok(StmtKind::Call {
                        name: name.to_string(),
                        args: Vec::new(),
                    });
                }
                // MHC-30: `show groups`, `hide groups`: stand-ins too.
                if self.is_word("groups") && (self.is_line_end_at(1) || self.is_word_at(1, "else"))
                {
                    self.pos += 1;
                    let name = if word == "show" {
                        "xtShowGroups"
                    } else {
                        "xtHideGroups"
                    };
                    return Ok(StmtKind::Call {
                        name: name.to_string(),
                        args: Vec::new(),
                    });
                }
                if let Some(window) = self.hypercard_window() {
                    return Ok(StmtKind::Warn(format!(
                        "There is no {window} to {word}; this line does nothing"
                    )));
                }
                // MHC-15: `show card picture`, `hide background picture`,
                // `show picture of card 3`, as in HyperCard: the layer's
                // showPict.
                let layer = ["card", "cd"]
                    .iter()
                    .map(|w| (w, ObjKind::Card))
                    .chain(
                        ["background", "bkgnd", "bg"]
                            .iter()
                            .map(|w| (w, ObjKind::Background)),
                    )
                    .find(|(w, _)| self.is_word(w) && self.is_word_at(1, "picture"))
                    .map(|(_, kind)| kind);
                let picture = if let Some(kind) = layer {
                    self.pos += 2;
                    Some(ObjSpec::This(kind, None))
                } else if self.is_word("picture") && self.is_word_at(1, "of") {
                    self.pos += 2;
                    Some(self.parse_object_operand()?)
                } else {
                    None
                };
                if let Some(target) = picture {
                    if self.is_word("with") {
                        self.rest_of_line_words();
                    }
                    let shown = if word == "show" { "true" } else { "false" };
                    return Ok(StmtKind::SetObjProp {
                        prop: "showpict".to_string(),
                        target,
                        value: Expr::Literal(shown.to_string()),
                    });
                }
                let target = self.parse_object_operand()?;
                // `show button 1 at 100,200`: moved there and shown, as in
                // HyperCard (OBJ-24).
                if word == "show" && self.is_word("at") {
                    self.pos += 1;
                    let loc = self.parse_value_list()?;
                    let line = self.current_line();
                    return Ok(StmtKind::Seq(vec![
                        Stmt {
                            line,
                            kind: StmtKind::SetObjProp {
                                prop: "loc".to_string(),
                                target: target.clone(),
                                value: loc,
                            },
                        },
                        Stmt {
                            line,
                            kind: StmtKind::SetObjProp {
                                prop: "visible".to_string(),
                                target,
                                value: Expr::Literal("true".to_string()),
                            },
                        },
                    ]));
                }
                // `show me with visual effect dissolve` (VFX-4, VFX-17): as
                // locking the screen for an effect in the object's rect,
                // changing it, and unlocking.
                let effect = self.with_visual_effect()?;
                let shown = if word == "show" { "true" } else { "false" };
                let change = StmtKind::SetObjProp {
                    prop: "visible".to_string(),
                    target: target.clone(),
                    value: Expr::Literal(shown.to_string()),
                };
                if effect.is_none() {
                    return Ok(change);
                }
                let line = self.current_line();
                let steps = [
                    StmtKind::LockScreenFor(target),
                    change,
                    StmtKind::LockScreen(false, effect),
                ];
                Ok(StmtKind::Seq(steps.map(|kind| Stmt { line, kind }).into()))
            }
            "throw" => {
                self.pos += 1;
                Ok(StmtKind::Throw(self.parse_expr()?))
            }
            // PRN-2: the commands around `print`.
            "open" | "close" | "cancel" | "reset"
                if self.is_word_at(1, "printing")
                    && (self.is_line_end_at(2)
                        || (word == "open"
                            && (self.is_word_at(2, "with") || self.is_word_at(2, "to")))) =>
            {
                self.pos += 2;
                // The host always shows its print dialog, so `with dialog`
                // asks for nothing more.
                if self.is_word("with") && self.is_word_at(1, "dialog") {
                    self.pos += 2;
                    if self.is_word("as") && self.is_word_at(1, "sheet") {
                        self.pos += 2;
                    }
                }
                if self.is_word("to") {
                    self.pos += 1;
                    if !self.is_word("pdf") {
                        return Ok(self.cannot_print("open printing to: only pdf is known"));
                    }
                    self.pos += 1;
                    let file = self.parse_expr()?;
                    let mut options = None;
                    if self.is_word("with") {
                        self.pos += 1;
                        if self.is_word("options") {
                            self.pos += 1;
                        }
                        options = Some(self.parse_expr()?);
                    }
                    return Ok(StmtKind::PrintToPdf { file, options });
                }
                Ok(StmtKind::Printing(match word.as_str() {
                    "open" => Printing::Open,
                    "close" => Printing::Close,
                    "cancel" => Printing::Cancel,
                    _ => Printing::Reset,
                }))
            }
            "print" if self.is_word_at(1, "break") && self.is_line_end_at(2) => {
                self.pos += 2;
                Ok(StmtKind::Printing(Printing::Break))
            }
            "print" if self.prints_at(1) => self.parse_print(),
            // Not built yet (PRN-1): a script with one still compiles, and
            // stops with an error where it would run.
            "answer"
                if self.is_word_at(1, "printer")
                    || (self.is_word_at(1, "page") && self.is_word_at(2, "setup")) =>
            {
                Ok(self.cannot_print(
                    "libreXTalk can't ask about the printer yet: the print dialog has its settings",
                ))
            }
            // MediaTalk's list dialog (PCK-1). Only with `from` on the line,
            // so a script's own `pick` handler is still called.
            "pick"
                if (1..)
                    .take_while(|&n| !self.is_line_end_at(n))
                    .any(|n| self.is_word_at(n, "from")) =>
            {
                self.pos += 1;
                let multiple = self.is_word("multiple") && !self.is_word_at(1, "from");
                if multiple {
                    self.pos += 1;
                }
                let prompt = self.parse_expr()?;
                if !self.is_word("from") {
                    return Err(self
                        .err_here("Expected `from` and the list: pick \"Choose:\" from field 1"));
                }
                self.pos += 1;
                let list = self.parse_expr()?;
                let mut buttons = Vec::new();
                if self.is_word("with") {
                    self.pos += 1;
                    loop {
                        // Level 2 skips `or`, which separates the buttons.
                        buttons.push(self.parse_binary(2)?);
                        if self.is_word("or") {
                            self.pos += 1;
                        } else {
                            break;
                        }
                    }
                }
                let at = if self.is_word("at") {
                    self.pos += 1;
                    let x = self.parse_expr()?;
                    // `at 10,20` is two numbers; `at thePoint` one value.
                    if self.is_op_at(0, ",") {
                        self.pos += 1;
                        let y = self.parse_expr()?;
                        let comma = Expr::Binary {
                            op: BinOp::Concat,
                            left: Box::new(x),
                            right: Box::new(Expr::Literal(",".into())),
                        };
                        Some(Expr::Binary {
                            op: BinOp::Concat,
                            left: Box::new(comma),
                            right: Box::new(y),
                        })
                    } else {
                        Some(x)
                    }
                } else {
                    None
                };
                Ok(StmtKind::Pick {
                    multiple,
                    prompt,
                    list,
                    buttons,
                    at,
                })
            }
            "answer" => {
                self.pos += 1;
                // LiveCode's icon word: `answer warning "Careful"` (DLG-5).
                let icon = self.dialog_icon();
                if let Some(form) = self.dialog_form_at(false) {
                    return self.parse_dialog(form);
                }
                let prompt = self.parse_expr()?;
                let mut buttons = Vec::new();
                if self.is_word("with") {
                    self.pos += 1;
                    loop {
                        // Level 2 skips `or`, which separates the buttons here.
                        buttons.push(self.parse_binary(2)?);
                        // `or`, or `and` as some scripts write (DLG-7).
                        if self.is_word("or") || self.is_word("and") {
                            self.pos += 1;
                        } else {
                            break;
                        }
                    }
                }
                self.skip_titled()?;
                // `as sheet`: how the host shows it (DLG-7).
                self.skip_as_sheet();
                Ok(StmtKind::Answer {
                    icon,
                    prompt,
                    buttons,
                })
            }
            "ask" => {
                self.pos += 1;
                // `ask password [clear] "Prompt"`: an ask whose answer the
                // host may hide (DLG-6).
                if self.is_word("password") && !self.is_line_end_at(1) {
                    self.pos += 1;
                    if self.is_word("clear") {
                        self.pos += 1;
                    }
                }
                // `ask question "Name?"`: the icon word, as for answer
                // (DLG-5).
                let icon = self.dialog_icon();
                if let Some(form) = self.dialog_form_at(true) {
                    return self.parse_dialog(form);
                }
                let prompt = self.parse_expr()?;
                let default = if self.is_word("with") {
                    self.pos += 1;
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                self.skip_titled()?;
                self.skip_as_sheet();
                Ok(StmtKind::Ask {
                    icon,
                    prompt,
                    default,
                })
            }
            // REC-3: stops a recording; the standard library does it.
            "set"
                if {
                    let at = 1 + usize::from(self.is_word_at(1, "the"));
                    self.is_word_at(at, "recording") && self.is_word_at(at + 1, "to")
                } =>
            {
                self.pos += if self.is_word_at(1, "the") { 4 } else { 3 };
                let on = self.parse_expr()?;
                Ok(StmtKind::Call {
                    name: "xtSetRecording".to_string(),
                    args: vec![on],
                })
            }
            "set" => {
                self.pos += 1;
                // `the` may be left out, as in HyperTalk and LiveCode:
                // `set lockCursor to true`, `set loc of image 1 to ...` (SET-2).
                // A property's name may also be quoted: `set the "cTest" of
                // me to 1` (SET-4).
                let quoted = |p: &Self| match p.peek().map(|t| &t.kind) {
                    Some(TokenKind::Str(s)) => Some(s.clone()),
                    _ => None,
                };
                if self.is_word("the") {
                    self.pos += 1;
                } else if !((self.word_at(0).is_some() || quoted(self).is_some())
                    && (self.is_word_at(1, "to")
                        || self.is_word_at(1, "of")
                        || self.is_op_at(1, "[")
                        // `set mainStack stack "a" to "b"`, without `of` too
                        || (self.lenient && matches!(self.object_kind_at(1), Some((_, false))))))
                {
                    return Err(
                        self.err_here("Expected 'the' here, as in: set the itemDelimiter to \";\"")
                    );
                }
                let prop = match quoted(self) {
                    Some(name) if is_identifier(&name) => {
                        self.pos += 1;
                        property_synonym(&name.to_lowercase())
                    }
                    _ => property_synonym(&self.take_word()?.to_lowercase()),
                };
                // `set the p["k"] of obj to v` (PRP-10)
                if self.is_op("[") {
                    self.pos += 1;
                    let key = self.parse_expr()?;
                    if !self.is_op("]") {
                        return Err(self.err_here("Expected ']' here"));
                    }
                    self.pos += 1;
                    // `set the dragData["text"] to v` (DRG-1)
                    if self.is_word("to") {
                        self.pos += 1;
                        let value = self.parse_value_list()?;
                        return Ok(StmtKind::SetTheKey { prop, key, value });
                    }
                    if !self.is_word("of") {
                        return Err(self.err_here(
                            "Expected 'of' here, as in: set the p[\"k\"] of button 1 to 1",
                        ));
                    }
                    self.pos += 1;
                    let target = match self.chunk_as_reference(&prop)? {
                        Some(target) => target,
                        None => self.parse_object_operand()?,
                    };
                    if !self.is_word("to") {
                        return Err(self.err_here("Expected 'to' here"));
                    }
                    self.pos += 1;
                    let value = self.parse_value_list()?;
                    return Ok(StmtKind::SetPropKey {
                        prop,
                        key,
                        target,
                        value,
                    });
                }
                // `set the text of frame 3 of image "Car" to tFile` (IMG-20)
                if self.is_word("of") {
                    if let Some((number, image)) = self.try_frame(&prop)? {
                        if !self.is_word("to") {
                            return Err(self.err_here("Expected 'to' here"));
                        }
                        self.pos += 1;
                        let value = self.parse_value_list()?;
                        return Ok(StmtKind::Call {
                            name: "xtSetFrameData".to_string(),
                            args: vec![image, number, Expr::Literal(prop), value],
                        });
                    }
                }
                // `set the checkMark of menuItem 2 of menu "View" to true`
                if self.is_word("of") && self.is_word_at(1, "menuitem") {
                    let item_prop = ItemProp::from_word(&prop).ok_or_else(|| {
                        self.err_here(format!(
                            "A menu item has no property '{prop}'. Try checkMark, enabled, commandChar, name, or menuMessage"
                        ))
                    })?;
                    self.pos += 1;
                    let (item, menu) = self.parse_menu_target()?;
                    let item = item.ok_or_else(|| self.err_here("Expected 'menuItem' here"))?;
                    if !self.is_word("to") {
                        return Err(self.err_here("Expected 'to' here"));
                    }
                    self.pos += 1;
                    let value = self.parse_expr()?;
                    return Ok(StmtKind::Menu(MenuCmd::SetItem {
                        prop: item_prop,
                        item,
                        menu,
                        value,
                    }));
                }
                // `set the textSize of the selection to 20` (STY-9)
                if self.is_word("of") && self.selection_at(1) {
                    let key = crate::objects::canonical_prop(&prop);
                    if crate::styles::is_attribute(&key) || crate::styles::is_form(&key) {
                        self.pos += 3;
                        if !self.is_word("to") {
                            return Err(self.err_here("Expected 'to' here"));
                        }
                        self.pos += 1;
                        let value = self.parse_value_list()?;
                        return Ok(StmtKind::SetSelectionProp { prop: key, value });
                    }
                }
                // `set the textStyle of word 2 of field 1 to "bold"` (STY-3)
                if self.is_word("of") && self.chunk_kind_at(1).is_some() {
                    let key = crate::objects::canonical_prop(&prop);
                    if crate::styles::is_attribute(&key) || crate::styles::is_form(&key) {
                        let save = self.pos;
                        self.pos += 1;
                        if let Some(target) = self.try_field_chunk()? {
                            if !self.is_word("to") {
                                return Err(self.err_here("Expected 'to' here"));
                            }
                            self.pos += 1;
                            let value = self.parse_value_list()?;
                            return Ok(StmtKind::SetChunkProp {
                                prop: key,
                                target,
                                value,
                            });
                        }
                        self.pos = save;
                    }
                }
                // `set the scroll fld "Log" to 0`: the `of` left out (TOL-2).
                if self.lenient && !self.is_word("of") && !self.is_word("to") {
                    let save = self.pos;
                    if let Ok(Some(target)) = self.try_parse_object() {
                        if self.is_word("to") {
                            self.pos += 1;
                            let value = self.parse_value_list()?;
                            return Ok(StmtKind::SetObjProp {
                                prop,
                                target,
                                value,
                            });
                        }
                    }
                    self.pos = save;
                }
                if self.is_word("of") {
                    self.pos += 1;
                    let target = match self.chunk_as_reference(&prop)? {
                        Some(target) => target,
                        None => self.parse_object_operand()?,
                    };
                    if !self.is_word("to") {
                        return Err(self.err_here("Expected 'to' here"));
                    }
                    self.pos += 1;
                    let value = self.parse_value_list()?;
                    return Ok(StmtKind::SetObjProp {
                        prop,
                        target,
                        value,
                    });
                }
                if !self.is_word("to") {
                    return Err(self.err_here("Expected 'to' here"));
                }
                self.pos += 1;
                let value = self.parse_value_list()?;
                Ok(StmtKind::Set { prop, value })
            }
            // `save` and `open` are statements only when `stack` follows,
            // so a handler named `save` or `open` can still be called.
            "save"
                if self.is_word_at(1, "stack")
                    || (self.is_word_at(1, "this") && self.is_word_at(2, "stack")) =>
            {
                self.pos += 1;
                let target = self.parse_object_operand()?;
                let path = if self.is_word("as") {
                    self.pos += 1;
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                Ok(StmtKind::SaveStack { target, path })
            }
            // `sheet stack "x" [in stack "y"]` (WIN-48): shown as a modal
            // dialog, and `drawer stack "x" [at left] [of stack "y"]
            // [aligned to top]` as a palette, as OpenXTalk's dictionary has
            // them where the system has no sheets or drawers.
            "sheet" | "drawer"
                if self.is_word_at(1, "stack")
                    || self.is_word_at(1, "me") && !self.is_op_at(2, "=")
                    || (self.is_word_at(1, "this") && self.is_word_at(2, "stack")) =>
            {
                self.pos += 1;
                let mut target = self.parse_object_operand()?;
                // `in stack "y"` says where it is shown, not whose substack
                // it is (SUB-4).
                if let ObjSpec::Find { of, .. } = &mut target {
                    *of = None;
                }
                self.sheet_or_drawer_place(&word)?;
                let mode = sheet_mode(&word).to_string();
                Ok(StmtKind::StackMode { target, mode })
            }
            // `revert [<stack>]` (RVT-1).
            "revert"
                if self.is_line_end_at(1)
                    || self.is_word_at(1, "stack")
                    || (self.is_word_at(1, "this") && self.is_word_at(2, "stack")) =>
            {
                self.pos += 1;
                Ok(StmtKind::Revert(if self.is_line_end() {
                    ObjSpec::This(ObjKind::Stack, None)
                } else {
                    self.parse_object_operand()?
                }))
            }
            // `compact <stack>` (CMP-2): a stack here has no unused space, so
            // only the stack is looked up.
            "compact"
                if self.is_word_at(1, "stack")
                    || (self.is_word_at(1, "this") && self.is_word_at(2, "stack")) =>
            {
                self.pos += 1;
                let of = self.parse_object_operand()?;
                Ok(StmtKind::Compact(of))
            }
            // `seek to 100 in file f`, `seek relative -4 in file f` (STR-9).
            "seek"
                if ["to", "rel", "relative"]
                    .iter()
                    .any(|w| self.is_word_at(1, w)) =>
            {
                let relative = !self.is_word_at(1, "to");
                self.pos += 2;
                let offset = self.parse_expr()?;
                if !(self.is_word("in") && self.is_word_at(1, "file")) {
                    return Err(self.err_here(
                        "Expected 'in file' here, as in: seek to 100 in file \"notes.txt\"",
                    ));
                }
                self.pos += 2;
                let file = self.parse_expr()?;
                Ok(StmtKind::Seek {
                    offset,
                    relative,
                    file,
                })
            }
            // `breakpoint` (DBG-1): nothing to pause in without a debugger,
            // as in an OpenXTalk standalone.
            "breakpoint" if self.is_line_end_at(1) => {
                self.pos += 1;
                Ok(StmtKind::Breakpoint)
            }
            // `modal stack "x"` and the other modes (WIN-2), only when a
            // stack follows, so handlers with these names still work.
            "toplevel" | "modeless" | "palette" | "modal"
                if self.is_word_at(1, "stack")
                    || (self.is_word_at(1, "this") && self.is_word_at(2, "stack")) =>
            {
                self.pos += 1;
                let target = self.parse_object_operand()?;
                Ok(StmtKind::StackMode { target, mode: word })
            }
            // `subscribe [<object>] to <topics> with message <name>` and
            // `unsubscribe [<object>] from <topics>` (PUB-1). Only in full,
            // so handlers with these names still work.
            "subscribe" | "unsubscribe" if self.subscriber_at(1, &word).is_some() => {
                let joins = word == "subscribe";
                let (who, next) = self.subscriber_at(1, &word).expect("just seen");
                self.pos = next;
                let topics = self.parse_expr()?;
                let message = if joins {
                    if !(self.is_word("with")
                        && (self.is_word_at(1, "message") || self.is_word_at(1, "callback")))
                    {
                        return Err(self.err_here(
                            "Expected 'with message' here, as in: subscribe to \"selection\" with message \"showIt\"",
                        ));
                    }
                    self.pos += 2;
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                Ok(StmtKind::Subscribe {
                    who,
                    topics,
                    message,
                })
            }
            // `publish <topic> with <value>` (PUB-3). Without a value it is
            // the standard library's handler, or a script's own.
            "publish" if self.publishes_with() => {
                self.pos += 1;
                let topic = self.parse_expr()?;
                self.pos += 1; // `with`
                let value = self.parse_expr()?;
                Ok(StmtKind::Publish { topic, value })
            }
            // `popup button "x" [at <point>]` (MNU-30): its text as a menu.
            "popup" if self.is_word_at(1, "button") || self.is_word_at(1, "btn") => {
                self.pos += 1;
                let button = self.parse_object_operand()?;
                let at = if self.is_word("at") {
                    self.pos += 1;
                    self.parse_value_list()?
                } else {
                    Expr::Literal(String::new())
                };
                Ok(StmtKind::PopupButton { button, at })
            }
            // `popup stack "x" [at <point>]`, and `pulldown`, `option`, and
            // `cascade` (MNU-28, MNU-50): the library's xtStackMenu shows it as a menu. Only
            // with a stack next, so handlers with these names still work.
            "popup" | "pulldown" | "option" | "cascade"
                if self.is_word_at(1, "stack")
                    || (self.is_word_at(1, "this") && self.is_word_at(2, "stack")) =>
            {
                self.pos += 1;
                let target = self.parse_object_operand()?;
                let at = if self.is_word("at") {
                    self.pos += 1;
                    self.parse_value_list()?
                } else {
                    Expr::Literal(String::new())
                };
                Ok(StmtKind::Call {
                    name: "xtStackMenu".to_string(),
                    args: vec![
                        Expr::Literal(word),
                        Expr::Prop {
                            name: "long id".to_string(),
                            of: target,
                        },
                        at,
                    ],
                })
            }
            // `close stack "x"` (WIN-3)
            "close"
                if self.is_word_at(1, "stack")
                    || (self.is_word_at(1, "this") && self.is_word_at(2, "stack")) =>
            {
                self.pos += 1;
                Ok(StmtKind::CloseStack(self.parse_object_operand()?))
            }
            // Files, processes, and standard input and output (STR-1 to
            // STR-5), each a command only with the word that names what it
            // works on, so handlers with these names still work.
            "open" if self.stream_word_at(1, false) => {
                self.pos += 1;
                let target = self.parse_stream_target()?;
                let (mode, binary, encoding) = self.parse_open_mode()?;
                // STR-8: `with callback <handler>` (or `with message`) on a
                // process: its output is sent as it arrives.
                let callback = if matches!(target, StreamTarget::Process(_))
                    && self.is_word("with")
                    && (self.is_word_at(1, "callback") || self.is_word_at(1, "message"))
                {
                    self.pos += 2;
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                Ok(StmtKind::Stream(StreamStmt::Open {
                    target,
                    mode,
                    binary,
                    encoding,
                    callback,
                }))
            }
            "close" if self.stream_word_at(1, false) => {
                self.pos += 1;
                Ok(StmtKind::Stream(StreamStmt::Close(
                    self.parse_stream_target()?,
                )))
            }
            "read" if self.is_word_at(1, "from") && self.stream_word_at(2, true) => {
                self.pos += 2;
                let from = self.parse_stream_target()?;
                let at = if self.is_word("at") {
                    self.pos += 1;
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                let amount = self.parse_read_amount()?;
                let message = self.with_message()?;
                Ok(StmtKind::Stream(StreamStmt::Read {
                    from,
                    at,
                    amount,
                    message,
                }))
            }
            "write"
                if (1..40).any(|k| {
                    self.is_word_at(k, "to")
                        && (self.stream_word_at(k + 1, false)
                            || self.is_word_at(k + 1, "stdout")
                            || self.is_word_at(k + 1, "stderr"))
                }) =>
            {
                self.pos += 1;
                let data = self.parse_expr()?;
                if !self.is_word("to") {
                    return Err(self.err_here(
                        "Expected 'to file', 'to process', 'to stdout', or 'to stderr' here",
                    ));
                }
                self.pos += 1;
                let to = self.parse_stream_target()?;
                if matches!(to, StreamTarget::Stdin) {
                    return Err(self.err_here("Standard input can only be read"));
                }
                let (mut at, mut at_end) = (None, false);
                if self.is_word("at") {
                    if self.is_word_at(1, "end") || self.is_word_at(1, "eof") {
                        self.pos += 2;
                        at_end = true;
                    } else {
                        self.pos += 1;
                        at = Some(self.parse_expr()?);
                    }
                }
                let message = self.with_message()?;
                Ok(StmtKind::Stream(StreamStmt::Write {
                    data,
                    to,
                    at,
                    at_end,
                    message,
                }))
            }
            "kill" if self.is_word_at(1, "process") || self.is_word_at(2, "process") => {
                self.pos += 1;
                let signal = if self.is_word("process") {
                    None
                } else {
                    let s = self.parse_primary()?;
                    Some(s)
                };
                if !self.is_word("process") {
                    return Err(self.err_here("Expected 'process' here"));
                }
                self.pos += 1;
                let process = self.parse_expr()?;
                Ok(StmtKind::Stream(StreamStmt::Kill { signal, process }))
            }
            // `speak <text> with [male|female] voice [<name>]` (TTS-4), as
            // in HyperCard: a call of `speak` with the name and the gender
            // after the text. Without `with` it is a call like any other.
            "speak"
                if !self.is_line_end_at(1)
                    && !self.at_handler_start()
                    && !self.adjacent_paren() =>
            {
                let start = self.pos;
                self.pos += 1;
                let text = self.parse_expr()?;
                if !self.is_word("with") {
                    self.pos = start + 1;
                    let args = self.parse_args(None)?;
                    let name = "speak".to_string();
                    return Ok(StmtKind::Call { name, args });
                }
                self.pos += 1;
                let mut gender = String::new();
                if ["male", "female"].iter().any(|w| self.is_word(w)) {
                    gender = self.take_word()?.to_lowercase();
                }
                if !self.is_word("voice") {
                    return Err(self.err_here(
                        "Expected 'voice' here, as in: speak \"Hello\" with voice \"Alex\"",
                    ));
                }
                self.pos += 1;
                let voice = match gender.is_empty() {
                    true => self.parse_expr()?,
                    false => Expr::Literal(String::new()),
                };
                Ok(StmtKind::Call {
                    name: "speak".to_string(),
                    args: vec![text, voice, Expr::Literal(gender)],
                })
            }
            // `play` (SND-2), when something follows, so a handler named
            // `play` can still be called with no arguments.
            "play" if !self.is_line_end_at(1) && !self.at_handler_start() => {
                let play_at = self.pos;
                self.pos += 1;
                // `ac` and `vc` are OXT's short names (observed in
                // OXT-Beyond, 2026-12-23: `the number of vcs`).
                let kind = if ["audioclip", "audioclips", "ac", "acs"]
                    .iter()
                    .any(|w| self.is_word(w))
                {
                    ClipKind::Audio
                } else if ["videoclip", "videoclips", "vc", "vcs"]
                    .iter()
                    .any(|w| self.is_word(w))
                {
                    ClipKind::Video
                } else {
                    ClipKind::Any
                };
                if kind != ClipKind::Any {
                    self.pos += 1;
                }
                if self.is_word("stop")
                    && (self.is_line_end_at(1)
                        || self.is_word_at(1, "audioclip")
                        || self.is_word_at(1, "videoclip"))
                {
                    // `play stop`, and LiveCode's `play stop videoClip`
                    // with nothing or a name after it: one sound plays at
                    // a time, so all stop.
                    self.pos += 1;
                    while !self.is_line_end() {
                        self.pos += 1;
                    }
                    return Ok(StmtKind::Play(PlayStmt::Stop));
                }
                let start = self.pos;
                // `play piano c4`: since the piano became a kind of object
                // (PNO-1), the word would start a reference to one; here
                // it is still the voice, as a piano can't be played.
                let mut what = if kind == ClipKind::Any && self.is_word("piano") {
                    self.pos += 1;
                    Box::new(Expr::Literal("piano".into()))
                } else {
                    Box::new(self.parse_expr()?)
                };
                // `play videoClip cname of stack "Tools"` (MetaCard's IDE):
                // the clip itself, as a reference, from another stack.
                if kind != ClipKind::Any && self.is_prep() {
                    self.pos = start - 1;
                    let of = self.parse_object_operand()?;
                    let name = "long id".to_string();
                    what = Box::new(Expr::Prop { name, of });
                }
                let first_at = self.span_from(start);
                // Where the notes, tempo, instrument, bank, and channel are.
                let mut at: [Option<Span>; 5] = [None; 5];
                let mut looping = false;
                let mut tempo = None;
                let mut notes = None;
                // PLY-15: any of these makes it music for a synthesizer.
                let (mut instrument, mut bank, mut channel) = (None, None, None);
                while !self.is_line_end() {
                    if self.is_word("with") && self.is_word_at(1, "instrument") {
                        self.pos += 2;
                        let from = self.pos;
                        instrument = Some(self.parse_expr()?);
                        at[2] = Some(self.span_from(from));
                    } else if self.is_word("from") && self.is_word_at(1, "soundbank") {
                        self.pos += 2;
                        let from = self.pos;
                        bank = Some(self.parse_expr()?);
                        at[3] = Some(self.span_from(from));
                    } else if self.is_word("on") && self.is_word_at(1, "channel") {
                        self.pos += 2;
                        let from = self.pos;
                        channel = Some(self.parse_expr()?);
                        at[4] = Some(self.span_from(from));
                    } else if self.is_word("looping") {
                        self.pos += 1;
                        looping = true;
                    } else if self.is_word("tempo") {
                        self.pos += 1;
                        let from = self.pos;
                        tempo = Some(Box::new(self.parse_expr()?));
                        at[1] = Some(self.span_from(from));
                    } else if notes.is_none() {
                        let from = self.pos;
                        // An unquoted play sentence, `play harpsichord c d e`,
                        // runs to the end of the line (SND-5); anything else
                        // is an expression giving the notes.
                        notes = Some(Box::new(match self.play_sentence() {
                            Some(text) => Expr::Literal(text),
                            None => self.parse_expr()?,
                        }));
                        at[0] = Some(self.span_from(from));
                    } else {
                        return Err(self
                            .err_here("Expected 'looping', 'tempo', or the end of the line here"));
                    }
                }
                if kind == ClipKind::Any
                    && (instrument.is_some() || bank.is_some() || channel.is_some())
                {
                    let given = |e: Option<Expr>| e.unwrap_or(Expr::Literal(String::new()));
                    let [notes_at, tempo_at, instrument_at, bank_at, channel_at] = at;
                    let form = MusicForm {
                        whole: self.span_from(play_at),
                        notes: notes_at.unwrap_or(first_at),
                        tempo: tempo_at,
                        instrument: instrument_at.or(notes_at.and(Some(first_at))),
                        bank: bank_at,
                        channel: channel_at,
                        looping,
                    };
                    // A line that was read twice is one statement.
                    if self.music.last().is_none_or(|m| m.whole.0 < form.whole.0) {
                        self.music.push(form);
                    }
                    // `play "flute" "c d e" from soundBank tBank`: with notes,
                    // what comes first is the instrument, as ever.
                    let (first, notes) = match notes {
                        Some(notes) => (Some(*what), *notes),
                        None => (None, *what),
                    };
                    return Ok(StmtKind::Call {
                        name: "xtPlayMusic".to_string(),
                        args: vec![
                            notes,
                            given(tempo.map(|t| *t)),
                            given(instrument.or(first)),
                            given(bank),
                            given(channel),
                            Expr::Literal(looping.to_string()),
                        ],
                    });
                }
                Ok(StmtKind::Play(PlayStmt::Sound {
                    kind,
                    what,
                    looping,
                    tempo,
                    notes,
                }))
            }
            "launch" if !self.is_line_end_at(1) && !self.at_handler_start() => {
                self.pos += 1;
                let kind = if self.is_word("document") && !self.is_line_end_at(1) {
                    self.pos += 1;
                    LaunchKind::Document
                } else if self.is_word("url") && !self.is_line_end_at(1) {
                    self.pos += 1;
                    LaunchKind::Url
                } else {
                    LaunchKind::App
                };
                let what = self.parse_expr()?;
                let with = if self.is_word("with") {
                    self.pos += 1;
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                Ok(StmtKind::Stream(StreamStmt::Launch { what, kind, with }))
            }
            // The socket commands (SCK-1), each only with `socket` (or,
            // for accept, `connections`) where it belongs, so handlers with
            // these names still work.
            "open"
                if self.is_word_at(1, "socket")
                    || ((self.is_word_at(1, "datagram") || self.is_word_at(1, "secure"))
                        && self.is_word_at(2, "socket")) =>
            {
                self.pos += 1;
                let datagram = self.is_word("datagram");
                let mut secure = self.is_word("secure").then(Box::default);
                if datagram || secure.is_some() {
                    self.pos += 1;
                }
                self.pos += 1;
                let mut from = None;
                if self.is_word("from") {
                    self.pos += 1;
                    from = Some(self.parse_expr()?);
                }
                if self.is_word("to") {
                    self.pos += 1;
                }
                let to = self.parse_expr()?;
                // The message and the other clauses, in any order.
                let mut message = None;
                loop {
                    if let Some(m) = self.with_message()? {
                        message = Some(m);
                    } else if !self.secure_clause(secure.as_deref_mut())? {
                        break;
                    }
                }
                Ok(StmtKind::Socket(SocketStmt::Open {
                    to,
                    from,
                    datagram,
                    secure,
                    message,
                }))
            }
            // SCK-3: a handler may be named secure, so only with `socket`
            // and something after it.
            "secure" if self.is_word_at(1, "socket") && !self.is_line_end_at(2) => {
                self.pos += 2;
                let socket = self.parse_expr()?;
                let mut how = Box::default();
                while self.secure_clause(Some(&mut how))? {}
                Ok(StmtKind::Socket(SocketStmt::Secure { socket, how }))
            }
            "close" if self.is_word_at(1, "socket") => {
                self.pos += 2;
                let socket = self.parse_expr()?;
                Ok(StmtKind::Socket(SocketStmt::Close { socket }))
            }
            "read" if self.is_word_at(1, "from") && self.is_word_at(2, "socket") => {
                self.pos += 3;
                let socket = self.parse_expr()?;
                let mut until = None;
                let mut count = None;
                if self.is_word("until") {
                    self.pos += 1;
                    until = Some(self.parse_expr()?);
                } else if self.is_word("for") {
                    self.pos += 1;
                    count = Some(self.parse_expr()?);
                    if self.is_word("chars")
                        || self.is_word("characters")
                        || self.is_word("char")
                        || self.is_word("bytes")
                        || self.is_word("byte")
                    {
                        self.pos += 1;
                    }
                }
                let message = self.with_message()?;
                Ok(StmtKind::Socket(SocketStmt::Read {
                    socket,
                    until,
                    count,
                    message,
                }))
            }
            "write"
                if (1..40)
                    .any(|k| self.is_word_at(k, "to") && self.is_word_at(k + 1, "socket")) =>
            {
                self.pos += 1;
                let data = self.parse_expr()?;
                if !(self.is_word("to") && self.is_word_at(1, "socket")) {
                    return Err(self.err_here("Expected 'to socket' here"));
                }
                self.pos += 2;
                let socket = self.parse_expr()?;
                let message = self.with_message()?;
                Ok(StmtKind::Socket(SocketStmt::Write {
                    data,
                    socket,
                    message,
                }))
            }
            "accept"
                if self.is_word_at(1, "connections")
                    || ((self.is_word_at(1, "datagram") || self.is_word_at(1, "secure"))
                        && self.is_word_at(2, "connections")) =>
            {
                let datagram = self.is_word_at(1, "datagram");
                let mut secure = self.is_word_at(1, "secure").then(Box::default);
                self.pos += 2 + usize::from(datagram || secure.is_some());
                if !(self.is_word("on") && self.is_word_at(1, "port")) {
                    return Err(self.err_here("Expected 'on port' here, as in: accept connections on port 8080 with message \"newClient\""));
                }
                self.pos += 2;
                let port = self.parse_expr()?;
                let Some(message) = self.with_message()? else {
                    return Err(self.err_here("Expected 'with message' here: accept needs a message to send for each connection"));
                };
                // SCK-7: a server shows its certificate.
                while self.secure_clause(secure.as_deref_mut())? {}
                if secure.as_ref().is_some_and(|how| how.certificate.is_none()) {
                    return Err(self.err_here(
                        "Expected 'using certificate <file> and key <file>' here: a secure server shows who it is",
                    ));
                }
                Ok(StmtKind::Socket(SocketStmt::Accept {
                    port,
                    datagram,
                    secure,
                    message,
                }))
            }
            "open" if self.is_word_at(1, "stack") => {
                self.pos += 2;
                let path = self.parse_expr()?;
                // `open stack "Prefs" of this stack`: a substack named with
                // its mainstack (OBJ-26). Stack names are found in every
                // open stack, so the owner is read and set aside.
                if self.is_word("of") {
                    self.pos += 1;
                    self.parse_object_operand()?;
                }
                self.skip_as_sheet();
                Ok(StmtKind::OpenStack(path))
            }
            _ => self.parse_call_or_eval(),
        }
    }

    /// A constant the script declared can't be put into (CST-1).
    fn check_not_script_constant(&self, line: usize, col: usize) -> Result<(), XtError> {
        match self.word_at(0) {
            Some(w) if self.constants.contains_key(&w.to_lowercase()) => Err(XtError::at(
                line,
                col,
                format!("{w} is a constant and can't be changed"),
            )),
            _ => Ok(()),
        }
    }

    /// A variable or a chunk of one, as used by `add`, `multiply`, and `delete`.
    /// Also returns the position, for error messages.
    /// Is `the selection` (also `the selectedText`, `the selectedChunk`) at
    /// this offset, not followed by `of` (`the selectedChunk of field 1`)?
    fn selection_at(&self, n: usize) -> bool {
        self.is_word_at(n, "the")
            && ["selection", "selectedtext", "selectedchunk"]
                .iter()
                .any(|w| self.is_word_at(n + 1, w))
            && !self.is_word_at(n + 2, "of")
    }

    /// At a chunk, read it if it is a chunk of a field (`word 2 of line 3
    /// of field 1`), for a property of the chunk (STY-3). Otherwise leave
    /// the position alone.
    fn try_field_chunk(&mut self) -> Result<Option<Target>, XtError> {
        let save = self.pos;
        let Ok(expr) = self.parse_primary() else {
            self.pos = save;
            return Ok(None);
        };
        let target = expr_to_target(expr);
        let mut base = target.as_ref();
        while let Some(Target::Chunk { of, .. }) = base {
            base = Some(&**of);
        }
        if matches!(target, Some(Target::Chunk { .. })) && matches!(base, Some(Target::Object(_))) {
            return Ok(target);
        }
        self.pos = save;
        Ok(None)
    }

    /// A chunk of a field after `the pProp of` (PRP-15), with a property's
    /// name in a variable, or after `the textStyle["bold"] of` (STY-12), as
    /// text that names it: `"char " & 1 & " to " & 5 & " of " & the long id
    /// of field 1`. Which property it is, and so whether the chunk's style
    /// or the object its text names is meant, is known only when the script
    /// runs (STY-11).
    fn chunk_as_reference(&mut self, prop: &str) -> Result<Option<ObjSpec>, XtError> {
        let one_style = crate::objects::canonical_prop(prop) == "textstyle";
        let chunk = self.chunk_kind_at(0).is_some()
            || self.is_word("the") && self.ordinal_at(1).is_some()
            || self.ordinal_at(0).is_some();
        if !chunk || !(one_style || self.holds_value(prop)) {
            return Ok(None);
        }
        let save = self.pos;
        let Some(mut target) = self.try_field_chunk()? else {
            return Ok(None);
        };
        let mut parts = Vec::new();
        let text = |s: &str| Expr::Literal(s.to_string());
        while let Target::Chunk { kind, sel, of } = target {
            let Some(word) = chunk_word(kind) else {
                self.pos = save;
                return Ok(None);
            };
            match sel {
                ChunkSel::Ordinal(o) => {
                    parts.push(text(&format!("{} {word}", ordinal_word(o))));
                }
                ChunkSel::At(n) => parts.extend([text(&format!("{word} ")), *n]),
                ChunkSel::Range(a, b) => {
                    parts.extend([text(&format!("{word} ")), *a, text(" to "), *b]);
                }
            }
            parts.push(text(" of "));
            target = *of;
        }
        let Target::Object(field) = target else {
            return Ok(None);
        };
        parts.push(Expr::Prop {
            name: "long id".to_string(),
            of: field,
        });
        let joined = parts.into_iter().reduce(|left, right| Expr::Binary {
            op: BinOp::Concat,
            left: Box::new(left),
            right: Box::new(right),
        });
        Ok(joined.map(|e| ObjSpec::Value(Box::new(e))))
    }

    fn parse_container(&mut self) -> Result<(Target, usize, usize), XtError> {
        if self.is_line_end() {
            return Err(self.err_here("Expected a variable or a chunk of one here"));
        }
        let (line, col) = {
            let t = &self.tokens[self.pos];
            (t.line, t.col)
        };
        self.check_not_script_constant(line, col)?;
        let expr = self.parse_primary()?;
        match expr_to_target(expr) {
            Some(target) => {
                check_not_constant(&target, line, col)?;
                Ok((target, line, col))
            }
            None => Err(XtError::at(
                line,
                col,
                "Expected a variable or a chunk of one here",
            )),
        }
    }

    /// Where the `from` of `embed` or `reference <object> from file <path>`
    /// (MED-7, MED-8) is among the tokens, if this statement is one.
    fn media_from(&self) -> Option<usize> {
        let mut offset = 2;
        while !self.is_line_end_at(offset) {
            if self.is_word_at(offset, "from") && self.is_word_at(offset + 1, "file") {
                return Some(self.pos + offset);
            }
            offset += 1;
        }
        None
    }

    /// Is this `export`, `import`, `prepare`, or `resolve` one of the image
    /// commands, and not a handler of that name?
    fn image_command_next(&mut self) -> bool {
        match self.word_at(0).unwrap_or_default().to_lowercase().as_str() {
            // `export snapshot from`, `export snapshot to`: not `export
            // snapshot`, a handler given a variable.
            "import" => {
                self.is_word_at(2, "from")
                    || (self.is_word_at(1, "snapshot") && self.is_line_end_at(2))
            }
            // PLY-6: `prepare videoClip`, too.
            "prepare" if self.is_word_at(1, "videoclip") => !self.is_line_end_at(2),
            "prepare" | "resolve" => {
                (self.is_word_at(1, "image") || self.is_word_at(1, "img"))
                    && !self.is_line_end_at(2)
            }
            // `flip [<image>] horizontal|vertical`, `rotate [<image>] by n`.
            word @ ("flip" | "rotate") => {
                let save = self.pos;
                self.pos += 1;
                let last: &[&str] = match word {
                    "flip" => &["horizontal", "vertical"],
                    _ => &["by"],
                };
                let mut found = last.iter().any(|w| self.is_word(w));
                if !found && matches!(self.try_parse_object(), Ok(Some(_))) {
                    found = last.iter().any(|w| self.is_word(w));
                }
                self.pos = save;
                found
            }
            _ if self.is_word_at(1, "snapshot") && !self.is_line_end_at(2) => true,
            _ if self.is_word_at(2, "to") && self.export_format_at(1).is_some() => true,
            _ => {
                let save = self.pos;
                self.pos += 1;
                let object = matches!(self.try_parse_object(), Ok(Some(_)))
                    && (self.is_word("to") || self.is_word("with"));
                self.pos = save;
                object
            }
        }
    }

    /// A picture format's name (IMG-5), as `xtPictureAs` takes it.
    fn export_format_at(&self, at: usize) -> Option<String> {
        let word = self.word_at(at)?.to_lowercase();
        match word.as_str() {
            "png" | "bmp" | "paint" | "jpeg" | "gif" => Some(word),
            "jpg" => Some("jpeg".to_string()),
            "pbm" | "pgm" | "ppm" => Some("paint".to_string()),
            _ => None,
        }
    }

    /// `export <image> to <container>|file <path> [as <format>]`,
    /// `export <format> to ...` (the selected image), `import paint from
    /// file <path>`, `prepare image <image>|file <path>`, and `resolve
    /// image [id] <image> relative to <object>` (IMG-5 to IMG-8).
    fn parse_image_command(&mut self) -> Result<StmtKind, XtError> {
        let long_id = |of| Expr::Prop {
            name: "long id".to_string(),
            of,
        };
        let call = |name: &str, args| {
            Ok(StmtKind::Call {
                name: name.to_string(),
                args,
            })
        };
        let command = self.take_word()?.to_lowercase();
        if self.is_word("snapshot") {
            return self.parse_snapshot(&command);
        }
        match command.as_str() {
            "import" => {
                if self.is_word("image") {
                    return Err(
                        self.err_here("An image is imported with: import paint from file <path>")
                    );
                }
                // MED-1, MED-2: a sound or movie kept in the stack.
                let clip = if self.is_word("audioclip") {
                    Some("xtImportAudioClip")
                } else if self.is_word("videoclip") {
                    Some("xtImportVideoClip")
                } else {
                    None
                };
                if clip.is_none() && !self.is_word("paint") {
                    return Err(
                        self.err_here("Expected paint, audioClip, or videoClip after import")
                    );
                }
                if !self.is_word_at(1, "from") {
                    return Err(self.err_here("Expected from file and its path here"));
                }
                self.pos += 2;
                if !self.is_word("file") {
                    return Err(self.err_here("Expected file and its path here"));
                }
                self.pos += 1;
                let path = self.parse_expr()?;
                if let Some(clip) = clip {
                    return call(clip, vec![path]);
                }
                self.no_mask_or_metadata()?;
                call("xtImportPaint", vec![path])
            }
            // PLY-6: `prepare videoClip <path or clip> [looping] [at x,y]`,
            // as play takes it; the page streams media as it plays, so
            // there is only the clip or file to find.
            "prepare" if self.is_word("videoclip") => {
                self.pos += 1;
                let what = self.parse_expr()?;
                if self.is_word("looping") {
                    self.pos += 1;
                }
                // `at 100,100`: a place, two numbers.
                if self.is_word("at") {
                    self.pos += 1;
                    self.parse_expr()?;
                    while self.is_op(",") {
                        self.pos += 1;
                        self.parse_expr()?;
                    }
                }
                call("xtPrepareVideoClip", vec![what])
            }
            "prepare" if self.is_word_at(1, "file") => {
                self.pos += 2;
                let path = self.parse_expr()?;
                call("xtPrepareImageFile", vec![path])
            }
            "prepare" => {
                let image = self.parse_object_operand()?;
                call("xtPrepareImage", vec![long_id(image)])
            }
            "flip" | "rotate" => {
                let named = !["horizontal", "vertical", "by"]
                    .iter()
                    .any(|w| self.is_word(w));
                let image = if named {
                    long_id(self.parse_object_operand()?)
                } else {
                    Expr::Call {
                        name: "xtSelectedImage".to_string(),
                        args: Vec::new(),
                    }
                };
                let way = self.take_word()?.to_lowercase();
                if command == "flip" {
                    call("xtFlipImage", vec![image, Expr::Literal(way)])
                } else {
                    let degrees = self.parse_expr()?;
                    call("xtRotateImage", vec![image, degrees])
                }
            }
            // `crop <image> to <left>,<top>,<right>,<bottom>` (IMG-9).
            "crop" => {
                let image = long_id(self.parse_object_operand()?);
                if !self.is_word("to") {
                    return Err(self.err_here("Expected to and a rectangle here"));
                }
                self.pos += 1;
                let rect = self.parse_value_list()?;
                call("xtCropImage", vec![image, rect])
            }
            "resolve" => {
                self.pos += 1;
                let by_id = self.is_word("id");
                if by_id {
                    self.pos += 1;
                }
                let image = self.parse_expr()?;
                if !(self.is_word("relative") && self.is_word_at(1, "to")) {
                    return Err(self.err_here("Expected relative to and an object here"));
                }
                self.pos += 2;
                let object = self.parse_object_operand()?;
                let by_id = Expr::Literal(by_id.to_string());
                call("xtResolveImage", vec![image, by_id, long_id(object)])
            }
            _ => {
                let first = self
                    .export_format_at(0)
                    .filter(|_| self.is_word_at(1, "to"));
                let image = if first.is_some() {
                    self.pos += 1;
                    Expr::Call {
                        name: "xtSelectedImage".to_string(),
                        args: Vec::new(),
                    }
                } else {
                    long_id(self.parse_object_operand()?)
                };
                self.no_mask_or_metadata()?;
                let line = self.tokens[self.pos].line;
                self.pos += 1; // `to`
                if self.is_word("file") && !self.is_line_end_at(1) {
                    self.pos += 1;
                    let path = self.parse_expr()?;
                    let format = self.parse_export_format(first)?;
                    return call("xtExportToFile", [vec![image, path], format].concat());
                }
                let (tl, tc) = (self.tokens[self.pos].line, self.tokens[self.pos].col);
                let container = self.parse_primary()?;
                let Some(target) = expr_to_target(container) else {
                    return Err(XtError::at(
                        tl,
                        tc,
                        "Expected a container, or file and its path, here",
                    ));
                };
                check_not_constant(&target, tl, tc)?;
                let format = self.parse_export_format(first)?;
                // Only an image's picture goes into the container; anything
                // else leaves it alone and says so in the result.
                let ask = |name: &str, args| Expr::Call {
                    name: name.to_string(),
                    args,
                };
                Ok(StmtKind::If {
                    cond: Expr::Binary {
                        op: BinOp::Eq,
                        left: Box::new(ask("xtCanExport", vec![image.clone()])),
                        right: Box::new(Expr::Literal("true".to_string())),
                    },
                    then_body: vec![Stmt {
                        line,
                        kind: StmtKind::Put {
                            value: ask("xtExportedImage", [vec![image], format].concat()),
                            target: Some((Placement::Into, target)),
                        },
                    }],
                    else_body: Vec::new(),
                })
            }
        }
    }

    /// After `export` or `import`: `snapshot from [rect <rect> of] <object>
    /// [with|without effects] [at size <size>]`, and for export `to
    /// <container>|file <path> [as <format>]` (SNP-1, SNP-2).
    fn parse_snapshot(&mut self, command: &str) -> Result<StmtKind, XtError> {
        self.pos += 1;
        if !self.is_word("from") {
            return Err(self.err_here(format!(
                "Choosing the place with the mouse isn't built yet; say what to draw: {command} snapshot from <object>"
            )));
        }
        self.pos += 1;
        let mut rect = None;
        if self.is_word("rect") || self.is_word("rectangle") {
            self.pos += 1;
            // A word right before `of` is a variable with the rect, not a
            // property of the object.
            let variable = self.word_at(0).map(str::to_string);
            rect = Some(Box::new(match variable {
                Some(word) if self.is_word_at(1, "of") && is_identifier(&word) => {
                    self.pos += 1;
                    Expr::Var(word)
                }
                _ => self.parse_value_list()?,
            }));
            if !self.is_word("of") {
                return Err(self.err_here(
                    "A snapshot of the screen isn't built yet; add of and an object, such as of this card",
                ));
            }
            self.pos += 1;
        }
        let of = self.parse_object_operand()?;
        let mut effects = false;
        let mut size = None;
        loop {
            if (self.is_word("with") || self.is_word("without")) && self.is_word_at(1, "effects") {
                effects = self.is_word("with");
                self.pos += 2;
            } else if self.is_word("at") && self.is_word_at(1, "size") && size.is_none() {
                self.pos += 2;
                size = Some(Box::new(self.parse_value_list()?));
            } else {
                break;
            }
        }
        self.no_mask_or_metadata()?;
        let picture = Expr::Snapshot {
            of,
            rect,
            size,
            effects,
        };
        if command == "import" {
            return Ok(StmtKind::Call {
                name: "xtImportSnapshot".to_string(),
                args: vec![picture],
            });
        }
        if !self.is_word("to") {
            return Err(self.err_here("Expected to, and a container or file and its path, here"));
        }
        self.pos += 1;
        if self.is_word("file") && !self.is_line_end_at(1) {
            self.pos += 1;
            let path = self.parse_expr()?;
            let format = self.parse_export_format(None)?;
            return Ok(StmtKind::Call {
                name: "xtSnapshotToFile".to_string(),
                args: [vec![picture, path], format].concat(),
            });
        }
        let (line, col) = (self.tokens[self.pos].line, self.tokens[self.pos].col);
        let container = self.parse_primary()?;
        let Some(target) = expr_to_target(container) else {
            return Err(XtError::at(
                line,
                col,
                "Expected a container, or file and its path, here",
            ));
        };
        check_not_constant(&target, line, col)?;
        let format = self.parse_export_format(None)?;
        Ok(StmtKind::Put {
            value: Expr::Call {
                name: "xtSnapshotAs".to_string(),
                args: [vec![picture], format].concat(),
            },
            target: Some((Placement::Into, target)),
        })
    }

    /// `as PNG` after `export ... to ...`. With none, the one named first,
    /// else `paint`, as in OpenXTalk.
    ///
    /// Then `with standard|optimized palette`, `with <number> color
    /// [optimized] palette`, or `with palette <colors>` (IMG-12). Gives the
    /// format, the kind of palette, and its number or list.
    fn parse_export_format(&mut self, first: Option<String>) -> Result<Vec<Expr>, XtError> {
        let mut format = first.unwrap_or_else(|| "paint".to_string());
        if self.is_word("as") {
            self.pos += 1;
            format = self
                .export_format_at(0)
                .ok_or_else(|| self.err_here("Expected PNG, JPEG, GIF, BMP, or paint here"))?;
            self.pos += 1;
        }
        let literal = |s: &str| Expr::Literal(s.to_string());
        let mut palette = (literal(""), literal(""));
        if self.is_word("with") && !self.is_word_at(1, "mask") && !self.is_word_at(1, "metadata") {
            self.pos += 1;
            let kind = ["standard", "optimized"]
                .into_iter()
                .find(|w| self.is_word(w) && self.is_word_at(1, "palette"));
            if let Some(kind) = kind {
                self.pos += 2;
                palette.0 = literal(kind);
            } else if self.is_word("palette") {
                self.pos += 1;
                palette = (literal("list"), self.parse_expr()?);
            } else {
                palette = (literal("count"), self.parse_expr()?);
                let wrong = "Expected a palette here: standard palette, optimized palette, 16 color palette, or palette and a list of colors";
                if !(self.is_word("color") || self.is_word("colour")) {
                    return Err(self.err_here(wrong));
                }
                self.pos += 1;
                if self.is_word("optimized") {
                    self.pos += 1;
                }
                if !self.is_word("palette") {
                    return Err(self.err_here(wrong));
                }
                self.pos += 1;
            }
        }
        self.no_mask_or_metadata()?;
        Ok(vec![Expr::Literal(format), palette.0, palette.1])
    }

    fn no_mask_or_metadata(&self) -> Result<(), XtError> {
        if self.is_word("with") {
            return Err(self.err_here("A picture's mask file and metadata aren't built yet"));
        }
        Ok(())
    }

    fn parse_put_target(&mut self) -> Result<Option<(Placement, Target)>, XtError> {
        // `put x to y` for `put x into y` (TOL-3).
        let placement = if self.is_word("into") || (self.lenient && self.is_word("to")) {
            Placement::Into
        } else if self.is_word("before") {
            Placement::Before
        } else if self.is_word("after") {
            Placement::After
        } else {
            return Ok(None);
        };
        self.pos += 1;
        if self.is_line_end() {
            return Err(self.err_here("Expected a variable name here"));
        }
        let (line, col) = {
            let t = &self.tokens[self.pos];
            (t.line, t.col)
        };
        self.check_not_script_constant(line, col)?;
        let expr = self.parse_primary()?;
        match expr_to_target(expr) {
            Some(target) => {
                check_not_constant(&target, line, col)?;
                Ok(Some((placement, target)))
            }
            None => Err(XtError::at(
                line,
                col,
                "You can only put into a variable, or a chunk of one",
            )),
        }
    }

    /// A line that starts with a word that is not a built-in command is a
    /// message to a user handler (spec CTX-6), unless an operator follows,
    /// in which case it is an expression.
    fn parse_call_or_eval(&mut self) -> Result<StmtKind, XtError> {
        // A line that starts with a chunk expression is an expression.
        let save = self.pos;
        let starts_chunk = matches!(self.try_parse_chunk(), Ok(Some(_)));
        self.pos = save;
        let starts_object = matches!(self.try_parse_object(), Ok(Some(_)));
        self.pos = save;
        if starts_chunk || starts_object {
            return Ok(StmtKind::Eval(self.parse_expr()?));
        }
        if let Some(name) = self.word_at(0).map(|w| w.to_string()) {
            let is_the_form = name.eq_ignore_ascii_case("the") && self.word_at(1).is_some();
            if !is_the_form
                && !self.adjacent_paren()
                && (!self.operator_at(1) || self.negative_argument())
            {
                self.pos += 1;
                let args = self.parse_args(None)?;
                return Ok(StmtKind::Call { name, args });
            }
        }
        Ok(StmtKind::Eval(self.parse_expr()?))
    }

    // ----- arguments -----------------------------------------------------

    /// Is the argument list over? It ends at the end of the line, at `else`,
    /// or at the closing parenthesis of a function call.
    fn args_done(&self, closer: Option<&str>) -> bool {
        if self.is_line_end() || self.is_word("else") {
            return true;
        }
        match closer {
            Some(c) => self.is_op(c),
            None => false,
        }
    }

    /// The space-style form of `parse_args`: each argument one token or a
    /// parenthesized expression. None (position unspecified) if the
    /// arguments aren't written that way.
    fn parse_space_args(&mut self, closer: Option<&str>) -> Option<Vec<Expr>> {
        // `f(not tDone)` is one argument: `not` there is the operator.
        if self.is_word("not") && self.starts_operand(1) {
            return None;
        }
        let mut args = Vec::new();
        let first = self.parse_primary().ok()?;
        if self.args_done(closer) || !self.starts_plain_operand(0) || self.operator_at(0) {
            return None;
        }
        args.push(first);
        while !self.args_done(closer) {
            if !self.starts_plain_operand(0) || self.operator_at(0) {
                return None;
            }
            args.push(self.parse_primary().ok()?);
        }
        Some(args)
    }

    /// Arguments in either style (spec HND-12). In the space style each
    /// argument is a single token. In the comma style each is a full expression.
    fn parse_args(&mut self, closer: Option<&str>) -> Result<Vec<Expr>, XtError> {
        let saved = std::mem::replace(&mut self.comma_values, false);
        let out = self.parse_args_inner(closer);
        self.comma_values = saved;
        out
    }

    fn parse_args_inner(&mut self, closer: Option<&str>) -> Result<Vec<Expr>, XtError> {
        let mut args = Vec::new();
        if self.args_done(closer) {
            return Ok(args);
        }

        // Try the space style first, unless `as a <kind>` (TYP-4) is among
        // the arguments: `f("5" as a number)` is one argument, not four.
        let start = self.pos;
        if !self.as_kind_before(closer) {
            self.space_args += 1;
            let attempt = self.parse_space_args(closer);
            self.space_args -= 1;
            if let Some(args) = attempt {
                return Ok(args);
            }
        }
        self.pos = start;

        // Comma style. An empty argument is empty, as in LiveCode:
        // `revDataFromQuery(,,tID,tSQL)` (HND-14).
        loop {
            if self.is_op(",") || (closer.is_some_and(|c| self.is_op(c)) && !args.is_empty()) {
                args.push(Expr::Literal(String::new()));
            } else {
                args.push(self.parse_expr()?);
            }
            if self.is_op(",") {
                self.pos += 1;
            } else {
                break;
            }
        }
        if !self.args_done(closer) {
            if self.starts_plain_operand(0) {
                return Err(self.err_here(
                    "Wrap this argument in parentheses, or separate the arguments with commas",
                ));
            }
            return Err(self.unexpected_here());
        }
        Ok(args)
    }

    // ----- expressions ---------------------------------------------------

    fn parse_expr(&mut self) -> Result<Expr, XtError> {
        self.parse_binary(0)
    }

    /// If an operator at this level starts at `offset`, return it and how many tokens it spans.
    fn match_op_at(&self, level: usize, offset: usize) -> Option<(BinOp, usize)> {
        for (pattern, op) in LEVELS[level] {
            let parts: Vec<&str> = pattern.split(' ').collect();
            let all_match = parts.iter().enumerate().all(|(i, part)| {
                self.token_text_at(offset + i)
                    .is_some_and(|t| t.eq_ignore_ascii_case(part))
            });
            // `if tWhere is before then` compares with the word itself: these
            // are operators only with something to compare after them.
            let needs_operand = matches!(parts.last(), Some(&"before" | &"after"));
            if all_match && (!needs_operand || !self.ends_value_at(offset + parts.len())) {
                return Some((*op, parts.len()));
            }
        }
        None
    }

    /// Does any binary operator start at `offset`?
    fn operator_at(&self, offset: usize) -> bool {
        (0..LEVELS.len()).any(|level| self.match_op_at(level, offset).is_some())
    }

    fn parse_binary(&mut self, level: usize) -> Result<Expr, XtError> {
        if level == LEVELS.len() {
            return self.parse_unary();
        }
        let mut left = self.parse_comparand(level)?;
        loop {
            // `is an array` binds like `is`, the comparison it reads as.
            if level == EQUALITY_LEVEL {
                if let Some((negate, width)) = self.is_an_array_at() {
                    self.pos += width;
                    left = Expr::IsArray {
                        value: Box::new(left),
                        negate,
                    };
                    continue;
                }
                // `is [not] among the items|words|lines|chars of x` (OPR-3)
                let negate = self.is_word_at(1, "not");
                let at = if negate { 2 } else { 1 };
                if self.is_word("is")
                    && self.is_word_at(at, "among")
                    && self.is_word_at(at + 1, "the")
                    && self.chunk_kind_at(at + 2).is_some()
                    && self.is_word_at(at + 3, "of")
                {
                    let kind = self.chunk_kind_at(at + 2).unwrap_or(ChunkKind::Item);
                    self.pos += at + 4;
                    let haystack = self.parse_binary(level + 1)?;
                    left = Expr::Among {
                        needle: Box::new(left),
                        kind,
                        haystack: Box::new(haystack),
                        negate,
                    };
                    continue;
                }
                // `is [not] among the keys of a`: one of its keys, as in
                // LiveCode (OPR-6); keys are lines of `the keys of a`.
                if self.is_word("is")
                    && self.is_word_at(at, "among")
                    && self.is_word_at(at + 1, "the")
                    && self.is_word_at(at + 2, "keys")
                    && self.is_word_at(at + 3, "of")
                {
                    self.pos += at + 4;
                    let array = self.parse_binary(level + 1)?;
                    left = Expr::Among {
                        needle: Box::new(left),
                        kind: ChunkKind::Line,
                        haystack: Box::new(Expr::Keys(Box::new(array))),
                        negate,
                    };
                    continue;
                }
                // `if tList not empty`: the `is` left out (TOL-11).
                if self.lenient && self.is_word("not") && self.is_word_at(1, "empty") {
                    self.pos += 2;
                    left = Expr::Binary {
                        op: BinOp::Ne,
                        left: Box::new(left),
                        right: Box::new(Expr::Literal(String::new())),
                    };
                    continue;
                }
                // `is [not] within <rect>` (OPR-4)
                let negate = self.is_word_at(1, "not");
                let at = if negate { 2 } else { 1 };
                if self.is_word("is") && self.is_word_at(at, "within") {
                    self.pos += at + 1;
                    let rect = self.parse_comparand(level)?;
                    left = Expr::Within {
                        point: Box::new(left),
                        rect: Box::new(rect),
                        negate,
                    };
                    continue;
                }
                if let Some((kind, negate, width)) = self.is_strictly_at() {
                    self.pos += width;
                    left = Expr::IsStrictly {
                        value: Box::new(left),
                        kind,
                        negate,
                    };
                    continue;
                }
                if let Some((check, negate, width)) = self.is_a_type_at() {
                    self.pos += width;
                    left = Expr::IsType {
                        value: Box::new(left),
                        check,
                        negate,
                    };
                    continue;
                }
            }
            let Some((op, width)) = self.match_op_at(level, 0) else {
                break;
            };
            self.pos += width;
            let right = self.parse_comparand(level)?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// One side of an operator at `level`. At the level of `is` and `=`,
    /// in an `if` condition, a comma list is one value: `if tColor is
    /// 0,0,0`, `if x,y is within tRect` (OPR-5).
    fn parse_comparand(&mut self, level: usize) -> Result<Expr, XtError> {
        let mut value = self.parse_binary(level + 1)?;
        while level == EQUALITY_LEVEL
            && self.comma_values
            && self.is_op(",")
            && self.starts_operand(1)
        {
            self.pos += 1;
            let next = self.parse_binary(level + 1)?;
            value = Expr::Binary {
                op: BinOp::Concat,
                left: Box::new(Expr::Binary {
                    op: BinOp::Concat,
                    left: Box::new(value),
                    right: Box::new(Expr::Literal(",".to_string())),
                }),
                right: Box::new(next),
            };
        }
        Ok(value)
    }

    fn parse_unary(&mut self) -> Result<Expr, XtError> {
        self.nested(Self::parse_unary_inner)
    }

    fn parse_unary_inner(&mut self) -> Result<Expr, XtError> {
        if self.is_op("-") {
            self.pos += 1;
            return Ok(Expr::Neg(Box::new(self.parse_unary()?)));
        }
        // `not` is an operator only where an operand follows (spec CTX-5).
        if self.is_word("not") && self.starts_operand(1) {
            self.pos += 1;
            return Ok(Expr::Not(Box::new(self.parse_unary()?)));
        }
        let mut value = self.parse_primary()?;
        // `x as an integer` (TYP-4) takes the value just before it, as a
        // function takes its parameter: `1 + 2 as a string` converts the 2.
        // Only with `a`/`an` and a kind next, so `go stack "x" as palette`
        // and `save stack "x" as tPath` keep their meaning.
        while let Some((kind, width)) = self.as_kind_at() {
            self.pos += width;
            value = Expr::As {
                value: Box::new(value),
                kind,
            };
        }
        Ok(value)
    }

    /// Is there an `as a|an <kind>` (TYP-4) before the arguments end, at
    /// the arguments' own depth of parentheses?
    fn as_kind_before(&mut self, closer: Option<&str>) -> bool {
        let start = self.pos;
        let mut depth = 0usize;
        let mut found = false;
        while let Some(tok) = self.peek() {
            match &tok.kind {
                TokenKind::Op(o) if o == "(" || o == "[" => depth += 1,
                TokenKind::Op(o) if (o == ")" || o == "]") && depth > 0 => depth -= 1,
                TokenKind::Op(o) if depth == 0 && closer == Some(o.as_str()) => break,
                TokenKind::Newline => break,
                _ => {}
            }
            if depth == 0 && self.as_kind_at().is_some() {
                found = true;
                break;
            }
            self.pos += 1;
        }
        self.pos = start;
        found
    }

    /// At `as a|an <kind>` (TYP-4)? The kind and how many tokens it takes.
    fn as_kind_at(&self) -> Option<(ValueKind, usize)> {
        if !self.is_word("as") || !(self.is_word_at(1, "a") || self.is_word_at(1, "an")) {
            return None;
        }
        let kind = match self.word_at(2)?.to_lowercase().as_str() {
            "array" => ValueKind::Array,
            "name" | "string" => ValueKind::String,
            "binary" if self.is_word_at(3, "string") => return Some((ValueKind::BinaryString, 4)),
            // `list`, as SenseTalk and xTalk Builder name one (ARR-17).
            "sequence" | "list" => ValueKind::Sequence,
            "dictionary" | "propertylist" => ValueKind::Dictionary,
            // SenseTalk's `property list` (ARR-19): two words.
            "property" if self.is_word_at(3, "list") => return Some((ValueKind::Dictionary, 4)),
            "number" => ValueKind::Number,
            "integer" => ValueKind::Integer,
            "boolean" => ValueKind::Boolean,
            _ => return None,
        };
        Some((kind, 3))
    }

    /// At `is [not] strictly <kind>` (TYP-3)? The kind, whether it is
    /// negated, and how many tokens it takes: `nothing` has no article.
    fn is_strictly_at(&self) -> Option<(ValueKind, bool, usize)> {
        if !self.is_word("is") {
            return None;
        }
        let negate = self.is_word_at(1, "not");
        let at = if negate { 2 } else { 1 };
        if !self.is_word_at(at, "strictly") {
            return None;
        }
        if self.is_word_at(at + 1, "nothing") {
            return Some((ValueKind::Nothing, negate, at + 2));
        }
        if !(self.is_word_at(at + 1, "a") || self.is_word_at(at + 1, "an")) {
            return None;
        }
        let kind = match self.word_at(at + 2)?.to_lowercase().as_str() {
            "boolean" => ValueKind::Boolean,
            "integer" => ValueKind::Integer,
            "real" => ValueKind::Real,
            "string" => ValueKind::String,
            "array" => ValueKind::Array,
            // `list`, as SenseTalk and xTalk Builder name one (ARR-17).
            "sequence" | "list" => ValueKind::Sequence,
            "dictionary" | "propertylist" => ValueKind::Dictionary,
            "property" if self.is_word_at(at + 3, "list") => {
                return Some((ValueKind::Dictionary, negate, at + 4));
            }
            "binary" if self.is_word_at(at + 3, "string") => {
                return Some((ValueKind::BinaryString, negate, at + 4));
            }
            _ => return None,
        };
        Some((kind, negate, at + 3))
    }

    fn parse_primary(&mut self) -> Result<Expr, XtError> {
        let tok = match self.peek() {
            Some(t) => t.clone(),
            None => return Err(self.err_here("Expected a value here")),
        };
        match tok.kind {
            TokenKind::Str(s) => {
                self.pos += 1;
                Ok(Expr::Literal(s))
            }
            TokenKind::Number(n) => {
                self.pos += 1;
                Ok(Expr::Literal(n))
            }
            TokenKind::Word(w) if w.starts_with('$') => {
                // `$HOME`: an environment variable (ENV-1), which is a
                // global variable in every handler (ENV-2).
                self.pos += 1;
                Ok(Expr::Var(w))
            }
            TokenKind::Word(w) => {
                // `url "file:notes.txt"` (URL-1): only with a value after it,
                // so a variable named `url` still works.
                // `there is a|an|no <object>`, `there is not a <object>`
                // (OBJ-20), as in HyperTalk and LiveCode.
                // `msg`, `message box` (MSG-1).
                if w.eq_ignore_ascii_case("msg") || w.eq_ignore_ascii_case("message") {
                    if let Some(len) = self.message_box_at(0, false) {
                        self.pos += len;
                        return Ok(Expr::The("messagebox".to_string()));
                    }
                }
                // `menu "Font"` as a value (MNU-20): only with a string or
                // a parenthesis next, so a variable named `menu` still works.
                if w.eq_ignore_ascii_case("menu")
                    && matches!(
                        self.tokens.get(self.pos + 1).map(|t| &t.kind),
                        Some(TokenKind::Str(_))
                    )
                {
                    self.pos += 1;
                    let menu = Box::new(self.parse_primary()?);
                    return Ok(Expr::MenuText(menu));
                }
                if w.eq_ignore_ascii_case("there") && self.is_word_at(1, "is") {
                    let save = self.pos;
                    self.pos += 2;
                    let mut negate = false;
                    if self.is_word("not") {
                        self.pos += 1;
                        negate = true;
                    }
                    if self.is_word("no") {
                        self.pos += 1;
                        negate = !negate;
                    } else if self.is_word("a") || self.is_word("an") {
                        self.pos += 1;
                    }
                    if self.is_word("file") || self.is_word("folder") || self.is_word("directory") {
                        let folder = !self.is_word("file");
                        self.pos += 1;
                        let path = self.parse_primary()?;
                        return Ok(Expr::PathExists {
                            path: Box::new(path),
                            folder,
                            negate,
                        });
                    }
                    // `there is a menu "Font"`, `there is a menuItem "Copy"
                    // in menu "Edit"` (MNU-19).
                    if self.is_word("menu") {
                        self.pos += 1;
                        let menu = Box::new(self.parse_primary()?);
                        return Ok(Expr::MenuThere {
                            item: None,
                            menu,
                            negate,
                        });
                    }
                    if self.is_word("menuitem") {
                        self.pos += 1;
                        let item = Box::new(self.parse_primary()?);
                        if !(self.is_word("in") || self.is_word("of"))
                            || !self.is_word_at(1, "menu")
                        {
                            return Err(self.err_here(
                                "Expected 'in menu' here, as in: there is a menuItem \"Copy\" in menu \"Edit\"",
                            ));
                        }
                        self.pos += 2;
                        let menu = Box::new(self.parse_primary()?);
                        return Ok(Expr::MenuThere {
                            item: Some(item),
                            menu,
                            negate,
                        });
                    }
                    // `there is a process "x"` (OBJ-45): one of the
                    // openProcesses, as in OpenXTalk.
                    if self.is_word("process") && self.tokens.get(self.pos + 1).is_some() {
                        self.pos += 1;
                        let name = self.parse_primary()?;
                        return Ok(Expr::Among {
                            needle: Box::new(name),
                            kind: ChunkKind::Line,
                            haystack: Box::new(Expr::The("openprocesses".to_string())),
                            negate,
                        });
                    }
                    if let Some(spec) = self.try_parse_object()? {
                        return Ok(Expr::ThereIs { spec, negate });
                    }
                    // `there is a line 1 of x` (OBJ-45): a chunk is not an
                    // object; a chunk of a field stands for the field.
                    let at_chunk = self.pos;
                    if let Some(chunk) = self.try_parse_chunk()? {
                        return Ok(chunk_exists(chunk, negate));
                    }
                    self.pos = at_chunk;
                    // `there is a tObj`: the object whose reference a
                    // variable holds (TOL-7).
                    if self.lenient
                        && self.word_at(0).is_some_and(is_identifier)
                        && !self.word_at(0).is_some_and(is_constant)
                    {
                        // An element too: `there is not a sServers[tPort]`.
                        let value = if self.is_op_at(1, "[") {
                            self.parse_primary()?
                        } else {
                            Expr::Var(self.take_word()?)
                        };
                        return Ok(Expr::ThereIs {
                            spec: ObjSpec::Value(Box::new(value)),
                            negate,
                        });
                    }
                    self.pos = save;
                }
                if w.eq_ignore_ascii_case("url") && self.url_follows() {
                    self.pos += 1;
                    return Ok(Expr::Url(Box::new(self.parse_primary()?)));
                }
                if let Some(spec) = self.try_parse_object()? {
                    return Ok(Expr::Object(spec));
                }
                if w.eq_ignore_ascii_case("the")
                    && (self.word_at(1).is_some()
                        || self.is_op_at(1, "(")
                        || (self.lenient
                            && matches!(
                                self.tokens.get(self.pos + 1).map(|t| &t.kind),
                                Some(TokenKind::Str(_))
                            )))
                {
                    return self.parse_the();
                }
                if let Some(chunk) = self.try_parse_chunk()? {
                    return Ok(chunk);
                }
                // `loc of me`, `number of codepoints of x`: a property or
                // function without `the`, as LiveCode scripts write
                // (EXP-7). Not inside space-style arguments.
                // `dropShadow[color] of btn 1`: a keyed property without
                // `the` (TOL-8); an array element is never followed by
                // `of`, so nothing else reads this way.
                if self.lenient
                    && self.space_args == 0
                    && self.pos > 0
                    && self.is_op_at(1, "[")
                    // `line a[i] of x` is an array's element, though.
                    && !self.after_selector_word()
                {
                    let mut k = 2;
                    let mut depth = 1;
                    while let Some(t) = self.tokens.get(self.pos + k) {
                        match &t.kind {
                            TokenKind::Op(o) if o == "[" => depth += 1,
                            TokenKind::Op(o) if o == "]" => {
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                            TokenKind::Newline => break,
                            _ => {}
                        }
                        k += 1;
                    }
                    if depth == 0 && self.is_word_at(k + 1, "of") {
                        self.pos -= 1; // parse_the steps over the word before the name
                        return self.parse_the();
                    }
                }
                // `short name of the target`, without `the` (EXP-10).
                if self.lenient
                    && self.pos > 0
                    && ["short", "long", "abbreviated", "abbrev", "abbr"]
                        .contains(&w.to_lowercase().as_str())
                    && (self.is_word_at(1, "name") || self.is_word_at(1, "id"))
                    && self.is_word_at(2, "of")
                {
                    self.pos -= 1;
                    return self.parse_the();
                }
                if self.space_args == 0
                    && self.is_word_at(1, "of")
                    && self.pos > 0
                    && (known_property_or_function(&w) || self.num_count_at(0))
                {
                    self.pos -= 1; // parse_the steps over the word before the name
                    return self.parse_the();
                }
                // `thumbPos of me`, `imageData of image "a"`: any property
                // without `the`, when an object follows `of` (EXP-10). A
                // variable is never followed by `of` and an object, so
                // nothing else reads this way.
                if self.lenient
                    && self.space_args == 0
                    && self.is_word_at(1, "of")
                    && self.pos > 0
                    && !self.in_selector
                    && !self.after_selector_word()
                    && !w.eq_ignore_ascii_case("it")
                    && is_identifier(&w)
                    && !is_constant(&w)
                    && self.object_at(2)
                {
                    self.pos -= 1;
                    return self.parse_the();
                }
                // `exists(button "OK")`, `existence(tRef)` (OBJ-42): `there
                // is a`, as a function. An object, or a value holding its
                // reference; anything else is false, never an error.
                let exists =
                    w.eq_ignore_ascii_case("exists") || w.eq_ignore_ascii_case("existence");
                // `measureText(tText, button "OK" [, "size"])` (MSR-2): the
                // object is a reference, as in `exists`, not its contents.
                if w.eq_ignore_ascii_case("measuretext") && self.adjacent_paren() {
                    self.pos += 2;
                    let text = self.parse_expr()?;
                    if !self.is_op(",") {
                        return Err(self.err_here(
                            "measureText takes the text, then the object whose font it is in",
                        ));
                    }
                    self.pos += 1;
                    let of = match self.try_parse_object()? {
                        Some(spec) => spec,
                        None => ObjSpec::Value(Box::new(self.parse_expr()?)),
                    };
                    let mode = if self.is_op(",") {
                        self.pos += 1;
                        Some(Box::new(self.parse_expr()?))
                    } else {
                        None
                    };
                    if !self.is_op(")") {
                        return Err(self.err_here("Expected a closing parenthesis here"));
                    }
                    self.pos += 1;
                    return Ok(Expr::MeasureText {
                        text: Box::new(text),
                        of,
                        mode,
                    });
                }
                if exists && self.adjacent_paren() {
                    self.pos += 2;
                    let found = match self.try_parse_object()? {
                        Some(spec) => Expr::ThereIs {
                            spec,
                            negate: false,
                        },
                        // A chunk (OBJ-45): false, unless it is of a field,
                        // when it is whether the field exists.
                        None => match self.parse_expr()? {
                            chunk @ Expr::Chunk { .. } => chunk_exists(chunk, false),
                            value => Expr::ThereIs {
                                spec: ObjSpec::Value(Box::new(value)),
                                negate: false,
                            },
                        },
                    };
                    if !self.is_op(")") {
                        return Err(self.err_here("Expected a closing parenthesis here"));
                    }
                    self.pos += 1;
                    return Ok(found);
                }
                if self.adjacent_paren() || self.spaced_call() {
                    self.pos += 2; // the name and the opening parenthesis
                    let args = self.parse_args(Some(")"))?;
                    if !self.is_op(")") {
                        return Err(self.err_here("Expected a closing parenthesis here"));
                    }
                    self.pos += 1;
                    // `selectedObject()`, `selObj()`: as `the` reads them (EXP-12).
                    let canonical = property_synonym(&w.to_lowercase());
                    if args.is_empty() && CALL_FORMS.contains(&canonical.as_str()) {
                        return Ok(Expr::The(canonical));
                    }
                    return Ok(Expr::Call { name: w, args });
                }
                self.pos += 1;
                // A constant the script declared (CST-1).
                if let Some(v) = self.constants.get(&w.to_lowercase()) {
                    return Ok(Expr::Literal(v.clone()));
                }
                // `a["k"]`, `a["k"][2]`: an element of an array (ARR-1).
                if self.is_op("[") {
                    let keys = self.parse_subscripts()?;
                    return Ok(Expr::Element { var: w, keys });
                }
                Ok(Expr::Var(w))
            }
            TokenKind::Op(o) if o == "{" => self.parse_array_literal(),
            TokenKind::Op(o) if o == "[" => self.parse_list_literal(),
            TokenKind::Op(o) if o == "(" => {
                self.pos += 1;
                // `(pLeft, pTop)`: a comma list in parentheses is one value
                // (SET-1). Inside space-style arguments the parentheses
                // group as usual.
                let saved = self.space_args;
                self.space_args = 0;
                let commas = std::mem::replace(&mut self.comma_values, false);
                // EXP-15: nor does an object's selector reach inside, so
                // `go cd (selectedText of me)` reads `of me` in them.
                let selector = std::mem::replace(&mut self.in_selector, false);
                let inner = self.parse_value_list();
                self.space_args = saved;
                self.comma_values = commas;
                self.in_selector = selector;
                let inner = inner?;
                if !self.is_op(")") {
                    return Err(self.err_here("Expected a closing parenthesis here"));
                }
                self.pos += 1;
                Ok(inner)
            }
            _ => Err(XtError::at(tok.line, tok.col, "Expected a value here")),
        }
    }

    /// `{key: value, ...}` (ARR-8). Keys and values are full expressions.
    /// A literal may run over several lines and may end with a comma; input
    /// that ends inside one is incomplete, so the prompt asks for more.
    fn parse_array_literal(&mut self) -> Result<Expr, XtError> {
        let saved = std::mem::replace(&mut self.comma_values, false);
        let out = self.parse_array_literal_inner();
        self.comma_values = saved;
        out
    }

    fn parse_array_literal_inner(&mut self) -> Result<Expr, XtError> {
        self.pos += 1; // `{`
        let mut entries = Vec::new();
        loop {
            self.skip_newlines();
            if self.at_end() {
                return Err(self.incomplete("This array literal is missing its closing '}'"));
            }
            if self.is_op("}") {
                self.pos += 1;
                return Ok(Expr::ArrayLiteral(entries));
            }
            let key = self.parse_expr()?;
            self.skip_newlines();
            if !self.is_op(":") {
                return Err(self.err_here(
                    "Expected ':' here, between a key and its value, as in: {\"name\": \"Ada\"}",
                ));
            }
            self.pos += 1;
            self.skip_newlines();
            let value = self.parse_expr()?;
            entries.push((key, value));
            self.skip_newlines();
            if self.is_op(",") {
                self.pos += 1;
            } else if !self.is_op("}") {
                if self.at_end() {
                    return Err(self.incomplete("This array literal is missing its closing '}'"));
                }
                return Err(self.err_here("Expected ',' or '}' here"));
            }
        }
    }

    /// `[value, ...]` (ARR-9), with the same rules as `{...}`.
    fn parse_list_literal(&mut self) -> Result<Expr, XtError> {
        let saved = std::mem::replace(&mut self.comma_values, false);
        let out = self.parse_list_literal_inner();
        self.comma_values = saved;
        out
    }

    fn parse_list_literal_inner(&mut self) -> Result<Expr, XtError> {
        self.pos += 1; // `[`
        let mut items = Vec::new();
        loop {
            self.skip_newlines();
            if self.at_end() {
                return Err(self.incomplete("This list literal is missing its closing ']'"));
            }
            if self.is_op("]") {
                self.pos += 1;
                return Ok(Expr::ListLiteral(items));
            }
            items.push(self.parse_expr()?);
            self.skip_newlines();
            if self.is_op(",") {
                self.pos += 1;
            } else if !self.is_op("]") {
                if self.at_end() {
                    return Err(self.incomplete("This list literal is missing its closing ']'"));
                }
                return Err(self.err_here("Expected ',' or ']' here"));
            }
        }
    }

    /// `with shiftKey, commandKey`: the keys a `click at` or `drag` holds
    /// down (EVT-7), by their lowercase names.
    fn parse_held_keys(&mut self) -> Result<Vec<String>, XtError> {
        let mut keys = Vec::new();
        if !self.is_word("with") {
            return Ok(keys);
        }
        self.pos += 1;
        loop {
            let key = self.word_at(0).map(str::to_lowercase).unwrap_or_default();
            if ![
                "shiftkey",
                "optionkey",
                "altkey",
                "commandkey",
                "cmdkey",
                "controlkey",
                "ctrlkey",
            ]
            .contains(&key.as_str())
            {
                return Err(self.err_here(
                    "Expected a key here: shiftKey, optionKey, commandKey, or controlKey",
                ));
            }
            keys.push(key);
            self.pos += 1;
            if !(self.is_op(",") || self.is_word("and")) {
                return Ok(keys);
            }
            self.pos += 1;
        }
    }

    /// After `show` or `hide`: one of HyperCard's own windows, read to the
    /// end of the statement and named for a warning (WIN-18). libreXTalk
    /// has no such palettes (the maintainer plans a navigator for stack
    /// windows instead, 2026-12-05), so these lines only warn, and the rest
    /// of a script still compiles. `hide tool window at 10,10` too.
    fn hypercard_window(&mut self) -> Option<&'static str> {
        let start = usize::from(self.is_word("the"));
        let first = self.word_at(start)?.to_lowercase();
        let second = self.word_at(start + 1).map(str::to_lowercase);
        let second = second.as_deref();
        let (name, len) = match (first.as_str(), second) {
            ("scroll", Some("window")) => ("scroll window", 2),
            ("tool" | "tools", Some("window")) => ("tool window", 2),
            ("tools", _) => ("tool window", 1),
            ("pattern" | "patterns", Some("window")) => ("pattern window", 2),
            ("patterns", _) => ("pattern window", 1),
            ("fatbits", _) => ("FatBits window", 1),
            ("message" | "msg", Some("watcher")) => ("message watcher", 2),
            ("variable", Some("watcher")) => ("variable watcher", 2),
            // Not the message box: it is libreXTalk's too, and showing and
            // hiding it should work (maintainer, 2026-12-05).
            _ => return None,
        };
        // Only as the whole statement, or with `at x,y`, which is set aside.
        let end = start + len;
        let at_end = |p: &Self| p.is_line_end_at(end) || p.is_word_at(end, "else");
        if !(at_end(self) || self.is_word_at(end, "at")) {
            return None;
        }
        let save = self.pos;
        self.pos += end;
        if self.is_word("at") {
            self.pos += 1;
            // The location is read so its syntax is checked, then dropped.
            if self.parse_value_list().is_err() {
                self.pos = save;
                return None;
            }
        }
        Some(name)
    }

    /// How many words at `offset` name the message box (MSG-1): `msg`,
    /// `message box`, `msg window`, `the message`, `the message box`, and
    /// so on. A bare `message` is a variable name in many scripts, so it
    /// names the box only where `bare` allows: as a `put` target, as
    /// HyperCard stacks write `put x into message`.
    fn message_box_at(&self, offset: usize, bare: bool) -> Option<usize> {
        let the = usize::from(self.is_word_at(offset, "the"));
        let at = offset + the;
        let word = self.word_at(at)?.to_lowercase();
        if word != "msg" && word != "message" {
            return None;
        }
        let tail = usize::from(self.is_word_at(at + 1, "box") || self.is_word_at(at + 1, "window"));
        if word == "message" && the == 0 && tail == 0 && !bare {
            return None;
        }
        Some(the + 1 + tail)
    }

    /// The item after `doMenu`: an expression, or, as HyperCard stacks
    /// write it, the item's name in plain words up to the end of the line
    /// or a comma: `doMenu Copy Button`, `doMenu Find...` (MNU-17).
    fn parse_menu_item_name(&mut self) -> Result<Expr, XtError> {
        let save = self.pos;
        let dotted = matches!(self.word_at(0), Some(w) if w.ends_with('.') || w.ends_with('…'));
        if !dotted {
            if let Ok(expr) = self.parse_expr() {
                if self.is_line_end() || self.is_op(",") || self.is_word("else") {
                    return Ok(expr);
                }
            }
        }
        self.pos = save;
        let mut words = Vec::new();
        while let Some(TokenKind::Word(w)) = self.peek().map(|t| &t.kind) {
            if w.eq_ignore_ascii_case("else") {
                break;
            }
            words.push(w.clone());
            self.pos += 1;
        }
        if words.is_empty() || !(self.is_line_end() || self.is_op(",") || self.is_word("else")) {
            // Not plain words either: report the expression's own error.
            self.pos = save;
            let expr = self.parse_expr()?;
            return Ok(expr);
        }
        Ok(Expr::Literal(words.join(" ")))
    }

    /// At `of frame <number> of <image>` (IMG-20): the number and the
    /// image's long id. Anything else, such as a variable named `frame` that
    /// holds an object, is left as it was.
    fn try_frame(&mut self, prop: &str) -> Result<Option<(Expr, Expr)>, XtError> {
        if !self.is_word_at(1, "frame") || self.is_word_at(2, "of") || self.is_word_at(2, "to") {
            return Ok(None);
        }
        let save = self.pos;
        self.pos += 2;
        let Ok(number) = self.selector(Self::parse_expr) else {
            self.pos = save;
            return Ok(None);
        };
        if !self.is_prep() {
            self.pos = save;
            return Ok(None);
        }
        if !matches!(prop, "text" | "imagedata" | "alphadata" | "maskdata") {
            return Err(self.err_here(format!(
                "A frame of an image has no property '{prop}'. Try text, imageData, alphaData, or maskData"
            )));
        }
        self.pos += 1;
        let of = self.parse_object_operand()?;
        let name = "long id".to_string();
        Ok(Some((number, Expr::Prop { name, of })))
    }

    /// `menu "Tools"` or `menuItem <item> of menu "Tools"`: returns the
    /// item (if any) and the menu.
    fn parse_menu_target(&mut self) -> Result<(Option<Expr>, Expr), XtError> {
        if self.is_word("menuitem") {
            self.pos += 1;
            let item = self.selector(Self::parse_expr)?;
            if !self.is_prep() {
                return Err(self.err_here("Expected 'of' here, as in: menuItem 2 of menu \"Edit\""));
            }
            self.pos += 1;
            // `menuItem 2 of btn "Edit" of stack "Tools"`, or of `me` in a
            // menu button's own script (MetaCard's IDE): any button.
            if !self.is_word("menu") {
                let of = self.parse_object_operand().map_err(|_| {
                    self.err_here("Expected 'menu' here, as in: menuItem 2 of menu \"Edit\"")
                })?;
                let name = "long id".to_string();
                return Ok((Some(item), Expr::Prop { name, of }));
            }
            self.pos += 1;
            let menu = self.parse_primary()?;
            return Ok((Some(item), menu));
        }
        if !self.is_word("menu") {
            return Err(self.err_here("Expected 'menu' here"));
        }
        self.pos += 1;
        Ok((None, self.parse_primary()?))
    }

    /// One or more `[key]` after a variable name. Each key is a full
    /// expression, so `a[i + 1]` and `a[line 2 of x]` work.
    fn parse_subscripts(&mut self) -> Result<Vec<Expr>, XtError> {
        let saved = std::mem::replace(&mut self.comma_values, false);
        let out = self.parse_subscripts_inner();
        self.comma_values = saved;
        out
    }

    fn parse_subscripts_inner(&mut self) -> Result<Vec<Expr>, XtError> {
        let mut keys = Vec::new();
        while self.is_op("[") {
            self.pos += 1;
            let mut key = self.parse_expr()?;
            // `a[i, j]`: the parts joined with commas make one key, as
            // LiveCode's older multi-dimensional keys are (ARR-13).
            while self.is_op(",") {
                self.pos += 1;
                let next = self.parse_expr()?;
                key = Expr::Binary {
                    op: BinOp::Concat,
                    left: Box::new(Expr::Binary {
                        op: BinOp::Concat,
                        left: Box::new(key),
                        right: Box::new(Expr::Literal(",".to_string())),
                    }),
                    right: Box::new(next),
                };
            }
            keys.push(key);
            if !self.is_op("]") {
                return Err(self.err_here("Expected ']' here, to end the array key"));
            }
            self.pos += 1;
        }
        Ok(keys)
    }

    /// At `is an array` or `is not an array` (also `is a array`)? Returns
    /// whether it is negated and how many tokens it takes (ARR-6).
    fn is_an_array_at(&self) -> Option<(bool, usize)> {
        if !self.is_word("is") {
            return None;
        }
        let negate = self.is_word_at(1, "not");
        let at = if negate { 2 } else { 1 };
        let article = self.is_word_at(at, "an") || self.is_word_at(at, "a");
        (article && self.is_word_at(at + 1, "array")).then_some((negate, at + 2))
    }

    /// A date format at the current word, and how many words it takes:
    /// `seconds`, `dateItems`, `internet date`, or `[short | long |
    /// abbreviated] date | time` (DAT-1).
    fn date_format_at(&self, at: usize) -> Option<(crate::datetime::Format, usize)> {
        use crate::datetime::Format;
        let word = |i: usize| self.word_at(at + i).map(str::to_lowercase);
        let adjective = match word(0).as_deref() {
            Some("short") => Some("short"),
            Some("long") => Some("long"),
            Some("abbreviated" | "abbrev" | "abbr") => Some("abbr"),
            Some("internet") => Some("internet"),
            _ => None,
        };
        let mut noun_at = usize::from(adjective.is_some());
        // DAT-9: `the english date` is the same as `the date`; `the
        // system date` is the person's own form. Both come after the
        // adjective: `the long english date`, `the long system time`.
        let locale = match word(noun_at).as_deref() {
            Some("english") => Some(false),
            Some("system") => Some(true),
            _ => None,
        };
        if locale.is_some() {
            noun_at += 1;
            if !matches!(word(noun_at).as_deref(), Some("date" | "time")) {
                return None;
            }
        }
        let format = match (adjective, word(noun_at).as_deref()) {
            (None, Some("seconds" | "secs")) => Format::Seconds,
            (None, Some("dateitems")) => Format::DateItems,
            (None | Some("short"), Some("date")) => Format::ShortDate,
            (Some("long"), Some("date")) => Format::LongDate,
            (Some("abbr"), Some("date")) => Format::AbbrevDate,
            (Some("internet"), Some("date")) => Format::InternetDate,
            (None | Some("short"), Some("time")) => Format::ShortTime,
            (Some("long"), Some("time")) => Format::LongTime,
            (Some("abbr"), Some("time")) => Format::AbbrevTime,
            _ => return None,
        };
        let format = match (locale, format.of_system()) {
            (None, _) => format,
            (Some(true), of_system @ Format::System(_)) => of_system,
            (Some(false), Format::System(form)) => Format::English(form),
            // `the internet system date` is no form.
            _ => return None,
        };
        Some((format, noun_at + 1))
    }

    /// `<format> [and <format>]`, as `convert` takes.
    fn parse_date_formats(&mut self) -> Result<Vec<crate::datetime::Format>, XtError> {
        let mut formats = Vec::new();
        loop {
            let Some((format, width)) = self.date_format_at(0) else {
                return Err(self.err_here(
                    "Expected a date format here: seconds, dateItems, internet date, or short, long, or abbreviated date or time",
                ));
            };
            self.pos += width;
            formats.push(format);
            if !self.is_word("and") {
                return Ok(formats);
            }
            self.pos += 1;
        }
    }

    /// At `is [not] a|an <type>` (TYP-1)? Returns the check, whether it is
    /// negated, and how many tokens it takes. A word after `is a` that is
    /// not a type leaves this a comparison with a variable named `a`.
    fn is_a_type_at(&self) -> Option<(TypeCheck, bool, usize)> {
        if !self.is_word("is") {
            return None;
        }
        let negate = self.is_word_at(1, "not");
        let at = if negate { 2 } else { 1 };
        if !(self.is_word_at(at, "a") || self.is_word_at(at, "an")) {
            return None;
        }
        let check = match self.word_at(at + 1)?.to_lowercase().as_str() {
            "number" => TypeCheck::Number,
            "integer" => TypeCheck::Integer,
            "point" => TypeCheck::Point,
            "rect" | "rectangle" => TypeCheck::Rect,
            "boolean" => TypeCheck::Boolean,
            "date" => TypeCheck::Date,
            "color" | "colour" => TypeCheck::Color,
            // `is an ascii string` (TYP-2): two words.
            "ascii" if self.is_word_at(at + 2, "string") => {
                return Some((TypeCheck::Ascii, negate, at + 3));
            }
            // LiveCode 11's kinds of array (ARR-16).
            "sequence" | "list" => TypeCheck::Sequence,
            // SenseTalk's `property list` and `propertyList` (ARR-19).
            "dictionary" | "propertylist" => TypeCheck::Dictionary,
            "property" if self.is_word_at(at + 2, "list") => {
                return Some((TypeCheck::Dictionary, negate, at + 3));
            }
            "numeric" if self.is_word_at(at + 2, "sequence") => {
                return Some((TypeCheck::NumericSequence, negate, at + 3));
            }
            _ => return None,
        };
        Some((check, negate, at + 2))
    }

    /// After `answer` or `ask`: is this one of the dialog forms (DLG-1)?
    /// The words are not reserved, so `answer file` is the dialog only when
    /// what follows could not continue an expression that uses a variable
    /// named `file`: the end of the line, `with`, `of`, or the start of a
    /// prompt. `answer file & "!"` still shows the variable (DLG-3).
    fn dialog_form_at(&self, after_ask: bool) -> Option<DialogForm> {
        let word = self.word_at(0)?.to_lowercase();
        let form = match (after_ask, word.as_str()) {
            (false, "file") => DialogForm::AnswerFile,
            (true, "file") => DialogForm::AskFile,
            (false, "folder" | "directory") => DialogForm::AnswerFolder,
            (false, "files") => DialogForm::AnswerFiles,
            (false, "program") => DialogForm::AnswerProgram,
            (false, "color" | "colour") => DialogForm::AnswerColor,
            (false, "effect") => DialogForm::AnswerEffect,
            _ => return None,
        };
        let takes_prompt = matches!(
            form,
            DialogForm::AnswerFile
                | DialogForm::AnswerFiles
                | DialogForm::AskFile
                | DialogForm::AnswerFolder
                | DialogForm::AnswerProgram
        );
        let next_ok = self.is_line_end_at(1)
            || self.is_word_at(1, "with")
            || (takes_prompt && (self.is_word_at(1, "of") || self.starts_prompt_at(1)));
        next_ok.then_some(form)
    }

    /// Could the token at `offset` begin a prompt: a string, a number, a
    /// parenthesis, or a word that is not an operator?
    fn starts_prompt_at(&self, offset: usize) -> bool {
        if self.starts_selector(offset) {
            return true;
        }
        match self.word_at(offset) {
            Some(w) => !matches!(
                w.to_lowercase().as_str(),
                "and" | "or" | "is" | "contains" | "div" | "mod" | "not" | "to" | "into"
            ),
            None => false,
        }
    }

    /// The rest of a dialog form, after the word that names it:
    /// `answer file [prompt] [with default] [of type t {or t}]`,
    /// `ask file [prompt] [with default]`, `answer folder [prompt] [with default]`,
    /// `answer color [with default]`, `answer effect`, `answer record`.
    fn parse_dialog(&mut self, form: DialogForm) -> Result<StmtKind, XtError> {
        self.pos += 1; // the form's word
        let takes_prompt = matches!(
            form,
            DialogForm::AnswerFile
                | DialogForm::AnswerFiles
                | DialogForm::AskFile
                | DialogForm::AnswerFolder
                | DialogForm::AnswerProgram
        );
        let prompt = if takes_prompt
            && !self.is_line_end_at(0)
            && !self.is_word("with")
            && !self.is_word("of")
        {
            Some(self.parse_expr()?)
        } else {
            None
        };
        let typed =
            |p: &Self| p.is_word("with") && (p.is_word_at(1, "type") || p.is_word_at(1, "filter"));
        let default = if self.is_word("with") && !typed(self) && form != DialogForm::AnswerEffect {
            self.pos += 1;
            Some(self.parse_expr()?)
        } else {
            None
        };
        let mut types = Vec::new();
        // LiveCode's `with type "JSON Files|json|JSON"`, any number of
        // times (DLG-4).
        while matches!(
            form,
            DialogForm::AnswerFile | DialogForm::AnswerFiles | DialogForm::AskFile
        ) && typed(self)
        {
            self.pos += 2;
            // MetaCard also puts `or` between them: `or type "All Files"`.
            // Level 2 skips `or`, as for `of type` below.
            types.push(self.parse_binary(2)?);
            while self.is_word("or") && self.is_word_at(1, "type") {
                self.pos += 2;
                types.push(self.parse_binary(2)?);
            }
        }
        if matches!(form, DialogForm::AnswerFile | DialogForm::AnswerFiles)
            && self.is_word("of")
            && self.is_word_at(1, "type")
        {
            self.pos += 2;
            loop {
                // Level 2 skips `or`, which separates the types here.
                types.push(self.parse_binary(2)?);
                if self.is_word("or") {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        self.skip_titled()?;
        self.skip_as_sheet();
        Ok(StmtKind::Dialog {
            form,
            prompt,
            default,
            types,
        })
    }

    /// `as sheet` after a dialog or `open stack`: how the host shows it,
    /// which a browser or terminal can't, so it is read and set aside
    /// (DLG-7).
    /// `titled "Title"` after `answer` or `ask`: the dialog window's
    /// title, which the host chooses itself for now; read and set aside
    /// (DLG-8).
    fn skip_titled(&mut self) -> Result<(), XtError> {
        if self.is_word("titled") {
            self.pos += 1;
            self.parse_binary(2)?;
        }
        Ok(())
    }

    /// Who subscribes or unsubscribes (PUB-1), `me` if it isn't said, and
    /// where the topics start; `None` if the words aren't that statement.
    fn subscriber_at(&mut self, offset: usize, word: &str) -> Option<(ObjSpec, usize)> {
        let joint = if word == "subscribe" { "to" } else { "from" };
        let save = self.pos;
        self.pos += offset;
        let mut who = Some(ObjSpec::Me);
        if !self.is_word(joint) {
            self.from_ends_object = true;
            who = self.try_parse_object().ok().flatten();
            self.from_ends_object = false;
        }
        let found = self.is_word(joint) && !self.is_line_end_at(1);
        let next = self.pos + 1;
        self.pos = save;
        who.filter(|_| found).map(|who| (who, next))
    }

    /// Is this `publish <topic> with` (PUB-3)?
    fn publishes_with(&mut self) -> bool {
        let save = self.pos;
        self.pos += 1;
        let found = self.parse_expr().is_ok() && self.is_word("with");
        self.pos = save;
        found
    }

    /// `with message <name>` after a socket command (SCK-1).
    /// Does the word at `offset` name a stream (STR-1): `file` or
    /// `process` followed by more, or, when `stdin` is allowed, `stdin`?
    fn stream_word_at(&self, offset: usize, stdin: bool) -> bool {
        ((self.is_word_at(offset, "file") || self.is_word_at(offset, "process"))
            && !self.is_line_end_at(offset + 1))
            || (stdin && self.is_word_at(offset, "stdin"))
    }

    /// `file <path>`, `process <name>`, `stdin`, `stdout`, or `stderr`.
    fn parse_stream_target(&mut self) -> Result<StreamTarget, XtError> {
        for (word, target) in [
            ("stdin", StreamTarget::Stdin),
            ("stdout", StreamTarget::Stdout),
            ("stderr", StreamTarget::Stderr),
        ] {
            if self.is_word(word) {
                self.pos += 1;
                return Ok(target);
            }
        }
        if self.is_word("file") {
            self.pos += 1;
            return Ok(StreamTarget::File(self.parse_expr()?));
        }
        if self.is_word("process") {
            self.pos += 1;
            return Ok(StreamTarget::Process(self.parse_expr()?));
        }
        Err(self.err_here("Expected 'file' or 'process' here"))
    }

    /// `for [<encoding>] [text | binary] read | write | append | update |
    /// neither` after `open file` or `open process` (STR-1, STR-4). The
    /// encoding, as LiveCode 7 has it (`for "UTF-8" text read`), is a
    /// value: quoted, a variable, or a word such as `UTF8`.
    fn parse_open_mode(&mut self) -> Result<(OpenMode, bool, Option<Expr>), XtError> {
        if !self.is_word("for") {
            return Ok((OpenMode::Update, false, None));
        }
        self.pos += 1;
        let mode_word = |p: &Self, k: usize| {
            ["binary", "text"]
                .iter()
                .chain(OPEN_MODES.iter().map(|(w, _)| w))
                .any(|w| p.is_word_at(k, w))
        };
        let encoding = if mode_word(self, 0) {
            None
        } else {
            Some(self.parse_primary()?)
        };
        let mut binary = false;
        if self.is_word("binary") || self.is_word("text") {
            binary = self.is_word("binary");
            self.pos += 1;
        }
        let word = self.word_at(0).map(|w| w.to_ascii_lowercase());
        let Some(mode) = OPEN_MODES
            .iter()
            .find(|(w, _)| Some(*w) == word.as_deref())
            .map(|(_, m)| *m)
        else {
            return Err(self.err_here("Expected read, write, append, update, or neither here"));
        };
        self.pos += 1;
        Ok((mode, binary, encoding))
    }

    /// `for <n> [chars | characters | bytes | lines]` or `until <text>`,
    /// where `until eof`, `until end`, and `until empty` mean everything
    /// left (STR-2).
    fn parse_read_amount(&mut self) -> Result<ReadAmountExpr, XtError> {
        if self.is_word("until") {
            self.pos += 1;
            let rest =
                ["eof", "end", "empty"].iter().any(|w| self.is_word(w)) && self.is_line_end_at(1);
            if rest {
                self.pos += 1;
                return Ok(ReadAmountExpr::ToEnd);
            }
            return Ok(ReadAmountExpr::Until(self.parse_expr()?));
        }
        if !self.is_word("for") {
            return Err(self.err_here(
                "Expected 'for' or 'until' here, as in: read from file tPath until eof",
            ));
        }
        self.pos += 1;
        let n = self.parse_expr()?;
        let unit = match self.word_at(0).map(|w| w.to_ascii_lowercase()).as_deref() {
            Some("char" | "chars" | "character" | "characters") => CountUnit::Chars,
            Some("byte" | "bytes") => CountUnit::Bytes,
            Some("line" | "lines") => CountUnit::Lines,
            Some("word" | "words" | "item" | "items") => {
                return Err(self
                    .err_here("read ... for words or items isn't built yet; read lines or chars"))
            }
            _ => return Ok(ReadAmountExpr::Count(n, CountUnit::Chars)),
        };
        self.pos += 1;
        Ok(ReadAmountExpr::Count(n, unit))
    }

    /// One of the clauses that say how a socket is made secure (SCK-3), if
    /// one is here.
    fn secure_clause(&mut self, how: Option<&mut SecureStmt>) -> Result<bool, XtError> {
        let Some(how) = how else {
            return Ok(false);
        };
        if self.is_word("without") && self.is_word_at(1, "verification") {
            self.pos += 2;
            how.unverified = true;
        } else if self.is_word("with") && self.is_word_at(1, "verification") {
            self.pos += 2;
            if self.is_word("for") && self.is_word_at(1, "host") {
                self.pos += 2;
                how.host = Some(self.parse_expr()?);
            }
        } else if self.is_word("using") && self.is_word_at(1, "certificate") {
            self.pos += 2;
            // Above `and`, which goes with the key.
            how.certificate = Some(self.parse_binary(2)?);
            if !(self.is_word("and") && self.is_word_at(1, "key")) {
                return Err(self.err_here("Expected 'and key' here, after the certificate"));
            }
            self.pos += 2;
            how.key = Some(self.parse_expr()?);
        } else {
            return Ok(false);
        }
        Ok(true)
    }

    fn with_message(&mut self) -> Result<Option<Expr>, XtError> {
        if self.is_word("with") && self.is_word_at(1, "message") {
            self.pos += 2;
            return Ok(Some(self.parse_expr()?));
        }
        Ok(None)
    }

    fn skip_as_sheet(&mut self) {
        if self.is_word("as") && self.is_word_at(1, "sheet") {
            self.pos += 2;
        }
    }

    /// A value for `set ... to`: one expression, or several separated by
    /// commas, joined with commas, as LiveCode allows (`set the rect of
    /// tStack to 100, 100, tRight, tBottom`) (SET-1).
    fn parse_value_list(&mut self) -> Result<Expr, XtError> {
        let mut value = self.parse_expr()?;
        while self.is_op(",") {
            self.pos += 1;
            let next = self.parse_expr()?;
            let joined = Expr::Binary {
                op: BinOp::Concat,
                left: Box::new(value),
                right: Box::new(Expr::Literal(",".to_string())),
            };
            value = Expr::Binary {
                op: BinOp::Concat,
                left: Box::new(joined),
                right: Box::new(next),
            };
        }
        Ok(value)
    }

    /// Skip the rest of a statement that can't be done yet: it stops with
    /// this error where it runs.
    fn cannot_print(&mut self, why: &str) -> StmtKind {
        while !self.is_line_end() && !self.is_word("else") {
            self.pos += 1;
        }
        StmtKind::Throw(Expr::Literal(why.to_string()))
    }

    /// Whether what follows `print` is something to print, and not the
    /// argument of a script's own `print` handler.
    fn prints_at(&self, offset: usize) -> bool {
        ["this", "all", "marked"]
            .iter()
            .any(|w| self.is_word_at(offset, w))
            || self.kind_or_part_at(offset).is_some()
            || self.counted_cards(offset).is_some()
    }

    /// `5 cards`, `(n + 1) cards`: where the word `cards` is.
    fn counted_cards(&self, offset: usize) -> Option<usize> {
        let at = (offset + 1..)
            .take_while(|&n| !self.is_line_end_at(n))
            .find(|&n| self.is_word_at(n, "cards"))?;
        let after = self.is_line_end_at(at + 1)
            || ["from", "into", "else"]
                .iter()
                .any(|w| self.is_word_at(at + 1, w));
        after.then_some(at)
    }

    /// `print <what> [from <point> to <point>] [into <rect>]` (PRN-1).
    fn parse_print(&mut self) -> Result<StmtKind, XtError> {
        self.pos += 1;
        let ends = |p: &Self, n: usize| {
            p.is_line_end_at(n) || ["from", "into", "else"].iter().any(|w| p.is_word_at(n, w))
        };
        let cards_at = |p: &Self, n: usize| {
            matches!(p.kind_or_part_at(n), Some((ObjKind::Card, true, _))) && ends(p, n + 1)
        };
        let marked = matches!(self.kind_or_part_at(0), Some((_, _, Some(m))) if m == MARKED);
        let what = if marked && cards_at(self, 0) {
            self.pos += 1;
            PrintWhat::Cards { marked: true }
        } else if (self.is_word("all") || self.is_word("marked")) && cards_at(self, 1) {
            let marked = self.is_word("marked");
            self.pos += 2;
            PrintWhat::Cards { marked }
        } else if cards_at(self, 0) {
            self.pos += 1;
            PrintWhat::Cards { marked: false }
        } else if matches!(self.object_kind_at(0), Some((ObjKind::Card, false))) && ends(self, 1) {
            // `print card`, as OpenXTalk's own example has it: this one.
            self.pos += 1;
            PrintWhat::Count(Expr::Literal("1".to_string()))
        } else if self.object_kind_at(0).is_none()
            && !self.is_word("this")
            && self.counted_cards(0).is_some()
        {
            let count = self.parse_expr()?;
            if !self.is_word("cards") {
                return Err(self.err_here("Expected cards"));
            }
            self.pos += 1;
            PrintWhat::Count(count)
        } else {
            // `from` starts the corners here, and isn't another `of`.
            let before = std::mem::replace(&mut self.from_ends_object, true);
            let object = self.parse_object_operand();
            self.from_ends_object = before;
            PrintWhat::Object(object?)
        };
        let mut from = None;
        let mut into = None;
        loop {
            if self.is_word("from") && from.is_none() {
                self.pos += 1;
                let start = self.parse_value_list()?;
                if !self.is_word("to") {
                    return Err(self.err_here("Expected to, and the bottom right corner"));
                }
                self.pos += 1;
                from = Some((start, self.parse_value_list()?));
            } else if self.is_word("into") && into.is_none() {
                self.pos += 1;
                into = Some(self.parse_value_list()?);
            } else {
                return Ok(StmtKind::Print { what, from, into });
            }
        }
    }

    /// After `of` or `to`: an object, or any expression that holds a reference.
    /// `button 1 and button 2`
    fn parse_objects(&mut self) -> Result<Vec<ObjSpec>, XtError> {
        let mut objects = vec![self.parse_object_operand()?];
        while self.is_word("and") {
            self.pos += 1;
            objects.push(self.parse_object_operand()?);
        }
        Ok(objects)
    }

    fn parse_object_if_any(&mut self) -> Result<Option<ObjSpec>, XtError> {
        if self.is_line_end() {
            return Ok(None);
        }
        self.parse_object_operand().map(Some)
    }

    /// What `find` and `mark cards by finding` look for: how, the text, and
    /// the field to look in.
    fn parse_finding(&mut self) -> Result<(FindMode, Expr, Option<ObjSpec>), XtError> {
        let mode = match self.word_at(0).map(str::to_lowercase).as_deref() {
            Some("whole" | "word" | "words") => Some(FindMode::Whole),
            Some("string" | "chars" | "characters") => Some(FindMode::Anywhere),
            Some("normal") => Some(FindMode::WordStart),
            _ => None,
        };
        self.pos += usize::from(mode.is_some());
        let text = self.parse_expr()?;
        let field = if self.is_word("in") {
            self.pos += 1;
            Some(self.parse_object_operand()?)
        } else {
            None
        };
        Ok((mode.unwrap_or(FindMode::WordStart), text, field))
    }

    fn parse_object_operand(&mut self) -> Result<ObjSpec, XtError> {
        // `the r3 of of grc "x"`: a doubled `of` (TOL-1).
        if self.lenient && self.is_word("of") {
            self.pos += 1;
        }
        // SEL-12: where an object must come, as in `the long id of the
        // selectedField`, it is the field itself, wherever the script runs.
        // Elsewhere (`word 2 of the foundField`) it stays text.
        if self.is_word("the") {
            for (word, selected) in [("selectedfield", true), ("foundfield", false)] {
                if self.is_word_at(1, word) {
                    self.pos += 2;
                    return Ok(ObjSpec::RangeField(selected));
                }
            }
        }
        if let Some(spec) = self.try_parse_object()? {
            return Ok(spec);
        }
        // Where an object must come, an unknown word followed by a name, a
        // number, or `id` is a scripted kind found when the script runs
        // (PRT-2), so a script can use the kinds of a stack it opens:
        // `the count of Counter "c1"`. Nothing else can be written so.
        if let Some(word) = self.word_at(0).map(str::to_string) {
            let follows = matches!(
                self.tokens.get(self.pos + 1).map(|t| &t.kind),
                Some(TokenKind::Str(_) | TokenKind::Number(_))
            ) || (self.is_word_at(1, "id") && self.starts_id(2));
            // (`char 1 to 5 of tRef` is a chunk of a variable's text.)
            let kind =
                is_identifier(&word) && !is_constant(&word) && chunk_kind_of(&word).is_none();
            if follows && kind {
                let sel = if self.is_word_at(1, "id") {
                    self.pos += 2;
                    ObjSel::Id(Box::new(self.parse_id()?))
                } else {
                    self.pos += 1;
                    ObjSel::At(Box::new(self.selector(Self::parse_primary)?))
                };
                let of = self.parse_object_of()?;
                return Ok(ObjSpec::Find {
                    kind: ObjKind::Part,
                    sel,
                    of,
                    part: Some(word),
                    layer: None,
                });
            }
        }
        Ok(ObjSpec::Value(Box::new(self.parse_primary()?)))
    }

    /// The container in `button 1 of card 2`, if there is one.
    fn parse_object_of(&mut self) -> Result<Option<Box<ObjSpec>>, XtError> {
        // After `in`, only a real object reference counts, so `send ping to
        // button 1 in 2 seconds` leaves `in 2 seconds` to `send` (TMR-1).
        if self.is_word("in") {
            let save = self.pos;
            self.pos += 1;
            if let Some(spec) = self.try_parse_object()? {
                return Ok(Some(Box::new(spec)));
            }
            self.pos = save;
            return Ok(None);
        }
        if self.is_prep() {
            self.pos += 1;
            return Ok(Some(Box::new(self.parse_object_operand()?)));
        }
        Ok(None)
    }

    /// Run `parse` for the index of a chunk or object (EXP-10).
    fn selector<T>(&mut self, parse: impl FnOnce(&mut Self) -> T) -> T {
        let saved = std::mem::replace(&mut self.in_selector, true);
        let out = parse(self);
        self.in_selector = saved;
        out
    }

    /// Is the word here the index of a chunk or object, by the words
    /// before it: `line i`, `button i`, `card id i`, `char 1 to i`
    /// (EXP-10)?
    fn after_selector_word(&self) -> bool {
        let before = |back: usize| -> Option<&str> {
            let at = self.pos.checked_sub(back)?;
            match &self.tokens.get(at)?.kind {
                TokenKind::Word(w) => Some(w.as_str()),
                _ => None,
            }
        };
        let names_piece = |w: Option<&str>| {
            w.is_some_and(|w| {
                chunk_kind_of(w).is_some()
                    || crate::objects::kind_of_word(w).is_some()
                    || self.parts.contains_key(&w.to_lowercase())
                    || w.eq_ignore_ascii_case("id")
            })
        };
        names_piece(before(1))
            // Only pieces of text have ranges: in `set the width of btn 1 to
            // formattedWidth of btn 1`, the word after `to` is a property.
            || (before(1).is_some_and(|w| w.eq_ignore_ascii_case("to"))
                && before(3).is_some_and(|w| chunk_kind_of(w).is_some()))
    }

    /// Does an object start at `offset`? Looks ahead only.
    fn object_at(&mut self, offset: usize) -> bool {
        let save = self.pos;
        self.pos += offset;
        let found = matches!(self.try_parse_object(), Ok(Some(_)));
        self.pos = save;
        found
    }

    /// `num of lines of x`, `the num of cards`: `num` is `number` where it
    /// counts chunks, objects, elements, or menu items (EXP-11).
    fn num_count_at(&self, offset: usize) -> bool {
        self.is_word_at(offset, "num")
            && self.is_word_at(offset + 1, "of")
            && (self.chunk_kind_at(offset + 2).is_some()
                || matches!(self.kind_or_part_at(offset + 2), Some((_, true, _)))
                || self.is_word_at(offset + 2, "elements")
                || self.is_word_at(offset + 2, "menuitems"))
    }

    /// Is this `load url ...`, or `load ... with message ...`? Looks ahead,
    /// and comes back.
    fn loads_url(&mut self) -> bool {
        if self.is_word_at(1, "extension") || self.is_word_at(1, "package") {
            return false;
        }
        if self.is_word_at(1, "url") && !self.is_line_end_at(2) {
            return true;
        }
        let start = self.pos;
        self.pos += 1;
        let found =
            self.parse_expr().is_ok() && self.is_word("with") && self.is_word_at(1, "message");
        self.pos = start;
        found
    }

    /// Is this `post <something> to url ...`? Looks ahead, and comes back.
    fn posts_to_url(&mut self) -> bool {
        let start = self.pos;
        self.pos += 1;
        let found = self.parse_expr().is_ok() && self.is_word("to") && self.is_word_at(1, "url");
        self.pos = start;
        found
    }

    /// At a word, try to read an object: `me`, `the target`, `this card`,
    /// `first card`, `button "OK"`, `card id 3`. Returns `Ok(None)` with the
    /// position unchanged if the words do not form one, because `card` and
    /// `field` are ordinary variable names too.
    /// Whether an object follows `clear`, so a handler of that name works.
    fn clears_object(&mut self) -> Result<bool, XtError> {
        let start = self.pos;
        self.pos += 1;
        let found = matches!(self.try_parse_object(), Ok(Some(_))) && self.is_line_end();
        self.pos = start;
        Ok(found)
    }

    /// The rest of `sheet` and `drawer` (WIN-48): the stack it belongs to,
    /// and a drawer's edge and place along it. Read, and not used: neither
    /// is attached to another window here.
    fn sheet_or_drawer_place(&mut self, word: &str) -> Result<(), XtError> {
        const EDGES: [&str; 5] = ["left", "right", "top", "bottom", "center"];
        let edge = |p: &Self, at: usize| EDGES.iter().any(|e| p.is_word_at(at, e));
        if word == "drawer" {
            let at = usize::from(self.is_word("at"));
            if edge(self, at) {
                self.pos += at + 1;
            }
        }
        if self.is_word("in") || self.is_word("of") {
            self.pos += 1;
            self.parse_object_operand()?;
        }
        if word == "drawer" && self.is_word("aligned") {
            let to = usize::from(self.is_word_at(1, "to"));
            if !edge(self, 1 + to) {
                return Err(self
                    .err_here("Expected left, right, top, bottom, or center after 'aligned to'"));
            }
            self.pos += 2 + to;
        }
        Ok(())
    }

    fn try_parse_object(&mut self) -> Result<Option<ObjSpec>, XtError> {
        if self.is_word("me") {
            self.pos += 1;
            return Ok(Some(ObjSpec::Me));
        }
        if self.is_word("the") && self.is_word_at(1, "target") {
            self.pos += 2;
            return Ok(Some(ObjSpec::Target));
        }
        // `the templateButton` (TPL-1).
        if self.is_word("the") {
            if let Some(kind) = self.word_at(1).and_then(crate::objects::template_kind) {
                self.pos += 2;
                return Ok(Some(ObjSpec::Template(kind)));
            }
        }
        // `the first card` is `first card`.
        if self.is_word("the")
            && self.object_ordinal_at(1).is_some()
            && matches!(self.object_kind_at(2), Some((_, false)))
        {
            self.pos += 1;
        }
        // `the field "Name"`, `the image "frog"`: a `the` before an object
        // named by text, a number, or `id` (TOL-4).
        if self.lenient
            && self.is_word("the")
            && matches!(self.object_kind_at(1), Some((_, false)))
            && (matches!(
                self.tokens.get(self.pos + 2).map(|t| &t.kind),
                Some(TokenKind::Str(_) | TokenKind::Number(_))
            ) || self.is_word_at(2, "id"))
        {
            self.pos += 1;
        }
        // `the current card` (OBJ-35)
        let current = |p: &Self, at: usize| {
            p.is_word_at(at, "current")
                && matches!(
                    p.object_kind_at(at + 1),
                    Some((ObjKind::Card | ObjKind::Stack | ObjKind::Background, false))
                )
        };
        if self.is_word("the") && current(self, 1) {
            self.pos += 1;
        }
        // `card window`, `the cd window`: HyperCard's name for the window the
        // card is in (WIN-15).
        let the = usize::from(self.is_word("the"));
        if matches!(self.object_kind_at(the), Some((ObjKind::Card, false)))
            && (self.is_word_at(the + 1, "window") || self.is_word_at(the + 1, "wd"))
        {
            self.pos += the + 2;
            return Ok(Some(ObjSpec::This(ObjKind::Stack, None)));
        }
        // `this card`, `this stack`, `this background`
        if self.is_word("this") || current(self, 0) {
            if let Some((kind, false)) = self.object_kind_at(1) {
                if matches!(kind, ObjKind::Card | ObjKind::Stack | ObjKind::Background) {
                    self.pos += 2;
                    // `this card of stack "x"`: the card that stack shows
                    // (OBJ-27).
                    let of = if kind == ObjKind::Stack {
                        None
                    } else {
                        self.parse_object_of()?
                    };
                    return Ok(Some(ObjSpec::This(kind, of)));
                }
            }
            return Ok(None);
        }
        // `first card`, `next card`, `last button`; `last bg field`, with
        // HyperCard's card or background prefix (OBJ-21).
        if let Some(sel) = self.object_ordinal_at(0) {
            let prefix = usize::from(
                matches!(
                    self.object_kind_at(1),
                    Some((ObjKind::Card | ObjKind::Background, false))
                ) && matches!(self.object_kind_at(2), Some((k, false)) if crate::objects::is_control(k)),
            );
            if let Some((kind, false, part)) = self.kind_or_part_at(1 + prefix) {
                let layer = self.object_kind_at(1).map(|k| k.0).filter(|_| prefix == 1);
                self.pos += 2 + prefix;
                let of = self.parse_object_of()?;
                return Ok(Some(ObjSpec::Find {
                    kind,
                    sel,
                    of,
                    part,
                    layer,
                }));
            }
            return Ok(None);
        }
        // `cd fld "x"`, `bg btn 1`: HyperCard's card and background
        // prefixes before a control kind (OBJ-21, OBJ-30).
        let mut layer = None;
        if matches!(
            self.object_kind_at(0),
            Some((ObjKind::Card | ObjKind::Background, false))
        ) && matches!(self.object_kind_at(1), Some((k, false)) if crate::objects::is_control(k))
        {
            layer = self.object_kind_at(0).map(|k| k.0);
            self.pos += 1;
        }
        // `button "OK"`, `card 3`, `card id 12`, `Counter 1` (PRT-2)
        if let Some((kind, false, part)) = self.kind_or_part_at(0) {
            // `btn id item 1 of tList`, `fld line 2 of tNames`: a chunk
            // names the object without parentheses (OBJ-28).
            let id_word = usize::from(self.is_word_at(1, "id"));
            let chunk = if self.chunk_kind_at(1 + id_word).is_some() {
                let start = self.pos;
                self.pos += 1 + id_word;
                match self.try_parse_chunk()? {
                    Some(e) => Some(e),
                    None => {
                        self.pos = start;
                        None
                    }
                }
            } else {
                None
            };
            let sel = if let Some(e) = chunk {
                Some(if id_word == 1 {
                    ObjSel::Id(Box::new(e))
                } else {
                    ObjSel::At(Box::new(e))
                })
            } else if self.is_word_at(1, "id") && self.starts_id(2) {
                self.pos += 2;
                Some(ObjSel::Id(Box::new(self.parse_id()?)))
            } else if self.starts_selector(1)
                // `stack field "Name"` (MetaCard's IDE): the stack named
                // by the field's text.
                || (kind == ObjKind::Stack
                    && matches!(
                        self.object_kind_at(1),
                        Some((ObjKind::Field | ObjKind::Button, false))
                    ))
            {
                self.pos += 1;
                Some(ObjSel::At(Box::new(self.selector(Self::parse_primary)?)))
            } else {
                None
            };
            if let Some(sel) = sel {
                let of = self.parse_object_of()?;
                return Ok(Some(ObjSpec::Find {
                    kind,
                    sel,
                    of,
                    part,
                    layer,
                }));
            }
        }
        Ok(None)
    }

    /// At a word, try to read a chunk expression or a count. Returns
    /// `Ok(None)` with the position unchanged if the words do not form one,
    /// because `word` and `line` are ordinary variable names too (spec CTX-4).
    fn try_parse_chunk(&mut self) -> Result<Option<Expr>, XtError> {
        // `first word of x`, `last line of x`
        if self.ordinal_at(0).is_some() && self.chunk_kind_at(1).is_some() {
            return self.parse_ordinal_chunk().map(Some);
        }
        // `the last element of tList` (ARR-17).
        if self.ordinal_at(0).is_some()
            && self.is_element_at(1)
            && (self.is_word_at(2, "of") || self.is_word_at(2, "in"))
        {
            let ordinal = self.ordinal_at(0).unwrap_or(Ordinal::Last);
            self.pos += 3;
            let of = self.parse_primary()?;
            return Ok(Some(Expr::Position {
                sel: ChunkSel::Ordinal(ordinal),
                of: Box::new(of),
            }));
        }
        // `element 2 of tList`, `elements 2 to 4 of tList` (ARR-17), read
        // as the chunks are; with no `of` after the index, `element` was a
        // variable, so back up.
        if self.is_element_at(0) {
            let start = self.pos;
            self.pos += 1;
            if let Some(sel) = self.chunk_selector() {
                if self.is_prep() {
                    self.pos += 1;
                    let of = self.parse_primary()?;
                    return Ok(Some(Expr::Position {
                        sel,
                        of: Box::new(of),
                    }));
                }
            }
            self.pos = start;
        }
        // `number of words in x`
        if self.is_word("number") && self.is_word_at(1, "of") && self.chunk_kind_at(2).is_some() {
            self.pos += 2;
            return self.parse_count().map(Some);
        }
        // `cell a,b of x` (TBL-8): a cell of a line. In a field whose
        // mediaTalkAddressing is true, a is the row, as in MediaTalk;
        // otherwise a is the column, as OpenXTalk names a table's cells.
        if self.is_word("cell") {
            let start = self.pos;
            self.pos += 1;
            // As selectors, so `cell a, b of me` doesn't read `b of me` as
            // a property of me.
            if let Ok(a) = self.selector(Self::parse_expr) {
                if self.is_op_at(0, ",") {
                    self.pos += 1;
                    if let Ok(b) = self.selector(Self::parse_expr) {
                        if self.is_prep() {
                            self.pos += 1;
                            let of = self.parse_primary()?;
                            return Ok(Some(cell_chunk(a, b, of)));
                        }
                    }
                }
            }
            self.pos = start;
        }
        // `word 3 of x`, `item 2 to 4 of x`. If no `of` follows the index,
        // the word was just a variable, so back up.
        // HCW-1: in a HyperCard stack, `LINE of card 1` is the variable
        // LINE, as no chunk's number can start with `of`.
        if self.chunk_kind_at(0).is_some() && self.hc_words && self.ends_value_at(1) {
            return Ok(None);
        }
        if let Some(kind) = self.chunk_kind_at(0) {
            let start = self.pos;
            self.pos += 1;
            if let Some(sel) = self.chunk_selector() {
                let bare = !self.is_prep() && self.is_bare_container();
                if self.is_prep() || bare {
                    if !bare {
                        self.pos += 1;
                    }
                    let of = self.parse_primary()?;
                    return Ok(Some(Expr::Chunk {
                        kind,
                        sel,
                        of: Box::new(of),
                    }));
                }
            }
            self.pos = start;
        }
        Ok(None)
    }

    /// `3` or `2 to 4`, after a chunk's name; None if there is none.
    fn chunk_selector(&mut self) -> Option<ChunkSel> {
        let first = self.selector(Self::parse_expr).ok()?;
        if self.is_word("to") {
            self.pos += 1;
            let last = self.selector(Self::parse_expr).ok()?;
            Some(ChunkSel::Range(Box::new(first), Box::new(last)))
        } else {
            Some(ChunkSel::At(Box::new(first)))
        }
    }

    /// `element` or `elements` (ARR-17).
    fn is_element_at(&self, offset: usize) -> bool {
        self.is_word_at(offset, "element") || self.is_word_at(offset, "elements")
    }

    /// Positioned on an ordinal that is followed by a chunk type.
    fn parse_ordinal_chunk(&mut self) -> Result<Expr, XtError> {
        let ordinal = self.ordinal_at(0).unwrap_or(Ordinal::Last);
        let kind = self.chunk_kind_at(1).unwrap_or(ChunkKind::Word);
        self.pos += 2;
        if !self.is_prep() {
            return Err(self.err_here("Expected 'of' here"));
        }
        self.pos += 1;
        let of = self.parse_primary()?;
        Ok(Expr::Chunk {
            kind,
            sel: ChunkSel::Ordinal(ordinal),
            of: Box::new(of),
        })
    }

    /// Positioned on the chunk type after `number of`.
    fn parse_count(&mut self) -> Result<Expr, XtError> {
        let kind = self.chunk_kind_at(0).unwrap_or(ChunkKind::Word);
        self.pos += 1;
        if !self.is_prep() {
            return Err(self.err_here("Expected 'in' here"));
        }
        self.pos += 1;
        let of = self.parse_primary()?;
        Ok(Expr::Count {
            kind,
            of: Box::new(of),
        })
    }

    /// Positioned on `the`, which is followed by a word.
    /// After `the`: one of the forms that ask about the interpreter
    /// (VER-1 to VER-3), consumed, as `version` or `xionname`.
    fn interpreter_form(&mut self) -> Option<&'static str> {
        // `the interpreter`, `interpreter`, or HyperCard's `HyperCard`.
        let program_at = |p: &Self, at: usize| -> Option<usize> {
            let at = if p.is_word_at(at, "the") { at + 1 } else { at };
            (p.is_word_at(at, "interpreter") || p.is_word_at(at, "hypercard")).then_some(at + 1)
        };
        // `the short version` is HyperCard's; the version is short already.
        // `the long version` is its 8-digit form (VER-5).
        let long = self.is_word("long");
        let start = usize::from(self.is_word("short") || long);
        let name = self.word_at(start)?.to_lowercase();
        let (form, len) = match name.as_str() {
            "version" | "name" if self.is_word_at(start + 1, "of") => {
                let end = program_at(self, start + 2)?;
                // `the name of HyperCard` is not a form; only the interpreter.
                if name == "name" && !self.is_word_at(end - 1, "interpreter") {
                    return None;
                }
                // `the version of the interpreter` is always this build's;
                // `the version of HyperCard` is `the version` (VER-4).
                let of_interpreter = self.is_word_at(end - 1, "interpreter");
                (
                    match (name.as_str(), of_interpreter) {
                        ("version", _) if long => "longversion",
                        ("version", true) => "xionversion",
                        ("version", false) => "version",
                        _ => "xionname",
                    },
                    end,
                )
            }
            "version" if long && !self.is_word_at(2, "of") => ("longversion", 2),
            "version" if start == 0 && !self.is_word_at(1, "of") => ("version", 1),
            "xionversion" if start == 0 && !self.is_word_at(1, "of") => ("xionversion", 1),
            "xionname" | "interpreter" if start == 0 && !self.is_word_at(1, "of") => {
                ("xionname", 1)
            }
            _ => return None,
        };
        self.pos += len;
        Some(form)
    }

    fn parse_the(&mut self) -> Result<Expr, XtError> {
        self.pos += 1;
        // `the (top of group "g") + 10`: a `the` before parentheses adds
        // nothing, as LiveCode reads it (EXP-8).
        if self.is_op("(") {
            return self.parse_primary();
        }
        // `the "MetaCard Corporation"`: one before quoted text (TOL-6).
        if self.lenient && matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Str(_))) {
            return self.parse_primary();
        }
        // `the the left of ...`: a doubled `the` (TOL-1).
        if self.lenient && self.is_word("the") && self.word_at(1).is_some() {
            self.pos += 1;
        }
        // `the intersect(a, b)`: a `the` before a function call (TOL-6).
        if self.lenient && self.adjacent_paren() {
            return self.parse_primary();
        }
        if let Some(TokenKind::Word(w)) = self.tokens.get(self.pos).map(|t| t.kind.clone()) {
            let canonical = property_synonym(&w.to_lowercase());
            if canonical != w.to_lowercase() {
                self.tokens[self.pos].kind = TokenKind::Word(canonical);
            }
        }
        if self.num_count_at(0) {
            self.tokens[self.pos].kind = TokenKind::Word("number".to_string());
        }
        if self.ordinal_at(0).is_some() && self.chunk_kind_at(1).is_some() {
            return self.parse_ordinal_chunk();
        }
        // `the last element of tList` (ARR-17).
        if self.ordinal_at(0).is_some() && self.is_element_at(1) {
            if let Some(e) = self.try_parse_chunk()? {
                return Ok(e);
            }
        }
        if self.is_word("number") && self.is_word_at(1, "of") && self.chunk_kind_at(2).is_some() {
            self.pos += 2;
            return self.parse_count();
        }
        // `the number of cards`, `the number of buttons of card 2`
        if self.is_word("number") && self.is_word_at(1, "of") {
            // `the number of card fields` (OBJ-30)
            let layer = match (self.object_kind_at(2), self.object_kind_at(3)) {
                (Some((l @ (ObjKind::Card | ObjKind::Background), false)), Some((k, true)))
                    if crate::objects::is_control(k) =>
                {
                    Some(l)
                }
                _ => None,
            };
            let prefix = usize::from(layer.is_some());
            if let Some((kind, true, part)) = self.kind_or_part_at(2 + prefix) {
                self.pos += 3 + prefix;
                let of = if self.is_prep() {
                    self.pos += 1;
                    Some(self.parse_object_operand()?)
                } else {
                    None
                };
                return Ok(Expr::ObjCount {
                    kind,
                    of,
                    part,
                    layer,
                });
            }
        }
        // `the number of menuItems of menu "Edit"` (MNU-11)
        if self.is_word("number")
            && self.is_word_at(1, "of")
            && self.is_word_at(2, "menuitems")
            && self.is_word_at(3, "of")
            && self.is_word_at(4, "menu")
        {
            self.pos += 5;
            return Ok(Expr::MenuItemCount(Box::new(self.parse_primary()?)));
        }
        // `the imageData of frame 3 of image "Car"` (IMG-20)
        if self.is_word_at(1, "of") && self.is_word_at(2, "frame") {
            let prop = self.word_at(0).unwrap_or("").to_lowercase();
            self.pos += 1;
            if let Some((number, image)) = self.try_frame(&prop)? {
                return Ok(Expr::Call {
                    name: "xtFrameData".to_string(),
                    args: vec![image, number, Expr::Literal(prop)],
                });
            }
            self.pos -= 1;
        }
        // `the checkMark of menuItem 2 of menu "View"` (MNU-10)
        if self.is_word_at(1, "of") && self.is_word_at(2, "menuitem") {
            let word = self.word_at(0).unwrap_or("").to_string();
            let prop = ItemProp::from_word(&word).ok_or_else(|| {
                self.err_here(format!(
                    "A menu item has no property '{word}'. Try checkMark, enabled, commandChar, name, or menuMessage"
                ))
            })?;
            self.pos += 2;
            let (item, menu) = self.parse_menu_target()?;
            let item = item.ok_or_else(|| self.err_here("Expected 'menuItem' here"))?;
            return Ok(Expr::MenuItemProp {
                prop,
                item: Box::new(item),
                menu: Box::new(menu),
            });
        }
        // `the number of elements in a` (ARR-5)
        if self.is_word("number")
            && self.is_word_at(1, "of")
            && self.is_word_at(2, "elements")
            && (self.is_word_at(3, "in") || self.is_word_at(3, "of"))
        {
            self.pos += 4;
            return Ok(Expr::ElementCount(Box::new(self.parse_primary()?)));
        }
        // `the JSON of x`, `the minified JSON of x`, `the prettified JSON of
        // x` (JSN-5). `pretty` is accepted for `prettified`.
        {
            let style = self.word_at(0).map(str::to_lowercase);
            let (pretty, skip) = match style.as_deref() {
                Some("minified") => (false, 1),
                Some("prettified" | "pretty") => (true, 1),
                _ => (false, 0),
            };
            if self.is_word_at(skip, "json") && self.is_word_at(skip + 1, "of") {
                self.pos += skip + 2;
                let of = Box::new(self.parse_primary()?);
                return Ok(Expr::Json { of, pretty });
            }
        }
        // `the date`, `the long time`, `the internet date` (DAT-1). Not
        // `the seconds`, which is the built-in function. Only when nothing
        // follows that could make it `the date of ...`.
        if let Some((format, width)) = self.date_format_at(0) {
            if format != crate::datetime::Format::Seconds
                && format != crate::datetime::Format::DateItems
                && !self.is_word_at(width, "of")
            {
                self.pos += width;
                return Ok(Expr::Now(format));
            }
        }
        // `the monthNames`, `the abbr weekdayNames`, `the long dateFormat`
        // (DAT-10, DAT-11), as OpenXTalk gives them.
        {
            let (form, at) = match self.word_at(0).map(str::to_lowercase).as_deref() {
                Some("long") => ("long", 1),
                Some("short") => ("short", 1),
                Some("abbreviated" | "abbrev" | "abbr") => ("abbr", 1),
                _ => ("", 0),
            };
            let noun = self.word_at(at).map(str::to_lowercase);
            let text = match noun.as_deref() {
                Some("monthnames") => Some(crate::datetime::names(true, form)),
                Some("weekdaynames") => Some(crate::datetime::names(false, form)),
                Some("dateformat") if form != "short" => {
                    Some(crate::datetime::date_format_pattern(form).to_string())
                }
                _ => None,
            };
            if let Some(text) = text.filter(|_| !self.is_word_at(at + 1, "of")) {
                self.pos += at + 1;
                return Ok(Expr::Literal(text));
            }
        }
        // `the keys of a` (ARR-4)
        if self.is_word("keys") && self.is_word_at(1, "of") {
            self.pos += 2;
            return Ok(Expr::Keys(Box::new(self.parse_primary()?)));
        }
        // `the effective backColor of button 1` (THM-1): the value actually
        // used, after inheritance.
        if self.is_word("effective") && self.word_at(1).is_some() && self.is_word_at(2, "of") {
            let prop = self.word_at(1).unwrap_or("").to_lowercase();
            // `the effective textFont of word 2 of field 1` (EFF-6): a
            // chunk's style, its field's where the chunk sets none.
            let key = crate::objects::canonical_prop(&prop);
            if self.chunk_kind_at(3).is_some() && crate::styles::is_attribute(&key) {
                let save = self.pos;
                self.pos += 3;
                if let Some(target) = self.try_field_chunk()? {
                    return Ok(Expr::ChunkProp {
                        name: format!("effective {key}"),
                        target: Box::new(target),
                    });
                }
                self.pos = save;
            }
            self.pos += 3;
            let of = match self.chunk_as_reference(&prop)? {
                Some(of) => of,
                None => self.parse_object_operand()?,
            };
            return Ok(Expr::Prop {
                name: format!("effective {prop}"),
                of,
            });
        }
        // `the working screenRect`, also `the effective working screenRects`
        // (WIN-4): effective leaves out a phone's keyboard, which no host has.
        let at = usize::from(self.is_word("effective"));
        // `the effective screenRect`: the same as the screenRect here.
        if at == 1 {
            for which in ["screenrect", "screenrects"] {
                if self.is_word_at(1, which) {
                    self.pos += 2;
                    return Ok(Expr::The(which.to_string()));
                }
            }
        }
        if self.is_word_at(at, "working") {
            for which in ["screenrect", "screenrects"] {
                if self.is_word_at(at + 1, which) {
                    self.pos += at + 2;
                    return Ok(Expr::The(format!("working{which}")));
                }
            }
        }
        // `the detailed files|folders`, and the older `the long files`
        // (FLD-3).
        if (self.is_word("detailed") || self.is_word("long"))
            && (self.is_word_at(1, "files") || self.is_word_at(1, "folders"))
        {
            let which = if self.is_word_at(1, "files") {
                "detailedfiles"
            } else {
                "detailedfolders"
            };
            self.pos += 2;
            return Ok(Expr::The(which.to_string()));
        }
        // `the long seconds`, `the long ticks`, `the long milliseconds`:
        // with their fraction (DAT-7), in each of OpenXTalk's spellings
        // (SYN-3, observed in OXT-Beyond 2026-12-23).
        if self.is_word("long") {
            let long = match self.word_at(1).map(str::to_lowercase).as_deref() {
                Some("seconds" | "secs" | "sec") => Some("long seconds"),
                Some("ticks" | "tick") => Some("long ticks"),
                Some("milliseconds" | "millisecond" | "millisecs" | "millisec") => {
                    Some("long milliseconds")
                }
                _ => None,
            };
            if let Some(name) = long {
                self.pos += 2;
                return Ok(Expr::Call {
                    name: name.to_string(),
                    args: Vec::new(),
                });
            }
        }
        // `the long microseconds`: the microseconds with their fraction,
        // where the clock counts finer (DAT-8, from HyperXTalk by way of
        // OXT-Beyond 9.7.1).
        if self.is_word("long") && self.word_at(1).is_some_and(is_microseconds_word) {
            self.pos += 2;
            return Ok(Expr::Call {
                name: "long microseconds".to_string(),
                args: Vec::new(),
            });
        }
        // `the short name of me`, `the long id of button 1` (NAM-1).
        {
            let adjective = match self.word_at(0).map(str::to_lowercase).as_deref() {
                Some("short") => Some("short"),
                Some("long") => Some("long"),
                Some("abbreviated" | "abbrev" | "abbr") => Some("abbreviated"),
                _ => None,
            };
            if let Some(adjective) = adjective {
                let noun = self.word_at(1).map(str::to_lowercase);
                // `the long owner of me` (SYN-7), as the name forms.
                if matches!(noun.as_deref(), Some("name" | "id" | "owner"))
                    && self.is_word_at(2, "of")
                {
                    let name = format!("{adjective} {}", noun.unwrap_or_default());
                    self.pos += 3;
                    let of = self.parse_object_operand()?;
                    return Ok(Expr::Prop { name, of });
                }
                // `the short name the owner of me`, `the short id image
                // "x"`: the `of` left out (TOL-2).
                if self.lenient && matches!(noun.as_deref(), Some("name" | "id")) {
                    let save = self.pos;
                    self.pos += 2;
                    let name = format!("{adjective} {}", noun.unwrap_or_default());
                    if let Ok(Some(of)) = self.try_parse_object() {
                        return Ok(Expr::Prop { name, of });
                    }
                    // `the owner of me`: an expression that gives a reference.
                    if self.is_word("the") {
                        if let Ok(e) = self.parse_primary() {
                            return Ok(Expr::Prop {
                                name,
                                of: ObjSpec::Value(Box::new(e)),
                            });
                        }
                    }
                    self.pos = save;
                }
            }
        }
        let mut name = self.word_at(0).unwrap_or("").to_lowercase();
        // DAT-8: `the microsecond`, `the microsec`, `the microsecs`.
        if is_microseconds_word(&name) {
            name = "microseconds".to_string();
        }
        // `the textSize of the selection` (STY-9)
        if self.is_word_at(1, "of") && self.selection_at(2) {
            let key = crate::objects::canonical_prop(&name);
            if crate::styles::is_attribute(&key) || crate::styles::is_form(&key) {
                self.pos += 4;
                return Ok(Expr::SelectionProp(key));
            }
        }
        // `the textStyle of word 2 of field 1` (STY-3, STY-4)
        if self.is_word_at(1, "of") && self.chunk_kind_at(2).is_some() {
            let key = crate::objects::canonical_prop(&name);
            if crate::styles::is_attribute(&key) || crate::styles::is_form(&key) {
                let save = self.pos;
                self.pos += 2;
                if let Some(target) = self.try_field_chunk()? {
                    return Ok(Expr::ChunkProp {
                        name: key,
                        target: Box::new(target),
                    });
                }
                self.pos = save;
            }
        }
        // `the p["k"] of obj` (PRP-10): one entry of an array property.
        if self.is_op_at(1, "[") {
            let save = self.pos;
            self.pos += 2;
            let key = self.parse_expr()?;
            if self.is_op("]") && self.is_word_at(1, "of") {
                self.pos += 2;
                let of = match self.chunk_as_reference(&name)? {
                    Some(of) => of,
                    None => self.parse_object_operand()?,
                };
                return Ok(Expr::PropKey {
                    name,
                    key: Box::new(key),
                    of,
                });
            }
            // `the dragData["files"]` (DRG-1): a global array property.
            if self.is_op("]") {
                self.pos += 1;
                return Ok(Expr::TheKey {
                    name,
                    key: Box::new(key),
                });
            }
            self.pos = save;
        }
        // The paint tools' settings (PNT-4) and `the loadedExtensions`
        // (PRT-14): global unless `of` follows, since `the lineSize of
        // graphic 1` and `the filled of graphic 1` are a graphic's own.
        // The lists of what the engine knows and holds (LST-1), and `the
        // menubar` in use, which is also a stack's own `the menubar of`.
        if (crate::interp::is_paint_setting(&name)
            || matches!(
                name.as_str(),
                "loadedextensions"
                    | "loadedpackages"
                    | "commandnames"
                    | "functionnames"
                    | "propertynames"
                    | "constantnames"
                    | "globalnames"
                    | "localnames"
                    | "variablenames"
                    | "globals"
                    | "mainstacks"
                    | "stacks"
                    | "windows"
                    | "menubar"
            ))
            && !self.is_word_at(1, "of")
        {
            self.pos += 1;
            return Ok(Expr::The(name));
        }
        // SCK-5: `the hostAddress of "example.org:80"`, a function's argument;
        // an object's own property of that name is still that.
        if crate::interp::address_word(&name).is_some()
            && self.is_word_at(1, "of")
            && !self.object_at(2)
        {
            self.pos += 2;
            let of = self.parse_primary()?;
            return Ok(Expr::Call {
                name,
                args: vec![of],
            });
        }
        // SYS-3: facts about the system. `the machine of button 1` is still
        // that button's own property.
        if let Some(word) = crate::interp::system_word(&name) {
            // ENV-5: only with a name in quotes: `the appPath of tStack` may
            // be a property a stack has of its own.
            let finds = word == "applicationpath";
            let named = finds
                && matches!(
                    self.tokens.get(self.pos + 2).map(|t| &t.kind),
                    Some(TokenKind::Str(_))
                );
            if (named || word == "commandarguments") && self.is_word_at(1, "of") {
                self.pos += 2;
                let index = self.parse_primary()?;
                return Ok(Expr::Call {
                    name: word.to_string(),
                    args: vec![index],
                });
            }
            if !finds && !self.is_word_at(1, "of") {
                self.pos += 1;
                return Ok(Expr::The(word.to_string()));
            }
        }
        // `the selectedText of field "x"` (SEL-4): that field's selection.
        if matches!(
            name.as_str(),
            "selectedtext" | "selectedchunk" | "selectedline"
        ) && self.is_word_at(1, "of")
        {
            self.pos += 2;
            let of = self.parse_object_operand()?;
            return Ok(Expr::Prop { name, of });
        }
        // `the selectedButton of [card | background] family 3` (SEL-18).
        if name == "selectedbutton" && self.is_word_at(1, "of") {
            let prefix = match self.object_kind_at(2) {
                Some((ObjKind::Card, false)) => Some("card"),
                Some((ObjKind::Background, false)) => Some("bkgnd"),
                _ => None,
            };
            let family = 2 + usize::from(prefix.is_some());
            if self.is_word_at(family, "family") {
                self.pos += family + 1;
                let number = self.parse_primary()?;
                let layer = Expr::Literal(prefix.unwrap_or("card").to_string());
                let mut args = vec![layer, number];
                // SEL-24: `... of this card`, `... of card 2`.
                if self.is_word("of") {
                    self.pos += 1;
                    args.push(Expr::Prop {
                        name: "long id".to_string(),
                        of: self.parse_object_operand()?,
                    });
                }
                return Ok(Expr::Call {
                    name: "xtSelectedButton".to_string(),
                    args,
                });
            }
        }
        // `the scriptTextFont of <stack>` (IDE-7, IDE-8): the stack's own; without
        // `of`, the global one.
        if matches!(
            name.as_str(),
            "scripttextfont" | "scripttextsize" | "xtscriptcolors"
        ) && self.is_word_at(1, "of")
        {
            self.pos += 2;
            let of = self.parse_object_operand()?;
            return Ok(Expr::Prop { name, of });
        }
        // `the message box`, `the msg` (MSG-1).
        if let Some(len) = self.message_box_at(0, true) {
            self.pos += len;
            return Ok(Expr::The("messagebox".to_string()));
        }
        // VER-6: `the long version of this stack` is the stack's version,
        // whose numbers are long already, as in HyperCard.
        if matches!(name.as_str(), "long" | "short")
            && self.is_word_at(1, "version")
            && self.is_word_at(2, "of")
            && !["hypercard", "interpreter", "the"]
                .iter()
                .any(|w| self.is_word_at(3, w))
        {
            self.pos += 3;
            let of = self.parse_object_operand()?;
            return Ok(Expr::Prop {
                name: "version".to_string(),
                of,
            });
        }
        // What runs the script (VER-1 to VER-3): `the version`, `the
        // interpreter` and its `name` and `version`, as in OpenXION, and
        // HyperCard's `the [short] version of HyperCard`, where HyperCard
        // names the program running the stack.
        if let Some(form) = self.interpreter_form() {
            return Ok(Expr::The(form.to_string()));
        }
        // Core forms (5.14): `the platform`, `the processor`, and `the
        // environment` tell a script where it runs.
        if matches!(
            name.as_str(),
            "result"
                | "itemdelimiter"
                | "linedelimiter"
                | "columndelimiter"
                | "rowdelimiter"
                | "platform"
                | "processor"
                | "environment"
                | "syserror"
                | "topstack"
                | "defaultstack"
                | "menus"
                | "openstacks"
                | "screenrect"
                | "screenrects"
                | "windowboundingrect"
                | "screenpixelscale"
                | "screenpixelscales"
                | "screenloc"
                | "screendepth"
                | "screencolors"
                | "screentype"
                | "screenname"
                | "screenvendor"
                | "pendingmessages"
                | "movingcontrols"
                | "recentcards"
                | "recentnames"
                | "backlist"
                | "colornames"
                | "twelvehourtime"
                | "idlerate"
                | "allowinterrupts"
                | "interrupt"
                | "randomseed"
                | "centurycutoff"
                | "scripttextfont"
                | "scripttextsize"
                | "xtscriptcolors"
                | "xtsnippets"
                | "idleticks"
                | "numberformat"
                | "casesensitive"
                | "convertoctals"
                | "usesystemdate"
                | "wholematches"
                | "lockscreen"
                | "cursor"
                | "lockcursor"
                | "lockmessages"
                | "lockmoves"
                | "lockrecent"
                | "logmessage"
                | "lockmenus"
                | "lockcolormap"
                | "lockclipboard"
                | "lockerrordialogs"
                | "opensockets"
                | "openfiles"
                | "sound"
                | "movie"
                | "movies"
                | "defaultfolder"
                | "directory"
                | "folder"
                | "files"
                | "folders"
                | "openprocesses"
                | "sockettimeoutinterval"
                | "sslcertificates"
                | "httpheaders"
                | "dragdata"
                | "fulldragdata"
                | "rawdragdata"
                | "clipboarddata"
                | "rawclipboarddata"
                | "fullclipboarddata"
                | "acceptdrop"
                | "dragaction"
                | "allowabledragactions"
                | "dragimage"
                | "dragimageoffset"
                | "dragdelta"
                | "dropchunk"
                | "dragsource"
                | "dragdestination"
                | "tool"
                | "grid"
                | "defaultmenubar"
                | "pseudofonts"
                | "gridsize"
                | "selectgroupedcontrols"
                | "selectionmode"
                | "stacksinuse"
                | "fontfilesinuse"
                | "executioncontexts"
                | "breakpoints"
                | "debugcontext"
                | "tracestack"
                | "tracereturn"
                | "traceabort"
                | "clipboard"
                | "frontscripts"
                | "backscripts"
                | "mouseloc"
                | "shiftkey"
                | "optionkey"
                | "altkey"
                | "commandkey"
                | "controlkey"
                | "capslockkey"
                | "keysdown"
                | "screenmouseloc"
                | "menubutton"
                | "menuobject"
                | "mousecontrol"
                | "mousestack"
                | "clickstack"
                | "mouseclick"
                | "clickline"
                | "clicktext"
                | "clickchunk"
                | "clickcharchunk"
                | "clickchar"
                | "focusedobject"
                | "mouseline"
                | "mousetext"
                | "mousechunk"
                | "mousecharchunk"
                | "mousechar"
                | "clickfield"
                | "mouseh"
                | "mousev"
                | "clickloc"
                | "clickh"
                | "clickv"
                | "mouse"
                | "userlevel"
                | "selectedtext"
                | "selectedchunk"
                | "selectedline"
                | "selectedfield"
                | "selectedloc"
                | "selectedobject"
                | "selectedimage"
                | "selectedobjects"
                | "foundtext"
                | "foundchunk"
                | "foundline"
                | "foundfield"
                | "foundloc"
                | "mousecolor"
        ) && !(matches!(
            name.as_str(),
            // HIS-4: `the recentCards of stack "x"` is the stack's.
            "numberformat" | "recentcards" | "recentnames" | "backlist"
        ) && self.is_word_at(1, "of"))
        {
            // (`the numberFormat of scrollbar "s"` is the scrollbar's own.)
            self.pos += 1;
            return Ok(Expr::The(name));
        }
        // EXP-14: `the value of x`, HyperCard's form of `value(x)`: the
        // value of an expression, never a property.
        if name == "value" && self.is_word_at(1, "of") {
            self.pos += 2;
            let arg = self.parse_primary()?;
            return Ok(Expr::Call {
                name,
                args: vec![arg],
            });
        }
        // URL-17: `the URLStatus of x`, a function of an address.
        if matches!(
            name.as_str(),
            "urlstatus" | "liburlstatus" | "urlerrordata" | "liburlerrordata"
        ) && self.is_word_at(1, "of")
        {
            self.pos += 2;
            let arg = self.parse_primary()?;
            return Ok(Expr::Call {
                name,
                args: vec![arg],
            });
        }
        if builtins::is_builtin(&name) {
            // `the length of x`
            if self.is_word_at(1, "of") {
                self.pos += 2;
                let arg = self.parse_primary()?;
                return Ok(Expr::Call {
                    name,
                    args: vec![arg],
                });
            }
            // `the seconds`
            if builtins::takes_no_args(&name) {
                self.pos += 1;
                return Ok(Expr::Call {
                    name,
                    args: Vec::new(),
                });
            }
        }
        // `the enabled grp "x"`: a property with its object right after
        // it and no `of`, which LiveCode accepts (EXP-9). Only when an
        // object reference really follows.
        if self.object_kind_at(1).is_some() && !self.is_word_at(1, "of") {
            let save = self.pos;
            self.pos += 1;
            if let Ok(Some(of)) = self.try_parse_object() {
                return Ok(Expr::Prop { name, of });
            }
            self.pos = save;
        }
        // `the label of button 1`: a property of an object.
        if self.is_word_at(1, "of") {
            self.pos += 2;
            // `the pProp of word 2 of field 1` (PRP-15)
            let of = match self.chunk_as_reference(&name)? {
                Some(of) => of,
                None => self.parse_object_operand()?,
            };
            return Ok(Expr::Prop { name, of });
        }
        // `the NAME` with nothing after it calls a function handler named
        // NAME, found along the message path and then in the standard
        // library, so `function sysAppearance` reads as `the sysAppearance`
        // (LIB-3). Which handler that is gets decided when the script runs.
        if !name.is_empty() {
            self.pos += 1;
            return Ok(Expr::Call {
                name,
                args: Vec::new(),
            });
        }
        Err(self.err_here("Expected a name after 'the'"))
    }
}

fn describe(kind: &TokenKind) -> String {
    match kind {
        TokenKind::Number(n) => format!("number {n}"),
        TokenKind::Str(s) => format!("string \"{s}\""),
        TokenKind::Word(w) => format!("word '{w}'"),
        TokenKind::Op(o) => format!("'{o}'"),
        TokenKind::Newline => "end of line".to_string(),
    }
}

/// `cell a,b of x` as a cell of a line (TBL-8): column a of row b, or,
/// when `x` is a field whose mediaTalkAddressing is true, row a and column
/// b. That is known only when the script runs, so for a field both
/// numbers are chosen then.
fn cell_chunk(a: Expr, b: Expr, of: Expr) -> Expr {
    let (row, column) = match &of {
        Expr::Object(spec) => {
            // `is true`, so a part without the property (a button) reads
            // as false.
            let flag = Expr::Binary {
                op: BinOp::Eq,
                left: Box::new(Expr::Prop {
                    name: "mediaTalkAddressing".into(),
                    of: spec.clone(),
                }),
                right: Box::new(Expr::Literal("true".into())),
            };
            let choose = |yes: &Expr, no: &Expr| Expr::Call {
                name: CHOOSE.into(),
                args: vec![flag.clone(), yes.clone(), no.clone()],
            };
            (choose(&a, &b), choose(&b, &a))
        }
        _ => (b, a),
    };
    Expr::Chunk {
        kind: ChunkKind::Cell,
        sel: ChunkSel::At(Box::new(column)),
        of: Box::new(Expr::Chunk {
            kind: ChunkKind::Row,
            sel: ChunkSel::At(Box::new(row)),
            of: Box::new(of),
        }),
    }
}

pub(crate) fn chunk_kind_of(word: &str) -> Option<ChunkKind> {
    match word.to_lowercase().as_str() {
        // A character is a Unicode code point here, so `codepoint` is the
        // same chunk (CHK-14).
        "char" | "chars" | "character" | "characters" | "codepoint" | "codepoints" => {
            Some(ChunkKind::Char)
        }
        "byte" | "bytes" => Some(ChunkKind::Byte),
        "codeunit" | "codeunits" => Some(ChunkKind::CodeUnit),
        "token" | "tokens" => Some(ChunkKind::Token),
        "word" | "words" => Some(ChunkKind::Word),
        // The newer chunks, as OXT has them (CHK-22 to CHK-25).
        "trueword" | "truewords" => Some(ChunkKind::TrueWord),
        "segment" | "segments" => Some(ChunkKind::Segment),
        "sentence" | "sentences" => Some(ChunkKind::Sentence),
        "paragraph" | "paragraphs" => Some(ChunkKind::Paragraph),
        "item" | "items" => Some(ChunkKind::Item),
        "line" | "lines" => Some(ChunkKind::Line),
        // A table's rows (TBL-6), as in MediaTalk: its lines, unless the
        // rowDelimiter is set to something else (DLM-1).
        "row" | "rows" => Some(ChunkKind::Row),
        // MediaTalk's `col` too (TBL-6).
        "column" | "columns" | "col" | "cols" => Some(ChunkKind::Column),
        _ => None,
    }
}

pub(crate) fn ordinal_of(word: &str) -> Option<Ordinal> {
    let n = match word.to_lowercase().as_str() {
        "first" => 1,
        "second" => 2,
        "third" => 3,
        "fourth" => 4,
        "fifth" => 5,
        "sixth" => 6,
        "seventh" => 7,
        "eighth" => 8,
        "ninth" => 9,
        "tenth" => 10,
        "last" => return Some(Ordinal::Last),
        "mid" | "middle" => return Some(Ordinal::Middle),
        "any" => return Some(Ordinal::Any),
        _ => return None,
    };
    Some(Ordinal::Nth(n))
}

/// The word `chunk_kind_of` reads as this kind.
fn chunk_word(kind: ChunkKind) -> Option<&'static str> {
    Some(match kind {
        ChunkKind::Char => "char",
        ChunkKind::Byte => "byte",
        ChunkKind::CodeUnit => "codeunit",
        ChunkKind::Token => "token",
        ChunkKind::Word => "word",
        ChunkKind::TrueWord => "trueWord",
        ChunkKind::Segment => "segment",
        ChunkKind::Sentence => "sentence",
        ChunkKind::Paragraph => "paragraph",
        ChunkKind::Item => "item",
        ChunkKind::Line => "line",
        ChunkKind::Row => "row",
        ChunkKind::Column => "column",
        // `cell 2,3` has no single word of its own.
        ChunkKind::Cell => return None,
    })
}

/// The word `ordinal_of` reads as this one.
fn ordinal_word(ordinal: Ordinal) -> &'static str {
    const NAMES: [&str; 10] = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth",
    ];
    match ordinal {
        Ordinal::Nth(n) => NAMES.get(n.saturating_sub(1)).copied().unwrap_or("last"),
        Ordinal::Last => "last",
        Ordinal::Middle => "middle",
        Ordinal::Any => "any",
    }
}

/// Turn an expression into a place `put` can store to, if it is one.
fn expr_to_target(e: Expr) -> Option<Target> {
    match e {
        Expr::Var(name) => Some(Target::Var(name)),
        Expr::Element { var, keys } => Some(Target::Element { var, keys }),
        Expr::Object(spec) => Some(Target::Object(spec)),
        // `put "x" into the clickLine` (EVT-6)
        Expr::The(name)
            if ["click", "selected", "found"].iter().any(|start| {
                let what = name.to_lowercase();
                what.strip_prefix(start)
                    .is_some_and(|w| matches!(w, "line" | "chunk" | "field"))
            }) =>
        {
            Some(Target::Object(ObjSpec::Value(Box::new(Expr::The(name)))))
        }
        Expr::Chunk { kind, sel, of } => Some(Target::Chunk {
            kind,
            sel,
            of: Box::new(expr_to_target(*of)?),
        }),
        // An element of a list variable, or of an array's element (ARR-17).
        Expr::Position { sel, of } => match expr_to_target(*of)? {
            of @ (Target::Var(_) | Target::Element { .. }) => Some(Target::Position {
                sel,
                of: Box::new(of),
            }),
            _ => None,
        },
        _ => None,
    }
}

/// A container as an expression, for reading its current value.
fn target_to_expr(target: &Target) -> Expr {
    match target {
        Target::Var(name) => Expr::Var(name.clone()),
        Target::Element { var, keys } => Expr::Element {
            var: var.clone(),
            keys: keys.clone(),
        },
        Target::Object(spec) => Expr::Object(spec.clone()),
        Target::Chunk { kind, sel, of } => Expr::Chunk {
            kind: *kind,
            sel: sel.clone(),
            of: Box::new(target_to_expr(of)),
        },
        Target::Position { sel, of } => Expr::Position {
            sel: sel.clone(),
            of: Box::new(target_to_expr(of)),
        },
    }
}

/// `add 5 to x` is `put x + 5 into x`, and likewise for the other operators.
fn arithmetic_put(target: Target, op: BinOp, operand: Expr) -> StmtKind {
    let current = match &target {
        // With no keys, a variable never set is empty, so it counts as 0
        // (OPR-7), where its name alone would be its own name.
        Target::Var(name) => Expr::Element {
            var: name.clone(),
            keys: Vec::new(),
        },
        other => target_to_expr(other),
    };
    StmtKind::Put {
        value: Expr::Binary {
            op,
            left: Box::new(current),
            right: Box::new(operand),
        },
        target: Some((Placement::Into, target)),
    }
}

/// A script cannot assign to a constant such as `cr` or `pi`.
fn check_not_constant(target: &Target, line: usize, col: usize) -> Result<(), XtError> {
    let mut current = target;
    loop {
        match current {
            Target::Object(_) => return Ok(()),
            Target::Var(name) | Target::Element { var: name, .. } => {
                if is_constant(name) {
                    return Err(XtError::at(
                        line,
                        col,
                        format!("'{name}' is a constant and can't be changed"),
                    ));
                }
                return Ok(());
            }
            Target::Chunk { of, .. } | Target::Position { of, .. } => current = &**of,
        }
    }
}

/// The mode a sheet or drawer is shown in (WIN-48); any other as it is.
fn sheet_mode(mode: &str) -> &str {
    match mode {
        "sheet" => "modal",
        "drawer" => "palette",
        other => other,
    }
}

/// Could this word name a scripted kind? Letters, digits, and underscores,
/// starting with a letter.
fn is_identifier(word: &str) -> bool {
    word.chars().next().is_some_and(char::is_alphabetic)
        && word.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// Property synonyms LiveCode scripts use, to the names libreXTalk keeps
/// (PRP-9): `itemDel` is `itemDelimiter`.
fn property_synonym(name: &str) -> String {
    match name {
        "itemdel" => "itemdelimiter".to_string(),
        // OpenXTalk's short forms (DLM-1): `lineDel` in its dictionary,
        // `columnDel` and `rowDel` observed in OXT-Beyond (2026-12-10).
        "linedel" => "linedelimiter".to_string(),
        "columndel" => "columndelimiter".to_string(),
        "rowdel" => "rowdelimiter".to_string(),
        // The selectedObject's other names (SEL-9), as LiveCode's are.
        "selobj" | "selectedgraphic" => "selectedobject".to_string(),
        "selobjs" => "selectedobjects".to_string(),
        // SEL-17, WIN-47: other names OpenXTalk has and its dictionary
        // doesn't (observed in OXT-Beyond, 2026-12-25).
        "selectedlines" => "selectedline".to_string(),
        "hilitedtext" => "selectedtext".to_string(),
        "topwindow" => "topstack".to_string(),
        // SYN-5: OpenXTalk's short forms of global properties and of
        // functions written with `the`, each in its `the propertyNames` or
        // `the functionNames` (OXT-Beyond, 2026-12-23).
        "penpat" => "penpattern".to_string(),
        // SYN-9
        "penwidth" | "penheight" => "linesize".to_string(),
        "penfore" => "pencolor".to_string(),
        "fillfore" => "brushcolor".to_string(),
        "fillpat" => "brushpattern".to_string(),
        "explicitvars" => "explicitvariables".to_string(),
        "preservevars" => "preservevariables".to_string(),
        "editbg" | "editbkgnd" => "editbackground".to_string(),
        "vcplayer" => "videoclipplayer".to_string(),
        "cmdkey" => "commandkey".to_string(),
        "ctrlkey" => "controlkey".to_string(),
        // KEY-13: the keys as they were when the event came. The backend
        // reports them with each event, so they are the same here.
        "eventshiftkey" => "shiftkey".to_string(),
        "eventaltkey" => "altkey".to_string(),
        "eventoptionkey" => "optionkey".to_string(),
        "eventcommandkey" => "commandkey".to_string(),
        "eventcontrolkey" => "controlkey".to_string(),
        "eventcapslockkey" => "capslockkey".to_string(),
        // FLD-5: OpenXTalk's other name (observed in OXT-Beyond, 2026-12-25).
        "directories" => "folders".to_string(),
        other => other.to_string(),
    }
}

/// The commands the engine itself understands, as `the commandNames`
/// lists them (LST-1): the words `parse_simple` starts a command with,
/// `undo` and `redo`, which the interpreter runs by name, and, as in
/// OXT-Beyond (observed 2026-12-10), the control words and declarations
/// too. Lowercase,
/// as OXT-Beyond gives them. The dictionary test checks that each has an
/// entry (DIC-2).
pub const COMMAND_NAMES: &[&str] = &[
    "accept",
    "add",
    "answer",
    "ask",
    "beep",
    "break",
    "breakpoint",
    "call",
    "cancel",
    "choose",
    "clear",
    "click",
    "clone",
    "close",
    "combine",
    "compact",
    "constant",
    "convert",
    "create",
    "dehilite",
    "delete",
    "difference",
    "disable",
    "dispatch",
    "divide",
    "do",
    "domenu",
    "drag",
    "drawer",
    "enable",
    "exit",
    "filter",
    "find",
    "focus",
    "function",
    "get",
    "getprop",
    "global",
    "go",
    "group",
    "hide",
    "hilite",
    "if",
    "intersect",
    "kill",
    "launch",
    "local",
    "lock",
    "log",
    "mark",
    "modal",
    "modeless",
    "move",
    "multiply",
    "next",
    "on",
    "open",
    "option",
    "palette",
    "pass",
    "paste",
    "pick",
    "play",
    "popup",
    "print",
    "publish",
    "pulldown",
    "put",
    "quit",
    "read",
    "redo",
    "relayer",
    "repeat",
    "rename",
    "replace",
    "reset",
    "return",
    "revert",
    "save",
    "seek",
    "select",
    "send",
    "set",
    "setprop",
    "sheet",
    "show",
    "sort",
    "split",
    "start",
    "stop",
    "subscribe",
    "subtract",
    "switch",
    "symmetric",
    "throw",
    "toplevel",
    "try",
    "type",
    "undo",
    "ungroup",
    "unhilite",
    "union",
    "unlock",
    "unmark",
    "unsubscribe",
    "visual",
    "wait",
    "write",
];

/// Functions read with `the` that can also be called with no arguments,
/// `mouseH()` as `the mouseH` (EXP-12), as in LiveCode. Only functions:
/// a property such as the lockScreen has no call form.
pub(crate) const CALL_FORMS: &[&str] = &[
    "screendepth",
    "screencolors",
    "screentype",
    "screenname",
    "screenvendor",
    "commandnames",
    "functionnames",
    "propertynames",
    "constantnames",
    "globalnames",
    "localnames",
    "variablenames",
    "globals",
    "mainstacks",
    "stacks",
    "windows",
    "platform",
    "processor",
    "environment",
    "syserror",
    "topstack",
    "openstacks",
    "screenrect",
    "screenrects",
    "screenloc",
    "pendingmessages",
    "movingcontrols",
    "colornames",
    "opensockets",
    "openfiles",
    "sound",
    "movie",
    "movies",
    "files",
    "folders",
    "openprocesses",
    "menus",
    "frontscripts",
    "backscripts",
    "mouseloc",
    "interrupt",
    "shiftkey",
    "optionkey",
    "altkey",
    "commandkey",
    "controlkey",
    "capslockkey",
    "keysdown",
    "screenmouseloc",
    "menubutton",
    "menuobject",
    "mousecontrol",
    "mousestack",
    "clickstack",
    "mouseclick",
    "clickline",
    "clicktext",
    "clickchunk",
    "clickcharchunk",
    "clickchar",
    "focusedobject",
    "mouseline",
    "mousetext",
    "mousechunk",
    "mousecharchunk",
    "mousechar",
    "clickfield",
    "mouseh",
    "mousev",
    "clickloc",
    "clickh",
    "clickv",
    "mouse",
    "selectedtext",
    "selectedchunk",
    "selectedline",
    "selectedfield",
    "selectedloc",
    "selectedobject",
    "selectedimage",
    "selectedobjects",
    "foundtext",
    "foundchunk",
    "foundline",
    "foundfield",
    "foundloc",
    "mousecolor",
];

/// Is this word a property every script knows, or a built-in function?
/// Only those may be written without `the` before `of` (EXP-7), so a
/// variable such as `i` in `word i of x` stays a variable.
pub(crate) fn known_property_or_function(word: &str) -> bool {
    static NAMES: std::sync::OnceLock<std::collections::HashSet<String>> =
        std::sync::OnceLock::new();
    let lower = word.to_lowercase();
    NAMES
        .get_or_init(|| {
            crate::objects::property_names_for_parsing()
                .into_iter()
                .collect()
        })
        .contains(&lower)
        || builtins::is_builtin_name(&lower)
        || lower == "number"
        // EXP-14: `value of x` and `version of HyperCard`, as HyperCard
        // stacks write them.
        || lower == "value"
        || lower == "version"
}

/// The words for how a file or process opens (STR-1); the `-ing` forms
/// are slips real stacks hold (`for binary writing`), read the same.
const OPEN_MODES: [(&str, OpenMode); 9] = [
    ("read", OpenMode::Read),
    ("write", OpenMode::Write),
    ("append", OpenMode::Append),
    ("update", OpenMode::Update),
    ("neither", OpenMode::Neither),
    ("reading", OpenMode::Read),
    ("writing", OpenMode::Write),
    ("appending", OpenMode::Append),
    ("updating", OpenMode::Update),
];

/// `exists(line 1 of x)` and `there is a line 1 of x` (OBJ-45, observed in
/// OXT-Beyond 9.7.1, 2026-12-11): a chunk of a variable or of text is false,
/// even when the chunk is there; a chunk of a field is whether the field
/// exists, even an empty one.
fn chunk_exists(chunk: Expr, negate: bool) -> Expr {
    let mut inner = &chunk;
    while let Expr::Chunk { of, .. } = inner {
        inner = of;
    }
    match inner {
        Expr::Object(spec) => Expr::ThereIs {
            spec: spec.clone(),
            negate,
        },
        _ => Expr::Literal((negate).to_string()),
    }
}

/// DAT-8: the names of `the microseconds` (OXT-Beyond's synonyms). Only
/// after `the`: as a variable or handler name the word is a plain name.
fn is_microseconds_word(word: &str) -> bool {
    matches!(
        word.to_lowercase().as_str(),
        "microseconds" | "microsecond" | "microsec" | "microsecs"
    )
}
