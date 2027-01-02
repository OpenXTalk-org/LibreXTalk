//! Tests of objects, references, properties, and messages.

use super::*;

const LAYERS: &str = "create background
create field \"CardF\"
create button \"CardB\"
create field \"BgF\" in this background
create button \"BgB\" in this background
";

// ----- delete ----------------------------------------------------------------

#[test]
fn delete_of_a_variable_needs_an_object_in_it() {
    // OBJ-23: `delete x` deletes the object x refers to.
    assert!(run_err("put 1 into x\ndelete x")
        .message
        .contains("Expected an object"));
}

// ----- the object model ------------------------------------------------------

#[test]
fn a_new_engine_has_one_stack_with_one_card() {
    assert_eq!(run("put the number of stacks"), vec!["1"]);
    assert_eq!(run("put the number of cards"), vec!["1"]);
    assert_eq!(run("put the number of backgrounds"), vec!["0"]);
    assert_eq!(run("put the short name of this stack"), vec!["Untitled"]);
    assert_eq!(run("put the number of this card"), vec!["1"]);
}

#[test]
fn the_object_tree_can_be_listed() {
    let interp = Interpreter::new();
    let listing = interp.describe_objects();
    assert!(listing.contains("stack id 1 \"Untitled\" *"));
    assert!(listing.contains("card id 2 \"\" *"));
}

#[test]
fn creating_and_reading_controls() {
    assert_eq!(
        run("create button \"OK\"\nput it"),
        vec!["button id 3 of card id 2 of stack \"Untitled\""]
    );
    let script = "create button \"OK\"\nput the short name of button 1\nput the number of buttons";
    assert_eq!(run(script), vec!["OK", "1"]);
    assert_eq!(
        run("create button \"OK\"\nput the short name of button id 3"),
        vec!["OK"]
    );
}

#[test]
fn objects_by_number_name_and_position() {
    let script = r#"
create button "A"
create button "B"
put the short name of button 2
put the short name of button "A"
put the short name of the first button
put the short name of last button
"#;
    assert_eq!(run(script), vec!["B", "A", "A", "B"]);
}

#[test]
fn a_field_is_a_container() {
    let script = r#"
create field "msg"
put "hello world" into field "msg"
put field "msg"
put word 2 of field "msg"
put the text of field 1
put "big" before field "msg"
put field "msg"
put "X" into word 2 of field "msg"
put field 1
"#;
    assert_eq!(
        run(script),
        vec![
            "hello world",
            "world",
            "hello world",
            "bighello world",
            "bighello X"
        ]
    );
}

#[test]
fn arithmetic_and_delete_work_on_fields() {
    let script =
        "create field \"n\"\nput 5 into field \"n\"\nadd 2 to field \"n\"\nput field \"n\"";
    assert_eq!(run(script), vec!["7"]);
    let script = "create field \"f\"\nput \"a b c\" into field \"f\"\ndelete word 2 of field \"f\"\nput field \"f\"";
    assert_eq!(run(script), vec!["a c"]);
}

#[test]
fn only_fields_and_buttons_hold_text() {
    let err = run_err("create graphic \"G\"\nput \"x\" into graphic 1");
    assert!(err.message.contains("only put text into a field"));
}

#[test]
fn rectangles() {
    let script = r#"
create button "B"
set the rect of button 1 to "10,20,110,50"
put the width of button 1
put the height of button 1
put the left of button 1
set the left of button 1 to 50
put the rect of button 1
set the width of button 1 to 40
put the rect of button 1
set the loc of button 1 to "100,100"
put the rect of button 1
"#;
    assert_eq!(
        run(script),
        vec![
            "100",
            "30",
            "10",
            "50,20,150,50",
            "50,20,90,50",
            "80,85,120,115"
        ]
    );
}

#[test]
fn show_hide_and_boolean_properties() {
    let script = "create button \"B\"\nput the visible of button 1\nhide button 1\nput the visible of button 1\nshow button 1\nput the visible of button 1";
    assert_eq!(run(script), vec!["true", "false", "true"]);
    let err = run_err("create button \"B\"\nset the visible of button 1 to maybe");
    assert!(err.message.contains("true or false"));
}

#[test]
fn custom_properties() {
    let script = "create button \"B\"\nput the colour of button 1 & \"|\"\nset the colour of button 1 to red\nput the colour of button 1";
    assert_eq!(run(script), vec!["|", "red"]);
}

#[test]
fn some_properties_are_read_only() {
    assert!(run_err("set the id of this card to 5")
        .message
        .contains("can't be changed"));
    assert_eq!(
        run("create button \"B\"\nput the id of button 1 > 0"),
        vec!["true"]
    );
    assert_eq!(
        run("create button \"B\"\nput the number of button 1"),
        vec!["1"]
    );
}

#[test]
fn objects_inside_other_objects() {
    let script = r#"
create card
create button "Two"
go to card 1
put the short name of button 1 of card 2
put the number of buttons of card 2
put the number of buttons
"#;
    assert_eq!(run(script), vec!["Two", "1", "0"]);
}

#[test]
fn an_object_reference_can_be_kept_in_a_variable() {
    let script =
        "create button \"A\"\nput it into r\nset the name of r to \"Z\"\nput the short name of button 1";
    assert_eq!(run(script), vec!["Z"]);
}

#[test]
fn moving_between_cards() {
    let script = r#"
create card
put the number of cards
put the number of this card
go to card 1
put the number of this card
go next
put the number of this card
go previous
put the number of this card
go last
put the number of this card
go first
put the number of this card
"#;
    assert_eq!(run(script), vec!["2", "2", "1", "2", "1", "2", "1"]);
}

#[test]
fn go_invisible_and_inv_go_as_usual() {
    // GO-2: `go invisible`, `go inv` (MetaCard's IDE) and `go visible` are
    // accepted, and for now go to the card as a plain `go` does.
    let script = r#"
create card
go invisible to card 1
put the number of this card
go inv card 2
put the number of this card
go visible to card 1
put the number of this card
"#;
    assert_eq!(run(script), vec!["1", "2", "1"]);
}

#[test]
fn going_to_a_card_sends_close_and_open_messages() {
    let script = r#"
create card
set the script of card 1 to "on closeCard; put leaving; end closeCard"
set the script of card 2 to "on openCard; put arriving; end openCard"
go to card 1
go to card 2
"#;
    assert_eq!(run(script), vec!["leaving", "arriving"]);
}

#[test]
fn several_stacks() {
    let script = r#"
create stack "Second"
put the short name of this stack
put the number of stacks
go to stack "Untitled"
put the short name of this stack
put the number of this card
"#;
    assert_eq!(run(script), vec!["Second", "2", "Untitled", "1"]);
}

#[test]
fn deleting_objects() {
    let script = "create button \"A\"\ncreate button \"B\"\ndelete button 1\nput the number of buttons\nput the short name of button 1";
    assert_eq!(run(script), vec!["1", "B"]);
    assert!(run_err("delete card 1").message.contains("last card"));
    assert_eq!(
        run("create card\ndelete card 2\nput the number of this card"),
        vec!["1"]
    );
    let err =
        run_err("create button \"A\"\nput it into r\ndelete button 1\nput the short name of r");
    assert!(err.message.contains("no longer exists"));
}

#[test]
fn object_errors() {
    assert!(run_err("put the short name of button 9")
        .message
        .contains("There is no button"));
    assert!(run_err("put the short name of x")
        .message
        .contains("Expected an object"));
    assert!(run_err("create button \"A\" in card 9")
        .message
        .contains("There is no card"));
}

// ----- the generic part kind and resource objects (OBJ-13, OBJ-14) ------------

#[test]
fn part_control_and_widget_mean_any_control() {
    let script = r#"
create graphic "OK"
create field "Notes"
put the number of parts
put the number of controls
put the number of widgets
put the short name of part 2
put part 1
put "hello" into field "Notes"
put control "Notes"
"#;
    // `part 1` is a graphic, so its value is its reference; `control "Notes"`
    // is a field, so its value is its text, as for any field reference.
    assert_eq!(
        run(script),
        vec![
            "2",
            "2",
            "2",
            "Notes",
            "graphic id 3 of stack id 1",
            "hello"
        ]
    );
}

#[test]
fn a_part_reference_by_id_finds_any_control() {
    let script = r#"
create button "OK"
put the short name of part id 3
put the short name of button id 3
"#;
    assert_eq!(run(script), vec!["OK", "OK"]);
    // A button id is not a field id, but it is a part id.
    assert!(
        run_err("create button \"OK\"\nput the short name of field id 3")
            .message
            .contains("There is no field id 3")
    );
}

#[test]
fn a_plain_part_can_be_created() {
    let script = r#"
create part "Spacer"
put it
put the rect of part "Spacer"
set the width of part "Spacer" to 40
put the rect of it
"#;
    assert_eq!(
        run(script),
        vec![
            "part id 3 of card id 2 of stack \"Untitled\"",
            "0,0,100,100",
            "0,0,40,100"
        ]
    );
}

#[test]
fn clips_belong_to_the_stack() {
    let script = r#"
create audioClip "beep"
put it
create videoClip "intro"
put it
put the number of audioClips
put the number of videoClips
put the loudness of audioClip "beep"
put the owner of videoClip 1
put the number of parts
"#;
    assert_eq!(
        run(script),
        vec![
            "audioClip id 3 of stack \"Untitled\"",
            "videoClip id 4 of stack \"Untitled\"",
            "1",
            "1",
            "100",
            // SYN-7: the owner's abbreviated name, as in OpenXTalk.
            "stack \"Untitled\"",
            "0"
        ]
    );
}

#[test]
fn clips_have_no_rect_and_stay_with_their_stack() {
    let script = r#"
create audioClip "beep"
put the width of audioClip 1
create card
put the number of audioClips
delete audioClip "beep"
put the number of audioClips
"#;
    assert_eq!(run(script), vec!["", "1", "0"]);
    assert!(run_err("create audioClip \"beep\" in card 1")
        .message
        .contains("An audioClip can only be made in a stack"));
}

#[test]
fn a_clip_script_handles_a_message_and_passes_to_the_stack() {
    let script = r#"
create videoClip "intro"
set the script of videoClip 1 to "on play; put the short name of me; pass play; end play"
set the script of this stack to "on play; put stack; end play"
send play to videoClip "intro"
"#;
    assert_eq!(run(script), vec!["intro", "stack"]);
}

// ----- object scripts and messages -------------------------------------------

#[test]
fn a_button_script_handles_a_message() {
    let script = r#"
create button "OK"
set the script of button 1 to "on mouseUp; put clicked; end mouseUp"
send mouseUp to button 1
"#;
    assert_eq!(run(script), vec!["clicked"]);
    assert_eq!(
        run("create button \"OK\"\nset the script of button 1 to \"on mouseUp; put clicked; end mouseUp\"\nput the script of button 1"),
        vec!["on mouseUp; put clicked; end mouseUp"]
    );
}

#[test]
fn a_message_travels_up_the_path() {
    let script = r#"
create button "OK"
set the script of this card to "on mouseUp; put handledbycard; end mouseUp"
send mouseUp to button 1
"#;
    assert_eq!(run(script), vec!["handledbycard"]);
}

#[test]
fn pass_sends_the_message_on() {
    let script = r#"
create button "OK"
set the script of this card to "on mouseUp; put second; end mouseUp"
set the script of button 1 to "on mouseUp; put first; pass mouseUp; end mouseUp"
send mouseUp to button 1
"#;
    assert_eq!(run(script), vec!["first", "second"]);
    let script = r#"
create button "OK"
set the script of button 1 to "on mouseUp; put first; pass mouseUp; put never; end mouseUp"
send mouseUp to button 1
"#;
    assert_eq!(run(script), vec!["first"]);
}

#[test]
fn me_and_the_target() {
    let script = r#"
create button "OK"
set the script of this card to "on mouseUp; put the short name of the target; end mouseUp"
send mouseUp to button "OK"
"#;
    assert_eq!(run(script), vec!["OK"]);
    let script = r#"
create button "OK"
set the script of button 1 to "on mouseUp; put the short name of me; end mouseUp"
send mouseUp to button 1
"#;
    assert_eq!(run(script), vec!["OK"]);
    assert!(run_err("put the short name of me").message.contains("'me'"));
}

#[test]
fn engine_level_handlers_are_the_last_stop() {
    let script = "on hello\n  put hi\nend hello\ncreate button \"OK\"\nsend hello to button 1";
    assert_eq!(run(script), vec!["hi"]);
}

#[test]
fn unhandled_messages() {
    let script = "create button \"OK\"\nsend mouseUp to button 1\nput done";
    assert_eq!(run(script), vec!["done"]);
    let err = run_err("create button \"OK\"\nsend nosuchmessage to button 1");
    assert!(err.message.contains("Can't understand"));
}

#[test]
fn a_script_can_call_a_handler_further_up() {
    let script = r#"
create button "OK"
set the script of this card to "on helper; put helped; end helper"
set the script of button 1 to "on mouseUp; helper; end mouseUp"
send mouseUp to button 1
helper
"#;
    assert_eq!(run(script), vec!["helped", "helped"]);
}

#[test]
fn an_object_script_can_define_a_function() {
    let script = "set the script of this card to \"function double n; return n * 2; end double\"\nput double(4)";
    assert_eq!(run(script), vec!["8"]);
}

#[test]
fn script_errors_are_reported_when_the_script_is_set() {
    let err = run_err("set the script of this card to \"on foo; put 1\"");
    assert!(err.message.contains("script has an error"));
    let err = run_err("set the script of this card to \"put 1\"");
    assert!(err.message.contains("only contain handlers"));
}

// ----- ids are numbered per stack (OBJ-15, OBJ-16) ---------------------------

#[test]
fn each_stack_numbers_its_own_objects() {
    let script = r#"
create button "First"
put it into a
create stack "Two"
create button "Second"
put it into b
put a
put b
put the short name of a
put the short name of b
put the short name of button id 3
put the short name of button id 3 of stack "Untitled"
put the id of this stack
"#;
    assert_eq!(
        run(script),
        vec![
            "button id 3 of card id 2 of stack \"Untitled\"",
            "button id 3 of card id 2 of stack \"Two\"",
            "First",
            "Second",
            "Second",
            "First",
            "2"
        ]
    );
}

#[test]
fn a_short_reference_means_the_current_stack() {
    let script = r#"
create button "First"
create stack "Two"
create button "Second"
put the short name of "button id 3"
go stack "Untitled"
put the short name of "button id 3"
"#;
    assert_eq!(run(script), vec!["Second", "First"]);
}

#[test]
fn a_reference_to_a_deleted_stack_says_so() {
    let script = r#"
create stack "Two"
create button "B"
put it into b
delete stack "Two"
put the short name of b
"#;
    assert!(run_err(script)
        .message
        .contains("button id 3 of card id 2 of stack \"Two\" no longer exists"));
}

// ----- arrays in properties and saved stacks (PRP-3, SFH-7) -------------------

#[test]
fn a_custom_property_can_hold_an_array() {
    let script = r#"
create button "OK"
set the myData of button "OK" to {"name": "Ada", "langs": ["xTalk", "Rust"]}
put the myData of button "OK" into d
put d is an array
put d["langs"][2]
put "[" & the myData of button "OK" & "]"
put the myData of button "OK" is an array
"#;
    // In a text position an array property is empty, like any array.
    assert_eq!(run(script), vec!["true", "Rust", "[]", "true"]);
}

#[test]
fn a_built_in_property_cannot_hold_an_array() {
    for prop in ["rect", "name", "visible", "label", "width"] {
        let script = format!("create button \"OK\"\nset the {prop} of button 1 to [1, 2]");
        let err = run_err(&script);
        assert!(
            err.message.contains("can't be an array"),
            "{prop}: {}",
            err.message
        );
    }
}

#[test]
fn array_properties_travel_with_the_properties_of() {
    let script = r#"
create button "A"
create button "B"
set the prefs of button "A" to {"theme": "dark", "sizes": [10, 12]}
set the properties of button "B" to the properties of button "A"
put the prefs of button 2 into p
put p["sizes"][2]
put the JSON of the prefs of button 2
put the short name of button 2
"#;
    // The properties include the name, so button B is now named A too.
    assert_eq!(
        run(script),
        vec!["12", r#"{"theme":"dark","sizes":[10,12]}"#, "A"]
    );
}

#[test]
fn array_properties_survive_saving_and_opening() {
    let host = run_twice(
        r#"
create stack "Data"
create button "Store"
set the records of button "Store" to [{"n": 1}, {"n": 2}]
save this stack as "data.xtstack.html"
"#,
        r#"
open stack "data.xtstack.html"
put the records of button "Store" into r
put the number of elements in r
put r[2]["n"]
"#,
    );
    assert_eq!(host.out, vec!["2", "2"]);
}

#[test]
fn a_script_must_be_plain_text() {
    // Directly, and through `set the properties of`: both refuse an array
    // and leave the old script in place (PRP-4).
    for set in [
        "set the script of button 1 to [1, 2]",
        "set the properties of button 1 to {\"script\": [1, 2]}",
    ] {
        let script = format!(
            "create button \"OK\"\nset the script of button 1 to \"on mouseUp; put kept; end mouseUp\"\ntry\n  {set}\ncatch e\n  put e\nend try\nsend mouseUp to button 1"
        );
        let out = run(&script);
        assert!(
            out[0].contains("must be plain text, not an array"),
            "{set}: {}",
            out[0]
        );
        assert_eq!(out[1], "kept", "{set}");
    }
}

// ----- finding parts by name in groups and backgrounds (OBJ-17) ---------------

#[test]
fn a_named_control_is_found_inside_groups_and_the_background() {
    let script = r#"
create background
create group "Box"
create button "Inside" in group "Box"
create button "Behind" in this background
create group "Bar" in this background
create button "Deep" in group "Bar" of this background
put the short name of button "Inside"
put the short name of button "Behind"
put the short name of button "Deep"
put the short name of group "Bar"
put the number of buttons
"#;
    // Counts and numbers include them all (OBJ-34).
    assert_eq!(run(script), vec!["Inside", "Behind", "Deep", "Bar", "3"]);
}

#[test]
fn the_first_control_with_a_name_is_meant() {
    let script = r#"
create group "Box"
create button "Same" in group "Box"
set the label of button "Same" of group "Box" to "nested"
create button "Same"
set the label of the last button to "on card"
put the label of button "Same"
"#;
    assert_eq!(run(script), vec!["nested"]);
}

#[test]
fn the_hypercard_menubar_group_is_found_by_name() {
    let script = r#"
create menu "Tools"
put the short name of button "Tools" of group "Menubar"
"#;
    assert_eq!(run(script), vec!["Tools"]);
}

// ----- getProp and setProp handlers (PRP-5 to PRP-7) --------------------------

#[test]
fn keyed_property_handlers_get_the_key() {
    // PRP-11: `getProp mySet[pKey]` and LiveCode's plain `getProp mySet
    // pKey` get the key; `setProp mySet[pKey] pValue` the key, then the
    // value, and stores only that element when it passes.
    let script = r#"
create button "B"
set the script of button "B" to "setProp mySet[pKey] pValue; put pKey && pValue; if pKey is keep then pass mySet; end mySet; getProp mySet[pKey]; return got && pKey; end mySet; getProp plain pKey; return plain && pKey; end plain"
put the mySet["a"] of button "B"
set the mySet["keep"] of button "B" to 5
set the mySet["drop"] of button "B" to 6
put the plain[true] of button "B"
lock messages
put the mySet["keep"] of button "B" & "/" & the mySet["drop"] of button "B"
"#;
    assert_eq!(
        run(script),
        vec!["got a", "keep 5", "drop 6", "plain true", "5/"]
    );
}

#[test]
fn lock_messages_stops_custom_property_handlers() {
    // PRP-12: as in LiveCode and OpenXTalk; a part definition's handlers
    // for its declared properties still run.
    let script = r#"
create button "B"
set the script of button "B" to "getProp mood; return asked; end mood; setProp mood v; put no; end mood"
lock messages
set the mood of button "B" to "calm"
put the mood of button "B"
unlock messages
put the mood of button "B"
lock messages
create svgIcon "I"
set the iconPath of svgIcon "I" to "M0 0 L10 10"
put the iconPath of svgIcon "I"
"#;
    assert_eq!(run(script), vec!["calm", "asked", "M0 0 L10 10"]);
}

#[test]
fn a_getprop_handler_answers_for_a_custom_property() {
    let script = r#"
create button "B"
set the score of button "B" to 7
set the script of button "B" to "getProp doubled; return the score of me * 2; end doubled"
put the doubled of button "B"
put the score of button "B"
"#;
    assert_eq!(run(script), vec!["14", "7"]);
}

#[test]
fn a_getprop_handler_that_passes_gives_the_stored_value() {
    let script = r#"
create button "B"
set the mood of button "B" to "calm"
set the script of button "B" to "getProp mood; put asked; pass mood; end mood"
put the mood of button "B"
"#;
    assert_eq!(run(script), vec!["asked", "calm"]);
}

#[test]
fn a_setprop_handler_decides_whether_the_property_is_stored() {
    let script = r#"
create button "B"
set the script of button "B" to "setProp count pValue; if pValue < 0 then exit count; pass count; end count"
set the count of button "B" to 5
set the count of button "B" to -1
put the count of button "B"
"#;
    assert_eq!(run(script), vec!["5"]);
}

#[test]
fn a_property_handler_can_use_its_own_property_without_recursion() {
    let script = r#"
create button "B"
set the script of button "B" to "setProp label2 v; set the label2 of me to toUpper(v); end label2" & return & "getProp label2; return (the label2 of me) && done; end label2"
set the label2 of button "B" to "hi"
put the label2 of button "B"
"#;
    assert_eq!(run(script), vec!["HI done"]);
}

#[test]
fn property_handlers_follow_the_message_path() {
    // The card holds the handler; the target is the button.
    let script = r#"
create button "B"
set the script of this card to "setProp color2 v; put the short name of the target && v; pass color2; end color2"
set the color2 of button "B" to "red"
put the color2 of button "B"
"#;
    assert_eq!(run(script), vec!["B red", "red"]);
}

#[test]
fn built_in_properties_never_go_to_property_handlers() {
    let script = r#"
create button "B"
set the script of button "B" to "setProp rect v; put trapped; end rect" & return & "getProp name; return wrong; end name"
set the rect of button "B" to "1,2,3,4"
put the rect of button "B"
put the short name of button "B"
"#;
    assert_eq!(run(script), vec!["1,2,3,4", "B"]);
}

#[test]
fn getprop_and_a_function_of_the_same_name_live_side_by_side() {
    let script = r#"
create button "B"
set the script of button "B" to "function size; return f; end size" & return & "getProp size; return g; end size" & return & "on mouseUp; put size() && the size of me; end mouseUp"
send mouseUp to button "B"
"#;
    assert_eq!(run(script), vec!["f g"]);
}

#[test]
fn global_properties_from_property_handlers() {
    let script = r#"
setProp speed v
  global gSpeed
  put v * 10 into gSpeed
end speed
getProp speed
  global gSpeed
  return gSpeed
end speed
set the speed to 3
put the speed
"#;
    assert_eq!(run(script), vec!["30"]);
}

#[test]
fn setting_an_unknown_global_property_is_still_an_error() {
    let err = run_err("set the warpFactor to 9");
    assert!(err.message.contains("Can't set"), "{}", err.message);
}

// ----- property synonyms (PRP-8) ----------------------------------------------

#[test]
fn color_properties_have_their_common_synonyms() {
    let script = r#"
create button "B"
set the textColor of button "B" to "red"
put the foreColor of button "B"
set the foregroundColor of button "B" to "blue"
put the textColor of button "B"
set the backgroundColor of button "B" to "navy"
put the backColor of button "B"
set the highlightColor of button "B" to "gold"
put the hiliteColor of button "B" && the highliteColor of button "B"
set the focusColour of button "B" to "white"
set the backgroundColour of button "B" to "black"
put the focusColor of button "B" && the backColour of button "B"
"#;
    assert_eq!(
        run(script),
        vec!["red", "blue", "navy", "gold gold", "white black"]
    );
}

#[test]
fn synonyms_are_stored_under_one_name() {
    let script = r#"
create button "B"
set the textColor of button "B" to "red"
set the highlight of button "B" to true
put the keys of the properties of button "B" contains "textcolor"
put the hilite of button "B" && the hilited of button "B"
set the myColour of button "B" to 5
put the myColour of button "B" && ("[" & the myColor of button "B" & "]")
"#;
    // A custom property spelled with `colour` keeps its own name.
    assert_eq!(run(script), vec!["false", "true true", "5 []"]);
}

// ----- the forms of names and ids (NAM-1) -------------------------------------

#[test]
fn names_and_ids_come_in_short_long_and_abbreviated_forms() {
    let script = r#"
set the name of this card to "Main"
create group "G"
create button "OK" in group "G"
put the name of button "OK"
put the short name of button "OK"
put the abbreviated name of button "OK"
put the long name of button "OK"
put the id of button "OK"
put the short id of button "OK"
put the abbreviated id of button "OK"
put the long id of button "OK"
put the name of this stack
create button
-- "OK" is button 1, though it is in a group (OBJ-34).
put the name of button 2
put the short name of button 2
"#;
    assert_eq!(
        run(script),
        vec![
            "button \"OK\"",
            "OK",
            "button \"OK\"",
            "button \"OK\" of group \"G\" of card \"Main\" of stack \"Untitled\"",
            "4",
            "4",
            "button id 4",
            "button id 4 of group id 3 of card id 2 of stack \"Untitled\"",
            "stack \"Untitled\"",
            "button id 5",
            "button id 5"
        ]
    );
}

#[test]
fn the_long_id_works_as_a_reference() {
    let script = r#"
create button "B"
put the long id of button "B" into tRef
set the label of tRef to "Go"
put the label of button "B"
"#;
    assert_eq!(run(script), vec!["Go"]);
}

#[test]
fn a_saved_stack_s_long_name_uses_its_file() {
    let script = r#"
save this stack as "demo.xtstack.html"
put the long name of this card
"#;
    assert_eq!(
        run(script),
        vec!["card id 2 of stack \"demo.xtstack.html\""]
    );
}

// ----- part files (PRT-7, PRT-8) ----------------------------------------------

#[test]
fn moving_a_group_moves_its_parts_and_resizing_it_does_not() {
    // OBJ-18; locked, so that it doesn't fit the button (GRP-6)
    let src = "create group \"G\"\nset the lockLocation of group \"G\" to true\ncreate button \"B\" in group \"G\"\nset the rect of button \"B\" to \"10,10,50,30\"\nset the loc of group \"G\" to \"150,150\"\nput the rect of group \"G\"\nput the rect of button \"B\"\nset the width of group \"G\" to 300\nput the rect of button \"B\"";
    assert_eq!(
        run(src),
        vec!["100,100,200,200", "110,110,150,130", "110,110,150,130"]
    );
}

// ----- players and browsers (PRT-11) ------------------------------------------

#[test]
fn livecode_forms_bare_object_names_answer_icons_and_there_is() {
    // OBJ-19: a bare word names an object (its own name when it isn't a
    // variable, a variable's value when it is).
    let src = "create stack \"revTools\"\nput the short name of stack revTools\nput \"revTools\" into tName\nput the short name of stack tName";
    assert_eq!(run(src), vec!["revTools", "revTools"]);
    // DLG-5: answer's icon word isn't the prompt, and may be a variable.
    let mut host = Capture::default();
    Interpreter::new()
        .run_source("answer warning \"Careful\"\nput warning & \"!\"", &mut host)
        .unwrap();
    assert_eq!(host.prompts, vec!["Careful|OK"]);
    assert_eq!(host.out, vec!["warning!"]);
    assert_eq!(host.dialog_icons, ["warning none"]);
    let mut interp = Interpreter::new();
    interp
        .add_pictures(include_str!("../../../../web/pictures/metacard.tsv"))
        .unwrap();
    let mut host = Capture::default();
    let source =
        "answer error \"No\"\nask question \"Who?\"\nanswer information \"So\"\nanswer \"Plain\"";
    interp.run_source(source, &mut host).unwrap();
    assert_eq!(
        host.dialog_icons,
        [
            "error data:image/png",
            "question data:image/png",
            "information data:image/png"
        ]
    );
    // OBJ-20: there is a / there is no.
    let src = "create button \"OK\"\nput there is a button \"OK\"\nput there is no button \"OK\"\nput there is a card 9\nput there is not a field 1 of card 9";
    assert_eq!(run(src), vec!["true", "false", "false", "true"]);
}

#[test]
fn livecode_forms_from_the_collection_survey() {
    // SET-2: set without `the`; PRP-9: itemDel; SET-3: cursor hints.
    assert_eq!(
        run("set itemdel to \"/\"\nput item 2 of \"a/b\"\nset cursor to watch\nput the cursor\nset lockCursor to true\nput the lockcursor"),
        vec!["b", "watch", "true"]
    );
    assert_eq!(
        run("create button\nset loc of button 1 to 50,50\nput the loc of button 1"),
        vec!["50,50"]
    );
    // CTL-12: exit to MetaCard; CTL-13: then on the next line.
    assert_eq!(
        run("on t\n  put 1\n  exit to MetaCard\n  put 2\nend t\nt"),
        vec!["1"]
    );
    assert_eq!(run("if 1 = 1\nthen put \"yes\""), vec!["yes"]);
    // HND-14: empty arguments; comma lists in put and return.
    assert_eq!(
        run("function f a, b, c\n  return a & \"|\" & b & \"|\" & c\nend f\nput f(,,3)\nput 1,2 into x\nput x"),
        vec!["||3", "1,2"]
    );
    // grp and img; a `the` expression as an object's name.
    assert_eq!(
        run("create group \"G\"\ncreate image \"I\"\nput the short name of grp \"G\" & the short name of img 1\nput the short name of grp the short name of grp 1"),
        vec!["GI", "G"]
    );
    // SEL-4: the selectedText of a field.
    assert_eq!(
        run("create field \"F\"\nput \"hello world\" into field \"F\"\nselect word 2 of field \"F\"\nput the selectedText of field \"F\"\ncreate field \"G\"\nput \"[\" & the selectedText of field \"G\" & \"]\""),
        vec!["world", "[]"]
    );
    // OXT-9: create widget ... as; DSP-1: dispatch.
    assert_eq!(
        run("create widget \"Piano\" as \"org.example.piano\"\nput the widgetKind of widget \"Piano\""),
        vec!["org.example.piano"]
    );
    assert_eq!(
        run("on greet a, b\n  put a && b\nend greet\ndispatch \"greet\" with \"hi\", \"there\"\nput it\ndispatch \"nobody\"\nput it"),
        vec!["hi there", "handled", "unhandled"]
    );
}

#[test]
fn call_runs_a_handler_of_another_object_as_the_callers() {
    // CAL-1, as OXT-Beyond 9.7.1 runs `call` (observed 2026-12-11): `me`
    // is the object called, `the target` stays the caller's, the value
    // goes to the result, a handler that passes ends quietly, and a
    // missing handler is an error.
    assert_eq!(
        run("create button \"B\"
create button \"Caller\"
put \"on hello p|put the short name of me && the short name of the target && p|return 7|end hello|on shrug|pass shrug|end shrug\" into tS
replace \"|\" with return in tS
set the script of button \"B\" to tS
set the script of button \"Caller\" to \"on mouseUp\" & return & \"call \" & quote & \"hello 5\" & quote & \" of button \" & quote & \"B\" & quote & return & \"put the result\" & return & \"end mouseUp\"
send \"mouseUp\" to button \"Caller\"
get \"x\"
call \"shrug\" of button \"B\"
put it
try
  call \"nothing\" of button \"B\"
catch tError
  put tError
end try"),
        vec!["B Caller 5", "7", "x", "There is no handler for \"nothing\" to call"]
    );
}

#[test]
fn dispatch_says_whether_the_message_was_handled_or_passed() {
    // DSP-2: `it` is "passed" when the handlers pass the message off the
    // end of the path, as in LiveCode; "handled" when one further on takes
    // it; "unhandled" when none is there. A handler's own `it` is its own.
    assert_eq!(
        run("create button \"B\"
set the script of button \"B\" to \"on ping\" & return & \"get 99\" & return & \"pass ping\" & return & \"end ping\" & return & \"on pong\" & return & \"pass pong\" & return & \"end pong\"
set the script of this card to \"on pong\" & return & \"put \" & quote & \"card has it\" & quote & return & \"end pong\"
dispatch \"ping\" to button \"B\"
put it
dispatch \"pong\" to button \"B\"
put it
dispatch \"pang\" to button \"B\"
put it"),
        vec!["passed", "card has it", "handled", "unhandled"]
    );
}

#[test]
fn livecode_forms_survey_batch_three() {
    // PRP-10: keyed entries of array custom properties.
    assert_eq!(
        run("create image \"P\"\nset the moveCircular[\"centerY\"] of image \"P\" to 40\nset the moveCircular[\"r\"] of image \"P\" to 5\nput the moveCircular[\"centerY\"] of image \"P\"\nput the number of elements of the moveCircular of image \"P\""),
        vec!["40", "2"]
    );
    // grc; (a, b) as one value; dotted names; go invisible.
    assert_eq!(
        run("create graphic \"G\"\nput the short name of grc 1\nput (1, 2)\non Lib.greet\n  put \"dotted\"\nend Lib.greet\nLib.greet\ngo invisible to card 1\nput \"went\""),
        vec!["G", "1,2", "dotted", "went"]
    );
    // DLG-7: and between buttons, as sheet.
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(
            "answer question \"Sure?\" with \"No\" and \"Yes\" as sheet",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.prompts, vec!["Sure?|No/Yes"]);
    // URL-4: a host that knows no files says none exist.
    assert_eq!(
        run("put there is a file \"nowhere.txt\"\nput there is no folder \"x\""),
        vec!["false", "true"]
    );
}

#[test]
fn create_invisible_and_delete_global() {
    // OBJ-22, ARR-3
    let src = "create invisible button \"b\"
put the visible of button \"b\"
global gA
put 1 into gA[\"x\"]
put 2 into gA[\"y\"]
delete global gA[\"x\"]
put the keys of gA
delete local tNone
put \"ok\"";
    assert_eq!(run(src), vec!["false", "y", "ok"]);
}

#[test]
fn delete_through_a_variable_and_the_selection() {
    // OBJ-23, SEL-6
    let src = "create button \"b\"
put it into tObj
delete tObj
put the number of buttons
create field \"f\"
put \"hello world\" into field \"f\"
select word 1 of field \"f\"
delete the selection
put field \"f\"
select line -1 of field \"f\"
put the selectedText
exit \"nothing\"";
    assert_eq!(run(src), vec!["0", " world", " world"]);
}

#[test]
fn smaller_gaps_from_real_stacks() {
    // OBJ-24, CTL-13, CTL-17, CHK-14, LEX-10
    let src = "create button \"c\"
show button \"c\" at 50,60
put the loc of button \"c\" && the visible of button \"c\"
put 7 into n
if n = 7
then put \"next-line then\"
repeat for each item i in 1,2,3
  put i after tSum
end repeat
put tSum
put number of codepoints of \"h\u{e9}llo\"
put \"a\" & \\ -- a comment
   \"b\"";
    assert_eq!(
        run(src),
        vec!["50,60 true", "next-line then", "123", "5", "ab"]
    );
}

// ----- substacks (SUB-1 to SUB-3) ------

#[test]
fn a_stack_becomes_a_substack_of_another() {
    let out = run(r#"
set the name of this stack to "Main"
set the script of this stack to "on hello; put the short name of the target; end hello"
create stack "Tools"
put the mainStack of stack "Tools"
set the mainStack of stack "Tools" to "Main"
put the mainStack of stack "Tools"
put the substacks of stack "Main"
put the mainStack of stack "Main"
put the short name of the owner of stack "Tools"
-- Messages go on from the substack to its mainstack.
send "hello" to card 1 of stack "Tools"
create stack "Palette"
set the mainStack of stack "Palette" to "Main"
put the substacks of stack "Main"
-- And a substack can be a mainstack again.
set the mainStack of stack "Palette" to "Palette"
put the substacks of stack "Main"
"#);
    assert_eq!(
        out,
        vec![
            "Tools",
            "Main",
            "Tools",
            "Main",
            "Main",
            "card id 2",
            "Tools\nPalette",
            "Tools"
        ]
    );
}

#[test]
fn substacks_cant_have_substacks() {
    let err = run_err(
        r#"set the name of this stack to "Main"
create stack "A"
create stack "B"
set the mainStack of stack "A" to "Main"
set the mainStack of stack "B" to "A""#,
    );
    assert!(
        err.message.contains("can't have substacks"),
        "{}",
        err.message
    );
    let err = run_err(
        r#"set the name of this stack to "Main"
create stack "A"
set the mainStack of stack "A" to "Main"
set the mainStack of stack "Main" to "A""#,
    );
    assert!(
        err.message.contains("substacks of its own"),
        "{}",
        err.message
    );
    assert!(run_err("set the substacks of this stack to \"x\"")
        .message
        .contains("mainStack"));
}

#[test]
fn substacks_are_saved_and_opened_with_their_mainstack() {
    let mut host = Capture::default();
    let mut first = Interpreter::new();
    first
        .run_source(
            r#"set the name of this stack to "Main"
create stack "Tools"
create button "Hammer"
set the script of button "Hammer" to "on mouseUp; put 1; end mouseUp"
set the mainStack of stack "Tools" to "Main"
-- Saving the substack saves its mainstack's file.
save stack "Main" as "main.xtstack.html"
save stack "Tools""#,
            &mut host,
        )
        .unwrap();
    let saved = &host.files["main.xtstack.html"];
    assert_eq!(
        saved.children.iter().filter(|c| c.kind == "stack").count(),
        1
    );
    let mut second = Interpreter::new();
    second
        .run_source(
            r#"open stack "main.xtstack.html"
put the short name of this stack
put the substacks of this stack
put the short name of button 1 of card 1 of stack "Tools"
put the number of cards of stack "Tools"
put the openStacks
-- Deleting the mainstack deletes its substacks.
go stack "Untitled"
delete stack "Main"
put there is a stack "Tools""#,
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out[host.out.len() - 6..],
        ["Main", "Tools", "Hammer", "1", "Main\nUntitled", "false"]
    );
}

// ----- graphic shapes and points (GRC-1, GRC-2) ------

#[test]
fn a_graphics_points_fit_its_rect_and_follow_it() {
    let out = run(r#"
create graphic "Path"
set the style of graphic "Path" to "line"
set the lineSize of graphic "Path" to 2
set the points of graphic "Path" to "10,20" & return & "50,80" & return & "90,20"
put the rect of graphic "Path"
-- Moving the graphic moves its points.
set the left of graphic "Path" to 109
put the points of graphic "Path"
-- Resizing it stretches them.
set the width of graphic "Path" to 162
put line 3 of the points of graphic "Path"
put the polySides of graphic "Path" && the roundRadius of graphic "Path" && the endArrow of graphic "Path"
-- Moving a group moves its graphics' points too.
create group "G"
create graphic "Tri" in group "G"
set the points of graphic "Tri" to "0,0" & return & "10,0" & return & "5,5"
set the left of group "G" to (the left of group "G" + 100)
put line 2 of the points of graphic "Tri"
"#);
    assert_eq!(
        out,
        vec![
            "9,19,91,81",
            "110,20\n150,80\n190,20",
            "269,20",
            "4 15 false",
            "110,0",
        ]
    );
}

#[test]
fn graphic_points_are_saved_and_opened_unchanged() {
    let mut host = Capture::default();
    let mut first = Interpreter::new();
    first
        .run_source(
            r#"create graphic "P"
set the style of graphic "P" to "polygon"
set the points of graphic "P" to "5,5" & return & "45,5" & return & "" & return & "25,40"
save this stack as "p.xtstack.html""#,
            &mut host,
        )
        .unwrap();
    let mut second = Interpreter::new();
    second
        .run_source(
            "open stack \"p.xtstack.html\"\nput the points of graphic \"P\"\nput the rect of graphic \"P\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out[host.out.len() - 2..],
        ["5,5\n45,5\n\n25,40", "4,4,46,41"]
    );
}

// ----- controls asked of a stack (OBJ-25) ------

#[test]
fn a_control_of_a_stack_is_on_its_current_card() {
    let out = run(r#"
create stack "Tools"
create button "Hammer"
create field "Note"
put "hi" into field "Note"
create card
create button "Saw"
go stack "Untitled"
-- Tools shows its second card, so that is where its controls are found.
put the short name of button 1 of stack "Tools"
go card 1 of stack "Tools"
go stack "Untitled"
put the short name of button 1 of stack "Tools"
put the short name of button "Hammer" of stack "Tools"
put field "Note" of stack "Tools"
put the number of buttons of stack "Tools"
put the number of controls of stack "Tools"
set the label of button 1 of stack "Tools" to "Hit"
put the label of btn "Hammer" of stack "Tools"
put "there" after field 1 of stack "Tools"
put field 1 of stack "Tools"
put there is a button "Hammer" of stack "Tools"
put there is a button "Saw" of stack "Tools"
put the short name of card 1 of stack "Tools"
"#);
    assert_eq!(
        out,
        vec![
            "Saw",
            "Hammer",
            "Hammer",
            "hi",
            "1",
            "2",
            "Hit",
            "hithere",
            "true",
            "false",
            "card id 2"
        ]
    );
}

// ----- quick fixes from the collection survey ------

#[test]
fn objects_named_by_chunks_and_this_card_of_a_stack() {
    // OBJ-26 to OBJ-28, SFM-7.
    let out = run(r#"
create button "a"
put the id of btn 1 into tList
set the width of btn id item 1 of tList to \
  50
put the width of btn 1
put "a,b" into tNames
put the short name of btn item 1 of tNames
create stack "Other"
create card
create background
go stack "Untitled"
put the short id of this card of stack "Other"
put the short id of this bg of stack "Other"
put the short name of this stack
open stack "Other" of this stack
put the short name of this stack
put item 2 of tNames
"#);
    assert_eq!(out, vec!["50", "a", "3", "4", "Untitled", "Other", "b"]);
}

// ----- styled text (STY-1 to STY-5) ------

#[test]
fn card_and_background_controls() {
    // OBJ-30: the prefix says which layer, by number and by name.
    let src = format!(
        "{LAYERS}put the short name of card field 1 && the short name of bg field 1
put the short name of last bg button && the short name of first card button
put there is a bg field \"CardF\" && there is a card field \"BgF\" && there is a field \"BgF\"
create field \"Second\"
put the number of card fields && the number of bkgnd fields
create card \"Two\"
put the number of card fields && the number of card fields of card 1
put the short name of bg field 1 of card 1"
    );
    assert_eq!(
        run(&src),
        [
            "CardF BgF",
            "BgB CardB",
            "false false true",
            "2 1",
            "0 2",
            "BgF"
        ]
    );
    let e = run_err(&format!("{LAYERS}put bg field \"CardF\""));
    assert!(e.message.contains("no background field"), "{}", e.message);
}

#[test]
fn hc_addressing() {
    // OBJ-31, as observed in OpenXTalk.
    let src = format!(
        "{LAYERS}put the HCAddressing of this stack && the name of field \"BgF\"
set the HCAddressing of this stack to true
put the short name of field 1 && the short name of button 1 && the number of fields
put there is a field \"CardF\" && there is a field \"BgF\" && there is a button \"BgB\" && there is a button \"CardB\"
put the name of bg field 1 & \",\" & the abbreviated name of button 1
put the abbreviated id of card field 1
put the short name of card field 1
put the long id of bg field 1 into tRef
put the short name of tRef
put the long name of bg field 1 begins with \"bkgnd field\"
set the style of button 1 to \"menu\"
put the style of button 1
set the style of button 1 to \"popup\"
set the HCAddressing of this stack to false
put the style of button \"CardB\""
    );
    assert_eq!(
        run(&src),
        [
            "false field \"BgF\"",
            "BgF CardB 1",
            "false true false true",
            "bkgnd field \"BgF\",card button \"CardB\"",
            "card field id 4",
            "CardF",
            "BgF",
            "true",
            "popup",
            "menu",
        ]
    );
}

#[test]
fn text_on_the_clipboard() {
    // CPY-4: `put ... into the clipboard`, as HyperCard stacks write it,
    // and LiveCode's `the clipboardData`. The clipboard holds one thing:
    // text or copied objects.
    let mut host = Capture::default();
    let mut interp = Interpreter::new();
    interp
        .run_source(
            "put the clipboard
put \"hello\" into the clipboard
put the clipboard && the clipboardData[\"text\"]
put \" world\" after the clipboard
put \">\" before the clipboard
put the clipboardData[\"text\"]
set the clipboardData[\"text\"] to \"set\"
put the keys of the clipboardData
create button \"B\"
copy button \"B\"
put the clipboard && \"[\" & the clipboardData[\"text\"] & \"]\"
set the clipboardData to \"whole\"
put the clipboard && the clipboardData[\"text\"]",
            &mut host,
        )
        .expect("runs");
    assert_eq!(
        host.out,
        [
            "empty",
            "text hello",
            ">hello world",
            "text",
            "objects []",
            "text whole"
        ]
    );
    // Each text is handed to the host for the system's clipboard.
    assert_eq!(
        host.copied_text,
        ["hello", "hello world", ">hello world", "set", "whole"]
    );
}

#[test]
fn kept_hypercard_ids() {
    // OBJ-43: an imported part keeps its HyperCard id as hcID, unique only
    // on its card or background; with HCAddressing, scripts see and use it.
    let src = format!(
        "{LAYERS}set the HCAddressing of this stack to true
set the hcID of card field \"CardF\" to 5
set the hcID of bg field \"BgF\" to 5
set the hcID of button \"CardB\" to 2
put the id of card field \"CardF\" && the id of bg field \"BgF\"
put the short name of card field id 5 && the short name of field id 5 && the short name of bg field id 5
put the short name of button id 2 && the abbreviated id of button \"CardB\"
put the name of card field id 5 into r
put the abbreviated id of card field \"CardF\" into r
put the short name of r
put the abbreviated id of bg field 1 into r
put the short name of r
put the long id of card field \"CardF\" into tLong
create card \"Two\"
create button \"Other\"
set the hcID of button \"Other\" to 2
put the short name of button id 2 && the short name of button id 2 of card 1
put the short name of tLong
create button \"New\"
put the short name of button id (the id of button \"New\")
set the HCAddressing of this stack to false
put the id of card field \"CardF\" of card 1 is 5"
    );
    assert_eq!(
        run(&src),
        [
            "5 5",
            "CardF BgF BgF",
            "CardB card button id 2",
            "CardF",
            "BgF",
            "Other CardB",
            "CardF",
            "New",
            "false",
        ]
    );
}

#[test]
fn each_card_has_its_own_background_text() {
    // OBJ-32, as observed in OpenXTalk.
    assert_eq!(
        run("create background
create field \"N\" in this background
put \"one\" into field \"N\"
create card \"Two\"
put \"[\" & field \"N\" & \"]\"
put \"two\" into field \"N\"
put field \"N\" of card 1
put \"uno\" into field \"N\" of card 1
put \" dos\" after field \"N\" of card 1
put \"X\" into char 1 of field \"N\" of card 1
put field \"N\" of card 1 & \",\" & field \"N\" of card 2 & \",\" & the text of field \"N\" of card 1
set the text of field \"N\" of card 1 to \"uno\"
go card 1
put field \"N\" & \",\" & field \"N\" of card 2
go card 2
set the sharedText of field \"N\" to true
put field \"N\" of card 1 & \",\" & field \"N\" of card 2
put \"both\" into field \"N\"
go card 1
put field \"N\"
go card 2
set the sharedText of field \"N\" to false
put field \"N\" of card 1 & \",\" & field \"N\" of card 2"),
        [
            "[]",
            "one",
            "Xno dos,two,Xno dos",
            "uno,two",
            "two,two",
            "both",
            "uno,both",
        ]
    );
}

#[test]
fn each_card_can_have_its_own_hilites_and_styles() {
    // OBJ-32: hilites are shared unless sharedHilite is false.
    assert_eq!(
        run("create background
create button \"C\" in this background
create field \"N\" in this background
put \"bold\" into field \"N\"
set the textStyle of char 1 to 4 of field \"N\" to \"bold\"
set the hilite of button \"C\" to true
create card \"Two\"
put the hilite of button \"C\"
set the sharedHilite of button \"C\" to false
set the hilite of button \"C\" to false
go card 1
set the hilite of button \"C\" to true
put the textStyle of char 1 of field \"N\"
go card 2
put the hilite of button \"C\" && the hilite of button \"C\" of card 1
put \"plain\" into field \"N\"
put the textStyle of char 1 of field \"N\" is \"bold\"
put the textStyle of char 1 of field \"N\" of card 1"),
        ["true", "bold", "false true", "false", "bold"]
    );
}

#[test]
fn texts_for_each_card_are_found_saved_and_deleted() {
    // OBJ-32
    let mut host = Capture::default();
    let mut vm = Interpreter::new();
    vm.run_source(
        "create background
create field \"N\" in this background
put \"apple\" into field \"N\"
create card \"Two\"
put \"pear\" into field \"N\"
create card \"Three\"
put \"apple pie\" into field \"N\"
go card 1
find \"pear\"
put the short name of this card && the foundText
find \"pie\"
put the short name of this card && the foundText
go card 2",
        &mut host,
    )
    .unwrap();
    assert_eq!(host.out, ["Two pear", "Three pie"]);

    let tree = vm.export_stack("stack id 1").unwrap();
    let texts: Vec<_> = tree
        .children
        .iter()
        .flat_map(|c| c.own.iter().map(|(_, _, v)| v.text().to_string()))
        .collect();
    assert_eq!(texts, ["apple", "pear", "apple pie"]);

    let mut host = Capture::default();
    let mut other = Interpreter::new();
    let opened = other.import_stack(&tree).unwrap();
    let mut again = other.export_stack(&opened).unwrap();
    again.id = tree.id;
    assert_eq!(again, tree);
    other
        .run_source(
            &format!(
                "go card 1 of {opened}
put field \"N\"
go card 3
put field \"N\"
delete card 3
put field \"N\" & \",\" & field \"N\" of card 1"
            ),
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["apple", "apple pie", "pear,apple"]);

    // A file from before had one text for all cards, and still has.
    let mut old = tree.clone();
    for c in &mut old.children {
        c.own.clear();
        for f in &mut c.children {
            f.props.push(("text".to_string(), Value::from("same")));
        }
    }
    let mut host = Capture::default();
    let mut vm = Interpreter::new();
    let opened = vm.import_stack(&old).unwrap();
    vm.run_source(
        &format!("go card 2 of {opened}\nput field \"N\" && the sharedText of field \"N\""),
        &mut host,
    )
    .unwrap();
    assert_eq!(host.out, ["same true"]);
}

#[test]
fn a_background_is_a_group_several_cards_show() {
    // OBJ-33, as observed in OpenXTalk, but a background goes to the back.
    assert_eq!(
        run("create button \"B\"
create group \"Nav\"
create button \"Home\" in group \"Nav\"
put the backgroundBehavior of group \"Nav\" && the sharedBehavior of group \"Nav\"
set the backgroundBehavior of group \"Nav\" to true
put the backgroundBehavior of group \"Nav\" && the sharedBehavior of group \"Nav\"
put the short name of this background && the number of backgrounds
create card \"Two\"
put there is a button \"Home\" && the short name of group 1
create group \"Extra\"
set the sharedBehavior of group \"Extra\" to true
place group \"Extra\" onto card 1
create card \"Three\"
put there is a group \"Nav\" && there is a group \"Extra\"
remove group \"Nav\" from card 3
put there is a group \"Nav\" && there is a background \"Nav\"
place background \"Nav\" onto card 3
put there is a group \"Nav\"
go card 1
put there is a group \"Extra\"
delete card 2
put there is a button \"Home\" && there is a group \"Extra\"
delete background \"Nav\"
put there is a button \"Home\" && the number of backgrounds"),
        [
            "false false",
            "true true",
            "Nav 1",
            "true Nav",
            "true false",
            "false true",
            "true",
            "true",
            "true true",
            "false 1",
        ]
    );
    let e = run_err("put the short name of this background");
    assert!(e.message.contains("no background"), "{}", e.message);
    let e = run_err("create group \"A\"\ncreate group \"B\" in group \"A\"\nset the sharedBehavior of group \"B\" to true");
    assert!(e.message.contains("inside another group"), "{}", e.message);
    // Handlers of these names still work.
    assert_eq!(run("on place x\nput x\nend place\nplace 3"), ["3"]);
}

#[test]
fn messages_pass_through_every_background() {
    // OBJ-33, in the order OpenXTalk sends them.
    let script = "create button \"B\"
create background \"G1\"
create button \"In1\" in background \"G1\"
create background \"G2\"
repeat for each item tName in \"G1,G2\"
put \"on ping\" & return & \"put\" && quote & tName & quote & return & \"pass ping\" & return & \"end ping\" into tScript
set the script of background tName to tScript
end repeat
set the script of this card to \"on ping\" & return & \"put\" && quote & \"card\" & quote & return & \"pass ping\" & return & \"end ping\"
set the script of this stack to \"on ping\" & return & \"put\" && quote & \"stack\" & quote & return & \"end ping\"
";
    let from = |name: &str| run(&format!("{script}send \"ping\" to button \"{name}\""));
    assert_eq!(from("B"), ["card", "G2", "G1", "stack"]);
    assert_eq!(from("In1"), ["G1", "card", "G2", "stack"]);
}

#[test]
fn shared_groups_are_saved_and_keep_their_texts() {
    // OBJ-33 with OBJ-32
    let mut host = Capture::default();
    let mut vm = Interpreter::new();
    vm.run_source(
        "create background \"A\"
create field \"F\" in background \"A\"
put \"one\" into field \"F\"
create button \"Own\"
create background \"B\"
create group \"S\"
create field \"G\" in group \"S\"
put \"kept\" into field \"G\"
set the sharedBehavior of group \"S\" to true
create card \"Two\"
put \"two\" into field \"F\"
remove background \"A\" from card 2
place background \"A\" onto card 2
put field \"F\" && field \"F\" of card 1
place group \"S\" of card 1 onto card 2
put \"[\" & field \"G\" & \"]\" && field \"G\" of card 1",
        &mut host,
    )
    .unwrap();
    assert_eq!(host.out, ["two one", "[] kept"]);
    let tree = vm.export_stack("stack id 1").unwrap();
    let mut other = Interpreter::new();
    let opened = other.import_stack(&tree).unwrap();
    let mut again = other.export_stack(&opened).unwrap();
    again.id = tree.id;
    assert_eq!(again, tree);

    // A background nothing uses, from a file of before, is left out.
    let mut old = tree.clone();
    old.children.push(PartNode {
        kind: "background".into(),
        id: 900,
        ..PartNode::default()
    });
    let mut other = Interpreter::new();
    let opened = other.import_stack(&old).unwrap();
    let back = other.export_stack(&opened).unwrap();
    assert!(back.children.iter().all(|c| c.id != 900));
}

#[test]
fn controls_are_numbered_in_layer_order() {
    // OBJ-34, as observed in OpenXTalk.
    let make = "create button \"A\"
create group \"G\"
create button \"In\" in group \"G\"
create group \"Deep\" in group \"G\"
create button \"In2\" in group \"Deep\"
create button \"Z\"
create group \"Bg\"
create button \"BgB\" in group \"Bg\"
set the backgroundBehavior of group \"Bg\" to true
";
    let out = run(&format!(
        "{make}put the number of buttons && the number of groups && the number of controls
put the number of cd buttons && the number of bg buttons && the number of cd controls && the number of bg controls
put the number of buttons of group 1 && the number of controls of group 1 && the number of backgrounds
repeat with i = 1 to 8
put the short name of control i & space after tNames
end repeat
put tNames
put the short name of button 5 && the short name of last button && the short name of group 3
put the short name of cd button 3 && the short name of bg button 1 && the short name of button 2 of group 1
put the short name of this background && the short name of background 2
put the number of button \"In2\" && the number of button \"BgB\""
    ));
    assert_eq!(
        out,
        [
            "5 3 8",
            "4 1 6 2",
            "2 3 2",
            "A G In Deep In2 Z Bg BgB ",
            "BgB BgB Bg",
            "In2 BgB In2",
            "G Bg",
            "3 5",
        ]
    );
}

#[test]
fn the_current_card_is_this_card() {
    // OBJ-35, from scripts of the MetaCard IDE.
    let out = run("set the name of this card to \"One\"
put the short name of the current card
put the short name of current card of this stack && the short name of the current stack
put 5 into current
put current");
    assert_eq!(out, ["One", "One Untitled", "5"]);
}

#[test]
fn an_object_s_name_works_as_a_reference() {
    // NAM-2: scripts keep names in variables.
    let out = run("set the name of this card to \"Main\"
create group \"G\"
create button \"OK of it\" in group \"G\"
put the long name of button 1 into tLong
put the name of button 1 into tName
set the label of tLong to \"Go\"
put the label of tName && tLong
create card \"Two\"
put the label of tLong && there is a button \"OK of it\"
put the short name of card 1 into tCard
put the number of card tCard
put \"button 1 of card 1\" into t
put the short name of t");
    assert_eq!(
        out,
        [
            "Go button \"OK of it\" of group \"G\" of card \"Main\" of stack \"Untitled\"",
            "Go false",
            "1",
            "OK of it",
        ]
    );
    assert!(
        run_err("put \"button \" & quote & \"X\" & quote into t\nput the label of t")
            .message
            .contains("Expected an object")
    );
}

#[test]
fn controls_and_cards_have_layers() {
    // OBJ-36, as observed in OpenXTalk.
    let out = run("create button \"A\"
create button \"B\"
create group \"G\"
create button \"In\" in group \"G\"
create button \"In2\" in group \"G\"
create button \"C\"
on move pWhat, pTo
set the layer of button pWhat to pTo
names
end move
on names
repeat with i = 1 to the number of controls
put the short name of control i & space after t
end repeat
put t
end names
move \"A\", 2
move \"A\", 3
move \"A\", 4
move \"A\", 99
move \"C\", 1
move \"C\", 0
move \"B\", \"top\"
move \"B\", \"bottom\"
move \"C\", 4
set the layer of group \"G\" to top
names
put the layer of button \"In\"
create card \"Two\"
create card \"Three\"
set the layer of card \"Three\" to 1
put the short name of card 1 && the layer of card \"Two\" && the short name of this card
set the layer of card \"Three\" to top
put the short name of card 3");
    assert_eq!(
        out,
        [
            "B A G In In2 C ",
            "B G In In2 A C ",
            "B A G In In2 C ",
            "B G In In2 C A ",
            "C B G In In2 A ",
            "C B G In In2 A ",
            "C G In In2 A B ",
            "B C G In In2 A ",
            "B C G In In2 A ",
            "B C A G In In2 ",
            "5",
            "Three 3 Three",
            "Three",
        ]
    );
    let e = run_err("create group \"G\"\ncreate button \"B\" in group \"G\"\nset the layer of button \"B\" to top");
    assert!(e.message.contains("inside a group"), "{}", e.message);
}

#[test]
fn cards_of_a_background() {
    // OBJ-36
    let out = run("create background \"A\"
create card \"Two\"
create card \"Three\"
remove background \"A\" from card 3
create background \"B\"
put the number of cards of background \"A\" && the number of cards of background \"B\"
put the short name of card 2 of background \"A\"
go first card of background \"A\"
go next card of background \"A\"
put the short name of this card
go background \"B\"
put the short name of this card");
    assert_eq!(out, ["2 1", "Two", "Two", "Three"]);
}

#[test]
fn a_long_id_says_where_the_object_is() {
    // NAM-1, as observed in OpenXTalk, for a background's controls too.
    let out = run("create group \"G\"
create field \"F\" in group \"G\"
put it
set the backgroundBehavior of group \"G\" to true
put the long id of field \"F\" into tRef
put tRef
put the long id of group \"G\" && the long id of this card && the long id of this stack
put \"one\" into field \"F\"
create card \"Two\"
put \"two\" into field \"F\"
put the text of tRef && the text of the long id of field \"F\"");
    let field = "field id 4 of group id 3 of card id 2 of stack \"Untitled\"";
    let rest = "group id 3 of card id 2 of stack \"Untitled\" card id 2 of stack \"Untitled\" stack \"Untitled\"";
    assert_eq!(out, [field, field, rest, "one two"]);
}

#[test]
fn long_ids_work_whatever_the_stack_is_called() {
    // NAM-1: a name of two words makes a reference of eleven.
    for name in [
        "A",
        "Two Words",
        "Of Three Words",
        "id 3",
        "a of b",
        "stack id 1",
    ] {
        let out = run(&format!(
            "set the name of this stack to \"{name}\"
create button \"B\"
put it into tButton
create group \"G\"
create button \"In\" in group \"G\"
put the short name of tButton && the short name of it
put the short name of the long id of this card is the short name of this card
put the short name of the long name of button \"In\""
        ));
        assert_eq!(out, ["B In", "true", "In"], "{name}");
    }
}

#[test]
fn marked_cards_are_a_kind_of_card() {
    // MRK-1, MRK-2
    let out = run("create card \"Two\"
create card \"Three\"
create card \"Four\"
put the number of marked cards
mark card \"Two\"
mark this card
unmark card 1
put the number of marked cards && the short name of first marked card && the short name of last marked card
go to first marked card
go next marked card
put the short name of this card
go card 3
go next marked card
put the short name of this card
go card 3
go previous marked card
put the short name of this card && the short name of marked card 2
unmark all cards
put the number of marked cards
mark all cards
put the number of marked cards && the marked of card 1");
    assert_eq!(
        out,
        ["0", "2 Two Four", "Four", "Four", "Two Four", "0", "4 true"]
    );
    let none = run_err("go next marked card");
    assert!(
        none.message.contains("There is no marked card"),
        "{}",
        none.message
    );
}

#[test]
fn every_object_with_a_rect_has_its_corners() {
    // OBJ-40, as observed in OpenXTalk.
    let out = run(r#"set the rect of this stack to "50,60,350,260"
create button "b"
set the rect of btn "b" to "10,20,111,61"
put the topLeft of btn "b" && the topRight of btn "b" && the bottomLeft of btn "b" && the bottomRight of btn "b"
set the topLeft of btn "b" to 50,60
put the rect of btn "b"
set the bottomRight of btn "b" to 200,200
put the rect of btn "b"
set the topRight of btn "b" to 101,0
put the rect of btn "b"
set the bottomLeft of btn "b" to 0,41
put the rect of btn "b"
set the topLeft of this stack to 0,10
put the rect of this stack && the bottomRight of this stack
put the rect of this card && the width of this card && the bottomRight of this card && the loc of this card
try
  set the width of this card to 10
catch e
  put e
end try"#);
    assert_eq!(
        out,
        [
            "10,20 111,20 10,61 111,61",
            "50,60,151,101",
            "99,159,200,200",
            "0,0,101,41",
            "0,0,101,41",
            "0,10,300,210 300,210",
            "0,0,300,200 300 300,200 150,100",
            "A card is as big as its stack: set the width of the stack instead",
        ]
    );
}

#[test]
fn cards_are_marked_by_a_condition_or_by_finding() {
    // MRK-3: the condition is about each card in turn, and the current card
    // is the same afterwards, even when the condition fails.
    let out = run(r#"create background
create field "Name" in background 1
put "Ada Lovelace" into field "Name"
create card "Two"
go card "Two"
put "Grace Hopper" into field "Name"
create card "Three"
go card "Three"
put "Adam Ant" into field "Name"
go card 2
on list
  put empty into t
  repeat with i = 1 to the number of cards
    if the marked of card i then put i & space after t
  end repeat
  put word 1 to -1 of t & "|" & the number of this card
  unmark all cards
end list
function startsWithA x
  return char 1 of x is "A"
end startsWithA
mark cards where field "Name" contains "a" and the number of this card > 1
list
mark all cards where startsWithA(field "Name")
unmark cards where the short name of this card is "Three"
list
try
  mark cards where nothingLikeThis(field "Name")
catch e
  put "failed"
end try
list
mark cards by finding "ada"
list
mark cards by finding "love ada" in field "Name"
list
mark cards by finding word "ada"
list
mark cards by finding string "ant"
list"#);
    assert_eq!(
        out,
        ["2 3|2", "1|2", "failed", "|2", "1 3|2", "1|2", "1|2", "3|2"]
    );
    // Stopped by an error, the next script still starts on the same card.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source("create card \"Two\"\ngo card 1", &mut host)
        .unwrap();
    interp
        .run_source("mark cards where nothingLikeThis(1)", &mut host)
        .unwrap_err();
    interp
        .run_source("put the number of this card", &mut host)
        .unwrap();
    assert_eq!(host.out, ["1"]);
}

#[test]
fn a_field_has_scrollbars_and_a_scroll() {
    // SCL-1 and SCL-2
    let out = run(r#"create field "F"
put the vScrollbar of field "F" && the hScrollbar of field "F" && the scroll of field "F"
set the style of field "F" to "scrolling"
put the vScrollbar of field "F"
set the vScrollbar of field "F" to false
put the vScrollbar of field "F"
set the script of field "F" to "on scrollbarDrag; put dragged && the vScroll of me; end scrollbarDrag"
set the scroll of field "F" to 40
set the scroll of field "F" to 40
set the hScroll of field "F" to -5
lock messages
set the vScroll of field "F" to 12.4
unlock messages
put the scroll of field "F" && the hScroll of field "F"
try
  set the vScrollbar of field "F" to 3
catch e
  put e
end try"#);
    assert_eq!(
        out,
        [
            "false false 0",
            "true",
            "false",
            "dragged 40",
            "12 0",
            "The vscrollbar must be true or false",
        ]
    );
}

#[test]
fn controls_are_grouped_and_ungrouped() {
    // GRP-1, GRP-2
    let out = run(r#"create button "A"
create button "B"
create button "C"
create button "D"
set the rect of button "A" to "10,10,50,30"
set the rect of button "C" to "100,60,150,80"
group button "C" and button "A"
set the name of it to "Both"
put the short name of button 1 of group "Both" && the rect of group "Both"
put the layer of group "Both" && the layer of button "B" && the number of buttons of group "Both"
try
  group button "A" and button "B"
catch e
  put "apart"
end try
ungroup group "Both"
put there is a group "Both" && the short name of the owner of button "A" is the short name of this card
select button "A" and button "B"
group
put the number of lines of the selectedObjects && word 1 of the selectedObject
ungroup
put the number of lines of the selectedObjects && the number of groups
-- A shared group's controls stay on this card, with its texts.
create field "F"
group field "F"
set the name of it to "Shared"
set the sharedBehavior of group "Shared" to true
put "one" into field "F"
create card "Two"
place group "Shared" of card 1 onto card "Two"
put "two" into field "F"
ungroup group "Shared"
put field "F" && the number of fields of card 1
go card 1
save this stack as "x.xtstack.html""#);
    assert_eq!(
        out,
        [
            "A 6,6,154,84",
            "2 1 2",
            "apart",
            "false",
            "1 group",
            "2 0",
            "two 0"
        ]
    );
}

#[test]
fn objects_are_cloned_copied_and_pasted() {
    // CPY-1, CPY-2, CPY-3
    let out = run(r#"create button "A"
set the rect of button "A" to "10,10,50,30"
set the script of button "A" to "on hi; put the short name of me; end hi"
clone button "A" as "B"
put the short name of it && the rect of it && the number of buttons
send "hi" to button "B"
clone invisible button "A"
put the visible of it && the short name of it
delete it
put the clipboard
create card "Two"
go card 1
copy button "A" to card 2
put the number of buttons of card 2 && the clipboard
select button "A" of card 1 and button "B" of card 1
copy
put the clipboard
go card 2
paste
put the number of buttons && the number of lines of the selectedObjects && the number of buttons of card 1
cut button "B"
put the number of buttons
paste
put the number of buttons && the short name of the selectedObject
-- A background's field, alone and with its card.
go card 1
create background "Back"
create field "F" in background "Back"
put "here" into field "F"
copy field "F" to card 2
put field "F" of card 2
clone this card as "Again"
put the short name of this card && the number of this card && field "F" && the number of backgrounds
put "new" into field "F"
go card 1
put field "F"
create stack "Other"
copy card 1 of stack 1 to stack "Other"
go it
put the number of cards && field "F" && the number of buttons && the number of backgrounds
clone stack "Other"
put the short name of this stack && the number of cards
copy"#
    .trim_end_matches("\ncopy"));
    assert_eq!(
        out,
        [
            "B 42,42,82,62 2",
            "B",
            "false A",
            "empty",
            "1 empty",
            "objects",
            "3 2 2",
            "2",
            "3 B",
            "here",
            "Again 2 here 1",
            "here",
            "2 here 2 1",
            "Copy of Other 2"
        ]
    );
    assert!(run_err("copy").message.contains("Nothing is selected"));
}

// ----- SVG paths in graphics (GRC-3 to GRC-5) ------

#[test]
fn path_data_is_read_as_svg_writes_it() {
    // GRC-3: implicit lines after a move, numbers run together, exponents,
    // and arc flags with nothing after them.
    use crate::path::{parse, Command};
    let c = |letter, args: &[f64]| Command {
        letter,
        args: args.to_vec(),
    };
    assert_eq!(
        parse("M1,2 3 4l-5-6.5.5 1e1zA5 5 0 1010 10").unwrap(),
        vec![
            c('M', &[1.0, 2.0]),
            c('L', &[3.0, 4.0]),
            c('l', &[-5.0, -6.5]),
            c('l', &[0.5, 10.0]),
            c('z', &[]),
            c('A', &[5.0, 5.0, 0.0, 1.0, 0.0, 10.0, 10.0]),
        ]
    );
    assert_eq!(parse("  ").unwrap(), vec![]);
    let error = |d: &str| parse(d).unwrap_err().message;
    assert!(error("L1 2").contains("starts with M"), "{}", error("L1 2"));
    assert!(
        error("M1 2 L3").contains("character 8: expected a number"),
        "{}",
        error("M1 2 L3")
    );
    assert!(error("M1 2 X").contains("\"X\" isn't a path command"));
    assert!(error("M0 0 A1 1 0 2 0 3 3").contains("expected 0 or 1"));
}

#[test]
fn a_path_s_box_holds_its_curves() {
    // GRC-3: where curves bend out, not only their ends and control points.
    use crate::path::{parse, path_box};
    let b = |d: &str| path_box(&parse(d).unwrap()).map(|b| b.map(|n| (n * 100.0).round() / 100.0));
    assert_eq!(b("M10 20 h30 v40 Z"), Some([10.0, 20.0, 30.0, 40.0]));
    // Its control points are at y 40, but the curve only reaches 30.
    assert_eq!(b("M0 0 C0 40 100 40 100 0"), Some([0.0, 0.0, 100.0, 30.0]));
    assert_eq!(b("M0 0 Q50 100 100 0"), Some([0.0, 0.0, 100.0, 50.0]));
    // S reflects the last control point; relative commands follow the pen.
    assert_eq!(
        b("M0 0 c0 40 100 40 100 0 s100 -40 100 0"),
        Some([0.0, -30.0, 200.0, 60.0])
    );
    // Half a circle of radius 50, bulging up.
    let arc = b("M0 50 A50 50 0 0 1 100 50").unwrap();
    assert_eq!([arc[0], arc[2], arc[3]], [0.0, 100.0, 50.0]);
    assert!(arc[1].abs() < 0.1, "{arc:?}");
    assert_eq!(b(""), None);
}

#[test]
fn a_graphic_has_points_or_a_path_whichever_was_set_last() {
    // GRC-4; and GRC-3: the path reads back as it was set, and the view
    // gives its box.
    let out = run(r#"create graphic "G"
set the points of graphic "G" to "1,1" & return & "9,9"
set the SVGPath of graphic "G" to "M0 0 C0 40 100 40 100 0"
put the svgPath of graphic "G"
put the points of graphic "G" is empty
set the rect of graphic "G" to "10,10,60,30"
put the SVGPath of graphic "G"
set the points of graphic "G" to "1,1" & return & "9,9"
put the SVGPath of graphic "G" is empty
put the fillRule of graphic "G"
set the fillRule of graphic "G" to "EvenOdd"
put the fillRule of graphic "G"
"#);
    assert_eq!(
        out,
        vec![
            "M0 0 C0 40 100 40 100 0",
            "true",
            "M0 0 C0 40 100 40 100 0",
            "true",
            "none",
            "evenodd"
        ]
    );
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let src = "create graphic \"G\"\nset the svgPath of graphic \"G\" to \"M0 0 Q50 100 100 0\"";
    interp.run_source(src, &mut host).unwrap();
    let view = crate::json::to_json(&interp.view().unwrap(), crate::json::Layout::Minified, None);
    assert!(view.contains("\"pathBox\":\"0,0,100,50\""), "{view}");
    let err = run_err("create graphic \"G\"\nset the SVGPath of graphic \"G\" to \"M0 0 L5\"");
    assert!(
        err.message.contains("can't be read at character 8"),
        "{}",
        err.message
    );
    let err = run_err("create graphic \"G\"\nset the fillRule of graphic \"G\" to \"odd\"");
    assert!(
        err.message.contains("none, nonzero (non-zero), or evenodd"),
        "{}",
        err.message
    );
}

#[test]
fn a_graphic_s_points_make_an_svg_path_but_not_the_other_way() {
    // GRC-7: each piece (after a blank line) starts with M; a polygon
    // closes; a curve passes through its points; a path gives no points.
    let out = run(r#"create graphic "G"
set the style of graphic "G" to "line"
set the points of graphic "G" to "10,10" & return & "50,10" & return & return & "10,30" & return & "50,30"
put the effective SVGPath of graphic "G"
put the SVGPath of graphic "G" is empty
set the style of graphic "G" to "polygon"
put the effective SVGPath of graphic "G"
set the style of graphic "G" to "curve"
set the points of graphic "G" to "0,0" & return & "60,60" & return & "120,0"
put the effective SVGPath of graphic "G"
put the rect of graphic "G"
set the SVGPath of graphic "G" to the effective SVGPath of graphic "G"
put the points of graphic "G" is empty
put the rect of graphic "G"
put the effective SVGPath of graphic "G" is the SVGPath of graphic "G"
set the style of graphic "G" to "rectangle"
set the SVGPath of graphic "G" to empty
put the effective SVGPath of graphic "G" is empty
"#);
    assert_eq!(
        out,
        vec![
            "M10 10 L50 10 M10 30 L50 30",
            "true",
            "M10 10 L50 10 Z M10 30 L50 30 Z",
            "M0 0 C10 10 40 60 60 60 C80 60 110 10 120 0",
            "-1,-1,121,61",
            "true",
            "-1,-1,121,61",
            "true",
            "true",
        ]
    );
}

// ----- part definitions and built-in properties (PRT-13) ------

#[test]
fn a_definition_sees_its_instances_built_in_properties() {
    // PRT-13: an instance's definition gets setProp and getProp for
    // built-in properties, under the property's own name; the owners'
    // scripts don't, as in LiveCode.
    let out = run(r#"part Probe extends graphic
  setProp foreColor pColor
    put "definition: " & pColor
    pass foreColor
  end foreColor
  setProp hilite pValue
    put "hilite: " & pValue
    pass hilite
  end hilite
end part
set the script of this card to "setProp foreColor c" & return & "put " & quote & "card" & quote & return & "pass foreColor" & return & "end foreColor"
create Probe "P"
set the foreColor of graphic "P" to "red"
put the foreColor of graphic "P"
set the highlight of graphic "P" to true
create graphic "Plain"
set the foreColor of graphic "Plain" to "blue"
put the foreColor of graphic "Plain"
"#);
    assert_eq!(out, vec!["definition: red", "red", "hilite: true", "blue"]);
}

// ----- widget stand-ins (WID-1 to WID-3) ------

#[test]
fn a_new_instance_hears_oncreate_and_only_its_definition_does() {
    // WID-2: after `it` is set; not the card's script.
    let out = run(r#"part Dial extends graphic
  on OnCreate
    put "made " & the short name of me
    set the lineSize of me to 4
  end OnCreate
end part
set the script of this card to "on OnCreate" & return & "put " & quote & "card" & quote & return & "end OnCreate"
create Dial "D"
put word 1 of it
put the lineSize of graphic "D"
create graphic "G"
"#);
    assert_eq!(out, vec!["made D", "Dial", "4"]);
}

#[test]
fn a_new_svg_icon_is_a_star() {
    // SVI-5 (maintainer, 2026-12-20): something to see, as the widget has;
    // its own path, either way it is set, forgets the name.
    let out = run(r#"create svgIcon "I"
put the iconPresetName of svgIcon "I" && char 1 to 5 of the iconPath of svgIcon "I"
set the SVGPath of svgIcon "I" to "M0 0 L9 9"
put "[" & the iconPresetName of svgIcon "I" & "]" && the iconPath of svgIcon "I"
create svgIcon "J"
set the iconPath of svgIcon "J" to empty
put "[" & the iconPresetName of svgIcon "J" & the SVGPath of svgIcon "J" & "]""#);
    assert_eq!(out, ["Star M12,2", "[] M0 0 L9 9", "[]"]);
}

#[test]
fn an_svg_icon_works_as_the_widget_does() {
    // WID-1: iconPath is the SVGPath; it and iconPresetName replace each
    // other; the highlight fills with the hiliteColor; LiveCode's fillRule
    // names.
    let out = run(r#"create svgIcon "I"
put the lineSize of widget "I" && the maintainAspectRatio of widget "I" && the widgetKind of widget "I"
set the iconPath of widget "I" to "M0 0 L10 0 L5 10 Z"
put the SVGPath of widget "I"
set the iconPresetName of widget "I" to "star"
put "[" & the iconPath of widget "I" & "]" && the iconPresetName of widget "I"
set the iconPath of widget "I" to "M0 0 L10 0 L5 10 Z"
put "[" & the iconPresetName of widget "I" & "]"
set the hiliteColor of widget "I" to "blue"
set the highlight of widget "I" to true
put the backColor of widget "I"
set the hiliteColor of widget "I" to "red"
put the backColor of widget "I"
set the hilited of widget "I" to false
put "[" & the backColor of widget "I" & "]"
set the fillRule of widget "I" to "even-odd"
put the fillRule of widget "I"
put the number of svgIcons
"#);
    assert_eq!(
        out,
        vec![
            "0 true com.livecode.widget.svgpath",
            "M0 0 L10 0 L5 10 Z",
            "[] star",
            "[]",
            "blue",
            "red",
            "[]",
            "evenodd",
            "1"
        ]
    );
}

#[test]
fn a_livecode_svg_icon_opens_as_an_svg_icon() {
    // WID-3: a widget the importer kept as a plain part, with its kind and
    // saved state, opens as the stand-in, which takes up the state in
    // OnLoad; the result says so.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    // A plain part with the widget's kind, as the importer leaves it.
    let setup = r#"create widget "Star"
set the widgetKind of widget "Star" to "com.livecode.widget.svgpath"
put "M0 0 L10 0 L5 10 Z" into tState["svg path"]
put "Star" into tState["iconPresetName"]
put "even-odd" into tState["fillRule"]
put "false" into tState["maintain aspect ratio"]
put "true" into tState["flip vertically"]
put "30" into tState["angle"]
put "true" into tState["hilited"]
set the widgetState of widget "Star" to tState
set the hiliteColor of widget "Star" to "blue"
set the script of widget "Star" to "on mouseUp" & return & "put the iconPath of me" & return & "end mouseUp"
"#;
    interp.run_source(setup, &mut host).unwrap();
    let mut tree = interp.export_stack("stack id 1").unwrap();
    tree.id = 77;
    tree.imported = true;
    tree.props.retain(|(k, _)| k != "name");
    tree.notes = vec!["A widget (com.livecode.widget.svgpath) became a plain part, with its kind and saved state kept".to_string()];
    let reference = interp.import_stack(&tree).unwrap();
    interp.run_to_end(&mut host).unwrap();
    host.out.clear();
    let check = format!(
        r#"put the result
put the number of svgIcons of card 1 of {reference}
put the long id of widget "Star" of card 1 of {reference} into w
put word 1 of w
put the iconPath of w
put the iconPresetName of w && the fillRule of w && the maintainAspectRatio of w && the flipped of w && the angle of w && the hilite of w
put the lineSize of w && the backColor of w
put the widgetState of w is empty
send "mouseUp" to w
"#
    );
    interp.run_source(&check, &mut host).unwrap();
    assert_eq!(
        host.out,
        vec![
            "A widget (com.livecode.widget.svgpath) is drawn by libreXTalk's svgIcon stand-in",
            "1",
            "svgIcon",
            "M0 0 L10 0 L5 10 Z",
            "Star evenodd false true 30 true",
            "0 blue",
            "true",
            "M0 0 L10 0 L5 10 Z",
        ]
    );
}

#[test]
fn a_part_is_registered_by_the_kind_in_its_first_line() {
    // PRT-14: `part piano kind "org.oxt.lxt.part.piano" extends group`;
    // `create widget ... as` that identifier makes one, and it is its
    // widgetKind. An identifier nobody registered makes a plain part.
    let out = run("part piano kind \"org.oxt.lxt.part.piano\" extends group
  property octaves default 2
end part
create widget \"test\" as \"org.oxt.lxt.part.piano\"
put word 1 of it && the octaves of widget \"test\" && the widgetKind of widget \"test\"
create widget \"other\" as \"org.example.unknown\"
put word 1 of the long id of widget \"other\" && the widgetKind of widget \"other\"");
    assert_eq!(
        out,
        ["piano 2 org.oxt.lxt.part.piano", "part org.example.unknown"]
    );
}

#[test]
fn a_widget_kind_property_line_wins_over_the_first_line() {
    let out = run("part harp kind \"org.example.one\"
  property widgetKind default \"org.example.two\"
end part
create widget \"h\" as \"org.example.two\"
put word 1 of it");
    assert_eq!(out, ["harp"]);
}

#[test]
fn a_widget_needs_no_name_and_as_may_come_before_in() {
    // OXT-9, as OpenXTalk writes it: `create widget [name] as kind [in
    // group]`; `as` after `in` still works.
    let out = run("create group \"G\"
put \"com.livecode.widget.svgpath\" into pKind
create widget as pKind
put word 1 of it && the number of svgIcons
create widget \"Two\" as pKind in group \"G\"
put the short name of the owner of widget \"Two\"
create widget \"Three\" in group \"G\" as pKind
put the number of svgIcons && the short name of the owner of widget \"Three\"");
    assert_eq!(out, ["svgIcon 1", "G", "3 G"]);
}

#[test]
fn a_script_opens_a_stack_whose_widgets_have_stand_ins() {
    // WID-3 with `open stack` in a script: the stand-ins' OnLoad handlers
    // run before the script goes on, and the script gets the stack's
    // reference, with several widgets as with one (it once went to the
    // last OnLoad handler, and the script stopped: "the value stack is
    // empty").
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let setup = r#"create stack "Icons"
create widget "A"
set the widgetKind of widget "A" to "com.livecode.widget.svgpath"
create widget "B"
set the widgetKind of widget "B" to "com.livecode.widget.svgpath"
put "M0 0 L10 0 L5 10 Z" into tState["svg path"]
set the widgetState of widget "A" to tState
set the widgetState of widget "B" to tState
"#;
    interp.run_source(setup, &mut host).unwrap();
    let mut tree = interp.export_stack("stack \"Icons\"").unwrap();
    tree.id = 90;
    tree.imported = true;
    let mut interp = Interpreter::new();
    host.files.insert("icons.oxtstack".to_string(), tree);
    host.out.clear();
    interp
        .run_source(
            "open stack \"icons.oxtstack\"
put the short name of this stack
put the number of svgIcons && the iconPath of widget \"B\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["Icons", "2 M0 0 L10 0 L5 10 Z"]);
}

#[test]
fn a_path_is_flipped_then_turned_before_it_is_fitted() {
    // GRC-9, as the SVG Icon widget does it (observed in OpenXTalk Beyond,
    // 2026-12-05): a triangle 10 wide and 20 high, turned 90 degrees, is
    // 20 wide and 10 high; at 45 degrees its box is about 14.14 by 21.21.
    use crate::path::{parse, turned_box};
    let triangle = parse("M0 0 L10 0 L10 20 Z").unwrap();
    let b = |flipped, angle| {
        turned_box(&triangle, flipped, angle).map(|b| b.map(|n| (n * 100.0).round() / 100.0))
    };
    assert_eq!(b(false, 0.0), Some([0.0, 0.0, 10.0, 20.0]));
    assert_eq!(b(false, 90.0), Some([-20.0, 0.0, 20.0, 10.0]));
    assert_eq!(b(true, 0.0), Some([0.0, -20.0, 10.0, 20.0]));
    assert_eq!(b(false, 45.0), Some([-7.07, 0.0, 14.14, 21.21]));
    // A curve's widest place is found after the turn: a half circle that
    // bulges up bulges right when turned 90 degrees.
    let arch = parse("M0 0 C0 -40 100 -40 100 0").unwrap();
    let turned = turned_box(&arch, false, 90.0).unwrap();
    assert_eq!(turned.map(|n| n.round()), [0.0, 0.0, 30.0, 100.0]);
}

#[test]
fn an_svg_icon_keeps_its_angle_as_set_and_the_view_turns_its_box() {
    // GRC-9, WID-1: the angle reads back as set (370 stays 370, as in the
    // widget); flipped; the view's pathBox is the turned path's.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let src = r#"create svgIcon "I"
set the iconPath of widget "I" to "M0 0 L10 0 L10 20 Z"
set the angle of widget "I" to 370
put the angle of widget "I"
set the angle of widget "I" to 90
set the flipped of widget "I" to true
put the flipped of widget "I"
"#;
    interp.run_source(src, &mut host).unwrap();
    assert_eq!(host.out, vec!["370", "true"]);
    let view = crate::json::to_json(&interp.view().unwrap(), crate::json::Layout::Minified, None);
    // Flipped, (x, -y), then turned, (-y, x): the corners at 0,0, 0,10,
    // and 20,10, as OpenXTalk Beyond drew it.
    assert!(view.contains("\"pathBox\":\"0,0,20,10\""), "{view}");
}

#[test]
fn a_graphic_s_angles_are_kept_as_livecode_keeps_them() {
    // GRC-10, as observed in OpenXTalk Beyond: angles 0 to 359, an arc of
    // at most 360, and an oval's startAngle is its angle; a regular
    // polygon's isn't.
    let out = run(r#"create graphic "P"
set the style of graphic "P" to "regular"
set the angle of graphic "P" to 390
put the angle of graphic "P"
set the angle of graphic "P" to -30
put the angle of graphic "P" && the startAngle of graphic "P"
create graphic "O"
set the style of graphic "O" to "oval"
put the arcAngle of graphic "O"
set the arcAngle of graphic "O" to 400
put the arcAngle of graphic "O"
set the startAngle of graphic "O" to 10
put the angle of graphic "O" && the startAngle of graphic "O"
set the angle of graphic "O" to 45
put the startAngle of graphic "O"
"#);
    assert_eq!(out, vec!["30", "330 0", "360", "360", "10 10", "45"]);
    let err = run_err("create graphic \"G\"\nset the angle of graphic \"G\" to \"up\"");
    assert!(err.message.contains("number of degrees"), "{}", err.message);
}

// ----- handles on SVG paths (GRC-6) ------

#[test]
fn a_path_has_handles_on_its_points_and_its_curves_control_points() {
    // GRC-6: C has two control points, the first joined to where it
    // starts; S one; Q one joined to both ends; Z goes back to the start.
    use crate::path::{handles, parse};
    let h = handles(&parse("M0 0 C0 10 20 10 20 0 S40 -10 40 0 Q50 10 60 0 L60 20 Z").unwrap());
    let summary: Vec<String> = h
        .iter()
        .map(|h| {
            let kind = if h.control { "c" } else { "p" };
            let joined: Vec<String> = h.joined.iter().map(|j| j.to_string()).collect();
            format!("{kind}{},{}[{}]", h.at.0, h.at.1, joined.join(" "))
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            "p0,0[]",
            "c0,10[0]",
            "c20,10[3]",
            "p20,0[]",
            "c40,-10[5]",
            "p40,0[]",
            "c50,10[5 7]",
            "p60,0[]",
            "p60,20[]",
        ]
    );
}

#[test]
fn a_point_is_curved_and_straightened_again() {
    // GRC-11: two control points along the line from the point before to
    // the one after, a sixth of it each side; straight again, a curve with
    // its control points on its ends is a line.
    use crate::path::{parse, toggle_curve, write};
    let toggled = |d: &str, i| toggle_curve(&parse(d).unwrap(), i).map(|c| write(&c));
    let curved = toggled("M0 0 L60 0 L120 0", 1).unwrap();
    assert_eq!(curved, "M0 0 C0 0 40 0 60 0 C80 0 120 0 120 0");
    assert_eq!(toggled(&curved, 3).unwrap(), "M0 0 L60 0 L120 0");
    // Relative commands stay relative.
    assert_eq!(
        toggled("m0 0 l60 0 l60 0", 1).unwrap(),
        "m0 0 c0 0 40 0 60 0 c20 0 60 0 60 0"
    );
    // A closed piece's start: the line the Z draws becomes a curve into it.
    let start = toggled("M0 0 L100 0 L100 100 Z", 0).unwrap();
    assert_eq!(
        start,
        "M0 0 C0 -16.667 100 0 100 0 L100 100 C100 100 0 16.667 0 0 Z"
    );
    // Its last point: the line the Z draws becomes a curve out of it.
    assert_eq!(
        toggled("M0 0 L100 0 L100 100 Z", 2).unwrap(),
        "M0 0 L100 0 C100 0 116.667 100 100 100 C83.333 100 0 0 0 0 Z"
    );
    // Not a control point, nor next to an arc.
    assert!(toggled(&curved, 1).is_none());
    assert!(toggled("M0 0 A5 5 0 0 1 10 0", 1).is_none());
}

#[test]
fn a_point_is_added_where_the_line_passes() {
    // GRC-12: a straight segment becomes two lines; a curve, two curves of
    // the same shape; the line a Z draws, a line before it. Too far: none.
    use crate::path::{add_point, parse, write};
    let same = |p: (f64, f64)| p;
    let added =
        |d: &str, x, y| add_point(&parse(d).unwrap(), (x, y), 4.0, &same).map(|c| write(&c));
    assert_eq!(
        added("M0 0 L100 0", 30.0, 2.0).unwrap(),
        "M0 0 L30 0 L100 0"
    );
    assert_eq!(added("m0 0 l100 0", 30.0, 2.0).unwrap(), "m0 0 l30 0 l70 0");
    assert_eq!(
        added("M0 0 C0 100 100 100 100 0", 50.0, 75.0).unwrap(),
        "M0 0 C0 50 25 75 50 75 C75 75 100 50 100 0"
    );
    assert_eq!(
        added("M0 0 L100 0 L100 100 Z", 50.0, 50.0).unwrap(),
        "M0 0 L100 0 L100 100 L50 50 Z"
    );
    assert!(added("M0 0 L100 0", 30.0, 20.0).is_none());
}

#[test]
fn moving_a_handle_writes_the_path_again_and_moves_nothing_else() {
    // GRC-6: letters kept, relative ones stay relative and are written
    // again so what follows stays put; an end takes its handlebars along;
    // a straight line across that no longer is one becomes a line.
    use crate::path::{move_handle, parse, write};
    let moved = |d: &str, i, to| write(&move_handle(&parse(d).unwrap(), i, to).unwrap());
    // The second point of a relative path: the next one stays where it was.
    assert_eq!(
        moved("M0 0 l10 0 l0 10", 1, (12.0, 3.0)),
        "M0 0 l12 3 l-2 7"
    );
    // A curve's end takes its second control point, and the next curve's
    // first, along; the rest stays as it was written.
    assert_eq!(
        moved("M0 0 C0 10 20 10 20 0 C20 -10 40 -10 40 0", 3, (25.0, 5.0)),
        "M0 0 C0 10 25 15 25 5 C25 -5 40 -10 40 0"
    );
    // A control point alone.
    assert_eq!(moved("M0 0 Q5 10 10 0", 1, (5.0, 20.0)), "M0 0 Q5 20 10 0");
    // H that no longer goes straight across.
    assert_eq!(moved("M0 0 H10 V10", 1, (10.0, 2.0)), "M0 0 L10 2 V10");
    // An arc keeps its radii and flags.
    assert_eq!(
        moved("M0 0 A5 5 0 0 1 10 0", 1, (10.0, 1.0)),
        "M0 0 A5 5 0 0 1 10 1"
    );
    assert!(move_handle(&parse("M0 0 L1 1").unwrap(), 9, (0.0, 0.0)).is_none());
}

#[test]
fn turning_a_point_and_back_gives_it_again() {
    // GRC-9: unturn undoes turn.
    use crate::path::{turn, unturn};
    for (flipped, angle) in [(false, 0.0), (true, 0.0), (false, 90.0), (true, 33.0)] {
        let back = unturn(turn((3.0, -7.0), flipped, angle), flipped, angle);
        assert!(
            (back.0 - 3.0).abs() < 1e-9 && (back.1 + 7.0).abs() < 1e-9,
            "{flipped} {angle}"
        );
    }
}

#[test]
fn a_stack_s_current_card_is_read_and_set_by_name_or_number() {
    // OBJ-41, as observed in OpenXTalk Beyond: the short name, "card id
    // N" for a card with no name; setting it goes there as `go` does, with
    // closeCard and openCard; a card the stack doesn't have changes nothing.
    let out = run(r#"create card "Two"
put the currentCard of this stack
set the script of card "Two" to "on openCard" & return & "put " & quote & "open 2" & quote & return & "end openCard"
set the script of card 1 to "on closeCard" & return & "put " & quote & "close 1" & quote & return & "end closeCard"
set the currentCard of this stack to 1
put the currentCard of this stack is the short name of card 1
set the currentCard of this stack to "Two"
put the number of this card
set the currentCard of this stack to "Nope"
put the number of this card && "[" & the result & "]"
set the currentCard of this stack to the short name of card 1
put the number of this card
"#);
    assert_eq!(
        out,
        vec!["Two", "true", "close 1", "open 2", "2", "2 []", "1"]
    );
    let err = run_err("create button \"B\"\nset the currentCard of button \"B\" to 1");
    assert!(
        err.message.contains("property of a stack"),
        "{}",
        err.message
    );
}

#[test]
fn the_selected_object_has_short_names_and_a_call_form() {
    // SEL-9: selObj, selObjs, and selectedGraphic are the selectedObject;
    // EXP-12: a function read with `the` can be called with no arguments.
    let out = run(r#"create button "B"
set the script of button "B" to "on mouseUp" & return & "end mouseUp"
select button "B"
put the selObj is the selectedObject
put the selObjs is the selectedObjects
put the selectedGraphic is the selectedObject
put selectedObject() is the selectedObject
put selObj() is the selectedObject
put line 1 of the script of the selObj
put mouseH() is the mouseH
delete the selObj
put the number of buttons
"#);
    assert_eq!(
        out,
        vec![
            "true",
            "true",
            "true",
            "true",
            "true",
            "on mouseUp",
            "true",
            "0"
        ]
    );
}

#[test]
fn exists_tells_whether_an_object_is_there() {
    // OBJ-42, as OpenXTalk Beyond gives it: an object, or a value holding
    // its reference; a chunk, other text, and an object since deleted are
    // false, never an error. `existence` is the same.
    let out = run(r#"create button "B"
put the long id of button "B" into tRef
put "x" into tVar
put exists(button "B") & "," & exists(button "Nope") & "," & exists(btn 1) & "," & exists(image 1)
put exists(tRef) & "," & existence(button "B") & "," & exists(this card) & "," & exists(stack "NoSuchStack")
put exists(line 3 of tVar) & "," & exists(card 99)
delete button "B"
put exists(tRef) & "," & exists("garbage") & "," & exists(tVar)
if not exists(grc "G") then put "none"
"#);
    assert_eq!(
        out,
        vec![
            "true,false,true,false",
            "true,true,true,false",
            "false,false",
            "false,false,false",
            "none"
        ]
    );
}

#[test]
fn an_image_holding_a_compiled_drawing_shows_it_as_svg() {
    // DRW-5: the text gives the bytes back as they were set; the page gets
    // SVG, with the "current colour" paint as the image's backColor.
    let mut lcd = b"LCD\0".to_vec();
    for n in [10f32, 10.0] {
        lcd.extend(n.to_le_bytes());
    }
    lcd.extend(4u32.to_le_bytes());
    for n in [1f32, 2.0, 3.0, 4.0] {
        lcd.extend(n.to_le_bytes());
    }
    lcd.extend(4u32.to_le_bytes());
    lcd.extend([0x02, 0x05, 0x0D, 0x00]); // fill with the current colour; rect; end
    let coded: String = crate::base64::encode(&lcd).split_whitespace().collect();
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let src = format!(
        "create image \"D\"\nset the text of image \"D\" to base64Decode(\"{coded}\")\n\
         set the backColor of image \"D\" to \"red\"\n\
         put the text of image \"D\" is base64Decode(\"{coded}\")"
    );
    interp.run_source(&src, &mut host).unwrap();
    assert_eq!(host.out, vec!["true"]);
    let view = crate::json::to_json(&interp.view().unwrap(), crate::json::Layout::Minified, None);
    let marker = "data:image/svg+xml;base64,";
    let at = view.find(marker).expect("an SVG picture") + marker.len();
    let end = at + view[at..].find('"').unwrap_or(0);
    let svg = String::from_utf8(crate::base64::decode(&view[at..end]).unwrap()).unwrap();
    assert!(svg.contains("color=\"#FF0000\""), "{svg}");
    assert!(
        svg.contains("<rect x=\"1\" y=\"2\" width=\"3\" height=\"4\" fill=\"currentColor\""),
        "{svg}"
    );
}

#[test]
fn every_built_in_kind_has_a_template() {
    // TPL-1: named as written, in any case, in every name form.
    let kinds =
        "Stack,Background,Card,Group,Button,Field,Scrollbar,Graphic,Image,AudioClip,VideoClip";
    let script = format!(
        "repeat for each item k in \"{kinds}\"\n  do \"put the long id of the template\" & k & \" into t\"\n  put t\nend repeat\nput the name of the TEMPLATEFIELD"
    );
    let mut expected: Vec<String> = kinds
        .split(',')
        .map(|k| format!("the template{k}"))
        .collect();
    expected.push("the templateField".to_string());
    assert_eq!(run(&script), expected);
}

#[test]
fn create_gives_a_new_object_what_its_template_set() {
    // TPL-2, TPL-3: the properties that differ from the kind's defaults,
    // and the script, but not the name; reset goes back to the defaults.
    let out = run(r#"set the style of the templateButton to "checkbox"
set the menuMode of the templateButton to "pulldown"
set the name of the templateButton to "Template"
set the script of the templateButton to "on mouseUp" & return & "put 1" & return & "end mouseUp"
create button "A"
put the style of button "A" && the menuMode of button "A" && the short name of button "A"
put the number of lines of the script of button "A"
reset the templateButton
create button "B"
put the style of button "B" && "[" & the script of button "B" & "]"
set the style of the templateGraphic to "oval"
set the lineSize of the templateGraphic to 4
create graphic "G"
put the style of graphic "G" && the lineSize of graphic "G"
set the vScrollbar of the templateField to true
create field "F"
put the vScrollbar of field "F"
set the cantDelete of the templateCard to true
create card "Two"
put the cantDelete of this card
set the resizable of the templateStack to false
create stack "Other"
put the resizable of stack "Other""#);
    assert_eq!(
        out,
        [
            "checkbox pulldown A",
            "3",
            "standard []",
            "oval 4",
            "true",
            "true",
            "false"
        ]
    );
}

#[test]
fn reset_with_other_words_is_still_a_handler() {
    // TPL-2: only `reset the template...` is the command.
    let out = run("on reset pWhat\n  put \"reset\" && pWhat\nend reset\nreset 3");
    assert_eq!(out, ["reset 3"]);
}

#[test]
fn the_paint_settings_are_remembered_and_checked() {
    // PNT-4: global settings with OpenXTalk's defaults; `of` makes
    // `lineSize` and `filled` a graphic's own again.
    let out = run(
        r#"put the brush && the brushColor && the penColor && the lineSize && the filled && the polySides
set the brush to 12
set the penColor to "blue"
set the lineSize to 3
create graphic "G"
set the lineSize of graphic "G" to 7
put the brush && the penColor && the lineSize && the lineSize of graphic "G"
try
  set the brush to 0
catch e
  put e
end try
put the brush"#,
    );
    assert_eq!(
        out,
        [
            "8 255,255,255 0,0,0 1 true 4",
            "12 blue 3 7",
            "The brush is a whole number from 1 up, not \"0\"",
            "12"
        ]
    );
}

#[test]
fn the_loaded_extensions_are_the_registered_kinds() {
    // PRT-14: the identifiers of kinds declared with `kind "..."`.
    let out =
        run(r#"put "com.livecode.widget.svgpath" is among the lines of the loadedExtensions"#);
    assert_eq!(out, ["true"]);
}

#[test]
fn create_takes_any_expression_as_the_name() {
    // OBJ-44: as in LiveCode; the name ends at `in` or `as`.
    let out = run("put 3 into tN\n\
         create graphic \"Screen \" & tN\n\
         put the short name of it\n\
         create group \"G\"\n\
         create button \"a\" & \"b\" in group \"G\"\n\
         put the short name of the owner of button \"ab\"");
    assert_eq!(out, vec!["Screen 3", "G"]);
}

#[test]
fn lock_messages_leaves_a_parts_own_property_handlers() {
    // PRP-13: an SVG icon's iconPath is a setProp of its part definition;
    // to a script it is the widget's own property, so `lock messages`
    // doesn't stop it, as the Tools palette's disclosure triangles need.
    let script = r#"
create widget "Tri" as "com.livecode.widget.svgpath"
lock messages
set the iconPath of widget "Tri" to "M8,5 L18,12 L8,19 Z"
put the SVGPath of widget "Tri"
put the iconPath of widget "Tri"
unlock messages
"#;
    assert_eq!(
        run(script),
        vec!["M8,5 L18,12 L8,19 Z", "M8,5 L18,12 L8,19 Z"]
    );
}

#[test]
fn return_presses_the_default_button() {
    // BTN-8, as OXT-Beyond 9.7.1 does (observed 2026-12-11): the
    // defaultButton is the button whose default became true most recently
    // (setting it true again doesn't count), else the first in layer order;
    // HyperCard's default style doesn't make one. returnKey sends it
    // mouseUp; with none, Return does nothing.
    let script = r#"
create button "Cancel"
create button "OK"
create button "Save"
repeat with i = 1 to 3
  set the script of button i to "on mouseUp; put the short name of me; end mouseUp"
end repeat
put "[" & the defaultButton of this card & "]"
set the style of button "OK" to "default"
put "[" & the defaultButton of this card & "]"
send "returnKey" to this card
set the default of button "OK" to true
set the default of button "Save" to true
send "returnKey" to this card
set the default of button "OK" to true
put the short name of the defaultButton of this card
set the default of button "Save" to false
send "returnKey" to this card
"#;
    assert_eq!(run(script), vec!["[]", "[]", "Save", "Save", "OK"]);
}

#[test]
fn the_default_button_is_read_only() {
    // BTN-8.
    let script = r#"
try
  set the defaultButton of this card to "x"
catch e
  put "refused"
end try
"#;
    assert_eq!(run(script), vec!["refused"]);
}

#[test]
fn a_stack_lists_its_cards_names_and_ids() {
    // OBJ-46: in card order, one a line; an unnamed card's short name is
    // "card id N". A background lists the cards it is on. Neither can be set.
    let out = run(r#"
create stack "S"
go stack "S"
set the name of card 1 to "One"
create card
create background "Bg"
create card "Three"
put the cardNames of this stack
put the number of lines of the cardIDs of this stack && (line 1 of the cardIDs of this stack is the short id of card 1)
put the cardNames of background "Bg"
try
  set the cardNames of this stack to "x"
catch tError
  put tError
end try
"#);
    assert_eq!(
        out[0],
        format!(
            "One\ncard id {}\nThree",
            out[0]
                .lines()
                .nth(1)
                .unwrap_or("")
                .trim_start_matches("card id ")
        )
    );
    assert_eq!(out[1], "3 true");
    assert!(out[2].ends_with("Three"), "{out:?}");
    assert_eq!(out[3], "The cardnames of an object can't be changed");
}

#[test]
fn buttons_and_fields_have_openxtalks_control_properties() {
    // Defaults as OXT-Beyond gives them (observed 2026-12-12): FOC-1,
    // FOC-2, BTN-9 to BTN-14, FLP-1 to FLP-5; lockLoc and mark are short
    // forms (PRP-8).
    let out = run(r#"
create stack "S"
go stack "S"
create button "B"
create field "F"
create graphic "G"
create image "I"
put the traversalOn of button "B" && the traversalOn of field "F" && the traversalOn of graphic "G" && the traversalOn of image "I"
put the showFocusBorder of button "B" && the family of button "B" && the menuLines of button "B" && the autoArm of button "B" && the armBorder of button "B"
put the scrollbarWidth of field "F" && the showLines of field "F" && the autoTab of field "F" && the textDirection of field "F" && the dontSearch of field "F"
set the lockLoc of button "B" to true
put the lockLocation of button "B"
set the mark of this card to true
put the marked of this card
"#);
    assert_eq!(
        out,
        [
            "true true false false",
            "true 0 5 false true",
            "20 false false auto false",
            "true",
            "true"
        ]
    );
}

#[test]
fn a_button_shows_its_icon_once_it_has_one() {
    // BTN-9: showIcon follows the icon until a script sets it.
    let out = run(r#"
create stack "S"
go stack "S"
create button "B"
put the showIcon of button "B"
set the icon of button "B" to 1
put the showIcon of button "B"
set the showIcon of button "B" to false
put the showIcon of button "B"
"#);
    assert_eq!(out, ["false", "true", "false"]);
}

#[test]
fn buttons_of_one_family_act_as_a_set() {
    // BTN-11: setting one's hilite on turns the others' off, as in
    // OXT-Beyond (observed 2026-12-12); a button of another family, or of
    // none, is left alone. A click on one hilites it.
    let out = run(r#"
create stack "S"
go stack "S"
create button "A"
set the family of button "A" to 1
set the rect of button "A" to 10,10,60,30
create button "B"
set the family of button "B" to 1
set the rect of button "B" to 10,40,60,60
create button "C"
set the family of button "C" to 2
set the rect of button "C" to 100,10,150,30
create button "D"
set the rect of button "D" to 100,40,150,60
set the hilite of button "C" to true
set the hilite of button "D" to true
set the hilite of button "A" to true
put the hilite of button "A" && the hilite of button "B" && the hilite of button "C" && the hilite of button "D"
set the hilite of button "B" to true
put the hilite of button "A" && the hilite of button "B"
click at the loc of button "A"
put the hilite of button "A" && the hilite of button "B"
"#);
    assert_eq!(out, ["true false true true", "false true", "true false"]);
}

#[test]
fn find_leaves_out_fields_that_say_so() {
    // FLP-5: find skips a field whose dontSearch is true, unless it names it.
    let out = run(r#"
create stack "S"
go stack "S"
create field "Secret"
put "needle" into field "Secret"
set the dontSearch of field "Secret" to true
create card
create field "Open"
put "needle" into field "Open"
go card 1
find "needle"
put the short name of field (word 2 of the foundField) of this card
go card 1
find "needle" in field "Secret"
put the number of this card
"#);
    assert_eq!(out, ["Open", "1"]);
}

#[test]
fn a_script_can_ask_what_control_is_at_a_point_and_which_stack_was_clicked() {
    // EVT-15: controlAtLoc gives "control N", N its layer among the card's
    // controls, or empty; EVT-14: the clickStack is the long name of the
    // stack last clicked in, empty before any click.
    let out = run(r#"
create stack "S"
go stack "S"
put "[" & the clickStack & "]"
create button "A"
set the rect of button "A" to 10,10,60,30
create field "F"
set the rect of field "F" to 100,100,200,200
put controlAtLoc("20,20") && the short name of controlAtLoc("150,150") & "|" & controlAtLoc("300,300") & "|"
click at 20,20
put the clickStack
"#);
    assert_eq!(out, ["[]", "control 1 F||", "stack \"S\""]);
}

#[test]
fn the_inspector_shows_what_the_selected_objects_share_and_sets_them_all() {
    // IDE-5: xtPropertyInfo lists an object's properties by name as
    // written, type, and settable or not; the Inspector shows those all the
    // selected objects have, "(mixed)" where they differ, and a changed
    // value goes to every one. A read-only one is disabled.
    let out = run(r#"
create stack "S"
go stack "S"
create button "B"
create field "F"
set the itemDelimiter to tab
put line 1 of the xtPropertyInfo of button "B" && line 2 of the xtPropertyInfo of button "B"
put "family" is among the items of the xtPropertyInfo of button "B"
choose pointer tool
select button "B" and field "F"
xtShowInspector
put the label of stack "Inspector"
put field "n1" of stack "Inspector" && field "v1" of stack "Inspector" && the disabled of field "v2" of stack "Inspector"
put "10,10,90,40" into field "v3" of stack "Inspector"
xtInspectorSet the long id of field "v3" of stack "Inspector", "10,10,90,40"
put the rect of button "B" of stack "S" && the rect of field "F" of stack "S"
on later
  put field "v3" of stack "Inspector"
  select empty
  send "last" to this card in 1 tick
end later
on last
  put the number of controls of group "Rows" of stack "Inspector"
end last
set the rect of button "B" of stack "S" to 1, 2, 30, 40
set the rect of field "F" of stack "S" to 1, 2, 30, 40
send "later" to this card in 1 tick
"#);
    assert_eq!(out[0], "name\ttext\tsettable id\tinteger\treadonly");
    assert_eq!(out[2], "Inspector: 2 objects");
    assert_eq!(out[3], "name (mixed) true");
    assert_eq!(out[4], "10,10,90,40 10,10,90,40");
    // Told once the script is over, of a property and of the selection
    // (PUB-1): it doesn't ask.
    assert_eq!(out[5], "1,2,30,40");
    assert_eq!(out[6], "0");
}

#[test]
fn the_inspector_edits_by_type_checkboxes_choices_and_colors() {
    // IDE-23: a boolean is a checkbox, a property with choices (PRT-22) an
    // option menu, a color a swatch; each sets the property with no typing.
    let out = run(r#"
create stack "S"
go stack "S"
create button "B"
choose pointer tool
select button "B"
xtShowInspector
set the defaultStack to "Inspector"
set the itemDelimiter to tab
repeat with i = 1 to the number of lines of the cRows of group "Rows"
  put item 1 of line i of the cRows of group "Rows" into tName
  if tName is "visible" or tName is "style" or tName is "backColor" then put i into tRow[tName]
end repeat
put the cKind of control ("v" & tRow["visible"]) && the hilite of button ("v" & tRow["visible"])
put the cKind of control ("v" & tRow["style"]) && the label of button ("v" & tRow["style"]) && (line 1 of the text of button ("v" & tRow["style"]) is not empty)
put the cKind of control ("v" & tRow["backColor"])
set the hilite of button ("v" & tRow["visible"]) to false
send "mouseUp" to button ("v" & tRow["visible"])
put the visible of button "B" of stack "S"
send "menuPick checkbox" to button ("v" & tRow["style"])
put the style of button "B" of stack "S"
xtInspectorSet the long id of button ("v" & tRow["backColor"]), "255,0,0"
put the backColor of button "B" of stack "S" && the backColor of button ("v" & tRow["backColor"])
"#);
    assert_eq!(out[0], "check true");
    assert!(
        out[1].starts_with("menu ") && out[1].ends_with(" true"),
        "{}",
        out[1]
    );
    assert_eq!(out[2], "color");
    assert_eq!(out[3], "false");
    assert_eq!(out[4], "checkbox");
    assert_eq!(out[5], "255,0,0 255,0,0");
}

#[test]
fn the_inspector_opens_an_array_property_in_an_array_editor_and_applies_it() {
    // IDE-24: an array property's row says how many keys it has; its button
    // opens the Array Editor window, and Apply sets the array it shows.
    let out = run(r#"
create stack "S"
go stack "S"
create arrayEditor "A"
put 1 into tA["x"]
put 2 into tA["y"]
set the arrayData of arrayEditor "A" to tA
choose pointer tool
select arrayEditor "A"
xtShowInspector
set the defaultStack to "Inspector"
set the itemDelimiter to tab
repeat with i = 1 to the number of lines of the cRows of group "Rows"
  if item 1 of line i of the cRows of group "Rows" is "arrayData" then put i into tRow
end repeat
put the cKind of control ("v" & tRow) && the label of button ("v" & tRow)
send "mouseUp" to button ("v" & tRow)
put the text of arrayEditor "Tree" of stack "Array Editor"
put the arrayData of arrayEditor "Tree" of stack "Array Editor" into tB
put 3 into tB["z"]
set the arrayData of arrayEditor "Tree" of stack "Array Editor" to tB
send "mouseUp" to button "Apply" of stack "Array Editor"
put the keys of the arrayData of arrayEditor "A" of stack "S" into tKeys
sort lines of tKeys
replace return with comma in tKeys
put tKeys && the label of button ("v" & tRow) of stack "Inspector"
"#);
    assert_eq!(out[0], "array (2 keys) Edit…");
    assert_eq!(out[1], "  x\t1\n  y\t2");
    assert_eq!(out[2], "x,y,z (3 keys) Edit…");
}

// ----- standard properties not built yet warn (WRN-2, FN-5) -------------------

#[test]
fn setting_an_unbuilt_standard_property_warns_once_and_still_sets_it() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create image \"Car\"\nset the constantMask of image \"Car\" to 2\nset the constantMask of image \"Car\" to 3\nput the constantMask of image \"Car\"\nset the myOwnThing of image \"Car\" to 1",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["3"]);
    let about: Vec<&String> = host
        .warnings
        .iter()
        .filter(|w| w.contains("libreXTalk hasn't built"))
        .collect();
    assert_eq!(about.len(), 1, "{:?}", host.warnings);
    assert!(
        about[0].to_lowercase().contains("constantmask"),
        "{}",
        about[0]
    );
}

#[test]
fn the_colors_are_built_for_images_and_for_buttons() {
    // IMG-14, CLR-6, and WRN-2: a button's were warned about after they were
    // built (found 2027-01-01).
    let warned = |kind: &str| {
        let mut interp = Interpreter::new();
        let mut host = Capture::default();
        let script = format!("create {kind} \"X\"\nset the colors of {kind} \"X\" to \"red\"");
        // An image with no picture refuses them, which isn't the question.
        let _ = interp.run_source(&script, &mut host);
        host.warnings.iter().any(|w| w.contains("hasn't built yet"))
    };
    assert!(!warned("image"));
    assert!(!warned("button"));
}

#[test]
fn disabled_is_built_on_every_control_and_does_not_warn() {
    // PRT-17 and WRN-2: every kind of control, and a background, takes
    // disabled as the opposite of enabled; it isn't a custom property, so
    // the host isn't told it hasn't been built (it was, wrongly, when the
    // Align & Distribute palette disabled a menu button, 2026-12-22).
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"
repeat for each item tKind in "button,field,scrollbar,image,graphic,player,group"
  do "create" && tKind && quote & "X" & quote
  do "set the disabled of" && tKind && quote & "X" & quote && "to true"
  put tKind & ":" & value("the enabled of" && tKind && quote & "X" & quote) & "," & value("the disabled of" && tKind && quote & "X" & quote) & " " after tOut
end repeat
put the long id of this card into tCard
set the disabled of button "X" of tCard to false
put tOut & "button:" & the enabled of button "X" & "," & the customKeys of button "X"
"#,
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out,
        ["button:false,true field:false,true scrollbar:false,true image:false,true graphic:false,true player:false,true group:false,true button:true,"]
    );
    assert!(
        !host.warnings.iter().any(|w| w.contains("hasn't built yet")),
        "{:?}",
        host.warnings
    );
}

#[test]
fn nothing_on_the_unbuilt_list_is_built() {
    // WRN-2: when a property is built, it comes off the list.
    use crate::ast::ObjKind;
    let mut interp = Interpreter::new();
    let w = &mut interp.world;
    let stack = w.create_stack("S");
    let card = w.first_card(stack).unwrap();
    let mut ids = vec![stack, card];
    for k in [
        ObjKind::Button,
        ObjKind::Field,
        ObjKind::Graphic,
        ObjKind::Image,
        ObjKind::Scrollbar,
        ObjKind::Group,
        ObjKind::Part,
    ] {
        ids.push(w.create(k, "x", Some(card)));
    }
    let built: Vec<&str> = crate::interp::UNBUILT_PROPERTIES
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter(|name| ids.iter().any(|&id| !w.is_custom_prop(id, name)))
        .collect();
    assert!(built.is_empty(), "built now, take off the list: {built:?}");
}

#[test]
fn mouse_messages_carry_the_buttons_number() {
    // EVT-16: `click at` is the main button, 1; `mouse(3)` asks of the right.
    let out = run("create button \"B\"
set the rect of button \"B\" to 10,10,90,40
set the script of button \"B\" to \"on mouseDown n; put down && n; end mouseDown\" & return & \"on mouseUp n; put up && n; end mouseUp\" & return & \"on mouseRelease n; put released && n; end mouseRelease\"
click at 20,20
drag from 20,20 to 200,200
put mouse() && mouse(1) && mouse(3)");
    assert_eq!(out, ["down 1", "up 1", "down 1", "released 1", "up up up"]);
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.set_pointer(5, 5, false);
    interp.set_held_button(3);
    interp
        .run_source("put the mouse && mouse(2) && mouse(3)", &mut host)
        .unwrap();
    assert_eq!(host.out, ["up up down"]);
}

#[test]
fn drg_8_front_scripts_hear_a_drag_over_a_stack_being_edited() {
    // The edited stack's own handlers don't, and nothing does when no front
    // script asks.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"
create stack "From"
create button "B"
create button "Front"
set the script of button "Front" to "on dragMove; put the short name of the target; end dragMove"
create stack "To"
set the name of this card to "Page"
set the script of this card to "on dragMove; put 1; end dragMove; on dragEnter; put 2; end dragEnter"
palette stack "From"
go stack "To"
choose pointer tool
put the long id of this card
put the long id of button "B" of stack "From"
put the long id of button "Front" of stack "From"
"#,
            &mut host,
        )
        .unwrap();
    let ids = std::mem::take(&mut host.out);
    let card = &ids[0];
    let mut send = |interp: &mut Interpreter, message: &str| -> (bool, Vec<String>) {
        let heard = interp.heard(card, message);
        interp.send_event(card, message).unwrap();
        interp.run(&mut host).unwrap();
        (heard, std::mem::take(&mut host.out))
    };
    interp.press_before_drag(&ids[1]);
    assert_eq!(send(&mut interp, "dragMove"), (false, vec![]));
    let mut quiet = Capture::default();
    let insert = format!("insert script of {} into front", ids[2]);
    interp.run_source(&insert, &mut quiet).unwrap();
    assert_eq!(
        send(&mut interp, "dragMove"),
        (true, vec!["Page".to_string()])
    );
    assert_eq!(send(&mut interp, "dragEnter"), (false, vec![]));
}

#[test]
fn ide_27_a_part_is_dropped_only_into_a_stack_that_can_be_edited() {
    // The IDE's own palettes take none until made topLevel again.
    let out = run(r#"
create stack "Bar"
create button "B"
create stack "To"
create button "C"
choose browse tool
palette stack "Bar"
xtPlacePart the long id of button "C" of stack "To", the long id of button "B" of stack "Bar"
put (the result is empty) && the number of buttons of stack "Bar" && the tool
set the cantModify of stack "To" to true
put xtTakesParts(the long id of button "C" of stack "To")
set the cantModify of stack "To" to false
topLevel stack "Bar"
put xtTakesParts(the long id of button "B" of stack "Bar") && xtTakesParts(empty)
xtPlacePart the long id of button "C" of stack "To", the long id of button "B" of stack "Bar"
put the result into tNew
put the short name of tNew && the number of buttons of card 1 of stack "Bar" && the tool
put the short name of the selectedObject && the mode of stack "Bar""#);
    assert_eq!(
        out,
        [
            "true 1 browse tool",
            "false",
            "true false",
            "C 2 pointer tool",
            "C 1"
        ]
    );
}

#[test]
fn cpy_14_the_clipboards_unicode_is_its_text() {
    // As the maintainer's Unicode browser copies a glyph.
    let out = run(r#"
set the clipboardData["text"] to "予"
set the clipboardData["unicode"] to textEncode("予a", "utf-16")
put the clipboardData["text"] && the keys of the clipboardData
put the number of bytes of the clipboardData["unicode"]
put textDecode(the clipboardData["unicode"], "utf-16")
set the dragData["unicode"] to textEncode("é", "utf-16")
put the dragData["text"]"#);
    assert_eq!(out, ["予a text", "4", "予a", "é"]);
}

#[test]
fn wrn_2_a_fields_scroll_and_html_text_give_no_warning() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create field \"F\"\nset the scroll of field \"F\" to 30\nset the htmlText of field \"F\" to \"<p>a</p>\"\nput the vScroll of field \"F\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["30"]);
    assert!(host.warnings.is_empty(), "{:?}", host.warnings);
}

#[test]
fn enb_1_enable_and_disable_take_any_object() {
    let out = run(r#"
create button "B"
create group "Pager"
disable group "Pager"
disable button "B" -- as the maintainer's Unicode browser does
put the enabled of group "Pager" && the disabled of button "B"
enable group "Pager"; enable button "B" of this card
put the enabled of group "Pager" && the disabled of button "B"
set the script of button "B" to "on go2; disable me; put the enabled of me; end go2"
send "go2" to button "B"
on disable pWhat
  put "mine" && pWhat
end disable
disable 5"#);
    assert_eq!(out, ["false true", "true false", "false", "mine 5"]);
}

#[test]
fn cpy_13_a_control_copied_to_a_stack_goes_on_the_card_it_shows() {
    let out = run(r#"
create stack "To"
create card "Two"
create stack "From"
create button "B"
copy button "B" to stack "To"
put it is the long id of button "B" of card "Two" of stack "To"
put the number of buttons of card 1 of stack "To" && the number of buttons of stack "From"
try
  copy this card to card 1 of stack "To"
catch tError
  put tError
end try"#);
    assert_eq!(out[..2], ["true", "0 1"]);
    assert!(out[2].starts_with("Cards can be copied to a stack"));
}

#[test]
fn drg_11_a_cursor_a_script_sets_for_a_drag_stays_while_it_lasts() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let mut run = |interp: &mut Interpreter, script: &str| {
        host.out.clear();
        interp.run_source(script, &mut host).unwrap();
        host.out.pop().unwrap_or_default()
    };
    run(&mut interp, "create button \"B\"\ncreate button \"C\"");
    let [b, c] = ["B", "C"].map(|n| {
        let ask = format!(
            "put \"button id\" && the id of button \"{n}\" && \"of stack id\" && the id of this stack"
        );
        run(&mut interp, &ask)
    });
    let shown = |interp: &Interpreter| interp.drag_cursor().map(|v| v.text().to_string());
    // Set in dragStart: for the whole drag.
    interp.press_before_drag(&b);
    assert_eq!(shown(&interp), None);
    run(&mut interp, "set the cursor to watch");
    assert_eq!(shown(&interp).as_deref(), Some("watch"));
    // Over a control: only there.
    interp.drag_over(Some(&c), None);
    run(&mut interp, "set the cursor to hand");
    assert_eq!(shown(&interp).as_deref(), Some("hand"));
    interp.drag_over(Some(&c), Some(1));
    assert_eq!(shown(&interp).as_deref(), Some("hand"), "still over it");
    interp.drag_over(None, None);
    assert_eq!(shown(&interp).as_deref(), Some("watch"));
    // The next drag starts with none, but one a script keeps is shown.
    interp.press_before_drag(&b);
    assert_eq!(shown(&interp), None);
    run(
        &mut interp,
        "set the cursor to cross\nset the lockCursor to true",
    );
    interp.press_before_drag(&b);
    assert_eq!(shown(&interp).as_deref(), Some("cross"));
}

#[test]
fn a_drag_from_a_stack_carries_what_its_handler_gave_it() {
    // DRG-3 to DRG-5, as a backend runs one.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create button \"B\"\ncreate field \"F\"\nput abcdef into field \"F\"",
            &mut host,
        )
        .unwrap();
    let mut ask = |interp: &mut Interpreter, script: &str| {
        host.out.clear();
        interp.run_source(script, &mut host).unwrap();
        host.out.remove(0)
    };
    let button = ask(
        &mut interp,
        "put \"button id\" && the id of button \"B\" && \"of stack id\" && the id of this stack",
    );
    let field = ask(
        &mut interp,
        "put \"field id\" && the id of field \"F\" && \"of stack id\" && the id of this stack",
    );
    interp.press_before_drag(&button);
    assert!(!interp.drag_offered());
    ask(
        &mut interp,
        "set the allowableDragActions to \"move,copy\"; set the dragData[\"text\"] to \"hi\"; put 1",
    );
    assert!(interp.drag_offered());
    interp.drag_over(Some(&field), Some(3));
    assert_eq!(interp.drag_state(), (true, "move".to_string()));
    let chunk = ask(&mut interp, "put the dropChunk");
    assert!(chunk.starts_with("char 4 to 3 of field id "), "{chunk}");
    // A button takes nothing until a handler says so.
    interp.drag_over(Some(&button), None);
    assert!(!interp.drag_state().0);
    ask(&mut interp, "set the dragAction to \"copy\"; put 1");
    assert!(interp.drag_state().0);
    interp.refuse_drag();
    assert_eq!(
        ask(&mut interp, "put the dragAction && the dragDelta"),
        "none 4"
    );
    interp.end_drag();
    assert_eq!(
        ask(
            &mut interp,
            "put the dragSource & \"|\" & the dragData[\"text\"]"
        ),
        "|"
    );
}

#[test]
fn the_systems_clipboard_is_read_and_locked() {
    // CPY-5, CPY-6: "hi" in base64 is aGk=, "<b>" PGI+.
    let mut interp = Interpreter::new();
    let mut host = Capture {
        system_clipboard: Some("public.utf8-plain-text\taGk=\npublic.html\tPGI+".into()),
        ..Capture::default()
    };
    let run = |interp: &mut Interpreter, host: &mut Capture, script: &str| {
        host.out.clear();
        match interp.run_source(script, host) {
            Ok(_) => host.out.join("|"),
            Err(e) => e.message,
        }
    };
    let out = run(
        &mut interp,
        &mut host,
        "put the clipboard && the clipboardData[\"text\"] && the fullClipboardData[\"html\"]",
    );
    assert_eq!(out, "text hi <b>");
    assert!(run(&mut interp, &mut host, "put the rawClipboardData").contains("lock the clipboard"));
    let set =
        "set the rawClipboardData[\"public.utf8-plain-text\"] to textEncode(\"new\", \"UTF-8\")";
    let locked = format!("lock the clipboard\n{set}");
    assert!(run(&mut interp, &mut host, &locked).contains("Empty the clipboard first"));
    let out = run(
        &mut interp,
        &mut host,
        &format!(
            "lock the clipboard
put the number of lines of the keys of the rawClipboardData && the rawClipboardData[\"public.html\"]
set the rawClipboardData to empty
{set}
put the clipboardData[\"text\"]
unlock the clipboard"
        ),
    );
    assert_eq!(out, "2 <b>|new");
    assert_eq!(host.copied_text, ["new"]);
    // A script that ends with it locked doesn't leave it so.
    run(
        &mut interp,
        &mut host,
        "lock the clipboard\nset the clipboardData[\"text\"] to \"end\"",
    );
    assert_eq!(host.copied_text, ["new", "end"]);
    assert_eq!(
        run(&mut interp, &mut host, "put the lockClipboard"),
        "false"
    );
    // Nor does one that stops at an error.
    run(&mut interp, &mut host, "lock the clipboard\nthrow \"x\"");
    assert_eq!(
        run(&mut interp, &mut host, "put the lockClipboard"),
        "false"
    );
    // CPY-6: objects copied stay while the host says nothing was copied
    // since, and go when it does.
    let out = run(
        &mut interp,
        &mut host,
        "create button \"B\"\ncopy button \"B\"\nput the clipboard",
    );
    assert_eq!(out, "objects");
    host.system_clipboard = Some("marks\t\npublic.utf8-plain-text\taGk=".into());
    assert_eq!(run(&mut interp, &mut host, "put the clipboard"), "text");
}

#[test]
fn text_selected_in_a_field_is_copied_cut_and_pasted() {
    // CPY-7
    let out = run("create field \"F\"
put \"one two\" into field \"F\"
select word 1 of field \"F\"
copy
put the clipboardData[\"text\"]
select after field \"F\"
paste
put field \"F\"
select word 1 of field \"F\"
cut
put field \"F\" && \"[\" & the clipboardData[\"text\"] & \"]\"");
    assert_eq!(out, ["one", "one twoone", " twoone [one]"]);
}

#[test]
fn hypercards_edit_menu_items_use_the_clipboard() {
    // CPY-8
    let out = run("create field \"F\"
put \"one two\" into field \"F\"
doMenu \"Copy Text\"
select word 1 of field \"F\"
doMenu \"Cut Text\"
put field \"F\" && the clipboardData[\"text\"]
select after field \"F\"
doMenu \"Paste Button\"
doMenu Paste Text
put field \"F\"
create button \"B\"
select button \"B\"
doMenu \"Copy Button\"
put the clipboard
doMenu \"Paste Button\"
put the number of buttons
doMenu \"Clear Button\"
put the number of buttons");
    assert_eq!(out, [" two one", " twoone", "objects", "2", "1"]);
}

/// What copying everything on a card hands to other programs as text.
fn copied_svg(script: &str) -> String {
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(script, &mut host)
        .expect("runs");
    host.copied_text.pop().unwrap_or_default()
}

#[test]
fn copied_graphics_are_an_svg_picture_too() {
    // CPY-10
    let svg = copied_svg(
        "create graphic \"R\"
set the rect of graphic \"R\" to \"10,10,50,40\"
set the lineSize of graphic \"R\" to 2
set the foreColor of graphic \"R\" to \"red\"
set the backColor of graphic \"R\" to \"#00FF0080\"
copy graphic \"R\"",
    );
    assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"30\" viewBox=\"10 10 40 30\">"), "{svg}");
    assert!(svg.contains("<rect x=\"11\" y=\"11\" width=\"38\" height=\"28\" fill=\"#00FF00\" fill-opacity=\"0.5\" stroke=\"#FF0000\" stroke-width=\"2\""), "{svg}");
    // A path, fitted to its rect with plain numbers: an icon with no line
    // is filled with its foreColor, and arcs become curves.
    let svg = copied_svg(
        "create graphic \"P\"
set the SVGPath of graphic \"P\" to \"M0 0h10v10a5 5 0 0 1 -10 0z\"
set the lineSize of graphic \"P\" to 0
set the foreColor of graphic \"P\" to \"blue\"
set the rect of graphic \"P\" to \"0,0,20,60\"
copy graphic \"P\"",
    );
    assert!(svg.contains("<path d=\"M0 0 L20 0 L20 40 C20 "), "{svg}");
    assert!(svg.contains(" 0 40 Z\" fill=\"#0000FF\"/>"), "{svg}");
    // In a group, with what isn't a picture left out; only a button, none.
    let svg = copied_svg(
        "create graphic \"L\"
set the style of graphic \"L\" to \"line\"
set the points of graphic \"L\" to \"0,0\" & return & \"30,0\"
set the endArrow of graphic \"L\" to true
create button \"B\"
group graphic \"L\" and button \"B\"
copy group 1",
    );
    assert!(
        svg.contains("<g>\n<path d=\"M0 0 L30 0\" fill=\"none\""),
        "{svg}"
    );
    assert!(
        svg.contains("<path d=\"M26 -4 L36 0 L26 4 Z\" fill="),
        "{svg}"
    );
    assert_eq!(copied_svg("create button \"B\"\ncopy button \"B\""), "");
}

#[test]
fn several_objects_are_copied_and_cut_at_once() {
    // CPY-2
    let out = run("create button \"A\"
create field \"F\"
create graphic \"G\"
copy button \"A\" and field \"F\"
paste
put the number of buttons && the number of fields && the number of graphics
cut button \"A\" and graphic \"G\"
put the number of buttons && the number of graphics
paste
put the number of buttons && the number of graphics");
    assert_eq!(out, ["2 2 1", "1 0", "2 1"]);
}

#[test]
fn metacard_ide_forms_of_objects() {
    // MetaCard's IDE: `stack field "Name"` names a stack by a field's
    // text; `go inv`; a scrollbar's own numberFormat; `menuItem n of me`;
    // graphics keep their marker properties (defaults observed in
    // OXT-Beyond 2026-12-17), readable without `the`.
    let out = run(r#"
create field "Name"
put the short name of this stack into field "Name"
put there is a stack field "Name"
go inv stack field "Name"
create scrollbar "S"
set the numberFormat of scrollbar "S" to "0.00"
put the numberFormat of scrollbar "S"
create button "M"
set the style of button "M" to "menu"
put "a" & return & "b" into button "M"
set the script of button "M" to "on mouseUp" & return & "disable menuItem 2 of me" & return & "end mouseUp"
send "mouseUp" to button "M"
put line 2 of button "M"
create graphic "G"
put markerPoints of graphic "G" & "|" & the markerDrawn of graphic "G" & "|" & the markerLineSize of graphic "G""#);
    assert_eq!(out, vec!["true", "0.00", "(b", "|false|1"]);
}

#[test]
fn copy_and_cut_a_chunk_put_its_text_on_the_clipboard() {
    // CPY-12: MetaCard's Script Editor cuts a chunk of a field.
    let out = run(r#"
create field "F"
put "hello world" into field "F"
cut char 1 to 6 of field "F"
put field "F" & "|" & the clipboardData["text"]
copy word 1 of field "F"
put field "F" & "|" & the clipboardData["text"]"#);
    assert_eq!(out, vec!["world|hello ", "world|world"]);
}

#[test]
fn resolve_image_finds_what_an_icon_would_show() {
    // IMG-8, as OXT-Beyond 9.7.1 does (observed 2026-12-19): the object's
    // own stack first, then the others; empty in `it` when there is none.
    assert_eq!(
        run("create image \"Star\"
create stack \"Other\"
set the defaultStack to \"Other\"
create button \"B\"
resolve image \"star\" relative to button \"B\"
put it
create image \"Star\"
resolve image \"Star\" relative to button \"B\"
put it is the long id of image \"Star\"
resolve image id (the short id of image \"Star\") relative to button \"B\"
put it is the long id of image \"Star\"
resolve image id 9999 relative to button \"B\"
put \"[\" & it & \"]\""),
        [
            "image id 3 of card id 2 of stack \"Untitled\"",
            "true",
            "true",
            "[]"
        ]
    );
}

#[test]
fn prepare_image_checks_and_handlers_keep_their_names() {
    // IMG-7: `it` stays; a missing file is in the result. A handler named
    // as one of the image commands still works.
    assert_eq!(
        run("on export pX
  put \"mine\" && pX
end export
on prepare
  put \"ready\"
end prepare
create image \"Pic\"
put \"old\" into it
prepare image \"Pic\"
put it && (the result is empty)
prepare image file \"/no/such.png\"
put the result
export 5
prepare"),
        ["old true", "invalid URL: /no/such.png", "mine 5", "ready"]
    );
}

#[test]
fn the_librarys_private_helpers_are_its_own() {
    // HND-19: a library handler finds its private helper; a script doesn't.
    // The file isn't there, so import's helper ran and said so.
    assert_eq!(
        run("try
  import paint from file \"/no/such.png\"
catch tError
  put tError
end try
try
  put xtReadPicture(\"/no/such.png\")
catch tError
  put tError contains \"xtReadPicture\"
end try"),
        ["import: can't open file \"/no/such.png\"", "true"]
    );
    assert!(!Interpreter::new()
        .library_handlers()
        .iter()
        .any(|n| n == "xtReadPicture"));
}

#[test]
fn a_graphics_lines_have_dashes_ends_and_joins() {
    // GRC-31, from OpenXTalk's Dictionary.
    let out = run("create graphic \"G\"
put the capStyle of graphic \"G\" && the joinStyle of graphic \"G\" && the roundEnds of graphic \"G\" && (the dashes of graphic \"G\" is empty)
set the roundEnds of graphic \"G\" to false
put the capStyle of graphic \"G\" && the roundEnds of graphic \"G\"
set the capStyle of graphic \"G\" to \"Square\"
set the joinStyle of graphic \"G\" to \"MITER\"
set the dashes of graphic \"G\" to \"10, 2.5\"
put the capStyle of graphic \"G\" && the joinStyle of graphic \"G\" && the roundEnds of graphic \"G\" && the dashes of graphic \"G\"
set the dashes of graphic \"G\" to empty
put the dashes of graphic \"G\" is empty
repeat for each item p in \"capStyle flat,joinStyle sharp,miterLimit none,dashes -2,roundEnds 3\"
  try
    do \"set the\" && word 1 of p && \"of graphic 1 to\" && quote & word 2 of p & quote
  catch e
    put e
  end try
end repeat
set the miterLimit of graphic 1 to 0
set the dashes of graphic 1 to 0
put the miterLimit of graphic 1 && (the dashes of graphic 1 is empty)");
    assert_eq!(
        out,
        [
            "round round true true",
            "butt false",
            "square miter false 10,2.5",
            "true",
            "The capStyle is round, butt, or square, not \"flat\"",
            "The joinStyle is round, bevel, or miter, not \"sharp\"",
            "The miterLimit is a number of line widths, 1 or more, not \"none\"",
            "The dashes are lengths in pixels, 0 or more, with commas between, not \"-2\"",
            "The roundEnds is true or false, not \"3\"",
            "1 true",
        ]
    );
}

#[test]
fn every_control_has_an_ink_and_a_blend_level() {
    // PRT-19, with what OXT-Beyond does (observed 2026-12-20).
    let out = run("create button \"B\"
create image \"I\"
create group \"G\"
put the ink of button \"B\" && the blendLevel of image \"I\" && the ink of group \"G\" && the blendLevel of this stack
repeat for each item n in \"30,101,-5,2.6\"
  set the blendLevel of button \"B\" to n
  put the blendLevel of button \"B\" & comma after tAll
end repeat
put tAll
set the ink of image \"I\" to \"BLENDMULTIPLY\"
set the ink of group \"G\" to \"addpin\"
put the ink of image \"I\" && the ink of group \"G\"
try
  set the ink of image \"I\" to \"fancy\"
catch e
  put e
end try
try
  set the blendLevel of this stack to \"half\"
catch e
  put e
end try");
    assert_eq!(
        out,
        [
            "srcCopy 0 srcCopy 0",
            "30,100,0,3,",
            "blendMultiply addPin",
            "There is no ink \"fancy\". The usual one is srcCopy; others are blendMultiply, blendScreen, and blendDifference",
            "The blendLevel is a number from 0 (solid) to 100 (clear), not \"half\"",
        ]
    );
}

#[test]
fn a_group_with_a_scrollbar_keeps_its_scroll() {
    // SCL-3: vScroll and hScroll on a group, kept as a field's, with
    // scrollbarDrag when a script changes one; no warning, since built.
    let host = run_full(
        r#"
create group "G"
set the lockLoc of group "G" to true
set the rect of group "G" to 0,0,200,100
set the script of group "G" to "on scrollbarDrag; put dragged && the vScroll of me; end scrollbarDrag"
create button "Far" in group "G"
set the rect of button "Far" to 250,250,300,300
put the vScrollbar of group "G" && the vScroll of group "G"
set the vScrollbar of group "G" to true
set the vScroll of group "G" to 40
set the hScroll of group "G" to 5
put the vScroll of group "G" && the hScroll of group "G"
"#,
    );
    assert_eq!(host.out, ["false 0", "dragged 40", "dragged 40", "40 5"]);
    let unbuilt: Vec<&String> = host
        .warnings
        .iter()
        .filter(|w| w.contains("hasn't built"))
        .collect();
    assert!(unbuilt.is_empty(), "{unbuilt:?}");
}

#[test]
fn radio_buttons_in_a_group_act_as_one_set() {
    // GRP-4: hiliting one radio button in a group turns the group's other
    // radio buttons off, while radioBehavior is true (as at first);
    // checkboxes and buttons outside the group are left alone.
    let out = run(r#"
create button "Out"
set the style of button "Out" to "radioButton"
set the hilite of button "Out" to true
create group "G"
repeat with i = 1 to 3
  create button ("R" & i) in group "G"
  set the style of button ("R" & i) to "radioButton"
end repeat
create button "C" in group "G"
set the style of button "C" to "checkbox"
set the hilite of button "C" to true
put the radioBehavior of group "G"
set the hilite of button "R1" to true
set the hilite of button "R3" to true
put the hilite of button "R1" && the hilite of button "R3" && the hilite of button "C" && the hilite of button "Out"
set the radioBehavior of group "G" to false
set the hilite of button "R1" to true
put the hilite of button "R1" && the hilite of button "R3"
"#);
    assert_eq!(out, ["true", "false true true true", "true true"]);
}

#[test]
fn the_hilited_button_of_a_group() {
    // GRP-5: which of a group's buttons is hilited, by number, id, and
    // name; setting one hilites it and turns the others off; 0 turns all
    // off.
    let out = run(r#"
create group "G"
repeat with i = 1 to 3
  create button ("R" & i) in group "G"
  set the style of button ("R" & i) to "radioButton"
end repeat
put the hilitedButton of group "G" && (the hilitedButtonName of group "G" is empty)
set the hilitedButton of group "G" to 2
put the hilitedButton of group "G" && the hilitedButtonName of group "G" && (the hilitedButtonId of group "G" is the id of button "R2")
set the hilitedButtonName of group "G" to "R3"
put the hilite of button "R2" && the hilitedButton of group "G"
set the hilitedButtonId of group "G" to the id of button "R1"
put the hilitedButton of group "G"
set the hilitedButton of group "G" to 0
put the hilitedButton of group "G" && the hilitedButtonId of group "G"
"#);
    assert_eq!(out, ["0 true", "2 R2 true", "false 3", "1", "0 0"]);
    let err = run_err("create group \"G\"\nset the hilitedButton of group \"G\" to 4");
    assert!(err.message.contains("no button 4"), "{}", err.message);
}

#[test]
fn a_property_says_its_choices() {
    // PRT-22: `choices` in a declaration is the fourth item of
    // the xtPropertyInfo, for an IDE's menu; other values can still be set.
    let out = run(r#"
create button "B"
set the itemDelimiter to tab
repeat for each line tLine in the xtPropertyInfo of button "B"
  if item 1 of tLine is "menuMode" then put item 4 of tLine
  if item 1 of tLine is "label" then put the number of items of tLine
end repeat
set the textAlign of the templateField to "middle"
put the textAlign of the templateField
"#);
    assert_eq!(
        out,
        [
            "3",
            "pulldown,popup,option,comboBox,tabbed,cascade",
            "middle"
        ]
    );
}

#[test]
fn the_environment_viewer_tree_lists_stacks_cards_and_controls_with_their_ids() {
    // EVW-2: each main stack, its cards in order and its substacks; on a
    // card its own controls and backgrounds, a group holding its own;
    // keys sort as text (numbers with leading zeros) and have no commas,
    // which the arrayEditor joins paths with; each row's long id.
    let out = run(r#"
create stack "Env A"
create button "One"
create button "In"
create button "In2"
select button "In" and button "In2"
group
set the name of the last group to "G, with comma"
create card "Second"
create stack "Env B"
set the mainStack of stack "Env B" to "Env A"
put xtEnvironmentTree(false) into tTree
put the keys of tTree["stack" && quote & "Env A" & quote] into tKeys
sort lines of tKeys
replace return with "|" in tKeys
put tKeys
put the keys of tTree["stack" && quote & "Env A" & quote]["card 1"] into tKeys
sort lines of tKeys
replace return with "|" in tKeys
put tKeys
put tTree["stack" && quote & "Env A" & quote]["card 1"]["2 group" && quote & "G‚ with comma" & quote]["1 button" && quote & "In" & quote]
put tTree["stack" && quote & "Env A" & quote]["card 2" && quote & "Second" & quote]
set the itemDelimiter to tab
repeat for each line tLine in xtEnvironmentIds(false)
  if item 1 of tLine is "stack" && quote & "Env A" & quote & ",card 1,2 group" && quote & "G‚ with comma" & quote & ",2 button" && quote & "In2" & quote then put item 2 of tLine
end repeat
"#);
    assert_eq!(out[0], "card 1|card 2 \"Second\"|substack \"Env B\"");
    assert_eq!(out[1], "1 button \"One\"|2 group \"G‚ with comma\"");
    assert_eq!(out[2], "id 4");
    assert_eq!(out[3], "id 7, no controls");
    assert_eq!(
        out[4],
        "button id 5 of group id 6 of card id 2 of stack \"Env A\""
    );
}

#[test]
fn evw_7_the_environment_viewer_lists_and_describes_a_stacks_clips() {
    // EVW-7: a stack's audioClips and videoClips under "media", after its
    // cards; a WAV clip's samples, rate, length, and base note; another
    // file's kind and size; a clip can be deleted from there.
    let out = run(r#"
function le pN, pCount
  local t
  repeat pCount times
    put numToByte(pN mod 256) after t
    put pN div 256 into pN
  end repeat
  return t
end le
create stack "Env M"
create audioClip "Tone"
-- A mono 8-bit WAV of 11,025 samples at 22,050 a second, base note 72.
put "RIFF" & le(4 + 24 + 8 + 11025 + 1 + 44, 4) & "WAVEfmt " & le(16, 4) & le(1, 2) & le(1, 2) & le(22050, 4) & le(22050, 4) & le(1, 2) & le(8, 2) into tWav
put "data" & le(11025, 4) after tWav
repeat 11025 times
  put numToByte(128) after tWav
end repeat
put numToByte(0) after tWav
put "smpl" & le(36, 4) & le(0, 4) & le(0, 4) & le(45351, 4) & le(72, 4) & le(0, 4) & le(0, 4) & le(0, 4) & le(0, 4) & le(0, 4) after tWav
set the text of audioClip "Tone" to tWav
create videoClip "Intro"
set the text of videoClip "Intro" to numToByte(0) & numToByte(0) & numToByte(0) & numToByte(32) & "ftypisom"
put xtEnvironmentTree(false) into tTree
put the keys of tTree["stack" && quote & "Env M" & quote]["media"] into tKeys
sort lines of tKeys
replace return with "|" in tKeys
put tKeys
put xtEnvClipInfo(the long id of audioClip "Tone")
put xtEnvClipInfo(the long id of videoClip "Intro")
set the itemDelimiter to tab
repeat for each line tLine in xtEnvironmentIds(false)
  if item 1 of tLine ends with "media,1 audioClip" && quote & "Tone" & quote then put item 2 of tLine into tObj
end repeat
delete tObj
put the number of audioClips of stack "Env M"
"#);
    assert_eq!(out[0], "1 audioClip \"Tone\"|2 videoClip \"Intro\"");
    assert_eq!(
        out[1],
        "WAV, 11114 bytes\n8-bit, mono, 22050 samples a second, 0.5 seconds\nbase note 72"
    );
    assert_eq!(out[2], "MP4, 12 bytes");
    assert_eq!(out[3], "0");
}

#[test]
fn the_environment_viewer_shows_the_engine_side_and_a_message_path() {
    // EVW-3: libraries, front and back scripts, the part kinds loaded, and
    // the message path of an object, from the object to the engine.
    let out = run(r#"
create stack "Lib"
create stack "Env A"
create button "In"
create button "In2"
select button "In" and button "In2"
group
start using stack "Lib"
put xtEnvironmentInfo(the long id of button "In" of card 1 of stack "Env A") into tInfo
put the keys of tInfo["1 libraries (stacksInUse)"]
put the keys of tInfo["2 frontScripts"]
put "com.livecode.widget.treeview" is among the lines of the loadedExtensions
put the number of lines of xtMessagePathOf(the long id of button "In" of card 1 of stack "Env A")
put xtMessagePathOf(the long id of button "In" of card 1 of stack "Env A")
"#);
    assert_eq!(out[0], "1 Lib");
    assert_eq!(out[1], "(none)");
    assert_eq!(out[2], "true");
    assert_eq!(out[3], "7");
    assert_eq!(
        out[4],
        "button id 3 of group id 5 of card id 2 of stack \"Env A\"\ngroup id 5 of card id 2 of stack \"Env A\"\ncard id 2 of stack \"Env A\"\nstack \"Env A\"\nstack \"Lib\"\nthe standard library\nthe engine"
    );
}

// ----- short forms (SYN-4 to SYN-7) -------------------------------------------

#[test]
fn every_short_form_of_a_property_is_its_long_name() {
    // SYN-4, SYN-5: OpenXTalk's short forms, each in its `the propertyNames`
    // (OXT-Beyond, 2026-12-23): set the long name, read the short, and back.
    let pairs: &[(&str, &str, &str, &str)] = &[
        ("vis", "visible", "false", "btn \"b\""),
        ("inv", "invisible", "true", "btn \"b\""),
        ("hilite", "hilited", "true", "btn \"b\""),
        ("highlight", "hilited", "true", "btn \"b\""),
        ("highlite", "hilited", "true", "btn \"b\""),
        ("hilight", "hilited", "true", "btn \"b\""),
        ("highlighted", "hilited", "true", "btn \"b\""),
        ("hilighted", "hilited", "true", "btn \"b\""),
        ("highlited", "hilited", "true", "btn \"b\""),
        ("autohilight", "autoHilite", "false", "btn \"b\""),
        ("loc", "location", "100,100", "btn \"b\""),
        ("rect", "rectangle", "10,10,90,40", "btn \"b\""),
        ("botLeft", "bottomLeft", "20,60", "btn \"b\""),
        ("botRight", "bottomRight", "120,80", "btn \"b\""),
        ("accelKey", "acceleratorKey", "x", "btn \"b\""),
        ("accelText", "acceleratorText", "X", "btn \"b\""),
        ("accelMods", "acceleratorModifiers", "command", "btn \"b\""),
        ("lockLoc", "lockLocation", "true", "btn \"b\""),
        ("thumbPos", "thumbPosition", "30", "scrollbar \"sb\""),
        ("lineInc", "lineIncrement", "5", "scrollbar \"sb\""),
        ("pageInc", "pageIncrement", "20", "scrollbar \"sb\""),
        ("wmPlace", "windowManagerPlace", "false", "this stack"),
        ("bgBehavior", "backgroundBehavior", "true", "group \"g\""),
        ("itemDel", "itemDelimiter", ";", ""),
        ("lineDel", "lineDelimiter", ";", ""),
        ("columnDel", "columnDelimiter", ";", ""),
        ("rowDel", "rowDelimiter", ";", ""),
        ("penPat", "penPattern", "1", ""),
        ("explicitVars", "explicitVariables", "false", ""),
        ("preserveVars", "preserveVariables", "true", ""),
    ];
    for (short, long, value, of) in pairs {
        let of = if of.is_empty() {
            String::new()
        } else {
            format!(" of {of}")
        };
        let script = format!(
            "create button \"b\"\ncreate scrollbar \"sb\"\ncreate group \"g\"\n\
             set the {long}{of} to \"{value}\"\nput the {short}{of}\nput the {long}{of}\n\
             set the {short}{of} to \"{value}\"\nput the {long}{of}"
        );
        let out = run(&script);
        assert_eq!(out[0], *value, "the {short}{of} after setting the {long}");
        assert_eq!(out[1], *value, "the {long}{of}");
        assert_eq!(out[2], *value, "the {long}{of} after setting the {short}");
    }
}

#[test]
fn invisible_is_the_opposite_of_visible() {
    // SYN-4: only visible is kept, as PRT-17 keeps only enabled.
    let out = run("create button \"b\"
set the inv of button \"b\" to true
put the visible of button \"b\" && the vis of button \"b\"
show button \"b\"
put the invisible of button \"b\"
put \"invisible\" is among the keys of the customProperties of button \"b\"");
    assert_eq!(out, ["false false", "false", "false"]);
}

#[test]
fn the_num_of_an_object_is_its_number() {
    let out = run("create button \"a\"\ncreate button \"b\"\nput the num of button \"b\"");
    assert_eq!(out, ["2"]);
}

#[test]
fn the_owner_is_its_abbreviated_name_and_has_the_name_forms() {
    // SYN-7, observed in OXT-Beyond 2026-12-23: `the owner` of a button on
    // a card with no name is `card id 1002`; `the long owner` adds the
    // stack; `short` and `abbr` give the short and abbreviated names.
    let out = run(r#"
create stack "S"
go stack "S"
create button "b"
put the owner of btn "b"
put the short owner of btn "b"
put the abbr owner of btn "b"
put the abbrev owner of btn "b"
put the abbreviated owner of btn "b"
put the long owner of btn "b"
put the owner of this card
put the short owner of this card
put the long owner of this card
put the name of the owner of btn "b"
create group "g"
create button "c" in group "g"
put the owner of btn "c"
put the long id of the owner of btn "c"
create stack "T"
go stack "T"
put the long id of the owner of button "b" of card 1 of stack "S"
put the short name of the owner of the owner of button "b" of card 1 of stack "S"
"#);
    assert_eq!(
        out,
        [
            "card id 2",
            "card id 2",
            "card id 2",
            "card id 2",
            "card id 2",
            "card id 2 of stack \"S\"",
            "stack \"S\"",
            "S",
            "stack \"S\"",
            "card id 2",
            "group \"g\"",
            "group id 4 of card id 2 of stack \"S\"",
            // An owner used as an object is found itself, from any stack.
            "card id 2 of stack \"S\"",
            "S",
        ]
    );
}

#[test]
fn the_name_and_id_forms_match_openxtalk() {
    // NAM-1, checked against OXT-Beyond on 2026-12-23 for a button, a
    // card with no name, and a stack not saved yet.
    let out = run(r#"
create stack "S"
go stack "S"
create button "b"
put the name of btn "b"
put the short name of btn "b"
put the abbr name of btn "b"
put the long name of btn "b"
put the id of btn "b"
put the short id of btn "b"
put the abbr id of btn "b"
put the long id of btn "b"
put the name of this card
put the short name of this card
put the long name of this card
put the long id of this card
put the name of this stack
put the short name of this stack
put the long name of this stack
"#);
    assert_eq!(
        out,
        [
            "button \"b\"",
            "b",
            "button \"b\"",
            "button \"b\" of card id 2 of stack \"S\"",
            "3",
            "3",
            "button id 3",
            "button id 3 of card id 2 of stack \"S\"",
            "card id 2",
            "card id 2",
            "card id 2 of stack \"S\"",
            "card id 2 of stack \"S\"",
            "stack \"S\"",
            "S",
            "stack \"S\"",
        ]
    );
}

#[test]
fn hypercard_pictures_are_not_parts() {
    // MHC-15: a HyperCard card's picture is an image marked hcPicture. It
    // isn't counted or numbered among the parts, a click goes through it
    // to the card, and the card's showPict, or `show card picture`, shows
    // and hides it.
    let out = run(r#"
create stack "S"
go stack "S"
set the script of this card to "on mouseUp" & return & "put the name of the target" & return & "end mouseUp"
create image "Picture"
set the rect of image "Picture" to 0,0,200,200
set the hcPicture of image "Picture" to true
create button "B"
set the rect of button "B" to 300,10,350,30
put the number of images && the number of parts && the layer of button "B" && the number of button "B"
click at 50,50
put the showPict of this card && the visible of image "Picture"
hide card picture
put the showPict of this card && the visible of image "Picture"
show picture of this card
put the visible of image "Picture"
set the showPict of this card to false
put the visible of image "Picture"
show cd picture
put the visible of image "Picture"
"#);
    assert_eq!(
        out,
        [
            "0 1 1 1",
            "card id 2",
            "true true",
            "false false",
            "true",
            "false",
            "true",
        ]
    );
}

// PRP-14: the customKeys and customProperties list and replace only the
// properties a script made up.
#[test]
fn custom_keys_list_only_a_script_s_own_properties() {
    let script = r#"
create button "B"
set the uScore of button 1 to 5
set the uName of button 1 to "Ann"
set the textAlign of button 1 to "left"
put the customKeys of button 1
put the customKeys of this card & "|"
put the userProperties of button 1
"#;
    assert_eq!(run(script), vec!["uname\nuscore", "|", "uname\nuscore"]);
}

#[test]
fn setting_the_custom_keys_keeps_listed_values_and_drops_the_rest() {
    let script = r#"
create button "B"
set the uScore of button 1 to 5
set the uName of button 1 to "Ann"
set the textAlign of button 1 to "left"
set the customKeys of button 1 to "uScore" & return & "uLevel"
put the customKeys of button 1
put the uScore of button 1
put the uName of button 1 & "|"
put the textAlign of button 1
set the customKeys of button 1 to empty
put the customKeys of button 1 & "|"
"#;
    assert_eq!(run(script), vec!["ulevel\nuscore", "5", "|", "left", "|"]);
}

#[test]
fn the_custom_properties_are_an_array_read_and_set_whole() {
    let script = r#"
create button "B"
set the uScore of button 1 to 5
put the customProperties of button 1 into tProps
put tProps["uScore"]
put empty into tNew
put 3 into tNew["uColor"]
set the customProperties of button 1 to tNew
put the customKeys of button 1
put the uColor of button 1
put the uScore of button 1 & "|"
"#;
    assert_eq!(run(script), vec!["5", "ucolor", "3", "|"]);
}

#[test]
fn a_built_in_property_can_t_be_a_custom_key() {
    assert!(
        run_err("create button \"B\"\nset the customKeys of button 1 to \"rect\"")
            .message
            .contains("built-in")
    );
    assert!(
        run_err("create button \"B\"\nset the customProperties of button 1 to \"x\"")
            .message
            .contains("array")
    );
}

// PRP-16 (observed in OXT-Beyond 9.7.1, 2026-12-26): custom property sets,
// step for step; there names keep their case, and an array put whole in a
// property can't be read by key (9).
#[test]
fn prp_16_custom_property_sets() {
    let script = r#"
create button "b"
set the cPlain of button "b" to 1
set the uSet["Key"] of button "b" to 5
put "1:" && the uSet["key"] of button "b" && "[" & the customPropertySets of button "b" & "] [" & the customPropertySet of button "b" & "]"
put "2: [" & the customKeys of button "b" & "] [" & the customKeys["uSet"] of button "b" & "]"
set the customPropertySet of button "b" to "USET"
put "3: [" & the customPropertySet of button "b" & "] [" & the customKeys of button "b" & "]" && the key of button "b" && "plain [" & the cPlain of button "b" & "]"
set the cNew of button "b" to 9
set the uTwo["z"] of button "b" to 3
put "4:" && the uSet["cNew"] of button "b" && the uTwo["z"] of button "b"
set the customPropertySet of button "b" to empty
put "5: [" & the cNew of button "b" & "] [" & the customKeys of button "b" & "]"
put 7 into tA["x"]
set the customProperties["uThree"] of button "b" to tA
put "6:" && the uThree["x"] of button "b" && replaceText(the customPropertySets of button "b", return, ",")
set the customKeys["uThree"] of button "b" to "x" & return & "w"
put "7:" && replaceText(the customKeys["uThree"] of button "b", return, ",")
set the customPropertySets of button "b" to "uTwo" & return & "uFour"
put "8:" && replaceText(the customPropertySets of button "b", return, ",") && "[" & the uSet["key"] of button "b" & "]"
set the uArr of button "b" to tA
put "9:" && replaceText(the customKeys of button "b", return, ",") && the uArr["x"] of button "b"
set the customPropertySets of button "b" to empty
put "10: [" & the customPropertySets of button "b" & "]" && replaceText(the customKeys of button "b", return, ",")
"#;
    assert_eq!(
        run(script),
        vec![
            "1: 5 [uset] []",
            "2: [cplain] [Key]",
            "3: [uset] [Key] 5 plain []",
            "4: 9 3",
            "5: [] [cplain]",
            "6: 7 uThree,utwo,uset",
            "7: x,w",
            "8: uTwo,uFour []",
            "9: cplain,uarr 7",
            "10: [] cplain,uarr",
        ]
    );
}

// PRP-14: a gradient and a shadow are the engine's, not a script's own.
#[test]
fn custom_keys_leave_out_gradients_and_effects() {
    let out = run("create graphic \"G\"\nset the dropShadow[\"size\"] of graphic 1 to 5\nset the fillGradient[\"type\"] of graphic 1 to \"radial\"\nset the uMine of graphic 1 to 1\nput the customKeys of graphic 1 && \"[\" & the customPropertySets of graphic 1 & \"]\"");
    assert_eq!(out, vec!["umine []"]);
}

#[test]
fn prp_16_what_cant_be_a_set() {
    for wrong in [
        "set the customPropertySet of button 1 to \"rect\"",
        "set the customProperties[\"uSet\"] of button 1 to \"x\"",
    ] {
        run_err(&format!("create button \"B\"\n{wrong}"));
    }
    // A copy has the sets too.
    let out = run("create button \"B\"\nset the uSet[\"k\"] of button 1 to 5\nclone button 1\nput the uSet[\"k\"] of button 2 && the customPropertySets of button 2");
    assert_eq!(out, vec!["5 uset"]);
}

#[test]
fn set_6_hypercards_globals_are_kept_for_its_stacks() {
    let script = r#"
put the pattern && the powerKeys && the dragSpeed && the editBkgnd && the userModify
set the pattern to 3
set powerKeys to false
set the dragSpeed to 125
set the editBkgnd to true
set userModify to false
put the pattern && the powerKeys && the dragSpeed && the editBackground && the userModify
"#;
    assert_eq!(
        run(script),
        vec!["12 true 0 false true", "3 false 125 true true"]
    );
    assert!(run_err("set the pattern to 41").message.contains("pattern"));
    assert!(run_err("set the userModify to maybe")
        .message
        .contains("userModify"));
}

/// SET-7: MetaCard's and OXT's timing settings, with OXT's defaults, so
/// a stack's openCard that sets them runs (the maintainer's sprite stack,
/// 2026-12-24); each is checked as OXT's Dictionary gives it.
#[test]
fn set_7_timing_settings_are_kept() {
    let script = r#"
put the moveSpeed && the typingRate && the syncRate && the repeatRate && the repeatDelay
set the moveSpeed to 400
set the typingRate to 30
set the syncRate to 12
set the repeatRate to -1
set the repeatDelay to 10
put the moveSpeed && the typingRate && the syncRate && the repeatRate && the repeatDelay
"#;
    assert_eq!(run(script), vec!["200 100 20 50 5", "400 30 12 -1 10"]);
    assert!(run_err("set the syncRate to 0")
        .message
        .contains("syncRate"));
    assert!(run_err("set the repeatDelay to -5")
        .message
        .contains("repeatDelay"));
}

/// MOV-3: with no time, `move` goes at the moveSpeed's pixels a second;
/// at 0 it is there at once, in one step.
#[test]
fn mov_3_move_goes_at_the_move_speed() {
    let script = r#"
create button "B"
set the loc of button "B" to 100,100
set the moveSpeed to 0
move button "B" to 300,100
put the loc of button "B"
set the moveSpeed to 600
move button "B" to 300,400
put the loc of button "B"
"#;
    assert_eq!(run(script), vec!["300,100", "300,400"]);
}

/// SCL-7: what a scrolled group shows at a point is found there, as
/// OXT-Beyond 9.7.1 does (observed 2027-01-02), and nothing of it outside
/// its rect. The maintainer's drum grid draws notes with it.
#[test]
fn scl_7_a_point_in_a_scrolled_group_finds_what_is_shown_there() {
    let out = run(r#"create stack "S"
create group "G"
set the lockLocation of group "G" to true
set the rect of group "G" to 50,50,250,150
create button "A" in group "G"
set the rect of button "A" to 60,60,120,80
create button "B" in group "G"
set the rect of button "B" to 60,200,120,220
set the script of button "B" to "on mouseUp; put clicked; end mouseUp"
set the vScrollbar of group "G" to true
on look pAt
  local tFound
  put controlAtLoc(pAt) into tFound
  if tFound is not empty then put the short name of tFound into tFound
  put pAt & ":" && tFound
end look
look "70,70"
look "70,210"
-- As far as it goes: 74.
set the vScroll of group "G" to 100
look "70,70"
look "70,136"
look "70,210"
click at 70,136
create group "Outer"
create button "Below" in group "Outer"
set the rect of button "Below" to 60,300,120,320
look "70,310""#);
    assert_eq!(
        out,
        [
            "70,70: A",
            "70,210: ",
            "70,70: ",
            "70,136: B",
            "70,210: ",
            "clicked",
            "70,310: Below"
        ]
    );
}

/// SCL-8 and SCL-9: a script reads and sets a part's place where it shows,
/// and a group scrolls no further than its end, both as OXT-Beyond 9.7.1
/// does (observed 2027-01-02).
#[test]
fn scl_8_the_places_of_a_scrolled_groups_parts_are_where_they_show() {
    let out = run(r#"create stack "S"
create group "G"
set the lockLocation of group "G" to true
set the rect of group "G" to 50,50,250,150
create button "A" in group "G"
set the rect of button "A" to 60,60,120,80
create group "Inner" in group "G"
create button "B" in group "Inner"
set the rect of button "B" to 60,300,120,320
create graphic "L" in group "G"
set the style of graphic "L" to "polygon"
set the points of graphic "L" to "70,100" & cr & "90,130"
set the margins of group "G" to 4
put the formattedHeight of group "G" into tHigh
set the vScroll of group "G" to 40
put the rect of button "A" && the loc of button "B" && the bottom of button "B"
put line 2 of the points of graphic "L" && the effective top of button "B"
put the width of button "B" && (the formattedHeight of group "G" is tHigh)
set the vScroll of group "G" to 10
put the rect of group "G" && the short name of controlAtLoc(the loc of button "A")
set the vScroll of group "G" to 40
set the top of button "B" to 100
put the top of button "B" && the vScroll of group "G"
set the points of graphic "L" to "70,60" & cr & "90,90"
put line 1 of the points of graphic "L"
set the vScroll of group "G" to 0
put the top of button "B" && line 1 of the points of graphic "L"
set the bottom of button "B" to 320
set the vScroll of group "G" to 9999
put the vScroll of group "G" && the bottom of button "B"
set the vScroll of group "G" to -20
put the vScroll of group "G"
set the unboundedVScroll of group "G" to true
set the vScroll of group "G" to 9999
put the vScroll of group "G""#);
    assert_eq!(
        out,
        [
            "60,20,120,40 90,270 280",
            "90,90 260",
            "60 true",
            "50,50,250,150 A",
            "100 40",
            "70,60",
            "140 70,100",
            // The end is the inner group's, with the margins of both.
            "178 142",
            "0",
            "9999"
        ]
    );
}

/// EVT-24: flushEvents always returns empty, and leaves the messages sent
/// in a time alone.
#[test]
fn evt_24_flush_events_returns_empty() {
    let script = r#"
put "[" & flushEvents("all") & "]"
get flushEvents("mouseUp")
put "[" & it & "]"
"#;
    assert_eq!(run(script), vec!["[]", "[]"]);
}

#[test]
fn psh_1_push_card_and_pop_card_go_back_in_reverse_order() {
    let script = r#"
create card
create card
set the name of card 1 to "One"
set the name of card 2 to "Two"
set the name of card 3 to "Three"
go to card "One"
push card
go to card "Two"
push this card
push card "Three"
go to card "One"
pop card
put the short name of this card
pop card
put the short name of this card
pop card
put the short name of this card
"#;
    assert_eq!(run(script), vec!["Three", "Two", "One"]);
}

#[test]
fn psh_2_pop_card_into_a_container_puts_the_long_id_and_stays() {
    let script = r#"
create card
set the name of card 2 to "Two"
push card 2
push card 1
put "x" into tList
pop card into tFirst
pop card after tList
put the number of this card
put tFirst is the long id of card 1
put tList is "x" & the long id of card "Two"
"#;
    assert_eq!(run(script), vec!["2", "true", "true"]);
}

#[test]
fn psh_3_popping_with_nothing_pushed_is_an_error_and_push_stays_a_handler_name() {
    let err = run_err("pop card");
    assert!(err.message.contains("nothing pushed"), "{}", err.message);
    // Without a card next, `push` and `pop` are a script's own handlers.
    let script = "set the script of this stack to \"on push x\" & return & \"put x\" & return & \"end push\"\npush 5";
    assert_eq!(run(script), vec!["5"]);
}

#[test]
fn psh_4_recent_card_is_the_card_shown_before_this_one() {
    let script = r#"
create card
create card
set the name of card 2 to "Two"
go to card 1
go to card "Two"
go to card 3
put the short name of recent card
push recent cd
push first card
pop card
put the number of this card
pop cd
put the short name of this card
go recent card
put the number of this card
"#;
    assert_eq!(run(script), vec!["Two", "1", "Two", "1"]);
    assert!(run_err("put the long id of recent card")
        .message
        .contains("no recent card"));
}

#[test]
fn lck_3_the_lockscreen_can_be_set_as_lock_screen_does() {
    let script = "set the lockScreen to true\nput the lockScreen\nset lockScreen to false\nput the lockScreen";
    assert_eq!(run(script), vec!["true", "false"]);
}

#[test]
fn shc_1_show_cards_flips_through_them_as_oxt_does() {
    // The same steps as run in OXT-Beyond 9.7.1 on 2026-12-24, which gave
    // these logs and cards exactly.
    let script = r#"
global gLog
put "on openCard; global gLog; put the number of this card & " & quote & "o " & quote & " after gLog; end openCard" into tOpen
put "on closeCard; global gLog; put the number of this card & " & quote & "c " & quote & " after gLog; end closeCard" into tClose
lock messages
create card
create card
create card
repeat with i = 1 to 4
  set the script of card i to tOpen & return & tClose
end repeat
go to card 2
unlock messages
put empty into gLog
show all cards
put gLog & "now on" && the number of this card
put empty into gLog
show 2 cards
put gLog & "now on" && the number of this card
set the marked of card 1 to true
set the marked of card 3 to true
put empty into gLog
show marked cards
put gLog & "now on" && the number of this card
put empty into gLog
show 0 cards
put gLog & "now on" && the number of this card
"#;
    assert_eq!(
        run(script),
        vec![
            "2c 3o 3c 4o 4c 1o 1c 2o now on 2",
            "2c 3o 3c 4o now on 4",
            "4c 1o 1c 3o now on 3",
            "now on 3"
        ]
    );
    // Still the object form: `show button 1`.
    assert_eq!(
        run("create button\nhide button 1\nshow button 1\nput the visible of button 1"),
        ["true"]
    );
}

#[test]
fn go_5_close_card_runs_while_the_card_left_is_still_this_card() {
    let script = r#"
create card
set the script of card 1 to "on closeCard; put the number of this card; end closeCard"
set the script of card 2 to "on openCard; put the number of this card; end openCard"
go to card 1
go to card 2
lock messages
go to card 1
put the number of this card
"#;
    // As OXT-Beyond 9.7.1 (2026-12-24): closeCard on card 1 sees card 1;
    // with messages locked the card still changes.
    assert_eq!(run(script), vec!["1", "2", "1"]);
}

#[test]
fn hcw_1_chunk_words_name_variables_in_hypercard_stacks() {
    // HyperCard read words by where they stand, so its scripts name
    // variables `line` (`go cd LINE`, as StackHack's do). OXT-Beyond 9.7.1
    // doesn't compile even `put 2 into LINE` (2026-12-24), so this is only
    // for a stack with HyperCard's addressing.
    let script = r#"
create field
put "hi" into field 1
create card
set the name of card 2 to "two"
set the hcAddressing of this stack to true
set the script of this stack to "on t" & return & "put 2 into LINE" & return & "go cd LINE" & return & "put the short name of this card" & return & "put line 2 of (1 & return & 2)" & return & "put 1 into LINE" & return & "put card field LINE of card 1" & return & "end t"
t
set the hcAddressing of this stack to false
try
  set the script of this stack to "on u" & return & "go cd LINE" & return & "end u"
catch e
  put "plain stack: an error"
end try
"#;
    assert_eq!(run(script), vec!["two", "2", "hi", "plain stack: an error"]);
}

#[test]
fn a_new_button_without_a_name_says_what_it_is() {
    // BTN-20 (maintainer, 2026-12-26)
    let out = run(r#"
function L
  return "[" & the label of the last button & "]"
end L
create button
put L()
set the default of the last button to true
put L()
set the style of the last button to "checkbox"
put L()
set the style of the last button to "radioButton"
put L()
set the style of the last button to "menu"
set the menuMode of the last button to "pulldown"
put L()
set the menuMode of the last button to "popup"
put L()
set the menuMode of the last button to "option"
put L()
set the style of the last button to "standard"
set the name of the last button to "OK"
put L() && the short name of the last button
set the style of the last button to "checkbox"
put L()
create button
set the label of the last button to "Mine"
set the style of the last button to "checkbox"
set the name of the last button to "B"
put L()
create button "Named"
put L()
set the label of the templateButton to "Template"
create button
put L()
set the style of the last button to "checkbox"
put L()
reset the templateButton
set the default of the templateButton to true
create button
put L()
reset the templateButton
part Big extends button
end part
create Big
put L()
create svgIcon
put the iconPresetName of it
"#);
    assert_eq!(
        out,
        [
            "[Button]",
            "[Default]",
            "[Check Box]",
            "[Radio Button]",
            "[Menu]",
            "[Popup]",
            "[]",
            "[] OK",
            "[]",
            "[Mine]",
            "[]",
            "[Template]",
            "[Template]",
            "[Default]",
            "[]",
            "Star"
        ]
    );
}

#[test]
fn ide_25_the_inspector_is_told_every_property_a_script_can_set() {
    // Each property listed as settable can be set to what it is, and what
    // the engine keeps without a declaration is listed too.
    let out = run(r#"
create stack "S"
go stack "S"
create button "B"
create field "F"
create graphic "G"
create image "I"
create player "P"
create scrollbar "R"
create audioClip "A"
create videoClip "V"
create button "In"
group button "In"
put the long id of stack "S" & cr & the long id of card 1 of stack "S" & cr & the long id of group 1 into tObjs
put cr & the long id of button "B" & cr & the long id of field "F" & cr & the long id of graphic "G" after tObjs
put cr & the long id of image "I" & cr & the long id of player "P" & cr & the long id of scrollbar "R" after tObjs
put cr & the long id of audioClip "A" & cr & the long id of videoClip "V" after tObjs
set the itemDelimiter to tab
repeat for each line tObj in tObjs
  put the xtPropertyInfo of tObj into tInfo
  put empty into tNames
  repeat for each line tLine in tInfo
    put item 1 of tLine into tName
    if tName is among the lines of tNames then put "twice:" && tName
    put tName & cr after tNames
    if item 3 of tLine is "readonly" or tName is "name" or tName is "title" then next repeat
    try
      do "put the" && tName && "of tObj into tValue"
      do "set the" && tName && "of tObj to tValue"
    catch tError
      put word 1 of tObj && tName & ":" && tError
    end try
  end repeat
  if "behavior" is not among the lines of tNames then put "no behavior:" && tObj
  if "customProperties" is not among the lines of tNames then put "no customProperties:" && tObj
end repeat
function has pObj, pWanted
  set the itemDelimiter to tab
  repeat for each line tLine in the xtPropertyInfo of pObj
    if item 1 of tLine is pWanted then return item 2 to 3 of tLine
  end repeat
  return "missing"
end has
put has(the long id of audioClip "A", "filename") & "," & has(the long id of audioClip "A", "text") & "," & has(the long id of audioClip "A", "rect")
put has(the long id of field "F", "vScrollbar") & "," & has(the long id of button "B", "text") & "," & has(the long id of button "B", "dropShadow")
put has(the long id of graphic "G", "fillGradient") & "," & has(the long id of graphic "G", "backGradient") & "," & has(the long id of player "P", "duration")
"#);
    assert_eq!(
        out,
        [
            "file\tsettable,data\tsettable,missing",
            "boolean\tsettable,lines\tsettable,array\tsettable",
            "array\tsettable,missing,integer\treadonly"
                .replace("integer", "number")
                .as_str(),
        ]
    );
}

#[test]
fn ide_25_the_inspector_shows_and_edits_what_cant_be_selected() {
    // A clip, a stack, or a card is given to it; text of several lines and
    // arrays are edited in windows of their own.
    let out = run(r#"
create stack "S"
go stack "S"
create audioClip "A"
create button "B"
function row pName
  repeat with i = 1 to the number of lines of the cRows of group "Rows" of stack "Inspector"
    if the cProp of control ("v" & i) of stack "Inspector" is pName then return i
  end repeat
end row
put the long id of button "B" into tB
xtInspectObject the long id of audioClip "A"
put the label of stack "Inspector"
put field ("v" & row("name")) of stack "Inspector" && the label of button ("v" & row("text")) of stack "Inspector"
xtInspectorSet the long id of field ("v" & row("filename")) of stack "Inspector", "a.wav"
put the filename of audioClip "A" of stack "S"
xtInspectObject the long id of stack "S"
put the label of stack "Inspector"
xtInspectObject tB
put the label of stack "Inspector"
set the text of tB to "one" & cr & "two"
xtInspect
put row("text") into n
put field ("v" & n) of stack "Inspector" && the lockText of field ("v" & n) of stack "Inspector"
xtInspectorMore the long id of button ("b" & n) of stack "Inspector"
put cr & "three" after field "Lines" of stack "Property Text"
xtInspectorApplyText
put the number of lines of the text of tB
xtInspectorArray the long id of button ("v" & row("dropShadow")) of stack "Inspector"
xtInspectorPutKey "size", 9
xtInspectorApplyArray
put the dropShadow["size"] of tB
xtInspectorArray the long id of button ("v" & row("backGradient")) of stack "Inspector"
xtInspectorPutKey "type", "radial"
xtInspectorApplyArray
put the backGradient["type"] of tB
xtInspectorArray the long id of button ("v" & row("customProperties")) of stack "Inspector"
xtInspectorPutKey "cMine", "yes"
xtInspectorApplyArray
put the cMine of tB
set the hilitedElement of arrayEditor "Tree" of stack "Array Editor" to "cMine"
xtInspectorRemoveKey
xtInspectorApplyArray
put "[" & the cMine of tB & "]"
put there is a stack "xtStartArray"
"#);
    assert_eq!(
        out,
        [
            "Inspector: audioClip \"A\"",
            "A (none) Replace…",
            "a.wav",
            "Inspector: stack \"S\"",
            "Inspector: button \"B\"",
            "one … true",
            "3",
            "9",
            "radial",
            "yes",
            "[]",
            "false"
        ]
    );
}

// DYN-1: HyperCard's dynamic path, for stacks that ask for it.
#[test]
fn a_handler_that_went_to_another_card_finds_its_handlers() {
    let script = r#"
set the script of this card to "on hello x; put x && the short name of this card; pass hello; end hello" & return & "function twice n; return n * 2; end twice"
set the name of this card to "One"
create card
set the name of this card to "Two"
create button "B"
set the script of button "B" to "on mouseUp; go card 1; hello twice(4); end mouseUp"
set the script of this stack to "on hello x; put the short name of the target; end hello"
send "mouseUp" to button "B"
set the script of this stack to empty
set the dynamicPaths of this stack to true
go card 2
send "mouseUp" to button "B"
"#;
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    // By default a handler's path stays its own.
    let error = interp.run_source(script, &mut host).unwrap_err();
    assert!(error.message.contains("twice"), "{}", error.message);
    interp
        .run_source(
            "set the script of this stack to \"on hello x; put \" & quote & \"stack\" & quote & \"; end hello\"\nset the dynamicPaths of this stack to true\ngo card 2\nsend \"mouseUp\" to button \"B\"",
            &mut host,
        )
        .unwrap();
    // The stack's own handler comes first, as it is on the button's path.
    assert_eq!(host.out, ["stack"]);
    host.out.clear();
    interp
        .run_source(
            "set the script of this stack to empty\ngo card 2\nset the script of card 1 to \"on hello x; put x; end hello\" & return & \"function twice n; return n * 2; end twice\"\nsend \"mouseUp\" to button \"B\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["8"]);
}

// EDT-1, EDT-2: while a stack's background is edited, new parts go there.
#[test]
fn new_parts_go_on_the_background_while_it_is_edited() {
    let script = r#"
create background "Bg"
create button "a"
set the editBkgnd to true
put the editBackground of this stack && the editBg
create button "b"
copy button "a"
paste
put the number of buttons of background 1 && the owner of button "b"
create card
put there is a button "b"
set the editBackground of this stack to false
create button "c"
put the short name of the owner of button "c" is the short name of this card
"#;
    let out = run(script);
    assert_eq!(out[0], "true true");
    assert!(out[1].starts_with("2 background"), "{}", out[1]);
    assert_eq!(out[2..], ["true", "true"]);
}

#[test]
fn start_editing_chooses_the_group() {
    let script = r#"
create group "One"
create group "Two"
set the editBackground of this stack to true
create button "x"
start editing group "Two"
create button "y"
put the editBkgnd
stop editing
create button "z"
put the editBkgnd
put the short name of the owner of button "x" && the short name of the owner of button "y" && word 1 of the owner of button "z"
start editing group "Two"
create card
create button "w"
put word 1 of the owner of button "w"
"#;
    assert_eq!(run(script), ["true", "false", "One Two card", "card"]);
    // With no group or background, a part has only the card to go on.
    let out =
        run("set the editBkgnd to true\ncreate button \"b\"\nput word 1 of the owner of button 1");
    assert_eq!(out, ["card"]);
    assert!(run_err("create button \"b\"\nstart editing button \"b\"")
        .message
        .contains("group"));
    assert!(run_err("set the editBkgnd to maybe")
        .message
        .contains("editB"));
}

#[test]
fn prt_20_and_grc_34_layer_mode_and_antialiased() {
    let out = run(r#"create graphic "G"
put the layerMode of graphic "G" && the antialiased of graphic "G"
set the layerMode of graphic "G" to "dynamic"
set the antialiased of graphic "G" to false
put the layerMode of graphic "G" && the effective layerMode of graphic "G" && the antialiased of graphic "G"
create button "B"
put the layerMode of button "B""#);
    assert_eq!(out, ["static true", "dynamic static false", "static"]);
}

#[test]
fn tip_2_the_tool_tip_delay() {
    let out = run(r#"put the toolTipDelay
set the toolTipDelay to 0
put the toolTipDelay
try
  set the toolTipDelay to "soon"
catch e
  put "no"
end try"#);
    assert_eq!(out, ["500", "0", "no"]);
}

#[test]
fn mrg_3_wide_margins() {
    // Observed in OXT-Beyond 9.7.1, 2027-01-01.
    let out = run(r#"create field "F"
put the wideMargins of field "F"
set the wideMargins of field "F" to true
put the wideMargins of field "F" && the margins of field "F"
set the wideMargins of field "F" to false
put the wideMargins of field "F" && the margins of field "F"
repeat for each item tCase in "13,14,20"
  set the margins of field "F" to tCase
  put tCase && the wideMargins of field "F"
end repeat
set the margins of field "F" to "8,20,20,20"
put the wideMargins of field "F"
set the margins of field "F" to "20,8,8,8"
put the wideMargins of field "F"
try
  set the wideMargins of field "F" to "maybe"
catch e
  put "no"
end try"#);
    let wanted = [
        "false", "true 14", "false 8", "13 false", "14 true", "20 true", "false", "true", "no",
    ];
    assert_eq!(out, wanted);
}

#[test]
fn sty_22_metadata() {
    // As OXT-Beyond 9.7.1 gave it, 2027-01-01.
    let out = run(r#"create field "T"
put "ben is five" & return & "second line" into field "T"
set the metadata of word 1 of field "T" to "noun"
set the metadata of line 2 of field "T" to "whole"
put the metadata of word 1 of field "T" & "/" & the metadata of word 2 of field "T"
put the metadata of line 2 of field "T" & "/" & the metadata of word 1 of line 2 of field "T"
put "[" & the metadata of line 1 of field "T" & "]" & the metadata of char 1 to 6 of field "T"
put "[" & the metadata of line 1 to 2 of field "T" & "]"
put the htmlText of field "T"
put the styledText of field "T" into tStyled
put tStyled[1]["runs"][1]["metadata"] & "/" & tStyled[2]["metadata"] & "/" & the number of elements of tStyled[2]
create field "U"
set the styledText of field "U" to tStyled
put the htmlText of field "U" is the htmlText of field "T"
set the htmlText of field "U" to the htmlText of field "T"
put the metadata of word 1 of field "U" & "/" & the metadata of line 2 of field "U"
-- It stays with its text as the text around it changes.
put "big " before word 1 of field "T"
put the metadata of word 1 of field "T" & "/" & the metadata of word 2 of field "T"
set the metadata of word 2 of field "T" to "  a <b> & " & quote & "c" & quote
set the htmlText of field "U" to the htmlText of field "T"
put "[" & the metadata of word 2 of field "U" & "]"
set the metadata of word 2 of field "T" to empty
put "[" & the metadata of word 2 of field "T" & "]" & the effective metadata of line 2 of field "T""#);
    let wanted = [
        "noun/",
        "whole/",
        "[]noun",
        "[]",
        "<p><span metadata=\"noun\">ben</span> is five</p>\n<p metadata=\"whole\">second line</p>",
        "noun/whole/2",
        "true",
        "noun/whole",
        "noun/noun",
        "[  a <b> & \"c\"]",
        "[]whole",
    ];
    assert_eq!(out, wanted);
}

#[test]
fn btn_24_a_buttons_mnemonic() {
    let out = run(r#"create button "Save"
put the mnemonic of button "Save"
set the mnemonic of button "Save" to 2
put the mnemonic of button "Save""#);
    assert_eq!(out, ["0", "2"]);
}

#[test]
fn syn_9_supertalks_pens_and_fills() {
    let out = run(r#"create graphic "G"
set the penWidth of graphic "G" to 5
put the lineSize of graphic "G" && the penHeight of graphic "G"
set the penFore of graphic "G" to "red"
set the penBack of graphic "G" to "blue"
set the fillFore of graphic "G" to "green"
put the foreColor of graphic "G" && the borderColor of graphic "G" && the backColor of graphic "G"
set the markerColor of graphic "G" to "yellow"
set the markerFillColor of graphic "G" to "pink"
put the hiliteColor of graphic "G" && the penBack of graphic "G"
set the penWidth to 3
put the lineSize && the penHeight
set the penFore to "red"
set the fillFore to "blue"
put the penColor && the brushColor"#);
    assert_eq!(
        out,
        ["5 5", "red blue green", "yellow pink", "3 3", "red blue"]
    );
}

// As in OXT-Beyond (run 2027-01-01): the key is empty, not the value.
#[test]
fn prp_11_a_set_prop_with_a_key_hears_a_set_without_one() {
    let out = run(r#"create button "B"
set the script of button "B" to "setProp foo[pKey] pValue" & return & "put pKey & comma & pValue & comma & the paramCount" & return & "end foo"
set the foo of button "B" to "v"
set the foo["k"] of button "B" to "v""#);
    assert_eq!(out, [",v,2", "k,v,2"]);
}

#[test]
fn sel_25_select_the_text_of_a_field() {
    let out = run(r#"create field "F"
put "hello" into field "F"
select the text of field "F"
put the selectedChunk
select char 2 to 3 of the text of field "F"
put the selectedChunk
select after the text of field "F"
put the selectedChunk"#);
    assert_eq!(
        out,
        [
            "char 1 to 5 of field 1",
            "char 2 to 3 of field 1",
            "char 6 to 5 of field 1"
        ]
    );
}
