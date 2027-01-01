//! Words OpenXTalk has for layers, filtering, arrays as bytes, codeunits,
//! and what is selected. Answers marked "observed" are OXT-Beyond 9.7.1's,
//! 2026-12-25.
use super::*;

/// The controls of the card, each with its owner, from the back.
const ORDER: &str = r#"
function inOrder
  put empty into r
  repeat with i = 1 to the number of controls of this card
    put the short name of control i & "<" & the short name of the owner of control i & space after r
  end repeat
  return word 1 to -1 of r
end inOrder
"#;

fn layers(script: &str) -> Vec<String> {
    let start = r#"set the name of this card to "C"
create button "a"
create button "b"
create button "c"
create button "d"
group button "b" and button "c"
set the name of it to "G"
"#;
    run(&format!("{ORDER}\n{start}{script}"))
}

#[test]
fn relayer_beside_a_control() {
    // LYR-1
    let out = layers(
        r#"put inOrder()
relayer button "a" before button "c"
put inOrder()
relayer button "a" after group "G"
put inOrder()
relayer button "b" before the owner of button "b"
put inOrder()
relayer button "a" after layer 1
put inOrder()
relayer button "d" before layer 4
put inOrder()
relayer button "a" before button "a"
put inOrder()"#,
    );
    assert_eq!(
        out,
        [
            "a<C G<C b<G c<G d<C",
            "G<C b<G a<G c<G d<C",
            "G<C b<G c<G a<C d<C",
            "b<C G<C c<G a<C d<C",
            "b<C a<C G<C c<G d<C",
            "b<C a<C G<C d<G c<G",
            "b<C a<C G<C d<G c<G",
        ]
    );
}

#[test]
fn relayer_to_the_front_or_back() {
    // LYR-1
    let out = layers(
        r#"relayer button "a" to front of group "G"
put inOrder()
relayer button "d" to back of group "G"
put inOrder()
relayer button "a" to back of this card
put inOrder()
put the owner of button "d" into tOwner
relayer button "c" to front of card "C"
relayer button "b" to front of the owner of button "c"
put inOrder()
group button "a" and button "c"
set the name of it to "H"
relayer group "H" to front of group "G"
put inOrder()"#,
    );
    assert_eq!(
        out,
        [
            "G<C b<G c<G a<G d<C",
            "G<C d<G b<G c<G a<G",
            "a<C G<C d<G b<G c<G",
            "a<C G<C d<G c<C b<C",
            "G<C d<G H<G a<H c<H b<C",
        ]
    );
}

#[test]
fn relayer_refuses_what_cannot_be() {
    // LYR-1: each is an error, and nothing moves.
    for wrong in [
        "relayer button 1 to front of button 2",
        "relayer group \"G\" to front of group \"G\"",
        "relayer group \"G\" before button \"c\"",
        "relayer button 1 after this card",
        "relayer button 1 before this stack",
        "relayer this card to front of this stack",
        "relayer button 1 before layer 99",
        "relayer button 1 before layer 0",
        "relayer button 1 to front of card \"Other\"",
        "relayer button 1 before button 1 of card \"Other\"",
    ] {
        let out = layers(&format!(
            r#"create card "Other"
create button "z"
go card "C"
try
{wrong}
put "no error"
catch e
put "error"
end try
put inOrder()"#
        ));
        assert_eq!(out, ["error", "a<C G<C b<G c<G d<C"], "{wrong}");
    }
}

#[test]
fn relayer_and_backgrounds_keep_each_cards_text() {
    // LYR-1, OBJ-32
    let out = run(r#"create field "bg"
create button "x"
group field "bg" and button "x"
set the name of it to "Nav"
set the backgroundBehavior of group "Nav" to true
create field "own"
put "one" into field "bg"
put "mine" into field "own"
create card
place group "Nav" onto this card
put "two" into field "bg"
go card 1
relayer field "own" to front of group "Nav"
put field "own" && field "bg"
go card 2
put "[" & field "own" & "]" && field "bg"
put "second" into field "own"
go card 1
put field "own"
relayer field "own" after group "Nav"
put field "own" && the number of fields
go card 2
put field "bg" && the number of fields && there is a field "own"
relayer group "Nav" to front of this card
try
create button "q"
create button "r"
group button "q" and button "r"
relayer group "Nav" to front of last group
catch e
put "error"
end try
go card 1
put field "own" && field "bg""#);
    assert_eq!(
        out,
        [
            "mine one",
            "[] two",
            "mine",
            "mine 2",
            "two 1 false",
            "error",
            "mine one"
        ]
    );
}

#[test]
fn relayer_after_a_delete_leaves_undo_right() {
    // LYR-1, EDM-10: what undo brings back goes in what held it, wherever
    // that is now. `relayer` itself is no step, as `set the layer` isn't.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let start = r#"create button "a"
create button "b"
create button "c"
group button "b" and button "c"
set the name of it to "G"
set the name of this card to "C"
choose pointer tool
set the selectGroupedControls to true
select button "b""#;
    interp
        .run_source(&format!("{ORDER}\n{start}"), &mut host)
        .unwrap();
    interp
        .send_event_with("card \"C\"", "backspaceKey", Vec::new())
        .unwrap();
    interp.run_to_end(&mut host).unwrap();
    host.out.clear();
    let after = r#"put inOrder()
relayer group "G" to back of this card
undo
put inOrder()
relayer button "b" after button "a"
redo
undo
put inOrder()"#;
    interp
        .run_source(&format!("{ORDER}\n{after}"), &mut host)
        .unwrap();
    assert_eq!(
        host.out,
        ["a<C G<C c<G", "G<C b<G c<G a<C", "G<C c<G a<C b<C"]
    );
}

#[test]
fn relayer_is_still_a_handler_name() {
    let out = run(r#"on relayer pWhat
  put "mine" && pWhat
end relayer
relayer "x"
put "v" into tV
relayer tV
relayer"#);
    assert_eq!(out, ["mine x", "mine v", "mine "]);
}

#[test]
fn filter_keys_and_elements() {
    // FLT-2: observed.
    let out = run(r#"put {"foo": "one", "bar": "two", "Fizz": "three"} into a
put a into b
filter keys of b with "f*"
put the keys of b
put a into b
filter elements of b with "t*"
put the keys of b & "," & b["bar"]
put a into b
filter elements of b without regex "o$"
put the keys of b
put a into b
filter keys of b not matching regex pattern "^f" into c
put the keys of c && the number of elements of b
filter b with "t*"
put "[" & b & "]" && (b is an array)
put "a,b" into b
filter keys of b with "*"
put "[" & b & "]"
put a into b
put "x" into b["z"]["q"]
filter elements of b where each is an array
put the keys of b & b["z"]["q"]"#);
    assert_eq!(
        out,
        [
            "foo\nFizz",
            "bar\nFizz,two",
            "foo\nFizz",
            "bar 3",
            "[] false",
            "[]",
            "zx"
        ]
    );
}

#[test]
fn filter_where() {
    // FLT-3: observed, with the handlers.
    let out = run(r#"function ok p
  wait 1 millisecond
  return p > 1
end ok
function inner p
  put "3,5" into y
  filter items of y where each > p
  return y
end inner
put "1,2,3" into x
filter items of x where ok(each)
put x
put "1,2,3,4" into x
filter items of x where inner(each) contains 3
put x
put {"foo": "one", "bar": "two", "Fizz": "three"} into a
filter keys of a where each contains "i" into b
put the keys of b
filter elements of a where each contains "o" into b
put the keys of b
put "a" & return & "bb" & return & "c" into x
filter x where the length of each is 1
put x
put "1,2" into x
try
  filter items of x where "maybe"
catch e
  put "error" && x
end try"#);
    assert_eq!(out, ["2,3", "1,2", "Fizz", "foo\nbar", "a\nc", "error 1,2"]);
}

#[test]
fn filter_an_expression_into_it() {
    // FLT-4: observed; a property isn't a container.
    let out = run(r#"put "zz" into it
filter items of "a,b,c" without "b"
put it
filter items of ("1,2" & ",3") where each > 1
put it
put {"foo": 1, "bar": 2} into a
filter keys of (a) with "b*"
put the keys of it
set the cList of this stack to "1,2,3"
filter items of the cList of this stack with "2"
put it && the cList of this stack
filter items of "a,b" with "a" into x
put x && it"#);
    assert_eq!(out, ["a,c", "2,3", "bar", "2 1,2,3", "a 2"]);
}

#[test]
fn filter_and_the_last_delimiter() {
    // FLT-1: observed: the empty piece after it is tested like any other.
    let out = run(r#"repeat for each word s in "[12] [34] *"
  put "1,2,3,4," into x
  filter items of x with s
  put x
end repeat
put "1,,2,," into x
filter items of x without "1"
put x
put "1,,2,," into x
filter items of x where each is not empty
put x
put empty into x
filter x without "q"
put "[" & x & "]""#);
    assert_eq!(out, ["1,2", "3,4", "1,2,3,4,", ",2,,", "1,2", "[]"]);
}

#[test]
fn filter_is_still_a_handler_name() {
    let out = run(r#"on filter pA, pB
  put "mine" && pA && pB
end filter
filter "x", 2
filter"#);
    assert_eq!(out, ["mine x 2", "mine  "]);
}

#[test]
fn codeunits() {
    // CHK-28: observed, but for a half read alone, which OpenXTalk can keep.
    let out = run(r#"put "a" & numToCodepoint(128512) & "b" into t
put the number of codeunits of t && the number of codeunits in codepoint 2 of t
put codeunit 2 to 3 of t is codepoint 2 of t
put codepointToNum(codeunit 2 of t) && the last codeunit of t && codeunit -4 of t
put t into h
put "X" into codeunit 2 of h
put the number of codeunits of h && codepointToNum(codeunit 3 of h)
put t into h
delete codeunit 2 to 3 of h
put h
put t into h
put "Z" into codeunit 9 of h
put the last codeunit of h & codeunit -2 of h
put empty before codeunit 3 of h
put codepoint 2 of h is codepoint 2 of t
put 0 into n
repeat for each codeunit c in t
  add 1 to n
end repeat
put n
put codeunit 2 of line 2 of ("ab" & return & "cde") && codeunit 2 to 3 of "hello"
put "-" after codeunit 3 of t
put char 3 of t && the number of chars of t
put "[" & codeunit 9 of t & "]"
delete char 1 of codeunit 1 to 2 of t
put the number of codeunits of t"#);
    assert_eq!(
        out,
        [
            "4 2",
            "true",
            "65533 b a",
            "4 65533",
            "ab",
            "Zb",
            "true",
            "4",
            "d el",
            "- 4",
            "[]",
            "4"
        ]
    );
}

#[test]
fn codeunits_of_a_field() {
    // CHK-28: half a character can't be selected or styled, so its
    // character is.
    let out = run(r#"create field "F"
put "a" & numToCodepoint(128512) & "b" into field "F"
select codeunit 2 of field "F"
put the selectedChunk
select codeunit 4 of field "F"
put the selectedText
set the textStyle of codeunit 3 of field "F" to "bold"
put the textStyle of char 2 of field "F" && the textStyle of char 3 of field "F""#);
    assert_eq!(out, ["char 2 to 2 of field 1", "b", "bold "]);
}

/// Script for the hex digits of data.
const HEX: &str = r#"
function hex pData
  put empty into h
  repeat for each byte b in pData
    put format("%02x", byteToNum(b)) after h
  end repeat
  return h
end hex
"#;

#[test]
fn array_encode_writes_openxtalks_bytes() {
    // ARR-22: the bytes are OXT-Beyond's, observed, but for two: it writes
    // text it has as a name (a literal in the script) with type 6, not 8,
    // and gives no order of keys.
    let out = run(&format!(
        r#"{HEX}
put char 1 of "bc" into a["a"]
put hex(arrayEncode(a)) && (arrayEncode(a, "7.0") is arrayEncode(a))
put empty into a["a"]
put hex(arrayEncode(a))
put empty into a
put 2+3 into a["a"]
put 1+1.5 into a["b"]
put (1=1) into a["c"]
put hex(arrayEncode(a))
put empty into a
put "z" into a["a"]["b"]
put hex(arrayEncode(a))
put empty into a
put numToCodepoint(8364) & "e" into a[numToCodepoint(233)]
put hex(arrayEncode(a))
put empty into a
put "x" into a[1]
put "y" into a[2]
put hex(arrayEncode(a))
put hex(arrayEncode(empty)) && hex(arrayEncode("text"))"#
    ));
    assert_eq!(
        out,
        [
            "060d0000000100016108000162 true",
            "060d0000000100016107",
            "060d0000000300016104000000000000144000016204000000000000044000016302",
            "060d000000010001610d000000010001620800017a",
            "060d000000010002c3a9080004e282ac65",
            "060c000000020800017808000179",
            "060b 060b",
        ]
    );
}

#[test]
fn array_decode_reads_openxtalks_bytes() {
    // ARR-23: bytes from OXT-Beyond, observed, then a round trip.
    let out = run(
        r#"put binaryEncode("H*", "060d0000000300016302000161040000000000001440000162040000000000000440") into d
put arrayDecode(d) into a
put a["a"] && a["b"] && a["c"] && (a["c"] is strictly a boolean)
put arrayDecode(binaryEncode("H*", "060d000000010001610d000000010001620600017a")) into a
put a["a"]["b"]
put arrayDecode(binaryEncode("H*", "060d000000010002c3a9080004e282ac65")) into a
put a[numToCodepoint(233)] is numToCodepoint(8364) & "e"
put arrayDecode(binaryEncode("H*", "060c000000020600017806000179")) into a
put a[1] & a[2]
put (arrayDecode(binaryEncode("H*", "060b")) is an array)
put {"n": 1/3, "t": "0042", "e": "", "deep": [1, {"k": "v"}, []], "d": base64Decode("AP8H")} into a
repeat 40000 times
  put "é" after tLong
end repeat
put tLong into a["long"]
put arrayDecode(arrayEncode(a)) into b
put (b is a) && b["deep"][2]["k"] && b["t"] && the length of b["d"] && the length of b["long"]"#,
    );
    assert_eq!(
        out,
        [
            "5 2.5 true true",
            "z",
            "true",
            "xy",
            "true",
            "true v 0042 3 40000"
        ]
    );
}

#[test]
fn array_decode_refuses_damaged_data() {
    // ARR-23: an error every time, with no crash and no memory taken for a
    // count the data only claims.
    let whole = "060d0000000300016302000161040000000000001440000162040000000000000440";
    let mut bad: Vec<String> = (0..whole.len() / 2)
        .map(|n| whole[..n * 2].to_string())
        .collect();
    bad.push("050b".into());
    bad.push("0608000161".into());
    bad.push("060cffffffff".into());
    bad.push("060dffffffff000161".into());
    bad.push("060c000000010affffffff00".into());
    bad.push("060c0000000108ffffffff61".into());
    bad.push("060c0000000163".into());
    bad.push(format!("06{}", "0c00000001".repeat(100_000)));
    for hex in bad {
        let out = run(&format!(
            r#"try
put arrayDecode(binaryEncode("H*", "{hex}")) into a
put "no error"
catch e
put word 1 of e
end try"#
        ));
        assert_eq!(out, ["arrayDecode:"], "{}", &hex[..hex.len().min(80)]);
    }
}

#[test]
fn selected_lines_and_their_other_names() {
    // SEL-16, SEL-17, WIN-47: observed.
    let out = run(r#"create field "L"
put "aa" & return & "bb" & return & "cc" & return & "dd" into field "L"
select char 2 to 7 of field "L"
put the selectedLine
put the selectedLines
put selectedLines()
put (the hilitedText is the selectedText) && the number of lines of the hilitedText
put the selectedLines of field "L"
put the hilitedText of field "L" is the selectedText
select char 4 to 6 of field "L"
put the selectedLine
select before char 4 of field "L"
put the selectedLine
put the topWindow is the topStack
put 5 into topWindow
put topWindow"#);
    assert_eq!(
        out,
        [
            "line 1 to 3 of field 1",
            "line 1 to 3 of field 1",
            "line 1 to 3 of field 1",
            "true 3",
            "line 1 to 3 of field 1",
            "true",
            "line 2 of field 1",
            "line 2 of field 1",
            "true",
            "5"
        ]
    );
}

#[test]
fn the_selected_button_of_a_family() {
    // SEL-18: observed.
    let out = run(r#"create button "x"
create button "r1"
set the family of button "r1" to 3
create button "r2"
set the family of button "r2" to 3
put "[" & the selectedButton of family 3 & "]"
set the hilite of button "r2" to true
put the selectedButton of family 3 & "/" & the selectedButton of cd family 3 & "/" & the selectedButton of background family 3 & "/" & the selectedButton of family 9
put the short name of the selectedButton of family 3
group button "r1" and button "r2"
put the selectedButton of family 3
set the backgroundBehavior of last group to true
put the selectedButton of family 3 & "/" & the selectedButton of card family 3 & "/" & the selectedButton of bkgnd family (1 + 2)"#);
    assert_eq!(
        out,
        [
            "[]",
            "card button 3/card button 3//",
            "r2",
            "card button 3",
            "//bkgnd button 2"
        ]
    );
}

#[test]
fn the_selected_image() {
    // SEL-19: empty until the select tool chooses something in one.
    let (mut interp, mut host) = super::paint::painter();
    let src = r#"create button "x"
create image "One"
create image "Pic"
set the rect of image "Pic" to 10,10,18,14
put "[" & the selectedImage & selectedImage() & "]"
choose pencil tool
drag from 11,11 to 11,11
choose select tool
drag from 10,10 to 14,12
put the selectedImage
put the short name of the selectedImage
choose browse tool
put "[" & the selectedImage & "]""#;
    interp
        .run_source(src, &mut host)
        .expect("script should run");
    assert_eq!(host.out, ["[]", "image 2", "Pic", "[]"]);
}

#[test]
fn data_joined_to_data_is_data() {
    // BIN-12: checked with OXT-Beyond, which reads byte 255 back as it was.
    let out = run("put numToByte(0) & numToByte(255) into a[\"d\"]\n\
         put arrayDecode(arrayEncode(a)) into b\n\
         put byteToNum(byte 2 of b[\"d\"])\n\
         put byteToNum(byte 10 of arrayEncode(a))\n\
         put (\"a\" & \"b\") is strictly a string");
    assert_eq!(out[0], "255");
    assert_eq!(out[1..], ["10", "true"]);
}

#[test]
fn a_scrollbars_thumb_has_a_size_and_steps() {
    // SCB-3, SCB-4: observed, but for the answers before any is set.
    let out = run(r#"
create scrollbar "S"
put the thumbSize of scrollbar "S" && the lineInc of scrollbar "S" && the pageInc of scrollbar "S"
set the thumbPos of scrollbar "S" to 95
put the thumbPos of scrollbar "S"
set the thumbSize of scrollbar "S" to 10
set the pageInc of scrollbar "S" to 33
set the lineIncrement of scrollbar "S" to -3
put the thumbPos of scrollbar "S" && the pageIncrement of scrollbar "S" && the lineInc of scrollbar "S"
set the thumbPos of scrollbar "S" to -7
put the thumbPos of scrollbar "S"
set the endValue of scrollbar "S" to 200
set the thumbPos of scrollbar "S" to 195
put the thumbPos of scrollbar "S"
set the endValue of scrollbar "S" to 50
put the thumbPos of scrollbar "S"
set the thumbSize of scrollbar "S" to 200
put the thumbSize of scrollbar "S" && the thumbPos of scrollbar "S"
set the thumbSize of scrollbar "S" to 25
set the style of scrollbar "S" to "scale"
set the thumbPos of scrollbar "S" to 60
put the thumbPos of scrollbar "S" && the showValue of scrollbar "S"
"#);
    assert_eq!(
        out,
        [
            "12.5 0.78125 12.5",
            "95",
            "90 33 3",
            "0",
            "190",
            "40",
            "50 0",
            "50 false"
        ]
    );
    let err = run_err("create scrollbar \"S\"\nset the thumbSize of scrollbar \"S\" to \"big\"");
    assert!(err.message.contains("is a number"), "{}", err.message);
}

#[test]
fn a_name_in_the_stackfiles_is_read_from_its_file() {
    // STF-1: `go`, and a reference to an object in it; by a path from the
    // folder of the stack with the list, and a substack of the file.
    let mut host = Capture::default();
    let mut interp = Interpreter::new();
    interp
        .run_source(
            r#"create stack "Library"
create field "Data" in card 1 of stack "Library"
put "found" into field "Data" of card 1 of stack "Library"
create stack "Palette"
set the mainStack of stack "Palette" to "Library""#,
            &mut host,
        )
        .expect("the library");
    let tree = interp.export_stack("stack \"Library\"").expect("exported");
    host.files.insert("/home/lib.xt".to_string(), tree.clone());
    host.files.insert("/home/two.xt".to_string(), tree);

    for (list, what, answer) in [
        (
            "Library,lib.xt",
            "field \"Data\" of card 1 of stack \"Library\"",
            "found",
        ),
        (
            "library,/home/lib.xt",
            "the short name of stack \"Library\"",
            "Library",
        ),
        (
            "Palette,two.xt",
            "the short name of stack \"Palette\"",
            "Palette",
        ),
        ("Other,lib.xt", "there is a stack \"Other\"", "false"),
        ("", "there is a stack \"Library\"", "false"),
    ] {
        let mut interp = Interpreter::new();
        let mut host = Capture {
            files: host.files.clone(),
            ..Capture::default()
        };
        let source = format!(
            "set the filename of this stack to \"/home/main.xt\"\n\
             set the stackFiles of this stack to \"{list}\" & return\n\
             put \"[\" & the stackFiles of this stack & \"]\"\n\
             put {what}"
        );
        interp.run_source(&source, &mut host).expect(&source);
        assert_eq!(
            host.out,
            [format!("[{list}]"), answer.to_string()],
            "{list}"
        );
    }
    let mut interp = Interpreter::new();
    interp
        .run_source(
            "set the stackFiles of this stack to \"Palette,/home/two.xt\"\n\
             go stack \"Palette\"\nput the short name of this stack\nput the stacks",
            &mut host,
        )
        .expect("goes there");
    assert_eq!(host.out, ["Palette", "\n/home/two.xt\n/home/two.xt"]);
}

#[test]
fn small_functions_openxtalk_has() {
    // KEY-13, FLD-5, FNT-7, LST-3.
    let out = run(r#"
put the eventShiftKey && eventAltKey() && the eventCommandKey && the eventCapsLockKey
put the directories is the folders
put the fontSizes of "Arial" && line 4 of fontStyles("Arial", 0)
put "[" & stacks() & "]"
put "templateAudioClip" is among the lines of the functionNames
"#);
    assert_eq!(out, ["up up up up", "true", "0 bold-italic", "[]", "true"]);
}

#[test]
fn clear_deletes_what_is_selected() {
    // SEL-20: observed.
    let out = run(r#"
create button "b1"
create button "b2"
create field "f"
put "hello world" into field "f"
select button "b1"
clear
put there is a button "b1", there is a button "b2"
select empty
select char 1 to 6 of field "f"
clear
put field "f"
clear button "b2"
put there is a button "b2"
"#);
    assert_eq!(out, ["false,true", "world", "false"]);
    // A handler of that name still works.
    let out = run("on clear pWhat\nput \"mine\" && pWhat\nend clear\nclear \"x\"");
    assert_eq!(out, ["mine x"]);
}

#[test]
fn log_calls_the_handler_the_logmessage_names() {
    // LOG-1: observed.
    let out = run(r#"
on log a, b
  put "log" && a && b
end log
on otherLog a
  put "other" && a
end otherLog
function costly
  put "worked it out"
  return 1
end costly
put the logMessage
log "one", 2
set the logMessage to "otherLog"
log "three"
set the logMessage to empty
log costly()
set the logMessage to "noSuchHandler"
try
  log "five"
catch e
  put "caught"
end try
"#);
    assert_eq!(out, ["log", "log one 2", "other three", "caught"]);
}

#[test]
fn seek_moves_the_place_in_an_open_file() {
    // STR-9: observed, but for the relative steps' limits.
    let out = run(r#"
open file "s.txt" for update
write "123456789--" to file "s.txt"
seek to 9 in file "s.txt"
write "10" to file "s.txt"
seek to 0 in file "s.txt"
read from file "s.txt" for 3
put it
read from file "s.txt" for 2
seek relative -4 in file "s.txt"
read from file "s.txt" for 2
put it
seek rel 1 in file "s.txt"
read from file "s.txt" for 1
put it
seek to -3 in file "s.txt"
read from file "s.txt" for 1
put it
seek to 100 in file "s.txt"
read from file "s.txt" for 1
put "[" & it & "]" && the result
close file "s.txt"
try
  seek to 1 in file "s.txt"
catch e
  put e
end try
"#);
    assert_eq!(
        out,
        [
            "123",
            "23",
            "5",
            "9",
            "[] eof",
            "The file \"s.txt\" isn't open"
        ]
    );
}

#[test]
fn revert_goes_back_to_the_file() {
    // RVT-1: observed, but that a stack never saved stays.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"set the name of this stack to "Work"
create card "second"
create button "one"
go card 1
set the script of this stack to "on closeStack;put quote;end closeStack"
set the script of this stack to "on closeStack" & return & "put 1" & return & "end closeStack" & return & "on openStack" & return & "put 2" & return & "end openStack""#,
            &mut host,
        )
        .expect("made");
    let tree = interp.export_stack("stack \"Work\"").expect("exported");
    host.files.insert("/work.xt".to_string(), tree);
    interp
        .run_source(
            r#"set the filename of this stack to "/work.xt"
set the uMark of this stack to "changed"
go card 2
delete button "one"
revert
put the uMark of stack "Work" & "|" & the number of stacks && the number of this card
put there is a button "one" of card 2, the xtChanged of this stack
create stack "Other"
revert stack "Other"
put the result, there is a stack "Other"
set the filename of stack "Other" to "/gone.xt"
revert stack "Other"
put there is a stack "Other"
go stack "Other"
set the uMark of stack "Work" to "again"
close stack "Work"
revert stack "Work"
put the uMark of stack "Work" & "|" & the openStacks"#,
            &mut host,
        )
        .expect("reverted");
    assert_eq!(
        host.out,
        [
            "1",
            "2",
            "|1 1",
            "true,false",
            "The stack has never been saved,true",
            "true",
            "1",
            "|Other"
        ]
    );
}

#[test]
fn sheets_drawers_compact_and_breakpoint() {
    // WIN-48, CMP-2, DBG-1: from OpenXTalk's dictionary.
    let out = run(r#"
create stack "Tips"
create stack "Main"
drawer stack "Tips" at left of stack "Main" aligned to top
put the mode of stack "Tips"
go stack "Tips" as drawer
put the mode of stack "Tips"
compact stack "Main"
breakpoint
if true then breakpoint
put "on"
"#);
    assert_eq!(out, ["4", "4", "on"]);
    assert!(run_err("compact stack \"None\"").message.contains("None"));
    let out = run("create stack \"S\"\nset the script of stack \"S\" to \"on openCard\" & return & \"put the mode of stack \" & quote & \"S\" & quote & return & \"close stack \" & quote & \"S\" & quote & return & \"end openCard\"\nclose stack \"S\"\nsheet stack \"S\" in stack \"Untitled\"\nput \"done\"");
    assert_eq!(out, ["5", "done"]);
}

#[test]
fn the_lists_of_what_a_card_group_and_stack_hold() {
    // OBJ-47: observed in OXT-Beyond, 2026-12-25.
    let out = run(r#"
create button "b"
create button "c"
group button "b" and button "c"
set the name of group 1 to "g"
create field "f"
create card "two"
create button "own"
go card 1
function flat pList
  replace return with "," in pList
  return pList
end flat
put flat(the childControlNames of this card) && flat(the controlNames of this card) && flat(the groupNames of this card)
put flat(the controlNames of group "g") && flat(the childControlNames of group "g")
put the childControlIDs of group "g" is (the id of button "b" & return & the id of button "c")
put "[" & the backgroundNames of this stack & the sharedGroupIDs of this card & "]"
set the backgroundBehavior of group "g" to true
put the backgroundNames of this stack && the sharedGroupNames of this stack && the backgroundNames of this card
put the backgroundIDs of this stack is the id of group "g"
put the groupNames of this card
"#);
    assert_eq!(
        out,
        [
            "g,f g,b,c,f g",
            "b,c b,c",
            "true",
            "[]",
            "g g g",
            "true",
            "g"
        ]
    );
    let err = run_err("set the controlNames of this card to \"x\"");
    assert!(err.message.contains("can't be changed"), "{}", err.message);
}

#[test]
fn how_a_hilited_button_looks_has_settings() {
    // BTN-18: a new button's, observed.
    let out = run("create button \"b\"\nput the showHilite of button \"b\" && the hiliteBorder of button \"b\" && the hiliteFill of button \"b\"");
    assert_eq!(out, ["false true true"]);
}

#[test]
fn a_group_fits_what_it_shows() {
    // GRP-6 and GRP-7: each number observed in OXT-Beyond, 2026-12-25.
    let start = r#"
create button "b"
set the rect of button "b" to 20,20,60,40
create button "c"
set the rect of button "c" to 100,20,160,40
group button "b" and button "c"
set the name of group 1 to "g"
"#;
    let out = run(&format!(
        r#"{start}set the right of button "c" to 300
put the rect of group "g"
set the rect of group "g" to 0,0,500,300
put the rect of group "g" && the rect of button "b"
set the right of button "c" to 200
put the rect of group "g"
hide button "c"
put the rect of group "g"
show button "c"
set the lockLocation of group "g" to true
set the right of button "c" to 400
put the rect of group "g"
set the lockLocation of group "g" to false
put the rect of group "g"
set the right of button "c" to 401
put the rect of group "g"
delete button "c"
put the rect of group "g"
set the margins of group "g" to 10
put the rect of group "g"
set the clipsToRect of group "g" to true
set the right of button "b" to 300
put the rect of group "g"
set the clipsToRect of group "g" to false
put the rect of group "g"
set the margins of group "g" to 4
delete button "b"
put the rect of group "g"
"#
    ));
    assert_eq!(
        out,
        [
            "16,16,304,44",
            "0,0,500,300 4,4,44,24",
            "0,0,204,28",
            "0,0,48,28",
            "0,0,204,28",
            "0,0,204,28",
            "0,0,405,28",
            "0,0,48,28",
            "-6,-6,54,34",
            "-6,-6,54,34",
            "250,-6,310,34",
            "256,0,264,8"
        ]
    );
    let out = run(&format!(
        r#"{start}set the rect of group "g" to 10,10,90,60
set the boundingRect of group "g" to 0,0,200,100
set the right of button "c" to 400
put the rect of group "g"
set the topLeft of group "g" to 50,50
put the rect of group "g" && the boundingRect of group "g"
set the boundingRect of group "g" to empty
put the rect of group "g" is the formattedRect of group "g"
create group "outer"
create group "in" in group "outer"
create button "e" in group "in"
set the rect of button "e" to 200,200,300,220
put the rect of group "in" && the rect of group "outer"
"#
    ));
    assert_eq!(
        out,
        [
            "0,0,200,100",
            "50,50,250,150 50,50,250,150",
            "true",
            "196,196,304,224 192,192,308,228"
        ]
    );
}

#[test]
fn the_unicode_properties_are_utf_16() {
    // TXT-6: low byte first, observed in OXT-Beyond, 2026-12-25.
    let out = run(r#"
create field "f"
set the unicodeText of field "f" to numToByte(65) & numToByte(0) & numToByte(66) & numToByte(38)
put the text of field "f" is "A" & numToCodepoint(9794)
put the number of bytes in the unicodeText of field "f" && byteToNum(byte 4 of the unicodeText of field "f")
put the unicodePlainText of field "f" is the unicodeText of field "f"
create button "b"
set the unicodeLabel of button "b" to uniEncode("Go")
put the label of button "b" && uniDecode(the unicodeTitle of button "b")
set the unicodeText of button "b" to numToByte(65) & numToByte(0) & numToByte(66)
put the text of button "b"
"#);
    assert_eq!(out, ["true", "4 38", "true", "Go Go", "A"]);
    let err = run_err("create field \"f\"\nset the unicodePlainText of field \"f\" to \"x\"");
    assert!(err.message.contains("can't be changed"), "{}", err.message);
}

#[test]
fn a_random_seed_gives_the_same_numbers_again() {
    // RND-3
    let out = run(r#"
set the randomSeed to 7
repeat 20 times
  put random(1000) & "," after tFirst
end repeat
set the randomSeed to 7
repeat 20 times
  put random(1000) & "," after tSecond
end repeat
set the randomSeed to 0
repeat 20 times
  put random(1000) & "," after tThird
end repeat
put (tFirst is tSecond) && (tFirst is tThird)
"#);
    assert_eq!(out, ["true false"]);
    assert!(run_err("set the randomSeed to \"x\"")
        .message
        .contains("whole number"));
}

#[test]
fn the_century_cutoff_says_which_century_a_short_year_is_in() {
    // DAT-12
    let out = run(r#"
put the centuryCutoff
repeat for each item y in "35,50"
  set the centuryCutoff to y
  put "1/2/40" into tDate
  convert tDate to dateItems
  put item 1 of tDate
  put "1/2/40,1/2/99" into tDates
  sort items of tDates descending dateTime
  put tDates
end repeat
"#);
    assert_eq!(
        out,
        ["35", "1940", "1/2/99,1/2/40", "2040", "1/2/40,1/2/99"]
    );
}

#[test]
fn the_property_names_have_the_players_and_the_global_ones() {
    // LST-4
    let out = run("put the propertyNames into tNames\nrepeat for each item p in \"paused,looping,tool,stacksInUse,unicodeText\"\n  put p is among the lines of tNames\nend repeat");
    assert_eq!(out, ["true"; 5]);
}

#[test]
fn other_names_and_the_window_boxes() {
    // SYN-8, GRC-32, WIN-49: observed in OXT-Beyond, 2026-12-26.
    let out = run(r#"
set the title of this stack to "T1"
create button "b"
set the title of button "b" to "T2"
put the label of this stack && the title of button "b"
set the title of this card to "mine"
put "[" & the label of this card & "]" && the title of this card
put the closeBox of this stack && the zoomBox of this stack && the collapseBox of this stack
set the closeBox of this stack to false
put the decorations of this stack
set the minimizeBox of this stack to false
put the decorations of this stack && the collapseBox of this stack
set the decorations of this stack to "title"
set the zoomBox of this stack to true
put the decorations of this stack && the maximizeBox of this stack && the closeBox of this stack
create graphic "g"
set the style of graphic "g" to "polygon"
set the points of graphic "g" to "10,10" & return & "50,30"
put line 1 of the relativePoints of graphic "g" && line 2 of the relativePoints of graphic "g"
set the relativePoints of graphic "g" to "0,0" & return & "20,20"
put line 1 of the points of graphic "g" && line 2 of the points of graphic "g" && the rect of graphic "g"
set the roundRadius of graphic "g" to 20
put the roundWidth of graphic "g"
set the roundHeight of graphic "g" to 8
put the roundRadius of graphic "g"
"#);
    assert_eq!(
        out,
        [
            "T1 T2",
            "[] mine",
            "true true true",
            "title,menu,minimize,maximize",
            "title,menu,maximize false",
            "title,maximize true false",
            "0,0 40,20",
            "10,10 30,30 9,9,31,31",
            "20",
            "8"
        ]
    );
}

#[test]
fn a_clicked_button_is_visited() {
    // BTN-19
    let out = run(r#"
create button "b"
put the visited of button "b"
set the visited of button "b" to true
put the visited of button "b"
put "visited" is among the lines of the customKeys of button "b"
set the visited of button "b" to false
put the visited of button "b"
"#);
    assert_eq!(out, ["false", "true", "false", "false"]);
}

/// MRG-1 (observed in OXT-Beyond 9.7.1, 2026-12-26): the margins are one
/// number, or four when the sides differ: left, top, right, bottom.
#[test]
fn mrg_1_each_side_has_its_margin() {
    let out = run(
        "create field \"f\"\ncreate button \"b\"\n\
         put the margins of field \"f\" && the leftMargin of field \"f\" && the topMargin of button \"b\"\n\
         set the leftMargin of field \"f\" to 20\nput the margins of field \"f\"\n\
         set the margins of field \"f\" to 5\nput the margins of field \"f\" && the leftMargin of field \"f\"\n\
         set the margins of field \"f\" to \"1,2,3,4\"\n\
         put the leftMargin of field \"f\" && the topMargin of field \"f\" && the rightMargin of field \"f\" && the bottomMargin of field \"f\"\n\
         set the properties of button \"b\" to the properties of field \"f\"\nput the margins of button 1\n\
         set the margins of field \"f\" to \"7,7,7,7\"\nput the margins of field \"f\"\n\
         set the leftMargin of field \"f\" to 2.6\nput the margins of field \"f\"\n\
         put the customKeys of field \"f\" is empty",
    );
    assert_eq!(
        out,
        ["8 8 4", "20,8,8,8", "5 5", "1 2 3 4", "1,2,3,4", "7", "3,7,7,7", "true"]
    );
    for wrong in [
        "set the margins of field 1 to \"1,2\"",
        "set the topMargin of field 1 to \"abc\"",
    ] {
        let mut host = Capture::default();
        let script = format!("create field \"f\"\n{wrong}");
        assert!(Interpreter::new().run_source(&script, &mut host).is_err());
    }
}

/// CLR-23 (observed in OXT-Beyond 9.7.1, 2026-12-26): each line of the
/// colors has a name of its own, and hilitedIcon is hiliteIcon.
#[test]
fn clr_23_the_colors_by_number() {
    let out = run(
        "create button \"b\"\nset the firstColor of button \"b\" to \"red\"\n\
         set the secondColor of button \"b\" to \"blue\"\nset the focusColor of button \"b\" to \"green\"\n\
         put the foregroundColor of button \"b\" && the backgroundColor of button \"b\" && the eighthColor of button \"b\"\n\
         set the hilitedIcon of button \"b\" to 12\nput the hiliteIcon of button \"b\"",
    );
    assert_eq!(out, ["red blue green", "12"]);
}

#[test]
fn a_group_scrolls_past_what_it_holds() {
    // GRP-9, from LiveCode's Dictionary.
    let script = r#"
create group "G"
set the lockLoc of group "G" to true
set the rect of group "G" to 20,20,220,120
create button "B" in group "G"
set the rect of button "B" to 30,30,110,300
set the vScroll of group "G" to -50
put the vScroll of group "G"
set the unboundedVScroll of group "G" to true
set the vScroll of group "G" to -50
put the vScroll of group "G"
set the unboundedVScroll of group "G" to false
put the vScroll of group "G"
set the unboundedVScroll of group "G" to true
set the vScroll of group "G" to 5000
set the vScrollbar of group "G" to true
put the vScroll of group "G" < 300 and the vScroll of group "G" >= 180
set the unboundedHScroll of group "G" to true
set the hScroll of group "G" to 900
put the hScroll of group "G"
set the unboundedHScroll of group "G" to false
put the hScroll of group "G"
"#;
    assert_eq!(run(script), vec!["0", "-50", "0", "true", "900", "0"]);
}

#[test]
fn groups_and_backgrounds_tell_the_inspector_the_same_properties() {
    // IDE-5, PRT-16: a background is a group. The Inspector's rows are the
    // properties a kind declares, so one declared for only one of them is
    // missing from the other's.
    let source = include_str!("../stdlib/parts.xt");
    let declared = |kind: &str| -> Vec<&str> {
        let mut names: Vec<&str> = source
            .lines()
            .skip_while(|l| !l.starts_with(&format!("part {kind} ")))
            .take_while(|l| *l != "end part")
            .filter_map(|l| l.trim().strip_prefix("property ")?.split(' ').next())
            .collect();
        names.sort_unstable();
        names
    };
    assert!(declared("group").contains(&"clipsToRect"));
    // Only a background has a picture of its own to show (MHC-15).
    let mut background = declared("background");
    background.retain(|name| *name != "showPict");
    assert_eq!(declared("group"), background);
}

#[test]
fn the_selected_button_of_a_family_of_a_card() {
    // SEL-24, as HyperCard stacks write it.
    let out = run(r#"create button "a"
set the family of button "a" to 1
set the hilite of button "a" to true
put the selectedButton of family 1 of this card
get the selectedButton of family 1 of this card
if it is not empty then set the hilight of it to false
put "[" & the selectedButton of card family 1 of card 1 & "]"
set the hilite of button "a" to true
create card
put "[" & the selectedButton of family 1 of this card & "]"
put the short name of the selectedButton of family 1 of card 1"#);
    assert_eq!(out, ["card button 1", "[]", "[]", "a"]);
}
