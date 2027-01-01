//! Tests of chunks, searching, selections, and styled text.

use super::*;

// ----- chunk expressions -----------------------------------------------------

#[test]
fn reading_words_items_lines_and_characters() {
    assert_eq!(run("put word 2 of \"alpha beta gamma\""), vec!["beta"]);
    assert_eq!(run("put item 2 of \"a,b,c\""), vec!["b"]);
    assert_eq!(run("put char 3 of \"hello\""), vec!["l"]);
    assert_eq!(run("put character 2 of \"héllo\""), vec!["é"]);
    let script = "put \"one\" & return & \"two\" & return & \"three\" into x\nput line 2 of x";
    assert_eq!(run(script), vec!["two"]);
}

#[test]
fn ordinals() {
    assert_eq!(
        run("put the first word of \"alpha beta gamma\""),
        vec!["alpha"]
    );
    assert_eq!(run("put last word of \"alpha beta gamma\""), vec!["gamma"]);
    assert_eq!(run("put the third item of \"a,b,c,d\""), vec!["c"]);
    assert_eq!(run("put the middle word of \"a b c d e\""), vec!["c"]);
    assert_eq!(run("put the middle word of \"a b c d\""), vec!["c"]);
    assert_eq!(run("put mid item of \"a,b,c\""), vec!["b"]);
}

#[test]
fn ranges() {
    assert_eq!(run("put word 2 to 3 of \"a b c d\""), vec!["b c"]);
    assert_eq!(run("put item 2 to 3 of \"a,b,c,d\""), vec!["b,c"]);
    assert_eq!(run("put char 2 to 4 of \"hello\""), vec!["ell"]);
}

#[test]
fn out_of_range_reads_are_empty() {
    // CHK-15: as in HyperCard, LiveCode, and OpenXTalk, a chunk that does
    // not exist reads as empty, and the script goes on.
    let script = r#"
put "[" & character 5 of "1234" & "]"
put "[" & word 9 of "a b" & "]"
put "[" & word 0 of "a b" & "]"
put "[" & word 5 to 9 of "a b c d" & "]"
put "[" & word 3 to 2 of "a b c d" & "]"
put "[" & line 2 of empty & "]"
put "[" & item 4 of "a,b" & "]"
"#;
    assert_eq!(run(script), vec!["[]"; 7]);
    // A range that starts inside the text gives what is there.
    assert_eq!(run(r#"put word 3 to 9 of "a b c d""#), vec!["c d"]);
}

#[test]
fn nested_chunks() {
    let script = r#"
put "a b c" & return & "d e f g" into x
put word 3 of line 2 of x
put the last word of the first line of x
"#;
    assert_eq!(run(script), vec!["f", "c"]);
}

#[test]
fn of_in_and_from_are_interchangeable() {
    assert_eq!(run("put word 2 in \"a b c\""), vec!["b"]);
    assert_eq!(run("put word 2 from \"a b c\""), vec!["b"]);
}

#[test]
fn an_index_can_be_an_expression() {
    assert_eq!(run("put 1 into i\nput word i + 1 of \"a b c\""), vec!["b"]);
}

#[test]
fn a_chunk_binds_to_the_nearest_operand() {
    assert_eq!(run("put first word of \"a b\" & \"!\""), vec!["a!"]);
}

#[test]
fn counting_chunks() {
    assert_eq!(run("put the number of words in \"a b c\""), vec!["3"]);
    assert_eq!(run("put number of items in \"a,b,,d\""), vec!["4"]);
    assert_eq!(run("put the number of chars in \"héllo\""), vec!["5"]);
    assert_eq!(run("put the number of words in \"\""), vec!["0"]);
    let script = "put \"a\" & return & \"b\" into s\nput the number of lines in s";
    assert_eq!(run(script), vec!["2"]);
}

#[test]
fn chunk_words_are_still_ordinary_variable_names() {
    assert_eq!(run("put 5 into word\nput word"), vec!["5"]);
    assert_eq!(
        run("put 7 into word\nput word into line\nput line"),
        vec!["7"]
    );
    assert_eq!(run("put 3 into first\nput first"), vec!["3"]);
}

#[test]
fn a_line_can_start_with_a_chunk_expression() {
    assert_eq!(run("word 2 of \"a b c\""), vec!["b"]);
    assert_eq!(run("the first word of \"x y\""), vec!["x"]);
}

#[test]
fn a_chunk_can_be_stored() {
    assert_eq!(run("put word 2 of \"a b c\" into y\nput y"), vec!["b"]);
}

#[test]
fn any_picks_one_of_the_chunks() {
    assert_eq!(run("put any word of \"a a a\""), vec!["a"]);
    let out = run("put any item of \"x,y\"");
    assert!(out == vec!["x"] || out == vec!["y"]);
}

#[test]
fn item_delimiter() {
    assert_eq!(run("put the itemDelimiter"), vec![","]);
    assert_eq!(
        run("set the itemDelimiter to \";\"\nput item 2 of \"a;b;c\""),
        vec!["b"]
    );
    assert_eq!(
        run("set the itemDelimiter to \"::\"\nput item 2 of \"a::b::c\""),
        vec!["b"]
    );
    assert!(run_err("set the itemDelimiter to \"\"")
        .message
        .contains("empty"));
    assert!(run_err("set the colour to 1")
        .message
        .contains("itemDelimiter"));
}

#[test]
fn putting_into_chunks() {
    let base = "put \"a b c\" into s\n";
    assert_eq!(
        run(&format!("{base}put \"X\" into word 2 of s\nput s")),
        vec!["a X c"]
    );
    assert_eq!(
        run(&format!("{base}put \"X\" before word 2 of s\nput s")),
        vec!["a Xb c"]
    );
    assert_eq!(
        run(&format!("{base}put \"X\" after word 2 of s\nput s")),
        vec!["a bX c"]
    );
    assert_eq!(
        run(&format!("{base}put \"Z\" into last word of s\nput s")),
        vec!["a b Z"]
    );
    assert_eq!(
        run("put \"abc\" into s\nput \"X\" into char 2 of s\nput s"),
        vec!["aXc"]
    );
    assert_eq!(
        run("put \"a b c d\" into s\nput \"X\" into word 2 to 3 of s\nput s"),
        vec!["a X d"]
    );
}

#[test]
fn putting_into_a_chunk_of_a_chunk() {
    let script = r#"
put "one two" & return & "three four" into s
put "X" into word 2 of line 2 of s
put line 1 of s
put line 2 of s
"#;
    assert_eq!(run(script), vec!["one two", "three X"]);
}

#[test]
fn writes_past_the_end_grow_the_text() {
    assert_eq!(
        run("put \"a,b\" into s\nput \"z\" into item 4 of s\nput s"),
        vec!["a,b,,z"]
    );
    assert_eq!(
        run("put \"x\" into item 3 of fresh\nput fresh"),
        vec![",,x"]
    );
    assert_eq!(
        run("put \"a\" into s\nput \"z\" into line 3 of s\nput s"),
        vec!["a\n\nz"]
    );
    // CHK-16: words and characters have no empty pieces to add, so the
    // text goes at the end, never an error.
    assert_eq!(
        run("put \"a b\" into s\nput \"x\" into word 5 of s\nput s"),
        vec!["a bx"]
    );
    assert_eq!(
        run("put \"abc\" into s\nput \"x\" into char 10 of s\nput s"),
        vec!["abcx"]
    );
    assert_eq!(run("put \"x\" into word 2 of fresh\nput fresh"), vec!["x"]);
    // A range that runs past the end replaces what is there.
    assert_eq!(
        run("put \"a b c\" into s\nput \"x\" into word 2 to 9 of s\nput s"),
        vec!["a x"]
    );
    assert_eq!(
        run("put \"a,b\" into s\nput \"z\" into item 4 to 6 of s\nput s"),
        vec!["a,b,,z"]
    );
    // Before the start, and a range that ends before it starts: inserted
    // there.
    assert_eq!(
        run("put \"abc\" into s\nput \"x\" into char 0 of s\nput s"),
        vec!["xabc"]
    );
    assert_eq!(
        run("put \"abcd\" into s\nput \"x\" into char 3 to 2 of s\nput s"),
        vec!["abxcd"]
    );
    // `before` and `after` past the end, too.
    assert_eq!(
        run("put \"a b\" into s\nput \"x\" after word 7 of s\nput s"),
        vec!["a bx"]
    );
    // Deleting a chunk that doesn't exist does nothing.
    assert_eq!(
        run("put \"a b\" into s\ndelete word 7 of s\nput s"),
        vec!["a b"]
    );
}

#[test]
fn you_can_only_put_into_a_variable_or_a_chunk_of_one() {
    assert!(run_err("put 1 into \"abc\"").message.contains("variable"));
}

#[test]
fn looping_over_words() {
    let script = r#"
put "red green blue" into colors
repeat with i = 1 to the number of words in colors
  put word i of colors
end repeat
"#;
    assert_eq!(run(script), vec!["red", "green", "blue"]);
}

// ----- table chunks: row, column, cell (TBL-6 to TBL-8) ------------------------

/// A table in `t`: three rows, the second one cell short.
const TABLE: &str = "put \"a\" & tab & \"b\" & tab & \"c\" & return & \"d\" & tab & \"e\" & return & \"f\" & tab & \"g\" & tab & \"h\" into t\n";

/// Tabs shown as `|` and returns as `/`, to compare tables on one line.
fn shown(lines: Vec<String>) -> Vec<String> {
    lines
        .into_iter()
        .map(|l| l.replace('\t', "|").replace('\n', "/"))
        .collect()
}

#[test]
fn rows_are_lines_and_columns_are_a_cell_of_every_line() {
    // TBL-6: `row` is `line`; a column is that cell of each line, one a
    // line; `col` is MediaTalk's; the number of columns is the widest
    // line's; `last column` counts the table, not each line.
    let out = run(&format!(
        "{TABLE}put row 2 of t\nput column 2 of t\nput col 3 of t\n\
         put the number of columns of t && the number of rows of t\n\
         put last column of t\nput column 9 of t\n\
         repeat for each column c in t\n  put c\nend repeat\n\
         put \"e\" & return & \"x\" is among the columns of t"
    ));
    assert_eq!(
        shown(out),
        vec!["d|e", "b/e/g", "c//h", "3 3", "c//h", "//", "a/d/f", "b/e/g", "c//h", "false"]
    );
}

#[test]
fn putting_into_and_deleting_a_column_goes_line_by_line() {
    // TBL-6: line k of the value goes in row k's cell, short rows get
    // tabs, rows past the value's lines get an empty cell (or, before or
    // after, nothing); deleting takes
    // the cell and its tab from each line.
    let out = run(&format!(
        "{TABLE}put \"1\" & return & \"2\" & return & \"3\" & return & \"4\" into column 3 of t\nput t\n\
         put \"x\" before column 1 of t\nput t\n\
         delete column 2 of t\nput t\n\
         put empty into column 1 of t\nput t"
    ));
    assert_eq!(
        shown(out),
        vec![
            "a|b|1/d|e|2/f|g|3/||4",
            "xa|b|1/d|e|2/f|g|3/||4",
            "xa|1/d|2/f|3/|4",
            "|1/|2/|3/|4"
        ]
    );
}

#[test]
fn a_cell_is_column_then_row_unless_the_field_uses_mediatalk_s_order() {
    // TBL-8: `cell a,b` is column a of row b, as OpenXTalk names a table's
    // cells; in a field whose mediaTalkAddressing is true, row a and column
    // b, as in MediaTalk; putting into a cell past the end adds rows and
    // tabs.
    let out = run(&format!(
        "{TABLE}put cell 3,1 of t\nput \"X\" into cell 3,2 of t\nput row 2 of t\n\
         put \"Y\" into cell 2,5 of t\nput line 4 to 5 of t\n\
         create field \"F\"\nput \"a\" & tab & \"b\" & return & \"c\" & tab & \"d\" into field \"F\"\n\
         put cell 1,2 of field \"F\"\n\
         set the mediaTalkAddressing of field \"F\" to true\n\
         put cell 1,2 of field \"F\"\n\
         put \"Z\" into cell 2,1 of field \"F\"\nput field \"F\"\n\
         create pickList \"P\"\nput \"m\" & tab & \"n\" into pickList \"P\"\nput cell 1,2 of pickList \"P\"\n\
         put 2 into cell\nput cell\n\
         create button \"B\"\nset the text of button \"B\" to \"p\" & tab & \"q\"\nput cell 2,1 of button \"B\""
    ));
    assert_eq!(
        shown(out),
        vec!["c", "d|e|X", "/|Y", "c", "b", "a|b/Z|d", "n", "2", "q"]
    );
}

// ----- the cr constant -------------------------------------------------------

#[test]
fn cr_is_a_newline() {
    assert_eq!(run("put \"a\" & CR & \"b\""), vec!["a\nb"]);
    assert_eq!(run("put \"a\" & cr & \"b\""), vec!["a\nb"]);
    assert_eq!(run("put \"a\" & Cr & \"b\""), vec!["a\nb"]);
    assert_eq!(run("put cr = return"), vec!["true"]);
    assert_eq!(run("put cr = linefeed"), vec!["true"]);
    assert_eq!(run("put length(cr)"), vec!["1"]);
    assert_eq!(
        run("put the number of lines in (\"a\" & cr & \"b\")"),
        vec!["2"]
    );
    assert_eq!(run("put line 2 of (\"a\" & CR & \"b\")"), vec!["b"]);
}

#[test]
fn constants_cannot_be_assigned() {
    // HyperCard's own constants; `cr` gives way to a variable (MHC-25).
    assert!(run_err("put 5 into return").message.contains("constant"));
    assert!(run_err("put 5 into linefeed").message.contains("constant"));
    assert!(run_err("add 1 to pi").message.contains("constant"));
    assert!(run_err("put 1 into word 2 of space")
        .message
        .contains("constant"));
    assert!(run_err("repeat with space = 1 to 3; put 1; end repeat")
        .message
        .contains("constant"));
}

// ----- more character constants ----------------------------------------------

#[test]
fn character_constants() {
    assert_eq!(run("put \"a\" & tab & \"b\""), vec!["a\tb"]);
    assert_eq!(run("put \"a\" & comma & \"b\""), vec!["a,b"]);
    assert_eq!(run("put \"a\" & colon & \"b\""), vec!["a:b"]);
    assert_eq!(run("put \"a\" & slash & \"b\""), vec!["a/b"]);
    assert_eq!(run("put \"a\" & backslash & \"b\""), vec!["a\\b"]);
    assert_eq!(run("put \"a\" & space & \"b\""), vec!["a b"]);
    assert_eq!(run("put quote & \"hi\" & quote"), vec!["\"hi\""]);
    assert_eq!(run("put \"a\" & crlf & \"b\""), vec!["a\r\nb"]);
}

#[test]
fn character_constants_have_the_right_codes() {
    assert_eq!(run("put charToNum(tab)"), vec!["9"]);
    assert_eq!(run("put charToNum(return)"), vec!["10"]);
    assert_eq!(run("put charToNum(cr)"), vec!["10"]);
    assert_eq!(run("put charToNum(lf)"), vec!["10"]);
    assert_eq!(run("put charToNum(linefeed)"), vec!["10"]);
    assert_eq!(run("put charToNum(formfeed)"), vec!["12"]);
    assert_eq!(run("put charToNum(eof)"), vec!["4"]);
    assert_eq!(run("put charToNum(null)"), vec!["0"]);
    assert_eq!(run("put charToNum(space)"), vec!["32"]);
    assert_eq!(run("put charToNum(quote)"), vec!["34"]);
    assert_eq!(run("put charToNum(comma)"), vec!["44"]);
    assert_eq!(run("put charToNum(colon)"), vec!["58"]);
    assert_eq!(run("put charToNum(slash)"), vec!["47"]);
    assert_eq!(run("put charToNum(backslash)"), vec!["92"]);
    assert_eq!(run("put length(crlf)"), vec!["2"]);
    assert_eq!(run("put lf = linefeed"), vec!["true"]);
}

#[test]
fn constants_are_case_insensitive() {
    assert_eq!(run("put length(CRLF)"), vec!["2"]);
    assert_eq!(run("put TAB = tab"), vec!["true"]);
    assert_eq!(run("put Comma = comma"), vec!["true"]);
}

#[test]
fn a_tab_can_be_the_item_delimiter() {
    let script = "set the itemDelimiter to tab\nput item 2 of (\"a\" & tab & \"b\" & tab & \"c\")";
    assert_eq!(run(script), vec!["b"]);
}

#[test]
fn the_constants_hypercard_lacked_give_way_when_set() {
    // MHC-25: HyperCard had none of these, so its scripts may use them as
    // variables; unset, they are the constants.
    assert_eq!(
        run("put 1 into null\nput 2 into slash\nput 3 into crlf\nput null && slash && crlf"),
        ["1 2 3"]
    );
    assert_eq!(run("put charToNum(null) && slash"), ["0 /"]);
}

// ----- replace, sort, and the offset functions (TXT-1 to TXT-3) ---------------

#[test]
fn replace_changes_every_match_ignoring_case() {
    let script = r#"
put "The cat sat on the CAT mat" into t
replace "cat" with "dog" in t
put t
create field "F"
put "a-b-c" into field "F"
replace "-" with "+" in field "F"
put field "F"
put "one two" into u
replace "two" with "2" in word 2 of u
put u
"#;
    assert_eq!(
        run(script),
        vec!["The dog sat on the dog mat", "a+b+c", "one 2"]
    );
}

#[test]
fn a_handler_named_replace_still_works() {
    let script = "on replace x\n  put \"mine\" && x\nend replace\nreplace 5";
    assert_eq!(run(script), vec!["mine 5"]);
}

#[test]
fn sort_orders_lines_or_items() {
    let script = r#"
put "pear" & return & "Apple" & return & "fig" into t
sort t
put t
sort lines of t descending
put t
put "10,9,100,x,2" into n
sort items of n numeric
put n
sort items of n descending numeric
put n
"#;
    assert_eq!(
        run(script),
        vec![
            "Apple\nfig\npear",
            "pear\nfig\nApple",
            "2,9,10,100,x",
            "100,10,9,2,x"
        ]
    );
}

#[test]
fn sort_by_a_key_uses_each_and_keeps_ties_in_order() {
    let script = r#"
put "Ada 36" & return & "Bob 25" & return & "Cy 36" & return & "Di 19" into t
sort lines of t numeric by word 2 of each
put t
"#;
    assert_eq!(run(script), vec!["Di 19\nBob 25\nAda 36\nCy 36"]);
}

#[test]
fn the_offset_functions_find_pieces_and_can_skip() {
    let script = r#"
put offset("a", "banana")
put offset("a", "banana", 2)
put wordOffset("ell", "say hello world")
put itemOffset("c", "a,b,c,c", 3)
put lineOffset("B", "a" & return & "b")
put wordOffset("zz", "a b")
"#;
    assert_eq!(run(script), vec!["2", "2", "2", "1", "2", "0"]);
}

// ----- the caseSensitive and the wholeMatches (TXT-4) -------------------------

#[test]
fn the_case_sensitive_respects_case_for_the_rest_of_the_handler() {
    let script = r#"
on demo
  put "Abc" = "abc"
  set the caseSensitive to true
  put "Abc" = "abc"
  put "Hello" contains "hello"
  put "aAa" into t
  replace "a" with "x" in t
  put t
  put offset("B", "abB")
  put the caseSensitive
  inner
end demo
on inner
  put the caseSensitive && ("A" = "a")
end inner
demo
"#;
    assert_eq!(
        run(script),
        vec!["true", "false", "false", "xAx", "3", "true", "false true"]
    );
}

#[test]
fn the_whole_matches_needs_the_whole_piece() {
    let script = r#"
put wordOffset("ell", "say hello")
set the wholeMatches to true
put wordOffset("ell", "say hello")
put wordOffset("HELLO", "say hello")
"#;
    assert_eq!(run(script), vec!["2", "0", "2"]);
}

// ----- selection and find (SEL-1 to SEL-3, FND-1, FND-2) ----------------------

#[test]
fn select_chooses_text_and_the_selected_functions_describe_it() {
    let script = r#"
create field "F"
put "one two three" & return & "four five" into field "F"
select word 2 of field "F"
put the selectedText
put the selectedChunk
put the selectedLine && the selectedField
select line 2 of field 1
put the selectedText
select after word 1 of field 1
put the selectedChunk
select text of field 1
put the number of chars in the selectedText
select empty
put "[" & the selectedText & "]"
"#;
    assert_eq!(
        run(script),
        vec![
            "two",
            "char 5 to 7 of field 1",
            "line 1 of field 1 field 1",
            "four five",
            "char 4 to 3 of field 1",
            "23",
            "[]"
        ]
    );
}

#[test]
fn select_takes_a_chunk_within_a_chunk() {
    // SEL-1
    let script = r#"
create field "F"
put "one two" & return & "three four five" into field "F"
select word 2 of line 2 of field "F"
put the selectedText
select char 1 to 2 of word 3 of line 2 of field "F"
put the selectedText
select after word 1 of line 2 of field "F"
put the selectedChunk
"#;
    assert_eq!(run(script), vec!["four", "fi", "char 14 to 13 of field 1"]);
}

#[test]
fn the_backend_reports_what_the_person_selected() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create field \"F\"\nput \"héllo world\" into field \"F\"",
            &mut host,
        )
        .unwrap();
    interp
        .set_selection("field id 3 of stack id 1", 6, 11)
        .unwrap();
    interp
        .run_source("put the selectedText", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["world"]);
}

#[test]
fn find_goes_to_the_card_and_selects_the_match() {
    let script = r#"
create field "Notes"
put "apples and pears" into field "Notes"
create card "Two"
create field "Notes"
put "a pearl of wisdom" into field "Notes"
create card "Three"
go first card
find "pear"
put the short name of this card && the foundText && the foundChunk
find "pear"
put the short name of this card && the foundChunk
find whole "pear"
put the result
find string "ear"
put the foundText && the selectedText && the foundLine
find "zebra"
put the result && "[" & the foundText & "]"
"#;
    assert_eq!(
        run(script),
        vec![
            "card id 2 pear char 12 to 15 of field 1",
            "Two char 3 to 6 of field 1",
            "not found",
            "ear ear line 1 of field 1",
            "not found []"
        ]
    );
}

#[test]
fn find_in_a_field_and_whole_words() {
    let script = r#"
create field "A"
put "cat catalog" into field "A"
create field "B"
put "catalog" into field "B"
find whole "catalog" in field "B"
put the foundField && the foundChunk
find whole "cat"
put the foundChunk
"#;
    assert_eq!(
        run(script),
        vec!["field 2 char 1 to 7 of field 2", "char 1 to 3 of field 1"]
    );
}

// ----- players and browsers (PRT-11) ------------------------------------------

#[test]
fn negative_chunk_numbers_count_from_the_end() {
    // CHK-12
    let src = "put \"a,b,c\" into x
put item -1 of x
put item -2 to -1 of x
put \"z\" into item -1 of x
put x
delete item -3 of x
put x
put char -1 of \"hello\"";
    assert_eq!(run(src), vec!["c", "b,c", "a,b,z", "b,z", "o"]);
}

#[test]
fn select_before_or_after_a_field() {
    // SEL-1
    let src = "create field \"f\"
put \"hello\" into field \"f\"
select after field \"f\"
put the selectedChunk
select before field \"f\"
put the selectedChunk";
    let out = run(src);
    assert_eq!(out.len(), 2);
    assert!(out[0].starts_with("char 6 to 5"), "{out:?}");
    assert!(out[1].starts_with("char 1 to 0"), "{out:?}");
}

#[test]
fn focus_on_a_field_and_the_font_names() {
    // SEL-5, FNT-1
    let src = "create field \"f\"
put \"abc\" into field \"f\"
create button \"b\"
focus on button \"b\"
put the selectedField
focus on field \"f\"
put the selectedChunk
focus on nothing
put the selectedField
put line 1 of the fontNames
put \"Courier\" is among the lines of the fontNames
put line 4 to 10 of the fontNames";
    let out = run(src);
    assert_eq!(out[0], "");
    assert!(out[1].starts_with("char 4 to 3"), "{out:?}");
    assert_eq!(&out[2..5], ["", "sans-serif", "true"]);
    // FNT-4: the fonts named for their use.
    assert_eq!(
        out[5],
        "(Default)\n(Menu)\n(Message)\n(Styled Text)\n(System)\n(Text)\n(Tooltip)"
    );
}

#[test]
fn put_into_the_selection() {
    // SEL-6
    let src = "create field \"f\"
put \"hello world\" into field \"f\"
select word 2 of field \"f\"
put \"there\" into the selection
put field \"f\"
put \"!\" after the selectedText
put field \"f\"
put the selectedChunk";
    let out = run(src);
    assert_eq!(&out[..2], ["hello there", "hello there!"]);
    assert!(out[2].starts_with("char 13 to 12"), "{out:?}");
}

// ----- quick fixes from the collection survey ------

#[test]
fn type_puts_text_into_the_selection() {
    // SEL-7.
    let out = run(r#"
create field "f"
put "ac" into fld "f"
select after char 1 of fld "f"
type "b"
type "!" with shiftKey
put fld "f"
"#);
    assert_eq!(out, vec!["ab!c"]);
}

#[test]
fn a_scripts_own_type_handler_wins() {
    // SEL-7: `type` steps aside for a handler the script defines.
    let out = run(r#"
on type pWhat
  put "mine:" & pWhat
end type
type "x"
"#);
    assert_eq!(out, vec!["mine:x"]);
}

// ----- styled text (STY-1 to STY-5) ------

#[test]
fn chunks_of_fields_have_styles() {
    let out = run(r#"
create field "f"
put "a cat and a cat" & return & "second line" into fld "f"
set the textStyle of word 2 of fld "f" to "bold"
set the textStyle of word 5 of line 1 of fld "f" to "italic, bold"
set the textColor of line 2 of fld "f" to "red"
put the htmlText of fld "f"
put the textStyle of word 2 of fld "f"
put the textStyle of word 1 to 2 of fld "f"
put the textStyle of word 3 of fld "f"
put the foreColor of char 1 of line 2 of fld "f"
-- Replacing keeps every match styled as before (STY-2).
replace "cat" with "tiger" in fld "f"
put the htmlText of line 1 of fld "f"
put "the " before fld "f"
put the htmlText of line 1 of fld "f"
set the textStyle of line 1 of fld "f" to "plain"
put the htmlText of line 1 of fld "f"
"#);
    assert_eq!(
        out,
        vec![
            "<p>a <b>cat</b> and a <b><i>cat</i></b></p>\n<p><font color=\"red\">second line</font></p>",
            "bold",
            "mixed",
            "",
            "red",
            "<p>a <b>tiger</b> and a <b><i>tiger</i></b></p>",
            "<p>the a <b>tiger</b> and a <b><i>tiger</i></b></p>",
            "<p>the a tiger and a tiger</p>",
        ]
    );
}

#[test]
fn html_and_styled_text_set_a_fields_text_and_styles() {
    let out = run(r#"
create field "f"
set the htmlText of fld "f" to "<p>x <b>y</b></p><p>z &amp; <i>w</i></p>"
put fld "f"
put the textStyle of char 3 of fld "f"
put the styledText of fld "f" into s
put s[1]["runs"][2]["text"] && the keys of s[1]["runs"][2]["style"]["textStyle"]
put the number of elements of s
set the htmlText of fld "f" to empty
set the styledText of fld "f" to s
put the htmlText of fld "f"
set the htmlText of word 1 of fld "f" to "<u>An</u>"
put the htmlText of line 1 of fld "f"
"#);
    assert_eq!(
        out,
        vec![
            "x y\nz & w",
            "bold",
            "y bold",
            "2",
            "<p>x <b>y</b></p>\n<p>z &amp; <i>w</i></p>",
            "<p><u>An</u> <b>y</b></p>",
        ]
    );
}

#[test]
fn bad_text_styles_and_chunks_of_variables_are_errors() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let err = interp
        .run_source(
            "create field \"f\"\nput \"a\" into fld \"f\"\nset the textStyle of char 1 of fld \"f\" to \"sparkly\"",
            &mut host,
        )
        .unwrap_err();
    assert!(
        err.message.contains("isn't a text style"),
        "{}",
        err.message
    );
}

#[test]
fn styled_fields_are_saved_and_opened() {
    let mut host = Capture::default();
    let mut first = Interpreter::new();
    first
        .run_source(
            r#"create field "f"
put "a cat & a dog" & return & "x < y" into fld "f"
set the textStyle of word 2 of fld "f" to "bold"
set the textColor of line 2 of fld "f" to "red"
save this stack as "s.xtstack.html""#,
            &mut host,
        )
        .unwrap();
    let mut second = Interpreter::new();
    second
        .run_source(
            "open stack \"s.xtstack.html\"\nput the htmlText of fld \"f\"\nput fld \"f\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out[host.out.len() - 2..],
        [
            "<p>a <b>cat</b> &amp; a dog</p>\n<p><font color=\"red\">x &lt; y</font></p>",
            "a cat & a dog\nx < y"
        ]
    );
}

#[test]
fn html_text_keeps_spaces_tabs_and_carriage_returns() {
    // STY-4: text survives its htmlText exactly.
    let out = run(r#"
create field "f"
put "  a b  " & return & tab & "c" & numToChar(13) & "d" into tText
put tText into fld "f"
set the textStyle of word 2 of fld "f" to "bold"
put the htmlText of fld "f" into tHTML
set the htmlText of fld "f" to tHTML
put (fld "f" is tText) && (the length of fld "f" = the length of tText)
"#);
    assert_eq!(out, vec!["true true"]);
}

#[test]
fn the_selection_has_styles() {
    // STY-9: what a Font, Size, or Style menu does.
    let out = run(r#"
create field "F"
put "one two three" into field "F"
set the textSize of the selection to 99
select word 2 of field "F"
set the textSize of the selection to 20
set the textStyle of the selectedText to "bold"
set the textColor of the selectedChunk to "red"
put the textSize of the selection && the textStyle of the selection
put the htmlText of field "F"
"#);
    assert_eq!(
        out,
        vec![
            "20 bold",
            "<p>one <font size=\"20\" color=\"red\"><b>two</b></font> three</p>",
        ]
    );
}

#[test]
fn fields_as_rtf_and_markdown() {
    // STY-6, STY-7.
    let out = run(r##"
create field "F"
set the markdownText of field "F" to "# Title" & return & "a **b** [c](u)" & return & "- one"
put field "F"
put the textStyle of word 2 of line 2 of field "F"
put the markdownText of field "F"
put the markdownText of word 2 of line 2 of field "F"
put the RTFText of field "F" into tRTF
put tRTF begins with "{\rtf1"
create field "G"
set the rtfText of field "G" to tRTF
put the markdownText of field "G" is the markdownText of field "F"
set the markdownText of word 1 of line 2 of field "G" to "*x*"
put the htmlText of word 1 of line 2 of field "G"
try
  set the rtfText of field "G" to "not rtf"
catch e
  put e
end try
put line 3 of field "G"
"##);
    assert_eq!(
        out,
        vec![
            "Title\na b c\n• one",
            "bold",
            "# Title\na **b** [c](u)\n- one",
            "**b**",
            "true",
            "true",
            "<p><i>x</i></p>",
            "The RTFText must be RTF, which starts with {\\rtf",
            "• one",
        ]
    );
}

#[test]
fn the_selected_field_after_of_is_the_field_itself() {
    // SEL-12: a palette's script, in another stack, gets the field where
    // the text is selected, not a field of its own card. On its own the
    // selectedField stays text: `field 1` on the current card, else the
    // field's abbreviated id.
    let out = run(r#"
create stack "Doc"
set the defaultStack to "Doc"
create field "F"
put "hello world" into field "F"
put the long id of field "F" into tWant
create stack "Palette"
set the defaultStack to "Palette"
create field "Mine"
select char 1 to 5 of field "F" of card 1 of stack "Doc"
put the selectedField
put (the long id of the selectedField is tWant) && the short name of the selectedField
set the defaultStack to "Doc"
find "world"
set the defaultStack to "Palette"
put the short name of the foundField
"#);
    assert_eq!(out, ["field id 3", "true F", "F"]);
    let err = run_err("put the long id of the selectedField");
    assert!(
        err.message.contains("No text is selected"),
        "{}",
        err.message
    );
}

#[test]
fn objects_can_be_selected() {
    // SEL-8.
    let out = run(r#"
create button "A"
create button "B"
create field "F"
put "one two" into field "F"
select button "A" and field "F"
repeat for each line x in the selectedObjects
  put the name of x
end repeat
put the selected of button "A" && the selected of button "B"
set the selected of button "B" to true
put the number of lines in the selectedObjects
select the selectedObject
put the number of lines in the selectedObject
select button "B"
set the label of the selectedObject to "Hi"
put the label of button "B"
put the selectedText is empty
put the selectedObject into tObj
select word 1 of field "F"
put the selectedText && (the selectedObject is empty)
select tObj
put the name of the selectedObject
delete the selectedObject
put (the selectedObject is empty) && the number of buttons
select button "A"
select empty
put the selectedObject is empty
-- SEL-15: one card can be selected, as in OXT; not with controls.
select button "A"
select this card
put the selectedObjects && the selected of button "A"
try
  select button "A" and this card
catch e
  put e
end try
"#);
    assert_eq!(
        out,
        vec![
            "button \"A\"",
            "field \"F\"",
            "true false",
            "3",
            "3",
            "Hi",
            "true",
            "one true",
            "button \"B\"",
            "true 1",
            "true",
            "card id 2 of stack id 1 false",
            "Only controls, or one card, can be selected, not card id 2",
        ]
    );
}

#[test]
fn selecting_objects_tells_the_card() {
    // SEL-8: only when the selection changes.
    let out = run(r#"
create button "A"
set the script of this card to "on selectedObjectChanged; put the number of lines in the selectedObjects; end selectedObjectChanged"
select button "A"
select button "A"
set the selected of button "A" to false
"#);
    assert_eq!(out, vec!["1", "0"]);
}

#[test]
fn a_handler_named_select_still_works() {
    let out = run("on select x\nput \"mine\" && x\nend select\nselect 3");
    assert_eq!(out, vec!["mine 3"]);
}

#[test]
fn tokens_are_the_words_and_symbols_of_a_script() {
    // CHK-17, as observed in OpenXTalk.
    let out = run(r#"on tks t
repeat with i = 1 to the number of tokens of t
put "[" & token i of t & "]" after tOut
end repeat
put tOut
end tks
tks "someFunction(a+b)"
tks "put" && quote & "hi there" & quote && "&& x1 -- note"
tks "a.b a_b 3.5 a<=b x;y & z <> w"
tks "a/*c*/b {c} [1,2]"
tks "put" && quote & "open"
put "one two(three" into k
put "X" into token 3 of k
put k
put 5 into token
put token"#);
    assert_eq!(
        out,
        [
            "[someFunction][(][a][+][b][)]",
            "[put][hi there][&&][x1]",
            "[a.b][a_b][3.5][a][<=][b][x][y][&][z][<>][w]",
            "[a][b][{][c][}][[][1][,][2][]]",
            "[put]",
            "one twoXthree",
            "5",
        ]
    );
}

#[test]
fn forms_the_metacard_ide_uses() {
    // Each as observed in OpenXTalk.
    let out = run("create button \"B\"
create group \"G\"
create button \"In\" in group \"G\"
put the number of layers && the number of layers in control 2
set the label btn 1 to \"one\"
set label btn 1 to the label of btn 1 & \"!\"
put the label of btn 1
put the \"MetaCard\"
create card \"Two\"
create card \"Three\"
put 652 into tCard
go to card tCard - 650 of stack \"Untitled\"
put the short name of this card
go card 4 - 1
put the short name of this card");
    assert_eq!(out, ["3 1", "one!", "MetaCard", "Two", "Three"]);
}

#[test]
fn an_unquoted_font_name_of_several_words_is_explained() {
    // FNT-3 (maintainer, 2026-12-05): an error that says why.
    for src in [
        "set the textfont to New York",
        "create field \"f\"\nset the textFont of field \"f\" to Times New Roman",
        "if true then set the textFont to New York else beep",
    ] {
        let e = run_err(src);
        assert!(e.message.contains("needs quotes"), "{src}: {}", e.message);
    }
    assert!(run_err("set the textfont to Times New Roman")
        .message
        .contains("\"Times New Roman\""));
    // One bare word is still a variable's value, and quoted names work.
    let src = "put \"Chicago\" into f
create field \"g\"
set the textFont of field \"g\" to f
put the textFont of field \"g\"
set the textFont of field \"g\" to \"New York\"
put the textFont of field \"g\"";
    assert_eq!(run(src), vec!["Chicago", "New York"]);
}

#[test]
fn one_trailing_delimiter_ends_the_last_piece() {
    // CHK-18: as in HyperCard and OpenXTalk (observed in OXT-Beyond,
    // 2026-12-10, with this script).
    let script = r#"
put "a" & return & "b" & return into t
put the number of lines of t && the number of items of "a,b," && the number of items of "," && the number of items of "a,b,," && the number of lines of return
put "[" & line -1 of t & "][" & the last line of t & "][" & line 3 of t & "]"
put 0 into n
repeat for each line x in t
  add 1 to n
end repeat
put n
put t into u
put "c" into line 3 of u
put u & "|"
put "a,b," into v
put "d" into item 4 of v
put v
put "a,b," into v
put "c" into item 3 of v
put v
put t into w
delete line 2 of w
put "[" & w & "]"
put "x;;y;;" into z
set the itemDelimiter to ";;"
put the number of items of z
"#;
    assert_eq!(
        run(script),
        vec![
            "2 2 1 3 1",
            "[b][b][]",
            "2",
            "a\nb\nc|",
            "a,b,,d",
            "a,b,c",
            "[a\n]",
            "2"
        ]
    );
}

#[test]
fn sr_is_short_for_softreturn_and_both_give_way_to_variables() {
    // TBL-12: `sr` as `cr` and `lf` are; libreXTalk's own constants give way
    // to a variable of that name, so scripts from OpenXTalk that use one
    // as a variable run unchanged.
    let script = r#"
on useIt
  local sr
  put "search result" into sr
  put sr
end useIt
on other
  put charToNum(sr)
end other
put charToNum(sr) && (sr is softReturn)
useIt
put 5 into softReturn
put softReturn
other
"#;
    assert_eq!(run(script), vec!["11 true", "search result", "5", "11"]);
}

#[test]
fn the_table_delimiters_split_rows_cells_and_lines() {
    // DLM-1: OpenXTalk's lineDelimiter, columnDelimiter and rowDelimiter,
    // with its short forms; rows and cells follow the last two.
    let script = r##"
put (the columnDelimiter is tab) && (the rowDelimiter is return) && (the lineDelimiter is return)
set the columnDel to ";"
set the rowDel to "#"
put "a;b#c;d#" into t
put cell 2,1 of t && the number of rows of t && column 2 of t
put "x" into cell 3,2 of t
put t
set the lineDel to "|"
put the number of lines of "p|q|" && line 2 of "p|q|" && the lineDelimiter
put "q" is among the lines of "p|q"
"##;
    assert_eq!(
        run(script),
        vec!["true true true", "b 2 b#d", "a;b#c;d;x#", "2 q |", "true"]
    );
}

#[test]
fn split_and_combine_by_row_and_by_column() {
    // DLM-2: as observed in OXT-Beyond (2026-12-10), with the same script.
    let script = r##"
set the columnDel to ";"
set the rowDel to "#"
put "a;b#c;d" into t
split t by column
put t[1] & "/" & t[2]
put "x" into a[1]
put "y" into a[2]
combine a with row
put a
set the columnDel to ";;"
set the rowDel to return
put "one;;two;;three" & return & "ben;;fraser;;elanor" into d
split d by column
put d[2]
combine d by column
put d
split d using row
put the number of elements of d && d[2]
"##;
    assert_eq!(
        run(script),
        vec![
            "a#c/b#d",
            "x#y",
            "two\nfraser",
            "one;;two;;three\nben;;fraser;;elanor",
            "2 ben;;fraser;;elanor"
        ]
    );
    // OpenXTalk allows only numbered keys here.
    let err = run_err("put \"p\" into b[\"x\"]\ncombine b by row");
    assert!(err.message.contains("keys are numbers"), "{}", err.message);
}

#[test]
fn the_delimiters_belong_to_the_handler_that_sets_them() {
    // DLM-3: as observed in OXT-Beyond (2026-12-10) with this script: a
    // called handler starts with the defaults, and its settings end with it.
    let script = r##"
function showDelims
  return the itemDel & the columnDel & "/"
end showDelims
on setDelims
  set the itemDel to "#"
  set the columnDel to "#"
end setDelims
set the itemDel to ";"
set the columnDel to "|"
put the itemDel & the columnDel & "/" into out
put showDelims() after out
put the itemDel & the columnDel & "/" after out
setDelims
put the itemDel & the columnDel after out
put out
do "set the rowDel to " & quote & "#" & quote
put the rowDelimiter
"##;
    assert_eq!(run(script), vec![";|/,\t/;|/;|", "#"]);
}

// The word family, as observed in OXT-Beyond 2026-12-23 (CHK-21 to CHK-26).
// The text is the one the maintainer's check used.
const WORDS_TEXT: &str = r#"put "one two  three" & cr & "four" & tab & "five" & cr & quote & "six seven" & quote & " eight" into t
"#;

#[test]
fn a_quoted_string_is_one_word() {
    // CHK-21: the quotes stay; a quote must start the word, and the closing
    // quote ends it; with no closing quote the word runs to the end.
    let out = run(&format!(
        "{WORDS_TEXT}put the number of words in t && word 1 of line 3 of t
put the number of words in (\"a\" & quote & \"b c\" & quote & \"d e\") && word 2 of (\"a\" & quote & \"b c\" & quote & \"d e\")
put word 2 of (\"x \" & quote & \"open quote here\")
put the number of words in (quote & \"a b\" & quote & \"c d\")
put \"one \" & quote & \"two three\" & quote & \" four\" into v
put \"X\" into word 2 of v
put v
put \"one \" & quote & \"two three\" & quote & \" four\" into v
delete word 2 of v
put v
put (quote & \"a b\" & quote) is among the words of (\"x \" & quote & \"a b\" & quote)"
    ));
    assert_eq!(
        out,
        [
            "7 \"six seven\"",
            "3 c\"d",
            "\"open quote here",
            "3",
            "one X four",
            "one four",
            "true",
        ]
    );
}

#[test]
fn true_words_follow_the_unicode_word_rules() {
    // CHK-22 (UAX #29): punctuation is left out; an apostrophe, period or
    // colon between letters, and a comma or period between digits, stay in
    // the word; hyphens and slashes split words.
    let out = run(r#"on tw s
repeat with i = 1 to the number of trueWords in s
put "<" & trueWord i of s & ">" after r
end repeat
put the number of trueWords in s && r
end tw
tw "it's a dog-eat-dog world, ok?"
tw "3.14 and 1,000 and 2nd"
tw "e-mail U.S.A. hello_world"
tw "café naïve"
tw "x2y ok:no a/b"
tw "(hi) [there] {you}"
tw "a.b a'b 'quoted'"
tw "... ,,, !"
put trueWord 1 of (quote & "six seven" & quote && "eight")
put trueWord 2 to 3 of "it's a dog-eat-dog world"
put "it's a dog-eat-dog world, ok?" into v
put "X" into trueWord 3 of v
put v
put "it's a dog-eat-dog world, ok?" into v
delete trueWord 3 of v
put v
put "a b" into v
put "X" into trueWord 4 of v
put v"#);
    assert_eq!(
        out,
        [
            "7 <it's><a><dog><eat><dog><world><ok>",
            "5 <3.14><and><1,000><and><2nd>",
            "4 <e><mail><U.S.A><hello_world>",
            "2 <café><naïve>",
            "4 <x2y><ok:no><a><b>",
            "3 <hi><there><you>",
            "3 <a.b><a'b><quoted>",
            "0 ",
            "six",
            "a dog",
            "it's a X-eat-dog world, ok?",
            "it's a -eat-dog world, ok?",
            "a bX",
        ]
    );
}

#[test]
fn segments_are_split_as_words_are() {
    // CHK-23.
    let out = run(&format!(
        "{WORDS_TEXT}put the number of segments in t && segment 1 of line 3 of t
put segment 2 of (\"p\" & tab & \"q,r  s\")
put \"one \" & quote & \"two three\" & quote & \" four\" into v
put \"X\" into segment 2 of v
put v
put \"a b\" into v
put \"X\" into segment 4 of v
put v"
    ));
    assert_eq!(out, ["7 \"six seven\"", "q,r", "one X four", "a bX"]);
}

#[test]
fn sentences_follow_the_unicode_sentence_rules() {
    // CHK-24 (UAX #29): a sentence keeps the spaces after it, and a line
    // break ends one; a period before a lowercase word or a digit doesn't.
    let out = run(r#"on ss s
repeat with i = 1 to the number of sentences in s
put "<" & sentence i of s & ">" after r
end repeat
replace return with "\n" in r
put the number of sentences in s && r
end ss
ss "Hello there. How are you? Fine!"
ss "Mr. Smith went. He sat."
ss "Really?! Yes."
ss "no punctuation here"
ss "a.b c. D e"
ss "Wait... what? ok"
ss "He said 'Go.' Then left."
ss "(Yes.) No."
ss "3.14 is pi. Next"
ss "Hello there. How are you? Fine!" & return & return & "Next para."
ss "Line one" & return & "line two." & return & "three"
put "One. Two. Three." into v
put "X" into sentence 2 of v
put v
put "One. Two. Three." into v
delete sentence 2 of v
put v
put "One. Two. Three." into v
put "X" before sentence 2 of v
put v
put "One. Two. Three." into v
put "X" after sentence 2 of v
put v
put "One. Two." into v
put "X" into sentence 4 of v
put v
put sentence 2 to 3 of "One. Two. Three." & "|" & the last sentence of "One. Two. Three."
put the number of trueWords in sentence 2 of "One two. Three four five.""#);
    assert_eq!(
        out,
        [
            "3 <Hello there. ><How are you? ><Fine!>",
            "3 <Mr. ><Smith went. ><He sat.>",
            "2 <Really?! ><Yes.>",
            "1 <no punctuation here>",
            "2 <a.b c. ><D e>",
            "2 <Wait... what? ><ok>",
            "2 <He said 'Go.' ><Then left.>",
            "2 <(Yes.) ><No.>",
            "2 <3.14 is pi. ><Next>",
            "5 <Hello there. ><How are you? ><Fine!\\n><\\n><Next para.>",
            "3 <Line one\\n><line two.\\n><three>",
            "One. XThree.",
            "One. Three.",
            "One. XTwo. Three.",
            "One. Two. XThree.",
            "One. Two.X",
            "Two. Three.|Three.",
            "3",
        ]
    );
}

#[test]
fn paragraphs_are_split_by_returns() {
    // CHK-25: whatever the lineDelimiter is; an empty paragraph counts, and
    // a return at the very end ends the last one (CHK-18); past the end the
    // text goes at the end, with no returns added.
    let out = run(
        r#"put the number of paragraphs in ("a" & return & "b" & return)
put the number of paragraphs in ("a" & return & return & return & "b")
set the lineDelimiter to ";"
put the number of paragraphs in ("a;b" & return & "c") && the number of lines in ("a;b" & return & "c")
set the lineDelimiter to return
put the number of paragraphs in ("a" & numToCodepoint(0x2029) & "b")
put "aa" & return & "bb" & return & "cc" into v
put "X" into paragraph 2 of v
replace return with "|" in v
put v
put "aa" & return & "bb" & return & "cc" into v
delete paragraph 2 of v
replace return with "|" in v
put v
put "aa" & return & "bb" into v
put "X" into paragraph 4 of v
replace return with "|" in v
put v
put paragraph 1 to 2 of ("a" & return & "b" & return & "c") into v
replace return with "|" in v
put v
put word 2 of paragraph 2 of ("a b" & return & "c d")
create field "F"
put "One. Two." & return & "Three" into field "F"
put the number of paragraphs in field "F" && the number of sentences in field "F" && sentence 2 of field "F"
put "X" into paragraph 2 of field "F"
put paragraph 2 of field "F""#,
    );
    assert_eq!(
        out,
        [
            "2",
            "4",
            "2 2",
            "1",
            "aa|X|cc",
            "aa|cc",
            "aa|bbX",
            "a|b",
            "d",
            "2 3 Two.\n",
            "X",
        ]
    );
}

#[test]
fn offsets_for_the_newer_chunks() {
    // CHK-26: they count as wordOffset does, follow the wholeMatches and
    // the caseSensitive, and take the number of chunks to skip.
    let out = run(
        r#"put "it's a dog-eat-dog world. Dog two. A dog." & return & "Para dog." into t
put trueWordOffset("dog", t) && trueWordOffset("dog", t, 3) && sentenceOffset("dog", t) && sentenceOffset("dog", t, 1) && paragraphOffset("dog", t) && paragraphOffset("dog", t, 1) && segmentOffset("dog", t) && segmentOffset("dog", t, 3) && tokenOffset("dog", t) && tokenOffset("dog", t, 3) && trueWordOffset("cat", t)
set the wholeMatches to true
put trueWordOffset("dog", t) && trueWordOffset("do", t) && segmentOffset("dog", t) && segmentOffset("dog-eat-dog", t) && sentenceOffset("dog", t) && sentenceOffset("Dog two. ", t) && paragraphOffset("Para dog.", t) && tokenOffset("dog", t)
set the wholeMatches to false
set the caseSensitive to true
put trueWordOffset("Dog", t) && paragraphOffset("para", t)"#,
    );
    assert_eq!(out, ["3 2 1 1 1 1 3 2 3 4 0", "3 0 5 3 0 2 2 3", "7 0"]);
}

#[test]
fn deleting_a_token_leaves_the_spaces_around_it() {
    // CHK-17, observed in OXT-Beyond 2026-12-23.
    let out = run(r#"put "put X+1 into y" into v
delete token 1 of v
put "[" & v & "]""#);
    assert_eq!(out, ["[ X+1 into y]"]);
}

#[test]
fn the_other_chunk_counts_stay_as_oxt_has_them() {
    // CHK-18, CHK-17, CHK-14, BIN-4: kept as they were.
    let out = run(&format!(
        "{WORDS_TEXT}put the number of lines in (t & cr) && the number of items in (\"a,b,,c\" & comma) && the number of tokens in t
put the number of chars in t && the number of codepoints in t && the number of bytes in t
put the number of words in empty && the number of trueWords in empty && the number of segments in empty && the number of sentences in empty && the number of paragraphs in empty"
    ));
    assert_eq!(out, ["3 4 7", "42 42 42", "0 0 0 0 0"]);
}

#[test]
fn deleting_the_last_piece_takes_the_delimiter_that_ends_it() {
    // CHK-27: the delimiter at the very end ends the last piece (CHK-18),
    // so the two are deleted together.
    let out = run(r#"function sh s
replace return with "|" in s
return "[" & s & "]"
end sh
put return into x
delete line 1 of x
put sh(x)
put "a" & return into x
delete line 1 of x
put sh(x)
put "a" & return & "b" into x
delete line 1 of x
put sh(x)
put "a" & return & "b" into x
delete line 2 of x
put sh(x)
put "a" & return & "b" & return into x
delete line 2 of x
put sh(x)
put "a," into x
delete item 1 of x
put sh(x)
put "a,b," into x
delete item 2 of x
put sh(x)
put "a" & return into x
delete paragraph 1 of x
put sh(x)"#);
    assert_eq!(out, ["[]", "[]", "[b]", "[a]", "[a|]", "[]", "[a,]", "[]"]);
}

#[test]
fn mhc_25_constants_hypercard_lacked_give_way_to_variables() {
    // MHC-25: HyperCard had no `cr`, `null`, or `slash` constants, so a
    // HyperCard script may use them as variables; where none is set they
    // are still the constants.
    let script = r#"
on hcScript
  put "Return key" into CR
  put "x" into null
  put CR && null
end hcScript
put charToNum(cr) && charToNum(null) && slash
hcScript
put charToNum(cr)
"#;
    assert_eq!(run(script), vec!["10 0 /", "Return key x", "10"]);
    // HyperCard's own constants still can't be changed.
    let err = run_err("put 1 into return");
    assert!(err.message.contains("constant"), "{}", err.message);
}

// FNT-4: `(Default)` is a font of the object's own, so its owner's
// doesn't show through, as empty lets it.
#[test]
fn fnt_4_default_is_a_font_of_its_own() {
    let out = run("set the textFont of this card to \"Courier\"\ncreate button \"B\"\nput the effective textFont of button \"B\"\nset the textFont of button \"B\" to \"(Default)\"\nput the effective textFont of button \"B\"");
    assert_eq!(out, ["Courier", "(Default)"]);
}

// FNT-5: the pseudoFonts, the fonts a font named for its use stands for,
// tried in order before the system's own; every use is a key, written
// with or without parentheses, in any case.
#[test]
fn fnt_5_the_pseudo_fonts_are_set_by_use() {
    let out = run(
        r#"set the pseudoFonts["Menu"] to "Lucida Grande, Helvetica Neue"
put the pseudoFonts["(menu)"]
put the keys of the pseudoFonts
put the pseudoFonts["Text"] is empty
put "Monaco" into tFonts["text"]
set the pseudoFonts to tFonts
put the pseudoFonts["Text"] & "|" & the pseudoFonts["Menu"]
set the pseudoFonts to empty
put the pseudoFonts["Text"] is empty
try
  set the pseudoFonts["Heading"] to "Georgia"
catch tError
  put tError
end try"#,
    );
    assert_eq!(out[0], "Lucida Grande, Helvetica Neue");
    let mut keys: Vec<&str> = out[1].lines().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "Default",
            "Menu",
            "Message",
            "Styled Text",
            "System",
            "Text",
            "Tooltip"
        ]
    );
    assert_eq!(&out[2..5], ["true", "Monaco|", "true"]);
    assert!(out[5].contains("isn't a font's use"), "{out:?}");
}

// ----- references to chunks, and one style at a time -------------------------

/// A field whose long id is in `gF`, and its characters 1 to 5 in `gR`.
const REFS: &str = r#"
create field "F"
put "hello world" into field "F"
put the long id of field "F" into gF
put "char 1 to 5 of" && gF into gR
"#;

fn with_refs(script: &str) -> Vec<String> {
    run(&format!("{REFS}{script}"))
}

#[test]
fn sty_11_a_reference_can_name_a_chunk() {
    // As OXT-Beyond 9.7.1 gives it (2026-12-26).
    let script = r#"
set the textSize of gR to 30
set the textColor of gR to "red"
put the textSize of gR, the textSize of char 7 of field "F", the textColor of word 1 of field "F"
put the effective textSize of gR
select gR
put the selectedText
put "word 2 of line 1 of" && gF into gW
set the htmlText of gW to "<b>there</b>"
put field "F", the textStyle of gW
put "char 40 to 45 of" && gF into gNone
set the textSize of gNone to 9
put "[" & the textSize of gNone & "]"
"#;
    assert_eq!(
        with_refs(script),
        ["30,,red", "30", "hello", "hello there,bold", "[]"]
    );
    // What isn't a chunk of a field is refused, as before.
    let e = run_err("put \"char 1 of nothing\" into r\nset the textSize of r to 9");
    assert!(e.message.contains("Expected an object"), "{}", e.message);
}

#[test]
fn sty_12_one_style_at_a_time() {
    let script = r#"
set the textStyle["bold"] of field "F" to true
set the textStyle["italic"] of gF to true
put the textStyle of field "F", the textStyle["bold"] of field "F", the textStyle["underline"] of gF
put "[" & the textStyle of gR & "]" && the effective textStyle of gR
set the textStyle["bold"] of field "F" to false
put the textStyle of field "F"
set the textStyle["underline"] of gR to true
put the textStyle of gR
set the textStyle["box"] of word 2 of field "F" to true
put the textStyle of word 2 of field "F", the textStyle["box"] of word 2 of field "F"
"#;
    assert_eq!(
        with_refs(script),
        [
            "bold,italic,true,false",
            "[] bold,italic",
            "italic",
            "italic,underline",
            "italic,box,true"
        ]
    );
    // Each run keeps its other styles; `mixed` is what differs.
    let script = r#"
set the textStyle of char 1 to 3 of field "F" to "bold"
put the textStyle["bold"] of word 1 of field "F"
set the textStyle["italic"] of word 1 of field "F" to true
put the textStyle of char 1 to 3 of field "F", the textStyle of char 4 to 5 of field "F"
"#;
    assert_eq!(with_refs(script), ["mixed", "bold,italic,italic"]);
    assert!(
        run_err(&format!("{REFS}put the textStyle[\"wobbly\"] of gF"))
            .message
            .contains("isn't a text style")
    );
}

#[test]
fn sty_13_plain_text_in_a_styled_field() {
    let script = r#"
set the textStyle of field "F" to "bold"
set the textStyle of word 1 of field "F" to "plain"
put the textStyle of word 1 of field "F", the effective textStyle of word 1 of field "F"
put the styledText of field "F" into tS
set the textStyle of word 1 of field "F" to empty
put "[" & the textStyle of word 1 of field "F" & "]"
set the styledText of field "F" to tS
put the textStyle of word 1 of field "F"
set the textStyle["bold"] of word 2 of field "F" to false
put the textStyle of word 2 of field "F"
put the htmlText of field "F" into tH
set the textStyle of word 1 to 2 of field "F" to empty
set the htmlText of field "F" to tH
put tH, the textStyle of char 2 of field "F"
"#;
    let html = "<p><plain>hello</plain> <plain>world</plain></p>,plain";
    assert_eq!(
        with_refs(script),
        ["plain,plain", "[]", "plain", "plain", html]
    );
}

#[test]
fn prp_15_a_property_named_by_a_variable() {
    // As OXT-Beyond 9.7.1 gives it (2026-12-26).
    let script = r#"
put "textSize" into p
set the p of gF to 24
put the textSize of field "F", the p of gF, "[" & the customKeys of field "F" & "]"
set the p of char 1 to 5 of field "F" to 30
put the p of word 1 of field "F", the effective p of char 8 of field "F", the p of gR
put "myOwn" into p
set the p of gF to 7
put the myOwn of field "F"
put empty into p
set the p of gF to 8
put "[" & the p of gF & "]" && the customKeys of field "F"
"#;
    assert_eq!(with_refs(script), ["24,24,[]", "30,24,30", "7", "[] myown"]);
    // A property's own name is that property, whatever a variable holds, and
    // a parameter names one too.
    let script = r#"
on give pProp, pValue
  set the pProp of field "F" to pValue
end give
put "left" into width
set the width of field "F" to 90
give "height", 33
put the width of field "F", the height of field "F"
"#;
    assert_eq!(with_refs(script), ["90,33"]);
    // Not a style: the line's text names the object.
    let script = r#"
create button "B"
set the width of button "B" to 77
put the long id of button "B" into field "F"
put "width" into p
put the p of line 1 of field "F"
"#;
    assert_eq!(with_refs(script), ["77"]);
}

// SEL-22: as HyperCard stacks let go of a list's line.
#[test]
fn selecting_an_empty_line_number_selects_nothing() {
    let script = r#"
create field "F"
put "a" & return & "b" into field "F"
select line 2 of field "F"
put the selectedText
select line empty of field "F"
put "[" & the selectedText & "]"
set the listBehavior of field "F" to true
select line 2 of field "F"
put the hilitedLine of field "F"
select line empty of field "F"
put "[" & the hilitedLine of field "F" & "]"
"#;
    assert_eq!(run(script), ["b", "[]", "2", "[]"]);
}

// SEL-23: a menu button's line, which shows without a menuPick.
#[test]
fn a_line_of_a_menu_button_can_be_selected() {
    let script = r#"
create button "P"
set the style of button "P" to "menu"
set the menuMode of button "P" to "option"
put "a" & return & "b" & return & "c" into button "P"
set the script of button "P" to "on menuPick x; put x; end menuPick"
select line 2 of button "P"
put the selectedText of button "P" && the label of button "P"
select last line of button "P"
put the selectedText of button "P" && word 2 of the selectedLine of button "P"
select line 0 of button "P"
put "[" & the selectedText of button "P" & "]"
select the first line of button "P"
select line empty of button "P"
put "[" & the selectedLine of button "P" & "]"
create field "F"
put "one two" & return & "three" into field "F"
select last line of field "F"
put the selectedText
select the first word of field "F"
put the selectedText
try
select line 9 of button "P"
catch tError
put tError
end try
"#;
    assert_eq!(
        run(script),
        [
            "b b",
            "c 3",
            "[]",
            "[]",
            "three",
            "one",
            "The menu has no item 9"
        ]
    );
}
