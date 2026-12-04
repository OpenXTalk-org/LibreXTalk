//! Edit mode: changing a stack with the mouse (EDM, docs/design/edit-mode.md).

use super::*;

/// Two buttons side by side, and one in a group. The card tells what is
/// selected whenever that changes.
const CARD: &str = r#"
create button "A"
set the rect of button "A" to "10,10,60,40"
set the script of button "A" to "on mouseUp; put clicked; end mouseUp"
create button "B"
set the rect of button "B" to "100,10,160,40"
create group "G"
set the rect of group "G" to "0,90,80,140"
create button "In" in group "G"
set the rect of button "In" to "10,100,60,130"
set the script of this card to "on selectedObjectChanged" & return & ¬
  "put empty into tNames" & return & ¬
  "repeat for each line tObject in the selectedObjects" & return & ¬
  "put the short name of tObject & space after tNames" & return & ¬
  "end repeat" & return & ¬
  "put word 1 to -1 of tNames" & return & ¬
  "end selectedObjectChanged"
choose pointer tool
"#;

const CARD_REF: &str = "card id 2 of stack id 1";

fn press(x: f64, y: f64) -> EditEvent {
    EditEvent::Press { x, y }
}

fn drag(left: f64, top: f64, right: f64, bottom: f64) -> EditEvent {
    EditEvent::Box {
        rect: [left, top, right, bottom],
    }
}

/// What the card said, and whether each event found something. `extend`, the
/// second of each pair, is Shift.
fn edit(setup: &str, events: &[(EditEvent, bool)]) -> (Vec<String>, Vec<bool>) {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(&format!("{CARD}{setup}"), &mut host)
        .unwrap();
    let mut hits = Vec::new();
    for (event, extend) in events {
        hits.push(interp.edit_event(CARD_REF, *event, *extend).unwrap());
        interp.run_to_end(&mut host).unwrap();
    }
    (host.out, hits)
}

#[test]
fn a_press_selects_what_is_under_it() {
    // EDM-4: Shift adds and takes out; an empty place selects nothing.
    let (said, hits) = edit(
        "",
        &[
            (press(20.0, 20.0), false),
            (press(120.0, 20.0), true),
            // Already selected: the others stay, to be moved together.
            (press(20.0, 20.0), false),
            (press(20.0, 20.0), true),
            (press(300.0, 200.0), false),
        ],
    );
    assert_eq!(said, vec!["A", "A B", "B", ""]);
    assert_eq!(hits, vec![true, true, true, true, false]);
}

#[test]
fn a_group_is_selected_as_one_unless_told_otherwise() {
    // EDM-4
    let inside = [(press(20.0, 110.0), false)];
    assert_eq!(edit("", &inside).0, vec!["G"]);
    let setup = "set the selectGroupedControls to true";
    assert_eq!(edit(setup, &inside).0, vec!["In"]);
}

#[test]
fn a_dragged_box_selects_what_it_touches_or_surrounds() {
    // EDM-4: the selectionMode.
    let over = [(drag(40.0, 0.0, 170.0, 60.0), false)];
    assert_eq!(edit("", &over).0, vec!["A B"]);
    let setup = "set the selectionMode to surround";
    assert_eq!(edit(setup, &over).0, vec!["B"]);
    assert!(run_err("set the selectionMode to sideways")
        .message
        .contains("intersect or surround"));
}

#[test]
fn what_cant_be_selected_is_used_instead() {
    // EDM-3: for a control by itself, and for all on a card.
    let a = [(press(20.0, 20.0), false)];
    let (said, hits) = edit("set the cantSelect of button \"A\" to true", &a);
    assert_eq!((said.len(), hits), (0, vec![false]));
    let (said, hits) = edit("set the cantSelect of this card to true", &a);
    assert_eq!((said.len(), hits), (0, vec![false]));
    // EDM-2: nor anything in a stack that can't be modified.
    let (said, hits) = edit("set the cantModify of this stack to true", &a);
    assert_eq!((said.len(), hits), (0, vec![false]));
}

#[test]
fn clicks_reach_no_handler_while_editing() {
    // EDM-3, EDM-2: what the person does, not what scripts send.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source(CARD, &mut host).unwrap();
    let a = "button id 3 of stack id 1";
    let mut click = |setup: &str| {
        interp.run_source(setup, &mut host).unwrap();
        interp.send_event(a, "mouseUp").unwrap();
        interp.run_to_end(&mut host).unwrap();
        std::mem::take(&mut host.out).len()
    };
    assert_eq!(click(""), 0);
    assert_eq!(click("send mouseUp to button \"A\""), 1);
    assert_eq!(click("set the cantSelect of button \"A\" to true"), 1);
    assert_eq!(click("set the cantSelect of button \"A\" to false"), 0);
    assert_eq!(click("palette this stack"), 1);
    assert_eq!(click("topLevel this stack"), 0);
    assert_eq!(click("choose browse tool"), 1);
}

#[test]
fn editing_ends_with_browse_and_needs_level_4() {
    // EDM-11, and nothing stays selected to edit.
    let src = r#"
create button "A"
choose pointer tool
select button "A"
choose browse tool
put the number of lines in the selectedObjects
choose pointer tool
set the userLevel to 3
put the tool
choose pointer tool
"#;
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let err = interp.run_source(src, &mut host).unwrap_err();
    assert!(err.message.contains("user level 4"), "{}", err.message);
    assert_eq!(host.out, vec!["0", "browse tool"]);
}
