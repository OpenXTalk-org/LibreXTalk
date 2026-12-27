//! Document Type Definitions (XML-9): reading one, and checking a document
//! against it. Hand-written from the XML 1.0 specification's validity
//! rules; no third-party code. Nothing outside the text is ever fetched.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::doc::{is_name, Doc, Id, Kind};

/// How deep a DTD's parentheses and parameter entities may go.
const MAX_DEPTH: usize = 64;
/// What its parameter entities may add up to, in bytes.
const MAX_EXPANSION: usize = 1_000_000;
/// Only so many problems are told.
const MAX_PROBLEMS: usize = 100;

#[derive(Debug)]
enum What {
    Name(String),
    Seq(Vec<Particle>),
    Choice(Vec<Particle>),
}

/// `(a, b?)*`: what may be there, and how often (` `, `?`, `*`, or `+`).
#[derive(Debug)]
struct Particle {
    what: What,
    times: char,
}

#[derive(Debug)]
enum Model {
    Empty,
    Any,
    /// Text, and these elements in any order.
    Mixed(HashSet<String>),
    Children(Particle),
}

#[derive(Debug)]
struct AttDef {
    name: String,
    kind: String,
    /// What the value must be one of, if it lists them.
    choices: Vec<String>,
    required: bool,
    fixed: Option<String>,
}

#[derive(Debug, Default)]
pub struct Dtd {
    elements: HashMap<String, Model>,
    attrs: HashMap<String, Vec<AttDef>>,
    /// Parameter entities, `%name;`.
    entities: HashMap<String, String>,
    expanded: usize,
}

type Res<T> = Result<T, String>;

const SPACES: [char; 4] = [' ', '\t', '\n', '\r'];

/// A `<!DOCTYPE name [...]>` as its name and what is in the brackets.
pub fn of_doctype(text: &str) -> Option<(&str, &str)> {
    let rest = text.trim().strip_prefix("<!DOCTYPE")?.trim_start();
    let end = rest.find(|c| SPACES.contains(&c) || c == '[' || c == '>')?;
    let inside = match (rest.find('['), rest.rfind(']')) {
        (Some(from), Some(to)) if from < to => &rest[from + 1..to],
        _ => "",
    };
    Some((&rest[..end], inside))
}

impl Dtd {
    pub fn read(text: &str) -> Res<Dtd> {
        let mut dtd = Dtd::default();
        dtd.declarations(text, 0)?;
        Ok(dtd)
    }

    fn declarations(&mut self, text: &str, depth: usize) -> Res<()> {
        if depth > MAX_DEPTH {
            return Err("its entities use each other".into());
        }
        let mut rest = text.trim_start_matches(SPACES);
        while !rest.is_empty() {
            if let Some(after) = rest.strip_prefix("<!--") {
                rest = after.split_once("-->").ok_or("a comment isn't closed")?.1;
            } else if let Some(after) = rest.strip_prefix("<?") {
                rest = after
                    .split_once("?>")
                    .ok_or("an instruction isn't closed")?
                    .1;
            } else if let Some(after) = rest.strip_prefix('%') {
                let (name, after) = after.split_once(';').ok_or("a ; is missing")?;
                let inside = self.entity(name)?;
                self.declarations(&inside, depth + 1)?;
                rest = after;
            } else if let Some(after) = rest.strip_prefix("<!") {
                let end = end_of(after).ok_or("a declaration isn't closed")?;
                self.declaration(&after[..end])?;
                rest = &after[end + 1..];
            } else {
                let start: String = rest.chars().take(20).collect();
                return Err(format!("\"{start}\" isn't a declaration"));
            }
            rest = rest.trim_start_matches(SPACES);
        }
        Ok(())
    }

    fn entity(&mut self, name: &str) -> Res<String> {
        let text = self.entities.get(name).cloned();
        let text = text.ok_or(format!("the entity %{name}; has no text here"))?;
        self.expanded += text.len();
        match self.expanded > MAX_EXPANSION {
            true => Err("its entities stand for too much text".into()),
            false => Ok(text),
        }
    }

    /// With the text of every `%name;` in place.
    fn expand(&mut self, text: &str, depth: usize) -> Res<String> {
        if depth > MAX_DEPTH {
            return Err("its entities use each other".into());
        }
        let mut out = String::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('%') {
            out.push_str(before);
            match after.split_once(';').filter(|(name, _)| is_name(name)) {
                Some((name, after)) => {
                    let inside = self.entity(name)?;
                    out.push(' ');
                    out.push_str(&self.expand(&inside, depth + 1)?);
                    out.push(' ');
                    rest = after;
                }
                // `%` by itself.
                None => {
                    out.push('%');
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        Ok(out)
    }

    fn declaration(&mut self, text: &str) -> Res<()> {
        let (word, rest) = text.split_at(text.find(SPACES).unwrap_or(text.len()));
        let rest = rest.trim_start_matches(SPACES);
        match word {
            "ENTITY" => {
                // Only parameter entities count here: `% name "text"`.
                let Some(rest) = rest.strip_prefix('%') else {
                    return Ok(());
                };
                let mut words = Words(rest);
                let name = words.next().ok_or("an entity has no name")?;
                if let Some(text) = words.quoted() {
                    self.entities.entry(name).or_insert(text);
                }
                Ok(())
            }
            "ELEMENT" => {
                let rest = self.expand(rest, 0)?;
                let mut words = Words(&rest);
                let name = words.next().unwrap_or_default();
                if !is_name(&name) {
                    return Err(format!("\"{name}\" can't be an element's name"));
                }
                let model = model(words.0.trim_matches(SPACES))
                    .map_err(|e| format!("in the element {name}: {e}"))?;
                if self.elements.insert(name.clone(), model).is_some() {
                    return Err(format!("the element {name} is declared twice"));
                }
                Ok(())
            }
            "ATTLIST" => {
                let rest = self.expand(rest, 0)?;
                let mut words = Words(&rest);
                let element = words.next().ok_or("a list of attributes has no element")?;
                while let Some(name) = words.next() {
                    let def = attribute(name, &mut words)
                        .map_err(|e| format!("in the attributes of {element}: {e}"))?;
                    let all = self.attrs.entry(element.clone()).or_default();
                    // The first declaration of a name counts.
                    if !all.iter().any(|a| a.name == def.name) {
                        all.push(def);
                    }
                }
                Ok(())
            }
            "NOTATION" => Ok(()),
            _ => Err(format!("<!{word} isn't known")),
        }
    }

    /// What doesn't fit, a line for each. `root` is what the document's
    /// first element must be, if that is said.
    pub fn problems(&self, doc: &Doc, root: Option<&str>) -> Vec<String> {
        let mut found = Vec::new();
        let Some(top) = doc.root else {
            return vec!["the document has no elements".into()];
        };
        if let Some(name) = root.filter(|&n| n != doc.full_name(top)) {
            found.push(format!("the root is {}, not {name}", doc.full_name(top)));
        }
        let mut ids = HashSet::new();
        let mut uses = Vec::new();
        let mut waiting = vec![top];
        while let Some(id) = waiting.pop() {
            if found.len() >= MAX_PROBLEMS {
                break;
            }
            let children = doc.nodes[id].children.iter().rev().copied();
            waiting.extend(children.filter(|&c| doc.is_element(c)));
            self.content(doc, id, &mut found);
            self.attributes(doc, id, &mut found, &mut ids, &mut uses);
        }
        for (element, name) in uses {
            if !ids.contains(&name) {
                found.push(format!("{element}: nothing has the ID \"{name}\""));
            }
        }
        found.truncate(MAX_PROBLEMS);
        found
    }

    fn content(&self, doc: &Doc, id: Id, found: &mut Vec<String>) {
        let name = doc.full_name(id);
        let children = &doc.nodes[id].children;
        let elements = children.iter().filter(|&&c| doc.is_element(c));
        let elements: Vec<String> = elements.map(|&c| doc.full_name(c)).collect();
        let has_text = children.iter().any(|&c| match &doc.nodes[c].kind {
            Kind::Text(t) => !t.trim_matches(SPACES).is_empty(),
            Kind::CData(_) | Kind::Entity { .. } => true,
            _ => false,
        });
        match self.elements.get(&name) {
            None => found.push(format!("{name}: the element isn't declared")),
            Some(Model::Any) => {}
            Some(Model::Empty) => {
                if has_text || !elements.is_empty() {
                    found.push(format!("{name}: it must be empty"));
                }
            }
            Some(Model::Mixed(allowed)) => {
                for other in elements.iter().filter(|e| !allowed.contains(*e)) {
                    found.push(format!("{name}: {other} can't be in it"));
                }
            }
            Some(Model::Children(model)) => {
                if has_text {
                    found.push(format!("{name}: text can't be in it"));
                }
                let ends = model.ends(&elements, &BTreeSet::from([0]));
                if !ends.contains(&elements.len()) {
                    let has = match elements.is_empty() {
                        true => "nothing".to_string(),
                        false => elements.join(", "),
                    };
                    let has: String = has.chars().take(200).collect();
                    found.push(format!("{name}: it has {has}, but must have {model}"));
                }
            }
        }
    }

    fn attributes(
        &self,
        doc: &Doc,
        id: Id,
        found: &mut Vec<String>,
        ids: &mut HashSet<String>,
        uses: &mut Vec<(String, String)>,
    ) {
        let element = doc.full_name(id);
        let defs = self.attrs.get(&element).map_or(&[][..], |d| d);
        let written = |a: &crate::doc::Attr| match a.prefix.is_empty() {
            true => a.name.clone(),
            false => format!("{}:{}", a.prefix, a.name),
        };
        let attrs: Vec<(String, &str)> = doc
            .attrs(id)
            .iter()
            .map(|a| (written(a), a.value.as_str()))
            .collect();
        for def in defs.iter().filter(|d| d.required) {
            if !attrs.iter().any(|(n, _)| *n == def.name) {
                found.push(format!("{element}: the attribute {} is missing", def.name));
            }
        }
        for (name, value) in attrs {
            let Some(def) = defs.iter().find(|d| d.name == name) else {
                found.push(format!("{element}: the attribute {name} isn't declared"));
                continue;
            };
            let words: Vec<&str> = value.split(SPACES).filter(|w| !w.is_empty()).collect();
            let one = words.len() == 1;
            let token = |w: &&str| w.chars().all(|c| is_name(&format!("a{c}")));
            let fits = match def.kind.as_str() {
                "ID" => {
                    if one && !ids.insert(words[0].to_string()) {
                        found.push(format!("{element}: the ID \"{value}\" is used twice"));
                    }
                    one && is_name(words[0])
                }
                "IDREF" | "IDREFS" => {
                    uses.extend(words.iter().map(|w| (element.clone(), w.to_string())));
                    (one || def.kind == "IDREFS") && !words.is_empty()
                }
                "ENTITY" | "NMTOKEN" => one && token(&words[0]),
                "ENTITIES" | "NMTOKENS" => !words.is_empty() && words.iter().all(token),
                "CDATA" => true,
                _ => def.choices.iter().any(|c| c == value.trim_matches(SPACES)),
            };
            if !fits {
                let kind = match def.choices.is_empty() {
                    true => def.kind.clone(),
                    false => format!("one of {}", def.choices.join(", ")),
                };
                found.push(format!("{element}: {name} is \"{value}\", not {kind}"));
            }
            if let Some(fixed) = def.fixed.as_ref().filter(|f| *f != value) {
                found.push(format!("{element}: {name} must be \"{fixed}\""));
            }
        }
    }
}

/// Where a declaration's `>` is, passing over quotes.
fn end_of(text: &str) -> Option<usize> {
    let mut quote = None;
    for (at, c) in text.char_indices() {
        match (quote, c) {
            (Some(q), c) if q == c => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(at),
            _ => {}
        }
    }
    None
}

/// A declaration's words, one after the other.
struct Words<'a>(&'a str);

impl Words<'_> {
    fn next(&mut self) -> Option<String> {
        let rest = self.0.trim_start_matches(SPACES);
        let end = rest.find(|c| SPACES.contains(&c) || c == '(' || c == '"' || c == '\'');
        // A ( or a quote begins a word of its own, for the calls below.
        let end = end.unwrap_or(rest.len());
        self.0 = &rest[end..];
        (end > 0).then(|| rest[..end].to_string())
    }

    fn quoted(&mut self) -> Option<String> {
        let rest = self.0.trim_start_matches(SPACES);
        let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let (text, after) = rest[1..].split_once(quote)?;
        self.0 = after;
        Some(text.to_string())
    }

    /// `(a | b)`
    fn choices(&mut self) -> Option<Vec<String>> {
        let rest = self.0.trim_start_matches(SPACES).strip_prefix('(')?;
        let (inside, after) = rest.split_once(')')?;
        self.0 = after;
        let all = inside
            .split('|')
            .map(|c| c.trim_matches(SPACES).to_string());
        Some(all.collect())
    }
}

fn attribute(name: String, words: &mut Words) -> Res<AttDef> {
    const KINDS: &[&str] = &[
        "CDATA", "ID", "IDREF", "IDREFS", "ENTITY", "ENTITIES", "NMTOKEN", "NMTOKENS",
    ];
    if !is_name(&name) {
        return Err(format!("\"{name}\" can't be a name"));
    }
    let (kind, choices) = match words.choices() {
        Some(choices) => (String::new(), choices),
        None => match words.next() {
            Some(kind) if kind == "NOTATION" => {
                let choices = words.choices().ok_or("NOTATION has no list")?;
                (kind, choices)
            }
            Some(kind) if KINDS.contains(&kind.as_str()) => (kind, Vec::new()),
            other => {
                let other = other.unwrap_or_default();
                return Err(format!("{name} is of the unknown kind \"{other}\""));
            }
        },
    };
    let mut def = AttDef {
        name,
        kind,
        choices,
        required: false,
        fixed: None,
    };
    if words.quoted().is_some() {
        return Ok(def); // Its value when it isn't written.
    }
    match words.next().as_deref() {
        Some("#REQUIRED") => def.required = true,
        Some("#IMPLIED") => {}
        Some("#FIXED") => def.fixed = Some(words.quoted().ok_or("#FIXED has no value")?),
        _ => return Err(format!("{} doesn't say what its default is", def.name)),
    }
    Ok(def)
}

fn model(text: &str) -> Res<Model> {
    match text {
        "EMPTY" => return Ok(Model::Empty),
        "ANY" => return Ok(Model::Any),
        _ => {}
    }
    let inside = text.strip_prefix('(').map(|t| t.trim_start_matches(SPACES));
    if let Some(rest) = inside.and_then(|t| t.strip_prefix("#PCDATA")) {
        let (names, after) = rest.split_once(')').ok_or("a ) is missing")?;
        let names = names.split('|').map(|n| n.trim_matches(SPACES));
        let names: HashSet<String> = names.filter(|n| !n.is_empty()).map(Into::into).collect();
        return match (after, names.is_empty()) {
            ("*", _) | ("", true) => Ok(Model::Mixed(names)),
            _ => Err("text among elements must end with )*".into()),
        };
    }
    if !text.starts_with('(') {
        return Err(format!("\"{text}\" isn't what an element can have"));
    }
    let mut rest = text;
    let particle = particle(&mut rest, 0)?;
    match rest.trim_matches(SPACES).is_empty() {
        true => Ok(Model::Children(particle)),
        false => Err(format!("\"{rest}\" isn't expected")),
    }
}

fn particle(rest: &mut &str, depth: usize) -> Res<Particle> {
    if depth > MAX_DEPTH {
        return Err("its parentheses are nested too deeply".into());
    }
    *rest = rest.trim_start_matches(SPACES);
    let what = if let Some(inside) = rest.strip_prefix('(') {
        *rest = inside;
        let mut all = vec![particle(rest, depth + 1)?];
        let mut between = None;
        loop {
            *rest = rest.trim_start_matches(SPACES);
            let next = rest.chars().next().ok_or("a ) is missing")?;
            *rest = &rest[next.len_utf8()..];
            match next {
                ')' => break,
                ',' | '|' if between.is_none_or(|b| b == next) => {
                    between = Some(next);
                    all.push(particle(rest, depth + 1)?);
                }
                _ => return Err(format!("\"{next}\" isn't expected")),
            }
        }
        match between {
            Some('|') => What::Choice(all),
            _ => What::Seq(all),
        }
    } else {
        let end = rest.find(|c| SPACES.contains(&c) || "()|,?*+".contains(c));
        let (name, after) = rest.split_at(end.unwrap_or(rest.len()));
        if !is_name(name) {
            return Err(format!("\"{name}\" can't be a name"));
        }
        *rest = after;
        What::Name(name.to_string())
    };
    let times = rest.chars().next().filter(|c| matches!(c, '?' | '*' | '+'));
    if times.is_some() {
        *rest = &rest[1..];
    }
    let times = times.unwrap_or(' ');
    Ok(Particle { what, times })
}

impl Particle {
    /// Where it can end in a list of names, begun at any of `starts`. All
    /// the ways are followed at once, so no model takes long to try.
    fn ends(&self, names: &[String], starts: &BTreeSet<usize>) -> BTreeSet<usize> {
        let once = |starts: &BTreeSet<usize>| -> BTreeSet<usize> {
            match &self.what {
                What::Name(name) => {
                    let here = starts.iter().filter(|&&at| names.get(at) == Some(name));
                    here.map(|at| at + 1).collect()
                }
                What::Seq(all) => all
                    .iter()
                    .fold(starts.clone(), |at, part| part.ends(names, &at)),
                What::Choice(all) => all.iter().flat_map(|p| p.ends(names, starts)).collect(),
            }
        };
        let mut ends = match self.times {
            '?' | '*' => starts.clone(),
            _ => BTreeSet::new(),
        };
        let mut new = once(starts);
        if matches!(self.times, '*' | '+') {
            // Again from every place not begun at before.
            loop {
                new.retain(|at| !ends.contains(at));
                if new.is_empty() {
                    break;
                }
                ends.extend(&new);
                new = once(&new);
            }
        } else {
            ends.extend(new);
        }
        ends
    }
}

/// As a DTD writes it.
impl std::fmt::Display for Particle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let list = |all: &[Particle], between: &str| {
            let all: Vec<String> = all.iter().map(Particle::to_string).collect();
            format!("({})", all.join(between))
        };
        match &self.what {
            What::Name(name) => f.write_str(name)?,
            What::Seq(all) => f.write_str(&list(all, ", "))?,
            What::Choice(all) => f.write_str(&list(all, " | "))?,
        }
        match self.times {
            ' ' => Ok(()),
            times => write!(f, "{times}"),
        }
    }
}
