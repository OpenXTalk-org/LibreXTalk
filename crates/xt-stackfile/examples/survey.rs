//! Survey stack files from other xTalks: which open, which scripts compile,
//! and which commands and functions they call that libreXTalk lacks.
//!
//!   cargo run -p xt-stackfile --example survey -- [--skip NAME]... <folder or file>...
//!
//! `--show TEXT` also prints, to standard error, up to 40 failing lines (`SURVEY_SHOW_LIMIT` for more) whose
//! error message starts with TEXT, for working out what a group of errors
//! needs. Only for looking at locally: don't copy them into the project.
//!
//! `SURVEY_FAILED=1` also prints, to standard error, `FAILED <id>` for each
//! script that doesn't compile, where the id is a hash of its text, then
//! the error and its line (for looking at locally only). Compare the ids
//! of two runs (`awk '{print $2}' | sort -u`, then `comm -13 old new`) to
//! find scripts a parser change broke, which the totals alone can hide.
//!
//! `--skip NAME` leaves out every folder named NAME, or ending in NAME when
//! it starts with `*` (`--skip Toolset --skip '*.app'`): an IDE's own
//! stacks, or source checkouts that must not be read (CLEANROOM.md).
//!
//! It prints counts and names only, never script text, so it can be run on
//! any collection (CLEANROOM.md: other people's stacks are read for their
//! structure). Files with the same bytes are counted once.
//!
//! A call counts as missing when no handler of that name is defined in the
//! file itself, in another stack file in the same folder (projects often
//! split into several), in libreXTalk's standard library, or among its
//! built-in and native functions. A name the dictionary (`docs/dictionary`)
//! has is marked `*`: libreXTalk knows it, but not in the form called, such
//! as `lock messages` beside `lock screen`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use xt_core::{parse_script, Interpreter, PartNode};

const EXTENSIONS: &[&str] = &[
    "rev",
    "livecode",
    "mc",
    "oxtstack",
    "livecodescript",
    "xtstack.html",
];

fn main() {
    let mut roots = Vec::new();
    let mut skip = Vec::new();
    let mut show: Option<String> = None;
    let mut shown = 0;
    // `SURVEY_SHOW_LIMIT` raises how many lines `--show` prints.
    let show_limit: usize = std::env::var("SURVEY_SHOW_LIMIT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(40);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--skip" {
            skip.extend(args.next());
        } else if arg == "--show" {
            show = args.next();
        } else {
            roots.push(PathBuf::from(arg));
        }
    }
    if roots.is_empty() {
        eprintln!("usage: survey <folder or file>...");
        std::process::exit(2);
    }
    let mut files = Vec::new();
    for root in &roots {
        walk(root, &skip, &mut files);
    }
    files.sort();

    // What libreXTalk itself knows.
    let mut engine = Interpreter::new();
    xt_compress::register(&mut engine);
    let mut known: HashSet<String> = xt_core::names::builtin_functions()
        .iter()
        .chain(xt_core::names::engine_functions())
        .map(|s| s.to_string())
        .collect();
    known.extend(engine.library_handlers().iter().map(|s| s.to_lowercase()));
    known.extend(engine.native_functions().iter().map(|s| s.to_lowercase()));

    let mut seen = HashSet::new();
    let mut open_errors: BTreeMap<String, usize> = BTreeMap::new();
    let mut opened = 0;
    let mut scripts = 0;
    let mut failed_scripts = 0;
    // Syntax errors: message -> (scripts, files).
    let mut errors: HashMap<String, (usize, HashSet<usize>)> = HashMap::new();
    // The first word of each line that fails to compile.
    let mut first_words: HashMap<String, (usize, HashSet<usize>)> = HashMap::new();
    // Per folder, the handlers its stacks define; per file, the calls.
    let mut defined_in_folder: HashMap<PathBuf, HashSet<String>> = HashMap::new();
    let mut calls_of_file: Vec<(PathBuf, HashSet<String>)> = Vec::new();

    for (index, path) in files.iter().enumerate() {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        if !seen.insert(hash(&bytes)) {
            continue; // a copy of a file already counted
        }
        let stack = match xt_stackfile::decode(&bytes) {
            Ok(stack) => stack,
            Err(e) => {
                *open_errors.entry(normalize(&e.message)).or_default() += 1;
                continue;
            }
        };
        opened += 1;
        let folder = path.parent().unwrap_or(Path::new("")).to_path_buf();
        let defined = defined_in_folder.entry(folder.clone()).or_default();
        let mut calls = HashSet::new();
        let mut texts = Vec::new();
        collect_scripts(&stack, &mut texts);
        for text in texts {
            scripts += 1;
            match parse_script(&text) {
                Ok(script) => {
                    for h in &script.handlers {
                        defined.insert(h.name.to_lowercase());
                    }
                    called_names(&format!("{script:?}"), &mut calls);
                }
                Err(e) => {
                    failed_scripts += 1;
                    if std::env::var("SURVEY_FAILED").is_ok() {
                        // The error and its line follow the id, for reading;
                        // compare runs on the id alone.
                        let line = e.line.and_then(|l| text.lines().nth(l)).unwrap_or("");
                        eprintln!(
                            "FAILED {:016x} {} | {}",
                            hash(text.as_bytes()),
                            e.message,
                            line.trim()
                        );
                    }
                    let entry = errors.entry(normalize(&e.message)).or_default();
                    entry.0 += 1;
                    entry.1.insert(index);
                    let line = e.line.and_then(|l| text.lines().nth(l)).unwrap_or("");
                    if let Some(prefix) = &show {
                        if shown < show_limit && e.message.starts_with(prefix.as_str()) {
                            shown += 1;
                            let message: String = e.message.chars().take(60).collect();
                            eprintln!("{message:<60} | {}", line.trim());
                        }
                    }
                    if let Some(word) = first_word(line) {
                        let entry = first_words.entry(word).or_default();
                        entry.0 += 1;
                        entry.1.insert(index);
                    }
                    // Still learn the handler names a failing script defines.
                    for line in text.lines() {
                        let mut words = line.split_whitespace();
                        if let (Some(kw), Some(name)) = (words.next(), words.next()) {
                            if ["on", "function", "command", "private", "getprop", "setprop"]
                                .contains(&kw.to_lowercase().as_str())
                            {
                                defined.insert(name.to_lowercase());
                            }
                        }
                    }
                }
            }
        }
        calls_of_file.push((folder, calls));
    }

    // Every name the dictionary documents (`name.type.md`).
    let dictionary: HashSet<String> = std::fs::read_dir(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/dictionary"
    ))
    .into_iter()
    .flatten()
    .flatten()
    .filter_map(|e| {
        e.file_name()
            .to_string_lossy()
            .split('.')
            .next()
            .map(str::to_lowercase)
    })
    .collect();

    // Missing calls: name -> number of files.
    let mut missing: HashMap<String, usize> = HashMap::new();
    for (folder, calls) in &calls_of_file {
        let defined = &defined_in_folder[folder];
        for name in calls {
            // Names of nothing but underscores and a letter or two are
            // pictures drawn in text, not calls.
            let picture = name.contains("__");
            if !defined.contains(name) && !known.contains(name) && !picture {
                *missing.entry(name.clone()).or_default() += 1;
            }
        }
    }

    let unique = seen.len();
    println!(
        "Stack files: {} found, {unique} different, {opened} open",
        files.len()
    );
    println!("Scripts: {scripts}, {failed_scripts} don't compile");
    println!();
    println!("## Why files don't open");
    for (message, n) in sorted(open_errors.into_iter().collect()) {
        println!("{n:5}  {message}");
    }
    println!();
    println!("## Syntax errors (scripts, files)");
    let mut rows: Vec<_> = errors
        .into_iter()
        .map(|(m, (n, f))| (m, n, f.len()))
        .collect();
    rows.sort_by(|a, b| b.2.cmp(&a.2).then(b.1.cmp(&a.1)).then(a.0.cmp(&b.0)));
    for (message, n, f) in rows.iter().take(60) {
        println!("{n:5} {f:5}  {message}");
    }
    println!();
    println!("## First word of the failing line (scripts, files)");
    let mut rows: Vec<_> = first_words
        .into_iter()
        .map(|(m, (n, f))| (m, n, f.len()))
        .collect();
    rows.sort_by(|a, b| b.2.cmp(&a.2).then(b.1.cmp(&a.1)).then(a.0.cmp(&b.0)));
    for (word, n, f) in rows.iter().take(60) {
        println!("{n:5} {f:5}  {word}");
    }
    println!();
    println!("## Calls to handlers nobody defines (files)");
    for (name, n) in sorted(missing.into_iter().collect()).into_iter().take(200) {
        let mark = if dictionary.contains(&name) { "*" } else { " " };
        println!("{n:5} {mark} {name}");
    }
}

fn walk(path: &Path, skip: &[String], out: &mut Vec<PathBuf>) {
    if path.is_dir() {
        let Ok(entries) = std::fs::read_dir(path) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let skipped = skip.iter().any(|s| match s.strip_prefix('*') {
                Some(end) => name.ends_with(end),
                None => name == *s,
            });
            if name.starts_with('.') || (skipped && entry.path().is_dir()) {
                continue;
            }
            walk(&entry.path(), skip, out);
        }
    } else {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if EXTENSIONS.iter().any(|e| name.ends_with(&format!(".{e}"))) {
            out.push(path.to_path_buf());
        }
    }
}

fn collect_scripts(node: &PartNode, out: &mut Vec<String>) {
    if !node.script.trim().is_empty() {
        out.push(node.script.clone());
    }
    for child in &node.children {
        collect_scripts(child, out);
    }
}

/// Names in `Call { name: "x"` in the syntax tree's debug text: handler
/// calls, both commands and functions.
fn called_names(debug: &str, out: &mut HashSet<String>) {
    let marker = "Call { name: \"";
    let mut rest = debug;
    while let Some(i) = rest.find(marker) {
        rest = &rest[i + marker.len()..];
        if let Some(end) = rest.find('"') {
            out.insert(rest[..end].to_lowercase());
            rest = &rest[end..];
        }
    }
}

fn first_word(line: &str) -> Option<String> {
    let word: String = line
        .trim_start()
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '.')
        .collect();
    (!word.is_empty()).then(|| word.to_lowercase())
}

/// An error message with numbers taken out, so messages group.
fn normalize(message: &str) -> String {
    let mut out = String::new();
    let mut in_number = false;
    for c in message.chars() {
        if c.is_ascii_digit() {
            if !in_number {
                out.push('N');
            }
            in_number = true;
        } else {
            in_number = false;
            out.push(c);
        }
    }
    out.chars().take(110).collect()
}

fn sorted(mut rows: Vec<(String, usize)>) -> Vec<(String, usize)> {
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    rows
}

/// FNV-1a: enough to tell copies apart, with no dependency.
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}
