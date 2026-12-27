//! An XML document in memory: its nodes, how it is read, and how it is
//! written (XML-1 to XML-4). Hand-written from the published XML 1.0
//! specification; no third-party code.
//!
//! The nodes are in one list and name each other by their place in it, so
//! a tree with parents needs no shared pointers. A deleted node only leaves
//! its parent's list of children.

use std::collections::HashMap;

/// A node's place in `Doc::nodes`.
pub type Id = usize;

/// Deeper nesting than this is refused, so a hostile document can't
/// exhaust the stack.
const MAX_DEPTH: usize = 256;
/// What all the uses of a document's own entities may add up to, in bytes:
/// small documents can otherwise stand for gigabytes (XML-4).
const MAX_EXPANSION: usize = 10_000_000;

#[derive(Debug, Clone, PartialEq)]
pub struct Attr {
    /// `n` of `n:y`, or empty.
    pub prefix: String,
    pub name: String,
    pub value: String,
}

impl Attr {
    /// `xmlns="..."` and `xmlns:n="..."` say what prefixes mean.
    pub fn is_namespace(&self) -> bool {
        self.prefix == "xmlns" || (self.prefix.is_empty() && self.name == "xmlns")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Element {
        prefix: String,
        name: String,
        attrs: Vec<Attr>,
    },
    Text(String),
    CData(String),
    /// A use of one of the document's own entities: written as `&name;`
    /// again, and read as its text.
    Entity {
        name: String,
        text: String,
    },
    Comment(String),
    /// `<?target data?>`, with everything between the marks.
    Instruction(String),
}

#[derive(Debug, Clone)]
pub struct Node {
    pub kind: Kind,
    pub parent: Option<Id>,
    pub children: Vec<Id>,
}

#[derive(Debug, Clone, Default)]
pub struct Doc {
    pub nodes: Vec<Node>,
    /// None once the root has been deleted.
    pub root: Option<Id>,
    /// The encoding its first line names, or empty. With none, letters
    /// outside ASCII are written as `&#xE9;`, which any reader knows.
    encoding: String,
    standalone: String,
    /// Comments, instructions, and the DOCTYPE before the root, as written.
    pub before: Vec<String>,
    after: Vec<String>,
}

fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

fn name_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == ':' || (!c.is_ascii() && !c.is_control())
}

fn name_char(c: char) -> bool {
    name_start(c) || c.is_ascii_digit() || c == '-' || c == '.' || c == '\u{B7}'
}

/// Can this be the name of an element or an attribute?
pub fn is_name(name: &str) -> bool {
    name.starts_with(name_start) && name.chars().all(name_char)
}

/// `n:d` as `n` and `d`.
pub fn split_name(name: &str) -> (String, String) {
    match name.split_once(':') {
        Some((prefix, local)) if !prefix.is_empty() && !local.is_empty() => {
            (prefix.to_string(), local.to_string())
        }
        _ => (String::new(), name.to_string()),
    }
}

// ----- reading -------------------------------------------------------------

struct Reader<'a> {
    text: &'a str,
    at: usize,
    /// Go on past what isn't well-formed XML (XML-3).
    lenient: bool,
    entities: HashMap<String, String>,
    expanded: usize,
    doc: Doc,
}

type Read<T> = Result<T, String>;

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn take(&mut self, start: &str) -> bool {
        let here = self.rest().starts_with(start);
        if here {
            self.at += start.len();
        }
        here
    }

    fn spaces(&mut self) -> bool {
        let rest = self.rest();
        let after = rest.trim_start_matches(is_space);
        self.at += rest.len() - after.len();
        rest.len() != after.len()
    }

    /// Everything up to `end`, which is passed too.
    fn up_to(&mut self, end: &str, what: &str) -> Read<&'a str> {
        let rest = self.rest();
        match rest.find(end) {
            Some(n) => {
                self.at += n + end.len();
                Ok(&rest[..n])
            }
            None if self.lenient => {
                self.at = self.text.len();
                Ok(rest)
            }
            None => Err(format!("{what} is not closed, line {}", self.line())),
        }
    }

    fn line(&self) -> usize {
        self.text[..self.at].matches('\n').count() + 1
    }

    fn name(&mut self) -> Option<&'a str> {
        let rest = self.rest();
        if !rest.starts_with(name_start) {
            return None;
        }
        let end = rest.find(|c| !name_char(c)).unwrap_or(rest.len());
        self.at += end;
        Some(&rest[..end])
    }

    /// At `&`: what it stands for, and its name if it is one of the
    /// document's own entities. `None` for one that is dropped.
    fn reference(&mut self) -> Read<Option<(String, Option<String>)>> {
        let line = self.line();
        self.at += 1;
        if self.take("#") {
            let hex = self.take("x");
            let rest = self.rest();
            let end = rest
                .find(|c: char| !c.is_ascii_alphanumeric())
                .unwrap_or(rest.len());
            self.at += end;
            let closed = self.take(";");
            let code = u32::from_str_radix(&rest[..end], if hex { 16 } else { 10 });
            let c = code.ok().and_then(char::from_u32).filter(|&c| {
                // The control characters XML has no place for.
                c >= ' ' || is_space(c)
            });
            return match c {
                Some(c) if closed || self.lenient => Ok(Some((c.to_string(), None))),
                _ if self.lenient => Ok(None),
                _ => Err(format!("a character reference that isn't one, line {line}")),
            };
        }
        let Some(name) = self.name() else {
            // A lone `&`.
            return match self.lenient {
                true => Ok(None),
                false => Err(format!("an & by itself, line {line}: write &amp;")),
            };
        };
        if !self.take(";") && !self.lenient {
            return Err(format!("EntityRef: expecting ';', line {line}"));
        }
        if let Some(text) = standard_entity(name) {
            return Ok(Some((text.to_string(), None)));
        }
        if self.entities.contains_key(name) {
            let text = self.expand(name, 0)?;
            return Ok(Some((text, Some(name.to_string()))));
        }
        match self.lenient {
            true => Ok(None),
            false => Err(format!("Entity '{name}' not defined")),
        }
    }

    /// The text of one of the document's own entities, with those it uses.
    fn expand(&mut self, name: &str, depth: usize) -> Read<String> {
        let too_much = || Err("the document's entities stand for too much text".to_string());
        if depth > 20 {
            return too_much();
        }
        let Some(value) = self.entities.get(name).cloned() else {
            return Err(format!("Entity '{name}' not defined"));
        };
        let mut out = String::new();
        let mut rest = value.as_str();
        while let Some(at) = rest.find('&') {
            out.push_str(&rest[..at]);
            let after = &rest[at + 1..];
            let Some(end) = after.find(';') else {
                return Err(format!("Entity '{name}' has an & by itself"));
            };
            let used = &after[..end];
            if let Some(code) = used.strip_prefix('#') {
                let code = match code.strip_prefix('x') {
                    Some(hex) => u32::from_str_radix(hex, 16),
                    None => code.parse(),
                };
                out.extend(code.ok().and_then(char::from_u32));
            } else if let Some(text) = standard_entity(used) {
                out.push_str(text);
            } else {
                out.push_str(&self.expand(used, depth + 1)?);
            }
            rest = &after[end + 1..];
        }
        out.push_str(rest);
        self.expanded += out.len();
        if self.expanded > MAX_EXPANSION {
            return too_much();
        }
        Ok(out)
    }

    fn add(&mut self, parent: Option<Id>, kind: Kind) -> Id {
        self.doc.new_node(parent, kind)
    }

    /// `<!DOCTYPE ...>`: kept as it is written. Only the entities it
    /// declares with their text are read; nothing outside the document is
    /// ever fetched (XML-4).
    fn doctype(&mut self) -> Read<()> {
        let start = self.at;
        self.at += "<!DOCTYPE".len();
        let mut inside = false;
        loop {
            if self.take("<!--") {
                self.up_to("-->", "a comment")?;
            } else if self.take("<!ENTITY") {
                self.spaces();
                let name = self.name();
                self.spaces();
                // `% name` and `SYSTEM "..."` have no name or no text here.
                let quote = self.peek().filter(|c| matches!(c, '"' | '\''));
                if let (Some(name), Some(q)) = (name, quote) {
                    self.at += 1;
                    let value = self.up_to(&q.to_string(), "an entity")?;
                    // The first declaration of a name counts.
                    self.entities
                        .entry(name.to_string())
                        .or_insert_with(|| value.to_string());
                }
            }
            match self.peek() {
                Some(q @ ('"' | '\'')) => {
                    self.at += 1;
                    self.up_to(&q.to_string(), "the DOCTYPE")?;
                }
                Some('[') => {
                    inside = true;
                    self.at += 1;
                }
                Some(']') => {
                    inside = false;
                    self.at += 1;
                }
                Some('>') if !inside => {
                    self.at += 1;
                    let whole = self.text[start..self.at].to_string();
                    self.doc.before.push(whole);
                    return Ok(());
                }
                Some(c) => {
                    // A comment or an entity is looked for again above.
                    if !self.rest().starts_with("<!--") && !self.rest().starts_with("<!ENTITY") {
                        self.at += c.len_utf8();
                    }
                }
                None => return Err("the DOCTYPE is not closed".into()),
            }
        }
    }

    /// Comments, instructions, and spaces outside the root.
    fn around(&mut self, before: bool) -> Read<()> {
        loop {
            self.spaces();
            let start = self.at;
            if self.take("<!--") {
                self.up_to("-->", "a comment")?;
            } else if self.take("<?") {
                self.up_to("?>", "an instruction")?;
            } else if before && self.rest().starts_with("<!DOCTYPE") {
                self.doctype()?;
                continue;
            } else {
                return Ok(());
            }
            let whole = self.text[start..self.at].to_string();
            match before {
                true => self.doc.before.push(whole),
                false => self.doc.after.push(whole),
            }
        }
    }

    /// `<?xml version="1.0" encoding="UTF-8"?>`
    fn declaration(&mut self) -> Read<()> {
        self.take("\u{FEFF}");
        let rest = self.rest();
        if !rest.starts_with("<?xml") || !rest[5..].starts_with(is_space) {
            return Ok(());
        }
        self.at += 5;
        let inside = self.up_to("?>", "the first line")?;
        self.doc.encoding = declared(inside, "encoding").unwrap_or_default();
        self.doc.standalone = declared(inside, "standalone").unwrap_or_default();
        Ok(())
    }

    /// After `<`: a start tag, and whether it is already closed (`/>`).
    fn start_tag(&mut self, parent: Option<Id>) -> Read<(Id, bool)> {
        let line = self.line();
        let Some(name) = self.name() else {
            return Err(format!("a < that starts no tag, line {line}: write &lt;"));
        };
        let mut attrs: Vec<Attr> = Vec::new();
        let unfinished = || Err(format!("Couldn't find end of Start Tag {name} line {line}"));
        let closed = loop {
            let spaced = self.spaces();
            if self.take("/>") {
                break true;
            }
            if self.take(">") {
                break false;
            }
            let found = match self.name() {
                Some(found) if spaced || self.lenient => found,
                _ if self.lenient => match self.peek() {
                    // Past what can't be read, one character at a time.
                    Some(c) if c != '<' => {
                        self.at += c.len_utf8();
                        continue;
                    }
                    _ => break false,
                },
                _ => return unfinished(),
            };
            self.spaces();
            let value = if self.take("=") {
                self.spaces();
                self.attribute_value()?
            } else {
                None
            };
            let value = match value {
                Some(value) => value,
                None if self.lenient => String::new(),
                None => return unfinished(),
            };
            let (prefix, local) = split_name(found);
            if attrs.iter().any(|a| a.prefix == prefix && a.name == local) {
                match self.lenient {
                    true => continue,
                    false => return Err(format!("Attribute {found} redefined")),
                }
            }
            attrs.push(Attr {
                prefix,
                name: local,
                value,
            });
        };
        let (prefix, local) = split_name(name);
        let id = self.add(
            parent,
            Kind::Element {
                prefix,
                name: local,
                attrs,
            },
        );
        Ok((id, closed))
    }

    fn attribute_value(&mut self) -> Read<Option<String>> {
        let Some(q @ ('"' | '\'')) = self.peek() else {
            if !self.lenient {
                return Ok(None);
            }
            // `x=1`, without quotes.
            let rest = self.rest();
            let end = rest
                .find(|c: char| is_space(c) || matches!(c, '>' | '<' | '/'))
                .unwrap_or(rest.len());
            self.at += end;
            return Ok(Some(rest[..end].to_string()));
        };
        self.at += 1;
        let mut value = String::new();
        loop {
            match self.peek() {
                Some(c) if c == q => {
                    self.at += 1;
                    return Ok(Some(value));
                }
                Some('&') => value.extend(self.reference()?.map(|(text, _)| text)),
                Some('<') if !self.lenient => {
                    return Err(format!(
                        "a < in an attribute, line {}: write &lt;",
                        self.line()
                    ))
                }
                // The specification reads these as spaces.
                Some(c) => {
                    value.push(if is_space(c) { ' ' } else { c });
                    self.at += c.len_utf8();
                }
                None => return Ok(None),
            }
        }
    }

    /// The root and everything in it.
    fn content(&mut self) -> Read<()> {
        // The elements not closed yet, each with whether it has had text
        // that isn't only spaces (XML-2), and the line it began on.
        struct Open {
            id: Id,
            texts: bool,
            line: usize,
        }
        let line = self.line();
        self.at += 1;
        let (root, closed) = self.start_tag(None)?;
        self.doc.root = Some(root);
        let mut open = Vec::new();
        if !closed {
            open.push(Open {
                id: root,
                texts: self.doc.keeps_space(root),
                line,
            });
        }
        while let Some(top) = open.last_mut() {
            let id = top.id;
            let line = self.line();
            let Some(c) = self.peek() else {
                if self.lenient {
                    return Ok(());
                }
                let name = self.doc.full_name(id);
                return Err(format!(
                    "Premature end of data in tag {name} line {}",
                    top.line
                ));
            };
            if self.take("</") {
                let name = self.name().unwrap_or_default();
                self.spaces();
                let ended = self.take(">");
                if self.doc.full_name(id) == name && (ended || self.lenient) {
                    open.pop();
                } else if !self.lenient {
                    let was = self.doc.full_name(id);
                    let began = top.line;
                    return Err(format!(
                        "Opening and ending tag mismatch: {was} line {began} and {name}"
                    ));
                } else if let Some(n) = open.iter().rposition(|o| self.doc.full_name(o.id) == name)
                {
                    // It closes what was left open inside it too.
                    open.truncate(n);
                }
            } else if self.take("<!--") {
                let text = self.up_to("-->", "a comment")?.to_string();
                self.add(Some(id), Kind::Comment(text));
            } else if self.take("<![CDATA[") {
                let text = self.up_to("]]>", "a CDATA section")?.to_string();
                top.texts = true;
                self.add(Some(id), Kind::CData(text));
            } else if self.take("<?") {
                let text = self.up_to("?>", "an instruction")?.to_string();
                self.add(Some(id), Kind::Instruction(text));
            } else if c == '<' && (!self.lenient || self.rest()[1..].starts_with(name_start)) {
                self.at += 1;
                if open.len() >= MAX_DEPTH {
                    return Err(format!("more than {MAX_DEPTH} elements inside each other"));
                }
                let (child, closed) = self.start_tag(Some(id))?;
                if !closed {
                    open.push(Open {
                        id: child,
                        texts: self.doc.keeps_space(child),
                        line,
                    });
                }
            } else {
                let mut text = String::new();
                loop {
                    match self.peek() {
                        Some('&') => match self.reference()? {
                            Some((used, None)) => {
                                top.texts = true;
                                text.push_str(&used);
                            }
                            Some((used, Some(name))) => {
                                top.texts = true;
                                if !text.is_empty() {
                                    self.doc.new_node(Some(id), Kind::Text(text));
                                    text = String::new();
                                }
                                self.doc
                                    .new_node(Some(id), Kind::Entity { name, text: used });
                            }
                            None => {}
                        },
                        // A `<` that starts nothing, when that is let pass.
                        Some('<') if !text.is_empty() || self.rest()[1..].starts_with(is_mark) => {
                            break
                        }
                        Some(c) => {
                            text.push(c);
                            self.at += c.len_utf8();
                        }
                        None => break,
                    }
                }
                // XML-2: spaces between elements only lay the document out;
                // beside text, or alone in an element, they mean something.
                let blank = text.chars().all(is_space);
                let alone = self.doc.nodes[id].children.is_empty() && self.rest().starts_with("</");
                if !blank {
                    top.texts = true;
                }
                if !text.is_empty() && (!blank || top.texts || alone) {
                    self.add(Some(id), Kind::Text(text));
                }
            }
        }
        Ok(())
    }
}

/// What can follow a `<` that begins something.
fn is_mark(c: char) -> bool {
    name_start(c) || matches!(c, '/' | '!' | '?')
}

fn standard_entity(name: &str) -> Option<&'static str> {
    Some(match name {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        _ => return None,
    })
}

/// The value of `name="value"` in an XML declaration.
fn declared(inside: &str, name: &str) -> Option<String> {
    let after = &inside[inside.find(name)? + name.len()..];
    let after = after.trim_start().strip_prefix('=')?.trim_start();
    let quote = after.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let value = &after[1..];
    Some(value[..value.find(quote)?].to_string())
}

/// The encoding a document's bytes say they are in, lowercase, or empty.
pub fn declared_encoding(bytes: &[u8]) -> String {
    let start = &bytes[..bytes.len().min(200)];
    let text: String = start.iter().map(|&b| char::from(b)).collect();
    if !text.starts_with("<?xml") {
        return String::new();
    }
    let end = text.find("?>").unwrap_or(text.len());
    declared(&text[..end], "encoding")
        .unwrap_or_default()
        .to_lowercase()
}

impl Doc {
    /// Read a document (XML-1). With `lenient`, what isn't well-formed is
    /// passed over where it can be (XML-3).
    pub fn read(text: &str, lenient: bool) -> Result<Doc, String> {
        // Every kind of line end reads as one line feed, as specified.
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let mut r = Reader {
            text: &text,
            at: 0,
            lenient,
            entities: HashMap::new(),
            expanded: 0,
            doc: Doc::default(),
        };
        if text.trim_matches(is_space).is_empty() {
            return Err("Document is empty".into());
        }
        r.declaration()?;
        r.around(true)?;
        if r.peek() != Some('<') {
            return Err("Start tag expected, '<' not found".into());
        }
        r.content()?;
        r.around(false)?;
        if r.at < text.len() && !lenient {
            return Err("Extra content at the end of the document".into());
        }
        Ok(r.doc)
    }

    /// A new node, the last child of `parent` if it has one.
    pub fn new_node(&mut self, parent: Option<Id>, kind: Kind) -> Id {
        let id = self.nodes.len();
        self.nodes.push(Node {
            kind,
            parent,
            children: Vec::new(),
        });
        if let Some(parent) = parent {
            self.nodes[parent].children.push(id);
        }
        id
    }

    /// `xml:space="preserve"`: every space in the element counts.
    fn keeps_space(&self, id: Id) -> bool {
        self.attrs(id)
            .iter()
            .any(|a| a.prefix == "xml" && a.name == "space" && a.value == "preserve")
    }

    pub fn attrs(&self, id: Id) -> &[Attr] {
        match &self.nodes[id].kind {
            Kind::Element { attrs, .. } => attrs,
            _ => &[],
        }
    }

    pub fn is_element(&self, id: Id) -> bool {
        matches!(self.nodes[id].kind, Kind::Element { .. })
    }

    /// The name with its prefix, as written; empty for what has none.
    pub fn full_name(&self, id: Id) -> String {
        match &self.nodes[id].kind {
            Kind::Element { prefix, name, .. } if prefix.is_empty() => name.clone(),
            Kind::Element { prefix, name, .. } => format!("{prefix}:{name}"),
            _ => String::new(),
        }
    }

    // ----- changing --------------------------------------------------------

    /// Take a node out of its parent, or the root out of the document.
    pub fn detach(&mut self, id: Id) {
        match self.nodes[id].parent.take() {
            Some(parent) => self.nodes[parent].children.retain(|&c| c != id),
            None if self.root == Some(id) => self.root = None,
            None => {}
        }
    }

    /// Put a detached node into `parent`, before its child number `at`.
    pub fn attach(&mut self, id: Id, parent: Id, at: usize) {
        self.nodes[id].parent = Some(parent);
        let children = &mut self.nodes[parent].children;
        children.insert(at.min(children.len()), id);
    }

    /// A copy of a node of `from` (or of this document, with `None`), with
    /// everything in it, in no parent yet.
    pub fn copy(&mut self, from: Option<&Doc>, id: Id) -> Id {
        let node = from.map_or(&self.nodes[id], |d| &d.nodes[id]).clone();
        let new = self.new_node(None, node.kind);
        for child in node.children {
            let child = self.copy(from, child);
            self.nodes[child].parent = Some(new);
            self.nodes[new].children.push(child);
        }
        new
    }

    /// How many elements a node is inside of.
    pub fn depth(&self, id: Id) -> usize {
        std::iter::successors(self.nodes[id].parent, |&p| self.nodes[p].parent).count()
    }

    // ----- writing ---------------------------------------------------------

    /// The whole document, or one node of it (XML-5).
    pub fn write(&self, from: Option<Id>, pretty: bool) -> String {
        let mut out = String::new();
        if let Some(id) = from {
            self.write_node(id, pretty, 0, &mut out);
            return out;
        }
        out.push_str("<?xml version=\"1.0\"");
        // Always written as UTF-8, whatever it was read from.
        if !self.encoding.is_empty() {
            out.push_str(" encoding=\"UTF-8\"");
        }
        if !self.standalone.is_empty() {
            out.push_str(&format!(" standalone=\"{}\"", self.standalone));
        }
        out.push_str("?>\n");
        for line in &self.before {
            out.push_str(line);
            out.push('\n');
        }
        if let Some(root) = self.root {
            self.write_node(root, pretty, 0, &mut out);
            out.push('\n');
        }
        for line in &self.after {
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    /// `text` with what would be markup escaped.
    fn escaped(&self, text: &str, attribute: bool, out: &mut String) {
        let utf8 = !self.encoding.is_empty();
        for c in text.chars() {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' if attribute => out.push_str("&quot;"),
                '\n' | '\t' if attribute => out.push_str(&format!("&#{};", c as u32)),
                '\r' => out.push_str("&#13;"),
                c if !c.is_ascii() && !utf8 => out.push_str(&format!("&#x{:X};", c as u32)),
                c => out.push(c),
            }
        }
    }

    fn write_node(&self, id: Id, pretty: bool, depth: usize, out: &mut String) {
        let node = &self.nodes[id];
        match &node.kind {
            Kind::Text(text) => self.escaped(text, false, out),
            Kind::CData(text) => {
                // `]]>` can't be in one section: it is split over two.
                let text = text.replace("]]>", "]]]]><![CDATA[>");
                out.push_str(&format!("<![CDATA[{text}]]>"));
            }
            Kind::Entity { name, .. } => out.push_str(&format!("&{name};")),
            Kind::Comment(text) => out.push_str(&format!("<!--{text}-->")),
            Kind::Instruction(text) => out.push_str(&format!("<?{text}?>")),
            Kind::Element { attrs, .. } => {
                let name = self.full_name(id);
                out.push('<');
                out.push_str(&name);
                for a in attrs {
                    out.push(' ');
                    if !a.prefix.is_empty() {
                        out.push_str(&a.prefix);
                        out.push(':');
                    }
                    out.push_str(&a.name);
                    out.push_str("=\"");
                    self.escaped(&a.value, true, out);
                    out.push('"');
                }
                if node.children.is_empty() {
                    out.push_str("/>");
                    return;
                }
                out.push('>');
                // Beside text, a line break would become part of it.
                let texts = node.children.iter().any(|&c| {
                    matches!(
                        self.nodes[c].kind,
                        Kind::Text(_) | Kind::CData(_) | Kind::Entity { .. }
                    )
                });
                let pretty = pretty && !texts;
                for &child in &node.children {
                    if pretty {
                        out.push('\n');
                        out.push_str(&"  ".repeat(depth + 1));
                    }
                    self.write_node(child, pretty, depth + 1, out);
                }
                if pretty {
                    out.push('\n');
                    out.push_str(&"  ".repeat(depth));
                }
                out.push_str(&format!("</{name}>"));
            }
        }
    }
}
