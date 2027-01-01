//! The syntax dictionary (`docs/dictionary/`, rules DIC-1 to DIC-3) is
//! checked against the engine on every test run:
//!
//! - DIC-1: every entry has a well-formed header, and its file is named
//!   `<name>.<type>.md` (with the name's slug).
//! - DIC-2: everything the engine knows has an entry: every built-in
//!   function, built-in property, standard-library handler (not its
//!   `private` helpers, documented by their comments), native
//!   standard-library function, and statement word (by its name or one of
//!   its synonyms).
//! - DIC-3: every example runs. An example followed by an `output` block
//!   must show exactly those lines; one marked `xtalk norun` is not run.
//! - DIC-4: the IDE's own handlers are in the IDE category (`category:
//!   ide`), shown in a section of their own: every handler of the IDE's
//!   library modules is in such an entry, unless it handles a standard
//!   message that has an entry of its own.
//!
//! The files are read from disk, so this test is skipped for WebAssembly.
#![cfg(not(target_family = "wasm"))]

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

#[cfg(not(target_family = "wasm"))]
use xt_core::{DebugStep, Pending, Status, XtError};
use xt_core::{Host, Interpreter};

const TYPES: &[&str] = &[
    "command", "function", "property", "message", "keyword", "control", "operator", "constant",
    "object", "chunk",
];
const LAYERS: &[&str] = &[
    "core syntax",
    "engine",
    "object model",
    "standard library",
    "host",
    "backend",
];
const STATUSES: &[&str] = &["built", "partial", "planned"];
/// The categories an entry may be in besides its type's (DIC-4).
const CATEGORIES: &[&str] = &["ide"];
/// The standard library's modules that belong to the IDE (DIC-4).
const IDE_MODULES: &[&str] = &["ide", "msgbox", "edit"];

/// Statement words the parser knows. Keep in step with `parse_simple` and
/// `parse_statement` in `parser.rs`.
const STATEMENTS: &[&str] = &[
    "move",
    "put",
    "get",
    "set",
    "add",
    "subtract",
    "multiply",
    "divide",
    "delete",
    "global",
    "local",
    "wait",
    "do",
    "send",
    "cancel",
    "pass",
    "return",
    "exit",
    "throw",
    "answer",
    "ask",
    "create",
    "go",
    "show",
    "hide",
    "split",
    "combine",
    "save",
    "open",
    "close",
    "toplevel",
    "modeless",
    "palette",
    "modal",
    "enable",
    "disable",
    "doMenu",
    "replace",
    "sort",
    "convert",
    "beep",
    "start using",
    "choose",
    "dispatch",
    "stop using",
    "select",
    "visual",
    "find",
    "lock screen",
    "unlock screen",
    "if",
    "repeat",
    "switch",
    "break",
    "try",
    "on",
    "function",
    "getProp",
    "setProp",
    "next repeat",
];

struct Entry {
    file: String,
    fields: BTreeMap<String, String>,
    body: String,
}

impl Entry {
    fn get(&self, key: &str) -> &str {
        self.fields.get(key).map(String::as_str).unwrap_or("")
    }
    /// The name, its synonyms, and the library helper handlers the entry
    /// covers (`helpers:`, such as `xtMove` for `move`), lowercase.
    fn names(&self) -> Vec<String> {
        let mut all = vec![self.get("name").to_lowercase()];
        for key in ["synonyms", "helpers"] {
            all.extend(
                self.get(key)
                    .split(',')
                    .map(|s| s.trim().to_lowercase())
                    .filter(|s| !s.is_empty()),
            );
        }
        all
    }
}

fn dictionary_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/dictionary")
}

fn read_entries() -> Vec<Entry> {
    let mut entries = Vec::new();
    for item in fs::read_dir(dictionary_dir()).expect("docs/dictionary exists") {
        let path = item.expect("a directory entry").path();
        let file = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if !file.ends_with(".md") || file == "README.md" {
            continue;
        }
        // Windows checkouts may turn line endings into CRLF.
        let text = fs::read_to_string(&path)
            .expect("an entry can be read")
            .replace("\r\n", "\n");
        let rest = text
            .strip_prefix("---\n")
            .unwrap_or_else(|| panic!("{file}: must start with a --- header"));
        let (header, body) = rest
            .split_once("\n---\n")
            .unwrap_or_else(|| panic!("{file}: the header must end with ---"));
        let mut fields = BTreeMap::new();
        for line in header.lines() {
            let (key, value) = line
                .split_once(':')
                .unwrap_or_else(|| panic!("{file}: bad header line {line:?}"));
            fields.insert(key.trim().to_string(), value.trim().to_string());
        }
        entries.push(Entry {
            file,
            fields,
            body: body.to_string(),
        });
    }
    entries.sort_by(|a, b| a.file.cmp(&b.file));
    entries
}

/// The slug of a name, for its file name: symbols spelled out.
fn slug(name: &str) -> String {
    let spelled = match name {
        "=" => "equals",
        "<>" => "not-equals",
        "<" => "less-than",
        ">" => "greater-than",
        "<=" => "less-or-equal",
        ">=" => "greater-or-equal",
        "&" => "concatenate",
        "$" => "dollar",
        "&&" => "concatenate-with-space",
        "+" => "plus",
        "-" => "minus",
        "*" => "times",
        "/" => "divided-by",
        "^" => "power",
        other => other,
    };
    spelled.replace(' ', "-")
}

/// An engine as `xt` has it, with the native modules (LIB-6).
fn engine_with_modules() -> Interpreter {
    let mut engine = Interpreter::new();
    xt_compress::register(&mut engine);
    xt_image::register(&mut engine);
    xt_xml::register(&mut engine);
    xt_midi::register(&mut engine);
    xt_outline::register(&mut engine);
    xt_database::register(&mut engine);
    xt_speech::register(&mut engine);
    xt_record::register(&mut engine);
    engine
}

#[test]
fn every_entry_is_well_formed() {
    let entries = read_entries();
    assert!(
        entries.len() > 100,
        "the dictionary has {} entries",
        entries.len()
    );
    let mut seen = HashSet::new();
    for e in &entries {
        let f = &e.file;
        for key in ["name", "type", "layer", "status"] {
            assert!(!e.get(key).is_empty(), "{f}: missing {key}");
        }
        assert!(
            TYPES.contains(&e.get("type")),
            "{f}: unknown type {}",
            e.get("type")
        );
        assert!(
            STATUSES.contains(&e.get("status")),
            "{f}: unknown status {}",
            e.get("status")
        );
        let category = e.get("category");
        assert!(
            category.is_empty() || CATEGORIES.contains(&category),
            "{f}: unknown category {category}"
        );
        for layer in e.get("layer").split(',').map(str::trim) {
            assert!(LAYERS.contains(&layer), "{f}: unknown layer {layer}");
        }
        let expected = format!("{}.{}.md", slug(e.get("name")), e.get("type"));
        assert_eq!(f, &expected, "file name");
        assert!(
            seen.insert(expected),
            "{f}: two entries with one name and type"
        );
        assert!(e.body.contains("## Syntax"), "{f}: no Syntax section");
    }
}

#[test]
fn everything_the_engine_knows_has_an_entry() {
    let entries = read_entries();
    let known: HashSet<String> = entries.iter().flat_map(Entry::names).collect();
    let mut missing = Vec::new();
    let mut want = |what: &str, name: &str| {
        if !known.contains(&name.to_lowercase()) {
            missing.push(format!("{what} {name}"));
        }
    };
    // Inner names with a space (`long microseconds`, the parser's name for
    // `the long microseconds`) can't be written as calls: their entry is
    // the plain word's.
    for name in xt_core::names::builtin_functions()
        .iter()
        .filter(|n| !n.contains(' '))
    {
        want("function", name);
    }
    for name in xt_core::names::engine_functions() {
        want("function", name);
    }
    // The commands `the commandNames` lists (LST-1).
    // A command with several forms may have an entry for each: `lock` is
    // in `lock screen` and `lock messages`.
    for name in xt_core::names::commands() {
        let word = format!("{} ", name.to_lowercase());
        if !known.iter().any(|k| k.starts_with(&word)) {
            want("command", name);
        }
    }
    for name in xt_core::names::properties() {
        want("property", &name);
    }
    let engine = engine_with_modules();
    // Helpers are `private`, but one sent as a message can't be.
    let sent = ["xtWatchMusic"];
    let handlers = engine.library_handlers().into_iter();
    for name in handlers.filter(|n| !sent.contains(&n.as_str())) {
        want("library handler", &name);
    }
    // `xt...` ones are only for the library's own handlers.
    let native = engine.native_functions();
    for name in native.iter().filter(|n| !n.starts_with("xt")) {
        want("native function", name);
    }
    for name in STATEMENTS {
        want("statement", name);
    }
    assert!(
        missing.is_empty(),
        "no dictionary entry for:\n{}",
        missing.join("\n")
    );
}

#[test]
fn the_ide_s_handlers_are_in_the_ide_category() {
    // DIC-4: read each IDE module's handlers from its source.
    let entries = read_entries();
    let covered = |name: &str, ide: bool| {
        entries.iter().any(|e| {
            let fits = if ide {
                e.get("category") == "ide"
            } else {
                // A standard message the engine sends, such as
                // returnInField, which the IDE handles too.
                e.get("type") == "message"
                    && e.get("category").is_empty()
                    && !e.get("layer").contains("standard library")
            };
            fits && e.names().contains(&name.to_lowercase())
        })
    };
    let mut missing = Vec::new();
    for (module, source) in xt_core::stdlib::MODULES {
        if !IDE_MODULES.contains(module) {
            continue;
        }
        for line in source.lines() {
            let mut words = line.split_whitespace();
            let (Some("on" | "function"), Some(name)) = (words.next(), words.next()) else {
                continue;
            };
            if !covered(name, true) && !covered(name, false) {
                missing.push(format!("{module}: {name}"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "IDE handlers with no IDE entry:\n{}",
        missing.join("\n")
    );
}

/// A host for the examples: it records what `put` shows, and its clock
/// moves on by the time it "sleeps", so timers come due at once.
#[derive(Default)]
struct Examples {
    out: Vec<String>,
    /// DB-1; the WebAssembly tests have none.
    #[cfg(not(target_family = "wasm"))]
    databases: xt_database::Databases,
    slept: Duration,
}

impl Host for Examples {
    fn message(&mut self, text: &str) {
        self.out.push(text.to_string());
    }
    #[cfg(not(target_family = "wasm"))]
    fn call_foreign(
        &mut self,
        call: &xt_core::foreign::ForeignCall,
    ) -> Pending<Result<xt_core::Value, XtError>> {
        Pending::Ready(self.databases.call(call))
    }
    fn sleep(&mut self, d: Duration) {
        self.slept += d;
    }
    fn now(&mut self) -> Duration {
        Duration::from_secs(1_000_000) + self.slept
    }
}

/// The fenced blocks of a body: (info string, text).
fn blocks(body: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut lines = body.lines();
    while let Some(line) = lines.next() {
        if let Some(info) = line.strip_prefix("```") {
            let mut text = Vec::new();
            for inner in lines.by_ref() {
                if inner.starts_with("```") {
                    break;
                }
                text.push(inner);
            }
            out.push((info.trim().to_string(), text.join("\n")));
        }
    }
    out
}

#[test]
fn every_example_runs_and_shows_what_it_says() {
    let parts = in_parts(|entries| {
        let mut failures = Vec::new();
        let mut ran = 0;
        run_examples(entries, &mut ran, &mut failures);
        (ran, failures)
    });
    let ran: usize = parts.iter().map(|p| p.0).sum();
    let failures: Vec<String> = parts.into_iter().flat_map(|p| p.1).collect();
    assert!(ran > 100, "only {ran} examples ran");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Share the entries out to four threads, as each example needs an engine of
/// its own, and starting one takes most of the time. WebAssembly has no
/// threads here, so it takes them one after another.
fn in_parts<T: Send>(work: impl Fn(Vec<Entry>) -> T + Sync) -> Vec<T> {
    let mut parts: Vec<Vec<Entry>> = (0..4).map(|_| Vec::new()).collect();
    for (i, e) in read_entries().into_iter().enumerate() {
        parts[i % 4].push(e);
    }
    if cfg!(target_family = "wasm") {
        return parts.into_iter().map(work).collect();
    }
    std::thread::scope(|scope| {
        let work = &work;
        let threads: Vec<_> = parts
            .into_iter()
            .map(|part| scope.spawn(move || work(part)))
            .collect();
        threads
            .into_iter()
            .map(|t| t.join().expect("no panic in the part"))
            .collect()
    })
}

fn run_examples(entries: Vec<Entry>, ran: &mut usize, failures: &mut Vec<String>) {
    for e in entries {
        let all = blocks(&e.body);
        for (i, (info, script)) in all.iter().enumerate() {
            if info != "xtalk" {
                continue;
            }
            *ran += 1;
            let mut interp = engine_with_modules();
            let mut host = Examples::default();
            if let Err(err) = interp.run_source(script, &mut host) {
                if cfg!(target_family = "wasm") && err.message.contains("no database library") {
                    continue;
                }
                failures.push(format!("{}: example failed: {}", e.file, err.message));
                continue;
            }
            if let Some((next, expected)) = all.get(i + 1) {
                if next == "output" {
                    // A `put` of text with line breaks shows several lines.
                    let shown = host.out.join("\n");
                    let got: Vec<&str> = shown.lines().collect();
                    let want: Vec<&str> = expected.lines().collect();
                    if got != want {
                        failures.push(format!("{}: expected {:?}, got {:?}", e.file, want, got));
                    }
                }
            }
        }
    }
}

/// DBG-5: a script does the same when it is debugged. Every example is run
/// plainly and then a line at a time, with a handler of the debugger's own
/// stack meddling at each stop, and must show the same.
#[test]
#[cfg(not(target_family = "wasm"))] // the native run is enough
fn every_example_shows_the_same_a_line_at_a_time() {
    let setup = "create stack \"Meddler\"\nset the script of this stack to \"on meddle\" & return & \"get random(9)\" & return & \"set the itemDelimiter to tab\" & return & \"lock screen\" & return & \"lock messages\" & return & \"set the cursor to watch\" & return & \"return 99\" & return & \"end meddle\" & return & \"on traceBreak; end traceBreak\" & return & \"on traceDone; end traceDone\"\nclose stack \"Meddler\"\ngo stack 1\nget empty";
    // What differs from one run to the next by itself.
    let own_time = [
        "ticks",
        "seconds",
        "time",
        "date",
        "random",
        "any ",
        "uuid",
        "processid",
        "milli",
        "microseconds",
        "wait",
        "shell",
        "tempname",
        "version",
    ];
    let parts = in_parts(|entries| {
        let mut failures = Vec::new();
        let (mut compared, mut stops) = (0, 0);
        for e in entries {
            for (info, script) in blocks(&e.body) {
                let lower = script.to_lowercase();
                if info != "xtalk" || own_time.iter().any(|w| lower.contains(w)) {
                    continue;
                }
                let runs = [false, true].map(|debug| {
                    let mut interp = engine_with_modules();
                    let mut host = Examples::default();
                    interp.run_source(setup, &mut host).expect("the meddler");
                    host.out.clear();
                    interp.set_debugging(debug);
                    interp.set_debugger_stacks(&["Meddler"]);
                    if let Err(e) = interp.load(&script) {
                        return (host.out, Some(e.message), 0);
                    }
                    if debug {
                        interp.step_from_the_start();
                    }
                    let mut stops = 0;
                    let error = loop {
                        match interp.run(&mut host) {
                            Ok(Status::AtBreakpoint) => {
                                stops += 1;
                                if stops > 400 {
                                    interp.set_debugging(false);
                                    continue;
                                }
                                interp
                                    .send_event("stack \"Meddler\"", "meddle")
                                    .expect("taken");
                                let meddled = interp.run(&mut host);
                                assert_eq!(meddled.expect("no error"), Status::AtBreakpoint);
                                interp.debug_go(DebugStep::Into).expect("paused");
                            }
                            Ok(Status::Sleeping(d) | Status::Idle(d)) => host.sleep(d),
                            Ok(Status::Paused) => {}
                            Ok(Status::Finished | Status::Waiting) => break None,
                            Err(e) => break Some(e.message),
                        }
                    };
                    (host.out, error, stops)
                });
                let [plain, stepped] = runs;
                compared += 1;
                stops += stepped.2;
                if (&plain.0, &plain.1) != (&stepped.0, &stepped.1) {
                    failures.push(format!("{}: {plain:?} but {stepped:?}", e.file));
                }
            }
        }
        (compared, stops, failures)
    });
    let compared: usize = parts.iter().map(|p| p.0).sum();
    let stops: usize = parts.iter().map(|p| p.1).sum();
    let failures: Vec<String> = parts.into_iter().flat_map(|p| p.2).collect();
    eprintln!("{compared} examples, {stops} stops");
    assert!(compared > 300 && stops > 1000, "{compared}, {stops}");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The user guide (`docs/guide/`, GDE-1, maintainer 2026-12-11): short
/// chapters for people using libreXTalk. Its examples run like the
/// dictionary's, so the guide can't drift from the engine, and its links to
/// other documents must lead somewhere.
#[test]
fn the_guide_s_examples_run_and_its_links_work() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/guide");
    let mut failures = Vec::new();
    let mut ran = 0;
    let mut chapters: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("docs/guide exists")
        .map(|item| item.expect("a directory entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    chapters.sort();
    for path in chapters {
        let file = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let text = fs::read_to_string(&path)
            .expect("a chapter can be read")
            .replace("\r\n", "\n");
        // Links: `](target.md)` or `](../dictionary/x.md#part)`.
        for piece in text.split("](").skip(1) {
            let target = piece.split(')').next().unwrap_or_default();
            if target.starts_with("http") || target.starts_with('#') {
                continue;
            }
            let target = target.split('#').next().unwrap_or_default();
            if !dir.join(target).exists() {
                failures.push(format!("{file}: the link to {target} leads nowhere"));
            }
        }
        let all = blocks(&text);
        for (i, (info, script)) in all.iter().enumerate() {
            if info != "xtalk" {
                continue;
            }
            ran += 1;
            let mut interp = engine_with_modules();
            let mut host = Examples::default();
            if let Err(err) = interp.run_source(script, &mut host) {
                if cfg!(target_family = "wasm") && err.message.contains("no database library") {
                    continue;
                }
                failures.push(format!("{file}: example failed: {}", err.message));
                continue;
            }
            if let Some((next, expected)) = all.get(i + 1) {
                if next == "output" {
                    let shown = host.out.join("\n");
                    let got: Vec<&str> = shown.lines().collect();
                    let want: Vec<&str> = expected.lines().collect();
                    if got != want {
                        failures.push(format!("{file}: expected {want:?}, got {got:?}"));
                    }
                }
            }
        }
    }
    assert!(ran > 0, "the guide has no examples");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_words_for_completion_are_the_dictionarys() {
    // DIC-5: the Script Editor completes words from this file (IDE-9). Run
    // with XT_UPDATE=1 to write it again after the dictionary changed.
    let mut kinds: BTreeMap<String, std::collections::BTreeSet<String>> = BTreeMap::new();
    for e in read_entries() {
        if e.get("category") == "ide" || e.get("status") == "planned" {
            continue;
        }
        let names = std::iter::once(e.get("name")).chain(e.get("synonyms").split(','));
        for word in names.flat_map(str::split_whitespace) {
            if word.chars().count() > 2 && word.chars().all(|c| c.is_ascii_alphanumeric()) {
                let kind = kinds.entry(e.get("type").to_string()).or_default();
                kind.insert(word.to_string());
            }
        }
    }
    let mut text = String::new();
    for (kind, words) in kinds {
        let words: Vec<String> = words.into_iter().collect();
        text.push_str(&format!("{kind} {}\n", words.join(" ")));
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/completion-words.txt");
    if std::env::var("XT_UPDATE").is_ok() {
        fs::write(&path, &text).expect("the file can be written");
    }
    let now = fs::read_to_string(&path).unwrap_or_default();
    assert!(
        now.replace("\r\n", "\n") == text,
        "completion-words.txt is out of date: run\n  XT_UPDATE=1 cargo test -p xt-core --test dictionary completion"
    );
}

#[test]
fn the_lists_of_known_words_are_the_dictionarys() {
    // DIC-6: `the commandNames`, `the functionNames`, and `the
    // propertyNames` (LST-1) add these to what the engine lists itself. Run
    // with XT_UPDATE=1 to write the file again after the dictionary changed.
    let mut text = String::new();
    let mut entries = Vec::new();
    for e in read_entries() {
        if e.get("category") != "ide" && e.get("status") != "planned" {
            entries.push(e);
        }
    }
    for kind in ["command", "function", "property"] {
        let mut words = std::collections::BTreeSet::new();
        for e in entries.iter().filter(|e| e.get("type") == kind) {
            let names = std::iter::once(e.get("name")).chain(e.get("synonyms").split(','));
            // Of a command of several words, such as `lock messages`, the
            // first is the command.
            for name in names.map(str::trim) {
                let word = match kind {
                    "command" => name.split_whitespace().next().unwrap_or_default(),
                    _ => name,
                };
                if !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric()) {
                    words.insert(word.to_string());
                }
            }
        }
        let words: Vec<String> = words.into_iter().collect();
        text.push_str(&format!("{kind} {}\n", words.join(" ")));
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/known-words.txt");
    if std::env::var("XT_UPDATE").is_ok() {
        fs::write(&path, &text).expect("the file can be written");
    }
    let now = fs::read_to_string(&path).unwrap_or_default();
    assert!(
        now.replace("\r\n", "\n") == text,
        "known-words.txt is out of date: run\n  XT_UPDATE=1 cargo test -p xt-core --test dictionary known_words"
    );
}
