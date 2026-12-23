//! Word and sentence boundaries by the Unicode rules, for the `trueWord`
//! (CHK-22) and `sentence` (CHK-24) chunks.
//!
//! The rules are those of Unicode Standard Annex #29, "Unicode Text
//! Segmentation" (the word rules WB1 to WB999 and the sentence rules SB1 to
//! SB998), written from the published annex (see CLEANROOM.md). OpenXTalk
//! gets these chunks from ICU, which follows the same annex.
//!
//! xt-core has no dependencies, so there are no Unicode property tables
//! here: each character's class comes from Rust's own `char` methods
//! (`is_alphabetic`, `is_numeric`, `is_uppercase`, ...) and short lists of
//! the punctuation the rules name. That covers Latin, Greek, Cyrillic,
//! Arabic, Hebrew, Indic letters, digits, and the common punctuation and
//! marks. What it leaves out: ICU's dictionary for Chinese, Japanese, Thai
//! and Lao words (here each ideograph and each hiragana is a word by
//! itself, and Thai runs together), the Hebrew-letter rules WB7a to WB7c
//! (Hebrew letters are plain letters), and the exact emoji rules.

/// The short names `W` and `S` stand for the two class lists below.
use SentenceClass as S;
use WordClass as W;

/// A character's class for the word rules (UAX #29 table 3).
#[derive(Debug, Clone, Copy, PartialEq)]
enum WordClass {
    Cr,
    Lf,
    Newline,
    Extend,
    Zwj,
    RegionalIndicator,
    Format,
    Katakana,
    ALetter,
    SingleQuote,
    MidNumLet,
    MidLetter,
    MidNum,
    Numeric,
    ExtendNumLet,
    WSegSpace,
    /// An ideograph or hiragana: no rule joins them, but each is a word
    /// (ICU would join them by its dictionary).
    Ideograph,
    Other,
}

fn in_ranges(c: char, ranges: &[(u32, u32)]) -> bool {
    let c = c as u32;
    ranges.iter().any(|&(a, b)| (a..=b).contains(&c))
}

/// Combining marks and variation selectors: the most used ranges of
/// Grapheme_Extend, which the rules attach to the character before.
fn is_extend(c: char) -> bool {
    in_ranges(
        c,
        &[
            (0x0300, 0x036F),
            (0x0483, 0x0489),
            (0x0591, 0x05BD),
            (0x05BF, 0x05BF),
            (0x05C1, 0x05C2),
            (0x05C4, 0x05C5),
            (0x05C7, 0x05C7),
            (0x0610, 0x061A),
            (0x064B, 0x065F),
            (0x0670, 0x0670),
            (0x06D6, 0x06DC),
            (0x06DF, 0x06E4),
            (0x06E7, 0x06E8),
            (0x06EA, 0x06ED),
            (0x0900, 0x0903),
            (0x093A, 0x094F),
            (0x0951, 0x0957),
            (0x0962, 0x0963),
            (0x0981, 0x0983),
            (0x09BC, 0x09D7),
            (0x0E31, 0x0E31),
            (0x0E34, 0x0E3A),
            (0x0E47, 0x0E4E),
            (0x1AB0, 0x1AFF),
            (0x1DC0, 0x1DFF),
            (0x20D0, 0x20FF),
            (0x302A, 0x302F),
            (0x3099, 0x309A),
            (0xFE00, 0xFE0F),
            (0xFE20, 0xFE2F),
            (0x1F3FB, 0x1F3FF),
            (0xE0020, 0xE007F),
            (0xE0100, 0xE01EF),
        ],
    )
}

fn is_ideograph(c: char) -> bool {
    in_ranges(
        c,
        &[
            (0x3040, 0x309F), // hiragana
            (0x3400, 0x4DBF),
            (0x4E00, 0x9FFF),
            (0xF900, 0xFAFF),
            (0x20000, 0x3FFFF),
        ],
    )
}

fn word_class(c: char) -> W {
    match c {
        '\r' => W::Cr,
        '\n' => W::Lf,
        '\u{000B}' | '\u{000C}' | '\u{0085}' | '\u{2028}' | '\u{2029}' => W::Newline,
        '\u{200D}' => W::Zwj,
        '\'' => W::SingleQuote,
        '.' | '\u{2018}' | '\u{2019}' | '\u{2024}' | '\u{FE52}' | '\u{FF07}' | '\u{FF0E}' => {
            W::MidNumLet
        }
        ':' | '\u{00B7}' | '\u{0387}' | '\u{055F}' | '\u{05F4}' | '\u{2027}' | '\u{FE13}'
        | '\u{FE55}' | '\u{FF1A}' => W::MidLetter,
        ',' | ';' | '\u{037E}' | '\u{0589}' | '\u{060C}' | '\u{060D}' | '\u{066C}' | '\u{07F8}'
        | '\u{2044}' | '\u{FE10}' | '\u{FE14}' | '\u{FE50}' | '\u{FE54}' | '\u{FF0C}'
        | '\u{FF1B}' => W::MidNum,
        '_'
        | '\u{202F}'
        | '\u{203F}'
        | '\u{2040}'
        | '\u{2054}'
        | '\u{FE33}'
        | '\u{FE34}'
        | '\u{FE4D}'..='\u{FE4F}'
        | '\u{FF3F}' => W::ExtendNumLet,
        ' '
        | '\u{1680}'
        | '\u{2000}'..='\u{2006}'
        | '\u{2008}'..='\u{200A}'
        | '\u{205F}'
        | '\u{3000}' => W::WSegSpace,
        '\u{00AD}' | '\u{200E}' | '\u{200F}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}' => W::Format,
        '\u{1F1E6}'..='\u{1F1FF}' => W::RegionalIndicator,
        '\u{30A0}'..='\u{30FF}'
        | '\u{31F0}'..='\u{31FF}'
        | '\u{32D0}'..='\u{32FE}'
        | '\u{3300}'..='\u{3357}'
        | '\u{FF66}'..='\u{FF9D}' => W::Katakana,
        _ if is_extend(c) => W::Extend,
        _ if is_ideograph(c) => W::Ideograph,
        _ if c.is_numeric() => W::Numeric,
        _ if c.is_alphabetic() => W::ALetter,
        _ => W::Other,
    }
}

/// One character with the marks after it (rule WB4): its byte range and
/// the class of its first character.
struct Unit<C> {
    start: usize,
    end: usize,
    class: C,
}

/// Group `text` into units: each character, with the Extend, Format and
/// ZWJ characters after it (WB4, SB5), except after a line break, which
/// stands alone (WB3a, SB4).
fn units<C: Copy>(
    text: &str,
    class: impl Fn(char) -> C,
    attaches: impl Fn(C) -> bool,
    breaks: impl Fn(C) -> bool,
) -> Vec<Unit<C>> {
    let mut out: Vec<Unit<C>> = Vec::new();
    for (i, c) in text.char_indices() {
        let k = class(c);
        let end = i + c.len_utf8();
        match out.last_mut() {
            Some(last) if attaches(k) && !breaks(last.class) => last.end = end,
            _ => out.push(Unit {
                start: i,
                end,
                class: k,
            }),
        }
    }
    out
}

fn is_ahletter(k: W) -> bool {
    k == W::ALetter
}

fn is_mid_letter(k: W) -> bool {
    matches!(k, W::MidLetter | W::MidNumLet | W::SingleQuote)
}

fn is_mid_num(k: W) -> bool {
    matches!(k, W::MidNum | W::MidNumLet | W::SingleQuote)
}

/// Whether a word boundary falls between unit `i - 1` and unit `i`.
fn word_break(u: &[Unit<W>], i: usize, text: &str) -> bool {
    let before = u[i - 1].class;
    let after = u[i].class;
    let at = |j: usize| u.get(j).map(|x| x.class);
    use W::*;
    // WB3 to WB3b: a CR LF pair stays together; any line break stands alone.
    if before == Cr && after == Lf {
        return false;
    }
    if matches!(before, Cr | Lf | Newline) || matches!(after, Cr | Lf | Newline) {
        return true;
    }
    // WB3c: a ZWJ joins an emoji after it (the emoji is taken to be any
    // character from the symbol blocks).
    if text[u[i - 1].start..u[i - 1].end].ends_with('\u{200D}') {
        let c = text[u[i].start..].chars().next().unwrap_or(' ') as u32;
        if (0x2600..=0x27BF).contains(&c) || c >= 0x1F000 {
            return false;
        }
    }
    // WB3d: runs of spaces stay together.
    if before == WSegSpace && after == WSegSpace {
        return false;
    }
    // WB5 to WB7: letters, with one inner apostrophe, period, or colon.
    if is_ahletter(before) && is_ahletter(after) {
        return false;
    }
    if is_ahletter(before) && is_mid_letter(after) && at(i + 1).is_some_and(is_ahletter) {
        return false;
    }
    if i >= 2 && at(i - 2).is_some_and(is_ahletter) && is_mid_letter(before) && is_ahletter(after) {
        return false;
    }
    // WB8 to WB12: numbers, with one inner comma or period, and letters
    // next to digits.
    if matches!(
        (before, after),
        (Numeric, Numeric) | (ALetter, Numeric) | (Numeric, ALetter)
    ) {
        return false;
    }
    if i >= 2 && at(i - 2) == Some(Numeric) && is_mid_num(before) && after == Numeric {
        return false;
    }
    if before == Numeric && is_mid_num(after) && at(i + 1) == Some(Numeric) {
        return false;
    }
    // WB13 to WB13b: katakana runs, and connectors like `_`.
    if before == Katakana && after == Katakana {
        return false;
    }
    if matches!(before, ALetter | Numeric | Katakana | ExtendNumLet) && after == ExtendNumLet {
        return false;
    }
    if before == ExtendNumLet && matches!(after, ALetter | Numeric | Katakana) {
        return false;
    }
    // WB15, WB16: flags are pairs of regional indicators.
    if before == RegionalIndicator && after == RegionalIndicator {
        let run = (0..i)
            .rev()
            .take_while(|&j| u[j].class == RegionalIndicator)
            .count();
        return run % 2 == 0;
    }
    // WB999.
    true
}

/// The byte ranges of the trueWords of `text` (CHK-22): the pieces between
/// word boundaries that hold a letter, a digit, or an ideograph. Spaces and
/// punctuation between them belong to no trueWord.
pub fn true_word_spans(text: &str) -> Vec<(usize, usize)> {
    let u = units(
        text,
        word_class,
        |k| matches!(k, W::Extend | W::Format | W::Zwj),
        |k| matches!(k, W::Cr | W::Lf | W::Newline),
    );
    let mut out = Vec::new();
    let mut start = 0;
    for i in 0..u.len() {
        let ends_here = i + 1 == u.len() || word_break(&u, i + 1, text);
        if ends_here {
            let piece = &u[start..=i];
            let is_word = piece.iter().any(|x| {
                matches!(
                    x.class,
                    W::ALetter | W::Numeric | W::Katakana | W::Ideograph
                )
            });
            if is_word {
                out.push((piece[0].start, piece[piece.len() - 1].end));
            }
            start = i + 1;
        }
    }
    out
}

/// A character's class for the sentence rules (UAX #29 table 4).
#[derive(Debug, Clone, Copy, PartialEq)]
enum SentenceClass {
    Cr,
    Lf,
    Sep,
    Extend,
    Format,
    Sp,
    Lower,
    Upper,
    OLetter,
    Numeric,
    ATerm,
    SContinue,
    STerm,
    Close,
    Other,
}

fn sentence_class(c: char) -> S {
    match c {
        '\r' => S::Cr,
        '\n' => S::Lf,
        '\u{0085}' | '\u{2028}' | '\u{2029}' => S::Sep,
        '.' | '\u{2024}' | '\u{FE52}' | '\u{FF0E}' => S::ATerm,
        '!'
        | '?'
        | '\u{0589}'
        | '\u{061F}'
        | '\u{06D4}'
        | '\u{0700}'..='\u{0702}'
        | '\u{0964}'
        | '\u{0965}'
        | '\u{203C}'
        | '\u{203D}'
        | '\u{2047}'..='\u{2049}'
        | '\u{3002}'
        | '\u{FE56}'
        | '\u{FE57}'
        | '\u{FF01}'
        | '\u{FF1F}'
        | '\u{FF61}' => S::STerm,
        ',' | '-' | ':' | ';' | '\u{055D}' | '\u{060C}' | '\u{060D}' | '\u{07F8}' | '\u{1802}'
        | '\u{1808}' | '\u{2013}' | '\u{2014}' | '\u{3001}' | '\u{FE10}' | '\u{FE11}'
        | '\u{FE13}' | '\u{FE31}' | '\u{FE32}' | '\u{FE50}' | '\u{FE51}' | '\u{FE55}'
        | '\u{FE58}' | '\u{FE63}' | '\u{FF0C}' | '\u{FF0D}' | '\u{FF1A}' | '\u{FF1B}'
        | '\u{FF64}' => S::SContinue,
        // Quotation marks and opening and closing brackets.
        '"'
        | '\''
        | '('
        | ')'
        | '['
        | ']'
        | '{'
        | '}'
        | '\u{00AB}'
        | '\u{00BB}'
        | '\u{2018}'..='\u{201F}'
        | '\u{2039}'
        | '\u{203A}'
        | '\u{3008}'..='\u{3011}'
        | '\u{3014}'..='\u{301B}'
        | '\u{FF08}'
        | '\u{FF09}'
        | '\u{FF3B}'
        | '\u{FF3D}'
        | '\u{FF5B}'
        | '\u{FF5D}'
        | '\u{FF62}'
        | '\u{FF63}' => S::Close,
        '\u{00AD}' | '\u{200B}'..='\u{200F}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}' => S::Format,
        _ if is_extend(c) => S::Extend,
        _ if c.is_whitespace() => S::Sp,
        _ if c.is_lowercase() => S::Lower,
        _ if c.is_uppercase() => S::Upper,
        _ if c.is_numeric() => S::Numeric,
        _ if c.is_alphabetic() => S::OLetter,
        _ => S::Other,
    }
}

fn is_para_sep(k: S) -> bool {
    matches!(k, S::Sep | S::Cr | S::Lf)
}

fn is_saterm(k: S) -> bool {
    matches!(k, S::STerm | S::ATerm)
}

/// Whether a sentence boundary falls between unit `i - 1` and unit `i`.
fn sentence_break(u: &[Unit<S>], i: usize) -> bool {
    use S::*;
    let before = u[i - 1].class;
    let after = u[i].class;
    // SB3, SB4: CR LF together; a break after any paragraph separator.
    if before == Cr && after == Lf {
        return false;
    }
    if is_para_sep(before) {
        return true;
    }
    // Look back over `SATerm Close* Sp*` ending just before `i`.
    let mut j = i;
    let spaces = {
        let mut n = 0;
        while j > 0 && u[j - 1].class == Sp {
            j -= 1;
            n += 1;
        }
        n
    };
    let closes = {
        let mut n = 0;
        while j > 0 && u[j - 1].class == Close {
            j -= 1;
            n += 1;
        }
        n
    };
    let term = if j > 0 { Some(u[j - 1].class) } else { None };
    let Some(term) = term.filter(|&t| is_saterm(t)) else {
        return false; // SB998: no terminator before, so no break.
    };
    // SB6: a period before a digit, as in 3.14.
    if spaces == 0 && closes == 0 && term == ATerm && after == Numeric {
        return false;
    }
    // SB7: an initial, as in U.S.A: a letter, a period, a capital.
    if spaces == 0
        && closes == 0
        && term == ATerm
        && after == Upper
        && j >= 2
        && matches!(u[j - 2].class, Upper | Lower)
    {
        return false;
    }
    // SB8: after a period, a sentence goes on when the next letter is
    // lowercase ("etc. and so on").
    if term == ATerm {
        let next_letter = u[i..]
            .iter()
            .map(|x| x.class)
            .find(|k| matches!(k, OLetter | Upper | Lower) || is_para_sep(*k) || is_saterm(*k));
        if next_letter == Some(Lower) {
            return false;
        }
    }
    // SB8a: more punctuation goes with the sentence.
    if matches!(after, SContinue | STerm | ATerm) {
        return false;
    }
    // SB9, SB10: closing quotes and brackets, then spaces, then one line
    // break go with the sentence.
    if spaces == 0 && matches!(after, Close | Sp) || is_para_sep(after) {
        return false;
    }
    if after == Sp {
        return false;
    }
    // SB11: otherwise the sentence ends here.
    true
}

/// The byte ranges of the sentences of `text` (CHK-24). Each sentence keeps
/// the spaces after it and one line break, so the sentences run on from
/// each other and together are the whole text.
pub fn sentence_spans(text: &str) -> Vec<(usize, usize)> {
    let u = units(
        text,
        sentence_class,
        |k| matches!(k, S::Extend | S::Format),
        is_para_sep,
    );
    let mut out = Vec::new();
    let mut start = 0;
    for i in 1..=u.len() {
        if i == u.len() || sentence_break(&u, i) {
            out.push((u[start].start, u[i - 1].end));
            start = i;
        }
    }
    out
}
