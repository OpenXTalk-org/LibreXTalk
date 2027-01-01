//! Tests of arrays, JSON, binary data, numbers, and dates.

use super::*;

/// An array {"name": "Ada", "langs": {"1": "xTalk", "2": "Rust"}}, built in
/// Rust because there is no array syntax yet.
fn sample_array() -> Value {
    let mut langs = Array::new();
    langs.set("1", Value::from("xTalk"));
    langs.set("2", Value::from("Rust"));
    let mut person = Array::new();
    person.set("name", Value::from("Ada"));
    person.set("langs", Value::from(langs));
    Value::from(person)
}

/// Run `src` with the variable `a` holding the sample array.
fn with_array(src: &str) -> (Interpreter, Capture) {
    let mut interp = Interpreter::new();
    interp.set_variable("a", sample_array()).unwrap();
    let mut host = Capture::default();
    interp
        .run_source(src, &mut host)
        .expect("script should run");
    (interp, host)
}

/// A host at a fixed moment, 2026-11-29 15:05:12 UTC (a Sunday), eight
/// hours behind UTC.
#[derive(Default)]
struct Pacific(Capture);

impl Host for Pacific {
    fn message(&mut self, text: &str) {
        self.0.message(text);
    }
    fn now(&mut self) -> Duration {
        Duration::from_secs(1_795_964_712)
    }
    fn utc_offset(&mut self) -> i64 {
        -8 * 3600
    }
}

fn run_pacific(src: &str) -> Vec<String> {
    let mut interp = Interpreter::new();
    let mut host = Pacific::default();
    interp.run_source(src, &mut host).unwrap();
    host.0.out
}

// ----- the value type: text or array (VAL-10 to VAL-15) ----------------------

#[test]
fn an_array_survives_put_get_and_globals() {
    let (interp, _) = with_array(
        r#"
put a into b
get b
put it into c
global g
put c into g
"#,
    );
    for name in ["b", "c", "it", "g"] {
        assert_eq!(
            interp.variable(name),
            Some(sample_array()),
            "variable {name}"
        );
    }
}

#[test]
fn an_array_passes_through_handlers_and_the_result() {
    let (interp, _) = with_array(
        r#"
function same x
  return x
end same
on keep x
  return x
end keep
put same(a) into b
keep a
put the result into c
"#,
    );
    assert_eq!(interp.variable("b"), Some(sample_array()));
    assert_eq!(interp.variable("c"), Some(sample_array()));
}

#[test]
fn an_array_used_as_text_is_empty() {
    let (_, host) = with_array(
        r#"
put a
put a & "x"
put the length of a
"#,
    );
    assert_eq!(host.out, vec!["", "x", "0"]);
}

#[test]
fn an_array_that_holds_something_is_not_empty() {
    // VAL-19: `if tGIF["image"][3] is empty then next repeat`.
    let src = "put 1 into a[\"x\"][\"y\"]
put 1 into b[\"x\"][\"y\"]
put (a[\"x\"] is empty) && (a is not empty) && (a[\"q\"] is empty) && (a = \"\")
put (a is b) && (a[\"x\"] is b)
delete variable a[\"x\"][\"y\"]
put (a[\"x\"] is empty) && (a is b)";
    assert_eq!(
        run(src),
        ["false true true false", "true false", "true false"]
    );
}

#[test]
fn built_in_functions_see_an_array_argument_as_empty_text() {
    let (_, host) = with_array(
        r#"
on report x
  put "[" & param(1) & "]"
end report
report a
"#,
    );
    assert_eq!(host.out, vec!["[]"]);
}

#[test]
fn putting_text_before_or_after_an_array_makes_text() {
    let (interp, _) = with_array("put \"x\" after a");
    assert_eq!(interp.variable("a"), Some(Value::from("x")));
}

#[test]
fn the_prompt_lists_an_array_as_an_array() {
    let (interp, _) = with_array("put 1 into n");
    let vars = interp.variables();
    assert!(vars.contains(&("a".to_string(), "(an array of 2 entries)".to_string())));
    assert!(vars.contains(&("n".to_string(), "1".to_string())));
}

#[test]
fn set_variable_refuses_constants() {
    let mut interp = Interpreter::new();
    assert!(interp
        .set_variable("Empty", Value::from("x"))
        .unwrap_err()
        .message
        .contains("constant"));
    assert_eq!(interp.variable("never set"), None);
}

// ----- array syntax (ARR-1 to ARR-7) -----------------------------------------

#[test]
fn elements_are_stored_and_read_by_key() {
    let script = r#"
put "Ada" into a["name"]
put 36 into a["age"]
put a["name"]
put a["NAME"]
put a["age"] + 1
put "[" & a["missing"] & "]"
"#;
    assert_eq!(run(script), vec!["Ada", "Ada", "37", "[]"]);
}

#[test]
fn a_number_key_is_its_text() {
    // a[1] and a["1"] are one element, as in LiveCode Script.
    let script = r#"
put "first" into a[1]
put a["1"]
put "second" into a["2"]
put a[1 + 1]
put the number of elements in a
"#;
    assert_eq!(run(script), vec!["first", "second", "2"]);
}

#[test]
fn keys_can_be_any_expression() {
    let script = r#"
put "k" into tKey
put 1 into a[tKey & 2]
put a["k2"]
repeat with i = 1 to 3
  put i * i into squares[i]
end repeat
put squares[3]
"#;
    assert_eq!(run(script), vec!["1", "9"]);
}

#[test]
fn arrays_nest() {
    let script = r#"
put "Madrid" into capitals["Spain"]["name"]
put 3165000 into capitals["Spain"]["population"]
put capitals["spain"]["NAME"]
put the number of elements in capitals["Spain"]
put capitals["Spain"] is an array
put "[" & capitals["Spain"]["missing"]["deeper"] & "]"
"#;
    assert_eq!(run(script), vec!["Madrid", "2", "true", "[]"]);
}

#[test]
fn the_keys_come_one_per_line_in_the_order_added() {
    // ARR-14: in the order they were added.
    let script = r#"
put 1 into a["banana"]
put 2 into a["Apple"]
put 3 into a["cherry"]
put the keys of a
put the number of lines of the keys of a
put "[" & the keys of "plain text" & "]"
"#;
    assert_eq!(run(script), vec!["banana\nApple\ncherry", "3", "[]"]);
}

#[test]
fn is_an_array_tells_arrays_from_text() {
    let script = r#"
put 1 into a["x"]
put "hello" into t
put a is an array
put t is an array
put t is not an array
put a is not an array
put a is a array
"#;
    assert_eq!(run(script), vec!["true", "false", "true", "false", "true"]);
}

#[test]
fn storing_an_element_into_text_makes_an_array() {
    let script = r#"
put "plain" into v
put 1 into v["k"]
put v is an array
put v["k"]
"#;
    assert_eq!(run(script), vec!["true", "1"]);
}

#[test]
fn repeat_for_each_walks_keys_and_elements() {
    let script = r#"
put 1 into a["b"]
put 2 into a["a"]
put 3 into a["c"]
repeat for each key k in a
  put k & "=" & a[k]
end repeat
repeat for each element e in a
  put e
end repeat
repeat for each key k in "not an array"
  put "never"
end repeat
"#;
    assert_eq!(run(script), vec!["b=1", "a=2", "c=3", "1", "2", "3"]);
}

#[test]
fn next_and_exit_repeat_work_in_for_each() {
    let script = r#"
repeat with i = 1 to 5
  put i into a[i]
end repeat
repeat for each element e in a
  if e = 2 then next repeat
  if e = 4 then exit repeat
  put e
end repeat
"#;
    assert_eq!(run(script), vec!["1", "3"]);
}

#[test]
fn changing_the_array_inside_for_each_does_not_change_the_walk() {
    let script = r#"
put 1 into a["x"]
put 2 into a["y"]
repeat for each key k in a
  put 99 into a["z" & k]
  delete variable a["y"]
  put k
end repeat
put the number of elements in a
"#;
    assert_eq!(run(script), vec!["x", "y", "3"]);
}

#[test]
fn delete_variable_removes_elements_or_the_variable() {
    let script = r#"
put 1 into a["x"]
put 2 into a["y"]
put 3 into a["n"]["deep"]
delete variable a["x"]
delete a["y"]
delete variable a["n"]["deep"]
delete variable a["never there"]
put the keys of a
put the number of elements in a["n"]
delete variable a
put a
"#;
    // Still a variable here, and empty (VAL-20, observed in OXT-Beyond
    // 2026-12-19).
    assert_eq!(run(script), vec!["n", "0", ""]);
}

#[test]
fn put_before_after_and_arithmetic_work_on_elements() {
    let script = r#"
put "middle" into a["s"]
put "<" before a["s"]
put ">" after a["s"]
put a["s"]
put 10 into a["count"]
add 5 to a["count"]
multiply a["count"] by 2
put a["count"]
"#;
    assert_eq!(run(script), vec!["<middle>", "30"]);
}

#[test]
fn chunks_of_elements_can_be_read_changed_and_deleted() {
    let script = r#"
put "one two three" into a["words"]
put word 2 of a["words"]
put "TWO" into word 2 of a["words"]
put a["words"]
delete word 1 of a["words"]
put a["words"]
"#;
    assert_eq!(run(script), vec!["two", "one TWO three", "TWO three"]);
}

#[test]
fn copies_of_arrays_are_independent() {
    let script = r#"
on change x
  put "changed" into x["k"]
  return x["k"]
end change
put "original" into a["k"]
put a into b
put "copy" into b["k"]
change a
put the result
put a["k"]
put b["k"]
"#;
    assert_eq!(run(script), vec!["changed", "original", "copy"]);
}

#[test]
fn global_arrays_work_across_handlers() {
    let script = r#"
on remember k, v
  global gStore
  put v into gStore[k]
end remember
remember "a", 1
remember "b", 2
global gStore
put the keys of gStore
"#;
    assert_eq!(run(script), vec!["a\nb"]);
}

#[test]
fn array_syntax_errors() {
    assert!(run_err("put a[1").message.contains("Expected ']' here"));
    assert!(run_err("put 1 into empty[\"x\"]")
        .message
        .contains("constant"));
    assert!(run_err("repeat for each thing w in x\nend repeat")
        .message
        .contains("Expected key, element, line"));
}

// ----- array and list literals (ARR-8, ARR-9) ---------------------------------

#[test]
fn an_array_literal_makes_a_keyed_array() {
    let script = r#"
put {"name": "Alice", "role": "Admin", "active": true} into tUser
put tUser["name"]
put tUser["active"]
put the keys of tUser
put tUser is an array
"#;
    assert_eq!(
        run(script),
        vec!["Alice", "true", "name\nrole\nactive", "true"]
    );
}

#[test]
fn a_list_literal_numbers_its_items_from_one() {
    let script = r#"
put ["red", "green", "blue"] into tColors
put tColors[1]
put tColors[3]
put the number of elements in tColors
put the keys of tColors
"#;
    assert_eq!(run(script), vec!["red", "blue", "3", "1\n2\n3"]);
}

#[test]
fn literals_nest() {
    let script = r#"
put {"ports": [80, 443], "meta": {"version": 2}} into tConfig
put tConfig["ports"][2]
put tConfig["meta"]["version"]
put tConfig["ports"] is an array
"#;
    assert_eq!(run(script), vec!["443", "2", "true"]);
}

#[test]
fn literal_keys_and_values_are_expressions() {
    let script = r#"
put "na" into tPrefix
put 5 into n
put {tPrefix & "me": "Ada", 1: n * 2, "list": [n, n + 1]} into a
put a["name"]
put a["1"]
put a[1]
put a["list"][2]
"#;
    assert_eq!(run(script), vec!["Ada", "10", "10", "6"]);
}

#[test]
fn empty_literals_are_empty_arrays() {
    let script = r#"
put {} into a
put [] into b
put a is an array
put b is an array
put the number of elements in a
"#;
    assert_eq!(run(script), vec!["true", "true", "0"]);
}

#[test]
fn a_literal_replaces_the_whole_variable() {
    let script = r#"
put 1 into a["old"]
put {"new": 2} into a
put the keys of a
"#;
    assert_eq!(run(script), vec!["new"]);
}

#[test]
fn a_repeated_key_keeps_its_last_value() {
    assert_eq!(
        run("put {\"k\": 1, \"K\": 2} into a\nput a[\"k\"]\nput the number of elements in a"),
        vec!["2", "1"]
    );
}

#[test]
fn literals_may_span_lines_and_end_with_a_comma() {
    let script = r#"
put {
  "name": "Ada",
  "langs": [
    "xTalk",
    "Rust",
  ],
} into a
put a["langs"][2]
"#;
    assert_eq!(run(script), vec!["Rust"]);
}

#[test]
fn for_each_walks_a_long_list_in_order() {
    let script = r#"
put ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"] into tList
repeat for each element e in tList
  put e after tLetters
end repeat
put tLetters
"#;
    assert_eq!(run(script), vec!["abcdefghijk"]);
}

#[test]
fn literals_can_be_arguments_and_return_values() {
    let script = r#"
function pair a, b
  return [a, b]
end pair
on report x
  put the number of elements in x
end report
put pair("x", "y") into p
put p[2]
report {"a": 1, "b": 2}
report [1, 2, 3], "ignored"
"#;
    assert_eq!(run(script), vec!["y", "2", "3"]);
}

#[test]
fn an_unfinished_literal_asks_for_more_lines() {
    let err = crate::parse_script("put {\"a\": 1,").unwrap_err();
    assert!(err.incomplete, "{}", err.message);
    let err = crate::parse_script("put [1, 2").unwrap_err();
    assert!(err.incomplete, "{}", err.message);
}

#[test]
fn literal_syntax_errors() {
    assert!(run_err("put {\"a\" 1} into x")
        .message
        .contains("Expected ':' here"));
    assert!(run_err("put [1 2] into x")
        .message
        .contains("Expected ',' or ']' here"));
    assert!(run_err("put {\"a\": 1 \"b\": 2} into x")
        .message
        .contains("Expected ',' or '}' here"));
}

// ----- split and combine (ARR-10, ARR-11) ------------------------------------

#[test]
fn split_by_one_delimiter_numbers_the_pieces() {
    let script = r#"
put "red,green,blue" into tColors
split tColors by comma
put tColors is an array
put tColors[2]
put the number of elements in tColors
"#;
    assert_eq!(run(script), vec!["true", "green", "3"]);
}

#[test]
fn split_by_two_delimiters_makes_keys_and_values() {
    let script = r#"
put "name:Ada" & return & "lang:Rust:2018" & return & "flag" into tData
split tData by return and colon
put tData["name"]
put tData["lang"]
put "[" & tData["flag"] & "]"
put the keys of tData
"#;
    // Only the first colon divides; a piece with none is a key, empty value.
    assert_eq!(
        run(script),
        vec!["Ada", "Rust:2018", "[]", "name\nlang\nflag"]
    );
}

#[test]
fn split_keeps_empty_pieces_but_not_a_trailing_one() {
    let script = r#"
put "a,,b," into t
split t by comma
put the number of elements in t
put "[" & t[2] & "]"
put empty into e
split e by comma
put e is an array
put the number of elements in e
"#;
    assert_eq!(run(script), vec!["3", "[]", "true", "0"]);
}

#[test]
fn combine_reverses_split() {
    let script = r#"
put "one two three" into t
split t using space
combine t with space
put t
put "k1=v1;k2=v2" into p
split p by ";" and "="
combine p by ";" and "="
put p
"#;
    assert_eq!(run(script), vec!["one two three", "k1=v1;k2=v2"]);
}

#[test]
fn combine_joins_in_key_order() {
    let script = r#"
put ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"] into t
combine t by empty & "-"
put t
put {"b": 2, "a": 1} into m
combine m by comma and ":"
put m
put "plain" into x
combine x by comma
put x
"#;
    assert_eq!(
        run(script),
        vec!["a-b-c-d-e-f-g-h-i-j-k", "b:2,a:1", "plain"]
    );
}

#[test]
fn split_and_combine_work_on_elements() {
    let script = r#"
put "x,y" into a["list"]
split a["list"] by comma
put a["list"][2]
combine a["list"] by "+"
put a["list"]
"#;
    assert_eq!(run(script), vec!["y", "x+y"]);
}

#[test]
fn split_needs_a_delimiter() {
    assert!(run_err("put \"a\" into t\nsplit t by empty")
        .message
        .contains("not empty"));
}

#[test]
fn split_and_combine_are_still_handler_names() {
    let script = r#"
on split what
  put "my split: " & what
end split
on combine
  put "my combine"
end combine
split "logs"
combine
"#;
    assert_eq!(run(script), vec!["my split: logs", "my combine"]);
}

// ----- JSON (JSN-1 to JSN-6) and the properties of an object (PRP-2) ----------

#[test]
fn json_to_array_reads_json() {
    let script = r#"
put "{" & quote & "name" & quote & ": " & quote & "Ada" & quote & ", " & quote & "langs" & quote & ": [1, 2.50, true, null]}" into tJSON
put JSONToArray(tJSON) into a
put a["name"]
put a["langs"][2]
put a["langs"][3]
put "[" & a["langs"][4] & "]"
put a["langs"] is an array
"#;
    assert_eq!(run(script), vec!["Ada", "2.50", "true", "[]", "true"]);
}

#[test]
fn array_to_json_writes_minified_or_prettified() {
    let script = r#"
put {"name": "Ada", "langs": ["xTalk", "Rust"], "age": 36} into a
put ArrayToJSON(a)
put ArrayToJSON(a, "", true)
"#;
    assert_eq!(
        run(script),
        vec![
            r#"{"name":"Ada","langs":["xTalk","Rust"],"age":36}"#,
            "{\n  \"name\": \"Ada\",\n  \"langs\": [\n    \"xTalk\",\n    \"Rust\"\n  ],\n  \"age\": 36\n}"
        ]
    );
}

#[test]
fn array_to_json_can_force_the_root_type() {
    let script = r#"
put ArrayToJSON({}, "array")
put ArrayToJSON(["x"], "object")
"#;
    assert_eq!(run(script), vec!["[]", r#"{"1":"x"}"#]);
    assert!(run_err("put ArrayToJSON({}, \"list\")")
        .message
        .contains("object, array, or empty"));
}

#[test]
fn the_json_of_forms() {
    let script = r#"
put [1, {"a": "b"}] into a
put the JSON of a
put the minified JSON of a
put the prettified JSON of a
put the JSON of "plain text"
put the json of 42
"#;
    assert_eq!(
        run(script),
        vec![
            r#"[1,{"a":"b"}]"#,
            r#"[1,{"a":"b"}]"#,
            "[\n  1,\n  {\n    \"a\": \"b\"\n  }\n]",
            "\"plain text\"",
            "42"
        ]
    );
}

#[test]
fn json_round_trips_through_arrays() {
    let script = r#"
put {"ports": [80, 443], "meta": {"version": 2, "note": "a" & return & "b"}} into a
put the JSON of a into j
put JSONToArray(j) into b
put the JSON of b is j
put b["meta"]["note"] is ("a" & return & "b")
"#;
    assert_eq!(run(script), vec!["true", "true"]);
}

#[test]
fn bad_json_is_an_error_a_script_can_catch() {
    let script = r#"
try
  put JSONToArray("{" & quote & "a" & quote & " 1}") into a
catch e
  put e
end try
"#;
    let out = run(script);
    assert!(
        out[0].contains("This isn't valid JSON (line 1, column 6)"),
        "{}",
        out[0]
    );
}

#[test]
fn a_handler_named_like_a_json_function_overrides_it() {
    let script = r#"
function JSONToArray x
  return "mine"
end JSONToArray
put JSONToArray("[]")
"#;
    assert_eq!(run(script), vec!["mine"]);
}

#[test]
fn the_properties_of_an_object_are_an_array() {
    let script = r#"
create button "OK"
set the hilite of button "OK" to true
set the shoeSize of button "OK" to 42
put the properties of button "OK" into p
put p is an array
put p["name"]
put p["hilite"]
put p["shoesize"]
put p["id"]
put p["script"] is empty
"#;
    assert_eq!(run(script), vec!["true", "OK", "true", "42", "3", "true"]);
}

#[test]
fn the_json_of_the_properties_of_a_part() {
    let script = r#"
create button "OK"
put JSONToArray(the JSON of the properties of button "OK") into p
put p["rect"]
put the prettified JSON of the properties of button 1 contains (quote & "name" & quote & ": " & quote & "OK" & quote)
"#;
    assert_eq!(run(script), vec!["0,0,100,24", "true"]);
}

#[test]
fn setting_the_properties_sets_each_one() {
    let script = r#"
create button "A"
create button "B"
set the rect of button "A" to "10,10,50,30"
set the label of button "A" to "Hi"
put the properties of button "A" into p
put "Copy" into p["name"]
set the properties of button "B" to p
put the short name of button 2
put the rect of button 2
put the label of button 2
put the id of button 2
"#;
    // The id is skipped: button B keeps its own.
    assert_eq!(run(script), vec!["Copy", "10,10,50,30", "Hi", "4"]);
    assert!(
        run_err("create button \"A\"\nset the properties of button 1 to \"x\"")
            .message
            .contains("only be set to an array")
    );
}

// ----- dates and times (DAT-1 to DAT-6) ---------------------------------------

#[test]
fn the_date_and_time_in_every_form() {
    let script = r#"
put the date
put the short date
put the abbreviated date
put the long date
put the time
put the long time
put the internet date
set the twelveHourTime to false
put the long time
put the twelveHourTime
"#;
    assert_eq!(
        run_pacific(script),
        vec![
            "11/29/26",
            "11/29/26",
            "Sun, Nov 29, 2026",
            "Sunday, November 29, 2026",
            "7:05 AM",
            "7:05:12 AM",
            "Sun, 29 Nov 2026 07:05:12 -0800",
            "7:05:12",
            "false"
        ]
    );
}

#[test]
fn convert_reads_any_format_and_writes_others() {
    let script = r#"
put "11/29/26" into d
convert d to long date
put d
convert d to dateItems
put d
add 40 to item 3 of d
convert d to abbreviated date
put d
put "Sun, Nov 29, 2026 3:05 PM" into t
convert t from abbreviated date and short time to long date and long time
put t
put "not a date" into x
convert x to seconds
put x && the result
"#;
    assert_eq!(
        run_pacific(script),
        vec![
            "Sunday, November 29, 2026",
            "2026,11,29,0,0,0,1",
            "Fri, Jan 8, 2027",
            // The text gave no seconds, so they are 0.
            "Sunday, November 29, 2026 3:05:00 PM",
            // Not a date: unchanged, and the result says why.
            "not a date invalid date"
        ]
    );
}

#[test]
fn the_english_and_system_dates_and_times() {
    // DAT-9, as OXT-Beyond gives them on a US system (observed
    // 2026-12-23): english is the same as the plain form, and with no
    // locale from the host, so is system.
    let script = r#"
put the english date
put the long english date
put the long english time
put the system date
put the system time
put the long system time
put the abbr system date
put "11/29/26" into d
convert d to long english date
put d
convert d to system date and long system time
put d
"#;
    assert_eq!(
        run_pacific(script),
        vec![
            "11/29/26",
            "Sunday, November 29, 2026",
            "7:05:12 AM",
            "11/29/26",
            "7:05 AM",
            "7:05:12 AM",
            "Sun, Nov 29, 2026",
            "Sunday, November 29, 2026",
            "11/29/26 12:00:00 AM",
        ]
    );
}

/// A host whose system writes dates its own way (DAT-9).
#[derive(Default)]
struct German(Capture);

impl Host for German {
    fn message(&mut self, text: &str) {
        self.0.message(text);
    }
    fn now(&mut self) -> Duration {
        Duration::from_secs(1_795_964_712)
    }
    fn system_date(&mut self, form: crate::datetime::SystemForm, _utc: i64) -> Option<String> {
        use crate::datetime::SystemForm;
        Some(match form {
            SystemForm::ShortDate => "29.11.26".to_string(),
            SystemForm::LongTime => "15:05:12".to_string(),
            _ => return None,
        })
    }
}

#[test]
fn the_system_date_comes_from_the_host() {
    let mut interp = Interpreter::new();
    let mut host = German::default();
    interp
        .run_source(
            "put the system date\nput the long system time\nput the long system date\nput the date",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.0.out,
        vec![
            "29.11.26",
            "15:05:12",
            "Sunday, November 29, 2026",
            "11/29/26"
        ]
    );
}

#[test]
fn the_names_of_months_and_days_and_the_date_formats() {
    // DAT-10, DAT-11, as OXT-Beyond gives them (observed 2026-12-23).
    let script = r#"
put line 1 of the monthNames && line 12 of the long monthNames && the number of lines of the monthNames
put line 1 of the abbr monthNames && line 5 of the abbreviated monthNames && line 12 of the short monthNames
put line 1 of the weekdayNames && line 7 of the long weekdayNames && the number of lines of the weekdayNames
put line 1 of the abbr weekdayNames && line 1 of the short weekdayNames && line 7 of the short weekdayNames
put the dateFormat
put the long dateFormat
put the abbr dateFormat
"#;
    assert_eq!(
        run_pacific(script),
        vec![
            "January December 12",
            "Jan May 12",
            "Sunday Saturday 7",
            "Sun 1 7",
            "%#m/%#d/%y",
            "%A, %B %#d, %#Y",
            "%a, %b %#d, %#Y",
        ]
    );
}

#[test]
fn dates_are_a_type_and_sort_by_date() {
    let script = r#"
put ("11/29/26" is a date) && ("tomorrow" is a date)
put "Dec 1, 2026" & return & "11/29/26" & return & "junk" & return & "2026-01-05" into t
sort lines of t datetime
put t
"#;
    assert_eq!(
        run_pacific(script),
        vec!["true false", "2026-01-05\n11/29/26\nDec 1, 2026\njunk"]
    );
}

// ----- the numberFormat and the power functions (NUM-1, NUM-2) ----------------

#[test]
fn the_number_format_shapes_computed_numbers() {
    let script = r##"
put the numberFormat
set the numberFormat to "0.00"
put 1 / 3
put 1 + 1
put 3.14159 -- typed, not computed: left as written
put sqrt(2)
set the numberFormat to "#.##"
put 1 / 2
set the numberFormat to "000"
put 7 + 0
set the numberFormat to "0.######"
put 1 / 3
put -0.0000001 * 1
"##;
    assert_eq!(
        run(script),
        vec![
            "0.##########",
            "0.33",
            "2.00",
            "3.14159",
            "1.41",
            ".5",
            "007",
            "0.333333",
            "0"
        ]
    );
}

#[test]
fn the_number_format_belongs_to_one_handler() {
    let script = r#"
on inner
  put 2 / 3
end inner
on outer
  set the numberFormat to "0.0"
  put 2 / 3
  inner
  do "put 1 / 3"
  put the numberFormat
end outer
outer
put 2 / 3
"#;
    assert_eq!(
        run(script),
        vec!["0.7", "0.6666666667", "0.3", "0.0", "0.6666666667"]
    );
}

#[test]
fn the_number_format_can_go_back_to_its_default() {
    let script = "set the numberFormat to \"0.00\"\nput 1 / 4\nset the numberFormat to default\nput 1 / 8\nput the numberFormat";
    assert_eq!(run(script), vec!["0.25", "0.125", "0.##########"]);
}

#[test]
fn a_bad_number_format_is_an_error() {
    let err = run_err("set the numberFormat to \"abc\"");
    assert!(
        err.message.contains("isn't a number format"),
        "{}",
        err.message
    );
}

#[test]
fn powers_and_logarithms_of_two_and_ten() {
    let script = "put exp2(10)\nput exp10(3)\nput log2(1024)\nput log10(0.001)";
    assert_eq!(run(script), vec!["1024", "1000", "10", "-3"]);
    assert!(run_err("put log2(0)").message.contains("above 0"));
}

// ----- binary data (BIN-1 to BIN-7) -------------------------------------------

#[test]
fn base64_round_trips_text_and_binary() {
    let script = r#"
put base64Encode("Hello, world")
put base64Decode("SGVsbG8sIHdvcmxk")
put base64Decode(base64Encode("héllo")) is "héllo"
put numToByte(0) & numToByte(255) & numToByte(256 + 7) into tData
put base64Encode(tData)
put the length of base64Decode("AP8H")
"#;
    assert_eq!(
        run(script),
        vec!["SGVsbG8sIHdvcmxk", "Hello, world", "true", "AP8H", "3"]
    );
}

#[test]
fn binary_data_is_one_character_per_byte() {
    let script = r#"
put base64Decode("AP8H") into tData
put the number of bytes in tData
put byteToNum(byte 2 of tData)
put byteToNum(char 2 of tData)
put byteToNum(last byte of tData)
put numToByte(65) into byte 1 of tData
put byteToNum(byte 1 of tData) && the number of bytes in tData
repeat for each byte b in base64Decode("AQI=")
  put byteToNum(b)
end repeat
"#;
    assert_eq!(run(script), vec!["3", "255", "255", "7", "65 3", "1", "2"]);
}

#[test]
fn text_has_bytes_in_utf8_when_wider_than_a_byte() {
    let script = r#"
put "€" into t
put the number of chars in t && the number of bytes in t
put byteToNum(byte 1 of t)
put base64Encode(t)
"#;
    assert_eq!(run(script), vec!["1 3", "226", "4oKs"]);
    let err = run_err("put \"€x\" into t\nput \"y\" into byte 1 of t");
    assert!(err.message.contains("wider than a byte"), "{}", err.message);
}

#[test]
fn binary_data_shows_its_size_at_the_prompt_and_is_not_a_script() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source("put base64Decode(\"AP8H\") into tData", &mut host)
        .unwrap();
    let vars = interp.variables();
    assert!(
        vars.iter()
            .any(|(k, v)| k == "tdata" && v == "(binary data, 3 bytes)"),
        "{vars:?}"
    );
    let err =
        run_err("create button \"B\"\nset the script of button \"B\" to base64Decode(\"AA==\")");
    // Set through a property, data arrives as text; a stray byte is a
    // syntax error, never a silent change.
    assert!(err.message.contains("script"), "{}", err.message);
    let err = run_err("put base64Decode(\"a$\")");
    assert!(err.message.contains("not base64"), "{}", err.message);
}

// ----- binary data in properties, images, and stack files (BIN-8, BIN-9) ------

#[test]
fn an_image_keeps_its_picture_as_binary_data() {
    let script = format!(
        r#"
create image "Dot"
set the text of image "Dot" to base64Decode("{PNG_1X1}")
put the number of bytes in the text of image "Dot"
put byteToNum(byte 2 of the text of image "Dot")
set the sound of button 1 to base64Decode("AP8H")
"#
    );
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source("create button \"B\"", &mut host).unwrap();
    interp.run_source(&script, &mut host).unwrap();
    assert_eq!(host.out, vec!["70", "80"]);
    // The view hands the backend a data: address, not the bytes.
    let view = interp.view().unwrap();
    let text = crate::json::to_json(&view, crate::json::Layout::Minified, None);
    assert!(
        text.contains("\"src\":\"data:image/png;base64,iVBORw0KGgo"),
        "{text}"
    );
    assert!(!text.contains("\\u0089PNG"), "no raw bytes in the view");
}

#[test]
fn a_backend_reads_larger_pictures_apart_from_the_view() {
    // IMG-23: only the start of a file says it is a PNG, which is all the
    // engine looks at here.
    let picture = |last: u8| {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.push(last);
        bytes.resize(109, 200);
        let coded = crate::base64::encode(&bytes).replace('\n', "");
        format!("base64Decode(\"{coded}\")")
    };
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let run = |interp: &mut Interpreter, host: &mut Capture, script: &str| {
        interp.run_source(script, host).unwrap();
    };
    let view = |interp: &Interpreter| {
        crate::json::to_json(&interp.view().unwrap(), crate::json::Layout::Minified, None)
    };
    let script = format!(
        r#"
create image "A"
set the text of image "A" to {one}
create image "Same"
set the text of image "Same" to {one}
create group "G"
create image "Other" in group "G"
set the text of image "Other" to {two}
create button "B"
set the icon of button "B" to the id of image "Other"
create image "Small"
set the text of image "Small" to base64Decode("{PNG_1X1}")
create image "Drawn"
set the svgXML of image "Drawn" to "<svg xmlns='http://www.w3.org/2000/svg' width='9' height='9'><title>a drawing longer than a hundred bytes, which stays in the view all the same</title></svg>"
"#,
        one = picture(1),
        two = picture(2),
    );
    run(&mut interp, &mut host, &script);
    // A backend that hasn't asked gets them all as data: addresses.
    let before = view(&interp);
    assert!(!before.contains("picture:"));
    interp.set_pictures_apart(100);
    let first = view(&interp);
    // Equal data is one picture; a button's icon, and a part in a group.
    let given = r#""pictures":{"picture:1":"image/png","picture:2":"image/png"}"#;
    assert!(first.contains(given));
    assert!(first.contains(r#""icon":"picture:2""#));
    assert!(first.contains("\"src\":\"data:image/png;base64,iVBORw0KGgo"));
    assert!(first.contains("\"src\":\"data:image/svg+xml;base64,"));
    let bytes = interp.picture_apart(1).unwrap();
    assert_eq!((bytes.as_bytes().len(), bytes.as_bytes()[8]), (109, 1));
    assert!(interp.picture_apart(3).is_none());
    // Unchanged pictures keep their numbers; a changed one gets a new one,
    // and the engine lets go of what the view no longer has.
    assert_eq!(view(&interp), first);
    let script = format!("set the text of image \"Other\" to {}", picture(3));
    run(&mut interp, &mut host, &script);
    let next = view(&interp);
    let given = r#""pictures":{"picture:1":"image/png","picture:3":"image/png"}"#;
    assert!(next.contains(given));
    assert!(interp.picture_apart(2).is_none());
    // Scripts read the bytes, and pictures are copied out whole (CPY-10).
    let script = r#"
put the number of bytes in the text of image "A"
put the properties of image "A" into tAll
combine tAll using return and tab
put "picture:" is in tAll
copy group "G"
"#;
    host.out.clear();
    run(&mut interp, &mut host, script);
    assert_eq!(host.out, vec!["109", "false"]);
    let svg = host.copied_text.pop().unwrap_or_default();
    assert!(svg.contains("href=\"data:image/png;base64,"), "{svg}");
}

#[test]
fn binary_data_is_saved_and_opened_unchanged() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            &format!(
                "create image \"Dot\"\nset the text of image \"Dot\" to base64Decode(\"{PNG_1X1}\")\nset the blob of this card to base64Decode(\"AP8H\")\nsave this stack as \"pic.xtstack.html\""
            ),
            &mut host,
        )
        .unwrap();
    let stack = &host.files["pic.xtstack.html"];
    let card = stack.children.iter().find(|c| c.kind == "card").unwrap();
    assert!(card.props.iter().any(|(k, v)| k == "blob" && v.is_data()));
    // Opening the saved tree in a new engine gives back the same bytes.
    let saved = host.files.clone();
    let mut other = Interpreter::new();
    let mut host2 = Capture {
        files: saved,
        ..Capture::default()
    };
    other
        .run_source(
            "open stack \"pic.xtstack.html\"\nput base64Encode(the blob of this card)\nput the number of bytes in the text of image \"Dot\"",
            &mut host2,
        )
        .unwrap();
    assert_eq!(host2.out, vec!["AP8H", "70"]);
}

// ----- SVG pictures (DRW-1, DRW-2) --------------------------------------------

#[test]
fn an_image_takes_svg_as_livecode_scripts_write_it() {
    // DRW-1: text becomes UTF-8 data, with the namespace browsers need.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let script = r#"
create image "Dot"
put "<svg viewBox='0 0 9 9'><title>é</title></svg>" into tSVG
set the text of image "Dot" to drawingSvgCompile(tSVG)
put the svgXML of image "Dot"
put drawingSvgCompile(drawingSvgCompile(tSVG)) is drawingSvgCompile(tSVG)
"#;
    interp.run_source(script, &mut host).unwrap();
    assert_eq!(
        host.out,
        vec![
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox='0 0 9 9'><title>é</title></svg>",
            "true"
        ]
    );
    let view = interp.view().unwrap();
    let text = crate::json::to_json(&view, crate::json::Layout::Minified, None);
    assert!(
        text.contains("\"src\":\"data:image/svg+xml;base64,"),
        "{text}"
    );
    let err = run_err("put drawingSvgCompile(\"<p>No</p>\")");
    assert!(err.message.contains("not SVG"), "{}", err.message);
}

#[test]
fn an_image_has_svg_and_its_pixels() {
    // DRW-3, DRW-4
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let script = r#"
create image "Dot"
set the rect of image "Dot" to "0,0,20,10"
set the svgXML of image "Dot" to "<svg viewBox='0 0 9 9'/>"
put the svgXML of image "Dot"
put the text of image "Dot" is empty
"#;
    interp.run_source(script, &mut host).unwrap();
    assert_eq!(host.out, vec!["<svg viewBox='0 0 9 9'/>", "true"]);

    // What the backend is asked to draw.
    let asked = |interp: &Interpreter| {
        let view = interp.view().unwrap();
        crate::json::to_json(&view, crate::json::Layout::Minified, None).contains("\"draw\":")
    };
    assert!(asked(&interp));
    let image = "image id 3 of stack id 1";
    let src = {
        let svg = Value::from("<svg viewBox='0 0 9 9'/>");
        let data = crate::svg::compile(&svg).unwrap();
        let coded: String = crate::base64::encode(&data.bytes());
        format!("data:image/svg+xml;base64,{}", coded.replace('\n', ""))
    };
    // Pixels of another size, or of another picture, are out of date.
    let png = || b"\x89PNG\r\n\x1a\n".to_vec();
    interp.set_pixels(image, &src, (30.0, 10.0), png()).unwrap();
    interp
        .set_pixels(image, "other", (20.0, 10.0), png())
        .unwrap();
    assert!(asked(&interp));
    interp.set_pixels(image, &src, (20.0, 10.0), png()).unwrap();
    assert!(!asked(&interp));

    host.out.clear();
    let script = r#"
put the number of bytes in the text of image "Dot"
set the loc of image "Dot" to 50,50
put the text of image "Dot" is empty
get the properties of image "Dot"
set the properties of image "Dot" to it
put the svgXML of image "Dot" is empty
set the width of image "Dot" to 40
put the text of image "Dot" is empty
"#;
    interp.run_source(script, &mut host).unwrap();
    assert_eq!(host.out, vec!["8", "false", "false", "true"]);
    assert!(asked(&interp), "a new size is drawn again");

    // An image has one picture.
    host.out.clear();
    let script = format!(
        "set the text of image \"Dot\" to base64Decode(\"{PNG_1X1}\")\nput the svgXML of image \"Dot\" is empty"
    );
    interp.run_source(&script, &mut host).unwrap();
    assert_eq!(host.out, vec!["true"]);
    let err = run_err("create image \"I\"\nset the svgXML of image \"I\" to \"hello\"");
    assert!(err.message.contains("must be SVG"), "{}", err.message);
}

#[test]
fn svg_is_known_after_a_long_header() {
    // BIN-9: what drawing programs write before the picture.
    let header = format!(
        "\u{feff}<?xml version=\"1.0\"?>\n<!-- {} <svg> -->\n<!DOCTYPE svg [\n<!ENTITY a \"b\">\n]>\n",
        "made by a drawing program ".repeat(40)
    );
    let kind = |text: &str| crate::base64::image_type(text.as_bytes());
    assert_eq!(kind(&format!("{header}<svg/>")), Some("image/svg+xml"));
    assert_eq!(kind(&format!("{header}<html><svg/></html>")), None);
    for other in [
        "",
        "<",
        "<svg",
        "<!-- <svg>",
        "<!DOCTYPE [",
        "<svgs>",
        "plain",
    ] {
        assert_eq!(kind(other), None, "{other}");
    }
}

// ----- binaryEncode and binaryDecode (BIN-10, BIN-11) -------------------------

#[test]
fn binary_encode_builds_records() {
    let script = r#"
put binaryEncode("A4Mn", "RIFF", 1024, -2) into tData
put the number of bytes in tData
put byte 1 to 4 of tData
put byteToNum(byte 7 of tData) && byteToNum(byte 9 of tData) && byteToNum(byte 10 of tData)
put byteToNum(binaryEncode("B*", "01111111"))
"#;
    assert_eq!(run(script), vec!["10", "RIFF", "4 255 254", "127"]);
}

#[test]
fn binary_decode_fills_variables_and_counts_them() {
    let script = r#"
put binaryEncode("a4MnC", "WAVE", 70000, -5, 200) into tData
put binaryDecode("a4MnC", tData, tKind, tSize, tShift, tByte)
put tKind && tSize && tShift && tByte
put binaryDecode("x4m2", tData, tSkip, tHigh, tLow) && tHigh && tLow
put binaryDecode("NN", numToByte(1), tA, tB)
"#;
    // 70000 is 0x00011170: as two big-endian 16-bit halves, 1 and 4464.
    assert_eq!(run(script), vec!["4", "WAVE 70000 -5 200", "2 1 4464", "0"]);
}

#[test]
fn binary_decode_puts_all_the_hex_digits_in_one_variable() {
    // BIN-11: observed in OXT-Beyond 9.7.1, 2026-12-25.
    let out = run(r#"
put numToByte(18) & numToByte(52) & numToByte(171) into d
put binaryDecode("H*", d, a) && a
put binaryDecode("h*", byte 1 to 2 of d, a) && a
put binaryDecode("H4H2", d, a, b) && a && b
put binaryDecode("H", byte 3 of d, a) && a
put binaryDecode("H3C", byte 1 to 2 of d & numToByte(7), a, b) && a && b
put "a" into a
put binaryDecode("H8", numToByte(18), a) && a
"#);
    assert_eq!(
        out,
        ["1 1234ab", "1 2143", "2 1234 ab", "1 a", "2 123 7", "0 a"]
    );
}

#[test]
fn binary_decode_needs_variable_names() {
    let err = run_err("put binaryDecode(\"n\", \"ab\", 3)");
    assert!(err.message.contains("variable names"), "{}", err.message);
    let err = run_err("put binaryEncode(\"n\")");
    assert!(err.message.contains("another value"), "{}", err.message);
}

// ----- players and browsers (PRT-11) ------------------------------------------

#[test]
fn a_very_long_chain_of_operators_compiles() {
    // CMP-1: a widget's base64 in a real stack was an 850-line chain of
    // `&`; compiling it must not run out of stack.
    let mut src = String::from("put \"x\"");
    for _ in 0..5000 {
        src.push_str(" & \"x\"");
    }
    src.push_str(" into t\nput the length of t");
    assert_eq!(run(&src), vec!["5001"]);
}

#[test]
fn split_as_set() {
    // ARR-12
    let src = "put \"red,green,red\" into t
split t by comma as set
put the keys of t
put t[\"green\"]";
    assert_eq!(run(src), vec!["red\ngreen", "true"]);
}

#[test]
fn empty_counts_as_zero_in_arithmetic() {
    // OPR-7, as in OpenXTalk: empty is 0 to the arithmetic operators and
    // to unary minus, and a development host hears of each use. `is`
    // still tells empty from 0, and `<` and `>` compare it as text.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "put empty + 1
put item 3 of empty - 5
put 4 * empty && empty div 2 && -empty
put empty into t
add 1 to t
put t
put (0 is empty) && (5 > empty)",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["1", "-5", "0 0 0", "1", "false true"]);
    let empties = host
        .warnings
        .iter()
        .filter(|w| w.contains("Empty is used as a number"))
        .count();
    assert_eq!(empties, 6, "{:?}", host.warnings);
}

#[test]
fn a_variable_never_set_counts_as_zero_in_the_arithmetic_commands() {
    // OPR-7: a script's `add 6 to tRead` with nothing before it.
    let src = "add 6 to a
subtract 2 from b
multiply c by 3
divide d by 4
add 1 to e[\"x\"]
add 1 to item 2 of f
put a && b && c && d && e[\"x\"] && f
put never";
    assert_eq!(run(src), ["6 -2 0 0 1 ,1", "never"]);
}

#[test]
fn a_name_is_a_variable_from_the_line_that_sets_it() {
    // VAL-20, observed in OXT-Beyond 9.7.1 (2026-12-19): after a line that
    // would set it, a variable never set is empty; before, it is its name.
    let src = "on mouseUp
  put soon
  if false then put 1 into late
  put \"[\" & late & \"]\" && (late is empty)
  if late is empty then put 2 into late
  put late
  put 1 into soon
  put soon
end mouseUp
mouseUp";
    assert_eq!(run(src), ["soon", "[] true", "2", "1"]);
}

#[test]
fn text_that_is_not_a_number_is_still_an_error_in_arithmetic() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let err = interp.run_source("put \"abc\" + 1", &mut host).unwrap_err();
    assert!(err.message.contains("Expected a number"), "{}", err.message);
}

// ----- sequences and dictionaries (ARR-14 to ARR-16) -------------------------
// As OXT-Beyond 9.7.1 marks arrays (observed 2026-12-11, 15 cases), and as
// its dictionary describes the literals, which its engine doesn't take yet.

#[test]
fn literals_are_marked_and_marks_follow_the_keys() {
    // ARR-15: `[...]` is a sequence, `{...}` a dictionary even keyed 1 to n;
    // adding the next number keeps a sequence, any other key ends it.
    let src = "put [\"a\", \"b\"] into tList
put {\"1\": \"a\", \"2\": \"b\"} into tDict
put (tList is strictly a sequence) && (tDict is strictly a dictionary) && (tDict is a sequence)
put \"c\" into tList[3]
put (tList is strictly a sequence) && tList[3]
put \"x\" into tList[\"k\"]
put (tList is strictly a sequence) && (tList is strictly a dictionary)
put ([] is strictly a sequence) && ({} is strictly a dictionary) && ([] is a dictionary)";
    assert_eq!(
        run(src),
        vec!["true true true", "true c", "false true", "true true true"]
    );
}

#[test]
fn as_marks_and_unmarks_arrays() {
    // ARR-15.
    let src = "put \"a\" into t[1]
put \"b\" into t[2]
put (t is strictly a sequence) && (t as a dictionary is strictly a dictionary)
put (t as a dictionary as an array) is strictly a sequence
put (empty as a sequence is strictly a sequence) && (empty as a dictionary is strictly a dictionary)
put 1 into tText[\"name\"]
try
  put tText as a sequence into x
catch e
  put \"not a sequence\"
end try
put t is t as a dictionary";
    assert_eq!(
        run(src),
        vec!["true true", "true", "true true", "not a sequence", "true"]
    );
}

#[test]
fn is_a_sequence_asks_about_the_keys() {
    // ARR-16: `is a` looks at the keys; the mark counts only when empty.
    let src = "put \"a\" into t[0]
put \"b\" into t[1]
put (t is a sequence) && (t is a numeric sequence) && (t is a dictionary)
put ({\"1\": 1} is a sequence) && (\"text\" is a sequence) && (empty is a dictionary)
put ([] is a sequence) && ([] is a numeric sequence) && ({} is a sequence)";
    assert_eq!(
        run(src),
        vec!["false true true", "true false false", "true true false"]
    );
}

#[test]
fn keys_keep_the_order_they_were_added() {
    // ARR-14, through `the keys`, `repeat for each`, `combine` and JSON.
    let src = "put 1 into t[\"zebra\"]
put 2 into t[\"Apple\"]
put 3 into t[\"10\"]
put 4 into t[\"2\"]
put the keys of t
repeat for each element e in t
  put e after tAll
end repeat
put tAll
put ArrayToJSON(t)";
    assert_eq!(
        run(src),
        vec![
            "zebra\nApple\n10\n2",
            "1234",
            r#"{"zebra":1,"Apple":2,"10":3,"2":4}"#
        ]
    );
}

#[test]
fn json_keeps_lists_and_objects_apart() {
    // ARR-15: a JSON object keyed 1 to n stays an object, an empty list
    // stays a list, and a list built out of order is written by number.
    let src = "put \"{~1~:~a~,~2~:~b~}\" into j
replace \"~\" with quote in j
put JSONToArray(j) into o
put ArrayToJSON(o)
put \"{~l~:[],~o~:{}}\" into j
replace \"~\" with quote in j
put ArrayToJSON(JSONToArray(j))
put \"second\" into r[2]
put \"first\" into r[1]
put ArrayToJSON(r)
put o is strictly a dictionary";
    assert_eq!(
        run(src),
        vec![
            r#"{"1":"a","2":"b"}"#,
            r#"{"l":[],"o":{}}"#,
            r#"["first","second"]"#,
            "true"
        ]
    );
}

// ----- element by position, and `list` (ARR-17) ------------------------------
// As xTalk Builder writes them, with the chunks' rules for positions.

#[test]
fn element_reads_by_position() {
    // ARR-17: negative positions count from the end; one not there is
    // empty; a range is a list.
    let src = "put [\"a\", \"b\", \"c\", \"d\"] into tList
put element 2 of tList && element -1 of tList
put the first element of tList && the last element of tList
put \"[\" & element 9 of tList & element 1 of \"text\" & \"]\"
put elements 2 to 3 of tList into tPart
put (tPart is a list) && element 1 of tPart && the number of elements in tPart
put element 2 of {\"x\": 1, \"y\": 2}
put \"second\" into r[2]
put \"first\" into r[1]
put element 1 of r";
    assert_eq!(run(src), vec!["b d", "a d", "[]", "true b 2", "2", "first"]);
}

#[test]
fn put_into_before_and_after_an_element() {
    // ARR-17: a position past the end is reached with empty elements.
    let src = "put [\"a\", \"b\", \"c\"] into tList
put \"B\" into element 2 of tList
put \"x\" before element 1 of tList
put \"z\" after element -1 of tList
put \"e\" into element 8 of tList
combine tList with comma
put tList
put \"first\" into element 1 of tNew
put (tNew is strictly a list) && tNew[1]
put 3 into element 1 of tCount
add 1 to element 1 of tCount
put element 1 of tCount
put \"p\" after element -1 of tAppend
put \"q\" after element -1 of tAppend
put the number of elements of tAppend && element 2 of tAppend
put [] into tGrid[\"row\"]
put \"cell\" into element 1 of tGrid[\"row\"]
put tGrid[\"row\"][1]";
    assert_eq!(
        run(src),
        vec!["x,a,B,c,z,,,e", "true first", "4", "2 q", "cell"]
    );
}

#[test]
fn delete_element_renumbers_a_list() {
    // ARR-17.
    let src = "put [\"a\", \"b\", \"c\", \"d\"] into tList
delete element 1 of tList
put tList[1] && tList[3] && the number of elements of tList
delete elements -2 to -1 of tList
put tList[1] && the number of elements of tList
delete element 5 of tList
put the number of elements of tList
put {\"x\": 1, \"y\": 2} into tDict
delete element 1 of tDict
put the keys of tDict";
    assert_eq!(run(src), vec!["b d 3", "b 1", "1", "y"]);
}

#[test]
fn element_of_text_or_between_keys_is_an_error() {
    // ARR-17: text has items and lines, not elements, and a dictionary has
    // no number for an element put between two others. Neither change
    // loses the variable's value.
    let src = "put \"abc\" into t
try
  put \"x\" into element 1 of t
catch e
  put \"text: \" & t
end try
put {\"x\": 1} into d
try
  put 0 before element 1 of d
catch e
  put \"dict: \" & d[\"x\"]
end try";
    assert_eq!(run(src), vec!["text: abc", "dict: 1"]);
}

#[test]
fn list_is_another_name_for_sequence() {
    // ARR-17: `list`, as SenseTalk and xTalk Builder call one.
    let src = "put ([1, 2] is a list) && ([1, 2] is strictly a list) && ({\"a\": 1} is a list)
put (empty as a list) is strictly a sequence
put \"a\" into t[1]
put (t as a list) is strictly a list";
    assert_eq!(run(src), vec!["true true false", "true", "true"]);
}

#[test]
fn element_is_still_a_variable_name() {
    // ARR-17: with no `of` after it, `element` is a word like any other.
    let src = "put 5 into element
put element + 1
repeat for each element e in [\"p\", \"q\"]
  put e
end repeat";
    assert_eq!(run(src), vec!["6", "p", "q"]);
}

// ----- HyperCard 1.0's other math functions (NUM-10 to NUM-13) ---------------

#[test]
fn hypercards_money_and_list_functions_work() {
    let script = r##"
put "1,2,6" into tScores
put max(tScores) -- NUM-13: one comma list
put min("5,,3", 4)
put average(tScores) -- NUM-10
put avg(2, 4)
put annuity(0.1, 10) -- NUM-11
put annuity(0, 10)
put compound(0.1, 10)
put exp1(0.001) -- NUM-12
put ln1(0.001)
"##;
    assert_eq!(
        run(script),
        vec![
            "6",
            "3",
            "3",
            "3",
            "6.1445671057",
            "10",
            "2.5937424601",
            "0.0010005002",
            "0.0009995003"
        ]
    );
}

#[test]
fn list_functions_need_a_number_and_ln1_needs_more_than_minus_one() {
    assert!(run_err("put average(\"\")")
        .to_string()
        .contains("at least one number"));
    assert!(run_err("put ln1(-1)").to_string().contains("above -1"));
}

// ----- inputs that once stopped the engine (audit C-1, C-2) -------------------

#[test]
fn json_with_a_backslash_before_a_wide_character_is_an_error() {
    // C-1: once a panic, which stopped the browser engine.
    // The JSON text is ["a\é"]: a backslash, then a two-byte character.
    let err = run_err(r#"put jsonToArray("[" & quote & "a\é" & quote & "]") into x"#).to_string();
    assert!(err.contains("unknown escape"), "{err}");
}

// Not on the WASI test target: it has no threads, and its debug build's
// stack is far smaller than the release build the browser runs, where the
// limit was measured (see the comment below).
#[cfg(not(target_family = "wasm"))]
#[test]
fn deep_nesting_is_an_error_and_the_deepest_allowed_still_runs() {
    // C-2, LIM-1: the deepest nesting allowed runs (inside a handler and a block,
    // which count too), and one more is an error instead of a stack overflow.
    // Debug builds use far bigger stack frames than the release build the
    // browser runs (where 63 levels were measured to fit in its 1 MB stack,
    // 2026-12-16), so this runs on a thread with room for them.
    std::thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(deep_nesting_checks)
        .expect("a test thread")
        .join()
        .expect("the nesting checks");
}

#[cfg(not(target_family = "wasm"))]
fn deep_nesting_checks() {
    let deep = |n: usize| format!("{}1{}", "(".repeat(n), ")".repeat(n));
    let ok = format!(
        "on test\n  if true then\n    put {}\n  end if\nend test\ntest",
        deep(60)
    );
    assert_eq!(run(&ok), vec!["1"]);
    let err = run_err(&format!("put {}", deep(200))).to_string();
    assert!(err.contains("nested too deeply"), "{err}");
    let err = run_err(&format!("put {}true", "not ".repeat(500))).to_string();
    assert!(err.contains("nested too deeply"), "{err}");
    let mut blocks = String::new();
    for _ in 0..100 {
        blocks.push_str("if true then\n");
    }
    for _ in 0..100 {
        blocks.push_str("end if\n");
    }
    let err = run_err(&blocks).to_string();
    assert!(err.contains("nested too deeply"), "{err}");
}

// ARR-18: a chunk of an element by position is a target, for put (into,
// before, after) and delete, chunks of chunks too, in a list or in an
// element of an array.
#[test]
fn arr_18_chunks_of_elements_are_targets() {
    let script = r#"put "alpha" into tList[1]
put "beta" into tList[2]
put "gamma" into tList[3]
put "X" into char 2 of element 3 of tList
put tList[3]
put "!" after word 1 of element 2 of tList
put tList[2]
put "<" before element 2 of tList
delete char 1 of element 1 of tList
put tList[1]
put "a,b" into tA["k"][1]
put "c" into item 2 of element 1 of tA["k"]
put tA["k"][1]
put "Z" into char 1 of char 2 to 3 of element -1 of tList
put tList[2] && tList[4] && the number of elements in tList"#;
    assert_eq!(run(script), ["gXmma", "beta!", "lpha", "a,c", "< gZmma 4"]);
}

// ARR-19: SenseTalk's `property list` and `propertyList` name a
// dictionary in `is a`, `is strictly a`, and `as a`; a bare `property` is
// left for a part's property declarations (5.10).
#[test]
fn arr_19_property_list_is_a_dictionary() {
    let script = r#"put "a" into tD["x"]
put (tD is a property list) && (tD is a propertyList) && (tD is not a property list)
put (tD as a property list) is strictly a property list
put ([1,2] as a propertyList) is strictly a dictionary"#;
    assert_eq!(run(script), ["true true false", "true", "true"]);
}

#[test]
fn dat_14_the_use_system_date() {
    let mut interp = Interpreter::new();
    let mut host = German::default();
    let script = r#"on other
  put the useSystemDate && the date
end other
put the useSystemDate && the date
set the useSystemDate to true
put the useSystemDate && the date && "/" && the long time
put the english date && "/" && the long date
other
set the useSystemDate to false
put the date"#;
    interp.run_source(script, &mut host).unwrap();
    let wanted = [
        "false 11/29/26",
        "true 29.11.26 / 15:05:12",
        "11/29/26 / Sunday, November 29, 2026",
        "false 11/29/26",
        "11/29/26",
    ];
    assert_eq!(host.0.out, wanted);
}

#[test]
fn dat_9_a_system_date_by_the_hosts_patterns() {
    use crate::datetime::{by_pattern, SystemForm};
    let german = |name: &str| {
        Some(match name {
            "date.short" => "%d.%m.%y",
            "date.abbr" => "%a, %#d. %b %Y",
            "date.long" => "%A, %#d. %B %Y",
            "time.short" => "%H:%M",
            "time.long" => "%#I:%M:%S %p",
            "date.months.abbr" => "Jan.\nFeb.\nMärz",
            "date.months.long" => "Januar\nFebruar\nMärz",
            "date.days.abbr" => "So\nMo\nDi\nMi\nDo\nFr\nSa",
            "date.days.long" => "Sonntag\nMontag\nDienstag\nMittwoch\nDonnerstag\nFreitag\nSamstag",
            "time.halves" => "AM\nPM",
            _ => return None,
        })
    };
    // Tuesday, March 2, 2027, 23:04:05 UTC, in a zone an hour ahead.
    let shown = |form| by_pattern(1_804_028_645, 3600, form, german).unwrap();
    assert_eq!(shown(SystemForm::ShortDate), "03.03.27");
    assert_eq!(shown(SystemForm::AbbrevDate), "Mi, 3. März 2027");
    assert_eq!(shown(SystemForm::LongDate), "Mittwoch, 3. März 2027");
    assert_eq!(shown(SystemForm::ShortTime), "00:04");
    assert_eq!(shown(SystemForm::LongTime), "12:04:05 AM");
    assert_eq!(by_pattern(0, 0, SystemForm::ShortDate, |_| None), None);
}

#[test]
fn val_21_the_convert_octals() {
    // As OXT-Beyond 9.7.1 gave them, 2027-01-01, text made by the script.
    let out = run(r#"on other pNumber
  put pNumber + 0
end other
put "0" & "17" into tNumber
put "0" & "19" into tNine
put tNumber + 0 && the convertOctals
set the convertOctals to true
put tNumber + 0 && tNumber * 2 && (tNumber = 15) && (tNumber > 16) && max(tNumber, 3) && tNine + 0 && round(tNumber) && abs(tNumber)
add tNumber to tTotal
put tTotal && -tNumber && "-017" + 0 && "017.5" + 0 && "0" + 1 && "08" + 0
put tNumber && tNumber & "1"
other tNumber
set the convertOctals to false
put tNumber + 0"#);
    let wanted = [
        "17 false",
        "15 30 true false 15 17 15 15",
        "15 -15 -15 17.5 1 8",
        "017 0171",
        "17",
        "17",
    ];
    assert_eq!(out, wanted);
}

#[test]
fn hnd_33_the_recursion_limit() {
    let out = run(r#"on deeper pCount
  global gDeepest
  put pCount into gDeepest
  deeper pCount + 1
end deeper
function sumTo n
  if n is 0 then return 0
  return n + sumTo(n - 1)
end sumTo
global gDeepest
put the recursionLimit
set the recursionLimit to 40000
try
  deeper 1
catch e
  put (gDeepest < 120) && (e contains "calling itself forever")
end try
set the recursionLimit to 4000000
put sumTo(5000)
set the recursionLimit to 99000000
try
  deeper 1
catch e
  put gDeepest > 9000
end try
try
  set the recursionLimit to "lots"
catch e
  put "no"
end try"#);
    assert_eq!(out, ["400000", "true true", "12502500", "true", "no"]);
}

// As OXT-Beyond does (run 2027-01-01).
#[test]
fn txt_10_a_sorted_list_keeps_its_last_return() {
    let out = run(
        "repeat for each word w in \"b/a/ b/a// /b/a b/a b//a/ / b/\"
  put w into v
  replace \"/\" with return in v
  put v into d
  sort lines of v
  sort lines of d descending by char 1 of each
  replace return with \"/\" in v
  replace return with \"/\" in d
  put v && d
end repeat
repeat for each word w in \"b,a, b,a,, ,b,a b, , b,,\"
  sort items of w
  put w
end repeat",
    );
    assert_eq!(
        out,
        [
            "a/b/ b/a/",
            "/a/b/ b/a//",
            "/a/b b/a/",
            "a/b b/a",
            "/a/b/ b/a//",
            "/ /",
            "b/ b/",
            ",a,b",
            ",,a,b",
            ",a,b",
            ",b",
            ",",
            ",,b",
        ]
    );
}

// The page reads what it draws as JSON, and JavaScript writes the number
// 0.40 as 0.4, so a field showed a price without its last digit (found with
// the Tour's Data grids card, 2027-01-01).
#[test]
fn bkd_11_text_javascript_would_change_as_a_number_goes_as_a_string() {
    use crate::json::{to_json, Layout};
    let page = |text: &str| to_json(&Value::from(text.to_string()), Layout::Page, None);
    for kept in [
        "0",
        "-7",
        "0.4",
        "-1.25",
        "123456789012345",
        "true",
        "1234567.5",
    ] {
        assert_eq!(page(kept), kept);
    }
    for changed in [
        "0.40",
        "3.00",
        "-0",
        "0.0",
        "1e3",
        "0.0000001",
        "12345678901234567890",
        "1e400",
        "0.12345678901234567890",
    ] {
        assert_eq!(page(changed), format!("\"{changed}\""));
    }
    // A script's own JSON keeps the number as it was written (JSN-2).
    assert_eq!(
        to_json(&Value::from("0.40".to_string()), Layout::Minified, None),
        "0.40"
    );
}
