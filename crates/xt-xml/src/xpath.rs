//! XPath 1.0, for `XMLEvaluateXPath` and `XMLDataFromXPathQuery` (XML-8).
//! Hand-written from the W3C's recommendation; no third-party code. An
//! expression is read into a tree of `Expr`, then worked out on a document.

use std::collections::HashMap;

use crate::doc::{Doc, Id, Kind};

/// Parentheses and predicates deeper than this are refused, so a hostile
/// expression can't exhaust the stack.
const MAX_DEPTH: usize = 64;

/// What an expression can choose. The document itself is above its root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Node {
    Document,
    Tree(Id),
    /// An element's attribute, by its place in the list.
    Attr(Id, usize),
}

#[derive(Debug, Clone)]
pub enum Val {
    Nodes(Vec<Node>),
    Num(f64),
    Text(String),
    Bool(bool),
}

type Res<T> = Result<T, String>;

// ----- reading an expression -------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Text(String),
    /// A name, perhaps with a prefix: `b`, `n:b`, `n:*`.
    Name(String),
    /// `*` as "any name"; the sign for "times" is `Op("*")`.
    Star,
    /// An operator: `and`, `or`, `div`, `mod`, `*`, `=`, `<=`, `|`, ...
    Op(&'static str),
    /// `(`, `)`, `[`, `]`, `,`, `@`, `::`, `/`, `//`, `.`, `..`
    Mark(&'static str),
}

const OPERATORS: &[&str] = &["!=", "<=", ">=", "=", "<", ">", "+", "-", "|"];
const MARKS: &[&str] = &["::", "//", "/", "..", ".", "(", ")", "[", "]", ",", "@"];

fn tokens(text: &str) -> Res<Vec<Token>> {
    let mut out: Vec<Token> = Vec::new();
    let mut rest = text.trim_start();
    while let Some(c) = rest.chars().next() {
        let digit_next = rest[c.len_utf8()..].starts_with(|c: char| c.is_ascii_digit());
        // After a value, `*` and the words `and`, `or`, `div`, `mod` are
        // operators; anywhere else they are names.
        let after_value = match out.last() {
            None | Some(Token::Op(_)) => false,
            Some(Token::Mark(m)) => matches!(*m, ")" | "]" | "." | ".."),
            Some(_) => true,
        };
        if c == '"' || c == '\'' {
            let inside = &rest[1..];
            let end = inside.find(c).ok_or("a quote isn't closed")?;
            out.push(Token::Text(inside[..end].to_string()));
            rest = &inside[end + 1..];
        } else if c.is_ascii_digit() || (c == '.' && digit_next) {
            let is_part = |c: char| c.is_ascii_digit() || c == '.';
            let end = rest.find(|c| !is_part(c)).unwrap_or(rest.len());
            let number = rest[..end].parse();
            let number = number.map_err(|_| format!("\"{}\" isn't a number", &rest[..end]))?;
            out.push(Token::Num(number));
            rest = &rest[end..];
        } else if c == '*' {
            out.push(if after_value {
                Token::Op("*")
            } else {
                Token::Star
            });
            rest = &rest[1..];
        } else if c.is_alphabetic() || c == '_' || !c.is_ascii() {
            let is_part =
                |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '.') || !c.is_ascii();
            let word = |text: &str| text.find(|c| !is_part(c)).unwrap_or(text.len());
            let mut end = word(rest);
            // `n:b` and `n:*`, but not the `::` after an axis.
            if let Some(local) = rest[end..].strip_prefix(':') {
                if local.starts_with('*') {
                    end += 2;
                } else if !local.starts_with(':') && word(local) > 0 {
                    end += 1 + word(local);
                }
            }
            let name = &rest[..end];
            let operator = ["and", "or", "div", "mod"].into_iter().find(|w| *w == name);
            out.push(match operator {
                Some(word) if after_value => Token::Op(word),
                _ => Token::Name(name.to_string()),
            });
            rest = &rest[end..];
        } else if let Some(op) = OPERATORS.iter().find(|o| rest.starts_with(**o)) {
            out.push(Token::Op(op));
            rest = &rest[op.len()..];
        } else if let Some(mark) = MARKS.iter().find(|m| rest.starts_with(**m)) {
            out.push(Token::Mark(mark));
            rest = &rest[mark.len()..];
        } else {
            return Err(format!("\"{c}\" isn't expected"));
        }
        rest = rest.trim_start();
    }
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Axis {
    Child,
    Descendant,
    Parent,
    Ancestor,
    FollowingSibling,
    PrecedingSibling,
    Following,
    Preceding,
    Attribute,
    Myself,
    DescendantOrSelf,
    AncestorOrSelf,
}

const AXES: &[(&str, Axis)] = &[
    ("child", Axis::Child),
    ("descendant", Axis::Descendant),
    ("parent", Axis::Parent),
    ("ancestor", Axis::Ancestor),
    ("following-sibling", Axis::FollowingSibling),
    ("preceding-sibling", Axis::PrecedingSibling),
    ("following", Axis::Following),
    ("preceding", Axis::Preceding),
    ("attribute", Axis::Attribute),
    ("self", Axis::Myself),
    ("descendant-or-self", Axis::DescendantOrSelf),
    ("ancestor-or-self", Axis::AncestorOrSelf),
];

#[derive(Debug, Clone)]
enum Test {
    /// `*`: any element, or on the attribute axis any attribute.
    Any,
    Name(String),
    /// `n:*`
    Prefix(String),
    Node,
    Text,
    Comment,
    Instruction(Option<String>),
}

#[derive(Debug, Clone)]
struct Step {
    axis: Axis,
    test: Test,
    only: Vec<Expr>,
}

#[derive(Debug, Clone)]
enum Start {
    Document,
    Here,
    /// `(...)[1]/b`: what another expression gives, less what `only` drops.
    From(Box<Expr>, Vec<Expr>),
}

#[derive(Debug, Clone)]
enum Expr {
    Num(f64),
    Text(String),
    Two(&'static str, Box<Expr>, Box<Expr>),
    Minus(Box<Expr>),
    Call(String, Vec<Expr>),
    Path(Start, Vec<Step>),
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
    depth: usize,
}

/// The operators from the loosest to the tightest.
const LEVELS: &[&[&str]] = &[
    &["or"],
    &["and"],
    &["=", "!="],
    &["<", "<=", ">", ">="],
    &["+", "-"],
    &["*", "div", "mod"],
];

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn mark(&mut self, mark: &str) -> bool {
        let here = matches!(self.peek(), Some(Token::Mark(m)) if *m == mark);
        self.at += usize::from(here);
        here
    }

    fn need(&mut self, mark: &str) -> Res<()> {
        match self.mark(mark) {
            true => Ok(()),
            false => Err(format!("\"{mark}\" is missing")),
        }
    }

    fn expr(&mut self) -> Res<Expr> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err("it is nested too deeply".into());
        }
        let found = self.level(0);
        self.depth -= 1;
        found
    }

    fn level(&mut self, level: usize) -> Res<Expr> {
        let Some(words) = LEVELS.get(level) else {
            return self.minus();
        };
        let mut left = self.level(level + 1)?;
        while let Some(&Token::Op(op)) = self.peek() {
            if !words.contains(&op) {
                break;
            }
            self.at += 1;
            let right = self.level(level + 1)?;
            left = Expr::Two(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn minus(&mut self) -> Res<Expr> {
        let mut signs = 0;
        while self.peek() == Some(&Token::Op("-")) {
            self.at += 1;
            signs += 1;
        }
        let mut left = self.path()?;
        while self.peek() == Some(&Token::Op("|")) {
            self.at += 1;
            left = Expr::Two("|", Box::new(left), Box::new(self.path()?));
        }
        // Two signs take each other away, but still make a number.
        Ok(match signs {
            0 => left,
            n if n % 2 == 1 => Expr::Minus(Box::new(left)),
            _ => Expr::Minus(Box::new(Expr::Minus(Box::new(left)))),
        })
    }

    /// Does a function's name come next? `text(` and its like are tests.
    fn call_next(&self) -> bool {
        let kinds = ["node", "text", "comment", "processing-instruction"];
        matches!(self.peek(), Some(Token::Name(n)) if !kinds.contains(&n.as_str()))
            && self.tokens.get(self.at + 1) == Some(&Token::Mark("("))
    }

    fn path(&mut self) -> Res<Expr> {
        let value = match self.peek().cloned() {
            Some(Token::Num(n)) => {
                self.at += 1;
                Some(Expr::Num(n))
            }
            Some(Token::Text(t)) => {
                self.at += 1;
                Some(Expr::Text(t))
            }
            Some(Token::Mark("(")) => {
                self.at += 1;
                let inside = self.expr()?;
                self.need(")")?;
                Some(inside)
            }
            Some(Token::Name(name)) if self.call_next() => {
                self.at += 2;
                let mut args = Vec::new();
                if !self.mark(")") {
                    loop {
                        args.push(self.expr()?);
                        if !self.mark(",") {
                            break;
                        }
                    }
                    self.need(")")?;
                }
                Some(Expr::Call(name, args))
            }
            _ => None,
        };
        let mut steps = Vec::new();
        let start = match value {
            Some(value) => {
                let only = self.predicates()?;
                let more = matches!(self.peek(), Some(Token::Mark("/" | "//")));
                if only.is_empty() && !more {
                    return Ok(value);
                }
                Start::From(Box::new(value), only)
            }
            None if self.mark("/") => {
                if self.step_next() {
                    steps.push(self.step()?);
                }
                Start::Document
            }
            None if matches!(self.peek(), Some(Token::Mark("//"))) => Start::Document,
            None => {
                steps.push(self.step()?);
                Start::Here
            }
        };
        loop {
            if self.mark("//") {
                steps.push(Step {
                    axis: Axis::DescendantOrSelf,
                    test: Test::Node,
                    only: Vec::new(),
                });
                steps.push(self.step()?);
            } else if self.mark("/") {
                if self.step_next() {
                    steps.push(self.step()?);
                } else if matches!(self.peek(), Some(Token::Mark("["))) && !steps.is_empty() {
                    // LiveCode's Dictionary writes `/book/[price<30]` and
                    // ends a path with `/`; neither is XPath, but what is
                    // meant is plain.
                    let more = self.predicates()?;
                    if let Some(last) = steps.last_mut() {
                        last.only.extend(more);
                    }
                }
            } else {
                return Ok(Expr::Path(start, steps));
            }
        }
    }

    fn step_next(&self) -> bool {
        matches!(
            self.peek(),
            Some(Token::Name(_) | Token::Star | Token::Mark("." | ".." | "@"))
        )
    }

    fn predicates(&mut self) -> Res<Vec<Expr>> {
        let mut only = Vec::new();
        while self.mark("[") {
            only.push(self.expr()?);
            self.need("]")?;
        }
        Ok(only)
    }

    fn step(&mut self) -> Res<Step> {
        let short = |axis| Step {
            axis,
            test: Test::Node,
            only: Vec::new(),
        };
        if self.mark(".") {
            return Ok(short(Axis::Myself));
        }
        if self.mark("..") {
            return Ok(short(Axis::Parent));
        }
        let mut axis = Axis::Child;
        if self.mark("@") {
            axis = Axis::Attribute;
        } else if self.tokens.get(self.at + 1) == Some(&Token::Mark("::")) {
            let Some(Token::Name(name)) = self.peek() else {
                return Err("\"::\" isn't expected".into());
            };
            let found = AXES.iter().find(|(n, _)| n == name);
            axis = found.ok_or(format!("there is no axis \"{name}\""))?.1;
            self.at += 2;
        }
        let test = match self.peek().cloned() {
            Some(Token::Star) => {
                self.at += 1;
                Test::Any
            }
            Some(Token::Name(name)) => {
                self.at += 1;
                if self.mark("(") {
                    let mut target = None;
                    if let Some(Token::Text(t)) = self.peek().cloned() {
                        self.at += 1;
                        target = Some(t);
                    }
                    self.need(")")?;
                    match (name.as_str(), target) {
                        ("node", None) => Test::Node,
                        ("text", None) => Test::Text,
                        ("comment", None) => Test::Comment,
                        ("processing-instruction", target) => Test::Instruction(target),
                        _ => return Err(format!("\"{name}(\" isn't expected in a path")),
                    }
                } else if let Some(prefix) = name.strip_suffix(":*") {
                    Test::Prefix(prefix.to_string())
                } else {
                    Test::Name(name)
                }
            }
            _ => return Err("a name is missing".into()),
        };
        let only = self.predicates()?;
        Ok(Step { axis, test, only })
    }
}

// ----- working it out --------------------------------------------------------

/// Where an expression is worked out: a node, and its place among those
/// that are looked at with it.
#[derive(Clone, Copy)]
struct Here {
    node: Node,
    at: usize,
    of: usize,
}

struct Eval<'a> {
    doc: &'a Doc,
    /// Whether names have to give their prefix.
    namespaces: bool,
    /// Each node's place in the document as it is written.
    order: HashMap<Id, usize>,
}

/// Work an expression out on a whole document.
pub fn evaluate(doc: &Doc, namespaces: bool, text: &str) -> Res<Val> {
    let tokens = tokens(text)?;
    if tokens.is_empty() {
        return Err("there is no expression".into());
    }
    let mut parser = Parser {
        tokens,
        at: 0,
        depth: 0,
    };
    let expr = parser.expr()?;
    if parser.at < parser.tokens.len() {
        return Err("there is something after its end".into());
    }
    let mut order = HashMap::new();
    let mut waiting: Vec<Id> = doc.root.into_iter().collect();
    while let Some(id) = waiting.pop() {
        order.insert(id, order.len());
        waiting.extend(doc.nodes[id].children.iter().rev());
    }
    let eval = Eval {
        doc,
        namespaces,
        order,
    };
    let here = Here {
        node: Node::Document,
        at: 1,
        of: 1,
    };
    eval.expr(&expr, here)
}

/// The text a node stands for: an element's is all the text in it.
pub fn string_value(doc: &Doc, node: Node) -> String {
    pieces(doc, node).concat()
}

/// The same as the separate texts it is made of.
pub fn pieces(doc: &Doc, node: Node) -> Vec<String> {
    let top = match node {
        Node::Attr(id, n) => return vec![doc.attrs(id)[n].value.clone()],
        Node::Document => doc.root,
        Node::Tree(id) => Some(id),
    };
    if let Some(Kind::Comment(t) | Kind::Instruction(t)) = top.map(|id| &doc.nodes[id].kind) {
        return vec![t.clone()];
    }
    let mut out = Vec::new();
    let mut waiting: Vec<Id> = top.into_iter().collect();
    while let Some(id) = waiting.pop() {
        if let Kind::Text(t) | Kind::CData(t) | Kind::Entity { text: t, .. } = &doc.nodes[id].kind {
            out.push(t.clone());
        }
        waiting.extend(doc.nodes[id].children.iter().rev());
    }
    out
}

/// A number as XPath writes it: no `.0`, no exponent.
fn number_text(n: f64) -> String {
    match n {
        n if n.is_nan() => "NaN".into(),
        n if n.is_infinite() => if n > 0.0 { "Infinity" } else { "-Infinity" }.into(),
        0.0 => "0".into(),
        n => n.to_string(),
    }
}

fn text_number(text: &str) -> f64 {
    let text = text.trim_matches([' ', '\t', '\n', '\r']);
    let digits = text.strip_prefix('-').unwrap_or(text);
    // Rust also reads "inf" and "1e5", which aren't numbers here.
    match digits.chars().all(|c| c.is_ascii_digit() || c == '.') {
        true => text.parse().unwrap_or(f64::NAN),
        false => f64::NAN,
    }
}

/// XPath rounds a half up, also below zero.
fn round(n: f64) -> f64 {
    (n + 0.5).floor()
}

impl Eval<'_> {
    pub fn text(&self, value: &Val) -> String {
        match value {
            Val::Nodes(nodes) => nodes
                .first()
                .map(|&n| string_value(self.doc, n))
                .unwrap_or_default(),
            Val::Num(n) => number_text(*n),
            Val::Text(t) => t.clone(),
            Val::Bool(b) => b.to_string(),
        }
    }

    fn number(&self, value: &Val) -> f64 {
        match value {
            Val::Num(n) => *n,
            Val::Bool(b) => f64::from(u8::from(*b)),
            other => text_number(&self.text(other)),
        }
    }

    fn truth(&self, value: &Val) -> bool {
        match value {
            Val::Nodes(nodes) => !nodes.is_empty(),
            Val::Num(n) => *n != 0.0 && !n.is_nan(),
            Val::Text(t) => !t.is_empty(),
            Val::Bool(b) => *b,
        }
    }

    fn expr(&self, expr: &Expr, here: Here) -> Res<Val> {
        Ok(match expr {
            Expr::Num(n) => Val::Num(*n),
            Expr::Text(t) => Val::Text(t.clone()),
            Expr::Minus(e) => Val::Num(-self.number(&self.expr(e, here)?)),
            Expr::Two("or", a, b) => {
                Val::Bool(self.truth(&self.expr(a, here)?) || self.truth(&self.expr(b, here)?))
            }
            Expr::Two("and", a, b) => {
                Val::Bool(self.truth(&self.expr(a, here)?) && self.truth(&self.expr(b, here)?))
            }
            Expr::Two(op, a, b) => {
                let (a, b) = (self.expr(a, here)?, self.expr(b, here)?);
                self.two(op, a, b)?
            }
            Expr::Call(name, args) => {
                let args: Res<Vec<Val>> = args.iter().map(|a| self.expr(a, here)).collect();
                self.call(name, &args?, here)?
            }
            Expr::Path(start, steps) => {
                let mut nodes = match start {
                    Start::Document => vec![Node::Document],
                    Start::Here => vec![here.node],
                    Start::From(from, only) => match self.expr(from, here)? {
                        Val::Nodes(nodes) => self.only(nodes, only)?,
                        _ => return Err("only nodes can be followed by [ or /".into()),
                    },
                };
                for step in steps {
                    let mut next = Vec::new();
                    for node in nodes {
                        let mut found = self.axis(step.axis, node);
                        found.retain(|&n| self.fits(&step.test, step.axis, n));
                        next.extend(self.only(found, &step.only)?);
                    }
                    self.sort(&mut next);
                    nodes = next;
                }
                Val::Nodes(nodes)
            }
        })
    }

    /// The nodes for which every predicate is true. A number is a place.
    fn only(&self, mut nodes: Vec<Node>, only: &[Expr]) -> Res<Vec<Node>> {
        for expr in only {
            let of = nodes.len();
            let mut kept = Vec::new();
            for (i, node) in nodes.into_iter().enumerate() {
                let at = i + 1;
                let keep = match self.expr(expr, Here { node, at, of })? {
                    Val::Num(n) => n == at as f64,
                    other => self.truth(&other),
                };
                if keep {
                    kept.push(node);
                }
            }
            nodes = kept;
        }
        Ok(nodes)
    }

    /// In the order of the document, each once.
    fn sort(&self, nodes: &mut Vec<Node>) {
        nodes.sort_by_key(|n| match *n {
            Node::Document => (0, 0),
            Node::Tree(id) => (self.order.get(&id).map_or(0, |n| n + 1), 0),
            Node::Attr(id, at) => (self.order.get(&id).map_or(0, |n| n + 1), at + 1),
        });
        nodes.dedup();
    }

    fn parent(&self, node: Node) -> Option<Node> {
        match node {
            Node::Document => None,
            Node::Attr(id, _) => Some(Node::Tree(id)),
            Node::Tree(id) => Some(self.doc.nodes[id].parent.map_or(Node::Document, Node::Tree)),
        }
    }

    fn children(&self, node: Node) -> Vec<Node> {
        match node {
            Node::Attr(..) => Vec::new(),
            Node::Document => self.doc.root.map(Node::Tree).into_iter().collect(),
            Node::Tree(id) => {
                let children = self.doc.nodes[id].children.iter();
                children.map(|&c| Node::Tree(c)).collect()
            }
        }
    }

    fn below(&self, node: Node) -> Vec<Node> {
        let mut out = Vec::new();
        let mut waiting = self.children(node);
        waiting.reverse();
        while let Some(node) = waiting.pop() {
            out.push(node);
            waiting.extend(self.children(node).into_iter().rev());
        }
        out
    }

    fn above(&self, node: Node) -> Vec<Node> {
        std::iter::successors(self.parent(node), |&n| self.parent(n)).collect()
    }

    /// The children of the same parent after a node, or before it from the
    /// nearest.
    fn beside(&self, node: Node, after: bool) -> Vec<Node> {
        let (Node::Tree(_), Some(parent)) = (node, self.parent(node)) else {
            return Vec::new();
        };
        let all = self.children(parent);
        let at = all.iter().position(|&n| n == node).unwrap_or(0);
        match after {
            true => all[at + 1..].to_vec(),
            false => all[..at].iter().rev().copied().collect(),
        }
    }

    /// The nodes along an axis, the nearest first.
    fn axis(&self, axis: Axis, node: Node) -> Vec<Node> {
        let with_self = |mut rest: Vec<Node>| {
            rest.insert(0, node);
            rest
        };
        // What comes after or before a node, but isn't in it or around it.
        let apart = |after: bool| {
            let mut out = Vec::new();
            let start = match node {
                Node::Attr(id, _) => {
                    if after {
                        out.extend(self.below(Node::Tree(id)));
                    }
                    Node::Tree(id)
                }
                other => other,
            };
            for around in std::iter::once(start).chain(self.above(start)) {
                for next in self.beside(around, after) {
                    let mut all = self.below(next);
                    all.insert(0, next);
                    if !after {
                        all.reverse();
                    }
                    out.extend(all);
                }
            }
            out
        };
        match axis {
            Axis::Child => self.children(node),
            Axis::Descendant => self.below(node),
            Axis::Parent => self.parent(node).into_iter().collect(),
            Axis::Ancestor => self.above(node),
            Axis::FollowingSibling => self.beside(node, true),
            Axis::PrecedingSibling => self.beside(node, false),
            Axis::Following => apart(true),
            Axis::Preceding => apart(false),
            Axis::Attribute => match node {
                Node::Tree(id) => {
                    let attrs = self.doc.attrs(id).iter().enumerate();
                    let attrs = attrs.filter(|(_, a)| !a.is_namespace());
                    attrs.map(|(n, _)| Node::Attr(id, n)).collect()
                }
                _ => Vec::new(),
            },
            Axis::Myself => vec![node],
            Axis::DescendantOrSelf => with_self(self.below(node)),
            Axis::AncestorOrSelf => with_self(self.above(node)),
        }
    }

    /// A node's prefix and name; empty for what has none.
    fn names(&self, node: Node) -> (&str, &str) {
        match node {
            Node::Attr(id, n) => {
                let attr = &self.doc.attrs(id)[n];
                (&attr.prefix, &attr.name)
            }
            Node::Tree(id) => match &self.doc.nodes[id].kind {
                Kind::Element { prefix, name, .. } => (prefix, name),
                Kind::Instruction(text) => ("", text.split_whitespace().next().unwrap_or_default()),
                _ => ("", ""),
            },
            Node::Document => ("", ""),
        }
    }

    fn fits(&self, test: &Test, axis: Axis, node: Node) -> bool {
        let kind = match node {
            Node::Tree(id) => Some(&self.doc.nodes[id].kind),
            _ => None,
        };
        // Names are of attributes on their axis, else of elements.
        let named = match axis {
            Axis::Attribute => matches!(node, Node::Attr(..)),
            _ => matches!(kind, Some(Kind::Element { .. })),
        };
        let (prefix, name) = self.names(node);
        match test {
            Test::Node => true,
            Test::Any => named,
            Test::Prefix(wanted) => named && prefix == wanted,
            Test::Name(wanted) => {
                named
                    && match wanted.split_once(':') {
                        Some((p, n)) => prefix == p && name == n,
                        // A tree made without namespaces has no prefixes.
                        None => name == wanted && (prefix.is_empty() || !self.namespaces),
                    }
            }
            Test::Text => matches!(
                kind,
                Some(Kind::Text(_) | Kind::CData(_) | Kind::Entity { .. })
            ),
            Test::Comment => matches!(kind, Some(Kind::Comment(_))),
            Test::Instruction(target) => {
                matches!(kind, Some(Kind::Instruction(_)))
                    && target.as_ref().is_none_or(|t| t == name)
            }
        }
    }

    fn two(&self, op: &str, a: Val, b: Val) -> Res<Val> {
        let numbers = |f: fn(f64, f64) -> f64| Val::Num(f(self.number(&a), self.number(&b)));
        Ok(match op {
            "+" => numbers(|a, b| a + b),
            "-" => numbers(|a, b| a - b),
            "*" => numbers(|a, b| a * b),
            "div" => numbers(|a, b| a / b),
            "mod" => numbers(|a, b| a % b),
            "|" => match (a, b) {
                (Val::Nodes(mut a), Val::Nodes(b)) => {
                    a.extend(b);
                    self.sort(&mut a);
                    Val::Nodes(a)
                }
                _ => return Err("only nodes can be on the sides of |".into()),
            },
            _ => Val::Bool(self.compare(op, &a, &b)),
        })
    }

    /// Several nodes compare as true if any of them does.
    fn compare(&self, op: &str, a: &Val, b: &Val) -> bool {
        let equal = op == "=" || op == "!=";
        let texts = |nodes: &[Node]| -> Vec<Val> {
            let all = nodes.iter().map(|&n| Val::Text(string_value(self.doc, n)));
            all.collect()
        };
        match (a, b) {
            (Val::Nodes(_), Val::Bool(_)) | (Val::Bool(_), Val::Nodes(_)) if equal => {
                (self.truth(a) == self.truth(b)) == (op == "=")
            }
            (Val::Nodes(nodes), _) => texts(nodes).iter().any(|a| self.compare(op, a, b)),
            (_, Val::Nodes(nodes)) => texts(nodes).iter().any(|b| self.compare(op, a, b)),
            _ if equal => {
                let same = match (a, b) {
                    (Val::Bool(_), _) | (_, Val::Bool(_)) => self.truth(a) == self.truth(b),
                    (Val::Num(_), _) | (_, Val::Num(_)) => self.number(a) == self.number(b),
                    _ => self.text(a) == self.text(b),
                };
                same == (op == "=")
            }
            _ => {
                let (a, b) = (self.number(a), self.number(b));
                match op {
                    "<" => a < b,
                    "<=" => a <= b,
                    ">" => a > b,
                    _ => a >= b,
                }
            }
        }
    }

    fn call(&self, name: &str, args: &[Val], here: Here) -> Res<Val> {
        let count = |least: usize, most: usize| match (least..=most).contains(&args.len()) {
            true => Ok(()),
            false => Err(format!("{name}() has the wrong number of arguments")),
        };
        let nodes = |n: usize| match args.get(n) {
            None => Ok(vec![here.node]),
            Some(Val::Nodes(nodes)) => Ok(nodes.clone()),
            Some(_) => Err(format!("{name}() is for nodes")),
        };
        // An argument as text; without one, the node looked at.
        let text = |n: usize| match args.get(n) {
            Some(value) => self.text(value),
            None => string_value(self.doc, here.node),
        };
        let number = |n: usize| args.get(n).map_or(f64::NAN, |v| self.number(v));
        Ok(match name {
            "last" => {
                count(0, 0)?;
                Val::Num(here.of as f64)
            }
            "position" => {
                count(0, 0)?;
                Val::Num(here.at as f64)
            }
            "count" => {
                count(1, 1)?;
                Val::Num(nodes(0)?.len() as f64)
            }
            "sum" => {
                count(1, 1)?;
                let all = nodes(0)?;
                let all = all.iter().map(|&n| text_number(&string_value(self.doc, n)));
                Val::Num(all.sum())
            }
            "name" | "local-name" | "namespace-uri" => {
                count(0, 1)?;
                let first = nodes(0)?.first().copied();
                let (prefix, local) = first.map_or(("", ""), |n| self.names(n));
                Val::Text(match name {
                    "local-name" => local.to_string(),
                    "name" if !prefix.is_empty() => format!("{prefix}:{local}"),
                    "name" => local.to_string(),
                    _ => first.map(|n| self.namespace(n, prefix)).unwrap_or_default(),
                })
            }
            "string" => {
                count(0, 1)?;
                Val::Text(text(0))
            }
            "concat" => {
                count(2, usize::MAX)?;
                Val::Text(args.iter().map(|a| self.text(a)).collect())
            }
            "starts-with" => {
                count(2, 2)?;
                Val::Bool(text(0).starts_with(&text(1)))
            }
            "contains" => {
                count(2, 2)?;
                Val::Bool(text(0).contains(&text(1)))
            }
            "substring-before" | "substring-after" => {
                count(2, 2)?;
                let whole = text(0);
                let part = whole.split_once(&text(1));
                Val::Text(match (part, name) {
                    (None, _) => String::new(),
                    (Some((before, _)), "substring-before") => before.to_string(),
                    (Some((_, after)), _) => after.to_string(),
                })
            }
            "substring" => {
                count(2, 3)?;
                let from = round(number(1));
                let to = match args.len() {
                    3 => from + round(number(2)),
                    _ => f64::INFINITY,
                };
                let whole = text(0);
                let kept = whole.chars().enumerate().filter(|(i, _)| {
                    let at = (*i + 1) as f64;
                    at >= from && at < to
                });
                Val::Text(kept.map(|(_, c)| c).collect())
            }
            "string-length" => {
                count(0, 1)?;
                Val::Num(text(0).chars().count() as f64)
            }
            "normalize-space" => {
                count(0, 1)?;
                let whole = text(0);
                let words = whole.split([' ', '\t', '\n', '\r']);
                let words: Vec<&str> = words.filter(|w| !w.is_empty()).collect();
                Val::Text(words.join(" "))
            }
            "translate" => {
                count(3, 3)?;
                let (from, to): (Vec<char>, Vec<char>) =
                    (text(1).chars().collect(), text(2).chars().collect());
                let whole = text(0);
                let new = whole
                    .chars()
                    .filter_map(|c| match from.iter().position(|&f| f == c) {
                        Some(at) => to.get(at).copied(),
                        None => Some(c),
                    });
                Val::Text(new.collect())
            }
            "boolean" => {
                count(1, 1)?;
                Val::Bool(self.truth(&args[0]))
            }
            "not" => {
                count(1, 1)?;
                Val::Bool(!self.truth(&args[0]))
            }
            "true" | "false" => {
                count(0, 0)?;
                Val::Bool(name == "true")
            }
            "lang" => {
                count(1, 1)?;
                let wanted = text(0).to_lowercase();
                let around = std::iter::once(here.node).chain(self.above(here.node));
                let mut said = around.filter_map(|n| self.attribute(n, "xml", "lang"));
                let said = said.next().unwrap_or_default().to_lowercase();
                let rest = said.strip_prefix(&wanted);
                Val::Bool(rest.is_some_and(|r| r.is_empty() || r.starts_with('-')))
            }
            "number" => {
                count(0, 1)?;
                Val::Num(match args.first() {
                    Some(value) => self.number(value),
                    None => text_number(&text(0)),
                })
            }
            "floor" => {
                count(1, 1)?;
                Val::Num(number(0).floor())
            }
            "ceiling" => {
                count(1, 1)?;
                Val::Num(number(0).ceil())
            }
            "round" => {
                count(1, 1)?;
                Val::Num(round(number(0)))
            }
            _ => return Err(format!("there is no function {name}()")),
        })
    }

    fn attribute(&self, node: Node, prefix: &str, name: &str) -> Option<&str> {
        let Node::Tree(id) = node else { return None };
        let mut attrs = self.doc.attrs(id).iter();
        let found = attrs.find(|a| a.prefix == prefix && a.name == name);
        found.map(|a| a.value.as_str())
    }

    /// What a node's prefix stands for, by the nearest `xmlns`.
    fn namespace(&self, node: Node, prefix: &str) -> String {
        let (before, name) = match prefix {
            "" if matches!(node, Node::Attr(..)) => return String::new(),
            "" => ("", "xmlns"),
            "xml" => return "http://www.w3.org/XML/1998/namespace".into(),
            prefix => ("xmlns", prefix),
        };
        let around = std::iter::once(node).chain(self.above(node));
        let mut found = around.filter_map(|n| self.attribute(n, before, name));
        found.next().unwrap_or_default().to_string()
    }
}

/// A value that isn't nodes, as text.
pub fn plain(value: &Val) -> String {
    match value {
        Val::Nodes(_) => String::new(),
        Val::Num(n) => number_text(*n),
        Val::Text(t) => t.clone(),
        Val::Bool(b) => b.to_string(),
    }
}
