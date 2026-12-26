//! The markdownText of a field (STY-7): its text and styles as
//! GitHub-flavored Markdown, read and written.
//!
//! Written from the published GitHub Flavored Markdown specification (docs
//! only, CLEANROOM.md). A field has lines and character styles, not blocks,
//! so each block becomes lines: a heading is bold and larger, a list item
//! starts with a bullet, a table's cells are separated by tabs, and code is
//! in the `monospace` font. Writing turns those back. What Markdown can't
//! say (colors, fonts, sizes) is left out.

use crate::styles::{normalize_style, unescape, Runs, Style};

/// The text sizes of headings 1 to 6.
const HEADINGS: [&str; 6] = ["28", "22", "18", "16", "14", "13"];
const RULE: &str = "────────";

/// Markdown's white space within a line; other kinds are ordinary text.
const BLANK: [char; 2] = [' ', '\t'];

type Line = Vec<(char, Style)>;

fn has(style: &Style, name: &str) -> bool {
    style
        .get("textstyle")
        .is_some_and(|s| s.split(',').any(|n| n.eq_ignore_ascii_case(name)))
}

fn add_style(style: &mut Style, name: &str) {
    let old = style.get("textstyle").cloned().unwrap_or_default();
    if let Ok(v) = normalize_style(&format!("{old},{name}")) {
        style.insert("textstyle".into(), v);
    }
}

fn is_code(style: &Style) -> bool {
    style.get("textfont").is_some_and(|f| f == "monospace")
}

// ----- writing -----

/// Write text and its runs as Markdown.
pub fn to_markdown(text: &str, runs: &Runs) -> String {
    let mut lines: Vec<Line> = vec![Vec::new()];
    let mut styles = runs
        .chars
        .iter()
        .flat_map(|(n, s)| std::iter::repeat_n(s, *n));
    for c in text.chars() {
        let style = styles.next().cloned().unwrap_or_default();
        if c == '\n' {
            lines.push(Vec::new());
        } else if let Some(line) = lines.last_mut() {
            line.push((c, style));
        }
    }
    let mut out: Vec<String> = Vec::new();
    // Was the line before one that the next would be joined to?
    let mut joins = false;
    let mut i = 0;
    while i < lines.len() {
        let line = &lines[i];
        // Whole lines of code are a fenced block.
        if is_code_line(line) {
            let end = i + lines[i..].iter().take_while(|l| is_code_line(l)).count();
            let code: Vec<String> = lines[i..end]
                .iter()
                .map(|l| l.iter().map(|(c, _)| *c).collect())
                .collect();
            let longest = code.iter().map(|l| run_of(l, '`')).max().unwrap_or(0);
            let fence = "`".repeat(longest.max(2) + 1);
            out.push(fence.clone());
            out.extend(code);
            out.push(fence);
            joins = false;
            i = end;
            continue;
        }
        let plain: String = line.iter().map(|(c, _)| *c).collect();
        let heading = heading_level(line);
        let written = if plain == RULE {
            "---".to_string()
        } else if let Some(level) = heading {
            let mut bare = line.clone();
            for (_, style) in &mut bare {
                style.remove("textsize");
                let names = style.remove("textstyle").unwrap_or_default();
                let names: Vec<&str> = names.split(',').filter(|n| *n != "bold").collect();
                if !names.is_empty() {
                    style.insert("textstyle".into(), names.join(","));
                }
            }
            format!("{} {}", "#".repeat(level), inline_out(&bare))
        } else {
            line_out(line, &plain)
        };
        let block = plain == RULE || heading.is_some();
        // Without this, a Markdown reader would run the two lines together.
        if joins && !block && !plain.is_empty() {
            if let Some(last) = out.last_mut().filter(|l| needs_break(l, &written)) {
                last.push('\\');
            }
        }
        joins = !block && !plain.is_empty();
        out.push(written);
        i += 1;
    }
    // A file's last line break isn't a line (see from_markdown).
    if out.len() > 1 && out.last().is_some_and(String::is_empty) {
        out.push(String::new());
    }
    out.join("\n")
}

fn is_code_line(line: &Line) -> bool {
    !line.is_empty() && line.iter().all(|(_, s)| is_code(s) && s.len() == 1)
}

fn heading_level(line: &Line) -> Option<usize> {
    let size = line.first()?.1.get("textsize")?;
    let level = HEADINGS.iter().position(|h| h == size)? + 1;
    let trimmed = !line[0].0.is_whitespace() && !line[line.len() - 1].0.is_whitespace();
    let same = |s: &Style| has(s, "bold") && s.get("textsize") == Some(size);
    (trimmed && line.iter().all(|(_, s)| same(s))).then_some(level)
}

/// Must a line of text end in `\\` to stay apart from the next? List items
/// and quotes start by themselves, but a quote runs on into another.
fn needs_break(line: &str, next: &str) -> bool {
    match (line.starts_with("> "), next.starts_with("> ")) {
        (true, quote) => quote,
        (false, quote) => !quote && item(next.trim_start()).is_none(),
    }
}

/// The longest run of `c` in a text.
fn run_of(text: &str, c: char) -> usize {
    text.split(|x| x != c).map(str::len).max().unwrap_or(0)
}

/// An ordinary line: bullets and check boxes become list items, and what
/// would look like Markdown at a line's start is escaped.
fn line_out(line: &Line, plain: &str) -> String {
    let indent = plain.chars().take_while(|c| *c == ' ').count();
    let rest: String = plain.chars().skip(indent).take(2).collect();
    for (from, to) in [("• ", "- "), ("☐ ", "- [ ] "), ("☑ ", "- [x] ")] {
        if rest == from {
            let text = ends_kept(&line[indent + 2..]);
            return format!("{}{to}{text}", " ".repeat(indent));
        }
    }
    // A numbered item or a quote keeps its mark as it is.
    let digits = plain.chars().take_while(char::is_ascii_digit).count();
    let mark = if plain.starts_with("> ") {
        2
    } else if digits > 0 && item(plain).is_some() {
        digits + 2
    } else {
        0
    };
    if mark > 0 && line.len() > mark {
        let start: String = plain.chars().take(mark).collect();
        return format!("{start}{}", ends_kept(&line[mark..]));
    }
    let text = ends_kept(line);
    if text.starts_with(['#', '+', '=', '-', '>']) {
        format!("\\{text}")
    } else {
        text
    }
}

/// Spaces at either end would be dropped, so they are written as numbers.
fn ends_kept(line: &[(char, Style)]) -> String {
    let blank = |x: &&(char, Style)| BLANK.contains(&x.0);
    let lead = line.iter().take_while(blank).count();
    let body = &line[lead..];
    let tail = body.iter().rev().take_while(blank).count();
    let number = |part: &[(char, Style)]| -> String {
        part.iter()
            .map(|(c, _)| format!("&#{};", u32::from(*c)))
            .collect()
    };
    format!(
        "{}{}{}",
        number(&line[..lead]),
        inline_out(&body[..body.len() - tail]),
        number(&body[body.len() - tail..])
    )
}

/// One line's text with its styles as Markdown.
fn inline_out(line: &[(char, Style)]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < line.len() {
        let style = &line[i].1;
        let mut end = i;
        while end < line.len() && line[end].1 == *style {
            end += 1;
        }
        // Spaces at a run's ends stay outside its marks.
        let blank = |n: &usize| line[*n].0.is_whitespace();
        let start = (i..end).find(|n| !blank(n)).unwrap_or(end);
        let stop = (start..end)
            .rev()
            .find(|n| !blank(n))
            .map_or(start, |n| n + 1);
        out.extend(line[i..start].iter().map(|(c, _)| *c));
        if start < stop {
            let before = out.chars().last();
            let after = line.get(stop).map(|(c, _)| *c);
            let text: String = line[start..stop].iter().map(|(c, _)| *c).collect();
            out.push_str(&run_out(&text, style, before, after));
        }
        out.extend(line[stop..end].iter().map(|(c, _)| *c));
        i = end;
    }
    // A bare one would be read as a line break.
    out.replace('\r', "&#13;")
}

fn run_out(text: &str, style: &Style, before: Option<char>, after: Option<char>) -> String {
    let link = style.get("linktext");
    let mut s = if is_code(style) {
        let ticks = "`".repeat(run_of(text, '`') + 1);
        let pad = if text.starts_with('`') || text.ends_with('`') {
            " "
        } else {
            ""
        };
        format!("{ticks}{pad}{text}{pad}{ticks}")
    } else {
        escape(text, before, after)
    };
    let shift = style
        .get("textshift")
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(0.0);
    for (on, tag) in [
        (shift < 0.0, "sup"),
        (shift > 0.0, "sub"),
        (has(style, "underline"), "ins"),
    ] {
        if on {
            s = format!("<{tag}>{s}</{tag}>");
        }
    }
    // `**` works only where Markdown can tell its start from its end; a tag
    // says it anywhere.
    let space = |c: Option<char>| c.is_none_or(char::is_whitespace);
    let mark = |c: Option<char>| c.is_some_and(is_punctuation);
    let (first, last) = (s.chars().next(), s.chars().last());
    let linked = link.is_some();
    let marks = linked
        || ((!mark(first) || space(before) || mark(before))
            && (!mark(last) || space(after) || mark(after))
            && !matches!(before, Some('*' | '~')));
    for (name, sign, tag) in [
        ("strikeout", "~~", "del"),
        ("italic", "*", "em"),
        ("bold", "**", "strong"),
    ] {
        if has(style, name) {
            s = if marks {
                format!("{sign}{s}{sign}")
            } else {
                format!("<{tag}>{s}</{tag}>")
            };
        }
    }
    match link {
        Some(url) if url == text && is_address(url) => format!("<{url}>"),
        Some(url) => format!("[{s}](<{}>)", url.replace(['<', '>', '\n'], "")).replace(
            // Angle brackets are needed only around unusual addresses.
            &format!("(<{url}>)"),
            &if url.contains([' ', '(', ')', '\\']) || url.is_empty() {
                format!("(<{url}>)")
            } else {
                format!("({url})")
            },
        ),
        None => s,
    }
}

fn is_punctuation(c: char) -> bool {
    c.is_ascii_punctuation() || (!c.is_alphanumeric() && !c.is_whitespace() && !c.is_ascii())
}

/// How long the web address that starts here is, if one does: to the next
/// space, without punctuation after it.
fn bare_address(chars: &[char], i: usize, before: Option<char>) -> Option<usize> {
    if chars[i] != 'h' || before.is_some_and(char::is_alphanumeric) {
        return None;
    }
    let word: String = chars[i..]
        .iter()
        .take_while(|c| !c.is_whitespace() && **c != '<')
        .collect();
    let end = [
        '?', '!', '.', ',', ':', '*', '_', '~', '\'', '"', ';', '\\', '|', '`', ']',
    ];
    // A character written as a number (`&#32;`) isn't part of it.
    let word = word.split("&#").next().unwrap_or("");
    let mut url = word.trim_end_matches(end);
    while url.ends_with(')') && url.matches(')').count() > url.matches('(').count() {
        url = url[..url.len() - 1].trim_end_matches(end);
    }
    (is_address(url) && url.len() > "https://".len()).then(|| url.chars().count())
}

fn is_address(text: &str) -> bool {
    ["http://", "https://", "mailto:"]
        .iter()
        .any(|p| text.starts_with(p))
        && !text.contains(|c: char| c.is_whitespace() || c == '<' || c == '>')
}

/// Escape what Markdown would read as marks.
fn escape(text: &str, before: Option<char>, after: Option<char>) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut skip = 0;
    for (i, &c) in chars.iter().enumerate() {
        if skip > 0 {
            skip -= 1;
            out.push(c);
            continue;
        }
        let prev = if i == 0 { before } else { Some(chars[i - 1]) };
        // Reading takes a bare address as it stands.
        if let Some(n) = bare_address(&chars, i, prev) {
            skip = n - 1;
            out.push(c);
            continue;
        }
        let next = chars
            .get(i + 1)
            .copied()
            .or(if i + 1 == chars.len() { after } else { None });
        let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        let special = match c {
            '\\' | '`' | '*' | '[' | ']' | '<' | '~' | '|' => true,
            // `snake_case` needs nothing.
            '_' => !(word(prev) && word(next)),
            '&' => word(next) || next == Some('#'),
            _ => false,
        };
        if special {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

// ----- reading -----

/// Read Markdown into text and runs.
pub fn from_markdown(markdown: &str) -> (String, Runs) {
    let normal = markdown.replace("\r\n", "\n").replace('\r', "\n");
    let mut source: Vec<&str> = normal.split('\n').collect();
    // A file's last line break isn't a line.
    if source.len() > 1 && source.last() == Some(&"") {
        source.pop();
    }
    let links = definitions(&mut source);
    let mut out: Vec<Line> = Vec::new();
    // A paragraph being gathered: what its first line starts with, its text.
    let mut paragraph: Option<(String, String)> = None;
    let mut i = 0;
    while i < source.len() {
        let line = source[i];
        let t = line.trim_matches(BLANK);
        let indent = line.len() - line.trim_start_matches(' ').len();
        i += 1;
        if t.is_empty() {
            flush(&mut paragraph, &links, &mut out);
            out.push(Vec::new());
            continue;
        }
        // Code between fences, or to the end.
        let ticks = ['`', '~'].into_iter().find_map(|c| {
            let n = t.chars().take_while(|x| *x == c).count();
            (n >= 3 && !(c == '`' && t[n..].contains('`'))).then_some((c, n))
        });
        if let Some((c, n)) = ticks {
            flush(&mut paragraph, &links, &mut out);
            let style = Style::from([("textfont".to_string(), "monospace".to_string())]);
            while i < source.len() {
                let code = source[i];
                i += 1;
                let close = code.trim_matches(BLANK);
                if close.len() >= n && close.chars().all(|x| x == c) {
                    break;
                }
                out.push(code.chars().map(|x| (x, style.clone())).collect());
            }
            continue;
        }
        // A line of = or - under a paragraph makes it a heading.
        if let Some((prefix, _)) = &paragraph {
            let under = |c: char| t.chars().all(|x| x == c);
            if prefix.is_empty() && (under('=') || under('-')) {
                let level = if under('=') { 1 } else { 2 };
                if let Some((_, text)) = paragraph.take() {
                    out.extend(heading(&text, level, &links));
                }
                continue;
            }
        }
        let squeezed: String = t.chars().filter(|c| !c.is_whitespace()).collect();
        if squeezed.len() >= 3
            && ['-', '*', '_']
                .iter()
                .any(|r| squeezed.chars().all(|c| c == *r))
        {
            flush(&mut paragraph, &links, &mut out);
            out.push(RULE.chars().map(|c| (c, Style::new())).collect());
            continue;
        }
        let level = t.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&level) && t[level..].chars().next().is_none_or(char::is_whitespace) {
            flush(&mut paragraph, &links, &mut out);
            let mut text = t[level..].trim_matches(BLANK);
            // Closing #s are decoration.
            let bare = text.trim_end_matches('#');
            if bare.is_empty() || bare.ends_with([' ', '\t']) {
                text = bare.trim_end_matches(BLANK);
            }
            out.extend(heading(text, level, &links));
            continue;
        }
        // A table: a line of cells, then one of dashes.
        if let Some(columns) = source.get(i).and_then(|next| table_rule(next)) {
            if paragraph.is_none() && cells(t).len() == columns {
                let mut bold = true;
                let mut row = t;
                loop {
                    out.push(table_row(row, bold, columns, &links));
                    if bold {
                        i += 1;
                    }
                    bold = false;
                    match source.get(i).map(|l| l.trim_matches(BLANK)) {
                        Some(l) if !l.is_empty() && l.contains('|') => row = l,
                        _ => break,
                    }
                    i += 1;
                }
                continue;
            }
        }
        if let Some((mark, text)) = item(t) {
            flush(&mut paragraph, &links, &mut out);
            paragraph = Some((format!("{}{mark}", " ".repeat(indent)), text.to_string()));
            continue;
        }
        if let Some(quoted) = t.strip_prefix('>') {
            let quoted = quoted.strip_prefix(' ').unwrap_or(quoted);
            match &mut paragraph {
                Some((prefix, text)) if prefix == "> " => {
                    text.push('\n');
                    text.push_str(quoted);
                }
                _ => {
                    flush(&mut paragraph, &links, &mut out);
                    paragraph = Some(("> ".to_string(), quoted.to_string()));
                }
            }
            continue;
        }
        match &mut paragraph {
            Some((prefix, text)) if prefix != "> " => {
                text.push('\n');
                text.push_str(line.trim_start_matches(BLANK));
            }
            _ => {
                flush(&mut paragraph, &links, &mut out);
                paragraph = Some((String::new(), line.trim_start_matches(BLANK).to_string()));
            }
        }
    }
    flush(&mut paragraph, &links, &mut out);
    let mut text = String::new();
    let mut pieces = Vec::new();
    for (n, line) in out.into_iter().enumerate() {
        if n > 0 {
            text.push('\n');
            pieces.push((1, Style::new()));
        }
        for (c, style) in line {
            text.push(c);
            pieces.push((1, style));
        }
    }
    (text, Runs::from_pieces(pieces))
}

type Links = std::collections::HashMap<String, String>;

/// Take out link definitions, `[name]: address "title"`.
fn definitions(source: &mut Vec<&str>) -> Links {
    let mut links = Links::new();
    let mut fenced = false;
    source.retain(|line| {
        let t = line.trim_matches(BLANK);
        if t.starts_with("```") || t.starts_with("~~~") {
            fenced = !fenced;
        }
        let Some((name, rest)) = t.strip_prefix('[').and_then(|r| r.split_once("]:")) else {
            return true;
        };
        let Some(url) = rest.split_whitespace().next() else {
            return true;
        };
        if fenced || name.contains(']') {
            return true;
        }
        let url = url.trim_start_matches('<').trim_end_matches('>');
        links
            .entry(name.to_lowercase())
            .or_insert_with(|| url.to_string());
        false
    });
    links
}

/// Finish the paragraph being gathered.
fn flush(paragraph: &mut Option<(String, String)>, links: &Links, out: &mut Vec<Line>) {
    let Some((prefix, text)) = paragraph.take() else {
        return;
    };
    let mut first = true;
    for line in split(inline(&text, links)) {
        // A quote's mark is on each of its lines, a list's on the first.
        let mark = if first || prefix == "> " {
            prefix.as_str()
        } else {
            ""
        };
        let mut whole: Line = mark.chars().map(|c| (c, Style::new())).collect();
        whole.extend(line);
        out.push(whole);
        first = false;
    }
}

fn split(text: Line) -> Vec<Line> {
    text.split(|(c, _)| *c == '\n').map(<[_]>::to_vec).collect()
}

fn heading(text: &str, level: usize, links: &Links) -> Vec<Line> {
    let mut line = inline(text, links);
    for (_, style) in &mut line {
        add_style(style, "bold");
        style.insert("textsize".into(), HEADINGS[level - 1].into());
    }
    split(line)
}

/// A list item: what it starts with in the field, and its text.
fn item(t: &str) -> Option<(String, &str)> {
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    let rest = &t[digits..];
    if (1..=9).contains(&digits) && (rest.starts_with(". ") || rest.starts_with(") ")) {
        return Some((
            t[..digits + 2].to_string(),
            rest[2..].trim_start_matches(BLANK),
        ));
    }
    let rest = ["- ", "* ", "+ "]
        .iter()
        .find_map(|m| t.strip_prefix(m))?
        .trim_start_matches(BLANK);
    for (from, to) in [("[ ] ", "☐ "), ("[x] ", "☑ "), ("[X] ", "☑ ")] {
        if let Some(text) = rest.strip_prefix(from) {
            return Some((to.to_string(), text));
        }
    }
    Some(("• ".to_string(), rest))
}

/// The number of columns, if this is the line of dashes under a table's
/// first row.
fn table_rule(line: &str) -> Option<usize> {
    let t = line.trim_matches(BLANK);
    let parts = cells(t);
    let dashes = |c: &String| {
        let d = c
            .trim_matches(BLANK)
            .trim_start_matches(':')
            .trim_end_matches(':');
        !d.is_empty() && d.chars().all(|x| x == '-')
    };
    (t.contains('|') && parts.iter().all(dashes)).then_some(parts.len())
}

/// A table row's cells; `\|` is a bar in a cell.
fn cells(row: &str) -> Vec<String> {
    let t = row.trim_matches(BLANK);
    let t = t.strip_prefix('|').unwrap_or(t);
    let mut out = vec![String::new()];
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                chars.next();
                out.last_mut().expect("one cell at least").push_str("\\|");
            }
            '|' => {
                if chars.peek().is_some() {
                    out.push(String::new());
                }
            }
            _ => out.last_mut().expect("one cell at least").push(c),
        }
    }
    out
}

fn table_row(row: &str, bold: bool, columns: usize, links: &Links) -> Line {
    let mut line = Line::new();
    for (n, cell) in cells(row).into_iter().take(columns).enumerate() {
        if n > 0 {
            line.push(('\t', Style::new()));
        }
        let mut text = inline(cell.trim_matches(BLANK), links);
        if bold {
            text.iter_mut().for_each(|(_, s)| add_style(s, "bold"));
        }
        line.extend(text);
    }
    line
}

/// A run of `*`, `_`, or `~` that may start or end a style.
struct Mark {
    c: char,
    /// The characters left of it in the output.
    start: usize,
    end: usize,
    opens: bool,
    closes: bool,
    length: usize,
}

/// One character of the output; `drop` when it turned out to be a mark.
struct Item {
    c: char,
    style: Style,
    drop: bool,
}

/// A paragraph's text with its styles. Line breaks in the source are
/// spaces, except after a `\` or two spaces.
fn inline(text: &str, links: &Links) -> Line {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<Item> = Vec::new();
    let mut marks: Vec<Mark> = Vec::new();
    // Open brackets: where in the output, and whether a picture's.
    let mut brackets: Vec<(usize, bool)> = Vec::new();
    // Open tags: the name, and where in the output.
    let mut tags: Vec<(String, usize)> = Vec::new();
    let push = |out: &mut Vec<Item>, s: &str, style: &Style| {
        out.extend(s.chars().map(|c| Item {
            c,
            style: style.clone(),
            drop: false,
        }));
    };
    let none = Style::new();
    let find = |from: usize, c: char| chars[from..].iter().position(|x| *x == c).map(|n| from + n);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        match c {
            '\\' if next == Some('\n') => {
                push(&mut out, "\n", &none);
                i += 2;
            }
            '\\' if next.is_some_and(|n| n.is_ascii_punctuation()) => {
                push(&mut out, &next.unwrap_or(c).to_string(), &none);
                i += 2;
            }
            '\n' => {
                // Dropped, not removed: marks and tags count positions.
                let spaces = out.iter().rev().take_while(|x| x.c == ' ').count();
                out.iter_mut()
                    .rev()
                    .take(spaces)
                    .for_each(|x| x.drop = true);
                push(&mut out, if spaces >= 2 { "\n" } else { " " }, &none);
                i += 1;
            }
            '`' => {
                let n = chars[i..].iter().take_while(|x| **x == '`').count();
                let mut end = i + n;
                let close = loop {
                    let Some(at) = find(end, '`') else { break None };
                    let m = chars[at..].iter().take_while(|x| **x == '`').count();
                    if m == n {
                        break Some(at);
                    }
                    end = at + m;
                };
                let Some(close) = close else {
                    push(&mut out, &"`".repeat(n), &none);
                    i += n;
                    continue;
                };
                let code: String = chars[i + n..close]
                    .iter()
                    .collect::<String>()
                    .replace('\n', " ");
                let inner = code
                    .strip_prefix(' ')
                    .and_then(|s| s.strip_suffix(' '))
                    .filter(|s| !s.trim_matches(BLANK).is_empty())
                    .unwrap_or(&code);
                let style = Style::from([("textfont".to_string(), "monospace".to_string())]);
                push(&mut out, inner, &style);
                i = close + n;
            }
            '*' | '_' | '~' => {
                let n = chars[i..].iter().take_while(|x| **x == c).count();
                let before = i.checked_sub(1).map(|b| chars[b]);
                let after = chars.get(i + n).copied();
                let space = |c: Option<char>| c.is_none_or(char::is_whitespace);
                let sign = |c: Option<char>| c.is_some_and(is_punctuation);
                let left = !space(after) && (!sign(after) || space(before) || sign(before));
                let right = !space(before) && (!sign(before) || space(after) || sign(after));
                let start = out.len();
                push(&mut out, &c.to_string().repeat(n), &none);
                if c != '~' || n <= 2 {
                    marks.push(Mark {
                        c,
                        start,
                        end: start + n,
                        opens: left && (c != '_' || !right || sign(before)),
                        closes: right && (c != '_' || !left || sign(after)),
                        length: n,
                    });
                }
                i += n;
            }
            '!' if next == Some('[') => {
                brackets.push((out.len(), true));
                push(&mut out, "![", &none);
                i += 2;
            }
            '[' => {
                brackets.push((out.len(), false));
                push(&mut out, "[", &none);
                i += 1;
            }
            ']' => {
                i += 1;
                let Some((at, picture)) = brackets.pop() else {
                    push(&mut out, "]", &none);
                    continue;
                };
                let open = at + if picture { 2 } else { 1 };
                let label: String = out[open..].iter().map(|x| x.c).collect();
                let Some((url, end)) = address(&chars, i, &label, links) else {
                    push(&mut out, "]", &none);
                    continue;
                };
                // A picture is its description, linked to the picture.
                for x in &mut out[open..] {
                    x.style.insert("linktext".into(), url.clone());
                    add_style(&mut x.style, "link");
                }
                out[at..open].iter_mut().for_each(|x| x.drop = true);
                i = end;
            }
            '<' => {
                let inside =
                    find(i, '>').map(|e| (chars[i + 1..e].iter().collect::<String>(), e + 1));
                match inside {
                    Some((url, end)) if is_address(&url) => {
                        push(&mut out, &url, &link_style(&url));
                        i = end;
                    }
                    Some((tag, end))
                        if tag.starts_with(|c: char| {
                            c.is_ascii_alphabetic() || c == '/' || c == '!'
                        }) =>
                    {
                        let closing = tag.starts_with('/');
                        let name: String = tag
                            .trim_start_matches('/')
                            .chars()
                            .take_while(char::is_ascii_alphanumeric)
                            .collect::<String>()
                            .to_lowercase();
                        if name == "br" {
                            push(&mut out, "\n", &none);
                        } else if !closing {
                            tags.push((name, out.len()));
                        } else if let Some(n) = tags.iter().rposition(|(t, _)| *t == name) {
                            let from = tags[n].1;
                            tags.truncate(n);
                            for x in &mut out[from..] {
                                tag_style(&name, &mut x.style);
                            }
                        }
                        i = end;
                    }
                    _ => {
                        push(&mut out, "<", &none);
                        i += 1;
                    }
                }
            }
            '&' => {
                let end = find(i, ';').filter(|e| e - i <= 10);
                let whole: String = end
                    .map(|e| chars[i..=e].iter().collect())
                    .unwrap_or_default();
                let plain = unescape(&whole);
                let entity = whole[..whole.len().saturating_sub(1)]
                    .chars()
                    .skip(1)
                    .all(|c| c.is_ascii_alphanumeric() || c == '#');
                if end.is_some() && entity && plain != whole {
                    push(&mut out, &plain, &none);
                    i += whole.chars().count();
                } else {
                    push(&mut out, "&", &none);
                    i += 1;
                }
            }
            // A bare address is a link, outside one.
            'h' if brackets.is_empty() => {
                let prev = i.checked_sub(1).map(|b| chars[b]);
                let n = bare_address(&chars, i, prev);
                let url: String = chars[i..i + n.unwrap_or(1)].iter().collect();
                let style = n.map(|_| link_style(&url)).unwrap_or_default();
                push(&mut out, &url, &style);
                i += n.unwrap_or(1);
            }
            _ => {
                push(&mut out, &c.to_string(), &none);
                i += 1;
            }
        }
    }
    emphasize(&mut out, &mut marks);
    while out
        .last()
        .is_some_and(|x| x.c == ' ' && text.ends_with(' '))
    {
        out.pop();
    }
    out.into_iter()
        .filter(|x| !x.drop)
        .map(|x| (x.c, if x.c == '\n' { Style::new() } else { x.style }))
        .collect()
}

/// Pair the marks, as the specification's "process emphasis" does: each
/// closing one with the nearest opening one of its kind.
fn emphasize(out: &mut [Item], marks: &mut Vec<Mark>) {
    let mut k = 0;
    while k < marks.len() {
        if !marks[k].closes || marks[k].start == marks[k].end {
            k += 1;
            continue;
        }
        let closer = &marks[k];
        let found = (0..k).rev().find(|&j| {
            let o = &marks[j];
            o.c == closer.c
                && o.opens
                && o.start < o.end
                && (o.c != '~' || o.length == closer.length)
                // "The rule of three".
                && (!(o.closes || closer.opens)
                    || !(o.length + closer.length).is_multiple_of(3)
                    || (o.length.is_multiple_of(3) && closer.length.is_multiple_of(3)))
        });
        let Some(j) = found else {
            k += 1;
            continue;
        };
        let left = |m: &Mark| m.end - m.start;
        let used = left(&marks[j]).min(left(&marks[k])).min(2);
        let name = match (marks[k].c, used) {
            ('~', _) => "strikeout",
            (_, 2) => "bold",
            _ => "italic",
        };
        for x in &mut out[marks[j].end..marks[k].start] {
            add_style(&mut x.style, name);
        }
        let (a, b) = (marks[j].end, marks[k].start);
        out[a - used..a].iter_mut().for_each(|x| x.drop = true);
        out[b..b + used].iter_mut().for_each(|x| x.drop = true);
        marks[j].end -= used;
        marks[k].start += used;
        // Marks between the two belong to nothing now.
        marks.drain(j + 1..k);
        k = j + 1;
    }
}

fn link_style(url: &str) -> Style {
    let mut style = Style::from([("linktext".to_string(), url.to_string())]);
    add_style(&mut style, "link");
    style
}

fn tag_style(name: &str, style: &mut Style) {
    match name {
        "b" | "strong" => add_style(style, "bold"),
        "i" | "em" => add_style(style, "italic"),
        "u" | "ins" => add_style(style, "underline"),
        "s" | "del" | "strike" => add_style(style, "strikeout"),
        "sup" => {
            style.insert("textshift".into(), "-4".into());
        }
        "sub" => {
            style.insert("textshift".into(), "4".into());
        }
        "code" | "kbd" | "tt" => {
            style.insert("textfont".into(), "monospace".into());
        }
        _ => {}
    }
}

/// What follows a link's `]`: `(address "title")`, `[name]`, or nothing when
/// its own text is a name. Gives the address and where it ends.
fn address(chars: &[char], i: usize, label: &str, links: &Links) -> Option<(String, usize)> {
    if chars.get(i) == Some(&'(') {
        let mut depth = 0usize;
        let mut end = i;
        let mut angle = false;
        loop {
            match chars.get(end)? {
                '<' if end == i + 1 => angle = true,
                '>' if angle => angle = false,
                '\\' => end += 1,
                '(' if !angle => depth += 1,
                ')' if !angle => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            end += 1;
        }
        let inside: String = chars[i + 1..end].iter().collect();
        let inside = inside.trim_matches(BLANK);
        let url = match inside.strip_prefix('<').and_then(|s| s.split_once('>')) {
            Some((url, _)) => url,
            None => inside.split_whitespace().next().unwrap_or(""),
        };
        return Some((unescape(url), end + 1));
    }
    if chars.get(i) == Some(&'[') {
        let end = i + chars[i..].iter().position(|c| *c == ']')?;
        let name: String = chars[i + 1..end].iter().collect();
        let name = if name.is_empty() { label } else { &name };
        return links
            .get(&name.to_lowercase())
            .map(|u| (u.clone(), end + 1));
    }
    links.get(&label.to_lowercase()).map(|u| (u.clone(), i))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::styles::{from_html, to_html};

    fn html(markdown: &str) -> String {
        let (text, runs) = from_markdown(markdown);
        to_html(&text, &runs)
    }

    fn round(html: &str) {
        let (text, runs) = from_html(html);
        let md = to_markdown(&text, &runs);
        let (text2, runs2) = from_markdown(&md);
        assert_eq!(text2, text, "{md}");
        assert_eq!(to_html(&text2, &runs2), to_html(&text, &runs), "{md}");
    }

    #[test]
    fn markdown_inline_styles() {
        assert_eq!(
            html("a **b** *c* ***d*** __e__ _f_"),
            "<p>a <b>b</b> <i>c</i> <b><i>d</i></b> <b>e</b> <i>f</i></p>"
        );
        assert_eq!(
            html("*a **b** c*"),
            "<p><i>a </i><b><i>b</i></b><i> c</i></p>"
        );
        assert_eq!(
            html("~~x~~ snake_case_name 2 * 3 * 4 **open"),
            "<p><strike>x</strike> snake_case_name 2 * 3 * 4 **open</p>"
        );
        assert_eq!(
            html("`a*b*` \\*c\\* &amp; AT&T"),
            "<p><font face=\"monospace\">a*b*</font> *c* &amp; AT&amp;T</p>"
        );
        assert_eq!(html("[**t**](http://x.y \"T\") <https://z.w> [r] [s][r]\n\n[r]: /u"),
            "<p><a href=\"http://x.y\"><b>t</b></a> <a href=\"https://z.w\">https://z.w</a> <a href=\"/u\">r</a> <a href=\"/u\">s</a></p>\n<p></p>");
        assert_eq!(html("see https://a.b/c_(d). x<sup>2</sup><br>y [no] ![p](q.png)"),
            "<p>see <a href=\"https://a.b/c_(d)\">https://a.b/c_(d)</a>. x<sup>2</sup></p>\n<p>y [no] <a href=\"q.png\">p</a></p>");
    }

    #[test]
    fn markdown_blocks() {
        let md = "# One #\nTwo\nwraps  \nbreaks\n---\n\n- a\n  - [x] b\n1. c\n\n> q\n> r\n\n```rust\nlet *x*;\n\n  y\n```\n| H | I |\n|---|:-:|\n| 1 \\| 2 | **3** |\n***\nend\n";
        let (text, runs) = from_markdown(md);
        assert_eq!(text, "One\nTwo wraps\nbreaks\n\n• a\n  ☑ b\n1. c\n\n> q r\n\nlet *x*;\n\n  y\nH\tI\n1 | 2\t3\n────────\nend");
        let first = &runs.chars[0];
        assert_eq!((first.0, first.1["textsize"].as_str()), (3, "28"));
        assert_eq!(
            html("Title\n==="),
            "<p><font size=\"28\"><b>Title</b></font></p>"
        );
    }

    #[test]
    fn markdown_round_trips() {
        round("<p>plain</p>\n<p>second line</p>\n<p></p>\n<p>after a blank</p>");
        round(
            "<p>a<b>b</b>c <b>&quot;q&quot;</b>x <b>a</b><b><i>b</i></b> <i> i </i>j</p>"
                .replace("<i> i </i>", " <i>i</i> ")
                .as_str(),
        );
        round("<p># no &gt; * _a_ ~ [x](y) `c` | &lt;b&gt; &amp;amp; \\ 1 - 2</p>\n<p>- item</p>\n<p>+ x</p>\n<p>===</p>\n<p>---</p>");
        round("<p>  indented  </p>\n<p>\ttab</p>\n<p>• a</p>\n<p>  • <b>b</b></p>\n<p>☐ c</p>\n<p>1. d</p>\n<p>2. e</p>\n<p>text</p>");
        round("<p><font size=\"22\"><b>Head</b></font></p>\n<p>x<sup>2</sup> <u>u</u> <strike>s</strike> <a href=\"https://a.b\">t</a> <a href=\"https://a.b\">https://a.b</a> <font face=\"monospace\">co`de</font></p>\n<p></p>");
        round("<p><font face=\"monospace\">  fn x() {</font></p>\n<p><font face=\"monospace\">```</font></p>\n<p>after</p>\n<p>&gt; q</p>\n<p>&gt; r</p>\n<p>────────</p>");
    }
}
