//! BKD-6: controls that haven't changed aren't described again. Every kept
//! description is compared with a fresh one while tests run, so these only
//! have to change things and look.

use super::*;
use crate::json::{to_json, Layout};
use std::rc::Rc;

/// The view after each script, in one engine that keeps descriptions.
fn views(scripts: &[&str]) -> Vec<String> {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let look = |i: &Interpreter| to_json(&i.view().unwrap(), Layout::Minified, None);
    let mut out = Vec::new();
    for script in scripts {
        interp.run_source(script, &mut host).unwrap();
        out.push(look(&interp));
        // Nothing changed, so the same again.
        assert_eq!(out.last(), Some(&look(&interp)), "{script}");
    }
    out
}

#[test]
fn bkd_6_what_others_take_their_look_from() {
    views(&[
        r#"create button "A"
create button "B"
create field "F"
put "some text" into field "F"
create group "G"
create button "Inside" in group "G"
create graphic "L"
create image "I""#,
        r#"set the label of button "A" to "Changed""#,
        r#"set the textFont of group "G" to "Courier""#,
        r#"set the textSize of this card to 18"#,
        r#"set the backColor of this stack to "red""#,
        r#"set the foreColor of this card to "blue""#,
        r#"set the appearance of this stack to "dark""#,
        r#"set the default of button "A" to true"#,
        r#"set the default of button "B" to true"#,
        r#"set the icon of button "A" to the id of image "I""#,
        r#"set the text of image "I" to "abc""#,
        r#"select button "A""#,
        r#"select char 2 to 4 of field "F""#,
        r#"set the scroll of field "F" to 5"#,
        r#"set the scroll of field "F" to 9"#,
        r#"set the vScroll of group "G" to 9"#,
        r#"choose pointer tool"#,
        r#"set the cantSelect of group "G" to true"#,
        r#"choose browse tool"#,
        r#"set the disabled of group "G" to true"#,
        r#"set the topLeft of group "G" to 90,90"#,
        r#"set the HCAddressing of this stack to true"#,
        r#"set the visited of button "B" to true"#,
        r#"delete button "A""#,
        r#"create button "C""#,
        r#"create card
go next card"#,
        r#"go previous card"#,
        r#"set the name of this stack to "Renamed""#,
    ]);
}

#[test]
fn bkd_6_a_change_shows_in_the_next_view() {
    let seen = views(&[
        r#"create button "A"
create button "B""#,
        r#"set the label of button "A" to "first""#,
        r#"set the label of button "A" to "second""#,
        r#"set the label of button "B" to "third""#,
    ]);
    assert!(seen[1].contains("first") && !seen[2].contains("first"));
    assert!(seen[3].contains("second") && seen[3].contains("third"));
}

#[test]
fn bkd_12_setting_what_is_there_already_changes_nothing() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let mut wide_after = |script: &str| {
        interp.run_source(script, &mut host).unwrap();
        interp.world.revision
    };
    let first = wide_after(
        r#"create group "G"
set the backColor of group "G" to "red"
set the visible of group "G" to true
set the dgHilite of group "G" to false"#,
    );
    // The color, a built-in property, and a custom one, as they are.
    let same = wide_after(
        r#"set the backColor of group "G" to "red"
set the visible of group "G" to TRUE
set the dgHilite of group "G" to false"#,
    );
    assert_eq!(same, first);
    for change in [
        r#"set the backColor of group "G" to "blue""#,
        r#"set the backColor of group "G" to empty"#,
        r#"set the dgHilite of group "G" to true"#,
        r#"set the dgHilite of group "G" to empty"#,
        // Empty isn't the same as not there, for a custom property.
        r#"set the another of group "G" to empty"#,
    ] {
        let before = wide_after("");
        assert!(wide_after(change) > before, "{change}");
    }
}

/// BKD-14: a group's color reaches only what is in it, and each of those
/// descriptions is compared with a fresh one here.
#[test]
fn bkd_14_a_group_changes_color() {
    let steps = [
        r#"create group "G"
create button "Own" in group "G"
set the foreColor of button "Own" to "green"
create button "Takes" in group "G"
create field "F" in group "G"
put "x" into field "F"
create group "Inner" in group "G"
create graphic "Deep" in group "Inner"
create button "Out""#,
        r#"set the foreColor of group "G" to "red""#,
        r#"set the backColor of group "G" to "yellow""#,
        r#"set the foreColor of group "Inner" to "blue""#,
        r#"set the foreColor of group "G" to "white"
set the label of button "Takes" to "both""#,
        r#"set the backPattern of group "G" to 3"#,
        r#"set the foreColor of group "G" to empty"#,
        r#"set the backColor of group "G" to "pink""#,
        r#"set the chosen of group "G" to true"#,
        r#"hide group "Inner""#,
        r#"hide group "G""#,
        r#"show group "G""#,
        r#"set the foreColor of group "G" to "red"
set the backColor of button "Takes" to "gray""#,
        r#"set the icon of button "Takes" to 1"#,
        r#"set the foreColor of group "G" to "blue""#,
    ];
    views(&steps);
    // What isn't touched is the very description there was.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source(steps[0], &mut host).unwrap();
    let held = |i: &Interpreter| {
        let mut all = HashMap::new();
        find(&i.view().unwrap(), &mut all);
        all
    };
    let before = held(&interp);
    interp.run_source(steps[1], &mut host).unwrap();
    let after = held(&interp);
    let same = |name: &str| Rc::ptr_eq(&before[name], &after[name]);
    assert!(same("Own") && same("Out"));
    assert!(!same("Takes") && !same("F"));
}

/// The controls in a view, by name.
fn find(value: &Value, into: &mut HashMap<String, Rc<crate::value::Array>>) {
    let Value::Array(array) = value else { return };
    if let Some(Value::Array(props)) = array.get("props") {
        if let Some(name) = props.get("name") {
            into.insert(name.text().to_string(), array.clone());
        }
    }
    for (key, inner) in array.iter() {
        if key != "props" {
            find(inner, into);
        }
    }
}

#[test]
fn bkd_15_a_script_local_is_no_change() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let make = r#"create group "G"
set the script of group "G" to "local sCount" & return & "command countUp" & return & "add 1 to sCount" & return & "set the label of button 1 to sCount" & return & "end countUp"
create button "B"
set the label of button "B" to "0""#;
    interp.run_source(make, &mut host).unwrap();
    let before = interp.world.wide;
    let count = r#"dispatch "countUp" to group "G""#;
    interp.run_source(count, &mut host).unwrap();
    interp.run_source(count, &mut host).unwrap();
    assert_eq!(interp.world.wide, before);
    let view = to_json(&interp.view().unwrap(), Layout::Minified, None);
    assert!(view.contains(r#""label":2"#), "{view}");
}

#[test]
fn bkd_12_a_row_filled_with_what_it_shows_changes_nothing() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let fill = r#"set the hilite of button "B" to true
set the hilitedIcon of button "B" to 1005
set the text of field "F" to "one"
set the rect of field "F" to 10,20,110,50"#;
    let make = format!("create button \"B\"\ncreate field \"F\"\n{fill}");
    interp.run_source(&make, &mut host).unwrap();
    let stamps = |i: &Interpreter| -> Vec<u64> {
        let card = i.world.current_card.unwrap();
        let parts = &i.world.get(card).unwrap().children;
        parts.iter().map(|p| i.world.stamp(*p)).collect()
    };
    let before = stamps(&interp);
    interp.run_source(fill, &mut host).unwrap();
    assert_eq!(stamps(&interp), before);
    interp
        .run_source(r#"set the text of field "F" to "two""#, &mut host)
        .unwrap();
    assert_ne!(stamps(&interp), before);
}

/// Lists of controls and their names are kept (BKD-16): each answer from one
/// is compared with a fresh one while tests run, and here with what is so.
#[test]
fn bkd_16_names_are_found_after_they_change() {
    let ask = "put the id of button \"Two\" into x\n".repeat(6);
    let script = format!(
        r#"create button "One"
create button "Two"
create button "Two"
{ask}put x is the id of button 2
set the name of button 1 to "Two"
{ask}put x is the id of button 1
delete button 1
{ask}put x is the id of button 1
set the layer of button 2 to 1
{ask}put x is the id of button 1
create group "G"
create button "Two" in group "G"
set the layer of group "G" to 1
{ask}put x is the id of button "Two" of group "G"
set the icon of button 1 to "pic"
put the icon of button 1
create image "pic"
set the icon of button 1 to "PIC"
put the icon of button 1 is the id of image "pic"
set the name of image "pic" to "other"
set the icon of button 1 to "pic"
put the icon of button 1"#
    );
    assert_eq!(
        run(&script),
        ["true", "true", "true", "true", "true", "0", "true", "0"]
    );
}
