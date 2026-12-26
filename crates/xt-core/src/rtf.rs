//! The RTFText of a field (STY-6): its text and styles as Rich Text Format,
//! for word processors and the clipboard.
//!
//! Written from Microsoft's published RTF specification (docs only,
//! CLEANROOM.md). Reading takes the character formatting a field can hold
//! and skips the rest (pictures, style sheets, headers, page layout).

use crate::error::XtError;
use crate::styles::{normalize_style, Runs, Style};

/// Write text and its runs as RTF. Sizes are half-points, as RTF counts
/// them; each run is a group, so what it sets ends with it.
pub fn to_rtf(text: &str, runs: &Runs) -> String {
    // Font 0 and color 0 are the reader's own, which no run names.
    let mut fonts: Vec<&str> = vec!["Helvetica"];
    let mut colors: Vec<(u8, u8, u8)> = Vec::new();
    for (_, style) in &runs.chars {
        if let Some(f) = style.get("textfont") {
            if !fonts[1..].contains(&f.as_str()) {
                fonts.push(f);
            }
        }
        for key in ["forecolor", "backcolor"] {
            if let Some(c) = style.get(key).and_then(|c| rgb(c)) {
                if !colors.contains(&c) {
                    colors.push(c);
                }
            }
        }
    }
    let mut out = String::from("{\\rtf1\\ansi\\ansicpg1252\\deff0\\uc1{\\fonttbl");
    for (i, font) in fonts.iter().enumerate() {
        let name: String = font.chars().filter(|c| *c != ';').collect();
        out.push_str(&format!("{{\\f{i}\\fnil {}", escape(&name)));
        out.push_str(";}");
    }
    out.push_str("}{\\colortbl;");
    for (r, g, b) in &colors {
        out.push_str(&format!("\\red{r}\\green{g}\\blue{b};"));
    }
    out.push_str("}\n");
    let color_index = |c: &str| {
        rgb(c)
            .and_then(|c| colors.iter().position(|x| *x == c))
            .map(|i| i + 1)
    };
    let mut chars = text.chars();
    let mut pieces: Vec<(String, Style)> = runs
        .pieces(text.chars().count())
        .into_iter()
        .map(|(len, style)| (chars.by_ref().take(len).collect(), style))
        .collect();
    // With line settings (PAR-4), each return stands outside the runs'
    // groups, as a group's end would undo the settings before it.
    let mut line = 0;
    if !runs.lines.is_empty() {
        out.push_str(&line_codes(&runs.line(0)));
        pieces = pieces
            .into_iter()
            .flat_map(|(piece, style)| {
                let parts: Vec<&str> = piece.split('\n').collect();
                let mut out = vec![(parts[0].to_string(), style.clone())];
                for part in &parts[1..] {
                    out.push(("\n".to_string(), Style::new()));
                    out.push((part.to_string(), style.clone()));
                }
                out
            })
            .filter(|(piece, _)| !piece.is_empty())
            .collect();
    }
    for (piece, style) in &pieces {
        if piece == "\n" && !runs.lines.is_empty() {
            line += 1;
            out.push_str("\\par\n");
            out.push_str(&line_codes(&runs.line(line)));
            continue;
        }
        let mut codes = String::new();
        if let Some(i) = style
            .get("textfont")
            .and_then(|f| fonts[1..].iter().position(|x| x == f))
        {
            codes.push_str(&format!("\\f{}", i + 1));
        }
        if let Some(n) = number(style, "textsize") {
            codes.push_str(&format!("\\fs{}", (n * 2.0).round() as i64));
        }
        for name in style
            .get("textstyle")
            .map(String::as_str)
            .unwrap_or("")
            .split(',')
        {
            codes.push_str(match name.to_lowercase().as_str() {
                "bold" => "\\b",
                "italic" => "\\i",
                "underline" => "\\ul",
                "strikeout" => "\\strike",
                "box" => "\\chbrdr\\brdrs",
                "threedbox" => "\\chbrdr\\brdroutset",
                "condensed" => "\\expndtw-20",
                "expanded" => "\\expndtw20",
                _ => "",
            });
        }
        if let Some(i) = style.get("forecolor").and_then(|c| color_index(c)) {
            codes.push_str(&format!("\\cf{i}"));
        }
        // Word reads one of these and macOS the other.
        if let Some(i) = style.get("backcolor").and_then(|c| color_index(c)) {
            codes.push_str(&format!("\\cb{i}\\highlight{i}"));
        }
        if let Some(n) = number(style, "textshift") {
            let code = if n < 0.0 { "up" } else { "dn" };
            codes.push_str(&format!("\\{code}{}", (n.abs() * 2.0).round() as i64));
        }
        let mut body = escape(piece);
        if !codes.is_empty() {
            body = format!("{{{codes} {body}}}");
        }
        let linked = style
            .get("textstyle")
            .is_some_and(|s| s.split(',').any(|n| n.eq_ignore_ascii_case("link")));
        if linked || style.contains_key("linktext") {
            let link = style.get("linktext").map(String::as_str).unwrap_or("");
            // A quote mark would end the address early.
            let link = escape(&link.replace('"', "%22"));
            body =
                format!("{{\\field{{\\*\\fldinst{{HYPERLINK \"{link}\"}}}}{{\\fldrslt {body}}}}}");
        }
        out.push_str(&body);
    }
    // Every paragraph ends with \par, the last one too, as Word writes.
    out.push_str("\\par\n}");
    out
}

/// RTF's names for the line settings (PAR-4), in twips: 20 to a pixel, as
/// OpenXTalk writes them.
const LINE_CODES: &[(&str, &str)] = &[
    ("fi", "firstindent"),
    ("li", "leftindent"),
    ("ri", "rightindent"),
    ("sb", "spaceabove"),
    ("sa", "spacebelow"),
];

/// What starts a line with these settings.
fn line_codes(settings: &Style) -> String {
    let mut out = "\\pard".to_string();
    for (code, key) in LINE_CODES {
        if let Some(n) = number(settings, key) {
            out.push_str(&format!("\\{code}{}", (n * 20.0) as i64));
        }
    }
    out.push(' ');
    out
}

fn number(style: &Style, key: &str) -> Option<f64> {
    style
        .get(key)?
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n != 0.0)
}

/// A color as 8-bit red, green, and blue; RTF has no transparency.
fn rgb(color: &str) -> Option<(u8, u8, u8)> {
    let hex = crate::color::parse(color).ok()??.to_hex();
    let part = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
    Some((part(1)?, part(3)?, part(5)?))
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' | '{' | '}' => {
                out.push('\\');
                out.push(c);
            }
            '\n' => out.push_str("\\par\n"),
            '\t' => out.push_str("\\tab "),
            '\u{20}'..='\u{7e}' => out.push(c),
            // UTF-16 units as signed numbers, then a `?` for old readers.
            _ => {
                for unit in c.encode_utf16(&mut [0; 2]) {
                    out.push_str(&format!("\\u{}?", *unit as i16));
                }
            }
        }
    }
    out
}

/// Groups whose text isn't the document's.
const SKIPPED: &[&str] = &[
    "stylesheet",
    "info",
    "pict",
    "object",
    "header",
    "headerl",
    "headerr",
    "headerf",
    "footer",
    "footerl",
    "footerr",
    "footerf",
    "footnote",
    "annotation",
    "xe",
    "tc",
    "listtext",
    "pntext",
    "themedata",
    "colorschememapping",
    "datastore",
    "latentstyles",
    "listtable",
    "listoverridetable",
    "revtbl",
    "rsidtbl",
    "generator",
    "filetbl",
    "nonshppict",
];

/// What a group's text is.
#[derive(Clone, Copy, PartialEq)]
enum Dest {
    Text,
    Fonts,
    Colors,
    /// A field's instruction, such as `HYPERLINK "address"`.
    Instruction,
    Skip,
}

#[derive(Clone)]
struct State {
    style: Style,
    /// The settings of the paragraph being read (PAR-4).
    line: Style,
    dest: Dest,
    /// How many characters stand in for one `\u` (for old readers).
    uc: usize,
    /// The fonts table's entry being read.
    font: i64,
}

#[derive(Default)]
struct Reader {
    text: String,
    pieces: Vec<(usize, Style)>,
    /// Each finished line's settings, and those at the last character.
    lines: Vec<Style>,
    last: Style,
    fonts: std::collections::BTreeMap<i64, String>,
    colors: Vec<Option<(u8, u8, u8)>>,
    color: (Option<u8>, Option<u8>, Option<u8>),
    instruction: String,
    /// The first half of a character outside the BMP.
    high: Option<u16>,
}

impl Reader {
    fn add(&mut self, c: char, state: &State) {
        match state.dest {
            Dest::Text => {
                self.text.push(c);
                if c == '\n' {
                    self.lines.push(state.line.clone());
                }
                self.last.clone_from(&state.line);
                match self.pieces.last_mut() {
                    Some((n, style)) if *style == state.style => *n += 1,
                    _ => self.pieces.push((1, state.style.clone())),
                }
            }
            Dest::Fonts if c != ';' => self.fonts.entry(state.font).or_default().push(c),
            Dest::Colors if c == ';' => {
                let (r, g, b) = std::mem::take(&mut self.color);
                let set = r.is_some() || g.is_some() || b.is_some();
                self.colors
                    .push(set.then(|| (r.unwrap_or(0), g.unwrap_or(0), b.unwrap_or(0))));
            }
            Dest::Instruction => self.instruction.push(c),
            _ => {}
        }
    }

    /// Color `n` of the table as `#RRGGBB`; none for the automatic one.
    fn color(&self, n: i64) -> Option<String> {
        let (r, g, b) = (*self.colors.get(usize::try_from(n).ok()?)?)?;
        Some(format!("#{r:02X}{g:02X}{b:02X}"))
    }
}

fn put(style: &mut Style, key: &str, value: Option<String>) {
    match value {
        Some(v) => style.insert(key.to_string(), v),
        None => style.remove(key),
    };
}

/// Turn one text style on or off.
fn switch(style: &mut Style, name: &str, on: bool) {
    let old = style.get("textstyle").cloned().unwrap_or_default();
    let mut names: Vec<&str> = old
        .split(',')
        .filter(|n| !n.is_empty() && !n.eq_ignore_ascii_case(name))
        .collect();
    if on {
        names.push(name);
    }
    let joined = normalize_style(&names.join(",")).unwrap_or_default();
    put(style, "textstyle", Some(joined).filter(|s| !s.is_empty()));
}

/// Characters 128 to 159 of Windows code page 1252; the rest are Latin-1.
const CP1252: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

/// Read RTF into text and runs.
pub fn from_rtf(rtf: &str) -> Result<(String, Runs), XtError> {
    if rtf.trim().is_empty() {
        return Ok((String::new(), Runs::default()));
    }
    if !rtf.trim_start().starts_with("{\\rtf") {
        return Err(XtError::new(
            "The RTFText must be RTF, which starts with {\\rtf",
        ));
    }
    let chars: Vec<char> = rtf.chars().collect();
    let mut r = Reader::default();
    let mut state = State {
        style: Style::new(),
        line: Style::new(),
        dest: Dest::Text,
        uc: 1,
        font: 0,
    };
    let mut stack: Vec<State> = Vec::new();
    // Characters still to pass over after a `\u`.
    let mut pass = 0usize;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        match c {
            '{' => {
                stack.push(state.clone());
                pass = 0;
                continue;
            }
            '}' => {
                pass = 0;
                match stack.pop() {
                    Some(s) => state = s,
                    None => break,
                }
                if stack.is_empty() {
                    break;
                }
                continue;
            }
            '\n' | '\r' => continue,
            '\\' => {}
            _ => {
                if pass > 0 {
                    pass -= 1;
                } else {
                    r.add(c, &state);
                }
                continue;
            }
        }
        let Some(&next) = chars.get(i) else { break };
        // A control symbol: one character that isn't a letter.
        if !next.is_ascii_alphabetic() {
            i += 1;
            let shown = match next {
                '\'' => {
                    let hex: String = chars[i..chars.len().min(i + 2)].iter().collect();
                    i += hex.chars().count();
                    u8::from_str_radix(&hex, 16).ok().map(|b| match b {
                        0x80..=0x9f => CP1252[usize::from(b - 0x80)],
                        _ => char::from(b),
                    })
                }
                '~' => Some('\u{a0}'),
                '_' => Some('\u{2011}'),
                '\n' | '\r' => Some('\n'),
                '\\' | '{' | '}' => Some(next),
                '*' => {
                    // `\*\word`: a group to skip if the word isn't known.
                    let word: String = chars[i..]
                        .iter()
                        .skip_while(|c| **c == '\\' || c.is_whitespace())
                        .take_while(|c| c.is_ascii_alphabetic())
                        .collect();
                    if word != "fldinst" {
                        state.dest = Dest::Skip;
                    }
                    None
                }
                _ => None,
            };
            if let Some(c) = shown {
                if pass > 0 {
                    pass -= 1;
                } else {
                    r.add(c, &state);
                }
            }
            continue;
        }
        // A control word, its number, and the space that ends it.
        let mut word = String::new();
        while let Some(c) = chars.get(i).filter(|c| c.is_ascii_alphabetic()) {
            word.push(*c);
            i += 1;
        }
        let mut digits = String::new();
        if chars.get(i) == Some(&'-') && chars.get(i + 1).is_some_and(char::is_ascii_digit) {
            digits.push('-');
            i += 1;
        }
        while let Some(c) = chars.get(i).filter(|c| c.is_ascii_digit()) {
            digits.push(*c);
            i += 1;
        }
        if chars.get(i) == Some(&' ') {
            i += 1;
        }
        let n: Option<i64> = digits.parse().ok();
        if word == "bin" {
            i = i.saturating_add(usize::try_from(n.unwrap_or(0)).unwrap_or(0));
            continue;
        }
        if pass > 0 {
            pass -= 1;
            continue;
        }
        if state.dest == Dest::Skip {
            continue;
        }
        let on = n != Some(0);
        let style = &mut state.style;
        match word.as_str() {
            "fonttbl" => state.dest = Dest::Fonts,
            "colortbl" => state.dest = Dest::Colors,
            "fldinst" => {
                state.dest = Dest::Instruction;
                r.instruction.clear();
            }
            "fldrslt" => {
                let mut words = r.instruction.trim().splitn(2, char::is_whitespace);
                if words
                    .next()
                    .is_some_and(|w| w.eq_ignore_ascii_case("HYPERLINK"))
                {
                    let rest = words.next().unwrap_or("").trim();
                    let link = match rest.strip_prefix('"') {
                        Some(quoted) => quoted.split('"').next().unwrap_or(""),
                        None => rest,
                    };
                    switch(style, "link", true);
                    put(
                        style,
                        "linktext",
                        Some(link.to_string()).filter(|l| !l.is_empty()),
                    );
                }
                r.instruction.clear();
            }
            w if SKIPPED.contains(&w) => state.dest = Dest::Skip,
            "red" => r.color.0 = n.and_then(|n| u8::try_from(n).ok()),
            "green" => r.color.1 = n.and_then(|n| u8::try_from(n).ok()),
            "blue" => r.color.2 = n.and_then(|n| u8::try_from(n).ok()),
            "uc" => state.uc = usize::try_from(n.unwrap_or(1)).unwrap_or(1),
            "u" => {
                let unit = n.unwrap_or(0) as u16;
                let text = match (r.high.take(), unit) {
                    (_, 0xD800..=0xDBFF) => {
                        r.high = Some(unit);
                        None
                    }
                    (Some(high), _) => char::decode_utf16([high, unit]).next(),
                    (None, _) => char::decode_utf16([unit]).next(),
                };
                if let Some(c) = text {
                    r.add(c.unwrap_or('\u{fffd}'), &state);
                }
                pass = state.uc;
            }
            "f" if state.dest == Dest::Fonts => state.font = n.unwrap_or(0),
            "f" => {
                let font = r.fonts.get(&n.unwrap_or(0)).map(|f| f.trim().to_string());
                put(style, "textfont", font.filter(|f| !f.is_empty()));
            }
            "fs" => {
                let size = n.filter(|n| *n > 0);
                let size = size.map(|n| crate::format_number(n as f64 / 2.0));
                put(style, "textsize", size);
            }
            "pard" => state.line.clear(),
            "fi" | "li" | "ri" | "sb" | "sa" => {
                let key = LINE_CODES.iter().find(|(code, _)| *code == word);
                let pixels = (n.unwrap_or(0) as f64 / 20.0).to_string();
                if let Some((_, key)) = key {
                    let value = crate::styles::line_value(key, &pixels).ok();
                    put(&mut state.line, key, value.filter(|v| v != "0"));
                }
            }
            "plain" => style.retain(|k, _| k == "linktext"),
            "b" => switch(style, "bold", on),
            "i" => switch(style, "italic", on),
            "ul" | "uld" | "uldb" | "ulw" | "ulth" | "ulwave" => switch(style, "underline", on),
            "ulnone" => switch(style, "underline", false),
            "strike" | "striked" => switch(style, "strikeout", on),
            "chbrdr" => switch(style, "box", true),
            "brdroutset" => {
                switch(style, "box", false);
                switch(style, "threeDBox", true);
            }
            "expnd" | "expndtw" => {
                switch(style, "condensed", n.unwrap_or(0) < 0);
                switch(style, "expanded", n.unwrap_or(0) > 0);
            }
            "cf" => put(style, "forecolor", r.color(n.unwrap_or(0))),
            "cb" | "chcbpat" | "highlight" => put(style, "backcolor", r.color(n.unwrap_or(0))),
            "super" | "sub" | "nosupersub" | "up" | "dn" => {
                let half = |sign: f64, n: i64| {
                    (n != 0).then(|| crate::format_number(sign * n as f64 / 2.0))
                };
                let shift = match word.as_str() {
                    "super" if on => Some("-4".to_string()),
                    "sub" if on => Some("4".to_string()),
                    "up" => half(-1.0, n.unwrap_or(6)),
                    "dn" => half(1.0, n.unwrap_or(6)),
                    _ => None,
                };
                put(style, "textshift", shift);
            }
            _ => {
                let c = match word.as_str() {
                    "par" | "line" | "sect" | "page" | "row" => '\n',
                    "tab" | "cell" => '\t',
                    "emdash" => '—',
                    "endash" => '–',
                    "emspace" => '\u{2003}',
                    "enspace" => '\u{2002}',
                    "bullet" => '•',
                    "lquote" => '‘',
                    "rquote" => '’',
                    "ldblquote" => '“',
                    "rdblquote" => '”',
                    _ => continue,
                };
                r.add(c, &state);
            }
        }
    }
    // The last paragraph's own end isn't a line of its own.
    if r.text.ends_with('\n') {
        r.text.pop();
        if let Some((n, _)) = r.pieces.last_mut() {
            *n -= 1;
        }
    } else {
        r.lines.push(r.last);
    }
    // Line ends carry no style, as in htmlText (STY-4).
    let styles = r
        .pieces
        .into_iter()
        .flat_map(|(n, s)| std::iter::repeat_n(s, n));
    let pieces: Vec<(usize, Style)> = r
        .text
        .chars()
        .zip(styles)
        .map(|(c, s)| (1, if c == '\n' { Style::new() } else { s }))
        .collect();
    Ok((r.text, Runs::from_pieces(pieces).with_lines(r.lines)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::styles::{from_html, to_html};

    #[test]
    fn rtf_round_trips() {
        let html = "<p>a <b>b</b> <i><u>c</u></i> {x} \\y</p>\n<p></p>\n<p>\t<font face=\"Georgia\" size=\"20.5\" color=\"#FF0000\" bgcolor=\"#FFFF00\">é 😀 “q”</font> x<sup>2</sup> H<sub>2</sub>O</p>\n<p><a href=\"https://x.org/?a=1\">link</a> <box>box</box> <threedbox>3</threedbox> <expanded>e</expanded> <condensed>c</condensed> <strike>s</strike></p>\n<p></p>";
        let (text, runs) = from_html(html);
        let rtf = to_rtf(&text, &runs);
        assert!(rtf.is_ascii());
        let (text2, runs2) = from_rtf(&rtf).unwrap();
        assert_eq!(text2, text);
        assert_eq!(to_html(&text2, &runs2), to_html(&text, &runs));
        // Plain text stays plain.
        assert_eq!(
            from_rtf(&to_rtf("a\n\nb\n", &Runs::default())).unwrap(),
            ("a\n\nb\n".to_string(), Runs::default())
        );
    }

    #[test]
    fn other_programs_rtf_is_read() {
        let rtf = r"{\rtf1\ansi\ansicpg1252\cocoartf2761
{\fonttbl\f0\fswiss\fcharset0 Helvetica;\f1\fnil\fcharset0 Menlo-Regular;}
{\colortbl;\red255\green255\blue255;\red0\green0\blue255;}
{\*\expandedcolortbl;;\cssrgb\c0\c0\c100000;}
{\stylesheet{\s0 Normal;}}{\info{\title Hidden}}
\pard\f0\fs24 \cf0 Caf\'e9 \
\b bold\b0 , \f1\cf2 \u8364\'80 code\par}";
        let (text, runs) = from_rtf(rtf).unwrap();
        assert_eq!(text, "Café \nbold, € code");
        assert_eq!(
            to_html(&text, &runs),
            "<p><font face=\"Helvetica\" size=\"12\">Café </font></p>\n<p><font face=\"Helvetica\" size=\"12\"><b>bold</b></font><font face=\"Helvetica\" size=\"12\">, </font><font face=\"Menlo-Regular\" size=\"12\" color=\"#0000FF\">€ code</font></p>"
        );
        assert!(from_rtf("just text").is_err());
        assert_eq!(from_rtf("").unwrap().0, "");
    }
}
