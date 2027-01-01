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
    EditEvent::Press { x, y, any: false }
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
        hits.push(interp.edit_event(CARD_REF, event.clone(), *extend).unwrap());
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
fn a_selected_card_is_not_joined_by_controls() {
    // SEL-15: a card is selected alone, so Shift doesn't add to it, and a
    // Shift-click where nothing is deselects it.
    let (said, _) = edit("select this card\n", &[(press(20.0, 20.0), true)]);
    assert_eq!(said.last().map(String::as_str), Some("A"));
    let (said, hits) = edit("select this card\n", &[(press(300.0, 200.0), true)]);
    assert_eq!(said.last().map(String::as_str), Some(""));
    assert_eq!(hits, vec![false]);
}

#[test]
fn the_edit_menu_never_takes_a_selected_card_away() {
    // SEL-15: a script's `select me` leaves a card selected; Cut and Clear
    // then do nothing, from either Edit menu.
    let out = run(r#"
create stack "Two"
create button "Kept"
create card
create button "Kept"
choose pointer tool
select this card
xtEditMenu "Clear"
xtEditMenu "Cut"
doMenu "Clear"
doMenu "Cut"
put the number of cards of stack "Two" && the number of buttons
select button "Kept"
xtEditMenu "Clear"
put the number of buttons
"#);
    assert_eq!(out, ["2 1", "0"]);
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
fn option_click_selects_what_cant_be_selected() {
    // EDM-13: Option-click (Alt-click) selects a control, or a card's
    // control, all the same; and not in a stack that can't be modified.
    let any = |x, y| EditEvent::Press { x, y, any: true };
    let a = [(any(20.0, 20.0), true)];
    let (said, hits) = edit("set the cantSelect of button \"A\" to true", &a);
    assert_eq!((said, hits), (vec!["A".to_string()], vec![true]));
    let (said, hits) = edit("set the cantSelect of this card to true", &a);
    assert_eq!((said, hits), (vec!["A".to_string()], vec![true]));
    let none = [(any(20.0, 20.0), false)];
    let (said, hits) = edit("set the cantModify of this stack to true", &none);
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

#[test]
fn browse_deselects_whatever_the_tool_was_but_keeps_edit_modes() {
    // EDM-15 (maintainer, 2026-12-26)
    let out = run(r#"
create graphic "Wave"
set the style of graphic "Wave" to "polygon"
set the points of graphic "Wave" to "10,10" & return & "50,30"
set the editMode of graphic "Wave" to "polygon"
repeat for each item t in "graphic,button,select,pointer,browse"
  choose (t) tool
  select graphic "Wave"
  put the number of lines of the selectedObjects into n
  choose browse tool
  put t && n && the number of lines of the selectedObjects && the editMode of graphic "Wave"
end repeat
"#);
    assert_eq!(
        out,
        [
            "graphic 1 0 polygon",
            "button 1 0 polygon",
            "select 1 0 polygon",
            "pointer 1 0 polygon",
            "browse 1 0 polygon"
        ]
    );
}

/// `A` is pressed, and then this happens with it; gives the rects of A and B,
/// and what the script said.
fn after(setup: &str, events: &[(EditEvent, bool)]) -> Vec<String> {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let tell = r#"
set the script of this stack to "on moveControl; put moved && the short name of the target; end moveControl" & return & "on resizeControl; put resized && the short name of the target; end resizeControl"
set the script of this card to empty
"#;
    interp
        .run_source(&format!("{CARD}{tell}{setup}"), &mut host)
        .unwrap();
    for (event, shift) in events {
        interp.edit_event(CARD_REF, event.clone(), *shift).unwrap();
        interp.run_to_end(&mut host).unwrap();
    }
    let show = "put the rect of button \"A\"\nput the rect of button \"B\"";
    interp.run_source(show, &mut host).unwrap();
    host.out
}

fn moved(dx: f64, dy: f64) -> (EditEvent, bool) {
    (EditEvent::Move { dx, dy }, false)
}

fn resized(handle: &str, dx: f64, dy: f64, shift: bool) -> (EditEvent, bool) {
    let control = "button id 3 of stack id 1".to_string();
    let handle = handle.to_string();
    let event = EditEvent::Resize {
        control,
        handle,
        dx,
        dy,
        crop: false,
    };
    (event, shift)
}

#[test]
fn a_drag_moves_all_that_is_selected() {
    // EDM-5, EDM-7: the grid counts for the one dragged, which alone gets
    // moveControl, as observed in OpenXTalk.
    let a = (press(20.0, 20.0), false);
    let both = [a.clone(), (press(120.0, 20.0), true), a.clone()];
    let mut events = both.to_vec();
    events.push(moved(14.0, 3.0));
    assert_eq!(
        after("set the gridSize to 10", &events),
        vec!["moved A", "20,10,70,40", "110,10,170,40"]
    );
    assert_eq!(
        after("set the grid to false", &events),
        vec!["moved A", "24,13,74,43", "114,13,174,43"]
    );
    // EDM-8: a locked one stays, and the others still move.
    let locked = "set the grid to false\nset the lockLocation of button \"A\" to true";
    assert_eq!(after(locked, &events), vec!["10,10,60,40", "114,13,174,43"]);
    // Dragged nowhere: nothing happened.
    assert_eq!(after("", &[a, moved(0.0, 0.0)]).len(), 2);
}

#[test]
fn handles_resize_a_control() {
    // EDM-6: A is 50 by 30.
    let first = |setup: &str, event| after(setup, &[event])[..2].to_vec();
    let free = "set the grid to false";
    assert_eq!(
        first(free, resized("se", 23.0, 11.0, false)),
        vec!["resized A", "10,10,83,51"]
    );
    assert_eq!(
        first(free, resized("nw", -5.0, 4.0, false))[1],
        "5,14,60,40"
    );
    // A side handle changes only its side.
    assert_eq!(first(free, resized("e", 7.0, 9.0, false))[1], "10,10,67,40");
    // Never past the other side.
    assert_eq!(
        first(free, resized("se", -90.0, -90.0, false))[1],
        "10,10,10,10"
    );
    // Shift keeps the proportions.
    assert_eq!(
        first(free, resized("se", 50.0, 15.0, true))[1],
        "10,10,85,55"
    );
    // EDM-7: sizes are multiples of the gridSize.
    assert_eq!(
        first("set the gridSize to 10", resized("se", 14.0, 6.0, false))[1],
        "10,10,70,50"
    );
}

#[test]
fn a_preview_changes_nothing() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source(CARD, &mut host).unwrap();
    interp
        .edit_event(CARD_REF, press(20.0, 20.0), false)
        .unwrap();
    interp.run_to_end(&mut host).unwrap();
    let (event, _) = moved(30.0, 0.0);
    let shown = interp.edit_preview(CARD_REF, &event, false).unwrap();
    let place = |s: &str| s.to_string();
    assert_eq!(
        shown,
        vec![(
            place("button id 3 of stack id 1"),
            place("10,10,60,40"),
            place("40,10,90,40")
        )]
    );
    host.out.clear();
    interp
        .run_source("put the rect of button \"A\"", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["10,10,60,40"]);
}

#[test]
fn arrow_keys_move_by_a_pixel() {
    // EDM-7, EDM-8: off the grid, and locked or not.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let setup = "select button \"A\"\nset the lockLocation of button \"A\" to true";
    interp
        .run_source(&format!("{CARD}{setup}"), &mut host)
        .unwrap();
    for arrow in ["right", "right", "down"] {
        interp
            .send_event_with(CARD_REF, "arrowKey", vec![arrow.to_string()])
            .unwrap();
        interp.run_to_end(&mut host).unwrap();
    }
    host.out.clear();
    interp
        .run_source("put the rect of button \"A\"", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["12,11,62,41"]);
}

#[test]
fn a_moved_control_keeps_its_new_place_when_the_window_changes() {
    // EDM-9: A keeps its distance from the right edge, wherever it is put.
    let setup = r#"
set the grid to false
put true into g["Master"]
put true into g["Master,moveH"]
put true into g["Master,moveHAbsolute"]
put "card" into g["Master,moveHObjectRef"]
put "right" into g["Master,moveHObjectSide"]
put 35 - the width of this stack into g["Master,moveHDistance"]
set the cREVGeometry of button "A" to g
"#;
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(&format!("{CARD}{setup}"), &mut host)
        .unwrap();
    for (event, _) in [(press(20.0, 20.0), false), moved(40.0, 0.0)] {
        interp.edit_event(CARD_REF, event, false).unwrap();
        interp.run_to_end(&mut host).unwrap();
    }
    host.out.clear();
    let wider = "set the width of this stack to the width of this stack + 100\nput the rect of button \"A\"";
    interp.run_source(wider, &mut host).unwrap();
    assert_eq!(host.out, vec!["150,10,200,40"]);
}

/// An engine with CARD and `setup` run, and its host.
fn editing(setup: &str) -> (Interpreter, Capture) {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(&format!("{CARD}{setup}"), &mut host)
        .unwrap();
    host.out.clear();
    (interp, host)
}

/// A key the person pressed on the card, as the page sends it.
fn key(interp: &mut Interpreter, host: &mut Capture, message: &str) {
    interp
        .send_event_with(CARD_REF, message, Vec::new())
        .unwrap();
    interp.run_to_end(host).unwrap();
}

fn said(interp: &mut Interpreter, host: &mut Capture, script: &str) -> Vec<String> {
    host.out.clear();
    interp.run_source(script, host).unwrap();
    std::mem::take(&mut host.out)
}

#[test]
fn delete_takes_out_what_is_selected_and_undo_brings_it_back() {
    // EDM-10: deleteButton first, as in OpenXTalk; back with the same id
    // and layer.
    let (mut interp, mut host) = editing(
        "set the script of button \"A\" to \"on deleteButton; put bye && the short name of me; end deleteButton\"\nselect button \"A\"",
    );
    key(&mut interp, &mut host, "backspaceKey");
    assert_eq!(host.out, vec!["bye A", ""]);
    let count = "put the number of buttons of this card && (there is a button id 3)";
    assert_eq!(said(&mut interp, &mut host, count), vec!["2 false"]);

    let back = "undo\nput the short name of button id 3 && the layer of button id 3 && the number of buttons of this card";
    assert_eq!(said(&mut interp, &mut host, back), vec!["A 1 3"]);
    // redo deletes it again, with no message; undo brings it back again.
    assert_eq!(
        said(&mut interp, &mut host, &format!("redo\n{count}")),
        vec!["2 false"]
    );
    assert_eq!(said(&mut interp, &mut host, back), vec!["A 1 3"]);

    // cantDelete keeps a group, and a deleted group takes what it holds.
    let (mut interp, mut host) = editing("select group \"G\"\nselect button \"B\"");
    key(&mut interp, &mut host, "deleteKey");
    let which = "put there is a button \"B\" && there is a group \"G\" && there is a button id 6";
    assert_eq!(said(&mut interp, &mut host, which), vec!["false true true"]);
    let (mut interp, mut host) = editing("select group \"G\"");
    key(&mut interp, &mut host, "deleteKey");
    assert_eq!(
        said(&mut interp, &mut host, which),
        vec!["true false false"]
    );
    assert_eq!(
        said(&mut interp, &mut host, &format!("undo\n{which}")),
        vec!["true true true"]
    );
}

#[test]
fn undo_goes_back_step_by_step_and_redo_forward() {
    // EDM-10: moves, resizes, and arrow keys, each a step.
    let (mut interp, mut host) = editing("set the grid to false");
    for (event, shift) in [
        (press(20.0, 20.0), false),
        (EditEvent::Move { dx: 5.0, dy: 0.0 }, false),
        (EditEvent::Move { dx: 5.0, dy: 0.0 }, false),
    ] {
        interp.edit_event(CARD_REF, event, shift).unwrap();
        interp.run_to_end(&mut host).unwrap();
    }
    interp
        .send_event_with(CARD_REF, "arrowKey", vec!["down".to_string()])
        .unwrap();
    interp.run_to_end(&mut host).unwrap();
    let rect = "put the rect of button \"A\"";
    assert_eq!(said(&mut interp, &mut host, rect), vec!["20,11,70,41"]);
    let steps = [
        ("undo", "20,10,70,40"),
        ("undo", "15,10,65,40"),
        ("undo", "10,10,60,40"),
        ("undo", "10,10,60,40"),
        ("redo", "15,10,65,40"),
        ("redo", "20,10,70,40"),
    ];
    for (command, expected) in steps {
        let out = said(&mut interp, &mut host, &format!("{command}\n{rect}"));
        assert_eq!(out, vec![expected], "after {command}");
    }
    // The undoKey does the same while editing; a new step ends redo.
    key(&mut interp, &mut host, "undoKey");
    assert_eq!(said(&mut interp, &mut host, rect), vec!["15,10,65,40"]);
    interp
        .send_event_with(CARD_REF, "arrowKey", vec!["up".to_string()])
        .unwrap();
    interp.run_to_end(&mut host).unwrap();
    assert_eq!(
        said(&mut interp, &mut host, &format!("redo\n{rect}")),
        vec!["15,9,65,39"]
    );
}

#[test]
fn a_deleted_background_field_comes_back_with_each_card_s_text() {
    // EDM-10
    let setup = r#"
create group "Bg"
set the rect of group "Bg" to "200,10,300,60"
create field "F" in group "Bg"
set the backgroundBehavior of group "Bg" to true
put "one" into field "F"
create card
put "two" into field "F"
go to card 1
select field "F"
"#;
    let (mut interp, mut host) = editing(setup);
    key(&mut interp, &mut host, "deleteKey");
    // Another card is shown while it is gone.
    let gone = "put there is a field \"F\"\ngo to card 2\nput there is a field \"F\"";
    assert_eq!(said(&mut interp, &mut host, gone), vec!["false", "false"]);
    let back = "undo\nput field \"F\"\ngo to card 1\nput field \"F\"";
    assert_eq!(said(&mut interp, &mut host, back), vec!["two", "one"]);
}

#[test]
fn a_graphic_s_points_have_handles_in_polygon_mode() {
    // EDM-12: in Browse too; points counted from 1, past an empty line
    // between pieces; the rect fits them; undo and redo.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let setup = r#"
create graphic "P"
set the style of graphic "P" to "polygon"
set the points of graphic "P" to "10,10" & return & "50,10" & return & return & "30,40"
put the editMode of graphic "P"
"#;
    interp.run_source(setup, &mut host).unwrap();
    assert_eq!(host.out, vec!["none"]);
    let point = |index, x, y| EditEvent::Point {
        control: "graphic id 3 of stack id 1".to_string(),
        index,
        x,
        y,
    };
    let show = "put the points of graphic \"P\"\nput the rect of graphic \"P\"";
    let said = |interp: &mut Interpreter, host: &mut Capture, src: &str| {
        host.out.clear();
        interp.run_source(src, host).unwrap();
        host.out.join(" | ")
    };
    let pull = |interp: &mut Interpreter, host: &mut Capture, event| {
        let hit = interp.edit_event(CARD_REF, event, false).unwrap();
        interp.run_to_end(host).unwrap();
        hit
    };
    // Not while its editMode is none.
    assert!(!pull(&mut interp, &mut host, point(3, 30.0, 60.0)));
    said(
        &mut interp,
        &mut host,
        "set the editMode of graphic \"P\" to \"Polygon\"",
    );
    assert!(pull(&mut interp, &mut host, point(3, 30.4, 60.0)));
    let moved = "10,10\n50,10\n\n30,60 | 9,9,51,61";
    assert_eq!(said(&mut interp, &mut host, show), moved);
    // No such point.
    assert!(!pull(&mut interp, &mut host, point(4, 0.0, 0.0)));
    let at_first = "10,10\n50,10\n\n30,40 | 9,9,51,41";
    assert_eq!(
        said(&mut interp, &mut host, &format!("undo\n{show}")),
        at_first
    );
    assert_eq!(
        said(&mut interp, &mut host, &format!("redo\n{show}")),
        moved
    );
    assert_eq!(
        said(&mut interp, &mut host, "put the editMode of graphic \"P\""),
        "polygon"
    );
    let err = run_err("create graphic \"G\"\nset the editMode of graphic \"G\" to \"bent\"");
    assert!(err.message.contains("none, polygon"), "{}", err.message);
}

#[test]
fn a_graphic_s_path_has_handles_in_polygon_mode() {
    // GRC-6: handles on the card where the path is drawn; dragging one
    // writes the path again, the rect follows at the same scale, and undo
    // and redo take both back.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let setup = r#"
create graphic "P"
set the svgPath of graphic "P" to "M0 0 L100 0 L100 100"
set the rect of graphic "P" to "0,0,102,102"
set the editMode of graphic "P" to "polygon"
"#;
    interp.run_source(setup, &mut host).unwrap();
    let control = "graphic id 3 of stack id 1";
    let shown = interp
        .path_preview(control, 3, (101.0, 51.0))
        .unwrap()
        .unwrap();
    assert_eq!(
        shown,
        [
            "M0 0 L100 0 L100 50".to_string(),
            "0,0,102,52".to_string(),
            "0,0,100,50".to_string(),
            "1,1,point,\n101,1,point,\n101,51,point,".to_string(),
        ]
    );
    let point = |index, x, y| EditEvent::Point {
        control: control.to_string(),
        index,
        x,
        y,
    };
    let show = "put the svgPath of graphic \"P\" && \"|\" && the rect of graphic \"P\"";
    let said = |interp: &mut Interpreter, host: &mut Capture, src: &str| {
        host.out.clear();
        interp.run_source(src, host).unwrap();
        host.out.join(" | ")
    };
    // Nothing changed by the preview.
    assert_eq!(
        said(&mut interp, &mut host, show),
        "M0 0 L100 0 L100 100 | 0,0,102,102"
    );
    assert!(interp
        .edit_event(CARD_REF, point(3, 101.0, 51.0), false)
        .unwrap());
    interp.run_to_end(&mut host).unwrap();
    let moved = "M0 0 L100 0 L100 50 | 0,0,102,52";
    assert_eq!(said(&mut interp, &mut host, show), moved);
    // No such handle.
    assert!(!interp
        .edit_event(CARD_REF, point(4, 0.0, 0.0), false)
        .unwrap());
    let undone = said(&mut interp, &mut host, &format!("undo\n{show}"));
    assert_eq!(undone, "M0 0 L100 0 L100 100 | 0,0,102,102");
    assert_eq!(
        said(&mut interp, &mut host, &format!("redo\n{show}")),
        moved
    );
    // Not while its editMode is none.
    said(
        &mut interp,
        &mut host,
        "set the editMode of graphic \"P\" to \"none\"",
    );
    assert!(interp
        .path_preview(control, 3, (0.0, 0.0))
        .unwrap()
        .is_none());
}

#[test]
fn double_clicking_a_point_curves_it_and_a_graphic_keeps_its_points_till_then() {
    // GRC-11: a graphic with points keeps them while its points are moved;
    // a curved point needs a path, so the points become a path where they
    // were drawn and the points are empty. Double-clicked again, the point
    // is straight; undo goes back to the points.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let setup = r#"
create graphic "P"
set the style of graphic "P" to "line"
set the points of graphic "P" to "10,10" & return & "60,10" & return & "110,10"
set the editMode of graphic "P" to "polygon"
"#;
    interp.run_source(setup, &mut host).unwrap();
    let control = "graphic id 3 of stack id 1";
    let curve = |index| EditEvent::Curve {
        control: control.to_string(),
        index,
    };
    let said = |interp: &mut Interpreter, host: &mut Capture, src: &str| {
        host.out.clear();
        interp.run_source(src, host).unwrap();
        host.out.join(" | ")
    };
    let click = |interp: &mut Interpreter, host: &mut Capture, index| {
        let hit = interp.edit_event(CARD_REF, curve(index), false).unwrap();
        interp.run_to_end(host).unwrap();
        hit
    };
    let show = "put the points of graphic \"P\" && \"|\" && the svgPath of graphic \"P\"";
    let points = said(&mut interp, &mut host, show);
    let rect = said(&mut interp, &mut host, "put the rect of graphic \"P\"");
    // No such point.
    assert!(!click(&mut interp, &mut host, 4));
    assert!(click(&mut interp, &mut host, 2));
    let curved = said(&mut interp, &mut host, show);
    assert!(curved.starts_with(" | M"), "{curved}");
    assert!(curved.contains(" C"), "{curved}");
    // Drawn where the points were: three in a row curve along their line.
    assert_eq!(
        said(&mut interp, &mut host, "put the rect of graphic \"P\""),
        rect
    );
    // The middle point is handle 4 now (after its two control points); a
    // control point isn't a point.
    assert!(!click(&mut interp, &mut host, 2));
    assert!(click(&mut interp, &mut host, 4));
    let straight = said(&mut interp, &mut host, show);
    assert!(!straight.contains('C'), "{straight}");
    assert!(straight.contains(" L"), "{straight}");
    // Undo twice: the points as they were.
    assert_eq!(
        said(&mut interp, &mut host, &format!("undo\nundo\n{show}")),
        points
    );
    // Not while its editMode is none.
    said(
        &mut interp,
        &mut host,
        "set the editMode of graphic \"P\" to \"none\"",
    );
    assert!(!click(&mut interp, &mut host, 2));
}

#[test]
fn option_double_clicking_a_line_adds_a_point() {
    // GRC-12: between the two points it was clicked between, on the line
    // within reach; a path's segment is split there. Undo takes it back.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let setup = r#"
create graphic "P"
set the style of graphic "P" to "polygon"
set the points of graphic "P" to "10,10" & return & "110,10" & return & "110,110"
set the editMode of graphic "P" to "polygon"
create graphic "Q"
set the svgPath of graphic "Q" to "M0 0 L100 0"
set the rect of graphic "Q" to "200,0,302,2"
set the editMode of graphic "Q" to "polygon"
"#;
    interp.run_source(setup, &mut host).unwrap();
    let add = |x, y| EditEvent::AddPoint { x, y };
    let said = |interp: &mut Interpreter, host: &mut Capture, src: &str| {
        host.out.clear();
        interp.run_source(src, host).unwrap();
        host.out.join(" | ")
    };
    let mut hit = |interp: &mut Interpreter, x, y| {
        let hit = interp.edit_event(CARD_REF, add(x, y), false).unwrap();
        interp.run_to_end(&mut host).unwrap();
        hit
    };
    assert!(hit(&mut interp, 40.0, 12.0));
    // The polygon's line back to its first point.
    assert!(hit(&mut interp, 58.0, 62.0));
    // Nowhere near a line.
    assert!(!hit(&mut interp, 80.0, 40.0));
    assert!(hit(&mut interp, 231.0, 1.0));
    let show = "put the points of graphic \"P\"\nput the svgPath of graphic \"Q\"";
    assert_eq!(
        said(&mut interp, &mut host, show),
        "10,10\n40,10\n110,10\n110,110\n60,60 | M0 0 L30 0 L100 0"
    );
    assert_eq!(
        said(&mut interp, &mut host, &format!("undo\nundo\n{show}")),
        "10,10\n40,10\n110,10\n110,110 | M0 0 L100 0"
    );
}

#[test]
fn a_tools_name_can_be_worked_out() {
    // TL-2: MetaCard's `choose (the short name of the target) tool`, with
    // or without `tool` in the name.
    let out = run(r#"put "pointer" into tName
choose (tName) tool
put the tool
choose ("Browse tool") tool
put the tool
choose (word 1 of "button maker") tool
put the tool"#);
    assert_eq!(out, ["pointer tool", "browse tool", "button tool"]);
}

/// A list field of five lines, its script putting what each message sees.
fn list_field(extra: &str) -> (Interpreter, Capture) {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let script = format!(
        "create field \"L\"\n\
         put \"a\" & return & \"b\" & return & \"c\" & return & \"d\" & return & \"e\" into field \"L\"\n\
         set the lockText of field \"L\" to true\n\
         set the listBehavior of field \"L\" to true\n{extra}\n\
         set the script of field \"L\" to \"on selectionChanged\" & return & \"put the hilitedLine of me && the selectedText of me\" & return & \"end selectionChanged\""
    );
    interp.run_source(&script, &mut host).unwrap();
    (interp, host)
}

#[test]
fn a_list_field_is_locked_until_a_script_unlocks_it() {
    // LFD-5, as in OXT-Beyond 9.7.1: turned into a list, a field is locked;
    // it can be unlocked and stays a list; turned back, it stays locked. A
    // stack opened again has it as it was.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"create field "A"
put the lockText of field "A"
set the listBehavior of field "A" to true
put the lockText of field "A"
set the listBehavior of field "A" to false
put the lockText of field "A"
set the listBehavior of field "A" to true
set the lockText of field "A" to false
put the lockText of field "A" && the listBehavior of field "A""#,
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["false", "true", "true", "false true"]);
    let tree = interp.export_stack("stack id 1").unwrap();
    let mut again = Interpreter::new();
    let opened = again.import_stack(&tree).unwrap();
    let field = &again.export_stack(&opened).unwrap().children[0].children[0];
    let lock = field.props.iter().find(|(k, _)| k == "locktext");
    assert_eq!(lock.map(|(_, v)| v.text()), Some("false"));
}

/// Click line `line` of the list field, then run what that sent.
fn click(interp: &mut Interpreter, host: &mut Capture, line: usize, extend: bool, toggle: bool) {
    assert!(interp
        .list_click("field \"L\"", line, extend, toggle)
        .unwrap());
    interp.run_to_end(host).unwrap();
}

#[test]
fn a_list_field_s_lines_are_chosen_by_clicking() {
    // LFD-1, LFD-4: one line at a time; Shift and Command do nothing more
    // until multipleHilites and nonContiguousHilites allow them.
    let (mut interp, mut host) = list_field("");
    click(&mut interp, &mut host, 2, false, false);
    click(&mut interp, &mut host, 4, true, false);
    click(&mut interp, &mut host, 1, false, true);
    assert_eq!(host.out, vec!["2 b", "4 d", "1 a"]);
    // Below the last line: nothing changes and nothing is sent.
    click(&mut interp, &mut host, 0, false, false);
    assert_eq!(host.out.len(), 3);
}

#[test]
fn shift_chooses_a_run_and_command_adds_lines() {
    // LFD-4, with multipleHilites and nonContiguousHilites.
    let (mut interp, mut host) = list_field(
        "set the multipleHilites of field \"L\" to true\n\
         set the nonContiguousHilites of field \"L\" to true",
    );
    click(&mut interp, &mut host, 2, false, false);
    click(&mut interp, &mut host, 4, true, false);
    click(&mut interp, &mut host, 3, false, true);
    click(&mut interp, &mut host, 5, false, true);
    assert_eq!(
        host.out,
        vec!["2 b", "2,3,4 b\nc\nd", "2,4 b\nd", "2,4,5 b\nd\ne"]
    );
}

#[test]
fn toggle_hilites_turns_lines_on_and_off_with_plain_clicks() {
    // LFD-1: toggleHilites sets multipleHilites and nonContiguousHilites.
    let (mut interp, mut host) = list_field("set the toggleHilites of field \"L\" to true");
    click(&mut interp, &mut host, 1, false, false);
    click(&mut interp, &mut host, 3, false, false);
    click(&mut interp, &mut host, 1, false, false);
    assert_eq!(host.out, vec!["1 a", "1,3 a\nc", "3 c"]);
    interp
        .run_source(
            "put the multipleHilites of field \"L\" && the nonContiguousHilites of field \"L\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out.last().unwrap(), "true true");
}

#[test]
fn a_list_field_s_properties_and_its_selection() {
    // LFD-1 to LFD-3: synonyms, dontWrap, the hilitedLine set by a script,
    // and the selected functions with and without `of`.
    let out = run("create field \"L\"\n\
         put \"a\" & return & \"b\" & return & \"c\" into field \"L\"\n\
         set the autoSelect of field \"L\" to true\n\
         put the listBehavior of field \"L\" && the dontWrap of field \"L\"\n\
         set the dontWrap of field \"L\" to false\n\
         put the dontWrap of field \"L\"\n\
         set the hilitedLines of field \"L\" to \"3, 1,3\"\n\
         put the hilitedLine of field \"L\"\n\
         put the selectedLine of field \"L\"\n\
         set the hilitedLine of field \"L\" to 2\n\
         put the selectedLine of field \"L\" & \"|\" & the selectedText of field \"L\"\n\
         set the hilitedLine of field \"L\" to empty\n\
         put \"[\" & the selectedText of field \"L\" & \"]\"\n\
         put the multipleLines of field \"L\"\n\
         try\n  set the hilitedLine of field \"L\" to \"two\"\ncatch e\n  put e\nend try");
    assert_eq!(
        out,
        vec![
            "true true",
            "true",
            "1,3",
            "line 1 of field 1",
            "line 2 of field 1|b",
            "[]",
            "false",
            "The hilitedLine is line numbers, such as 1,4, not \"two\""
        ]
    );
}

#[test]
fn a_click_in_a_field_that_isn_t_a_list_is_left_to_the_page() {
    // LFD-4: not a list field, not locked, or its autoHilite is false.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source("create field \"F\"\nput \"a\" into field \"F\"", &mut host)
        .unwrap();
    assert!(!interp.list_click("field \"F\"", 1, false, false).unwrap());
    interp
        .run_source(
            "set the listBehavior of field \"F\" to true\nset the lockText of field \"F\" to false",
            &mut host,
        )
        .unwrap();
    assert!(!interp.list_click("field \"F\"", 1, false, false).unwrap());
    interp
        .run_source(
            "set the lockText of field \"F\" to true\nset the autoHilite of field \"F\" to false",
            &mut host,
        )
        .unwrap();
    assert!(!interp.list_click("field \"F\"", 1, false, false).unwrap());
}

#[test]
fn a_field_s_tab_stops_widths_and_alignment() {
    // TBL-1: a stop less than the one before is measured from it; the
    // tabWidths are the columns' widths; bad values are errors.
    let out = run("create field \"T\"\n\
         set the tabStops of field \"T\" to \"20,100,30\"\n\
         put the tabStops of field \"T\" && the tabWidths of field \"T\"\n\
         set the tabWidths of field \"T\" to \"50,50,80\"\n\
         put the tabStops of field \"T\"\n\
         set the tabAlign of field \"T\" to \"left,Center,right\"\n\
         try\n  set the tabStops of field \"T\" to \"wide\"\ncatch e\n  put e\nend try\n\
         try\n  set the tabAlign of field \"T\" to \"middle\"\ncatch e\n  put e\nend try");
    assert_eq!(
        out,
        vec![
            "20,100,30 20,80,30",
            "50,100,180",
            "The tabStops are pixels from the field's left, such as 100,200, not \"wide\"",
            "The tabAlign is left, center or right for each column, not \"middle\""
        ]
    );
}

#[test]
fn the_table_style_turns_on_grid_lines_and_columns() {
    // TBL-2: the grid, no wrapping, and a column every 75 pixels if the
    // field had no tab stops; its own tab stops stay.
    let out = run("create field \"T\"\n\
         set the style of field \"T\" to \"table\"\n\
         put the style of field \"T\" && the hGrid of field \"T\" && the vGrid of field \"T\" && the dontWrap of field \"T\" && the tabStops of field \"T\"\n\
         create field \"U\"\n\
         set the tabStops of field \"U\" to 40\n\
         set the style of field \"U\" to \"table\"\n\
         put the tabStops of field \"U\"");
    assert_eq!(out, vec!["table true true true 75", "40"]);
}

#[test]
fn the_text_height_follows_the_text_size_until_set() {
    // TBL-4: as OpenXTalk gives it, 4/3 of the textSize rounded down; a
    // new textSize brings it back.
    let out = run("create field \"F\"\n\
         put the textHeight of field \"F\" && the fixedLineHeight of field \"F\"\n\
         set the textHeight of field \"F\" to 30\n\
         put the textHeight of field \"F\"\n\
         set the textSize of field \"F\" to 14\n\
         put the textHeight of field \"F\"\n\
         try\n  set the textHeight of field \"F\" to 2\ncatch e\n  put e\nend try");
    assert_eq!(
        out,
        vec![
            "16 true",
            "30",
            "18",
            "The textHeight is 4 pixels or more, or empty for the textSize's, not \"2\""
        ]
    );
}

#[test]
fn mediatalk_s_table_objects_and_names() {
    // TBL-5: pickList and dataSheet are fields made as tables; MediaTalk's
    // property names are the field's.
    let out = run("create pickList \"Movies\"\n\
         put the style of pickList 1 && the lockText of pickList 1 && the listBehavior of pickList 1 && the multiHilite of pickList 1 && the mediaTalkAddressing of pickList 1\n\
         put the number of fields && the number of pickLists\n\
         set the colWidth of pickList 1 to 120\n\
         put the tabStops of pickList 1 && the colWidth of pickList 1\n\
         set the rowHeight of pickList 1 to 20\n\
         put the textHeight of pickList 1\n\
         set the hilitedRows of pickList 1 to 2\n\
         put the hilitedLine of pickList 1\n\
         create dataSheet \"D\"\n\
         put the lockText of dataSheet \"D\" && the vGrid of dataSheet \"D\" && the mediaTalkAddressing of dataSheet \"D\"\n\
         create pickList \"Q\"\n\
         put the colWidth of pickList \"Q\" && the rowHeight of pickList \"Q\" && the colWidth of dataSheet \"D\"");
    assert_eq!(
        out,
        vec![
            "table true true true true",
            "1 1",
            "120 120",
            "20",
            "2",
            "false true true",
            "150 17 100"
        ]
    );
}

/// A table field "T" whose openCell and closeCell put what they got.
fn table(mediatalk: bool) -> (Interpreter, Capture) {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let script = format!(
        "create field \"T\"\n\
         set the style of field \"T\" to \"table\"\n\
         set the mediaTalkAddressing of field \"T\" to {mediatalk}\n\
         put \"a\" & tab & \"b\" & return & \"c\" & tab & \"d\" into field \"T\"\n\
         set the script of field \"T\" to \"on openCell a, b\" & return & \"put \" & quote & \"open \" & quote & \" & a & comma & b\" & return & \"end openCell\" & return & \"on closeCell a, b\" & return & \"put \" & quote & \"close \" & quote & \" & a & comma & b && cell a, b of me\" & return & \"end closeCell\""
    );
    interp.run_source(&script, &mut host).unwrap();
    (interp, host)
}

#[test]
fn editing_a_table_cell_sends_open_cell_and_close_cell() {
    // TBL-9, TBL-10: entering a cell sends openCell; leaving it with new
    // text puts the text in the cell and sends closeCell; with the same
    // text, nothing. The numbers come as `cell a,b` names the cell: column
    // and row, here.
    let (mut interp, mut host) = table(false);
    assert!(interp.cell_event("field \"T\"", 2, 1, None).unwrap());
    interp.run_to_end(&mut host).unwrap();
    assert!(!interp.cell_event("field \"T\"", 2, 1, Some("c")).unwrap());
    assert!(interp
        .cell_event("field \"T\"", 2, 1, Some("new\tone\ntwo"))
        .unwrap());
    interp.run_to_end(&mut host).unwrap();
    // A cell past the end adds the row and tabs.
    assert!(interp.cell_event("field \"T\"", 3, 3, Some("z")).unwrap());
    interp.run_to_end(&mut host).unwrap();
    // TBL-11: a return typed in a cell is a soft return, numToChar(11),
    // so the rows stay as they were.
    assert_eq!(
        host.out,
        vec!["open 1,2", "close 1,2 new one\u{0B}two", "close 3,3 z"]
    );
    interp
        .run_source(
            "put field \"T\"\nput the number of rows of field \"T\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out[3..], ["a\tb\nnew one\u{0B}two\td\n\t\tz", "3"]);
}

#[test]
fn a_mediatalk_table_s_cell_messages_get_row_then_column() {
    // TBL-10: with mediaTalkAddressing, row then column, as in MediaTalk.
    let (mut interp, mut host) = table(true);
    assert!(interp.cell_event("field \"T\"", 1, 2, Some("B")).unwrap());
    interp.run_to_end(&mut host).unwrap();
    assert_eq!(host.out, vec!["close 1,2 B"]);
}

#[test]
fn only_an_unlocked_table_s_cells_are_edited() {
    // TBL-9: a locked table, or a field that isn't a table, is left alone.
    let (mut interp, mut host) = table(false);
    interp
        .run_source("set the lockText of field \"T\" to true", &mut host)
        .unwrap();
    assert!(!interp.cell_event("field \"T\"", 1, 1, Some("x")).unwrap());
    interp
        .run_source("set the lockText of field \"T\" to false\nset the style of field \"T\" to \"rectangle\"", &mut host)
        .unwrap();
    assert!(!interp.cell_event("field \"T\"", 1, 1, None).unwrap());
    assert!(!interp.cell_event("field \"T\"", 0, 1, None).unwrap());
}

/// A press at `from` let go at `to` with an object tool (TL-3).
fn draw(interp: &mut Interpreter, host: &mut Capture, from: (f64, f64), to: (f64, f64)) -> bool {
    let made = interp
        .edit_event(
            CARD_REF,
            EditEvent::Create {
                from,
                to,
                path: Vec::new(),
                style: String::new(),
                svg: String::new(),
            },
            false,
        )
        .unwrap();
    interp.run_to_end(host).unwrap();
    made
}

#[test]
fn the_pen_tool_makes_a_graphic_from_the_path_drawn() {
    // PEN-1: with the templateGraphic's style `path`, the path the page drew
    // (card coordinates, curves included) becomes the new graphic's
    // SVGPath, unchanged, and the rect is its box with half the line on each
    // side; it reads as a polygon. The view says how it is drawn.
    let (mut interp, mut host) = editing(
        "set the style of the templateGraphic to \"path\"
set the lineSize of the templateGraphic to 2
choose graphic tool",
    );
    let svg = "M100,100 C100,60 180,60 180,100 L180,160 Z";
    let made = interp
        .edit_event(
            CARD_REF,
            EditEvent::Create {
                from: (100.0, 100.0),
                to: (180.0, 160.0),
                path: Vec::new(),
                style: "path".to_string(),
                svg: svg.to_string(),
            },
            false,
        )
        .unwrap();
    interp.run_to_end(&mut host).unwrap();
    assert!(made);
    let out = said(
        &mut interp,
        &mut host,
        "put the svgPath of the last graphic & \"|\" & the rect of the last graphic & \"|\" & the style of the last graphic & \"|\" & (the points of the last graphic is empty)",
    );
    assert_eq!(out, [format!("{svg}|99,69,181,161|polygon|true")]);
}

#[test]
fn polygons_are_drawn_corner_by_corner_and_curves_by_hand() {
    // TL-10: a polygon's corners keep to the grid; a curve keeps the points
    // that show it, not one for every move. What shows meanwhile is the same.
    let (mut interp, mut host) = editing(
        "set the grid to true
set the gridSize to 10
set the style of the templateGraphic to \"polygon\"
choose graphic tool",
    );
    let draw = |interp: &mut Interpreter, host: &mut Capture, path: &[(f64, f64)]| {
        let (from, to) = (path[0], path[path.len() - 1]);
        let shown = interp
            .create_preview(CARD_REF, from, to, (path, "", ""), host)
            .unwrap()
            .expect("shown");
        let path = path.to_vec();
        let made = EditEvent::Create {
            from,
            to,
            path,
            style: String::new(),
            svg: String::new(),
        };
        assert!(interp.edit_event(CARD_REF, made, false).unwrap());
        interp.run_to_end(host).unwrap();
        let points = said(interp, host, "put the points of the selectedObject").join("\n");
        let props = shown.as_array().unwrap().get("props").unwrap().clone();
        let shown = props.as_array().unwrap().get("points").unwrap().clone();
        assert_eq!(shown.text(), points);
        points
    };
    let corners = [(201.0, 199.0), (248.0, 202.0), (251.0, 239.0)];
    assert_eq!(
        draw(&mut interp, &mut host, &corners),
        "200,200\n250,200\n250,240"
    );
    interp
        .run_source(
            "set the style of the templateGraphic to \"curve\"",
            &mut host,
        )
        .unwrap();
    // Across, then down: every pixel of it.
    let mut path: Vec<(f64, f64)> = (0..=40).map(|i| (101.0 + f64::from(i), 203.0)).collect();
    path.extend((1..=30).map(|i| (141.0, 203.0 + f64::from(i))));
    assert_eq!(
        draw(&mut interp, &mut host, &path),
        "101,203\n141,203\n141,233"
    );
}

#[test]
fn a_shape_left_open_is_kept_when_another_tool_is_chosen() {
    // TL-11 (maintainer, 2026-12-20): what the page sends once it sees that
    // the tool changed. The style is what it was begun with.
    let (mut interp, mut host) = editing(
        "set the grid to false
set the style of the templateGraphic to \"rectangle\"
choose browse tool",
    );
    let path = vec![(200.0, 200.0), (260.0, 200.0), (260.0, 240.0)];
    let open = |style: &str| EditEvent::Create {
        from: path[0],
        to: path[2],
        path: path.clone(),
        style: style.to_string(),
        svg: String::new(),
    };
    let shape = "put the style of the last graphic && line 3 of the points of the last graphic && (the selectedObject is empty) && the tool";
    assert!(interp.edit_event(CARD_REF, open("polygon"), false).unwrap());
    interp.run_to_end(&mut host).unwrap();
    assert_eq!(
        said(&mut interp, &mut host, shape),
        ["polygon 260,240 true browse tool"]
    );
    // Command- or Option-click: Edit, with the new shape still selected.
    said(&mut interp, &mut host, "choose graphic tool");
    assert!(interp.edit_event(CARD_REF, open("curve"), false).unwrap());
    interp.run_to_end(&mut host).unwrap();
    assert!(interp
        .edit_event(CARD_REF, EditEvent::Pointer, false)
        .unwrap());
    interp.run_to_end(&mut host).unwrap();
    assert_eq!(
        said(&mut interp, &mut host, shape),
        ["curve 260,240 false pointer tool"]
    );
    // Only while drawing.
    said(&mut interp, &mut host, "choose browse tool");
    assert!(!interp
        .edit_event(CARD_REF, EditEvent::Pointer, false)
        .unwrap());
}

#[test]
fn a_control_just_drawn_is_selected_and_the_delete_key_deletes_it() {
    // TL-9 (maintainer, 2026-12-19): the tool stays the graphic tool.
    let (mut interp, mut host) = editing(
        "set the grid to false
set the script of this card to \"on deleteKey; put quote & card & quote; end deleteKey\"
choose graphic tool",
    );
    let count = "put the number of graphics && the tool";
    let before = said(&mut interp, &mut host, count);
    let key = |interp: &mut Interpreter, host: &mut Capture, name: &str, args: &[&str]| {
        let args = args.iter().map(|a| a.to_string()).collect();
        interp.send_event_with(CARD_REF, name, args).unwrap();
        interp.run_to_end(host).unwrap();
    };
    assert!(draw(&mut interp, &mut host, (200.0, 200.0), (250.0, 250.0)));
    let rect = "put the rect of the selectedObject";
    assert_eq!(said(&mut interp, &mut host, rect), ["200,200,251,251"]);
    key(&mut interp, &mut host, "arrowKey", &["right"]);
    assert_eq!(said(&mut interp, &mut host, rect), ["201,200,252,251"]);
    key(&mut interp, &mut host, "deleteKey", &[]);
    assert_eq!(said(&mut interp, &mut host, count), before);
    // Undo brings it back; then it is deleted with Backspace.
    key(&mut interp, &mut host, "undoKey", &[]);
    assert_ne!(said(&mut interp, &mut host, count), before);
    interp
        .run_source("select the last graphic", &mut host)
        .unwrap();
    key(&mut interp, &mut host, "backspaceKey", &[]);
    assert_eq!(said(&mut interp, &mut host, count), before);
    // With nothing selected, the key is the card's again.
    host.out.clear();
    key(&mut interp, &mut host, "deleteKey", &[]);
    assert_eq!(host.out, ["\"card\""]);
}

#[test]
fn a_new_shape_shows_as_it_would_be_made() {
    // TL-8: the template, the grid, and the line count, and nothing is
    // kept: no object, no id used, no message.
    let (mut interp, mut host) = editing(
        "set the script of this card to \"on newGraphic; put the long id of the target && the rect of the target; end newGraphic\"
set the gridSize to 10
set the style of the templateGraphic to \"oval\"
set the lineSize of the templateGraphic to 3
choose graphic tool",
    );
    let before = said(&mut interp, &mut host, "put the number of graphics");
    let mut show = |interp: &mut Interpreter, from, to| -> Option<(String, String, String)> {
        let view = interp
            .create_preview(CARD_REF, from, to, (&[], "", ""), &mut host)
            .unwrap()?;
        let props = view.as_array().unwrap().get("props").unwrap().clone();
        let prop = |k: &str| {
            let value = props.as_array().unwrap().get(k);
            value.map(|v| v.text().to_string()).unwrap_or_default()
        };
        Some((prop("rect"), prop("style"), prop("linesize")))
    };
    let oval = |rect: &str| Some((rect.to_string(), "oval".to_string(), "3".to_string()));
    assert_eq!(
        show(&mut interp, (203.0, 202.0), (268.0, 251.0)),
        oval("200,200,270,250")
    );
    assert_eq!(
        show(&mut interp, (203.0, 202.0), (301.0, 299.0)),
        oval("200,200,300,300")
    );
    let mut host = Capture::default();
    assert_eq!(
        said(&mut interp, &mut host, "put the number of graphics"),
        before
    );
    assert!(host.out.is_empty(), "{:?}", host.out);
    // What is then made is the same, with the id it would have had.
    assert!(draw(&mut interp, &mut host, (203.0, 202.0), (301.0, 299.0)));
    assert!(host.out[0].ends_with(" 200,200,300,300"), "{:?}", host.out);
    let first = host.out[0]
        .split(' ')
        .nth(2)
        .unwrap()
        .parse::<i64>()
        .unwrap();
    // None on a control already there: a press selects it.
    assert!(interp
        .create_preview(
            CARD_REF,
            (250.0, 250.0),
            (280.0, 280.0),
            (&[], "", ""),
            &mut host
        )
        .unwrap()
        .is_none());
    assert!(draw(&mut interp, &mut host, (310.0, 310.0), (330.0, 330.0)));
    let second = host.out[1]
        .split(' ')
        .nth(2)
        .unwrap()
        .parse::<i64>()
        .unwrap();
    assert_eq!(second, first + 1);
}

#[test]
fn an_object_tool_draws_a_new_control() {
    // TL-3: as observed in OXT-Beyond 9.7.1 (2026-12-11), with the grid off.
    let (mut interp, mut host) = editing(
        "set the grid to false\nset the script of this card to \"on newButton; put the short name of the target && the rect of the target; end newButton\" & return & \"on newGraphic; put the style of the target && the points of the target; end newGraphic\"\nchoose button tool",
    );
    // A drag: from the press to a pixel past the release, whichever way.
    assert!(draw(&mut interp, &mut host, (50.0, 300.0), (250.0, 380.0)));
    assert!(draw(&mut interp, &mut host, (300.0, 200.0), (200.0, 120.0)));
    // A click: a button 102 by 22 around it.
    assert!(draw(&mut interp, &mut host, (100.0, 100.0), (100.0, 100.0)));
    assert_eq!(
        host.out,
        vec![
            "button id 7 50,300,251,381",
            "button id 8 200,120,301,201",
            "button id 9 49,89,151,111"
        ]
    );
    // A click on one of them selects it and makes none (OXT-Beyond's second
    // click on a new button made no other).
    assert!(!draw(
        &mut interp,
        &mut host,
        (100.0, 100.0),
        (100.0, 100.0)
    ));
    let after = "put the tool && the number of buttons && word 1 to 3 of the selectedObject";
    assert_eq!(
        said(&mut interp, &mut host, after),
        vec!["button tool 6 button id 9"]
    );
    // A line graphic goes from the press to the release.
    host.out.clear();
    said(
        &mut interp,
        &mut host,
        "choose graphic tool\nset the style of the templateGraphic to \"line\"",
    );
    draw(&mut interp, &mut host, (30.0, 300.0), (130.0, 330.0));
    assert_eq!(
        host.out.last().map(String::as_str),
        Some("line 30,300\n130,330")
    );
    // A field click: 250 by 56; the grid snaps a drag's corners.
    let field = "put the rect of last field";
    said(&mut interp, &mut host, "choose field tool");
    draw(&mut interp, &mut host, (200.0, 250.0), (200.0, 250.0));
    assert_eq!(said(&mut interp, &mut host, field), vec!["75,222,325,278"]);
    said(
        &mut interp,
        &mut host,
        "set the grid to true\nset the gridSize to 4",
    );
    draw(&mut interp, &mut host, (50.0, 50.0), (150.0, 90.0));
    assert_eq!(said(&mut interp, &mut host, field), vec!["52,52,152,92"]);
}

#[test]
fn undo_takes_back_a_drawn_control_and_redo_makes_it_again() {
    // TL-3 with EDM-10.
    let (mut interp, mut host) = editing("set the grid to false\nchoose button tool");
    draw(&mut interp, &mut host, (10.0, 200.0), (60.0, 230.0));
    let count = "put the number of buttons && (there is a button id 7)";
    assert_eq!(said(&mut interp, &mut host, count), vec!["4 true"]);
    assert_eq!(
        said(&mut interp, &mut host, &format!("undo\n{count}")),
        vec!["", "3 false"]
    );
    assert_eq!(
        said(&mut interp, &mut host, &format!("redo\n{count}")),
        vec!["4 true"]
    );
}

#[test]
fn paint_tools_and_palettes_draw_nothing() {
    // TL-3: the rectangle tool paints (not yet), and it is the browse
    // tool's work in a palette.
    let (mut interp, mut host) = editing("choose rectangle tool");
    assert!(!draw(&mut interp, &mut host, (10.0, 200.0), (60.0, 230.0)));
    let (mut interp, mut host) = editing("palette this stack\nchoose button tool");
    assert!(!draw(&mut interp, &mut host, (10.0, 200.0), (60.0, 230.0)));
    assert_eq!(
        said(&mut interp, &mut host, "put the number of buttons"),
        vec!["3"]
    );
}

#[test]
fn a_double_click_nothing_handles_is_a_plain_click() {
    // EVT-9: HyperCard stacks have no mouseDoubleUp; theirs is mouseUp.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create button \"A\"\nset the script of button \"A\" to \"on mouseUp; put up; end mouseUp\"\ncreate button \"B\"\nset the script of button \"B\" to \"on mouseUp; put up; end mouseUp\" & return & \"on mouseDoubleUp; put twice; end mouseDoubleUp\"",
            &mut host,
        )
        .unwrap();
    for (button, message) in [
        ("A", "mouseDoubleUp"),
        ("B", "mouseDoubleUp"),
        ("B", "mouseUp"),
    ] {
        interp
            .run_source(
                &format!("put the long id of button \"{button}\""),
                &mut host,
            )
            .unwrap();
        let reference = host.out.pop().unwrap();
        interp.send_event(&reference, message).unwrap();
        interp.run_to_end(&mut host).unwrap();
    }
    assert_eq!(host.out, vec!["up", "twice", "up"]);
}

#[test]
fn the_edit_menu_works_on_the_selection_where_the_system_does_not() {
    // MNU-24: xtEditMenu does Edit > Select All, Clear, and the rest in a
    // web page. With the Pointer tool, Select All selects the visible
    // controls on the card the topStack shows (maintainer, 2026-12-12),
    // whatever the defaultStack, which it leaves as it was; Clear deletes
    // them. With the Browse tool it selects the focused field's text.
    let out = run(r#"
create stack "Back"
create button "X"
create stack "Front"
create button "A"
create button "B"
create button "Hidden"
hide button "Hidden"
go stack "Front"
choose pointer tool
set the defaultStack to "Back"
xtEditMenu "Select All"
put the number of lines of the selectedObject
put the short name of the defaultStack
xtEditMenu "Clear"
put the number of controls of card 1 of stack "Front" && the number of controls of card 1 of stack "Back"
"#);
    assert_eq!(out, ["2", "Back", "1 1"]);
}

// ----- the Script Editor (IDE-6) ----------------------------------------------

const GO_BUTTON: &str = r#"
create button "Go"
set the script of button "Go" to "on mouseUp" & return & "beep" & return & "end mouseUp"
"#;

#[test]
fn edit_the_script_of_opens_it_in_a_tab() {
    let out = run(&format!(
        "{GO_BUTTON}
edit the script of button \"Go\"
put field \"Script\" of stack \"Script Editor\"
edit script of this card
put the text of button \"Tabs\" of stack \"Script Editor\"
put the menuHistory of button \"Tabs\" of stack \"Script Editor\"
-- Opened again, its tab is shown, not a second one.
edit the script of button \"Go\"
put the menuHistory of button \"Tabs\" of stack \"Script Editor\"
put the number of lines of the cObjects of stack \"Script Editor\"
-- The script that asked goes on with its own stack.
put the short name of button \"Go\""
    ));
    assert_eq!(
        out,
        [
            "on mouseUp\nbeep\nend mouseUp",
            "button \"Go\"\ncard id 2",
            "2",
            "1",
            "2",
            "Go"
        ]
    );
}

#[test]
fn apply_keeps_the_old_script_until_the_new_one_compiles() {
    let out = run(&format!(
        "{GO_BUTTON}
edit the script of button \"Go\"
put \"on mouseUp\" & return & \"put (1\" & return & \"end mouseUp\" into field \"Script\" of stack \"Script Editor\"
xtEditorApply
put field \"Status\" of stack \"Script Editor\"
put the script of button \"Go\"
put \"on mouseUp\" & return & \"put 2\" & return & \"end mouseUp\" into field \"Script\" of stack \"Script Editor\"
xtEditorApply
put field \"Status\" of stack \"Script Editor\"
put the script of button \"Go\""
    ));
    assert_eq!(out.len(), 4, "{out:?}");
    assert!(out[0].contains("(script line 2)"), "{}", out[0]);
    assert_eq!(out[1], "on mouseUp\nbeep\nend mouseUp");
    assert_eq!(out[2], "Applied.");
    assert_eq!(out[3], "on mouseUp\nput 2\nend mouseUp");
}

#[test]
fn switching_tabs_keeps_each_scripts_edits() {
    let out = run(&format!(
        "{GO_BUTTON}
edit the script of button \"Go\"
put \"-- edited\" into field \"Script\" of stack \"Script Editor\"
edit the script of this card
set the menuHistory of button \"Tabs\" of stack \"Script Editor\" to 1
put field \"Script\" of stack \"Script Editor\"
put the script of button \"Go\" is \"-- edited\""
    ));
    assert_eq!(out, ["-- edited", "false"]);
}

#[test]
fn closing_a_changed_tab_asks_first() {
    let mut interp = Interpreter::new();
    // Buttons: Cancel (0), Don't Apply (1), Apply (2).
    let mut host = Capture {
        answers: vec![0, 2],
        ..Capture::default()
    };
    interp
        .run_source(
            &format!(
                "{GO_BUTTON}
edit the script of button \"Go\"
put \"on mouseUp\" & return & \"put 3\" & return & \"end mouseUp\" into field \"Script\" of stack \"Script Editor\"
xtEditorClose
put the number of lines of the cObjects of stack \"Script Editor\"
xtEditorClose
put the script of button \"Go\"
put the cObjects of stack \"Script Editor\" is empty"
            ),
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["1", "on mouseUp\nput 3\nend mouseUp", "true"]);
    assert_eq!(host.prompts.len(), 2, "{:?}", host.prompts);
    assert!(
        host.prompts[0].contains("button \"Go\""),
        "{}",
        host.prompts[0]
    );
}

#[test]
fn closing_the_window_with_changes_asks_and_cancel_keeps_it_open() {
    let mut interp = Interpreter::new();
    let mut host = Capture {
        answers: vec![0],
        ..Capture::default()
    };
    interp
        .run_source(
            &format!(
                "{GO_BUTTON}
edit the script of button \"Go\"
put \"-- changed\" into field \"Script\" of stack \"Script Editor\"
put the long id of stack \"Script Editor\" into tEditor
put tEditor"
            ),
            &mut host,
        )
        .unwrap();
    let editor = host.out.pop().unwrap();
    interp.close_stack(&editor).unwrap();
    interp.run(&mut host).unwrap();
    interp
        .run_source(
            "put \"Script Editor\" is among the lines of the openStacks",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["true"]);
    assert!(
        host.prompts[0].contains("1 script has changes"),
        "{:?}",
        host.prompts
    );
}

#[test]
fn scripts_use_the_script_text_font_and_size() {
    // IDE-7: the global ones, a stack's own first, and open editors follow.
    let out = run(&format!(
        "{GO_BUTTON}
put the scriptTextFont && the scriptTextSize
edit the script of button \"Go\"
put the long id of field \"Script\" of stack \"Script Editor\" into f
put the textFont of f && the textSize of f
set the scriptTextFont to \"Courier\"
set the scriptTextSize to 15
put the textFont of f && the textSize of f
set the scriptTextSize of stack \"Script Editor\" to 20
set the scriptTextSize to 10
put the textFont of f && the textSize of f
set the scriptTextSize of stack \"Script Editor\" to empty
put the textSize of f
show message box
put the textSize of field \"Script\" of stack \"Message Box\"
create stack \"Mine\"
go stack \"Mine\"
create field \"Code\"
set the xtColorScript of field \"Code\" to true
set the scriptTextSize to 13
put the textSize of field \"Code\" of stack \"Mine\" && the textSize of f"
    ));
    assert_eq!(
        out,
        [
            "Menlo 12",
            "Menlo 12",
            "Courier 15",
            "Courier 20",
            "10",
            "10",
            "13 13"
        ]
    );
    let e = run_err("set the scriptTextSize to \"big\"");
    assert!(e.message.contains("a number above 0"), "{}", e.message);
}

#[test]
fn the_script_editors_controls_follow_its_window() {
    let out = run(&format!(
        "{GO_BUTTON}
edit the script of button \"Go\"
put the label of stack \"Script Editor\"
set the rect of stack \"Script Editor\" to 100,100,900,700
repeat for each item tName in \"Apply,Close Tab\"
  put the rect of button tName of stack \"Script Editor\"
end repeat
put the rect of field \"Script\" of stack \"Script Editor\""
    ));
    assert_eq!(
        out,
        [
            "Script of button \"Go\"",
            "716,570,796,594",
            "630,570,710,594",
            // IDE-25: after the line numbers.
            "224,30,796,566"
        ]
    );
}

#[test]
fn the_handler_list_follows_the_script_and_the_caret() {
    // IDE-11: the script's textChanged and selectionChanged keep it up to
    // date; a click in it goes to a handler.
    let out = run(&format!(
        "{GO_BUTTON}
edit the script of button \"Go\"
put \"-- on no\" & return & \"on mouseUp\" & return & \"on\" & return & \"end mouseUp\" & return & \"private function twice(x)\" & return & \"end twice\" into field \"Script\" of stack \"Script Editor\"
send \"textChanged\" to field \"Script\" of stack \"Script Editor\"
put field \"Handlers\" of stack \"Script Editor\"
select line 6 of field \"Script\" of stack \"Script Editor\"
send \"selectionChanged\" to field \"Script\" of stack \"Script Editor\"
put the hilitedLine of field \"Handlers\" of stack \"Script Editor\"
set the hilitedLine of field \"Handlers\" of stack \"Script Editor\" to 1
send \"selectionChanged\" to field \"Handlers\" of stack \"Script Editor\"
put word 2 of the selectedLine
xtPickEditorView \"Handler List\"
put the visible of field \"Handlers\" of stack \"Script Editor\" && the left of field \"Script\" of stack \"Script Editor\""
    ));
    // The line numbers (IDE-25) are still to the script's left.
    assert_eq!(out, ["mouseUp\ntwice()", "2", "2", "false 70"]);
}

#[test]
fn the_handler_list_shows_which_handlers_are_a_parts_own() {
    // IDE-18 (maintainer, 2026-12-19)
    let lines = "part Knob\non mouseUp\nend mouseUp\nfunction turned\nend turned\nend part\n-- between\non mouseUp\nend mouseUp";
    let text = lines.replace('\n', "\" & return & \"");
    let caret = |line: usize| {
        format!(
            "select line {line} of field \"Script\" of stack \"Script Editor\"
send \"selectionChanged\" to field \"Script\" of stack \"Script Editor\"
put \"at\" && the hilitedLine of field \"Handlers\" of stack \"Script Editor\"\n"
        )
    };
    let out = run(&format!(
        "{GO_BUTTON}
edit the script of button \"Go\"
put \"{text}\" into field \"Script\" of stack \"Script Editor\"
send \"textChanged\" to field \"Script\" of stack \"Script Editor\"
put field \"Handlers\" of stack \"Script Editor\"
{}{}{}{}{}",
        caret(1),
        caret(3),
        caret(5),
        caret(7),
        caret(9)
    ));
    let list = "part Knob\n   mouseUp\n   turned()\nmouseUp";
    assert_eq!(out, [list, "at 1", "at 2", "at 3", "at ", "at 4"]);
    // Above the first handler none is chosen, and nothing warns of it.
    let host = run_full(&format!(
        "{GO_BUTTON}
edit the script of button \"Go\"
put \"-- top\" & return & \"on x\" & return & \"end x\" into field \"Script\" of stack \"Script Editor\"
send \"textChanged\" to field \"Script\" of stack \"Script Editor\"
{}",
        caret(1)
    ));
    assert_eq!((host.out, host.warnings), (vec!["at ".to_string()], vec![]));
    // Other scripts can't call a part's handlers, so they aren't offered.
    let out = run(
        "set the script of this card to \"part Knob\" & return & \"on inner\" & return & \"end inner\" & return & \"end part\" & return & \"on outer\" & return & \"end outer\"
create button \"B\"
put xtCallableHandlers(the long id of button \"B\")",
    );
    assert_eq!(out, ["on outer\n"]);
}

#[test]
fn each_script_can_have_a_window_and_switching_keeps_the_edits() {
    // IDE-10
    let out = run(&format!(
        "{GO_BUTTON}
edit the script of button \"Go\"
put \"-- typed\" into field \"Script\" of stack \"Script Editor\"
edit the script of this card
xtPickEditorView \"A Window for Each Script\"
put the openStacks
put the label of stack \"Script Editor\" & return & the label of stack \"Script Editor 2\"
put field \"Script\" of stack \"Script Editor 2\" && the visible of button \"Tabs\" of stack \"Script Editor 2\"
edit the script of this stack
edit the script of button \"Go\"
put the number of lines of xtEditors() && the short name of the topStack
put xtIdeStack(\"Script Editor 3\") && xtIdeStack(\"Script Editor 9\")
xtPickEditorView \"A Window for Each Script\"
put the openStacks
put the text of button \"Tabs\" of stack \"Script Editor\"
put field \"Script\" of stack \"Script Editor\" && the script of button \"Go\" is \"-- typed\"
put xtEditorChanged(the long id of button \"Go\")"
    ));
    assert_eq!(
        out,
        [
            "Script Editor\nScript Editor 2\nUntitled",
            "Script of card id 2\nScript of button \"Go\"",
            "-- typed false",
            "3 Script Editor 2",
            "true false",
            "Script Editor\nUntitled",
            "card id 2\nbutton \"Go\"\nstack \"Untitled\"",
            "false",
            "true"
        ]
    );
}

#[test]
fn popup_button_opens_its_menu_at_a_point_or_the_mouse() {
    // MNU-30: the host shows it, and the choice comes back as a menuPick.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create button \"Sizes\"
set the script of button \"Sizes\" to \"on menuPick x; put x; end menuPick\"
set the text of button \"Sizes\" to \"Thin\" & return & \"Thick\"
popup button \"Sizes\"
popup button \"Sizes\" at 40, 60
put \"on\"",
            &mut host,
        )
        .unwrap();
    let button = "button id 3 of stack id 1".to_string();
    assert_eq!(
        host.menus,
        [(button.clone(), None), (button.clone(), Some((40.0, 60.0)))]
    );
    interp.choose_menu_item(&button, "Thick").unwrap();
    interp.run_to_end(&mut host).unwrap();
    assert_eq!(host.out, ["on", "Thick"]);
    let err = run_err("create button \"A\"\npopup button \"A\" at 5");
    assert!(err.message.contains("at a point"), "{}", err.message);
}

#[test]
fn the_objects_menu_fits_what_is_selected_and_takes_more_items() {
    // IDE-12: a stack's own item sends its message to what added it, with
    // the objects selected.
    let out = run(
        "create button \"Go\"
create field \"Note\"
set the script of this card to \"on addItem; xtAddObjectMenuItem \" & quote & \"Say Names\" & quote & \", \" & quote & \"sayNames\" & quote & \", \" & quote & \"button\" & quote & \"; end addItem\" & return & \"on sayNames pObjects; put the name of pObjects; end sayNames\"
send \"addItem\" to this card
choose pointer tool
select button \"Go\"
xtObjectMenu
put the text of button \"Items\" of stack \"Object Menu\"
xtPickObjectMenu \"Say Names\"
xtPickObjectMenu \"Bring to Front\"
put the layer of button \"Go\"
select button \"Go\" and field \"Note\"
xtObjectMenu
put the last line of the text of button \"Items\" of stack \"Object Menu\"
xtPickObjectMenu \"Edit Script\"
put the number of lines of the cObjects of stack \"Script Editor\"
select empty
xtRemoveObjectMenuItem \"Paste\"
xtObjectMenu
put the text of button \"Items\" of stack \"Object Menu\"
put the short name of this stack && the number of lines of the openStacks",
    );
    assert_eq!(
        out,
        [
            "Edit Script\nEdit Card Script\nEdit Stack Script\nInspector\nCard Inspector\nStack Inspector\n-\nCut\nCopy\nPaste\nDuplicate\nClear\n-\nBring to Front\nSend to Back\n-\n(Edit Points\n(Edit Fill Gradient\n(Edit Line Gradient\n(No Editing Handles\nSay Names",
            "button \"Go\"",
            "2",
            "(No Editing Handles",
            "2",
            "Edit Script\nEdit Stack Script\nInspector\nCard Inspector\nStack Inspector",
            "Untitled 2"
        ]
    );
}

#[test]
fn find_and_replace_in_the_script_editor() {
    // IDE-13, with no page: the field is set by the script.
    let out = run(&format!(
        "{GO_BUTTON}
edit the script of button \"Go\"
put \"put Cat\" & return & \"put cat\" & return & \"put dog\" into field \"Script\" of stack \"Script Editor\"
select before char 1 of field \"Script\" of stack \"Script Editor\"
xtEditorFindMenu \"Find...\"
put the visible of field \"Find\" of stack \"Script Editor\" && the top of field \"Script\" of stack \"Script Editor\"
put \"cat\" into field \"Find\" of stack \"Script Editor\"
put \"bird\" into field \"Replace With\" of stack \"Script Editor\"
xtEditorFindMenu \"Find Next\"
put word 2 to 4 of the selectedChunk
xtEditorFindMenu \"Find Next\"
put word 2 to 4 of the selectedChunk
xtEditorFindMenu \"Find Next\"
put word 2 to 4 of the selectedChunk && field \"Status\" of stack \"Script Editor\"
xtEditorFindMenu \"Find Previous\"
put word 2 to 4 of the selectedChunk && field \"Status\" of stack \"Script Editor\"
xtEditorReplace
put field \"Script\" of stack \"Script Editor\" && word 2 to 4 of the selectedChunk
put \"put\" into field \"Find\" of stack \"Script Editor\"
xtEditorReplaceAll
put field \"Script\" of stack \"Script Editor\" && field \"Status\" of stack \"Script Editor\"
put \"none\" into field \"Find\" of stack \"Script Editor\"
xtEditorFindNext
put field \"Status\" of stack \"Script Editor\"
xtEditorFindBar false
put the visible of button \"Next\" of stack \"Script Editor\" && the top of field \"Script\" of stack \"Script Editor\""
    ));
    assert_eq!(
        out,
        [
            "true 60",
            "5 to 7",
            "13 to 15",
            "5 to 7 From the top again",
            "13 to 15 From the bottom again",
            "put Cat\nput bird\nput dog 5 to 7",
            "bird Cat\nbird bird\nbird dog Replaced 3",
            "Not found",
            "false 30"
        ]
    );
}

#[test]
fn go_to_line_keeps_to_the_lines_there_are() {
    let mut interp = Interpreter::new();
    let mut host = Capture {
        asks: ["2", "99", "x"].map(|a| Some(a.to_string())).to_vec(),
        ..Capture::default()
    };
    interp
        .run_source(
            &format!(
                "{GO_BUTTON}
edit the script of button \"Go\"
put \"a\" & return & \"b\" & return & \"c\" into field \"Script\" of stack \"Script Editor\"
repeat 3
  xtEditorFindMenu \"Go to Line...\"
  put word 2 of the selectedLine
end repeat"
            ),
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["2", "3", "3"]);
}

#[test]
fn select_takes_sums_in_its_chunk() {
    // SEL-1: as any chunk does (`char a to a + 1 of x`).
    let out = run("create field \"F\"
put \"abcdef\" into field \"F\"
put 2 into a
select char a to a + 1 of field \"F\"
put the selectedText
select char a + 2 of field \"F\"
put the selectedText");
    assert_eq!(out, ["bc", "d"]);
}

#[test]
fn the_ides_own_windows_stay_in_browse_with_the_pointer_tool() {
    // IDE-14: nothing in the Script Editor can be selected, moved, or
    // deleted by hand, and its messages still reach it.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            &format!(
                "{GO_BUTTON}
choose pointer tool
select button \"Go\"
edit the script of button \"Go\"
xtEditSnippets
go stack \"Script Editor\"
put the id of this card && the id of this stack && the rect of button \"Apply\""
            ),
            &mut host,
        )
        .unwrap();
    let said = host.out.remove(0);
    let ids: Vec<&str> = said.split(' ').collect();
    let card = format!("card id {} of stack id {}", ids[0], ids[1]);
    let at: Vec<f64> = ids[2].split(',').map(|n| n.parse().unwrap()).collect();
    let hit = interp
        .edit_event(&card, press(at[0] + 2.0, at[1] + 2.0), false)
        .unwrap();
    assert!(!hit);
    interp.send_event(&card, "deleteKey").unwrap();
    interp.run_to_end(&mut host).unwrap();
    // The button is still selected in its own stack, and left alone.
    let check = "xtEditMenu \"Clear\"
xtEditMenu \"Cut\"
xtEditMenu \"Duplicate\"
put the selectedObject && there is a button \"Apply\" && the number of buttons of card 1 of stack \"Untitled\"
put the cantModify of stack \"Script Editor\" && the cantModify of stack \"My Snippets\"";
    interp.run_source(check, &mut host).unwrap();
    assert_eq!(host.out, ["button id 3 of stack id 1 true 1", "true true"]);
    let view = crate::json::to_json(&interp.view().unwrap(), crate::json::Layout::Minified, None);
    // Only the stack being made is in edit mode.
    assert_eq!(view.matches("\"editing\":").count(), 1, "{view}");
}

/// A script as `xtIndentScript` leaves it, from one with no indentation.
fn indented(script: &str) -> String {
    let flat: Vec<&str> = script.lines().map(str::trim_start).collect();
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    host.disk.insert("s.txt".into(), flat.join("\n"));
    interp
        .run_source(
            "put url \"file:s.txt\" into t\nput xtIndentScript(t, 0)",
            &mut host,
        )
        .unwrap();
    host.out.remove(0)
}

#[test]
fn tab_puts_each_kind_of_block_s_indentation_right() {
    // IDE-15. Each is as it should be; its indentation is taken away first.
    for script in [
        "on mouseUp\n  if a then\n    beep\n  else if b then\n    beep 2\n  else\n    beep 3\n  end if\nend mouseUp\n\nfunction f x\n  return x\nend f",
        "on x\n  if a then beep\n  else beep 2\n  if a then\n    beep\n  else beep 2\n  if a\n  then\n    beep\n  end if\n  put 1\nend x",
        "on x\n  repeat with i = 1 to 3\n    try\n      beep\n    catch e\n      put e\n    finally\n      put 1\n    end try\n  end repeat\nend x",
        "on x\n  switch a\n    case 1\n    case 2\n      beep\n      break\n    default\n      put 1\n  end switch\nend x",
        "local a\non x -- if then\n  put \"if x then\" -- repeat\n  put \"a -- b\" into \\\n      c\n  if a and \\\n      b then\n    beep\n  end if\nend x",
        "on x; beep; end x\nprivate command y\n  if a then; beep; end if\n  beep\nend y",
        "part dial\n  property value default 1\n  on mouseUp\n    beep\n  end mouseUp\nend part",
        // A forgotten `end if` spoils only its own handler.
        "on x\n  if a then\n    beep\nend x\non y\n  beep\nend y",
    ] {
        assert_eq!(indented(script), script);
    }
}

#[test]
fn tab_in_the_script_keeps_the_caret_in_its_place() {
    let out = run(&format!(
        "{GO_BUTTON}
edit the script of button \"Go\"
put \"on x\" & return & \"beep\" & return & return & \"end x\" into field \"Script\" of stack \"Script Editor\"
select after char 2 of line 2 of field \"Script\" of stack \"Script Editor\"
send \"tabKey\" to field \"Script\" of stack \"Script Editor\"
put field \"Script\" of stack \"Script Editor\"
put word 2 to 4 of the selectedChunk
select before char 13 of field \"Script\" of stack \"Script Editor\"
send \"tabKey\" to field \"Script\" of stack \"Script Editor\"
put the length of line 3 of field \"Script\" of stack \"Script Editor\" && word 2 to 4 of the selectedChunk
put xtWordAt(\"put mouseLoc\", 7) && xtWordAt(\"put mouseLoc\", 13) & xtWordAt(\"a + b\", 4)"
    ));
    assert_eq!(
        out,
        [
            "on x\n  beep\n\nend x",
            "10 to 9",
            "2 15 to 14",
            "mouseLoc mouseLoc"
        ]
    );
}

#[test]
fn the_word_at_the_caret_is_looked_up_in_the_dictionary() {
    // IDE-16: only a name goes into the page's address.
    let out = run(&format!(
        "{GO_BUTTON}
edit the script of button \"Go\"
put \"put the mouseLoc\" into field \"Script\" of stack \"Script Editor\"
select before char 12 of field \"Script\" of stack \"Script Editor\"
xtEditorFindMenu \"Look Up in Dictionary\"
put the url of browser \"Page\" of stack \"Dictionary\"
xtShowDictionary \"a') + b\"
put the url of browser \"Page\" of stack \"Dictionary\""
    ));
    let page = "dictionary.html#word=mouseLoc";
    assert_eq!(out, [page, page]);
}

#[test]
fn a_gradient_s_handles_move_its_points_while_its_edit_mode_names_it() {
    // GRD-7, as OXT's editMode fillGradient and strokeGradient do.
    let mut host = Capture::default();
    let mut interp = Interpreter::new();
    let setup = r#"
create graphic "G"
set the rect of graphic "G" to 0,0,100,100
set the fillGradient["type"] of graphic "G" to "radial"
"#;
    interp.run_source(setup, &mut host).unwrap();
    let handle = |key: &str, x, y| EditEvent::GradientPoint {
        control: "graphic id 3 of stack id 1".to_string(),
        key: key.to_string(),
        x,
        y,
    };
    let said = |interp: &mut Interpreter, host: &mut Capture, src: &str| {
        host.out.clear();
        interp.run_source(src, host).unwrap();
        host.out.join(" | ")
    };
    let pull = |interp: &mut Interpreter, host: &mut Capture, event| {
        let hit = interp.edit_event(CARD_REF, event, false).unwrap();
        interp.run_to_end(host).unwrap();
        hit
    };
    let show = "put the fillGradient[\"to\"] of graphic \"G\"";
    // Not while its editMode is none, nor for the other gradient.
    assert!(!pull(&mut interp, &mut host, handle("to", 30.0, 60.0)));
    said(
        &mut interp,
        &mut host,
        "set the editMode of graphic \"G\" to \"strokeGradient\"",
    );
    assert!(!pull(&mut interp, &mut host, handle("to", 30.0, 60.0)));
    said(
        &mut interp,
        &mut host,
        "set the editMode of graphic \"G\" to \"fillGradient\"",
    );
    assert!(pull(&mut interp, &mut host, handle("to", 30.4, 60.0)));
    assert_eq!(said(&mut interp, &mut host, show), "30,60");
    assert!(
        !pull(&mut interp, &mut host, handle("to", 30.0, 60.0)),
        "already there"
    );
    assert!(!pull(&mut interp, &mut host, handle("ramp", 1.0, 1.0)));
    assert_eq!(
        said(&mut interp, &mut host, &format!("undo\n{show}")),
        "88,50"
    );
    assert_eq!(
        said(&mut interp, &mut host, &format!("redo\n{show}")),
        "30,60"
    );
    assert_eq!(
        said(
            &mut interp,
            &mut host,
            "put the fillGradient[\"type\"] of graphic \"G\""
        ),
        "radial"
    );
}

#[test]
fn ide_25_the_script_editor_numbers_its_lines() {
    // IDE-25 (maintainer, 2026-12-24): on unless turned off, as in OXT; two
    // lines more than the script, scrolled with it; View > Line Numbers.
    let out = run(&format!(
        "{GO_BUTTON}
edit the script of button \"Go\"
put \"on mouseUp\" & return & \"  beep\" & return & \"end mouseUp\" into field \"Script\" of stack \"Script Editor\"
send \"textChanged\" to field \"Script\" of stack \"Script Editor\"
put field \"Line Numbers\" of stack \"Script Editor\"
set the vScroll of field \"Script\" of stack \"Script Editor\" to 12
put the vScroll of field \"Line Numbers\" of stack \"Script Editor\"
put the right of field \"Line Numbers\" of stack \"Script Editor\" < the left of field \"Script\" of stack \"Script Editor\"
xtPickEditorView \"Line Numbers\"
put the visible of field \"Line Numbers\" of stack \"Script Editor\" && the left of field \"Script\" of stack \"Script Editor\"
put line 2 of the text of button \"View\" of stack \"Script Editor\"
xtPickEditorView \"Line Numbers\"
put line 2 of the text of button \"View\" of stack \"Script Editor\""
    ));
    assert_eq!(
        out,
        [
            "1\n2\n3\n4\n5",
            "12",
            "true",
            "false 178",
            "Line Numbers",
            "!cLine Numbers"
        ]
    );
}

#[test]
fn edt_3_only_the_edited_group_is_shown_and_selected() {
    // G, with a button in it, and buttons A and B on the card.
    let inside = [(press(20.0, 110.0), false)];
    let over_a = [(press(20.0, 20.0), false)];
    assert_eq!(edit("start editing group \"G\"", &inside).0, vec!["In"]);
    assert!(!edit("start editing group \"G\"", &over_a)
        .0
        .contains(&"A".to_string()));
    let after = "start editing group \"G\"\nstop editing";
    assert_eq!(edit(after, &inside).0, vec!["G"]);

    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let setup = r#"create group "Long"
set the rect of group "Long" to 10,10,110,60
set the lockLoc of group "Long" to true
set the vScrollbar of group "Long" to true
create button "Far" in group "Long"
set the rect of button "Far" to 20,300,80,320
set the vScroll of group "Long" to 40
create button "Out"
select button "Out"
start editing group "Long"
put the number of lines of the selectedObjects"#;
    interp.run_source(setup, &mut host).unwrap();
    // What was selected outside the group isn't any more.
    assert_eq!(host.out, ["0"]);
    let shown = |interp: &Interpreter| {
        let view = interp.view().unwrap();
        let window = view.as_array().unwrap().get("windows").unwrap().clone();
        let window = window.as_array().unwrap().get("1").unwrap().clone();
        let window = window.as_array().unwrap();
        let names: Vec<String> = window
            .get("parts")
            .and_then(|p| p.as_array())
            .map(|parts| {
                parts
                    .iter()
                    .filter_map(|(_, p)| {
                        let props = p.as_array()?.get("props")?.as_array()?;
                        Some(props.get("name")?.text().to_string())
                    })
                    .collect()
            })
            .unwrap_or_default();
        let rect = window.get("editRect").map(|r| r.text().to_string());
        (names, rect)
    };
    // On the card itself, so nothing clips or scrolls it.
    assert_eq!(
        shown(&interp),
        (vec!["Far".to_string()], Some("10,10,110,60".to_string()))
    );
    interp.run_source("stop editing", &mut host).unwrap();
    assert_eq!(
        shown(&interp),
        (vec!["Long".to_string(), "Out".to_string()], None)
    );
    // Another card, without the group, is whole.
    let more = "start editing group \"Long\"\ncreate card\ncreate button \"New\"";
    interp.run_source(more, &mut host).unwrap();
    assert_eq!(shown(&interp), (vec!["New".to_string()], None));
}

#[test]
fn edt_4_the_objects_menu_edits_a_group() {
    let out = run(r#"create group "G"
create button "In" in group "G"
choose pointer tool
select group "G"
xtObjectMenu
put ("Edit Group" is among the lines of the text of button "Items" of stack "Object Menu") && line 1 of the text of button "Items" of stack "Object Menu"
xtPickObjectMenu "Edit Group"
put the editBackground of this stack && (the selectedObjects is empty)
select button "In"
xtObjectMenu
put ("Edit Group" is among the lines of the text of button "Items" of stack "Object Menu") && line 1 of the text of button "Items" of stack "Object Menu"
xtPickObjectMenu "Stop Editing Group"
put the editBackground of this stack
xtObjectMenu
put ("Edit Group" is among the lines of the text of button "Items" of stack "Object Menu") && line 1 of the text of button "Items" of stack "Object Menu""#);
    assert_eq!(
        out,
        [
            "true Edit Script",
            "true true",
            "false Stop Editing Group",
            "false",
            "false Edit Script",
        ]
    );
}

#[test]
fn grc_33_the_objects_menu_sets_the_edit_mode_of_graphics() {
    let out = run(r#"create graphic "P"
set the style of graphic "P" to "polygon"
set the points of graphic "P" to "10,10" & return & "60,10" & return & "40,50"
create graphic "R"
set the style of graphic "R" to "rectangle"
set the fillGradient["type"] of graphic "R" to "linear"
create button "B"
choose pointer tool
select graphic "P"
show4
xtPickObjectMenu "Edit Points"
put the editMode of graphic "P"
show4
xtPickObjectMenu "Edit Points"
put the editMode of graphic "P"
select graphic "P" and graphic "R"
show4
xtPickObjectMenu "Edit Fill Gradient"
put the editMode of graphic "P" && the editMode of graphic "R"
xtPickObjectMenu "No Editing Handles"
put the editMode of graphic "P" && the editMode of graphic "R"
select graphic "P" and button "B"
show4
on show4
  xtObjectMenu
  get the text of button "Items" of stack "Object Menu"
  replace return with "/" in it
  put char (offset("Send to Back", it) + 15) to -1 of it
end show4"#);
    let menu = |points: &str, fill: &str, none: &str| {
        format!("{points}Edit Points/{fill}Edit Fill Gradient/(Edit Line Gradient/{none}No Editing Handles")
    };
    assert_eq!(
        out,
        [
            menu("!n", "(", "!c").as_str(),
            "polygon",
            menu("!c", "(", "!n").as_str(),
            "none",
            menu("!n", "!n", "!c").as_str(),
            "none fillGradient",
            "none none",
            // Gray with anything else selected.
            menu("(", "(", "(").as_str(),
        ]
    );
}
