//! XML documents for libreXTalk (CLAUDE.md 5.20, rules XML-1 to XML-10): the
//! `revXML...` functions and commands of LiveCode and OpenXTalk, as native
//! functions of the standard library (LIB-6), so scripts written for them
//! run unchanged. Matched from OpenXTalk's Dictionary and from what
//! OXT-Beyond 9.7.1 did (2026-12-26), never from any engine's source.
//!
//! A script names a document (a "tree") by a number and a node by its path,
//! as `/list/item[2]`. Errors come back as text that begins with `xmlerr`.
//! A program that leaves this crate out has none of these.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use xt_core::{Array, Interpreter, Value, XtError};

mod doc;
mod dtd;
mod xpath;

use doc::{Doc, Id, Kind};

const NO_ELEMENT: &str = "xmlerr, can't find element";
/// How deep nodes may be put inside each other by commands.
const MAX_NESTING: usize = 1000;

struct Tree {
    doc: Doc,
    /// Whether names have their prefix (`XMLCreateTreeWithNamespaces`).
    namespaces: bool,
}

/// The documents an engine has in memory. Numbers aren't used again.
#[derive(Default)]
struct Trees {
    last: usize,
    trees: BTreeMap<usize, Tree>,
}

/// What a function gives: text, or the text of its error.
type Done = Result<String, String>;

/// An argument as text. Bytes that are UTF-8 are read as that, as scripts
/// give them after `textEncode`; anything else is text already.
fn text_of(value: &Value) -> String {
    match std::str::from_utf8(&value.bytes()) {
        Ok(text) => text.to_string(),
        Err(_) => value.text().to_string(),
    }
}

/// A whole document as text, by its byte order mark or first line (XML-1).
fn document_text(value: &Value) -> String {
    let bytes = value.bytes();
    let units = |pair: fn([u8; 2]) -> u16| -> String {
        let all = bytes[2..].as_chunks::<2>().0.iter().map(|&b| pair(b));
        String::from_utf16_lossy(&all.collect::<Vec<u16>>())
    };
    match bytes.get(..2) {
        Some([0xFF, 0xFE]) => return units(u16::from_le_bytes),
        Some([0xFE, 0xFF]) => return units(u16::from_be_bytes),
        _ => {}
    }
    match doc::declared_encoding(&bytes).as_str() {
        // One byte a character, which is what `text` gives.
        "iso-8859-1" | "latin1" | "windows-1252" => value.text().to_string(),
        _ => text_of(value),
    }
}

/// A result for the script. As in OpenXTalk, text outside ASCII is UTF-8
/// data, which scripts turn into text with `textDecode` (XML-6).
fn given(text: String) -> Value {
    if text.is_ascii() {
        Value::from(text)
    } else {
        Value::from(text.into_bytes())
    }
}

fn is_true(text: &str) -> bool {
    text.trim().eq_ignore_ascii_case("true")
}

/// A depth argument: how many generations below the children, or all.
fn depth_of(text: &str) -> usize {
    match text.trim().parse::<i64>() {
        Ok(n) if n >= 0 => n as usize,
        _ => usize::MAX,
    }
}

impl Tree {
    fn name(&self, id: Id) -> String {
        match &self.doc.nodes[id].kind {
            Kind::Element { name, .. } if !self.namespaces => name.clone(),
            _ => self.doc.full_name(id),
        }
    }

    fn is_text(&self, id: Id) -> bool {
        matches!(self.doc.nodes[id].kind, Kind::Text(_) | Kind::CData(_))
    }

    fn elements(&self, id: Id) -> Vec<Id> {
        let children = self.doc.nodes[id].children.iter().copied();
        children.filter(|&c| self.doc.is_element(c)).collect()
    }

    /// The node a path names (XML-5): `/list/item[2]`, or a text in it,
    /// `/list/[1]`. The first `/` may be left out, and `/` is the root.
    /// Names ignore case.
    fn find(&self, path: &str) -> Result<Id, String> {
        let none = || NO_ELEMENT.to_string();
        let root = self.doc.root.ok_or_else(none)?;
        let mut steps = path.trim().split('/').filter(|s| !s.is_empty());
        let Some(first) = steps.next() else {
            return Ok(root);
        };
        let split = |step: &str| -> Result<(String, usize), String> {
            match step.split_once('[') {
                None => Ok((step.to_string(), 1)),
                Some((name, number)) => {
                    let number = number.strip_suffix(']').and_then(|n| n.trim().parse().ok());
                    Ok((name.to_string(), number.ok_or_else(none)?))
                }
            }
        };
        let same = |id: Id, name: &str| self.name(id).to_lowercase() == name.to_lowercase();
        let (name, number) = split(first)?;
        if number != 1 || !same(root, &name) {
            return Err(none());
        }
        let mut here = root;
        for step in steps {
            let (name, number) = split(step)?;
            let children = self.doc.nodes[here].children.iter().copied();
            let mut found = children.filter(|&c| match name.is_empty() {
                true => self.is_text(c),
                false => self.doc.is_element(c) && same(c, &name),
            });
            here = found
                .nth(number.checked_sub(1).ok_or_else(none)?)
                .ok_or_else(none)?;
        }
        Ok(here)
    }

    /// As `find`, for what only an element has.
    fn element(&self, path: &str) -> Result<Id, String> {
        let id = self.find(path)?;
        match self.doc.is_element(id) {
            true => Ok(id),
            false => Err(NO_ELEMENT.into()),
        }
    }

    /// Which of its parent's children of the same name a node is, and how
    /// many there are.
    fn number(&self, id: Id) -> (usize, usize) {
        let Some(parent) = self.doc.nodes[id].parent else {
            return (1, 1);
        };
        let name = self.name(id).to_lowercase();
        let element = self.doc.is_element(id);
        let same = self.doc.nodes[parent].children.iter().filter(|&&c| {
            if element {
                self.doc.is_element(c) && self.name(c).to_lowercase() == name
            } else {
                self.is_text(c)
            }
        });
        let same: Vec<_> = same.collect();
        let at = same.iter().position(|&&c| c == id).unwrap_or(0);
        (at + 1, same.len())
    }

    /// `item[2]`; always with its number, or only where there are several.
    fn step(&self, id: Id, always: bool) -> String {
        let (number, count) = self.number(id);
        let name = self.name(id);
        match always || count > 1 || name.is_empty() {
            true => format!("{name}[{number}]"),
            false => name,
        }
    }

    fn path(&self, id: Id) -> String {
        self.path_below(id, None)
    }

    fn path_below(&self, id: Id, top: Option<Id>) -> String {
        let mut steps = Vec::new();
        let mut here = Some(id).filter(|&i| Some(i) != top);
        while let Some(id) = here {
            steps.push(self.step(id, false));
            here = self.doc.nodes[id].parent.filter(|&p| Some(p) != top);
        }
        steps.reverse();
        let path = steps.join("/");
        match top {
            None => format!("/{path}"),
            Some(_) => path,
        }
    }

    /// What `XMLNodeContents` gives: the first text directly in it.
    fn contents(&self, id: Id) -> String {
        let own = |id: Id| match &self.doc.nodes[id].kind {
            Kind::Text(t) | Kind::CData(t) | Kind::Entity { text: t, .. } => Some(t.clone()),
            _ => None,
        };
        let mut children = self.doc.nodes[id].children.iter();
        own(id)
            .or_else(|| children.find_map(|&c| own(c)))
            .unwrap_or_default()
    }

    /// The elements inside a node, in the order they are written. With a
    /// `depth` of 0, only its children (XML-5).
    fn below(&self, id: Id, depth: usize) -> Vec<(Id, usize)> {
        let mut found = Vec::new();
        let mut waiting: Vec<(Id, usize)> = Vec::new();
        let push = |waiting: &mut Vec<_>, id, at| {
            waiting.extend(self.elements(id).into_iter().rev().map(|c| (c, at)));
        };
        push(&mut waiting, id, 0);
        while let Some((id, at)) = waiting.pop() {
            found.push((id, at));
            if at < depth {
                push(&mut waiting, id, at + 1);
            }
        }
        found
    }

    /// Those of them with this name, or all if it is empty.
    fn named(&self, id: Id, name: &str, depth: usize) -> Vec<Id> {
        let name = name.to_lowercase();
        let all = self.below(id, depth).into_iter().map(|(id, _)| id);
        all.filter(|&c| name.is_empty() || self.name(c).to_lowercase() == name)
            .collect()
    }

    fn attr_name(&self, a: &doc::Attr) -> String {
        match (self.namespaces, a.is_namespace()) {
            (true, _) if !a.prefix.is_empty() => format!("{}:{}", a.prefix, a.name),
            // Without prefixes, `xmlns:n` is `xmlns`, as in OpenXTalk.
            (false, true) => "xmlns".to_string(),
            _ => a.name.clone(),
        }
    }

    /// An attribute's value; its name has to match exactly.
    fn attr(&self, id: Id, name: &str) -> Option<String> {
        let mut attrs = self.doc.attrs(id).iter().filter(|a| !a.is_namespace());
        attrs
            .find(|a| self.attr_name(a) == name)
            .map(|a| a.value.clone())
    }

    /// Put a node beside another, or in it, first or last.
    fn place(&mut self, id: Id, to: Id, before: bool, sibling: bool) -> Done {
        let (parent, at) = if sibling {
            let Some(parent) = self.doc.nodes[to].parent else {
                return Err("xmlerr, a document has only one root".into());
            };
            let children = &self.doc.nodes[parent].children;
            let at = children.iter().position(|&c| c == to).unwrap_or(0);
            (parent, if before { at } else { at + 1 })
        } else {
            (to, if before { 0 } else { usize::MAX })
        };
        if self.doc.depth(parent) >= MAX_NESTING {
            return Err("xmlerr, too many nodes inside each other".into());
        }
        self.doc.attach(id, parent, at);
        Ok(self.path(id))
    }

    /// An element with a text in it, in no parent yet.
    fn new_element(&mut self, name: &str, contents: &str) -> Result<Id, String> {
        let name = checked_name(name)?;
        let (prefix, name) = doc::split_name(name);
        let attrs = Vec::new();
        let id = self.doc.new_node(
            None,
            Kind::Element {
                prefix,
                name,
                attrs,
            },
        );
        self.doc
            .new_node(Some(id), Kind::Text(contents.to_string()));
        Ok(id)
    }
}

/// A name that would make the document unreadable is refused; OpenXTalk
/// takes it.
fn checked_name(name: &str) -> Result<&str, String> {
    match doc::is_name(name) {
        true => Ok(name),
        false => Err(format!("xmlerr, \"{name}\" can't be a name in XML")),
    }
}

/// `before` and `sibling`, from the end of a command's arguments.
fn is_word(args: &[String], at: usize, word: &str) -> bool {
    args.get(at)
        .is_some_and(|a| a.trim().eq_ignore_ascii_case(word))
}

/// What an XPath gives (XML-8), or its error.
fn query(t: &Tree, text: &str) -> Result<xpath::Val, String> {
    xpath::evaluate(&t.doc, t.namespaces, text)
        .map_err(|e| format!("xmlerr, can't use the XPath \"{}\": {e}", text.trim()))
}

/// A document's `<!DOCTYPE ...>`: its place among what is before the root.
fn doctype(t: &Tree) -> Option<usize> {
    let mut before = t.doc.before.iter();
    before.position(|b| b.starts_with("<!DOCTYPE"))
}

/// A DTD as text, also when it comes with its `<!DOCTYPE name [...]>`.
fn dtd_text(text: &str) -> (Option<&str>, &str) {
    match dtd::of_doctype(text) {
        Some((root, inside)) => (Some(root), inside),
        None => (None, text),
    }
}

/// What the library sends as messages when a document is read (XML-10):
/// a numbered array of arrays with `kind`, `name`, and `attributes`.
fn events(t: &Tree) -> Array {
    let mut all = Array::new();
    let mut add = |kind: &str, name: &str, attributes: &str| {
        let mut event = Array::new();
        event.set("kind", Value::from(kind.to_string()));
        event.set("name", given(name.to_string()));
        event.set("attributes", given(attributes.to_string()));
        all.set(&(all.len() + 1).to_string(), Value::from(event));
    };
    // Each node twice: at its start, and once what is in it has been seen.
    let mut waiting: Vec<(Id, bool)> = t.doc.root.map(|r| (r, false)).into_iter().collect();
    while let Some((id, ended)) = waiting.pop() {
        match &t.doc.nodes[id].kind {
            Kind::Element { .. } if ended => add("endNode", &t.name(id), ""),
            Kind::Element { attrs, .. } => {
                let attrs = attrs.iter();
                let attrs = attrs.map(|a| format!("{},{}", t.attr_name(a), a.value));
                let attrs: Vec<String> = attrs.collect();
                add("startNode", &t.name(id), &attrs.join("\n"));
                waiting.push((id, true));
                let children = t.doc.nodes[id].children.iter().rev();
                waiting.extend(children.map(|&c| (c, false)));
            }
            Kind::Text(text) | Kind::CData(text) | Kind::Entity { text, .. } => {
                add("data", text, "");
            }
            _ => {}
        }
    }
    all
}

fn create(trees: &mut Trees, args: &[Value], namespaces: bool) -> Done {
    let flag = |n: usize| is_true(args[n].text());
    let read = Doc::read(&document_text(&args[0]), !flag(1));
    let doc = read.map_err(|e| format!("xmlerr, can't parse xml\n{e}\n"))?;
    if !flag(2) {
        return Ok("0".into());
    }
    trees.last += 1;
    trees.trees.insert(trees.last, Tree { doc, namespaces });
    Ok(trees.last.to_string())
}

/// A function on one tree: its name, how many arguments it takes besides
/// the tree's number, and what it does with them.
type OnTree = (&'static str, usize, usize, fn(&mut Tree, &[String]) -> Done);

const ON_TREE: &[OnTree] = &[
    ("XMLRootNode", 0, 0, |t, _| {
        Ok(t.doc.root.map(|r| t.name(r)).unwrap_or_default())
    }),
    ("XMLNodeContents", 1, 1, |t, a| {
        Ok(t.contents(t.find(&a[0])?))
    }),
    ("XMLText", 0, 2, |t, a| {
        let pretty = a.get(1).is_some_and(|p| is_true(p));
        let from = match a.first().map(|p| p.trim()) {
            None | Some("" | "/") => None,
            Some(path) => Some(t.find(path)?),
        };
        Ok(t.doc.write(from, pretty))
    }),
    // node, delimiter, name, numbers, texts too
    ("XMLChildNames", 4, 5, |t, a| {
        let id = t.element(&a[0])?;
        let name = a[2].to_lowercase();
        let texts = a.get(4).is_some_and(|x| is_true(x));
        let children = t.doc.nodes[id].children.iter().copied();
        let children = children.filter(|&c| {
            let known = t.doc.is_element(c) || (texts && t.is_text(c));
            known && (name.is_empty() || t.name(c).to_lowercase() == name)
        });
        let names = children.map(|c| match is_true(&a[3]) {
            true => t.step(c, true),
            false => t.name(c),
        });
        Ok(names.collect::<Vec<_>>().join(&a[1]))
    }),
    // node, after a name, after a node, paths, depth
    ("XMLChildContents", 5, 5, |t, a| {
        let id = t.element(&a[0])?;
        let how = a[3].trim().to_lowercase();
        let list = t.below(id, depth_of(&a[4])).into_iter().map(|(c, _)| {
            let name = match how.as_str() {
                "true" => t.step(c, true),
                "full" => t.path(c),
                "relative" => t.path_below(c, Some(id)),
                _ => t.name(c),
            };
            format!("{name}{}{}", a[1], t.contents(c))
        });
        Ok(list.collect::<Vec<_>>().join(&a[2]))
    }),
    // node, name, depth
    ("XMLNumberOfChildren", 3, 3, |t, a| {
        let id = t.element(&a[0])?;
        Ok(t.named(id, &a[1], depth_of(&a[2])).len().to_string())
    }),
    ("XMLFirstChild", 1, 2, |t, a| {
        let id = t.element(&a[0])?;
        let texts = a.get(1).is_some_and(|x| is_true(x));
        let mut children = t.doc.nodes[id].children.iter().copied();
        let found = children.find(|&c| t.doc.is_element(c) || (texts && t.is_text(c)));
        Ok(found.map(|c| t.path(c)).unwrap_or_default())
    }),
    ("XMLNextSibling", 1, 2, |t, a| sibling(t, a, true)),
    ("XMLPreviousSibling", 1, 2, |t, a| sibling(t, a, false)),
    ("XMLParent", 1, 1, |t, a| {
        let id = t.find(&a[0])?;
        Ok(t.doc.nodes[id]
            .parent
            .map_or("/".to_string(), |p| t.path(p)))
    }),
    ("XMLAttribute", 2, 2, |t, a| {
        let id = t.element(&a[0])?;
        t.attr(id, a[1].trim())
            .ok_or_else(|| "xmlerr, can't find attribute".into())
    }),
    // node, after a name, after a value
    ("XMLAttributes", 3, 3, |t, a| {
        let id = t.element(&a[0])?;
        let mut attrs: Vec<_> = t.doc.attrs(id).iter().collect();
        // What prefixes mean comes last, or first when names have them.
        attrs.sort_by_key(|x| x.is_namespace() != t.namespaces);
        let list = attrs
            .iter()
            .map(|x| format!("{}{}{}", t.attr_name(x), a[1], x.value));
        Ok(list.collect::<Vec<_>>().join(&a[2]))
    }),
    // node, name, attribute, delimiter, depth
    ("XMLAttributeValues", 5, 5, |t, a| {
        let id = t.element(&a[0])?;
        let nodes = t.named(id, &a[1], depth_of(&a[4])).into_iter();
        let values = nodes.map(|c| t.attr(c, a[2].trim()).unwrap_or_default());
        Ok(values.collect::<Vec<_>>().join(&a[3]))
    }),
    // node, name, attribute, value, depth, case counts
    ("XMLMatchingNode", 5, 6, |t, a| {
        let id = t.element(&a[0])?;
        let exact = a.get(5).is_some_and(|x| is_true(x));
        let mut nodes = t.named(id, &a[1], depth_of(&a[4])).into_iter();
        let found = nodes.find(|&c| {
            t.attr(c, a[2].trim()).is_some_and(|value| match exact {
                true => value == a[3],
                false => value.to_lowercase() == a[3].to_lowercase(),
            })
        });
        Ok(found.map(|c| t.path(c)).unwrap_or_default())
    }),
    // node, between nodes, for each generation, numbers, depth
    ("XMLTree", 5, 5, |t, a| {
        let id = t.element(&a[0])?;
        let name = |id: Id| match is_true(&a[3]) {
            true => t.step(id, true),
            false => t.name(id),
        };
        let mut list = vec![name(id)];
        for (id, at) in t.below(id, depth_of(&a[4])) {
            list.push(format!("{}{}", a[2].repeat(at + 1), name(id)));
        }
        Ok(list.join(&a[1]))
    }),
    // expression, after each (XML-8)
    ("XMLEvaluateXPath", 1, 2, |t, a| {
        let between = a.get(1).map_or("\n", |b| b);
        Ok(match query(t, &a[0])? {
            xpath::Val::Nodes(nodes) => {
                let paths = nodes.into_iter().map(|node| match node {
                    xpath::Node::Document => "/".to_string(),
                    xpath::Node::Tree(id) => t.path(id),
                    xpath::Node::Attr(id, n) => {
                        format!("{}/@{}", t.path(id), t.attr_name(&t.doc.attrs(id)[n]))
                    }
                });
                paths.collect::<Vec<_>>().join(between)
            }
            other => xpath::plain(&other),
        })
    }),
    // expression, after each; or after each text in a node, after each node
    ("XMLDataFromXPathQuery", 1, 3, |t, a| {
        let (inner, between) = match a {
            [_, inner, between] => (inner.as_str(), between.as_str()),
            [_, between] => ("", between.as_str()),
            _ => ("", "\n"),
        };
        Ok(match query(t, &a[0])? {
            xpath::Val::Nodes(nodes) => {
                let texts = nodes.into_iter();
                let texts = texts.map(|node| xpath::pieces(&t.doc, node).join(inner));
                texts.collect::<Vec<_>>().join(between)
            }
            other => xpath::plain(&other),
        })
    }),
    // the DTD's text; the document's own if it is empty (XML-9)
    ("XMLValidateDTD", 1, 1, |t, a| {
        let own = doctype(t).map(|at| t.doc.before[at].clone());
        let text = match (a[0].trim().is_empty(), own) {
            (false, _) => a[0].clone(),
            (true, Some(own)) => own,
            (true, None) => return Err("xmlerr, the document has no DTD".into()),
        };
        let (root, text) = dtd_text(&text);
        let dtd = dtd::Dtd::read(text).map_err(|e| format!("xmlerr, can't read the DTD: {e}"))?;
        let problems = dtd.problems(&t.doc, root);
        match problems.is_empty() {
            true => Ok(String::new()),
            false => Err(format!(
                "xmlerr, the document doesn't fit its DTD\n{}",
                problems.join("\n")
            )),
        }
    }),
    // Commands: what they give is `the result`.
    ("XMLAddDTD", 1, 1, |t, a| {
        let (root, text) = dtd_text(&a[0]);
        dtd::Dtd::read(text).map_err(|e| format!("xmlerr, can't read the DTD: {e}"))?;
        let name = t.doc.root.map(|r| t.doc.full_name(r));
        let name = root.map(str::to_string).or(name).unwrap_or_default();
        let whole = format!("<!DOCTYPE {name} [\n{}\n]>", text.trim());
        match doctype(t) {
            Some(at) => t.doc.before[at] = whole,
            None => t.doc.before.push(whole),
        }
        Ok(String::new())
    }),
    ("XMLAddNode", 3, 4, |t, a| {
        let to = t.element(&a[0])?;
        let id = t.new_element(a[1].trim(), &a[2])?;
        t.place(id, to, is_word(a, 3, "before"), false)
    }),
    ("XMLInsertNode", 3, 4, |t, a| {
        let to = t.find(&a[0])?;
        let id = t.new_element(a[1].trim(), &a[2])?;
        t.place(id, to, is_word(a, 3, "before"), true)
    }),
    ("XMLAppend", 2, 2, |t, a| {
        let to = t.element(&a[0])?;
        append(t, to, &a[1])
    }),
    ("XMLPutIntoNode", 2, 3, |t, a| {
        let id = t.find(&a[0])?;
        let new = a[1].clone();
        if let Kind::Text(text) | Kind::CData(text) = &mut t.doc.nodes[id].kind {
            *text = new;
            return Ok(String::new());
        }
        // Only the texts go with `true`, or everything in it.
        let keep = is_word(a, 2, "true");
        for child in t.doc.nodes[id].children.clone() {
            if !keep || t.is_text(child) {
                t.doc.detach(child);
            }
        }
        let text = t.doc.new_node(None, Kind::Text(new));
        t.doc.attach(text, id, 0);
        Ok(String::new())
    }),
    ("XMLSetAttribute", 3, 3, |t, a| {
        let id = t.element(&a[0])?;
        let name = checked_name(a[1].trim())?.to_string();
        let at = t.doc.attrs(id).iter().position(|x| t.attr_name(x) == name);
        if let Kind::Element { attrs, .. } = &mut t.doc.nodes[id].kind {
            match at {
                Some(at) => attrs[at].value = a[2].clone(),
                None => {
                    let (prefix, name) = doc::split_name(&name);
                    let value = a[2].clone();
                    attrs.push(doc::Attr {
                        prefix,
                        name,
                        value,
                    });
                }
            }
        }
        Ok(String::new())
    }),
    ("XMLDeleteNode", 1, 1, |t, a| {
        let id = t.find(&a[0])?;
        t.doc.detach(id);
        Ok(String::new())
    }),
    // node, where to, before or after, sibling or child
    ("XMLCopyNode", 2, 4, |t, a| {
        let (from, to) = (t.find(&a[0])?, t.find(&a[1])?);
        let copy = t.doc.copy(None, from);
        t.place(copy, to, is_word(a, 2, "before"), is_word(a, 3, "sibling"))
    }),
    ("XMLMoveNode", 2, 4, |t, a| {
        let (id, to) = (t.find(&a[0])?, t.find(&a[1])?);
        let above = std::iter::successors(Some(to), |&i| t.doc.nodes[i].parent);
        if above.into_iter().any(|i| i == id) {
            return Err("xmlerr, a node can't be moved into itself".into());
        }
        let sibling = is_word(a, 3, "sibling");
        if sibling && t.doc.nodes[to].parent.is_none() {
            return Err("xmlerr, a document has only one root".into());
        }
        t.doc.detach(id);
        t.place(id, to, is_word(a, 2, "before"), sibling)
    }),
];

fn sibling(t: &mut Tree, a: &[String], next: bool) -> Done {
    let id = t.find(&a[0])?;
    let texts = a.get(1).is_some_and(|x| is_true(x));
    let Some(parent) = t.doc.nodes[id].parent else {
        return Ok(String::new());
    };
    let known = |&&c: &&Id| c == id || t.doc.is_element(c) || (texts && t.is_text(c));
    let all: Vec<Id> = t.doc.nodes[parent]
        .children
        .iter()
        .filter(known)
        .copied()
        .collect();
    let at = all.iter().position(|&c| c == id).unwrap_or(0);
    let found = match next {
        true => all.get(at + 1),
        false => at.checked_sub(1).and_then(|n| all.get(n)),
    };
    Ok(found.map(|&c| t.path(c)).unwrap_or_default())
}

/// `XMLAppend`: every element of the new text, as the Dictionary says;
/// OXT-Beyond adds only the first. The result is the first one's path.
fn append(t: &mut Tree, to: Id, text: &str) -> Done {
    let bad = |e: String| format!("xmlerr, can't parse xml\n{e}\n");
    if !text.trim_start().starts_with('<') {
        return Err(bad("Start tag expected, '<' not found".into()));
    }
    // In an element of its own, several can be read at once.
    let body = match text.trim_start().strip_prefix("<?xml ") {
        Some(rest) => rest.split_once("?>").map_or("", |(_, body)| body),
        None => text,
    };
    let read = Doc::read(&format!("<x>{body}</x>"), true).map_err(bad)?;
    let mut first = None;
    for &child in read.root.map_or(&[][..], |r| &read.nodes[r].children) {
        let copy = t.doc.copy(Some(&read), child);
        let path = t.place(copy, to, false, false)?;
        if t.doc.is_element(copy) && first.is_none() {
            first = Some((copy, path));
        }
    }
    // Its path as it is now that the others are there.
    Ok(first.map(|(id, _)| t.path(id)).unwrap_or_default())
}

/// Add the `XML` functions and commands to an engine's standard library.
pub fn register(interp: &mut Interpreter) {
    let trees = Rc::new(RefCell::new(Trees::default()));
    // As OpenXTalk does, a wrong number of arguments stops the script.
    let counted = |ok: bool| match ok {
        true => Ok(()),
        false => Err(XtError::new("xmlerr, invalid number of arguments")),
    };
    let answer = |done: Done| given(done.unwrap_or_else(|e| e));

    // For the library's `XMLCreateTree` and its like (`stdlib/xml.xt`), as
    // only a handler can send messages while a document is read (XML-10):
    // text, strict, make a tree, namespaces.
    let all = Rc::clone(&trees);
    interp.register_native("xtXMLRead", move |args| {
        counted(args.len() == 4)?;
        let namespaces = is_true(args[3].text());
        Ok(answer(create(&mut all.borrow_mut(), args, namespaces)))
    });
    let all = Rc::clone(&trees);
    interp.register_native("xtXMLEvents", move |args| {
        counted(args.len() == 1)?;
        let number = args[0].text().trim().parse().unwrap_or(0);
        let trees = all.borrow();
        Ok(trees
            .trees
            .get(&number)
            .map(events)
            .unwrap_or_default()
            .into())
    });
    for &(name, least, most, function) in ON_TREE {
        let trees = Rc::clone(&trees);
        interp.register_native(name, move |args| {
            counted((least + 1..=most + 1).contains(&args.len()))?;
            let mut trees = trees.borrow_mut();
            let number = args[0].text().trim().parse().ok();
            let Some(tree) = number.and_then(|n: usize| trees.trees.get_mut(&n)) else {
                return Ok(answer(Err("xmlerr, bad document id".into())));
            };
            let args: Vec<String> = args[1..].iter().map(text_of).collect();
            Ok(answer(function(tree, &args)))
        });
    }
    let all = Rc::clone(&trees);
    interp.register_native("XMLTrees", move |args| {
        counted(args.is_empty())?;
        let trees = all.borrow();
        let numbers: Vec<String> = trees.trees.keys().map(usize::to_string).collect();
        Ok(Value::from(numbers.join("\n")))
    });
    let all = Rc::clone(&trees);
    interp.register_native("XMLDeleteTree", move |args| {
        counted(args.len() == 1)?;
        let number = args[0].text().trim().parse().ok();
        let gone = number.and_then(|n: usize| all.borrow_mut().trees.remove(&n));
        Ok(answer(match gone {
            Some(_) => Ok(String::new()),
            None => Err("xmlerr, bad document id".into()),
        }))
    });
    interp.register_native("XMLDeleteAllTrees", move |args| {
        counted(args.is_empty())?;
        trees.borrow_mut().trees.clear();
        Ok(Value::default())
    });
    // OpenXTalk's names, for scripts that come from there (maintainer,
    // 2026-12-26).
    let ours = ["XMLTrees", "XMLDeleteTree", "XMLDeleteAllTrees"].into_iter();
    for name in ours.chain(ON_TREE.iter().map(|f| f.0)) {
        interp.register_native_synonym(&format!("rev{name}"), name);
    }
}
