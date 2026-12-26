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
