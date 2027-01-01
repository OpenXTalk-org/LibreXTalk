//! FNT-8: fonts from files. The font files are made here, with only the
//! tables that say what a font is called.

use super::*;
use crate::font_file::{alone, faces};

fn words(list: &[u16]) -> Vec<u8> {
    list.iter().flat_map(|n| n.to_be_bytes()).collect()
}

/// A font's tables: names as (platform, language, number, text), then its
/// weight and whether it is italic.
fn tables(
    names: &[(u16, u16, u16, &str)],
    weight: u16,
    italic: bool,
) -> Vec<(&'static [u8], Vec<u8>)> {
    let mut list = words(&[0, names.len() as u16, 6 + 12 * names.len() as u16]);
    let mut texts = Vec::new();
    for (platform, language, number, text) in names {
        let text = match platform {
            1 => text.as_bytes().to_vec(),
            _ => words(&text.encode_utf16().collect::<Vec<_>>()),
        };
        list.extend(words(&[
            *platform,
            1,
            *language,
            *number,
            text.len() as u16,
            texts.len() as u16,
        ]));
        texts.extend(text);
    }
    list.extend(texts);
    let mut style = words(&[4, 0, weight]);
    style.resize(62, 0);
    style.extend(words(&[u16::from(italic)]));
    vec![(b"OS/2", style), (b"name", list)]
}

/// A file with one font, or a collection of several.
fn file(fonts: &[Vec<(&'static [u8], Vec<u8>)>]) -> Vec<u8> {
    let mut out = Vec::new();
    if fonts.len() > 1 {
        out.extend(b"ttcf");
        out.extend(words(&[1, 0, 0, fonts.len() as u16]));
        out.resize(12 + 4 * fonts.len(), 0);
    }
    for (n, font) in fonts.iter().enumerate() {
        let start = out.len();
        if fonts.len() > 1 {
            out[12 + 4 * n..][..4].copy_from_slice(&(start as u32).to_be_bytes());
        }
        out.extend(words(&[1, 0, font.len() as u16, 0, 0, 0]));
        let mut at = start + 12 + 16 * font.len();
        for (tag, data) in font {
            out.extend(*tag);
            out.extend([0; 4]);
            out.extend((at as u32).to_be_bytes());
            out.extend((data.len() as u32).to_be_bytes());
            at += data.len().next_multiple_of(4);
        }
        for (_, data) in font {
            out.extend(data);
            out.resize(out.len().next_multiple_of(4), 0);
        }
    }
    out
}

fn plain(name: &str) -> Vec<u8> {
    file(&[tables(&[(3, 0x409, 1, name)], 400, false)])
}

#[test]
fn fnt_8_a_font_file_is_read() {
    // English is the name, whatever comes first; the family with every
    // weight in it is the one systems list.
    let light = tables(
        &[
            (1, 0, 1, "Old Mac"),
            (3, 0x40C, 1, "Écriture"),
            (3, 0x409, 1, "Runes Light"),
            (3, 0x409, 16, "Runes"),
        ],
        300,
        true,
    );
    let found = faces(&file(std::slice::from_ref(&light)));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].family, "Runes");
    assert_eq!(found[0].also.as_deref(), Some("Runes Light"));
    assert_eq!((found[0].weight, found[0].italic), ((300, 300), true));
    // A variable font has a range of weights.
    let mut variable = tables(&[(1, 0, 1, "Wide")], 400, false);
    let mut axis = words(&[1, 0, 16, 2, 1, 20, 0, 0]);
    axis.extend(b"wght");
    axis.extend(words(&[100, 0, 400, 0, 900, 0, 0, 256]));
    variable.push((b"fvar", axis));
    assert_eq!(faces(&file(&[variable]))[0].weight, (100, 900));
    // Each font of a collection can be a file of its own.
    let both = file(&[light, tables(&[(0, 0, 1, "Ogham")], 700, false)]);
    let names: Vec<String> = faces(&both).into_iter().map(|f| f.family).collect();
    assert_eq!(names, ["Runes", "Ogham"]);
    let second = alone(&both, 1).unwrap();
    assert_eq!(faces(&second)[0].family, "Ogham");
    assert_eq!(faces(&second)[0].weight, (700, 700));
    assert!(alone(&second, 0).is_none());
    // Cut short anywhere, or not a font: nothing, and no panic.
    for end in 0..both.len() {
        faces(&both[..end]);
        alone(&both[..end], 1);
    }
    for at in 0..both.len() {
        let mut bad = both.clone();
        bad[at] = 255;
        faces(&bad);
        alone(&bad, 1);
    }
    assert!(faces(b"{\\rtf1}").is_empty());
}

fn with_fonts(script: &str) -> (Interpreter, Capture) {
    let mut host = Capture::default();
    host.data_files
        .insert("/f/runes.ttf".into(), plain("Runes"));
    host.data_files
        .insert("/f/ogham.otf".into(), plain("Ogham"));
    host.data_files
        .insert("/f/notes.txt".into(), b"no font".to_vec());
    let mut interp = Interpreter::new();
    interp.run_source(script, &mut host).unwrap();
    (interp, host)
}

#[test]
fn fnt_8_start_and_stop_using_a_font_file() {
    let (interp, host) = with_fonts(
        r#"put the number of lines of the fontNames into tCount
start using font file "/f/runes.ttf"
put "[" & the result & "]"
put "file:/f/ogham.otf" into tFile
start using font file tFile
put the fontFilesInUse
put (the number of lines of the fontNames) - tCount
put "Runes" is among the lines of the fontNames
start using font file "/f/runes.ttf"
put the number of lines of the fontFilesInUse
start using font file "/f/notes.txt"
put the result
start using font file "/f/none.ttf"
put the result
stop using font file tFile
put "[" & the result & "]" && the fontFilesInUse
put "Ogham" is among the lines of the fontNames
stop using font file tFile
put the result"#,
    );
    assert_eq!(
        host.out,
        [
            "[]",
            "/f/runes.ttf\n/f/ogham.otf",
            "2",
            "true",
            "2",
            "can't load font file",
            "can't load font file",
            "[] /f/runes.ttf",
            "false",
            "The font file ogham.otf isn't in use",
        ]
    );
    assert!(host.warnings.is_empty());
    // What the page draws with: the file loaded again has a new address.
    let view = crate::json::to_json(&interp.view().unwrap(), crate::json::Layout::Minified, None);
    assert!(
        view.contains(r#""fonts":{"3.0":{"family":"Runes","weight":"400 400","italic":false}}"#),
        "{view}"
    );
    assert_eq!(interp.font_bytes("3.0"), Some(plain("Runes")));
    assert_eq!(interp.font_bytes("1.0"), None);
}

#[test]
fn fnt_8_globally_is_only_for_this_program() {
    let (_, host) = with_fonts(
        "start using font file \"/f/runes.ttf\" globally\nput \"[\" & the result & \"]\" && the fontFilesInUse",
    );
    assert_eq!(host.out, ["[] /f/runes.ttf"]);
    assert_eq!(host.warnings.len(), 1);
    assert!(host.warnings[0].contains("for this program only"));
}

#[test]
fn fnt_10_a_font_goes_with_its_stack() {
    let (mut interp, mut host) = with_fonts(
        r#"embed font file "/f/runes.ttf" in this stack
put "[" & the result & "]" && the customKeys["xtFonts"] of this stack
embed font file "/f/ogham.otf"
remove font file "ogham.otf" from this stack
remove font file "ogham.otf"
put the result
put "Runes" is among the lines of the fontNames
put "Ogham" is among the lines of the fontNames
put "[" & the fontFilesInUse & "]"
try
  embed font file "/f/notes.txt"
catch tError
  put tError
end try
try
  embed font file "/f/runes.ttf" in this card
catch tError
  put tError
end try
save this stack as "runes.xtstack""#,
    );
    assert_eq!(
        host.out,
        [
            "[] runes.ttf",
            "The stack has no font file ogham.otf",
            "true",
            "false",
            "[]",
            "embed font file: \"/f/notes.txt\" isn't a font file libreXTalk knows",
            "embed font file: a font is kept in a stack, not in card id 2 of stack \"Untitled\"",
        ]
    );
    let view = crate::json::to_json(&interp.view().unwrap(), crate::json::Layout::Minified, None);
    assert!(view.contains(r#""family":"Runes""#), "{view}");
    // The font itself isn't in the view, which is made for every redraw.
    assert!(!view.contains("runes.ttf"), "{view}");
    // The same address as long as the font is the same.
    assert_eq!(interp.fonts_view(), interp.fonts_view());
    assert!(!interp.fonts_view().unwrap().is_empty());
    // In another program, where there is no such file.
    host.data_files.clear();
    host.out.clear();
    interp = Interpreter::new();
    assert!(interp.fonts_view().is_none());
    interp
        .run_source(
            r#"open stack "runes.xtstack"
put "Runes" is among the lines of the fontNames
set the destroyStack of this stack to true
close this stack"#,
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["true"]);
    // It goes when the stack leaves memory.
    assert!(interp.fonts_view().is_none());
}

#[test]
fn fnt_10_a_font_not_to_be_embedded_says_so() {
    let mut font = tables(&[(3, 0x409, 1, "Mine")], 400, false);
    font[0].1[9] = 2;
    let mut host = Capture::default();
    host.data_files.insert("/f/mine.ttf".into(), file(&[font]));
    let mut interp = Interpreter::new();
    let script = "embed font file \"/f/mine.ttf\"\nput the result";
    interp.run_source(script, &mut host).unwrap();
    assert_eq!(
        host.out,
        ["The font in mine.ttf is marked as not to be embedded without its maker's permission"]
    );
}
