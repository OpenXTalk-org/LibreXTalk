//! Behaviors (BHV-1 to BHV-5): another object's script acting as an
//! object's own, as OpenXTalk's `the behavior` does.

use super::*;

/// A button "Root" whose script counts in a script local, calls a private
/// helper, and says hello; the scripts are put together line by line so the
/// test reads as the script would.
const ROOT: &str = r#"
create button "Root"
put "local sCount" & return & "on mouseUp" & return & "add 1 to sCount" & return & "put the short name of me && sCount && helper()" & return & "end mouseUp" & return & "private function helper" & return & "return " & quote & "root" & quote & return & "end helper" & return & "on hello" & return & "put " & quote & "root hello" & quote & return & "end hello" into tScript
set the script of button "Root" to tScript
"#;

// BHV-1: set to a button, it reads back as the button's long id.
#[test]
fn the_behavior_is_a_button_s_long_id() {
    let script = format!(
        "{ROOT}create field \"A\"\nset the behavior of field \"A\" to the long id of button \"Root\"\nput the behavior of field \"A\" is the long id of button \"Root\"\nput the behavior of button \"Root\" & \"|\""
    );
    assert_eq!(run(&script), vec!["true", "|"]);
}

// BHV-2, BHV-3: the behavior's handler runs with me as the object that got
// the message.
#[test]
fn a_behavior_s_handlers_run_with_me_as_the_object() {
    let script = format!(
        "{ROOT}create field \"A\"\nset the behavior of field \"A\" to the long id of button \"Root\"\nsend \"mouseUp\" to field \"A\""
    );
    assert_eq!(run(&script), vec!["A 1 root"]);
}

// BHV-4: each object using a behavior has its own script locals.
#[test]
fn each_object_has_its_own_script_locals() {
    let script = format!(
        "{ROOT}create field \"A\"\ncreate field \"B\"\nset the behavior of field \"A\" to the long id of button \"Root\"\nset the behavior of field \"B\" to the long id of button \"Root\"\nsend \"mouseUp\" to field \"A\"\nsend \"mouseUp\" to field \"A\"\nsend \"mouseUp\" to field \"B\""
    );
    assert_eq!(run(&script), vec!["A 1 root", "A 2 root", "B 1 root"]);
}

// BHV-2: a behavior's behavior comes next, as OpenXTalk's dictionary lists
// the path (field, Derived, Root), and pass goes along it.
#[test]
fn a_behavior_can_have_a_behavior_and_pass_goes_on_to_it() {
    let script = format!(
        r#"{ROOT}create button "Derived"
set the script of button "Derived" to "on hello" & return & "put " & quote & "derived hello" & quote & return & "pass hello" & return & "end hello"
set the behavior of button "Derived" to the long id of button "Root"
create field "A"
set the behavior of field "A" to the long id of button "Derived"
send "hello" to field "A"
send "mouseUp" to field "A""#
    );
    assert_eq!(
        run(&script),
        vec!["derived hello", "root hello", "A 1 root"]
    );
}

// BHV-2: the object's own handler comes first, then its behavior, then the
// card.
#[test]
fn the_object_s_own_script_comes_before_its_behavior_and_the_card_after() {
    let script = format!(
        r#"{ROOT}create field "A"
set the script of field "A" to "on hello" & return & "put " & quote & "own hello" & quote & return & "pass hello" & return & "end hello"
set the behavior of field "A" to the long id of button "Root"
set the script of this card to "on hello" & return & "put " & quote & "card hello" & quote & return & "end hello" & return & "on bye" & return & "put " & quote & "card bye" & quote & return & "end bye"
send "hello" to field "A"
send "bye" to field "A""#
    );
    assert_eq!(run(&script), vec!["own hello", "root hello", "card bye"]);
}

// BHV-1: a stack can be a behavior, and empty takes it away; parentScript
// is the old name.
#[test]
fn a_stack_can_be_a_behavior_and_empty_removes_it() {
    let script = r#"
create stack "Lib"
set the script of stack "Lib" to "on hello" & return & "put " & quote & "lib hello " & quote & " & the short name of me" & return & "end hello"
go stack "Untitled"
create button "B"
set the parentScript of button "B" to the long id of stack "Lib"
send "hello" to button "B"
set the behavior of button "B" to empty
put the behavior of button "B" & "|"
dispatch "hello" to button "B"
put it
"#;
    assert_eq!(run(script), vec!["lib hello B", "|", "unhandled"]);
}

// BHV-1: only a button or a stack, and never a loop.
#[test]
fn a_behavior_must_be_a_button_or_a_stack_and_can_t_loop() {
    let base = format!("{ROOT}create field \"A\"\nset the behavior of field \"A\" to the long id of button \"Root\"\n");
    assert!(run_err(&format!(
        "{base}set the behavior of button \"Root\" to the long id of field \"A\""
    ))
    .message
    .contains("button or a stack"));
    assert!(run_err(&format!(
        "{base}create button \"C\"\nset the behavior of button \"C\" to the long id of button \"Root\"\nset the behavior of button \"Root\" to the long id of button \"C\""
    ))
    .message
    .contains("lead back"));
}
