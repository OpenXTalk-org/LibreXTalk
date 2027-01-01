//! BKD-6: controls that haven't changed aren't described again. Every kept
//! description is compared with a fresh one while tests run, so these only
//! have to change things and look.

use super::*;
use crate::json::{to_json, Layout};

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
        interp.world.wide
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
