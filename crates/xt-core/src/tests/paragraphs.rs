//! The settings of single lines of a field (PAR-1 to PAR-5): firstIndent,
//! leftIndent, rightIndent, spaceAbove, spaceBelow. Answers marked
//! "observed" are OXT-Beyond 9.7.1's, 2026-12-25.
use super::*;

/// A field with these lines, and a handler that says what each line sets:
/// `text L<leftIndent> F<firstIndent> A<spaceAbove>;`.
fn field(script: &str) -> Vec<String> {
    run(&format!(
        r#"function brief
  put empty into r
  repeat with i = 1 to the number of lines of field "f"
    put line i of field "f" && "L" & the leftIndent of line i of field "f" && "F" & the firstIndent of line i of field "f" && "A" & the spaceAbove of line i of field "f" & ";" after r
  end repeat
  return r
end brief

create field "f"
put "one" & return & "two" & return & "three" & return & "four" into field "f"
{script}"#
    ))
}

/// Line 2 has every kind of setting, lines 3 and 4 a leftIndent.
const SET: &str = r#"set the leftIndent of line 2 to 3 of field "f" to 10
set the leftIndent of line 4 of field "f" to 6
set the firstIndent of line 2 of field "f" to 5
set the spaceAbove of line 2 of field "f" to 8
"#;

#[test]
fn lines_have_settings_and_a_field_its_first_indent() {
    // PAR-1, PAR-2 (observed): unset is empty, the effective value is the
    // field's or 0, and lines that differ are mixed.
    let out = field(
        r#"put the firstIndent of field "f" & "," & the firstIndent of line 2 of field "f" & "," & the effective firstIndent of line 2 of field "f"
set the firstIndent of field "f" to 12
put the firstIndent of field "f" & "," & the firstIndent of line 2 of field "f" & "," & the effective firstIndent of line 2 of field "f"
set the firstIndent of line 2 of field "f" to -5
put the firstIndent of line 2 of field "f" && the effective firstIndent of line 2 of field "f" && the effective firstIndent of line 1 to 2 of field "f"
put "[" & the leftIndent of line 1 of field "f" & "]" && the effective leftIndent of line 1 of field "f"
set the leftIndent of line 2 to 3 of field "f" to 10
put the leftIndent of line 2 to 3 of field "f" && the leftIndent of line 1 to 3 of field "f"
set the leftIndent of line 2 of field "f" to empty
put "[" & the leftIndent of line 2 of field "f" & "]""#,
    );
    assert_eq!(
        out,
        ["0,,0", "12,,12", "-5 -5 mixed", "[] 0", "10 mixed", "[]"]
    );
}

#[test]
fn a_smaller_chunk_stands_for_the_lines_it_is_in() {
    // PAR-2 (observed): any character of a line says and sets the line's.
    let out = field(
        r#"set the leftIndent of char 1 of line 4 of field "f" to 6
put the leftIndent of line 4 of field "f" && the leftIndent of word 1 of line 4 of field "f"
set the rightIndent of char 1 to 5 of field "f" to 77
put the rightIndent of line 1 of field "f" && the rightIndent of line 2 of field "f" & "," & the rightIndent of line 3 of field "f"
set the spaceBelow of char 1 to 4 of field "f" to 3
put the spaceBelow of line 1 of field "f" & "," & the spaceBelow of line 2 of field "f"
select before line 3 of field "f"
set the spaceBelow of the selection to 9
put the spaceBelow of line 3 of field "f" && the spaceBelow of the selection"#,
    );
    assert_eq!(out, ["6 6", "77 77,", "3,", "9 9"]);
}

#[test]
fn a_setting_is_whole_pixels() {
    // PAR-2 (observed): rounded; space is never negative; what isn't a
    // number, or is too large, is an error and changes nothing.
    let out = field(
        r#"set the leftIndent of line 1 of field "f" to 2.6
set the spaceAbove of line 1 of field "f" to -5
put the leftIndent of line 1 of field "f" && the spaceAbove of line 1 of field "f"
repeat for each item v in "abc,40000,-40000"
  try
    set the leftIndent of line 1 of field "f" to v
  catch e
    put e
  end try
end repeat
put the leftIndent of line 1 of field "f"
set the firstIndent of field "f" to -2.6
put the firstIndent of field "f"
set the firstIndent of field "f" to empty
put the firstIndent of field "f""#,
    );
    assert_eq!(out[0], "3 0");
    assert_eq!(
        out[1],
        "The leftIndent is a number of pixels from -32767 to 32767, not \"abc\""
    );
    assert_eq!(out[4..], ["3", "-3", "0"]);
}

#[test]
fn a_whole_field_has_only_the_first_indent() {
    // PAR-2 (observed): the others are an error on a field.
    for script in [
        "put the leftIndent of field \"f\"",
        "put the effective spaceAbove of field \"f\"",
        "set the spaceBelow of field \"f\" to 4",
    ] {
        let e = run_err(&format!("create field \"f\"\n{script}"));
        assert!(
            e.message.contains("belongs to the lines of a field"),
            "{e:?}"
        );
    }
}

#[test]
fn settings_go_along_with_their_lines() {
    // PAR-3: each step as observed.
    let out = field(&format!(
        r#"{SET}put brief()
put return after char 1 of line 2 of field "f"
put brief()
delete char 6 of field "f"
put brief()
delete char 4 of field "f"
put brief()
delete line 1 of field "f"
put brief()
put "new" & return before line 1 of field "f"
put brief()
put return & "last" after field "f"
put brief()
put "a" & return & "b" into line 2 of field "f"
put brief()"#
    ));
    assert_eq!(
        out,
        [
            "one L F A;two L10 F5 A8;three L10 F A;four L6 F A;",
            "one L F A;t L10 F5 A8;wo L10 F5 A8;three L10 F A;four L6 F A;",
            "one L F A;two L10 F5 A8;three L10 F A;four L6 F A;",
            "onetwo L F A;three L10 F A;four L6 F A;",
            "three L10 F A;four L6 F A;",
            "new L10 F A;three L10 F A;four L6 F A;",
            "new L10 F A;three L10 F A;four L6 F A;last L6 F A;",
            "new L10 F A;a L10 F A;b L10 F A;four L6 F A;last L6 F A;",
        ]
    );
}

#[test]
fn a_line_taken_out_never_gives_its_settings_to_the_next() {
    // PAR-3: lines are compared whole, so two that begin alike (`apple`
    // and `avocado`) aren't taken for one line.
    let out = run(r#"create field "f"
put "apple" & return & "avocado" & return & "fig,date" & return & "end" into field "f"
set the leftIndent of line 1 of field "f" to 40
set the leftIndent of line 3 of field "f" to 7
delete line 1 of field "f"
put the leftIndent of line 1 of field "f" & "," & the leftIndent of line 2 of field "f"
replace comma with return in field "f"
put the leftIndent of line 2 of field "f" && the leftIndent of line 3 of field "f" & "," & the leftIndent of line 4 of field "f"
put empty into line 2 of field "f"
put the leftIndent of line 2 of field "f""#);
    assert_eq!(out, [",7", "7 7,", "7"]);
}

#[test]
fn html_and_styled_text_hold_the_settings() {
    // PAR-4: written as OpenXTalk does (observed), and read back the same.
    let out = field(&format!(
        r#"{SET}set the rightIndent of line 2 of field "f" to 4
set the spaceBelow of line 2 of field "f" to 9
put the htmlText of line 1 to 2 of field "f"
put the styledText of field "f" into a
put a[2]["style"]["spaceBelow"] && a[4]["style"]["leftIndent"] & "," & a[1]["style"]
create field "g"
set the htmlText of field "g" to the htmlText of field "f"
put the htmlText of field "g" is the htmlText of field "f"
put empty into field "g"
set the styledText of field "g" to a
put the htmlText of field "g" is the htmlText of field "f"
set the RTFText of field "g" to the RTFText of field "f"
put the htmlText of field "g" is the htmlText of field "f"
put char 1 of (the RTFText of field "f") & (the RTFText of field "f" contains "\pard\fi100\li200\ri80\sb160\sa180 two")
set the htmlText of field "g" to "<p spaceabove=8 firstindent=-3>a<br>b</p><p>c</p><p leftindent=abc>d</p>"
put the htmlText of field "g"
set the htmlText of line 1 of field "g" to "<p leftindent=3>z</p>"
put the htmlText of line 1 to 2 of field "g""#
    ));
    assert_eq!(out[0], "<p>one</p>\n<p firstindent=\"5\" leftindent=\"10\" rightindent=\"4\" spaceabove=\"8\" spacebelow=\"9\">two</p>");
    assert_eq!(out[1..5], ["9 6,", "true", "true", "true"]);
    assert_eq!(out[5], "{true");
    assert_eq!(
        out[6],
        "<p firstindent=\"-3\" spaceabove=\"8\">a</p>\n<p firstindent=\"-3\" spaceabove=\"8\">b</p>\n<p>c</p>\n<p leftindent=\"0\">d</p>"
    );
    assert_eq!(
        out[7],
        "<p leftindent=\"3\">z</p>\n<p firstindent=\"-3\" spaceabove=\"8\">b</p>"
    );
}

#[test]
fn rtf_keeps_settings_beside_runs_that_cross_lines() {
    // PAR-4: a bold run over two lines doesn't undo the second's settings.
    let out = field(
        r#"set the textStyle of line 1 to 3 of field "f" to "bold"
set the leftIndent of line 2 of field "f" to 20
set the spaceBelow of line 4 of field "f" to 5
put the htmlText of field "f" into was
set the RTFText of field "f" to the RTFText of field "f"
put the htmlText of field "f" is was"#,
    );
    assert_eq!(out, ["true"]);
}

#[test]
fn spacing_makes_a_field_s_text_taller() {
    // PAR-5: the engine's own estimate, where there is no page to measure.
    let out = field(
        r#"put the formattedHeight of field "f" into h
set the spaceAbove of line 2 of field "f" to 8
set the spaceBelow of line 2 of field "f" to 9
put (the formattedHeight of field "f") - h"#,
    );
    assert_eq!(out, ["17"]);
}

/// A field whose lines are `a`, `b`, ... with these list settings, one of
/// `style/depth` for each line (`-` for none).
fn list(lines: &str, after: &str) -> Vec<String> {
    let mut script = String::from("create field \"f\"\n");
    let mut text = Vec::new();
    for (n, line) in lines.split(',').enumerate() {
        text.push(char::from(b'a' + n as u8).to_string());
        if let Some((style, depth)) = line.trim().split_once('/') {
            let n = n + 1;
            script += &format!("set the listStyle of line {n} of field \"f\" to \"{style}\"\nset the listDepth of line {n} of field \"f\" to {depth}\n");
        }
    }
    let text = text.join("\" & return & \"");
    let start = format!("\nput \"{text}\" into field \"f\"\n");
    run(&(script.replacen('\n', &start, 1) + after))
}

#[test]
fn list_settings_hold_together() {
    // PAR-8 (observed)
    let out = field(
        r#"function L n
  return the listStyle of line n of field "f" & "," & the listDepth of line n of field "f" & "," & the listIndent of line n of field "f" & "," & the listIndex of line n of field "f" & "," & the firstIndent of line n of field "f"
end L
put L(1) && "[" & the effective listStyle of line 1 of field "f" & the effective listDepth of line 1 of field "f" & "]"
set the listDepth of line 1 of field "f" to 2
put L(1)
set the listIndent of line 2 of field "f" to -30
put L(2)
set the firstIndent of line 2 of field "f" to 5
put L(2)
set the listIndent of line 2 of field "f" to 50
put L(2)
set the listIndex of line 3 of field "f" to 4
put L(3)
set the listStyle of line 3 of field "f" to "Decimal"
set the listDepth of line 3 of field "f" to 3
set the listStyle of line 3 of field "f" to "disc"
put L(3)
set the listDepth of line 3 of field "f" to empty
put L(3)
set the listStyle of line 3 of field "f" to empty
put L(3)
put the listStyle of line 1 to 3 of field "f"
repeat for each item s in "0,17"
  try
    set the listDepth of line 1 of field "f" to s
  catch e
    put e
  end try
end repeat
try
  set the listStyle of line 1 of field "f" to "none"
catch e
  put e
end try
try
  put the listStyle of field "f"
catch e
  put char 1 to 27 of e
end try"#,
    );
    assert_eq!(
        out,
        [
            ",,,, []",
            "disc,2,,,",
            "disc,1,30,,",
            "disc,1,5,,5",
            "disc,1,50,,",
            ",,,4,",
            "disc,3,,4,",
            "disc,1,,4,",
            ",,,4,",
            "mixed",
            "The listDepth is a number from 1 to 16, not \"0\"",
            "The listDepth is a number from 1 to 16, not \"17\"",
            "The listStyle is one of disc, circle, square, decimal, lower latin, upper latin, lower roman, upper roman, skip, or empty, not \"none\"",
            "The listStyle belongs to th",
        ]
    );
}

#[test]
fn lists_are_numbered_by_depth() {
    // PAR-7 (observed), but for the letters past z.
    let marks = |lines: &[(&str, &str, &str)]| -> Vec<String> {
        let lines: Vec<crate::styles::Style> = lines
            .iter()
            .map(|(style, depth, index)| {
                let all = [
                    ("liststyle", style),
                    ("listdepth", depth),
                    ("listindex", index),
                ];
                let set = all.iter().filter(|(_, v)| !v.is_empty());
                set.map(|(k, v)| (k.to_string(), v.to_string())).collect()
            })
            .collect();
        let marks = crate::styles::list_marks(&lines);
        let text = |m: Option<crate::styles::ListMark>| m.map_or("-".into(), |m| m.text);
        marks.into_iter().map(text).collect()
    };
    assert_eq!(
        marks(&[
            ("decimal", "1", ""),
            ("decimal", "2", ""),
            ("decimal", "2", ""),
            ("decimal", "1", ""),
            ("skip", "1", ""),
            ("decimal", "1", ""),
            ("lower latin", "1", ""),
            ("upper roman", "1", "1994"),
            ("upper roman", "1", ""),
            ("", "", ""),
            ("upper roman", "1", ""),
            ("lower latin", "1", "26"),
            ("lower latin", "1", ""),
            ("upper latin", "3", "703"),
            ("disc", "1", ""),
            ("circle", "2", ""),
            ("square", "1", ""),
        ]),
        [
            "1.", "1.", "2.", "2.", "", "3.", "a.", "MCMXCIV.", "MCMXCV.", "-", "I.", "z.", "aa.",
            "AAA.", "•", "◦", "▪"
        ]
    );
}

#[test]
fn lists_go_through_every_form() {
    // PAR-10: the html is OpenXTalk's own (observed).
    let lines = "decimal/1,decimal/2,decimal/2,decimal/1,skip/1,decimal/1,-,disc/1,lower latin/3,circle/2,-,-,skip/2,upper roman/1";
    let html = r#"<ol type="1">
<li>
<p>a</p>
</li>
<ol type="1">
<li>
<p>b</p>
</li>
<li>
<p>c</p>
</li>
</ol><li>
<p>d</p>
<p>e</p>
</li>
<li>
<p>f</p>
</li>
</ol><p>g</p>"#;
    let out = list(
        lines,
        r#"put the htmlText of line 1 to 7 of field "f"
set the listIndent of line 2 of field "f" to 40
set the leftIndent of line 2 of field "f" to 7
set the listIndex of line 8 of field "f" to 3
set the listIndex of line 1 of field "f" to 5
put the htmlText of field "f" into h
put the RTFText of field "f" into r
put the styledText of field "f" into s
put s[2]["style"]["listStyle"] & "," & s[2]["style"]["listDepth"] & "," & s[2]["style"]["listIndent"] & "," & s[1]["style"]["listIndex"]
set the htmlText of field "f" to h
put the htmlText of field "f" is h
set the styledText of field "f" to s
put the htmlText of field "f" is h
set the listIndex of line 8 of field "f" to empty
put the htmlText of field "f" into h
set the RTFText of field "f" to r
put the htmlText of field "f" is h
"#,
    );
    assert_eq!(&out[1..], ["decimal,2,40,5", "true", "true", "true"]);
    assert_eq!(out[0], html);
}

#[test]
fn a_web_page_s_lists_are_read() {
    // PAR-10
    let out = run(r#"create field "f"
set the htmlText of field "f" to "<ul>" & return & "  <li>x</li>" & return & "  <li>y<ol start='3'><li><b>z</b> 1</li></ol></li></ul> after<ol><li><p>w<br>v</p><p>u</p></li></ol><p>q</p><link>"
repeat with i = 1 to the number of lines of field "f"
  put line i of field "f" & "," & the listStyle of line i of field "f" & "," & the listDepth of line i of field "f" & "," & the listIndex of line i of field "f"
end repeat
set the RTFText of field "f" to "{\rtf1{\*\listtable{\list{\listlevel\levelnfc23{\leveltext\'01\uc0\u9642 ;}}\listid9}}{\*\listoverridetable{\listoverride\listid9\ls1}}\pard\li720\fi-360\ls1\ilvl0 {\listtext x\tab}one\par\pard two}"
put the listStyle of line 1 of field "f" & "," & the listIndent of line 1 of field "f" & "," & the leftIndent of line 1 of field "f" & "," & the listStyle of line 2 of field "f" & "," & the text of field "f"
put "p" & return & "q" into field "f"
set the listStyle of line 1 of field "f" to "decimal"
set the listIndex of line 1 of field "f" to 5
put return & "new" after line 1 of field "f"
put the listStyle of line 2 of field "f" & "," & the listIndex of line 2 of field "f" & "," & the listIndex of line 1 of field "f"
"#);
    assert_eq!(
        out,
        [
            "x,disc,1,",
            "y,disc,1,",
            "z 1,decimal,2,3",
            " after,,,",
            "w,decimal,1,",
            "v,skip,1,",
            "u,skip,1,",
            "q,,,",
            "square,18,18,,one\ntwo",
            "decimal,,5",
        ]
    );
}

// How whole lines look (PAR-12 to PAR-14), observed 2026-12-26.

#[test]
fn a_line_has_looks_of_its_own() {
    // PAR-12: values as OXT-Beyond gives them back, and what it refuses.
    let out = field(
        r#"repeat for each line p in "textAlign:LEFT" & return & "borderWidth:-1" & return & "borderWidth:2.6" & return & "padding:300" & return & "padding:4" & return & "borderColor:red" & return & "borderColor:zork" & return & "tabStops:40,30" & return & "dontWrap:false" & return & "dontWrap:x" & return & "hidden:true" & return & "textAlign:middle"
  set the itemDelimiter to ":"
  put item 1 of p into prop
  put item 2 of p into v
  try
    do "set the" && prop && "of line 2 of field 1 to v"
    do "put the" && prop && "of line 2 of field 1 into got"
    put prop && got
  catch e
    put prop && v && "refused"
  end try
end repeat
put the hidden of line 1 of field "f" && the hidden of line 1 to 2 of field "f"
put "[" & the padding of line 1 of field "f" & "]" && the effective padding of line 1 of field "f"
set the textAlign of field "f" to "center"
put the effective textAlign of line 1 of field "f" && the effective textAlign of line 2 of field "f""#,
    );
    assert_eq!(
        out,
        [
            "textAlign left",
            "borderWidth 0",
            "borderWidth 3",
            "padding 300 refused",
            "padding 4",
            "borderColor 255,0,0",
            "borderColor zork refused",
            "tabStops 40,70",
            "dontWrap false",
            "dontWrap x refused",
            "hidden true",
            "textAlign middle refused",
            "false mixed",
            "[] 0",
            "center left",
        ]
    );
}

#[test]
fn a_line_s_color_is_not_its_characters() {
    // PAR-13.
    let out = field(
        r#"set the backgroundColor of char 2 of line 3 of field "f" to "red"
put "[" & the backgroundColor of line 3 of field "f" & "]"
set the backgroundColor of line 3 of field "f" to "blue"
put the backgroundColor of line 3 of field "f" && "[" & the backgroundColor of char 1 of line 3 of field "f" & "]"
put the htmlText of line 3 of field "f"
set the backgroundColor of line 3 of field "f" to empty
put the htmlText of line 3 of field "f""#,
    );
    assert_eq!(
        out,
        [
            "[]",
            "0,0,255 []",
            "<p bgcolor=\"#0000FF\">t<font bgcolor=\"red\">h</font>ree</p>",
            "<p>t<font bgcolor=\"red\">h</font>ree</p>",
        ]
    );
}

#[test]
fn line_looks_go_through_every_form() {
    // PAR-14: htmlText's attributes are OpenXTalk's; RTFText has nothing for
    // dontWrap and hidden.
    let out = field(
        r#"set the textAlign of line 1 of field "f" to "right"
set the borderWidth of line 2 of field "f" to 2
set the borderColor of line 2 of field "f" to "red"
set the padding of line 2 of field "f" to 3
set the backgroundColor of line 2 of field "f" to "yellow"
set the tabStops of line 3 of field "f" to "40,90"
set the dontWrap of line 3 of field "f" to true
set the dontWrap of line 4 of field "f" to false
set the hidden of line 4 of field "f" to true
put the htmlText of field "f" into h
put h
create field "g"
set the htmlText of field "g" to h
put the htmlText of field "g" is h
set the styledText of field "g" to the styledText of field "f"
put the htmlText of field "g" is h
set the hidden of line 4 of field "f" to false
set the dontWrap of line 3 to 4 of field "f" to empty
set the RTFText of field "g" to the RTFText of field "f"
put the htmlText of field "g" is the htmlText of field "f"
set the htmlText of field "g" to "<p align='zork' hidden='false' borderwidth='x'>a</p>"
put the htmlText of field "g""#,
    );
    let html = "<p align=\"right\">one</p>\n<p bgcolor=\"#FFFF00\" bordercolor=\"#FF0000\" borderwidth=\"2\" padding=\"3\">two</p>\n<p nowrap tabstops=\"40,90\">three</p>\n<p wrap hidden>four</p>";
    let end = "<p borderwidth=\"0\" hidden>a</p>";
    assert_eq!(out, [html, "true", "true", "true", end]);
}

#[test]
fn borders_and_hidden_lines_change_a_field_s_height() {
    let out = field(
        r#"put the formattedHeight of field "f" into h
set the borderWidth of line 2 of field "f" to 5
set the padding of line 2 of field "f" to 7
put (the formattedHeight of field "f") - h
set the hidden of line 2 of field "f" to true
put (the formattedHeight of field "f") - h"#,
    );
    assert_eq!(out, ["24", "-16"]);
}
