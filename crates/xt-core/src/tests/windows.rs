//! Tests of windows, menus, events, geometry, and effects.

use super::*;

const EDIT_MENU: &str = r#"
create button "Edit"
set the style of button "Edit" to "menu"
put "&Copy/C" & return & "(Paste/V" & return & "-" & return & "Recent" & return & tab & "a.txt" into tItems
set the text of button "Edit" to tItems
set the script of button "Edit" to "on menuPick pItem; put picked && pItem; end menuPick"
"#;

/// A test host that shows windows, so modal stacks make scripts wait.
#[derive(Default)]
pub(super) struct Windowed(pub(super) Capture);

impl Host for Windowed {
    fn message(&mut self, text: &str) {
        self.0.message(text);
    }
    fn warn(&mut self, w: &crate::Warning) {
        self.0.warn(w);
    }
    fn answer(&mut self, prompt: &str, buttons: &[String]) -> Pending<usize> {
        self.0.answer(prompt, buttons)
    }
    fn shows_windows(&self) -> bool {
        true
    }
}

/// A host that shows windows on one screen, 1024 by 768, of which the
/// system keeps the top 25 and the bottom 68.
#[derive(Default)]
struct OnScreen(Windowed);

impl Host for OnScreen {
    fn message(&mut self, text: &str) {
        self.0.message(text);
    }
    fn warn(&mut self, w: &crate::Warning) {
        self.0.warn(w);
    }
    fn answer(&mut self, prompt: &str, buttons: &[String]) -> Pending<usize> {
        self.0.answer(prompt, buttons)
    }
    fn shows_windows(&self) -> bool {
        true
    }
    // The system keeps a menu bar at the top and a Dock at the bottom.
    fn screen_rects(&self, working: bool) -> String {
        if working {
            "0,25,1024,700"
        } else {
            "0,0,1024,768"
        }
        .to_string()
    }
}

const MODAL_SETUP: &str = r#"
create stack "Ask"
create button "OK"
set the script of button "OK" to "on mouseUp; put clicked; close stack " & quote & "Ask" & quote & "; end mouseUp"
go stack "Untitled"
"#;

const VIEW_MENU: &str = r#"
create menu "View"
put "Ruler,Grid,Zoom" into menu "View" with menuMessages "showRuler,,zoomIn"
"#;

fn transition_of(interp: &Interpreter) -> Option<String> {
    let view = interp.view().unwrap();
    view.as_array()
        .and_then(|a| a.get("transition"))
        .map(|v| v.text().to_string())
}

/// A card with controls linked as OpenXTalk's Geometry pane does it: their
/// settings and places are those of a real test stack.
const GEOMETRY: &str = r#"on link what, who, piece, side, how, far, ref
  put the cREVGeometry of btn who into g
  put true into g["Master"]
  put true into g["Master," & piece]
  put side into g["Master," & piece & "ObjectSide"]
  put how into g["Master," & piece & "Absolute"]
  put far into g["Master," & piece & "Distance"]
  put ref into g["Master," & piece & "ObjectRef"]
  put what into g["Master,cardRanking"]
  set the cREVGeometry of btn who to g
end link
on show9 x
  put x && the rect of btn "move" && the rect of btn "part" && the rect of btn "all" && the rect of btn "tied" into t
  put t
end show9
set the rect of this stack to "0,0,300,600"
create button "tied"
create button "move"
create button "part"
create button "all"
set the rect of btn "tied" to "0,0,10,10"
set the rect of btn "move" to "138,84,266,110"
set the rect of btn "part" to "12,16,160,39"
set the rect of btn "all" to "16,140,266,572"
put 77 into u["revUniqueID"]
set the cREVGeneral of btn "move" to u
link 1, "move", "moveH", "Right", true, -98, "card"
link 2, "part", "scaleLeft", "Left", true, 12, "card"
link 2, "part", "scaleRight", "Right", false, -0.4663299663, "card"
link 3, "all", "scaleRight", "Right", true, -34, "Card"
link 3, "all", "scaleBottom", "Bottom", true, -28, "card"
link 4, "tied", "scaleLeft", "right", true, 5, "77"
link 4, "tied", "scaleRight", "right", true, 15, "77"
"#;

// ----- the toolkit backend interface (BKD-1 to BKD-3) -------------------------

#[test]
fn an_event_from_a_backend_runs_the_handler() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create button \"Go\"\nset the script of button \"Go\" to \"on mouseUp; put the short name of the target; end mouseUp\"",
            &mut host,
        )
        .unwrap();
    interp
        .send_event("button id 3 of stack id 1", "mouseUp")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.out, vec!["Go"]);
    // A message nobody handles is ignored.
    interp
        .send_event("button id 3 of stack id 1", "mouseEnter")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert!(interp
        .send_event("button id 99 of stack id 1", "mouseUp")
        .is_err());
}

#[test]
fn an_event_travels_the_message_path_and_can_wait_for_a_dialog() {
    let mut interp = Interpreter::new();
    let mut host = later_host();
    host.later = false;
    interp
        .run_source(
            "create button \"Ask\"\nset the script of this card to \"on mouseUp; answer Clicked with OK; put it; end mouseUp\"",
            &mut host,
        )
        .unwrap();
    host.later = true;
    interp
        .send_event("button id 3 of stack id 1", "mouseUp")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    interp.reply(HostReply::Button(0)).unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.out, vec!["OK"]);
}

#[test]
fn a_backend_can_set_a_property() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source("create field \"Notes\"", &mut host)
        .unwrap();
    interp
        .set_property("field id 3 of stack id 1", "text", "typed by hand")
        .unwrap();
    interp.run_source("put field \"Notes\"", &mut host).unwrap();
    assert_eq!(host.out, vec!["typed by hand"]);
    assert!(interp
        .set_property(
            "field id 3 of stack id 1",
            "rect",
            Value::from(Array::new())
        )
        .is_err());
}

#[test]
fn the_view_lists_what_to_show() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"
create background
create button "Behind" in this background
create button "Front"
set the rect of button "Front" to "10,10,90,34"
create group "Box"
create field "Inside" in group "Box"
"#,
            &mut host,
        )
        .unwrap();
    let view = interp.view().unwrap();
    let view = view.as_array().unwrap();
    let card = view.get("card").and_then(Value::as_array).unwrap();
    assert_eq!(
        card.get("ref"),
        Some(&Value::from("card id 2 of stack id 1"))
    );
    let parts = view.get("parts").and_then(Value::as_array).unwrap();
    let names: Vec<String> = parts
        .iter()
        .map(|(_, p)| {
            let p = p.as_array().unwrap();
            let props = p.get("props").and_then(Value::as_array).unwrap();
            format!(
                "{} {}",
                p.get("kind").unwrap().text(),
                props.get("name").unwrap().text()
            )
        })
        .collect();
    // The background's parts come first: they are behind the card's.
    assert_eq!(names, vec!["button Behind", "button Front", "group Box"]);
    let front = parts.get("2").and_then(Value::as_array).unwrap();
    let props = front.get("props").and_then(Value::as_array).unwrap();
    assert_eq!(props.get("rect"), Some(&Value::from("10,10,90,34")));
    let group = parts.get("3").and_then(Value::as_array).unwrap();
    let inside = group.get("parts").and_then(Value::as_array).unwrap();
    assert_eq!(inside.len(), 1);
}

// ----- windows: open stacks, modes, focus, close (WIN-1 to WIN-6) -------------

#[test]
fn open_stacks_are_front_to_back() {
    let script = r#"
create stack "Two"
create stack "Three"
put the openStacks
put the topStack
go stack "Untitled"
put the openStacks
"#;
    assert_eq!(
        run(script),
        vec![
            "Three\nTwo\nUntitled",
            "stack \"Three\"",
            "Untitled\nThree\nTwo"
        ]
    );
}

#[test]
fn each_stack_remembers_its_card() {
    let script = r#"
create card "Second"
create stack "Other"
go stack "Untitled"
put the short name of this card
"#;
    // Going back to a stack shows the card it showed, not its first card.
    assert_eq!(run(script), vec!["Second"]);
}

#[test]
fn stacks_open_in_modes() {
    let script = r#"
create stack "Tools"
create stack "Main"
palette stack "Tools"
put the mode of stack "Tools"
put the topStack
go stack "Main" as modal
put the mode of stack "Main"
modeless stack "Main"
put the mode of stack "Main"
toplevel stack "Main"
put the mode of stack "Main"
"#;
    assert_eq!(
        run(script),
        // OpenXTalk's numbers (WIN-2): 4 palette, 5 modal, 3 modeless,
        // 1 an editable window.
        vec![
            "4",
            // A palette in front isn't the topStack (WIN-19).
            "stack \"Main\"",
            "5",
            "3",
            "1"
        ]
    );
    assert!(run_err("set the mode of this stack to \"modal\"")
        .message
        .contains("Change a stack's mode"));
    assert!(run_err("go stack \"Untitled\" as floating")
        .message
        .contains("Expected a mode"));
}

#[test]
fn closing_a_stack_closes_its_window_and_sends_close_stack() {
    let script = r#"
create stack "Doc"
set the script of stack "Doc" to "on closeStack; put closing; end closeStack"
close stack "Doc"
put the openStacks
put the short name of this stack
go stack "Doc"
put the openStacks
"#;
    assert_eq!(
        run(script),
        vec!["closing", "Untitled", "Untitled", "Doc\nUntitled"]
    );
}

#[test]
fn mode_and_close_are_still_handler_names() {
    let script = r#"
on palette x
  put "my palette " & x
end palette
on close
  put "my close"
end close
palette 3
close
"#;
    assert_eq!(run(script), vec!["my palette 3", "my close"]);
}

#[test]
fn focusing_a_window_brings_it_front_with_suspend_and_resume() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"
set the script of stack "Untitled" to "on suspendStack; put suspended; end suspendStack"
create stack "Two"
set the script of stack "Two" to "on resumeStack; put resumed; end resumeStack"
go stack "Untitled"
"#,
            &mut host,
        )
        .unwrap();
    host.out.clear();
    interp.focus_stack("stack id 2").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.out, vec!["suspended", "resumed"]);
    interp
        .run_source("put the short name of this stack", &mut host)
        .unwrap();
    assert_eq!(host.out.last().map(String::as_str), Some("Two"));
    // Focusing the window already in front does nothing.
    interp.focus_stack("stack id 2").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
}

#[test]
fn focusing_a_closed_stack_leaves_it_closed() {
    // STA-15: a system window's focus can come after its stack closed.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create stack \"Two\"\nset the script of stack \"Two\" to \"on resumeStack; put resumed; end resumeStack\"\nclose stack \"Two\"",
            &mut host,
        )
        .unwrap();
    host.out.clear();
    interp.focus_stack("stack id 2").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert!(host.out.is_empty());
    interp.run_source("put the openStacks", &mut host).unwrap();
    assert_eq!(host.out.last().map(String::as_str), Some("Untitled"));
}

#[test]
fn moving_a_window_sets_its_rect_and_sends_move_stack() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "set the script of this stack to \"on moveStack; put the rect of me; end moveStack\"",
            &mut host,
        )
        .unwrap();
    interp.move_stack("stack id 1", "50,60,450,360").unwrap();
    interp.run(&mut host).unwrap();
    assert_eq!(host.out, vec!["50,60,450,360"]);
    assert!(interp
        .move_stack("card id 2 of stack id 1", "0,0,1,1")
        .is_err());
}

#[test]
fn the_view_lists_windows_back_to_front() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"
set the label of this stack to "Main window"
create stack "Tools"
palette stack "Tools"
create button "Pen"
"#,
            &mut host,
        )
        .unwrap();
    let view = interp.view().unwrap();
    let windows = view
        .as_array()
        .unwrap()
        .get("windows")
        .and_then(Value::as_array)
        .unwrap();
    let summary: Vec<String> = windows
        .iter()
        .map(|(_, w)| {
            let w = w.as_array().unwrap();
            let parts = w.get("parts").and_then(Value::as_array).unwrap().len();
            format!(
                "{} {} top={} parts={parts}",
                w.get("title").unwrap().text(),
                w.get("mode").unwrap().text(),
                w.get("top").unwrap().text()
            )
        })
        .collect();
    assert_eq!(
        summary,
        // Back to front; the palette is in front, but the top window is
        // the one the person works in (WIN-19).
        vec![
            "Main window toplevel top=true parts=0",
            "Tools palette top=false parts=1"
        ]
    );
}

#[test]
fn the_screen_rect_comes_from_the_host() {
    assert_eq!(run("put \"[\" & the screenRect & \"]\""), vec!["[]"]);
}

#[test]
fn each_screen_has_a_pixel_scale() {
    // WIN-31: one a screen, in the order of the screenRects, from the host;
    // by default 1 a screen, so nothing with no screen. A script that falls
    // back from a missing line to the main screen's works either way.
    let script = "put \"[\" & the screenPixelScales & \"]\" && \"[\" & the screenPixelScale & \"]\"
put line 2 of the screenPixelScales into tScale
if tScale is not a number then put the screenPixelScale into tScale
put \"[\" & tScale & \"]\"";
    assert_eq!(run(script), ["[] []", "[]"]);
    let mut interp = Interpreter::new();
    let mut host = OnScreen::default();
    interp.run_source(script, &mut host).unwrap();
    assert_eq!(host.0 .0.out, ["[1] [1]", "[1]"]);
}

// ----- where a stack with no place of its own opens (WIN-38, FN-1) ------------

#[test]
fn a_new_stack_opens_centered_in_the_working_screen() {
    // The working screen is 0,25,1024,700; a new stack is 512 by 342.
    let mut interp = Interpreter::new();
    let mut host = OnScreen::default();
    interp
        .run_source(
            "create stack \"New\"\nput the rect of stack \"New\"\ncreate stack \"Mine\"\nset the rect of stack \"Mine\" to 10,40,210,240\nput the rect of stack \"Mine\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.0 .0.out, ["256,191,768,533", "10,40,210,240"]);
    // With no screen (`xt`), it stays where it was.
    assert_eq!(
        run("create stack \"New\"\nput the rect of stack \"New\""),
        ["100,100,612,442"]
    );
}

// ----- menus, LiveCode style (MNU-1 to MNU-4) ---------------------------------

#[test]
fn choosing_a_menu_item_sends_menu_pick() {
    let (mut interp, out) = choose(EDIT_MENU, "button id 3 of stack id 1", "Copy");
    assert_eq!(out, vec!["picked Copy"]);
    let mut host = Capture::default();
    interp
        .run_source("put the menuHistory of button \"Edit\"", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["1"]);
}

#[test]
fn a_submenu_item_is_chosen_by_its_path() {
    let (_, out) = choose(EDIT_MENU, "button id 3 of stack id 1", "Recent|a.txt");
    assert_eq!(out, vec!["picked Recent|a.txt"]);
    let (_, out) = choose(EDIT_MENU, "button id 3 of stack id 1", "5");
    assert_eq!(out, vec!["picked Recent|a.txt"]);
}

#[test]
fn disabled_items_and_separators_cannot_be_chosen() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source(EDIT_MENU, &mut host).unwrap();
    for choice in ["Paste", "3", "Nothing"] {
        let err = interp
            .choose_menu_item("button id 3 of stack id 1", choice)
            .unwrap_err();
        assert!(err.message.contains("no item"), "{choice}: {}", err.message);
    }
}

#[test]
fn an_option_menu_shows_its_choice() {
    let setup = r#"
create button "Size"
set the style of button "Size" to "menu"
set the menuMode of button "Size" to "option"
set the text of button "Size" to "Small" & return & "Large"
"#;
    let (mut interp, _) = choose(setup, "button id 3 of stack id 1", "Large");
    let mut host = Capture::default();
    interp
        .run_source("put the label of button \"Size\"", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["Large"]);
}

#[test]
fn menu_pick_travels_the_message_path() {
    let setup = r#"
create button "File"
set the style of button "File" to "menu"
set the text of button "File" to "Open"
set the script of this card to "on menuPick pItem; put cardGot && pItem; end menuPick"
"#;
    let (_, out) = choose(setup, "button id 3 of stack id 1", "Open");
    assert_eq!(out, vec!["cardGot Open"]);
}

#[test]
fn a_stack_menubar_is_a_group_of_menu_buttons() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"
create group "Menus"
create button "File" in group "Menus"
set the style of button "File" of group "Menus" to "menu"
set the text of button "File" of group "Menus" to "New" & return & "Quit/Q"
create button "Plain"
set the menubar of this stack to "Menus"
"#,
            &mut host,
        )
        .unwrap();
    let view = interp.view().unwrap();
    let windows = view
        .as_array()
        .unwrap()
        .get("windows")
        .and_then(Value::as_array)
        .unwrap();
    let window = windows.get("1").and_then(Value::as_array).unwrap();
    let menubar = window.get("menubar").and_then(Value::as_array).unwrap();
    assert_eq!(menubar.len(), 1);
    let file = menubar.get("1").and_then(Value::as_array).unwrap();
    let items = file.get("menu").and_then(Value::as_array).unwrap();
    let quit = items.get("2").and_then(Value::as_array).unwrap();
    assert_eq!(quit.get("label"), Some(&Value::from("Quit")));
    assert_eq!(quit.get("shortcut"), Some(&Value::from("Q")));
    // The menubar group is not drawn on the card: only "Plain" is.
    let parts = window.get("parts").and_then(Value::as_array).unwrap();
    assert_eq!(parts.len(), 1);
}

#[test]
fn the_default_menubar_is_shown_for_the_whole_screen() {
    // MNU-16: a group of menu buttons, in a stack that may be hidden; its
    // long id, as in LiveCode.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"
create group "Menus"
create button "File" in group "Menus"
set the style of button "File" of group "Menus" to "menu"
set the text of button "File" of group "Menus" to "Open Stack..."
set the visible of this stack to false
set the defaultMenubar to the long id of group "Menus"
put the defaultMenubar is the long id of group "Menus"
"#,
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["true"]);
    let view = interp.view().unwrap();
    let menubar = view
        .as_array()
        .unwrap()
        .get("menubar")
        .and_then(Value::as_array);
    let file = menubar
        .and_then(|m| m.get("1"))
        .and_then(Value::as_array)
        .unwrap();
    let items = file.get("menu").and_then(Value::as_array).unwrap();
    let open = items.get("1").and_then(Value::as_array).unwrap();
    assert_eq!(open.get("label"), Some(&Value::from("Open Stack...")));

    let out = run("set the defaultMenubar to empty\nput the defaultMenubar is empty");
    assert_eq!(out, vec!["true"]);
    let err = run_err("create button \"B\"\nset the defaultMenubar to the long id of button \"B\"");
    assert!(err.message.contains("must be a group"), "{}", err.message);
}

// ----- menus, HyperCard style (MNU-5 to MNU-9) --------------------------------

#[test]
fn create_menu_makes_a_menubar_and_a_menu() {
    let script = r#"
create menu "Tools"
put "Draw,Erase" into menu "Tools"
put the menus
put the menubar of this stack
put the text of button "Tools" of group "Menubar"
"#;
    assert_eq!(run(script), vec!["Tools", "Menubar", "Draw\nErase"]);
    assert!(run_err("create menu \"Tools\"\ncreate menu \"tools\"")
        .message
        .contains("already a menu"));
}

#[test]
fn the_message_box_is_a_palette_stack() {
    // MSG-3: where windows are shown, `put` shows its value in the library's
    // Message Box palette, made when first needed, without changing the
    // current stack; Return in its Command field runs the line in the
    // stack in front.
    let mut interp = Interpreter::new();
    let mut host = Windowed::default();
    interp
        .run_source(
            "create stack \"Work\"
create card \"Two\"
go card 1
put \"hello\"
put 6 * 7
put the short name of this stack && the mode of stack \"Message Box\"
put \"!\" after msg
put the short name of the topStack",
            &mut host,
        )
        .unwrap();
    // The palette in front doesn't take the topStack's place (WIN-19).
    assert_eq!(host.0.out, vec!["hello", "42", "Work 4", "Work 4!", "Work"]);
    let results = |interp: &mut Interpreter, host: &mut Windowed| {
        interp
            .run_source(
                "get field \"Results\" of card 1 of stack \"Message Box\"\nput it into tShown",
                host,
            )
            .unwrap();
        interp
            .run_source("put the visible of stack \"Message Box\" && tShown", host)
            .unwrap();
        host.0.out.last().cloned().unwrap_or_default()
    };
    // Each put replaces what it shows, as in HyperCard and LiveCode.
    assert_eq!(results(&mut interp, &mut host), "true Work");
    // Typing a line and pressing Return runs it in the stack in front.
    interp
        .run_source(
            "hide msg
put \"go next card\" into field \"Command\" of card 1 of stack \"Message Box\"
put the long id of field \"Command\" of card 1 of stack \"Message Box\"",
            &mut host,
        )
        .unwrap();
    let command = host.0.out.last().cloned().unwrap_or_default();
    interp.send_event(&command, "returnInField").unwrap();
    interp.run(&mut host).unwrap();
    interp
        .run_source(
            "put the short name of this card && the visible of stack \"Message Box\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.0.out.last().map(String::as_str), Some("Two true"));
    // A click in the stack runs there, with the palette in front (WIN-14,
    // WIN-19): `this card` is the stack's.
    interp
        .run_source(
            "set the script of card 1 of stack \"Work\" to \"on mouseUp; put the short name of this card; end mouseUp\"
show msg
put the long id of card 1 of stack \"Work\"",
            &mut host,
        )
        .unwrap();
    let card = host.0.out.last().cloned().unwrap_or_default();
    interp.send_event(&card, "mouseUp").unwrap();
    interp.run(&mut host).unwrap();
    // (The Command line above went to card "Two".)
    assert_eq!(host.0.out.last().map(String::as_str), Some("Two"));
    // The Script tab (MSG-4): several lines, run by its Run button in the
    // stack in front; the palette grows downward and shrinks back (MSG-11).
    interp
        .run_source(
            "put the long id of card 1 of stack \"Message Box\" into tBox
send \"mouseUp\" to button \"Script\" of tBox
put the visible of field \"Script\" of tBox && the hilite of button \"Script\" of tBox
put \"put 6 * 7\" & return & \"put the short name of this stack\" into field \"Script\" of tBox
send \"mouseUp\" to button \"Run\" of tBox
put the height of stack \"Message Box\" > 200
send \"mouseUp\" to button \"Message\" of tBox
put (the height of stack \"Message Box\" is 150) && the visible of field \"Command\" of tBox",
            &mut host,
        )
        .unwrap();
    let n = host.0.out.len();
    assert_eq!(
        host.0.out[n - 5..],
        ["true true", "42", "Work", "true", "true true"]
    );
    // Its fields follow the window as it is resized (MSG-5), by the
    // geometry library's settings; the Script tab keeps its height.
    interp
        .run_source(
            "put the long id of card 1 of stack \"Message Box\" into tBox
put item 4 of the rect of stack \"Message Box\" into b
set the rect of stack \"Message Box\" to 8, b - 76, 628, b
put item 3 of the rect of field \"Command\" of tBox && item 3 of the rect of field \"Results\" of tBox
send \"mouseUp\" to button \"Script\" of tBox
set the rect of stack \"Message Box\" to 8, b - 400, 728, b
put the rect of field \"Script\" of tBox && the rect of button \"Run\" of tBox && the rect of field \"Results\" of tBox
send \"mouseUp\" to button \"Message\" of tBox
send \"mouseUp\" to button \"Script\" of tBox
put the height of stack \"Message Box\" && the width of stack \"Message Box\"
send \"mouseUp\" to button \"Message\" of tBox",
            &mut host,
        )
        .unwrap();
    let n = host.0.out.len();
    assert_eq!(
        host.0.out[n - 3..],
        [
            "618 618",
            "2,26,718,282 648,286,718,308 2,316,718,398",
            "400 720"
        ]
    );
    // Dragged too small (WIN-20): no narrower than 240, and no lower than
    // 100 in the Message tab (MSG-6).
    interp
        .run_source("put the rect of stack \"Message Box\"", &mut host)
        .unwrap();
    let r: Vec<i64> = host
        .0
        .out
        .last()
        .unwrap()
        .split(',')
        .map(|n| n.parse().unwrap())
        .collect();
    let to = format!("{},{},{},{}", r[0], r[3] - 30, r[0] + 100, r[3]);
    interp.resize_stack("stack \"Message Box\"", &to).unwrap();
    interp.run(&mut host).unwrap();
    interp
        .run_source(
            "put the width of stack \"Message Box\" && the height of stack \"Message Box\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.0.out.last().map(String::as_str), Some("240 100"));
    // Return in any other field goes on as usual.
    interp
        .run_source(
            "create field \"Other\"\nput the long id of field \"Other\"",
            &mut host,
        )
        .unwrap();
    let other = host.0.out.last().cloned().unwrap_or_default();
    interp.send_event(&other, "returnInField").unwrap();
    interp.run(&mut host).unwrap();
    assert!(interp.event_passed());
}

#[test]
fn the_message_box_shows_several_lines_and_types_one() {
    // MSG-6: in the Message tab, Results holds what was put, every line,
    // with room for several and a vertical scrollbar; Command is one line
    // with no scrollbars.
    let mut interp = Interpreter::new();
    let mut host = Windowed::default();
    interp
        .run_source(
            "create stack \"Work\"
put \"one\" & return & \"two\" & return & \"three\"
put the long id of card 1 of stack \"Message Box\" into tBox
put the number of lines of field \"Results\" of tBox
put (the height of field \"Results\" of tBox > 60) && the vScrollbar of field \"Results\" of tBox
put the hScrollbar of field \"Command\" of tBox && the vScrollbar of field \"Command\" of tBox",
            &mut host,
        )
        .unwrap();
    let n = host.0.out.len();
    assert_eq!(host.0.out[n - 3..], ["3", "true true", "false false"]);
}

#[test]
fn up_and_down_in_the_command_line_go_through_what_was_typed() {
    // MSG-10: each line run is remembered; up shows the one before (past
    // what was just run), down the one after, then what was being typed.
    // KEY-5: in any other field the arrow is passed, to move the caret.
    let mut interp = Interpreter::new();
    let mut host = Windowed::default();
    interp
        .run_source(
            "create stack \"Work\"
create field \"Notes\"
show msg
put the long id of field \"Command\" of card 1 of stack \"Message Box\"",
            &mut host,
        )
        .unwrap();
    let command = host.0.out.last().cloned().unwrap_or_default();
    let type_line = |interp: &mut Interpreter, host: &mut Windowed, line: &str| {
        interp
            .run_source(
                &format!(
                    "put \"{line}\" into field \"Command\" of card 1 of stack \"Message Box\""
                ),
                host,
            )
            .unwrap();
        interp.send_event(&command, "returnInField").unwrap();
        interp.run(host).unwrap();
    };
    type_line(&mut interp, &mut host, "get 1");
    // The first line run has no line before it to compare with: no warning
    // about reading line 0 of the empty memory.
    assert!(
        !host
            .0
            .warnings
            .iter()
            .any(|w| w.starts_with("messageBoxRemember")),
        "{:?}",
        host.0.warnings
    );
    type_line(&mut interp, &mut host, "get 2");
    type_line(&mut interp, &mut host, "get 2");
    type_line(&mut interp, &mut host, "get 3");
    let arrow = |interp: &mut Interpreter, host: &mut Windowed, target: &str, way: &str| {
        interp
            .send_event_with(target, "arrowKey", vec![way.to_string()])
            .unwrap();
        interp.run(host).unwrap();
        let passed = interp.event_passed();
        interp
            .run_source(
                "put field \"Command\" of card 1 of stack \"Message Box\" into tLine
put tLine",
                host,
            )
            .unwrap();
        format!(
            "{} {passed}",
            host.0.out.last().cloned().unwrap_or_default()
        )
    };
    let cmd = command.clone();
    let seen: Vec<String> = ["up", "up", "up", "up", "down", "down", "down", "down"]
        .iter()
        .map(|way| arrow(&mut interp, &mut host, &cmd, way))
        .collect();
    assert_eq!(
        seen,
        [
            "get 2 false",
            "get 1 false",
            "get 1 false",
            "get 1 false",
            "get 2 false",
            "get 3 false",
            "get 3 false",
            "get 3 false"
        ]
    );
    // Something typed and not run comes back after the newest.
    interp
        .run_source(
            "put \"draft\" into field \"Command\" of card 1 of stack \"Message Box\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(arrow(&mut interp, &mut host, &cmd, "up"), "get 3 false");
    assert_eq!(arrow(&mut interp, &mut host, &cmd, "down"), "draft false");
    // Left and right, and arrows in other fields, are passed on.
    assert_eq!(arrow(&mut interp, &mut host, &cmd, "left"), "draft true");
    interp
        .run_source(
            "put the long id of field \"Notes\" of stack \"Work\"",
            &mut host,
        )
        .unwrap();
    let notes = host.0.out.last().cloned().unwrap_or_default();
    assert_eq!(arrow(&mut interp, &mut host, &notes, "up"), "draft true");
    assert_eq!(arrow(&mut interp, &mut host, &notes, "right"), "draft true");
}

#[test]
fn the_script_tab_has_a_divider_and_a_closed_message_box_comes_back() {
    // MSG-8: the divider between the script and its results moves the line
    // between them, and the results keep their room as the window is
    // resized; the Message tab has no divider. MSG-7: a `put` opens the
    // closed palette again, and `this stack` stays what it was.
    let mut interp = Interpreter::new();
    let mut host = Windowed::default();
    interp
        .run_source(
            "create stack \"Work\"
put \"ready\"
put the long id of card 1 of stack \"Message Box\" into tBox
put the visible of graphic \"Divider\" of tBox
send \"mouseUp\" to button \"Script\" of tBox
put item 4 of the rect of stack \"Message Box\" into b
set the rect of stack \"Message Box\" to 8, b - 400, 728, b
put the visible of graphic \"Divider\" of tBox
messageBoxDivide 200
put the rect of field \"Script\" of tBox && the rect of graphic \"Divider\" of tBox && the rect of field \"Results\" of tBox
set the rect of stack \"Message Box\" to 8, b - 500, 728, b
put item 4 of the rect of field \"Script\" of tBox && item 2 of the rect of field \"Results\" of tBox
put the rect of graphic \"Divider Line\" of tBox && (the backColor of graphic \"Divider\" of tBox is empty) && the lineSize of graphic \"Divider\" of tBox
send \"mouseUp\" to button \"Message\" of tBox
put the visible of graphic \"Divider Line\" of tBox
close stack \"Message Box\"
put \"Message Box\" is among the lines of the openStacks
put \"back\"
put (\"Message Box\" is among the lines of the openStacks) && the short name of this stack",
            &mut host,
        )
        .unwrap();
    let n = host.0.out.len();
    assert_eq!(
        host.0.out[n - 9..],
        [
            "false",
            "true",
            "2,26,718,170 0,197,720,203 2,204,718,398",
            "270 304",
            // What shows is a 1-point line in the middle of the bar, which
            // has no fill of its own and takes the drag.
            "0,300,720,301 true 0",
            "false",
            "false",
            "back",
            "true Work"
        ]
    );
}

#[test]
fn the_message_box_never_grows_above_the_screen() {
    // MSG-11: a tab keeps the window's top left corner and grows it
    // downward; near the bottom of the screen's working area (above the
    // Dock) it moves up instead, as far as it went past. MSG-9: never with
    // its title bar above the top of that area: a Script tab taller than
    // the area is shorter. It is made above the Dock.
    let mut interp = Interpreter::new();
    let mut host = OnScreen::default();
    interp
        .run_source(
            "create stack \"Work\"
put \"ready\"
put item 4 of the effective rect of stack \"Message Box\" <= 700
put the long id of card 1 of stack \"Message Box\" into tBox
put item 2 of the working screenRect + item 2 of the rect of stack \"Message Box\" - item 2 of the effective rect of stack \"Message Box\" into tTop
set the rect of stack \"Message Box\" to 8, tTop + 40, 428, tTop + 190
send \"mouseUp\" to button \"Script\" of tBox
put the topLeft of stack \"Message Box\" && (item 4 of the rect of stack \"Message Box\" - tTop)
send \"mouseUp\" to button \"Message\" of tBox
put the topLeft of stack \"Message Box\" && the height of stack \"Message Box\"
set the rect of stack \"Message Box\" to 8, 500, 428, 650
send \"mouseUp\" to button \"Script\" of tBox
put the rect of stack \"Message Box\"
set the rect of stack \"Message Box\" to 8, tTop + 20, 428, tTop + 900
send \"mouseUp\" to button \"Message\" of tBox
send \"mouseUp\" to button \"Script\" of tBox
put (item 2 of the rect of stack \"Message Box\" - tTop) && item 4 of the rect of stack \"Message Box\"",
            &mut host,
        )
        .unwrap();
    let out = &host.0 .0.out;
    assert_eq!(
        out[out.len() - 5..],
        [
            "true",
            // The Script tab, 300 high, from the same top left; the Message
            // tab back at 150, from there too.
            "8,65 340",
            "8,65 150",
            // Near the bottom of the working area (700), it moves up.
            "8,400,428,700",
            // Taller than the area: from its top to its bottom.
            "0 700",
        ]
    );
    // Above the screen, `show message box` (the Tools menu's Message Box)
    // brings its top back.
    interp
        .run_source(
            "set the rect of stack \"Message Box\" to 8, -50, 428, 250
show message box
put item 2 of the rect of stack \"Message Box\" && item 4 of the rect of stack \"Message Box\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.0 .0.out.last().map(String::as_str), Some("25 250"));
    // WIN-41: and says that it moved it, once; with nothing to move, nothing.
    let told = "||Stack \"Message Box\" would have its top above the top of the working screenRect: its rect was changed from 8,-50,428,250 to 8,25,428,250";
    assert_eq!(host.0 .0.warnings, [told]);
    interp.run_source("show message box", &mut host).unwrap();
    assert_eq!(host.0 .0.warnings.len(), 1);
    // Only the library warns this way.
    let err = interp.run_source("xtWarn \"mine\"", &mut host).unwrap_err();
    assert!(err.message.contains("xtWarn"), "{}", err.message);
}

#[test]
fn the_dictionary_opens_in_a_browser_in_a_window_of_its_own() {
    // IDE-1: a resizable stack with a browser part filling it, showing
    // dictionary.html; made once, opened again after it is closed.
    let mut interp = Interpreter::new();
    let mut host = OnScreen::default();
    interp
        .run_source(
            "create stack \"Work\"
xtShowDictionary
put the short name of this stack && the mode of this stack && the resizable of this stack
put the url of browser \"Page\" && (the rect of browser \"Page\" is \"0,0,\" & the width of this stack & \",\" & the height of this stack)
set the rect of this stack to 20, 60, 620, 460
put the rect of browser \"Page\"
close stack \"Dictionary\"
xtShowDictionary
put (\"Dictionary\" is among the lines of the openStacks) && the number of browsers of stack \"Dictionary\"",
            &mut host,
        )
        .unwrap();
    let out = &host.0 .0.out;
    assert_eq!(
        out[out.len() - 4..],
        [
            "Dictionary 2 true",
            "dictionary.html true",
            "0,0,600,400",
            "true 1"
        ]
    );
}

#[test]
fn click_at_and_drag_act_as_the_person_would() {
    // EVT-7, EVT-8, as HyperCard stacks use them.
    let handlers = "on mouseDown
  put \"down\" && the short name of the target && the shiftKey
end mouseDown
on mouseUp
  put \"up\" && the short name of the target && the clickLoc
end mouseUp
on mouseRelease
  put \"release\" && the short name of the target
end mouseRelease
create button \"A\"
set the rect of button \"A\" to 10,10,60,40
create button \"C\"
set the style of button \"C\" to checkbox
set the rect of button \"C\" to 30,30,90,60
create field \"F\"
set the rect of field \"F\" to 100,100,200,150
";
    let src = format!(
        "{handlers}click at 20,20
-- C is on top of A where they overlap; shift is down only meanwhile.
click at 40,35 with shiftKey
put the hilite of button \"C\" && the shiftKey
-- An unlocked field takes the click itself: no messages.
click at 150,120
-- Nothing there: the card.
put 300 into x
click at x,x
get \"15,15,20,20\"
drag from item 1 of it,item 2 of it to item 3 of it,item 4 of it
drag from 15,15 to 250,250"
    );
    assert_eq!(
        run(&src),
        vec![
            "down A up",
            "up A 20,20",
            "down C down",
            "up C 40,35",
            "true up",
            "down card id 2 up",
            "up card id 2 300,300",
            "down A up",
            "up A 15,15",
            "down A up",
            "release A",
        ]
    );
    // The pointer tool moves what it drags; a paint tool only warns.
    let host = run_full(&format!(
        "{handlers}choose pointer tool
drag from 15,15 to 25,35
put the rect of button \"A\"
choose text tool
drag from 130,111 to 136,143
put \"done\""
    ));
    assert_eq!(host.out, vec!["20,30,70,60", "done"]);
    assert_eq!(
        host.warnings,
        vec!["|21|Painting with the text tool isn't built yet, so dragging with it does nothing"]
    );
    // A handler named `click` still works, and a bad point says why.
    assert_eq!(
        run("on click n\n  put n * 2\nend click\nclick 21"),
        vec!["42"]
    );
    assert!(run_err("click at 5").message.contains("needs a point"));
    assert!(run_err("click at 5,5 with spaceKey")
        .message
        .contains("Expected a key"));
}

#[test]
fn go_stack_in_a_new_window() {
    // GO-4: as HyperCard stacks write it; each stack has its own window.
    let src = "create stack \"A\"
create stack \"B\"
put \"A\" into it
go stack it in a new window
put the short name of this stack
go stack \"B\" in new window
if true then go stack \"A\" in a new window else beep
put the short name of this stack && the number of lines of the openStacks";
    assert_eq!(run(src), vec!["A", "A 3"]);
}

#[test]
fn hypercard_palette_windows_only_warn() {
    // WIN-18: HyperCard's palettes don't exist here (maintainer, 2026-12-05:
    // no scroll palette; a navigator for stack windows is planned), so
    // showing or hiding one does nothing but warn, and the script goes on.
    let host = run_full(
        "hide scroll window
show the tool window at 10,20
hide patterns
hide variable watcher
if true then hide fatbits else put 1
put \"after\"",
    );
    assert_eq!(host.out, vec!["after"]);
    assert_eq!(
        host.warnings,
        vec![
            "|1|There is no scroll window to hide; this line does nothing",
            "|2|There is no tool window to show; this line does nothing",
            "|3|There is no pattern window to hide; this line does nothing",
            "|4|There is no variable watcher to hide; this line does nothing",
            "|5|There is no FatBits window to hide; this line does nothing",
        ]
    );
    // The message box is not one of them: it is a stack of its own (MSG-3),
    // and hiding it before it exists does nothing.
    assert_eq!(run("hide message box\nput \"ok\""), vec!["ok"]);
    // A button named like a palette is still a button.
    assert_eq!(
        run("create button \"tools\"\nhide button \"tools\"\nput the visible of button \"tools\""),
        vec!["false"]
    );
}

#[test]
fn hypercard_menu_forms() {
    // MNU-17 to MNU-20, as real HyperCard stacks write them (MHC survey,
    // 2026-12-05).
    let script = r#"
on doMenu what, which
  put "doMenu:" && what & "|" & which
end doMenu
on doFind
  put "finding"
end doFind
put there is a menu "Tools"
if there is not a menu "Tools" then create menu "Tools"
put "Draw,Erase" into menu "Tools"
put menu "Tools"
get menu "tools"
put the number of lines of it
put there is a menuItem "Erase" in menu "Tools"
put there is a menuitem "Paint" in menu "Tools" or there is a menuItem 2 of menu "Tools"
put there is no menu "Apple" and there is not a menuItem "X" in menu "Apple"
put "Find...,About" after menu "Tools" with menuMsg "doFind,doAbout"
doMenu Find...
doMenu Copy Button
if true then doMenu quit HyperCard else put "no"
domenu Copy Text, Edit
put "Search" into menuitem "Find..." of menu "Tools" with menumsg ¬
  "doFind"
put line 3 of menu "Tools"
"#;
    assert_eq!(
        run(script),
        vec![
            "false",
            "Draw\nErase",
            "2",
            "true",
            "true",
            "true",
            "finding",
            "doMenu: Copy Button|",
            "doMenu: quit HyperCard|",
            "doMenu: Copy Text|Edit",
            "Search",
        ]
    );
    // A variable named `menu` can still be read.
    assert_eq!(
        run("repeat with menu = 3 to 3\n  put menu + 1\nend repeat"),
        vec!["4"]
    );
}

#[test]
fn menu_messages_are_sent_when_items_are_chosen() {
    let script = r#"
on drawIt
  put "drawing"
end drawIt
on eraseIt what
  put "erasing" && what
end eraseIt
create menu "Tools"
put "Draw,Erase" into menu "Tools" with menuMessages "drawIt,eraseIt all"
doMenu "Draw"
doMenu "Erase", "Tools"
"#;
    assert_eq!(run(script), vec!["drawing", "erasing all"]);
}

#[test]
fn without_a_menu_message_menu_pick_then_do_menu() {
    let script = r#"
on doMenu pItem, pMenu
  put "doMenu" && pItem && "of" && pMenu
end doMenu
create menu "Edit"
put "Copy,Paste" into menu "Edit"
doMenu "Copy"
set the script of button "Edit" of group "Menubar" to "on menuPick p; put picked && p; end menuPick"
doMenu "Paste"
doMenu "Undo"
"#;
    // No menuPick handler: doMenu. With one: menuPick. An item no menu
    // has still reaches the stack's own doMenu handler.
    assert_eq!(
        run(script),
        vec!["doMenu Copy of Edit", "picked Paste", "doMenu Undo of "]
    );
}

#[test]
fn put_before_after_and_into_menu_items() {
    let script = r#"
create menu "M"
put "B" into menu "M"
put "A" before menu "M"
put "C,D" after menu "M"
put "X" into menuItem 2 of menu "M"
delete menuItem "D" of menu "M"
put the text of button "M" of group "Menubar"
"#;
    assert_eq!(run(script), vec!["A\nX\nC"]);
}

#[test]
fn enable_and_disable_menus_and_items() {
    let script = r#"
create menu "M"
put "One,Two" into menu "M"
disable menuItem "Two" of menu "M"
put the text of button "M" of group "Menubar"
enable menuItem 2 of menu "M"
put the text of button "M" of group "Menubar"
disable menu "M"
put the enabled of button "M" of group "Menubar"
"#;
    assert_eq!(run(script), vec!["One\n(Two", "One\nTwo", "false"]);
}

#[test]
fn a_disabled_item_is_not_chosen_by_do_menu() {
    let script = r#"
on doMenu pItem
  put "doMenu" && pItem
end doMenu
on two
  put "two ran"
end two
create menu "M"
put "Two" into menu "M" with menuMessages "two"
disable menuItem "Two" of menu "M"
doMenu "Two"
"#;
    // The disabled item is skipped, so only the doMenu message is sent.
    assert_eq!(run(script), vec!["doMenu Two"]);
}

#[test]
fn delete_menu_removes_it() {
    let script = r#"
create menu "A"
create menu "B"
delete menu "A"
put the menus
"#;
    assert_eq!(run(script), vec!["B"]);
    assert!(run_err("delete menu \"Nope\"").message.contains("no menu"));
}

#[test]
fn menu_words_are_still_handler_names() {
    let script = r#"
on enable x
  put "enable" && x
end enable
on doMenu
  put "bare doMenu"
end doMenu
enable 3
doMenu
"#;
    assert_eq!(run(script), vec!["enable 3", "bare doMenu"]);
}

// ----- a modal stack makes its opener wait (WIN-11) ---------------------------

#[test]
fn the_opener_waits_until_the_modal_stack_closes() {
    let mut interp = Interpreter::new();
    let mut host = Windowed::default();
    interp.run_source(MODAL_SETUP, &mut host).unwrap();
    interp
        .load("put before\nmodal stack \"Ask\"\nput after")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    assert!(interp.is_waiting_for_modal());
    assert_eq!(host.0.out, vec!["before"]);
    // Nothing to reply to: the modal stack closes from its own scripts.
    assert!(interp.reply(HostReply::Button(0)).is_err());
    // A click in the modal stack runs while the opener waits.
    interp
        .send_event("button id 3 of stack id 2", "mouseUp")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.0.out, vec!["before", "clicked", "after"]);
}

#[test]
fn closing_the_modal_window_lets_the_opener_go_on() {
    let mut interp = Interpreter::new();
    let mut host = Windowed::default();
    interp.run_source(MODAL_SETUP, &mut host).unwrap();
    interp
        .load("modal stack \"Ask\"\nput \"after\" && the mode of stack \"Ask\"")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    interp.close_stack("stack id 2").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.0.out, vec!["after 0"]);
}

#[test]
fn a_dialog_inside_the_modal_stack_nests_its_wait() {
    let mut interp = Interpreter::new();
    let mut host = Windowed::default();
    host.0.later = true;
    interp
        .run_source(
            "create stack \"Ask\"\ncreate button \"Q\"\nset the script of button \"Q\" to \"on mouseUp; answer Sure with Yes or No; put it; end mouseUp\"\ngo stack \"Untitled\"",
            &mut host,
        )
        .unwrap();
    interp
        .load("modal stack \"Ask\"\nput \"opener done\"")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    interp
        .send_event("button id 3 of stack id 2", "mouseUp")
        .unwrap();
    // The handler's answer waits for its own reply, above the modal wait.
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    assert!(!interp.is_waiting_for_modal());
    interp.reply(HostReply::Button(1)).unwrap();
    // Back at the modal wait: the stack is still open.
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    assert!(interp.is_waiting_for_modal());
    assert_eq!(host.0.out, vec!["No"]);
    interp.close_stack("stack id 2").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.0.out, vec!["No", "opener done"]);
}

#[test]
fn without_windows_a_modal_stack_does_not_wait() {
    // In a terminal nothing could close it, so the script goes straight on.
    let script = format!("{MODAL_SETUP}\nmodal stack \"Ask\"\nput \"went on\"");
    assert_eq!(run(&script), vec!["went on"]);
}

#[test]
fn a_new_script_cannot_start_while_one_waits_for_a_modal_stack() {
    let mut interp = Interpreter::new();
    let mut host = Windowed::default();
    interp.run_source(MODAL_SETUP, &mut host).unwrap();
    interp.load("modal stack \"Ask\"").unwrap();
    interp.run(&mut host).unwrap();
    assert!(interp
        .load("put 1")
        .unwrap_err()
        .message
        .contains("still running"));
}

// ----- menu item properties (MNU-10 to MNU-12) --------------------------------

#[test]
fn menu_item_properties_read_and_write_the_item_line() {
    let script = format!(
        r#"{VIEW_MENU}
set the checkMark of menuItem "Ruler" of menu "View" to true
set the enabled of menuItem 2 of menu "View" to false
set the commandChar of menuItem "Zoom" of menu "View" to "Z"
put the checkMark of menuItem 1 of menu "View"
put the enabled of menuItem "Grid" of menu "View"
put the commandChar of menuItem 3 of menu "View"
put the menuMessage of menuItem 3 of menu "View"
put the text of button "View" of group "Menubar"
set the name of menuItem 3 of menu "View" to "Zoom & Pan"
set the checkMark of menuItem 1 of menu "View" to false
put the name of menuItem 3 of menu "View"
put the text of button "View" of group "Menubar"
put the number of menuItems of menu "View"
"#
    );
    assert_eq!(
        run(&script),
        vec![
            "true",
            "false",
            "Z",
            "zoomIn",
            "!cRuler\n(Grid\nZoom/Z",
            "Zoom & Pan",
            "!nRuler\n(Grid\nZoom && Pan/Z",
            "3",
        ]
    );
}

#[test]
fn a_menu_message_can_be_set_per_item() {
    let script = format!(
        r#"{VIEW_MENU}
on gridOn
  put "grid on"
end gridOn
set the menuMessage of menuItem "Grid" of menu "View" to "gridOn"
doMenu "Grid"
"#
    );
    assert_eq!(run(&script), vec!["grid on"]);
}

#[test]
fn bad_menu_item_values_are_errors_and_change_nothing() {
    let err = run_err(&format!(
        "{VIEW_MENU}\nset the checkMark of menuItem 1 of menu \"View\" to maybe"
    ));
    assert!(err.message.contains("true or false"), "{}", err.message);
    let err = run_err(&format!(
        "{VIEW_MENU}\nset the commandChar of menuItem 1 of menu \"View\" to \"ab\""
    ));
    assert!(err.message.contains("one character"), "{}", err.message);
    let err = run_err(&format!(
        "{VIEW_MENU}\nput the color of menuItem 1 of menu \"View\""
    ));
    assert!(err.message.contains("no property"), "{}", err.message);
}

#[test]
fn setting_the_menu_history_picks_the_item() {
    let script = r#"
create button "Size"
set the style of button "Size" to "menu"
set the menuMode of button "Size" to "option"
set the text of button "Size" to "Small" & return & "Large"
set the script of button "Size" to "on menuPick p; put picked && p; end menuPick"
set the menuHistory of button "Size" to 2
put the label of button "Size"
"#;
    assert_eq!(run(script), vec!["picked Large", "Large"]);
}

#[test]
fn with_messages_locked_setting_the_menu_history_sends_no_menu_pick() {
    // MNU-12: as in LiveCode and OpenXTalk, to show a choice without acting.
    let script = r#"
create button "Size"
set the style of button "Size" to "menu"
set the menuMode of button "Size" to "option"
set the text of button "Size" to "Small" & return & "Large"
set the script of button "Size" to "on menuPick p; put picked && p; end menuPick"
lock messages
set the menuHistory of button "Size" to 2
unlock messages
put the label of button "Size"
"#;
    assert_eq!(run(script), vec!["Large"]);
}

// ----- events from a backend: arguments, passing, the pointer (EVT-1, EVT-2) ---

#[test]
fn a_key_event_says_whether_the_backend_should_type_it() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create field \"F\"\nset the script of field \"F\" to \"on keyDown k; if k is a number then put refused && k; else pass keyDown; end keyDown\"",
            &mut host,
        )
        .unwrap();
    let field = "field id 3 of stack id 1";
    // A digit is refused: handled, not passed.
    interp
        .send_event_with(field, "keyDown", vec!["7".into()])
        .unwrap();
    interp.run_to_end(&mut host).unwrap();
    assert!(!interp.event_passed());
    // A letter is passed on: the backend types it.
    interp
        .send_event_with(field, "keyDown", vec!["a".into()])
        .unwrap();
    interp.run_to_end(&mut host).unwrap();
    assert!(interp.event_passed());
    // No handler at all: the backend types it too.
    interp
        .send_event_with("card id 2 of stack id 1", "returnInField", vec![])
        .unwrap();
    interp.run_to_end(&mut host).unwrap();
    assert!(interp.event_passed());
    assert_eq!(host.out, vec!["refused 7"]);
}

#[test]
fn a_backend_can_ask_whether_a_message_is_heard() {
    // EVT-12: heard looks along the whole message path, a double message
    // is heard when the plain one is, and nothing runs.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create button \"A\"
create button \"B\"
set the script of button \"A\" to \"on mouseEnter\" & return & \"put 1\" & return & \"end mouseEnter\"
set the script of this stack to \"on mouseUp\" & return & \"put 2\" & return & \"end mouseUp\"
put the long id of button \"A\"
put the long id of button \"B\"",
            &mut host,
        )
        .unwrap();
    let (a, b) = (host.out[0].clone(), host.out[1].clone());
    assert!(interp.heard(&a, "mouseEnter"));
    assert!(!interp.heard(&b, "mouseEnter"), "only A's script has it");
    assert!(
        interp.heard(&b, "mouseUp"),
        "the stack's script is on B's path"
    );
    assert!(
        interp.heard(&b, "mouseDoubleUp"),
        "a double-click comes as mouseUp"
    );
    assert!(!interp.heard(&b, "mouseStillDown"));
    assert!(
        interp.heard("button \"nothing\"", "mouseUp"),
        "the send reports a bad reference"
    );
    assert_eq!(host.out.len(), 2, "nothing ran");
}

#[test]
fn the_pointer_functions_report_what_the_backend_says() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.set_pointer(30, 40, true);
    interp.set_click(5, 6);
    interp
        .run_source(
            "put the mouseLoc\nput the mouseH && the mouseV\nput the clickLoc\nput the clickH && the clickV\nput the mouse",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["30,40", "30 40", "5,6", "5 6", "down"]);
}

// ----- keys outside fields (KEY-1 to KEY-3) -----------------------------------

#[test]
fn the_library_s_arrow_keys_go_between_cards() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create card \"Two\"\ncreate card \"Three\"\ngo first card",
            &mut host,
        )
        .unwrap();
    let first = "card id 2 of stack id 1";
    interp
        .send_event_with(first, "arrowKey", vec!["right".into()])
        .unwrap();
    interp.run_to_end(&mut host).unwrap();
    interp
        .run_source("put the short name of this card", &mut host)
        .unwrap();
    interp
        .send_event_with("card id 3 of stack id 1", "arrowKey", vec!["left".into()])
        .unwrap();
    interp.run_to_end(&mut host).unwrap();
    interp
        .run_source("put the number of this card", &mut host)
        .unwrap();
    // Up and down are passed on: the backend's to use.
    interp
        .send_event_with(first, "arrowKey", vec!["up".into()])
        .unwrap();
    interp.run_to_end(&mut host).unwrap();
    assert!(interp.event_passed());
    assert_eq!(host.out, vec!["Two", "1"]);
}

#[test]
fn a_stack_can_keep_the_arrow_keys_for_itself() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create card \"Two\"\ngo first card\nset the script of this stack to \"on arrowKey k; put moved && k; end arrowKey\"",
            &mut host,
        )
        .unwrap();
    interp
        .send_event_with("card id 2 of stack id 1", "arrowKey", vec!["right".into()])
        .unwrap();
    interp.run_to_end(&mut host).unwrap();
    interp
        .run_source("put the number of this card", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["moved right", "1"]);
}

// ----- visual effects (VFX-1 to VFX-3) ----------------------------------------

#[test]
fn a_queued_effect_plays_on_the_next_card_change() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create card \"Two\"\ngo first card\nvisual effect wipe left fast\ngo next card",
            &mut host,
        )
        .unwrap();
    assert_eq!(transition_of(&interp).as_deref(), Some("wipe left fast"));
    interp
        .run_source(
            "go previous with visual effect dissolve very slowly",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        transition_of(&interp).as_deref(),
        Some("dissolve very slow")
    );
    interp
        .run_source(
            "lock screen\nunlock screen with visual effect iris open",
            &mut host,
        )
        .unwrap();
    assert_eq!(transition_of(&interp).as_deref(), Some("iris open"));
}

#[test]
fn effects_are_worked_out_and_queued() {
    let after = |script: &str| {
        let mut interp = Interpreter::new();
        let mut host = Capture::default();
        let source = format!("create card \"Two\"\ngo first card\n{script}");
        interp.run_source(&source, &mut host).unwrap();
        transition_of(&interp).unwrap_or_default()
    };
    // VFX-11: from a variable, with words after it, and joined text.
    let name = "put \"iris close\" into tEffect\n";
    assert_eq!(
        after(&format!("{name}visual effect tEffect\ngo next")),
        "iris close"
    );
    assert_eq!(
        after(&format!(
            "{name}go next card with visual effect tEffect very fast"
        )),
        "iris close very fast"
    );
    assert_eq!(
        after("put \"up\" into tWay\nvisual effect \"wipe\" && tWay\ngo next"),
        "wipe up"
    );
    assert_eq!(
        after(&format!(
            "{name}lock screen\nunlock screen with visual effect tEffect"
        )),
        "iris close"
    );
    // VFX-2: the word `effect` can be left out.
    assert_eq!(after("visual wipe up fast\ngo next"), "wipe up fast");
    assert_eq!(
        after("go next with visual effect \"dissolve\" very slow"),
        "dissolve very slow"
    );
    // One that turns out to be unknown plays as plain.
    assert_eq!(
        after("put \"sparkle\" into x\nvisual effect x\ngo next"),
        "plain"
    );
    // VFX-10: several play in order, each ending on its own image.
    assert_eq!(
        after("visual effect \"shrink\" to center to black\nvisual effect \"stretch\" from center to card\ngo next"),
        "shrink to center to black; stretch from center"
    );
}

#[test]
fn vfx_16_an_effect_in_a_rect_of_the_card() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let rect = |interp: &Interpreter| {
        let view = interp.view().unwrap();
        let rect = view.as_array().and_then(|a| a.get("transitionRect"));
        rect.map(|v| v.text().to_string())
    };
    let first = "put 10 into x\nlock screen for visual effect in rect (x,20,110,80)\nput the lockScreen\nunlock screen with visual effect reveal left fast";
    interp.run_source(first, &mut host).unwrap();
    assert_eq!(transition_of(&interp).as_deref(), Some("reveal left fast"));
    assert_eq!(rect(&interp).as_deref(), Some("10,20,110,80"));
    // The next effect is on the whole card again.
    let second = "lock screen for visual effect\nunlock screen with visual effect dissolve";
    interp.run_source(second, &mut host).unwrap();
    assert_eq!(rect(&interp), None);
    let err = run_err("lock screen for visual effect in rect \"here\"");
    assert!(err.message.contains("isn't a rect"), "{}", err.message);
}

#[test]
fn vfx_17_hiding_with_an_effect_plays_it_on_the_control() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let script = "create button \"b\"\nset the rect of button \"b\" to 10,20,110,80\nhide button \"b\" with visual effect push left fast\nput the visible of button \"b\" && the lockScreen";
    interp.run_source(script, &mut host).unwrap();
    assert_eq!(host.out, ["false false"]);
    assert_eq!(transition_of(&interp).as_deref(), Some("push left fast"));
    let view = interp.view().unwrap();
    let rect = view.as_array().and_then(|a| a.get("transitionRect"));
    assert_eq!(
        rect.map(|r| r.text().to_string()).as_deref(),
        Some("10,20,110,80")
    );
}

// LCK-4: as OXT-Beyond does (run 2027-01-01), which gave these answers.
#[test]
fn lck_4_screen_locks_are_counted() {
    let out = run("lock screen
lock screen
unlock screen
put the lockScreen into a
unlock screen
put the lockScreen into b
unlock screen
lock screen
put the lockScreen into c
unlock screen
set the lockScreen to true
set the lockScreen to true
set the lockScreen to false
put the lockScreen into d
unlock screen
put a && b && c && d && the lockScreen");
    assert_eq!(out, ["true false true true false"]);
}

// A handler that locks the screen in between keeps the effect's rect.
#[test]
fn vfx_16_a_lock_inside_keeps_the_rect() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let script = "lock screen for visual effect in rect 1,2,30,40\nlock screen\nunlock screen\nunlock screen with visual effect reveal left";
    interp.run_source(script, &mut host).unwrap();
    let view = interp.view().unwrap();
    let rect = view.as_array().and_then(|a| a.get("transitionRect"));
    assert_eq!(
        rect.map(|r| r.text().to_string()).as_deref(),
        Some("1,2,30,40")
    );
}

// As OXT-Beyond does (run 2027-01-01).
#[test]
fn btn_25_icons_by_name_and_when_they_show() {
    let out = run("create image \"[\"
create button \"B\"
put the showIcon of button \"B\"
set the hilitedIcon of button \"B\" to \"[\"
put the showIcon of button \"B\" && (the hilitedIcon of button \"B\" is the short id of image \"[\")
set the hilitedIcon of button \"B\" to 0
put the showIcon of button \"B\"
set the disabledIcon of button \"B\" to the short id of image 1
put the showIcon of button \"B\"
set the icon of button \"B\" to \"nothing of that name\"
put the icon of button \"B\" && the showIcon of button \"B\"");
    assert_eq!(out, ["false", "true true", "false", "true", "0 true"]);
}

#[test]
fn vfx_15_of_two_effect_names_the_last_is_used() {
    let effect = crate::effects::parse("scroll reveal right very fast").unwrap();
    assert_eq!(effect, "reveal right very fast");
    assert_eq!(
        crate::effects::parse("scroll right").unwrap(),
        "scroll right"
    );
}

// VFX-14: the effect goes on the line before `go`, its name quoted, as
// OpenXTalk compiles it; the Tour must import there, so it never uses our
// own `go ... with visual effect`.
#[test]
fn vfx_14_the_tour_puts_effects_before_go() {
    let tour = include_str!("../../../../web/tour.xtstack.html");
    let mut effects = 0;
    for line in tour.lines().map(str::trim) {
        assert!(
            !(line.starts_with("go ") && line.contains(" with ")),
            "{line}"
        );
        if let Some(effect) = line.strip_prefix("visual effect ") {
            assert!(effect.starts_with('"'), "{line}");
            effects += 1;
        }
    }
    assert!(effects > 0);
}

#[test]
fn an_unused_effect_is_dropped_when_the_script_ends() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create card \"Two\"\ngo first card\nvisual dissolve",
            &mut host,
        )
        .unwrap();
    interp.run_source("go next card", &mut host).unwrap();
    assert_eq!(transition_of(&interp), None);
}

#[test]
fn an_unknown_effect_is_a_syntax_error() {
    let err = run_err("visual effect sparkle");
    assert!(
        err.message.contains("isn't a visual effect"),
        "{}",
        err.message
    );
    let err = run_err("go next card with visual effect wipe sideways");
    assert!(err.message.contains("speed"), "{}", err.message);
}

// ----- players and browsers (PRT-11) ------------------------------------------

#[test]
fn drag_and_drop_messages_and_properties() {
    // DRG-1, DRG-2: a backend starts a drag over a card, sends dragEnter
    // (a handler accepts it), then dragDrop, where the handler reads the
    // files, which count as chosen by the person.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "set the script of this card to \"on dragEnter\" & return & \"set the acceptDrop to true\" & return & \"end dragEnter\" & return & \"on dragDrop\" & return & \"put the dragData[\" & quote & \"files\" & quote & \"] && the dragAction\" & return & \"end dragDrop\"\nput the long id of this card into tCard",
            &mut host,
        )
        .unwrap();
    let card = interp.variable("tCard").unwrap().text().to_string();
    let mut data = Array::new();
    data.set("files", Value::from("photo.png"));
    interp.set_drag(data, Some(&card), None);
    assert_eq!(interp.drag_state(), (false, "copy".to_string()));
    interp.send_event(&card, "dragEnter").unwrap();
    interp.run_to_end(&mut host).unwrap();
    assert!(interp.drag_state().0, "the handler accepted it");
    interp.send_event(&card, "dragDrop").unwrap();
    interp.run_to_end(&mut host).unwrap();
    assert_eq!(host.out, vec!["photo.png copy"]);
    interp.end_drag();
    // A script can set the drag's data and action too.
    assert_eq!(
        run("set the dragData[\"text\"] to \"hi\"\nput the dragData[\"text\"]\nset the dragAction to move\nput the dragAction"),
        vec!["hi", "move"]
    );
    assert!(run_err("set the dragAction to fling")
        .message
        .contains("copy, move"));
}

#[test]
fn drag_data_by_the_systems_names() {
    // DRG-7: fullDragData and rawDragData are the dragData seen other ways.
    assert_eq!(
        run(
            "set the rawDragData[\"public.utf8-plain-text\"] to textEncode(\"h\u{e9}\", \"UTF-8\")
put the dragData[\"text\"]
put textDecode(the rawDragData[\"text/plain;charset=utf-8\"], \"UTF-8\")
set the fullDragData[\"files\"] to \"/a b.png\"
put the rawDragData[\"text/uri-list\"]
put the fullDragData into tAll
put the keys of tAll
set the rawDragData[\"com.example.mine\"] to \"xyz\"
put the dragData[\"com.example.mine\"]
set the fullDragData to empty
put the dragData into tAll
put the number of lines of the keys of tAll"
        ),
        vec![
            "h\u{e9}",
            "h\u{e9}",
            "file:///a%20b.png",
            "text\nfiles",
            "xyz",
            "0"
        ]
    );
    assert!(run_err("set the rawDragData to \"x\"")
        .message
        .contains("one key at a time"));
}

#[test]
fn a_system_window_is_one_of_the_decorations() {
    // WIN-54; WIN-55's shape and the liveResizing are only kept here.
    assert_eq!(
        run("create stack \"Tool\"
put the systemWindow of stack \"Tool\" && the windowShape of stack \"Tool\" && the liveResizing of stack \"Tool\"
set the decorations of stack \"Tool\" to \"title,close\"
set the systemWindow of stack \"Tool\" to true
put the decorations of stack \"Tool\"
set the decorations of stack \"Tool\" to \"title\"
put the systemWindow of stack \"Tool\""),
        vec!["false 0 false", "title,close,system", "false"]
    );
}

#[test]
fn formatted_text_wraps_and_unwraps() {
    // TXT-9: estimated here, 6 pixels a letter of size 12.
    let out = run("create field \"F\"
set the rect of field \"F\" to 0,0,80,100
put \"one two three four\" & return & \"five\" into field \"F\"
put the formattedText of field \"F\" into tText
put tText
set the formattedText of field \"F\" to tText
put the text of field \"F\"");
    let wrapped = &out[0];
    assert!(wrapped.ends_with("four\n\nfive"), "{wrapped:?}");
    assert!(
        wrapped.split("\n\n").next().unwrap().contains('\n'),
        "{wrapped:?}"
    );
    assert_eq!(out[1], "one two three four\nfive");
}

#[test]
fn the_places_of_the_selection_and_of_found_text() {
    // SEL-21: estimated here; empty with nothing selected or found.
    let out = run("create field \"F\"
set the rect of field \"F\" to 20,30,220,130
put \"one\" & return & \"two\" into field \"F\"
put \"[\" & the foundLoc & the selectedLoc & \"]\"
find \"one\"
put the foundLoc into tOne
find \"two\"
put (item 1 of the foundLoc = item 1 of tOne) && (item 2 of the foundLoc > item 2 of tOne)
select char 2 of field \"F\"
put (item 1 of the selectedLoc > item 1 of tOne) && (item 2 of the selectedLoc = item 2 of tOne)
put selectedLoc() is the selectedLoc");
    assert_eq!(out, ["[]", "true true", "true true", "true"]);
    // EVT-26: there is no picture to take the color from.
    assert!(run_err("put the mouseColor")
        .message
        .contains("doesn't draw"));
}

#[test]
fn a_menu_buttons_title_and_mouse_button() {
    // BTN-21, BTN-22: labelWidth is another name for the titleWidth.
    assert_eq!(
        run("create button \"b\"
put the titleWidth of button \"b\" && the menuMouseButton of button \"b\"
set the labelWidth of button \"b\" to 40
put the titleWidth of button \"b\""),
        vec!["0 0", "40"]
    );
}

#[test]
fn show_and_hide_with_an_effect_and_as_sheet() {
    // VFX-4, DLG-7
    let src = "create button \"b\"
hide button \"b\" with visual effect dissolve slowly
put the visible of button \"b\"
show button \"b\" with dissolve fast
put the visible of button \"b\"
ask \"Name?\" with \"Ada\" as sheet
put it";
    assert_eq!(run(src), vec!["false", "true", "Ada"]);
}

#[test]
fn small_compatibility_forms() {
    // VFX-5, EDT-1, DLG-5, DLG-8, SET-4, ARR-13, HND-18, CHK-13, DAT-7, ENV-1
    let src = "create button \"b\"
visual effect barn open
lock screen for visual effect in rect \"0,0,10,10\"
unlock screen
stop editing
ask question \"Name?\" with \"Ada\" titled \"Who\" as sheet
put it
answer \"Hi\" with \"OK\" titled \"Hello\"
set the \"cTest\" of button \"b\" to 4
set cOther[\"k\"] of button \"b\" to 5
put the cTest of button \"b\" && the cOther[\"k\"] of button \"b\"
put 7 into a[1, 2]
put the keys of a
put trueWord 2 of \"one two\"
put the long seconds > 1000000
put $SURELY_NOT_SET is empty
put f()
function f
  return \"x\" for value
end f";
    assert_eq!(
        run(src),
        vec!["Ada", "4 5", "1,2", "two", "true", "true", "x"]
    );
}

#[test]
fn move_an_object() {
    // MOV-1: the library's xtMove steps the loc along the way.
    let src = "create button \"b\"
set the rect of button \"b\" to \"0,0,20,20\"
move button \"b\" to 110,10 in 10 ticks
put the loc of button \"b\"
move button \"b\" relative 0,50 in 0 ticks
put the loc of button \"b\"
move button \"b\" from 0,0 to \"50,0\" & return & \"50,50\" in 0.1 seconds
put the loc of button \"b\"
move button \"b\" to 70,70
put the loc of button \"b\"";
    assert_eq!(run(src), vec!["110,10", "110,60", "50,50", "70,70"]);
}

#[test]
fn move_without_waiting_ends_with_move_stopped() {
    // MOV-2 (observed in OXT-Beyond 9.7.1, 2026-12-11): the script goes on
    // at once, the object is among the movingControls, steps run during
    // `wait ... with messages`, and moveStopped comes when it arrives.
    let src = "create button \"M\"
set the rect of button \"M\" to 10,10,50,30
set the script of button \"M\" to \"on moveStopped\" & return & \"put \" & quote & \"stopped \" & quote & \" & the loc of me\" & return & \"end moveStopped\"
move button \"M\" to 200,20 in 20 ticks without waiting
put the loc of button \"M\"
put the movingControls is the long id of button \"M\"
wait 40 ticks with messages
put the loc of button \"M\" && \"[\" & the movingControls & \"]\"";
    assert_eq!(
        run(src),
        vec!["30,20", "true", "stopped 200,20", "200,20 []"]
    );
}

#[test]
fn stop_moving_leaves_an_object_where_it_is() {
    // MOV-2: no moveStopped after `stop moving`, as in OpenXTalk; a waiting
    // move sends none either.
    let src = "create button \"M\"
set the rect of button \"M\" to 10,10,50,30
set the script of button \"M\" to \"on moveStopped\" & return & \"put \" & quote & \"stopped\" & quote & return & \"end moveStopped\"
move button \"M\" to 300,20 in 60 ticks without waiting
wait 10 ticks with messages
stop moving button \"M\"
put (the loc of button \"M\" is not \"300,20\") && \"[\" & the movingControls & \"]\"
wait 10 ticks with messages
move button \"M\" to 10,20 in 5 ticks
put the loc of button \"M\"";
    assert_eq!(run(src), vec!["true []", "10,20"]);
}

#[test]
fn a_waiting_move_handles_messages_unless_told_not_to() {
    // MOV-2: during a move that waits, messages sent `in` some time run,
    // unless `without messages`.
    let src = "create button \"M\"
set the rect of button \"M\" to 10,10,50,30
set the script of button \"M\" to \"on ping\" & return & \"put \" & quote & \"ping\" & quote & return & \"end ping\"
send \"ping\" to button \"M\" in 2 ticks
move button \"M\" to 100,20 in 20 ticks
put \"moved\"
send \"ping\" to button \"M\" in 2 ticks
move button \"M\" to 10,20 in 20 ticks without messages
put \"moved again\"";
    assert_eq!(run(src), vec!["ping", "moved", "moved again", "ping"]);
}

#[test]
fn lock_messages_stops_system_messages() {
    // LCK-1: while messages are locked, `go` sends no closeCard or
    // openCard; `send` still delivers; unlocking or the script's end
    // brings them back.
    let src = "create card \"Two\"\nset the script of this stack to \"on openCard\" & return & \"put \" & quote & \"open \" & quote & \" & the short name of this card\" & return & \"end openCard\" & return & \"on ping\" & return & \"put \" & quote & \"ping\" & quote & return & \"end ping\"\nlock messages\nput the lockMessages\ngo card 1\nsend \"ping\" to this stack\nunlock messages\nput the lockMessages\ngo card \"Two\"\nset the lockMessages to true\ngo card 1\nset the lockMessages to false\ngo card \"Two\"";
    assert_eq!(
        run(src),
        vec!["true", "ping", "false", "open Two", "open Two"]
    );
    // Released when the script ends.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source("lock messages", &mut host).unwrap();
    interp
        .run_source("put the lockMessages", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["false"]);
}

#[test]
fn lock_moves_cursor_and_recent_are_remembered() {
    // LCK-2: each lock sets its property. What they do is in locks.rs.
    let src = "lock moves\nlock recent\nlock error dialogs\nput the lockMoves && the lockRecent && the lockErrorDialogs\nunlock moves\nput the lockMoves\nlock cursor\nput the lockCursor\non lock x\n  put \"handler\" && x\nend lock\nlock 5";
    assert_eq!(
        run(src),
        vec!["true true true", "false", "true", "handler 5"]
    );
}

#[test]
fn modifier_keys_come_from_the_backend() {
    // KEY-4: down or up, as the backend reports; up when nothing says.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "put the shiftKey && the optionKey && the keysDown",
            &mut host,
        )
        .unwrap();
    interp.set_keys(
        crate::Modifiers {
            shift: true,
            option: true,
            command: false,
            control: true,
            caps_lock: true,
        },
        vec![65505, 97],
    );
    interp
        .run_source(
            "put the shiftKey && the optionKey && the altKey && the commandKey && the controlKey && the capsLockKey\nput the keysDown\nif the shiftKey is down then put \"shifted\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out,
        vec![
            "up up ",
            "down down down up down down",
            "65505,97",
            "shifted"
        ]
    );
}

#[test]
fn the_pointer_on_the_screen_and_what_is_under_it() {
    // EVT-4: the screenMouseLoc, mouseControl, mouseStack, mouseClick.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create button \"B\"\nset the name of this stack to \"Main\"",
            &mut host,
        )
        .unwrap();
    interp.set_screen_pointer(300, 200, Some("button id 3 of stack id 1"));
    interp.set_click(5, 5);
    interp
        .run_source(
            "put the screenMouseLoc\nput the mouseControl\nput the mouseStack\nput the mouseClick\nput the mouseClick",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out,
        vec![
            "300,200",
            "button id 3 of stack id 1",
            "Main",
            "true",
            "false"
        ]
    );
    // Over a card, there is no control.
    interp.set_screen_pointer(1, 2, Some("card id 2 of stack id 1"));
    host.out.clear();
    interp
        .run_source(
            "put \"[\" & the mouseControl & \"]\" && the mouseStack",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["[] Main"]);
}

#[test]
fn the_click_in_a_field() {
    // EVT-5: clickLine, clickText, clickChunk, clickCharChunk, clickField.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create field \"List\"\nput \"red apple\" & return & \"green pear\" into field \"List\"",
            &mut host,
        )
        .unwrap();
    interp.set_click(1, 1);
    // In "pear": "red apple\ngreen p|ear" is character 16.
    interp
        .set_click_char("field id 3 of stack id 1", 16)
        .unwrap();
    interp
        .run_source(
            "put the clickLine\nput the clickText\nput the clickChunk\nput the clickCharChunk\nput the clickField\nput value(the clickLine)",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out,
        vec![
            "line 2 of field 1",
            "pear",
            "char 17 to 20 of field 1",
            "char 17 to 17 of field 1",
            "field 1",
            "green pear"
        ]
    );
    // EVT-6: what the click names can be changed.
    host.out.clear();
    interp
        .run_source(
            "put \"plum\" into the clickChunk\nput \"> \" before the clickLine\nput field 1",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["red apple\n> green plum"]);
    // A click elsewhere forgets it.
    interp.set_click(9, 9);
    host.out.clear();
    interp
        .run_source("put \"[\" & the clickLine & \"]\"", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["[]"]);
}

// ----- tooltips and button icons (TIP-1, ICN-1) ------

#[test]
fn controls_have_tooltips() {
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(
            "create button \"B\"
put \"[\" & the toolTip of button \"B\" & \"]\"
set the toolTip of button \"B\" to \"Saves the card\"
put the toolTip of button \"B\"
create field \"F\"
set the toolTip of field \"F\" to \"Your name\"
put the toolTip of field \"F\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["[]", "Saves the card", "Your name"]);
}

#[test]
fn a_button_shows_its_icons_from_images_by_id() {
    let script = format!(
        r#"
create image "Dot"
set the text of image "Dot" to base64Decode("{PNG_1X1}")
create button "B"
put the icon of button "B"
set the icon of button "B" to the short id of image "Dot"
set the hiliteIcon of button "B" to 999
create stack "Icons"
create field "Spacer"
create image "Star"
set the text of image "Star" to base64Decode("{PNG_1X1}")
put the short id of image "Star" into tStar
go stack "Untitled"
set the armedIcon of button "B" to tStar
"#
    );
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source(&script, &mut host).unwrap();
    // Star's id (4) is a button in this stack, not an image, so the armed
    // icon must come from the other stack.
    assert_eq!(host.out, vec!["0"]);
    let view = interp.view().unwrap();
    let text = crate::json::to_json(&view, crate::json::Layout::Minified, None);
    // The icon from its own stack, the armed icon from another stack; the
    // hilite icon names no image, so it isn't given.
    assert!(
        text.contains("\"icon\":\"data:image/png;base64,iVBORw0KGgo"),
        "{text}"
    );
    assert!(
        text.contains("\"armedicon\":\"data:image/png;base64,iVBORw0KGgo"),
        "{text}"
    );
    assert!(!text.contains("\"hiliteicon\":\"data:"), "{text}");
}

// ----- styled text (STY-1 to STY-5) ------

#[test]
fn opening_and_closing_stacks_sends_messages() {
    // WIN-12, in the order OXT-Beyond sends them.
    let sent = |steps: &str| {
        let names = "preOpenStack,openStack,preOpenCard,openCard,closeCard,closeStack";
        run(&format!(
            "put empty into tScript
repeat for each item tName in \"{names}\"
put \"on\" && tName & return & \"put\" && quote & tName & quote && \"&& the short name of the target\" & return & \"end\" && tName & return after tScript
end repeat
lock messages
create stack \"A\"
set the script of stack \"A\" to tScript
go stack \"A\"
set the name of card 1 of stack \"A\" to \"One\"
create card \"Two\"
go card \"One\"
close stack \"A\"
unlock messages
{steps}"
        ))
    };
    let opened = [
        "preOpenStack One",
        "preOpenCard One",
        "openStack One",
        "openCard One",
    ];
    assert_eq!(sent("go stack \"A\""), opened);
    assert_eq!(sent("open stack \"A\""), opened);
    // Another card of an open stack.
    assert_eq!(
        sent("go stack \"A\"\ngo card \"Two\"")[4..],
        ["closeCard One", "preOpenCard Two", "openCard Two"]
    );
    // A stack that only comes to the front gets none.
    assert_eq!(
        sent("go stack \"A\"\ngo stack id 1\ngo stack \"A\"").len(),
        4
    );
    assert_eq!(
        sent("go stack \"A\"\nclose stack \"A\"")[4..],
        ["closeCard One", "closeStack One"]
    );
}

#[test]
fn opening_and_closing_backgrounds_sends_messages() {
    // WIN-13, in the order OXT-Beyond sends them, with the background's id.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let names = "preOpenStack,openStack,preOpenBackground,openBackground,preOpenCard,openCard,closeCard,closeBackground,closeStack";
    let make = format!(
        "put empty into tScript
repeat for each item tName in \"{names}\"
put \"on\" && tName && \"pId\" & return & \"put\" && quote & tName & quote && \"&& the short name of the target && pId\" & return & \"end\" && tName & return after tScript
end repeat
set the name of this stack to \"A\"
set the script of this stack to tScript
lock messages
set the name of card 1 to \"One\"
create background \"First\"
create card \"Two\"
create card \"Three\"
create background \"Other\"
remove background \"First\" from card 3"
    );
    interp.run_source(&make, &mut host).unwrap();
    let tree = interp.export_stack("stack id 1").unwrap();
    let ids: Vec<i64> = tree
        .children
        .iter()
        .filter(|c| c.kind == "background")
        .map(|c| c.id)
        .collect();
    let [first, other] = ids[..] else {
        panic!("two backgrounds: {ids:?}")
    };
    let mut interp = Interpreter::new();
    let stack = interp.import_stack(&tree).unwrap();
    let script = format!("go {stack}\ngo card \"Two\"\ngo card \"Three\"\nclose {stack}");
    let mut host = Capture::default();
    interp.run_source(&script, &mut host).unwrap();
    let sent: Vec<&str> = host.out.iter().map(|line| line.trim_end()).collect();
    let background = |name: &str, card: &str, id: i64| format!("{name}Background {card} {id}");
    assert_eq!(
        sent,
        [
            "preOpenStack One",
            &background("preOpen", "One", first),
            "preOpenCard One",
            "openStack One",
            &background("open", "One", first),
            "openCard One",
            "closeCard One",
            "preOpenCard Two",
            "openCard Two",
            "closeCard Two",
            &background("close", "Two", first),
            &background("preOpen", "Three", other),
            "preOpenCard Three",
            &background("open", "Three", other),
            "openCard Three",
            "closeCard Three",
            &background("close", "Three", other),
            "closeStack Three",
        ]
    );
}

#[test]
fn the_default_stack_is_what_this_stack_means() {
    // WIN-14, as observed in OpenXTalk.
    let out = run("create stack \"B\"
create stack \"A\"
go stack \"Untitled\"
set the defaultStack to \"A\"
put the defaultStack && the short name of this stack && the topStack
put the short name of this card of the defaultStack is the short name of card 1 of stack \"A\"
set the script of stack \"B\" to \"on say; put the defaultStack; set the defaultStack to Untitled; end say; on away; go stack B; end away; setProp pp; put the defaultStack; end pp\"
send \"say\" to stack \"B\"
put the defaultStack
dispatch \"say\" to stack \"B\"
set the pp of stack \"B\" to 1
put the defaultStack && there is a stack (the defaultStack)
send \"away\" to stack \"B\"
put the defaultStack && the topStack
set the defaultStack to the name of stack \"A\"
put the short name of the defaultStack");
    assert_eq!(
        out,
        [
            "stack \"A\" A stack \"Untitled\"",
            "true",
            "stack \"B\"",
            "stack \"A\"",
            "stack \"B\"",
            "stack \"B\"",
            "stack \"A\" true",
            "stack \"B\" stack \"B\"",
            "A",
        ]
    );
    let e = run_err("set the defaultStack to \"Nope\"");
    assert!(e.message.contains("no stack \"Nope\""), "{}", e.message);
}

#[test]
fn the_default_stack_doesnt_change_what_is_shown() {
    // WIN-14: the front stack is drawn, and its clicks are about it.
    let mut vm = Interpreter::new();
    let mut host = Capture::default();
    vm.run_source(
        "create stack \"A\"\ngo stack \"Untitled\"\ncreate button \"B\"\nset the script of button \"B\" to \"on mouseUp; put the short name of this stack; end mouseUp\"\nset the defaultStack to \"A\"",
        &mut host,
    )
    .unwrap();
    let view = vm.view().unwrap();
    let stack = view.as_array().unwrap().get("stack").unwrap().clone();
    assert_eq!(
        stack.as_array().unwrap().get("ref"),
        Some(&Value::from("stack id 1"))
    );
}

#[test]
fn livecode_names_reach_our_handlers() {
    // LCN-1: called, sent, and dispatched; a script's own handler of the
    // LiveCode name comes first, and passing goes on to ours.
    let setup = format!(
        r#"{GEOMETRY}set the width of this stack to 500
set the left of btn "move" to 50
"#
    );
    let left = "put the left of btn \"move\"";
    let moved = |calls: &str| run(&format!("{setup}{calls}\n{left}"));
    let first = moved("revUpdateGeometry");
    assert_ne!(first, vec!["50"]);
    assert_eq!(moved("send \"revUpdateGeometry\" to this card"), first);
    assert_eq!(
        moved("dispatch \"revUpdateGeometry\"\nput it"),
        vec!["handled".to_string(), first[0].clone()]
    );
    let own = "set the script of this card to \"on revUpdateGeometry; put mine; end revUpdateGeometry\"\nrevUpdateGeometry";
    assert_eq!(moved(own), vec!["mine", "50"]);
    let passed = "set the script of this card to \"on revUpdateGeometry; put mine; pass revUpdateGeometry; end revUpdateGeometry\"\nrevUpdateGeometry";
    assert_eq!(moved(passed), vec!["mine".to_string(), first[0].clone()]);
}

#[test]
fn controls_follow_their_window_by_their_geometry_settings() {
    // GEO-1 to GEO-4, each place as observed in OpenXTalk.
    let out = run(&format!(
        r#"{GEOMETRY}set the width of this stack to 500
show9 "wide"
set the height of this stack to 700
set the left of btn "move" to 50
revUpdateGeometry
show9 "tall"
lock messages
set the width of this stack to 300
unlock messages
show9 "locked"
create card "Two"
go card 1
show9 "opened"
set the left of btn "move" to 50
revCacheGeometry
set the width of this stack to 400
put the left of btn "move"
put the cREVGeometry of btn "part" into g
put 140 into g["Master,minWidth"]
set the cREVGeometry of btn "part" to g
put the cREVGeometry of btn "all" into g
put 200 into g["Master,maxWidth"]
set the cREVGeometry of btn "all" to g
set the width of this stack to 200
put the rect of btn "part"
set the width of this stack to 480
put the rect of btn "all""#
    ));
    assert_eq!(
        out,
        [
            "wide 338,84,466,110 12,16,267,39 16,140,466,572 471,0,481,10",
            "tall 338,84,466,110 12,16,267,39 16,140,466,672 471,0,481,10",
            "locked 338,84,466,110 12,16,267,39 16,140,466,672 471,0,481,10",
            "opened 138,84,266,110 12,16,160,39 16,140,266,672 271,0,281,10",
            "150",
            "12,16,152,39",
            "16,140,216,672",
        ]
    );
}

#[test]
fn a_stack_s_own_resize_stack_comes_first() {
    // The library works only when the message reaches it, as in OpenXTalk,
    // and a script that changes the size sends the message too (WIN-10).
    let out = run(&format!(
        r#"{GEOMETRY}set the script of this card to "on resizeStack w, h, ow, oh; put w & comma & h & comma & ow & comma & oh; if w > 400 then pass resizeStack; end resizeStack"
set the width of this stack to 350
put the left of btn "move"
set the width of this stack to 350
set the width of this stack to 500
put the left of btn "move""#
    ));
    assert_eq!(out, ["350,600,300,600", "138", "500,600,350,600", "338"]);
}

#[test]
fn a_control_says_how_much_room_its_text_needs() {
    // MSR-1: estimated here; a host that draws text measures it. A field's
    // text has 8 pixels at each side, and 4 above and below (MRG-2).
    let out = run(r#"create button "Go"
put the formattedWidth of btn "Go" && the formattedHeight of btn "Go"
create field "F"
set the width of fld "F" to 68
put "twenty letters here." & return & "two" into fld "F"
put the formattedWidth of fld "F" && the formattedHeight of fld "F"
set the dontWrap of fld "F" to true
put the formattedWidth of fld "F" && the formattedHeight of fld "F"
try
  set the formattedWidth of fld "F" to 5
catch e
  put e
end try"#);
    assert_eq!(
        out,
        [
            "20 24",
            "68 72",
            "136 40",
            "The formattedwidth of an object can't be changed",
        ]
    );
}

#[test]
fn geometry_protects_text_and_keeps_to_its_limits() {
    // GEO-5 and GEO-6. Button "part" is 12 from the left and has no text
    // protection at first; its label needs 8 + 20 * 6 = 128 pixels.
    let out = run(&format!(
        r#"{GEOMETRY}on also who, key, v
  put the cREVGeometry of btn who into g
  put v into g["Master," & key]
  set the cREVGeometry of btn who to g
end also
set the label of btn "part" to "twenty letters here."
set the width of this stack to 200
put the rect of btn "part"
also "part", "dontClipText", true
set the width of this stack to 190
put the rect of btn "part"
also "part", "maxWidth", 100
set the width of this stack to 180
put the rect of btn "part"
also "part", "maxWidth", empty
also "part", "showHScroll", true
set the width of this stack to 170
put the rect of btn "part"
also "part", "dontClipText", false
set the width of this stack to 500
also "part", "minLeft", 40
also "move", "maxRight", 400
also "all", "maxRight", 300
set the width of this stack to 510
put the rect of btn "part" && the rect of btn "move" && the rect of btn "all"
set the width of this stack to 500
put the rect of btn "part" && the rect of btn "move" && the rect of btn "all""#
    ));
    assert_eq!(
        out,
        [
            "12,16,107,39",
            "12,16,140,40",
            "12,16,112,40",
            "12,16,91,40",
            "40,16,300,40 272,84,400,110 16,140,300,572",
            "40,16,295,40 272,84,400,110 16,140,300,572",
        ]
    );
}

#[test]
fn a_card_says_where_its_controls_are() {
    // MSR-2 and WIN-16, as observed in OpenXTalk.
    let out = run(r#"set the rect of this stack to "100,100,400,300"
put the formattedRect of this card
create button "a"
set the rect of btn "a" to "-50,20,30,60"
create button "b"
set the rect of btn "b" to "350,250,450,390"
create button "hidden"
set the rect of btn "hidden" to "0,0,900,900"
hide btn "hidden"
put the formattedRect of this card && the formattedWidth of this card && the formattedHeight of this card && the formattedLeft of this card && the formattedTop of this card
put the effective rect of this card && the effective rect of btn "a" && the effective width of this stack
try
  set the formattedRect of this card to "1,2,3,4"
catch e
  put e
end try"#);
    assert_eq!(
        out,
        [
            "150,100,150,100",
            "-50,20,450,390 500 370 -50 20",
            "0,0,300,200 -50,20,30,60 300",
            "The formattedrect of an object can't be changed",
        ]
    );
}

#[test]
fn a_card_scrolls_in_its_window() {
    // WIN-15: HyperCard's `card window`, never past what is on the card.
    let out = run(r#"set the rect of this stack to "100,100,300,200"
create button "b"
set the rect of btn "b" to "0,0,500,340"
put the scroll of card window && the rect of the cd window
set the scroll of card window to 120,50
put the scroll of this stack
set the scroll of cd wd to 9999,-20
put the scroll of card window
set the width of card window to 400
put the scroll of card window
hide btn "b"
put the scroll of card window
try
  set the scroll of card window to 12
catch e
  put e
end try"#);
    assert_eq!(
        out,
        [
            "0,0 100,100,300,200",
            "120,50",
            "300,0",
            "100,0",
            "0,0",
            "Expected two numbers, like 100,80",
        ]
    );
}

#[test]
fn a_button_shows_an_icon_of_a_picture_pack() {
    // ICN-2, PIC-1: under MetaCard's ids, unless a stack has an image with
    // that id. The engine has none of its own.
    let pack = include_str!("../../../../web/pictures/metacard.tsv");
    let mut interp = Interpreter::new();
    interp.add_pictures(pack).unwrap();
    let mut host = Capture::default();
    interp
        .run_source(
            "create button \"B\"\nset the icon of button \"B\" to 302\nset the hiliteIcon of button \"B\" to 700",
            &mut host,
        )
        .unwrap();
    let view = interp.view().unwrap();
    let text = crate::json::to_json(&view, crate::json::Layout::Minified, None);
    assert!(
        text.contains("\"icon\":\"data:image/png;base64,iVBORw0KGgo"),
        "{text}"
    );
    assert!(!text.contains("\"hiliteicon\":\"data:"), "{text}");
    // What an import takes to be MetaCard's is what the pack has.
    use crate::pictures::{is_metacards, PictureKind, Pictures};
    let mut pictures = Pictures::default();
    pictures.add(pack).unwrap();
    for kind in [
        PictureKind::Icon,
        PictureKind::Pattern,
        PictureKind::Cursor,
        PictureKind::Brush,
    ] {
        for n in 0..1100 {
            assert_eq!(
                pictures.get(kind, n).is_some(),
                is_metacards(kind, n),
                "{n}"
            );
        }
    }
    let err = pictures.add("icon\t5\t\tAAAA").unwrap_err();
    assert_eq!(err.message, "Line 1 of the pictures has no picture");
}

#[test]
fn a_stack_has_a_scale_factor_that_leaves_its_rect_alone() {
    // WIN-32, as observed in OpenXTalk Beyond (2026-12-09): 1 by default;
    // the rect stays in the stack's coordinates; 0, below, and text that
    // isn't a number are errors.
    let out = run(r#"set the rect of this stack to "100,100,500,400"
put the scaleFactor of this stack
set the scaleFactor of this stack to 0.5
put the scaleFactor of this stack && the rect of this stack
try
  set the scaleFactor of this stack to 0
catch e
  put "error" && e
end try
try
  set the scaleFactor of this stack to "abc"
catch e
  put "error"
end try
put the scaleFactor of this stack"#);
    assert_eq!(
        out,
        [
            "1",
            "0.5 100,100,500,400",
            "error The scaleFactor must be a number above 0, so it can't be 0",
            "error",
            "0.5"
        ]
    );
}

#[test]
fn a_card_has_a_scale_factor_of_its_own() {
    // WIN-33: as the stack's, the same name and rules; each card its own.
    let out = run(r#"create card
put the scaleFactor of this card
set the scaleFactor of card 1 to 2
put the scaleFactor of card 1 && the scaleFactor of card 2 && the scaleFactor of this stack
try
  set the scaleFactor of this card to -1
catch e
  put "error"
end try"#);
    assert_eq!(out, ["1", "2 1 1", "error"]);
}

#[test]
fn a_menu_buttons_selected_line_is_its_last_chosen_item() {
    // SEL-10, as LiveCode and OpenXTalk scripts use it in menuPick:
    // `get the selectedLine of me; put word 2 of it into tLineNum`.
    let setup = r#"create button "Voices"
set the style of button "Voices" to "menu"
set the menuMode of button "Voices" to "option"
put "Alex" & return & "Alice" & return & "Alva" into button "Voices"
put "[" & the selectedLine of button "Voices" & "]"
set the script of button "Voices" to "on menuPick pItem" & return & "get the selectedLine of me" & return & "put word 2 of it into tLineNum" & return & "put tLineNum && line tLineNum of me && the selectedText of me" & return & "end menuPick"
"#;
    let (_, out) = choose(setup, "button id 3 of stack id 1", "Alva");
    assert_eq!(out, vec!["3 Alva Alva"]);
}

#[test]
fn measure_text_gives_the_room_text_needs_in_an_objects_font() {
    // MSR-2: estimated here, from the text size; a host that draws text
    // measures it. The object is a reference, not its contents.
    let out = run(r#"create button "B"
set the textSize of button "B" to 20
put "ignored" into button "B"
put measureText("Hello", button "B")
put measureText("Hello" & return & "there", button "B", "size")
put measureText(empty, button "B", "Width")
try
  get measureText("x", button "B", "bounds")
catch e
  put e
end try"#);
    assert_eq!(
        out,
        [
            "50",
            "50,54",
            "0",
            "measureText gives the width or the size, not \"bounds\""
        ]
    );
}

#[test]
fn the_window_bounding_rect_is_the_screens_working_area_or_what_was_set() {
    // WIN-34: as MetaCard and LiveCode name it; empty with no screen.
    let script = r#"put "[" & the windowBoundingRect & "]"
set the windowBoundingRect to "10,30,800.4,600"
put the windowBoundingRect
set the windowBoundingRect to empty
put "[" & the windowBoundingRect & "]"
try
  set the windowBoundingRect to "1,2,3"
catch e
  put e
end try"#;
    let mut interp = Interpreter::new();
    let mut host = OnScreen::default();
    interp.run_source(script, &mut host).unwrap();
    assert_eq!(
        host.0 .0.out,
        [
            "[0,25,1024,700]",
            "10,30,800,600",
            "[0,25,1024,700]",
            "The windowBoundingRect is a rectangle, like 0,25,1024,768, not \"1,2,3\""
        ]
    );
    assert_eq!(run(r#"put "[" & the windowBoundingRect & "]""#), ["[]"]);
}

#[test]
fn the_backdrop_is_in_the_view_as_a_color() {
    // BDR-1: none leaves it out; a color is "r,g,b"; a pattern, not drawn
    // yet, is black.
    let mut interp = Interpreter::new();
    let mut host = OnScreen::default();
    let backdrop = |interp: &Interpreter| {
        let view = interp.view().unwrap();
        let text = crate::json::to_json(&view, crate::json::Layout::Minified, None);
        text.split("\"backdrop\":\"")
            .nth(1)
            .map(|rest| rest.split('"').next().unwrap_or_default().to_string())
    };
    interp.run_source("create button \"B\"", &mut host).unwrap();
    assert_eq!(backdrop(&interp), None);
    interp
        .run_source("set the backdrop to \"red\"", &mut host)
        .unwrap();
    assert_eq!(backdrop(&interp).as_deref(), Some("255,0,0"));
    interp
        .run_source("set the backdrop to 12", &mut host)
        .unwrap();
    assert_eq!(backdrop(&interp).as_deref(), Some("0,0,0"));
    // BDR-2: the hideBackdrop goes with it, when it is true.
    let hides = |interp: &Interpreter| {
        let view = interp.view().unwrap();
        crate::json::to_json(&view, crate::json::Layout::Minified, None)
            .contains("\"hideBackdrop\":true")
    };
    assert!(!hides(&interp));
    interp
        .run_source("set the hideBackdrop to true", &mut host)
        .unwrap();
    assert!(hides(&interp));
    interp
        .run_source("set the backdrop to none", &mut host)
        .unwrap();
    assert_eq!(backdrop(&interp), None);
    assert!(!hides(&interp));
}

#[test]
fn startup_goes_to_the_first_stack_opened_and_only_once() {
    // STU-1: before preOpenStack, only when the host says the program is
    // starting, and only to the first stack opened after that.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let script = "\"on startup\" & return & \"put\" && quote & \"startup\" & quote && \"&& word 1 of the target\" & return & \"end startup\" & return & \"on preOpenStack\" & return & \"put\" && quote & \"preOpenStack\" & quote & return & \"end preOpenStack\"";
    interp
        .run_source(
            &format!(
                "create stack \"A\"\nset the script of stack \"A\" to {script}\n\
                 create stack \"B\"\nset the script of stack \"B\" to {script}\n\
                 close stack \"A\"\nclose stack \"B\""
            ),
            &mut host,
        )
        .unwrap();
    // Opened before the program starts: no startup.
    interp
        .run_source("open stack \"A\"\nclose stack \"A\"", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["preOpenStack"]);
    host.out.clear();
    interp.start_up();
    interp
        .run_source("open stack \"A\"\nopen stack \"B\"", &mut host)
        .unwrap();
    assert_eq!(
        host.out,
        vec!["startup card", "preOpenStack", "preOpenStack"]
    );
}

/// Two screens: the main one, and one to its left and a little higher.
#[derive(Default)]
struct TwoScreens(Windowed);

impl Host for TwoScreens {
    fn message(&mut self, text: &str) {
        self.0.message(text);
    }
    fn shows_windows(&self) -> bool {
        true
    }
    fn screen_rects(&self, working: bool) -> String {
        if working {
            "0,25,1024,700\n-1280,-100,0,924"
        } else {
            "0,0,1024,768\n-1280,-100,0,924"
        }
        .to_string()
    }
    fn screen_name(&self) -> String {
        "local Mac".to_string()
    }
}

#[test]
fn the_screen_s_depth_colors_type_and_name() {
    // SCN-1: 32 bits by default where there is a screen, none without.
    let mut interp = Interpreter::new();
    let mut host = TwoScreens::default();
    let script = "put the screenDepth && the screenColors && the screenType\n\
                  put the screenName & \"|\" & the screenVendor\n\
                  put screenDepth()";
    interp.run_source(script, &mut host).unwrap();
    assert_eq!(
        host.0 .0.out,
        vec!["32 4294967296 DirectColor", "local Mac|", "32"]
    );
    let mut none = Capture::default();
    Interpreter::new()
        .run_source(
            "put the screenDepth && the screenColors & \"[\" & the screenType & \"]\"",
            &mut none,
        )
        .unwrap();
    assert_eq!(none.out, vec!["0 1[]"]);
}

#[test]
fn the_screen_settings_are_kept() {
    // SCN-2: the screenGamma, screenNoPixmaps and screenSharedMemory.
    let out = run(
        "put the screenGamma && the screenNoPixmaps && the screenSharedMemory\n\
         set the screenGamma to 1.8\n\
         set the screenNoPixmaps to true\n\
         put the screenGamma && the screenNoPixmaps",
    );
    assert_eq!(out, vec!["2.2 false false", "1.8 true"]);
}

#[test]
fn the_screen_of_a_stack_is_the_screen_its_center_is_on() {
    // SCN-3: a line number of the screenRects, else the nearest screen.
    let mut interp = Interpreter::new();
    let mut host = TwoScreens::default();
    let script = "create stack \"S\"\n\
                  put the screen of stack \"S\"\n\
                  set the rect of stack \"S\" to -900,100,-500,400\n\
                  put the screen of stack \"S\"\n\
                  set the rect of stack \"S\" to 3000,100,3400,400\n\
                  put the screen of stack \"S\"\n\
                  put line (the screen of stack \"S\") of the screenRects";
    interp.run_source(script, &mut host).unwrap();
    assert_eq!(host.0 .0.out, vec!["1", "2", "1", "0,0,1024,768"]);
}

#[test]
fn the_windows_menu_lists_a_person_s_windows_then_the_ide_s() {
    // WIN-35: front to back, hidden stacks left out, the front one checked,
    // `&` doubled; choosing one brings it forward, restored if minimized.
    let script = r#"
create stack "Dictionary"
create stack "A & B"
create stack "C"
create stack "Hidden"
hide stack "Hidden"
set the iconic of stack "A & B" to true
go stack "C"
put xtWindowMenu()
xtShowWindow "A & B"
put the short name of the topStack && the iconic of stack "A & B"
"#;
    let out = run(script);
    assert_eq!(
        out[0],
        "Gather All Windows\n-\n!cC\nA && B\nUntitled\n-\nDictionary"
    );
    assert_eq!(out[1], "A & B false");
}

#[test]
fn gather_all_windows_steps_them_down_from_the_top_left() {
    // WIN-36: back to front, 24 pixels apart from 8 inside the screen's top
    // left (no screen here: 0,0), keeping their sizes; minimized ones stay.
    // The backmost is the test's own "Untitled", at 8,8.
    let script = r#"
create stack "A"
set the rect of stack "A" to 300,300,400,350
create stack "B"
set the rect of stack "B" to 10,400,110,500
create stack "M"
set the rect of stack "M" to 500,500,600,600
set the iconic of stack "M" to true
go stack "A"
xtGatherWindows
put the rect of stack "A"
put the rect of stack "B"
put the rect of stack "M"
"#;
    assert_eq!(
        run(script),
        vec!["56,56,156,106", "32,32,132,132", "500,500,600,600"]
    );
}

#[test]
fn a_click_in_a_palette_runs_in_the_palette() {
    // WIN-37: a palette made in OpenXTalk names its own buttons `of this
    // card`, so a click in it runs with the palette as the default stack.
    // The topStack is still the stack behind it (WIN-19).
    let mut interp = Interpreter::new();
    let mut host = Windowed::default();
    interp
        .run_source(
            "create stack \"Work\"
set the name of card 1 of stack \"Work\" to \"Desk\"
create stack \"Tools\"
set the name of card 1 of stack \"Tools\" to \"Palette card\"
create button \"Browse\" in card 1 of stack \"Tools\"
set the script of button \"Browse\" of card 1 of stack \"Tools\" to \"on mouseUp; put the short name of this card && the short name of the topStack; end mouseUp\"
palette stack \"Tools\"
set the defaultStack to \"Work\"
put the long id of button \"Browse\" of card 1 of stack \"Tools\"",
            &mut host,
        )
        .unwrap();
    let button = host.0.out.last().cloned().unwrap_or_default();
    interp.send_event(&button, "mouseUp").unwrap();
    interp.run(&mut host).unwrap();
    assert_eq!(
        host.0.out.last().map(String::as_str),
        Some("Palette card Work")
    );
    // And after it, the default stack is the one in front again.
    interp
        .run_source("put the short name of this card", &mut host)
        .unwrap();
    assert_eq!(host.0.out.last().map(String::as_str), Some("Desk"));
}

// ----- stacks as menus (MNU-28, MNU-29) ----------------------------------------

/// A picker of brushes, and a button that opens it as its menu.
const STACK_MENU: &str = r#"
create stack "Brushes"
set the rect of this stack to 0, 0, 90, 60
create button "Round"
set the label of button "Round" to "Round Brush"
create button "Square"
set the script of button "Square" to "on mouseUp; put the short name of me && the short name of this stack; end mouseUp"
create field "Size"
close stack "Brushes"
create stack "Main"
set the rect of this stack to 200, 200, 500, 400
create button "Brush"
set the rect of button "Brush" to 10, 20, 110, 40
set the style of button "Brush" to "menu"
set the menuName of button "Brush" to "Brushes"
set the script of button "Brush" to "on menuPick pItem; put picked && pItem; end menuPick"
"#;

struct Menus {
    interp: Interpreter,
    host: OnScreen,
}

impl Menus {
    fn new(more: &str) -> Self {
        let mut menus = Menus {
            interp: Interpreter::new(),
            host: OnScreen::default(),
        };
        menus.script(&format!("{STACK_MENU}{more}"));
        menus
    }
    fn script(&mut self, script: &str) -> Vec<String> {
        self.interp.run_source(script, &mut self.host).unwrap();
        self.shown()
    }
    /// What was put since last asked.
    fn shown(&mut self) -> Vec<String> {
        std::mem::take(&mut self.host.0 .0.out)
    }
    /// An object's reference. Ask before a menu opens: a script waits then.
    fn id(&mut self, object: &str) -> String {
        let long = self.script(&format!("put the long id of {object}"));
        let world = &self.interp.world;
        world
            .ref_string(world.lookup_ref(&long[0]).unwrap())
            .unwrap()
    }
    /// A message to an object, as the page sends one.
    fn send(&mut self, at: &str, message: &str) -> Status {
        self.interp.send_event(at, message).unwrap();
        self.interp.run(&mut self.host).unwrap()
    }
}

#[test]
fn a_menu_buttons_stack_opens_as_its_menu_and_reports_the_choice() {
    let mut m = Menus::new("");
    let brush = m.id("button \"Brush\" of stack \"Main\"");
    let round = m.id("button \"Round\" of stack \"Brushes\"");
    let square = m.id("button \"Square\" of stack \"Brushes\"");
    let field = m.id("field \"Size\" of stack \"Brushes\"");
    // It opens below the button, with no frame, and isn't the topStack.
    assert_eq!(m.send(&brush, "xtOpenStackMenu"), Status::Waiting);
    let view = crate::json::to_json(
        &m.interp.view().unwrap(),
        crate::json::Layout::Minified,
        None,
    );
    assert!(view.contains("\"mode\":\"pulldown\""), "{view}");
    assert!(view.contains("\"rect\":\"210,242,300,302\""), "{view}");
    // A click in a field is for the field.
    m.send(&field, "mouseUp");
    assert!(m.interp.is_waiting_for_modal());
    // A choice closes it; its button gets the item's label.
    assert_eq!(m.send(&round, "mouseUp"), Status::Finished);
    assert_eq!(m.shown(), ["picked Round Brush"]);
    assert_eq!(
        m.script("put the mode of stack \"Brushes\" && (\"Brushes\" is among the lines of the openStacks) && the short name of the topStack"),
        ["0 false Main"]
    );
    // An item's own script runs first, in the stack being worked on.
    m.send(&brush, "xtOpenStackMenu");
    m.send(&square, "mouseUp");
    assert_eq!(m.shown(), ["Square Main", "picked Square"]);
}

#[test]
fn an_option_menu_shows_the_choice_and_a_metacard_button_gets_mouse_up() {
    let mut m = Menus::new(
        "set the menuMode of button \"Brush\" to \"option\"
set the script of button \"Brush\" to \"on mouseUp; put now && the label of me; end mouseUp\"",
    );
    let brush = m.id("button \"Brush\"");
    let round = m.id("button \"Round\" of stack \"Brushes\"");
    m.send(&brush, "xtOpenStackMenu");
    m.send(&round, "mouseUp");
    assert_eq!(m.shown(), ["now Round Brush"]);
    // Its middle was over the button's.
    assert_eq!(m.script("put the loc of stack \"Brushes\""), ["260,230"]);
}

#[test]
fn closing_a_stack_menu_chooses_nothing() {
    let mut m = Menus::new("");
    let brush = m.id("button \"Brush\"");
    let brushes = m.id("stack \"Brushes\"");
    m.send(&brush, "xtOpenStackMenu");
    m.interp.close_stack(&brushes).unwrap();
    assert_eq!(m.interp.run(&mut m.host).unwrap(), Status::Finished);
    assert!(m.shown().is_empty());
}

#[test]
fn popup_stack_waits_and_gives_the_choice_in_the_result() {
    // At a point of the card, moved to stay on the screen.
    let mut m = Menus::new("");
    let round = m.id("button \"Round\" of stack \"Brushes\"");
    let brushes = m.id("stack \"Brushes\"");
    let ask = "popup stack \"Brushes\" at 900, 30\nput the result & \",\" & the rect of stack \"Brushes\"";
    m.interp.load(ask).unwrap();
    assert_eq!(m.interp.run(&mut m.host).unwrap(), Status::Waiting);
    assert_eq!(m.send(&round, "mouseUp"), Status::Finished);
    assert_eq!(m.shown(), ["Round Brush,934,230,1024,290"]);
    m.interp.load(ask).unwrap();
    m.interp.run(&mut m.host).unwrap();
    m.interp.close_stack(&brushes).unwrap();
    m.interp.run(&mut m.host).unwrap();
    assert_eq!(m.shown(), [",934,230,1024,290"]);
    // Handlers with these names still work.
    assert_eq!(m.script("on popup x\nput x\nend popup\npopup 3"), ["3"]);
}

#[test]
fn a_menu_stack_may_change_its_size_as_it_opens() {
    // As MetaCard's stack menu does, with an item for each open stack.
    let mut m = Menus::new(
        "set the rect of stack \"Main\" to 200, 500, 500, 690
set the script of stack \"Brushes\" to \"on preOpenStack; set the height of this stack to 200; end preOpenStack\"",
    );
    let brush = m.id("button \"Brush\"");
    let round = m.id("button \"Round\" of stack \"Brushes\"");
    m.send(&brush, "xtOpenStackMenu");
    m.send(&round, "mouseUp");
    m.shown();
    // No room below the button, so above it.
    assert_eq!(
        m.script("put the rect of stack \"Brushes\""),
        ["210,318,300,518"]
    );
}

#[test]
fn a_menu_torn_off_is_a_palette_that_still_reports_to_its_button() {
    let mut m = Menus::new("set the tearOff of stack \"Brushes\" to true");
    let brush = m.id("button \"Brush\"");
    let round = m.id("button \"Round\" of stack \"Brushes\"");
    let brushes = m.id("stack \"Brushes\"");
    m.send(&brush, "xtOpenStackMenu");
    let view = crate::json::to_json(
        &m.interp.view().unwrap(),
        crate::json::Layout::Minified,
        None,
    );
    assert!(view.contains("\"tearOff\":"), "{view}");
    assert_eq!(m.send(&brushes, "xtTearOffMenu"), Status::Finished);
    for _ in 0..2 {
        m.send(&round, "mouseUp");
        assert_eq!(m.shown(), ["picked Round Brush"]);
    }
    assert_eq!(
        m.script("put the mode of stack \"Brushes\" && the short name of the topStack"),
        ["4 Main"]
    );
}

#[test]
fn a_menu_name_with_no_stack_says_so() {
    let mut m = Menus::new("set the menuName of button \"Brush\" to \"Nowhere\"");
    let brush = m.id("button \"Brush\"");
    m.interp.send_event(&brush, "xtOpenStackMenu").unwrap();
    let e = m.interp.run(&mut m.host).unwrap_err();
    assert!(e.message.contains("\"Nowhere\""), "{}", e.message);
}

// ----- subscribing to changes (PUB-1 to PUB-5) ------------------------------------

/// A palette that writes down what it is told, and a stack to work in.
fn with_watcher(topics: &str, then: &str) -> Vec<String> {
    let mut interp = Interpreter::new();
    let mut host = Windowed::default();
    let set_up = format!(
        r#"create stack "Watcher"
set the script of this stack to "on heard pTopics, pValue; put pTopics & pValue && the short name of this stack; end heard"
create stack "Main"
create button "A"
create button "B"
palette stack "Watcher"
go stack "Main"
subscribe stack "Watcher" to "{topics}" with message "heard""#
    );
    interp.run_source(&set_up, &mut host).unwrap();
    interp.run_source(then, &mut host).unwrap();
    host.0.out
}

#[test]
fn a_subscriber_is_told_once_for_all_a_script_changes() {
    // PUB-2: after the script, whatever the number of changes, in its stack.
    assert_eq!(
        with_watcher(
            "selection",
            "repeat 50 times\nselect button \"A\"\nselect button \"B\"\nend repeat\nput \"done\"",
        ),
        ["done", "selection Watcher"]
    );
    // Back where it was: nothing changed.
    assert!(with_watcher("selection", "select button \"A\"\nselect empty").is_empty());
}

#[test]
fn the_engines_topics() {
    let told = |topic: &str, script: &str| with_watcher(topic, script).join("|");
    // A selected object's properties only.
    assert_eq!(
        told(
            "properties",
            "select button \"A\"\nwait 1 tick\nset the label of button \"A\" to \"x\""
        ),
        "properties Watcher"
    );
    assert_eq!(
        told("properties", "set the label of button \"A\" to \"x\""),
        ""
    );
    assert_eq!(told("objects", "create field \"New\""), "objects Watcher");
    assert_eq!(told("objects", "delete button \"A\""), "objects Watcher");
    assert_eq!(
        told("objects", "set the name of button \"A\" to \"C\""),
        "objects Watcher"
    );
    assert_eq!(
        told("objects", "set the layer of button \"A\" to 2"),
        "objects Watcher"
    );
    assert_eq!(
        told("objects", "set the label of button \"A\" to \"C\""),
        ""
    );
    assert_eq!(told("stacks", "create stack \"More\""), "stacks Watcher");
    assert_eq!(
        told("scripts", "set the script of button \"A\" to \"-- x\""),
        "scripts Watcher"
    );
    assert_eq!(told("tool", "choose pointer tool"), "tool Watcher");
    // Those that change together are one message.
    assert_eq!(
        told("selection, properties, tool", "select button \"A\""),
        "selection,properties Watcher"
    );
}

#[test]
fn windows_and_the_text_selection_are_topics() {
    let told = |topic: &str, script: &str| with_watcher(topic, script).join("|");
    // PUB-6: a window's place, size, being shown, minimized, or open.
    assert_eq!(
        told("windows", "set the topLeft of stack \"Main\" to 300,300"),
        "windows Watcher"
    );
    assert_eq!(
        told("windows", "set the width of stack \"Main\" to 333"),
        "windows Watcher"
    );
    assert_eq!(told("windows", "hide stack \"Main\""), "windows Watcher");
    assert_eq!(told("windows", "create stack \"More\""), "windows Watcher");
    assert_eq!(
        told("windows", "set the label of button \"A\" to \"x\""),
        ""
    );
    // PUB-7: the text selected, or the insertion point moved.
    assert_eq!(
        told(
            "textSelection",
            "create field \"F\"\nput \"hello\" into field \"F\"\nselect char 2 to 3 of field \"F\""
        ),
        "textselection Watcher"
    );
}

#[test]
fn selection_changed_runs_when_something_follows_the_text_selection() {
    // PUB-7 and EVT-12: the page sends selectionChanged only when it is
    // heard; a subscriber to the text selection counts.
    let mut interp = Interpreter::new();
    let mut host = Windowed::default();
    interp
        .run_source(
            "create stack \"Main\"\ncreate field \"F\"\ncreate stack \"Watcher\"",
            &mut host,
        )
        .unwrap();
    let field = "field \"F\" of card 1 of stack \"Main\"";
    assert!(!interp.heard(field, "selectionChanged"));
    interp
        .run_source(
            "subscribe stack \"Watcher\" to \"textSelection\" with message \"heard\"",
            &mut host,
        )
        .unwrap();
    assert!(interp.heard(field, "selectionChanged"));
}

#[test]
fn a_stack_publishes_topics_of_its_own() {
    // PUB-3: the newest value, once. Without `with`, just the topic.
    assert_eq!(
        with_watcher(
            "brush",
            "publish \"brush\" with \"Round\"\npublish \"Brush\" with \"Square\""
        ),
        ["brushSquare Watcher"]
    );
    assert_eq!(
        with_watcher("brush", "publish \"brush\""),
        ["brush Watcher"]
    );
    assert!(with_watcher("brush", "publish \"pen\" with 3").is_empty());
    // Handlers with these names still work.
    assert_eq!(
        with_watcher(
            "brush",
            "on publish x, y\nput x && y\nend publish\non subscribe x\nput x\nend subscribe\npublish 1, 2\nsubscribe 3"
        ),
        ["1 2", "3"]
    );
    let mut interp = Interpreter::new();
    let e = interp
        .run_source("publish \"selection\" with 1", &mut Capture::default())
        .unwrap_err();
    assert!(e.message.contains("The engine publishes"), "{}", e.message);
}

#[test]
fn only_a_stack_that_can_be_seen_is_told() {
    // PUB-4: a hidden one when it is shown again; a closed one not at all.
    assert_eq!(
        with_watcher(
            "brush",
            "on reveal\nput \"shown\"\nshow stack \"Watcher\"\nend reveal\nhide stack \"Watcher\"\npublish \"brush\" with 1\nsend \"reveal\" to this card in 1 tick",
        ),
        ["shown", "brush1 Watcher"]
    );
    assert!(with_watcher(
        "brush",
        "close stack \"Watcher\"\npalette stack \"Watcher\"\npublish \"brush\" with 1"
    )
    .is_empty());
    assert!(with_watcher(
        "brush,pen",
        "unsubscribe stack \"Watcher\" from \"pen\"\npublish \"pen\" with 1"
    )
    .is_empty());
    assert!(with_watcher("selection", "delete stack \"Watcher\"\nselect button \"A\"").is_empty());
}

#[test]
fn subscribers_dont_set_each_other_off_for_ever() {
    // PUB-5: its own changes are no news to it; two that answer each other
    // stop after a few turns.
    let heard = with_watcher(
        "brush",
        r#"set the script of stack "Watcher" to "on heard t, v; put v; publish t with v + 1; end heard"
publish "brush" with 1"#,
    );
    assert_eq!(heard, ["1"]);
    let heard = with_watcher(
        "brush",
        r#"set the script of stack "Watcher" to "on heard t, v; put v; publish t with v + 1; end heard"
set the script of stack "Main" to "on heard t, v; put v; publish t with v + 1; end heard"
subscribe stack "Main" to "brush" with message "heard"
publish "brush" with 1"#,
    );
    assert_eq!(heard, ["1", "2", "3", "4", "5", "6"]);
}

#[test]
fn a_subscriber_is_told_while_a_dialog_is_open() {
    let mut m = Menus::new(
        r#"
create stack "Watcher"
set the script of this stack to "on heard t, v; put t & v; end heard"
create stack "Ask"
create button "Pen"
set the script of button "Pen" to "on mouseUp; publish quote & quote with 5; end mouseUp"
set the script of button "Pen" to "on mouseUp; publish the short name of me with 5; end mouseUp"
close stack "Ask"
palette stack "Watcher"
subscribe stack "Watcher" to "pen" with message "heard""#,
    );
    let pen = m.id("button \"Pen\" of stack \"Ask\"");
    m.interp.load("modal stack \"Ask\"\nput \"after\"").unwrap();
    assert_eq!(m.interp.run(&mut m.host).unwrap(), Status::Waiting);
    assert_eq!(m.send(&pen, "mouseUp"), Status::Waiting);
    assert_eq!(m.shown(), ["pen5"]);
    assert!(m.interp.is_waiting_for_modal());
}

#[test]
fn the_menu_button_tells_a_shared_menu_which_button_opened_it() {
    // MNU-31: one menu for two buttons, and one opened by a script.
    let mut m = Menus::new(
        "create button \"Pen\"
set the style of button \"Pen\" to \"menu\"
set the menuName of button \"Pen\" to \"Brushes\"
create button \"Plain\"
set the script of button \"Plain\" to \"on mouseDown; popup stack \" & quote & \"Brushes\" & quote & \"; end mouseDown\"
set the script of stack \"Brushes\" to \"on openStack; put opened && the menuButton; end openStack\"
set the script of button \"Square\" of stack \"Brushes\" to \"on mouseUp; put the menuButton; hide the menuButton; end mouseUp\"",
    );
    m.shown();
    let square = m.id("button \"Square\" of stack \"Brushes\"");
    for (name, message) in [("Pen", "xtOpenStackMenu"), ("Plain", "mouseDown")] {
        let button = m.id(&format!("button \"{name}\""));
        m.send(&button, message);
        assert_eq!(m.shown(), [format!("opened button \"{name}\"")]);
        m.send(&square, "mouseUp");
        assert_eq!(m.shown()[0], format!("button \"{name}\""));
        assert_eq!(
            m.script(&format!(
                "put the visible of button \"{name}\" && menuButton()"
            )),
            [format!("false button \"{name}\"")]
        );
    }
}

#[test]
fn the_default_menubar_can_be_named() {
    // MNU-35: MetaCard's IDE sets it to its group's name alone.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"
create stack "Bar Stack"
go stack "Bar Stack"
create group "Main Menus"
create stack "Other"
go stack "Other"
set the defaultMenubar to "main menus"
put the defaultMenubar is the long id of group "Main Menus" of card 1 of stack "Bar Stack"
try
  set the defaultMenubar to "No Such Group"
catch e
  put "refused"
end try
"#,
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["true", "refused"]);
}

#[test]
fn the_control_at_a_point_and_points_on_the_screen() {
    // WIN-39: as OXT-Beyond answers (observed 2026-12-17): the innermost,
    // topmost control, numbered among all the card's controls, groups
    // included; empty where there is none.
    let out = run(r#"
create button "a"
set the rect of button "a" to 10,10,60,40
create button "b"
set the rect of button "b" to 100,10,150,40
group button "b"
create button "c"
set the rect of button "c" to 30,20,80,50
put controlAtLoc("20,20") & "|" & controlAtLoc("40,30") & "|" & controlAtLoc("120,20") & "|" & controlAtLoc("300,300")
put the short name of controlAtLoc((120,20))
set the rect of this stack to 100,100,500,400
put globalLoc("5,5") && localLoc("105,105")
put controlAtScreenLoc(globalLoc("20,20"))"#);
    assert_eq!(
        out,
        vec![
            "control 1|control 4|control 3|",
            "b",
            "105,105 5,5",
            "control 1"
        ]
    );
}

#[test]
fn a_cursor_is_shown_while_its_handler_runs() {
    // CUR-1 to CUR-3: in the view while a script runs or it is locked.
    let seen = |source: &str| {
        let mut interp = Interpreter::new();
        let mut host = Capture::default();
        let pack = include_str!("../../../../web/pictures/metacard.tsv");
        interp.add_pictures(pack).unwrap();
        interp.run_source(source, &mut host).unwrap();
        let view = interp.view().unwrap();
        crate::json::to_json(&view, crate::json::Layout::Minified, None)
    };
    assert!(!seen("set the cursor to watch").contains("\"cursor\""));
    let locked = seen("lock cursor\nset the cursor to \"Watch\"");
    assert!(locked.contains("\"cursor\":\"watch\""), "{locked}");
    // The busy ball turns, and an image's hot spot goes with it.
    let one = seen("lock cursor\nset the cursor to busy");
    let two = seen("lock cursor\nset the cursor to busy\nset the cursor to busy");
    assert!(
        one.contains("\"cursor\":{\"src\":\"data:image/png") && one != two,
        "{one}"
    );
    assert!(!seen("lock cursor\nset the cursor to \"fancy\"").contains("\"cursor\""));
    let out = run("create image \"I\"
put the hotSpot of image \"I\" && the xHot of image \"I\"
set the hotSpot of image \"I\" to \"9,4\"
set the yHot of image \"I\" to 7
put the hotSpot of image \"I\" && the yHot of image \"I\" && the cursor && the defaultCursor");
    assert_eq!(out, ["1,1 1", "9,7 7 arrow arrow"]);
}

#[test]
fn the_mouse_over_a_field_and_the_char_clicked() {
    // EVT-19: mouseLine, mouseText, mouseChunk, mouseCharChunk, and
    // mouseChar say where the pointer is in a field's text, as the click
    // functions do for the last click; clickChar is the character clicked.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create field \"List\"\nput \"red apple\" & return & \"green pear\" into field \"List\"",
            &mut host,
        )
        .unwrap();
    interp.set_mouse_char(Some("field id 3 of stack id 1"), Some(4));
    interp.set_click(1, 1);
    interp
        .set_click_char("field id 3 of stack id 1", 16)
        .unwrap();
    interp
        .run_source(
            "put the mouseLine\nput the mouseText\nput the mouseChunk\nput the mouseCharChunk\nput the mouseChar\nput the clickChar",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out,
        vec![
            "line 1 of field 1",
            "apple",
            "char 5 to 9 of field 1",
            "char 5 to 5 of field 1",
            "a",
            "p"
        ]
    );
    // Off a field's text, each is empty.
    host.out.clear();
    interp.set_mouse_char(None, None);
    interp
        .run_source(
            "put the mouseChunk is empty and the mouseChar is empty",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["true"]);
}

#[test]
fn the_focused_object() {
    // EVT-20: the control with the keyboard focus, from the page or
    // `focus`; else the field with the text selection; else the card.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create button \"B\"\ncreate field \"F\"\nput \"hi\" into field \"F\"\nput the focusedObject is the long id of this card\nfocus on button \"B\"\nput the focusedObject is the long id of button \"B\"\nfocus on nothing\nselect char 1 of field \"F\"\nput the focusedObject is the long id of field \"F\"",
            &mut host,
        )
        .unwrap();
    interp.set_focused("button id 3 of stack id 1");
    interp
        .run_source("put the short name of the focusedObject", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["true", "true", "true", "B"]);
}

#[test]
fn grab_makes_a_control_follow_the_pointer_while_the_button_is_down() {
    // EVT-21: `grab` marks the control for the backend only while the
    // button is down (as in a mouseDown handler); letting go ends it. A
    // handler named grab still works.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create button \"B\"\non grab x\n  put \"handler\" && x\nend grab\ngrab button \"B\"\ngrab 5",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["handler 5"]);
    let item = |interp: &Interpreter| format!("{:?}", interp.view());
    assert!(!item(&interp).contains("grabbed"));
    interp.set_pointer(10, 10, true);
    interp.run_source("grab button \"B\"", &mut host).unwrap();
    assert!(item(&interp).contains("grabbed"), "{}", item(&interp));
    interp.set_pointer(20, 20, false);
    assert!(!item(&interp).contains("grabbed"));
    let err = run_err("grab card 1");
    assert!(err.message.contains("only a control"), "{}", err.message);
}

#[test]
fn link_colors_are_the_stacks_or_the_global_ones() {
    // STY-10: linkColor, linkHiliteColor, linkVisitedColor, underlineLinks:
    // global settings a stack may override; the card's view carries the
    // ones in force.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "put the linkColor && the underlineLinks\nset the linkColor to \"255,0,0\"\nset the linkVisitedColor of this stack to \"0,128,0\"\nset the underlineLinks of this stack to false\nput the linkColor of this stack is empty",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["0,0,238 true", "true"]);
    let view = format!("{:?}", interp.view());
    for want in ["#FF0000", "#008000", "\"false\""] {
        assert!(
            view.to_uppercase().contains(&want.to_uppercase()),
            "{want} in {view}"
        );
    }
}

#[test]
fn links_in_a_dark_stack_are_light_unless_colored() {
    // STY-10: the default dark blue can't be read on a dark card, so a dark
    // stack's links have lighter defaults; a color someone set stays, and
    // the property still tells the default OpenXTalk has.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let mut links = |script: &str| {
        interp.run_source(script, &mut host).unwrap();
        format!("{:?}", interp.view()).to_uppercase()
    };
    let light = links("set the stackAppearance of this stack to \"light\"");
    assert!(light.contains("#0000EE") && !light.contains("#7DB0FF"));
    let dark = links("set the stackAppearance of this stack to \"dark\"");
    for want in ["#7DB0FF", "#FF8A80", "#C9A6F5"] {
        assert!(dark.contains(want), "{want} in {dark}");
    }
    let own = links("set the linkColor of this stack to \"0,128,0\"\nput the linkColor");
    assert!(own.contains("#008000") && !own.contains("#7DB0FF"));
    assert_eq!(host.out, vec!["0,0,238"]);
}

#[test]
fn click_at_over_a_field_sets_the_click_functions() {
    // EVT-23: lines of textHeight (16 for textSize 12), characters 6
    // wide, inside margins of 4, as the engine lays text out elsewhere.
    let src = "create field \"F\"
set the rect of field \"F\" to 100,100,300,200
set the lockText of field \"F\" to true
put \"one two\" & return & \"three four\" & return & \"five\" into field \"F\"
on mouseUp
  put the clickLine && \"|\" && the clickText && \"|\" && the clickChar && \"|\" && the clickChunk
end mouseUp
-- line 2, three characters into \"three\": 4 + 3 * 6 = 22 across, 4 + 16 + 8 down
click at 122,128
-- line 1, the word two
click at 134,110
-- below the text: none of it
click at 150,190
create field \"L\"
set the rect of field \"L\" to 100,220,300,300
set the listBehavior of field \"L\" to true
set the lockText of field \"L\" to true
put \"a\" & return & \"b\" & return & \"c\" into field \"L\"
on selectionChanged
  put \"chose\" && the hilitedLine of the target
end selectionChanged
click at 120,260
put the clickLine";
    assert_eq!(
        run(src),
        vec![
            "line 2 of field 1 | three | r | char 9 to 13 of field 1",
            "line 1 of field 1 | two | t | char 5 to 7 of field 1",
            " |  |  | ",
            "chose 3",
            // past the end of its line: no character, but the word before
            "line 3 of field 2 | c |  | char 5 to 5 of field 2",
            "line 3 of field 2",
        ]
    );
}

#[test]
fn vfx_13_unlock_screen_with_an_effect_in_a_variable() {
    let after = |script: &str| {
        let mut interp = Interpreter::new();
        let mut host = Capture::default();
        let source = format!("create card \"Two\"\ngo first card\n{script}");
        interp.run_source(&source, &mut host).unwrap();
        transition_of(&interp).unwrap_or_default()
    };
    // VFX-13: `with` and a variable, without `visual effect`, as OXT-Beyond
    // 9.7.1 compiles it (2026-12-24).
    assert_eq!(
        after("put \"dissolve slowly\" into theEffect\nlock screen\nunlock screen with theEffect"),
        "dissolve slow"
    );
    assert_eq!(
        after("put \"barn door open\" into it\nlock screen\nunlock screen with it"),
        "barn door open"
    );
    // A word never used as a variable is still an error, as a typo.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    assert!(interp
        .run_source("lock screen\nunlock screen with dissolv", &mut host)
        .is_err());
    // In a HyperCard stack, a variable among the words is its value, as
    // HyperCard reads them; OXT doesn't compile `wipe whichWay`.
    let hc = "set the hcAddressing of this stack to true\nset the script of this stack to \"on t whichWay\" & return & \"lock screen\" & return & \"unlock screen with wipe whichWay\" & return & \"end t\"\nt \"left\"";
    assert_eq!(after(hc), "wipe left");
    let plain = hc.replace("to true", "to false");
    assert!(Interpreter::new()
        .run_source(&plain, &mut Capture::default())
        .is_err());
}

// MNU-41: a shortcut and the keys held with it are no part of an item's
// name: doMenu, menuPick, and the name of a menuItem use the label alone.
#[test]
fn mnu_41_shortcuts_are_no_part_of_an_items_name() {
    let script = r#"create menu "Edit"
put "Undo/Z,Redo/^@Z,Find/command shift F" into menu "Edit"
set the script of button "Edit" of group "Menubar" to "on menuPick p; put p; end menuPick"
doMenu "Redo"
doMenu "Find", "Edit"
put the name of menuItem 2 of menu "Edit"
put the commandChar of menuItem "Redo" of menu "Edit"
set the commandChar of menuItem "Redo" of menu "Edit" to "Y"
put line 2 of the text of button "Edit" of group "Menubar""#;
    assert_eq!(run(script), vec!["Redo", "Find", "Redo", "Z", "Redo/^@Y"]);
}

// MNU-42: OXT's named keys as shortcuts: alone they need no modifier, and
// the commandChar may be one.
#[test]
fn mnu_42_named_keys_as_shortcuts() {
    let script = r#"create menu "Go"
put "Help/F1,Back/^Left,Next" into menu "Go"
put the commandChar of menuItem "Help" of menu "Go"
set the commandChar of menuItem "Next" of menu "Go" to "pgdown"
set the commandChar of menuItem "Help" of menu "Go" to "H"
put the text of button "Go" of group "Menubar"
try
  set the commandChar of menuItem "Next" of menu "Go" to "Page"
catch e
  put e
end try"#;
    let out = run(script);
    assert_eq!(&out[..2], ["F1", "Help/H\nBack/^Left\nNext/PgDown"]);
    assert!(out[2].contains("a key's name"), "{out:?}");
}

/// WIN-45: a stack whose destroyStack is true leaves memory when it is
/// closed, once the handler that closed it has finished; one whose
/// destroyStack is false (the default) stays. destroyWindow is kept.
#[test]
fn win_45_destroy_stack_removes_a_closed_stack_from_memory() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let script = r#"
create stack "Keep"
create stack "Gone"
put the destroyStack of stack "Gone" && the destroyWindow of stack "Gone"
set the destroyStack of stack "Gone" to true
set the destroyWindow of stack "Gone" to true
put the destroyStack of stack "Gone" && the destroyWindow of stack "Gone"
close stack "Keep"
close stack "Gone"
-- Still there while this handler runs.
put there is a stack "Gone"
"#;
    interp.run_source(script, &mut host).unwrap();
    interp
        .run_source(
            "put there is a stack \"Gone\" && there is a stack \"Keep\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out,
        vec!["false false", "true true", "true", "false true"]
    );
}

/// WIN-45: a stack file goes only when none of its stacks is open: a
/// substack closed with its mainstack open stays, and goes with the
/// mainstack when that closes; a stack opened again before the handler
/// ends stays.
#[test]
fn win_45_a_stack_file_goes_when_all_its_stacks_are_closed() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let script = r#"
create stack "Main"
create stack "Sub"
set the mainStack of stack "Sub" to "Main"
set the destroyStack of stack "Sub" to true
go stack "Main"
go stack "Sub"
close stack "Sub"
"#;
    interp.run_source(script, &mut host).unwrap();
    interp
        .run_source("put there is a stack \"Sub\"", &mut host)
        .unwrap();
    interp
        .run_source("close stack \"Main\"", &mut host)
        .unwrap();
    interp
        .run_source(
            "put there is a stack \"Sub\" && there is a stack \"Main\"",
            &mut host,
        )
        .unwrap();
    let again = r#"
create stack "Back"
set the destroyStack of stack "Back" to true
close stack "Back"
go stack "Back"
"#;
    interp.run_source(again, &mut host).unwrap();
    interp
        .run_source("put there is a stack \"Back\"", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["true", "false false", "true"]);
}

/// WIN-45: closing the window with its close button, as the person does,
/// removes it too, after its closeStack handler.
#[test]
fn win_45_the_close_button_removes_a_destroy_stack() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let script = r#"
create stack "Doc"
set the destroyStack of stack "Doc" to true
set the script of stack "Doc" to "on closeStack; put closing; end closeStack"
"#;
    interp.run_source(script, &mut host).unwrap();
    interp.close_stack("stack \"Doc\"").unwrap();
    interp.run(&mut host).unwrap();
    interp
        .run_source("put there is a stack \"Doc\"", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["closing", "false"]);
}

/// WIN-50, WIN-51 (from OXT-Beyond's Dictionary, 2026-12-26): a fullscreen
/// stack is the screen's size, keeps its decorations, ignores a new rect,
/// and goes back to the rect it had.
#[test]
fn win_50_fullscreen_and_back() {
    let script = "set the rect of this stack to 100,100,500,400\n\
         put the fullscreen of this stack && \"[\" & the fullscreenMode of this stack & \"]\"\n\
         set the fullscreen of this stack to true\n\
         put the fullscreen of this stack && the rect of this stack && the decorations of this stack\n\
         set the width of this stack to 50\nset the loc of this stack to 9,9\nput the rect of this stack\n\
         set the fullscreenMode of this stack to \"LetterBox\"\n\
         put the fullscreenMode of this stack && the rect of this stack\n\
         set the fullscreenMode of this stack to \"showall\"\nput the fullscreenMode of this stack\n\
         set the fullscreenMode of this stack to empty\nput the rect of this stack\n\
         set the fullscreen of this stack to false\n\
         put the fullscreen of this stack && the rect of this stack\nput \"[\" & the customKeys of this stack & \"]\"";
    let mut host = OnScreen::default();
    Interpreter::new()
        .run_source(script, &mut host)
        .expect("script should run");
    assert_eq!(
        host.0 .0.out,
        [
            "false []",
            "true 0,0,1024,768 default",
            "0,0,1024,768",
            "letterbox 100,100,500,400",
            "showAll",
            "0,0,1024,768",
            "false 100,100,500,400",
            "[]"
        ]
    );
    // Where there is no screen, the size stays.
    let out = run("set the rect of this stack to 1,2,301,202\nset the fullscreen of this stack to true\nput the fullscreen of this stack && the rect of this stack");
    assert_eq!(out, ["true 1,2,301,202"]);
    let mut host = Capture::default();
    assert!(Interpreter::new()
        .run_source(
            "set the fullscreenMode of this stack to \"wide\"",
            &mut host
        )
        .is_err());
}

/// WIN-50: a stack saved while it is fullscreen opens in a window, with the
/// rect it had before.
#[test]
fn win_50_a_fullscreen_stack_saves_its_own_rect() {
    let mut host = OnScreen::default();
    let mut interp = Interpreter::new();
    interp
        .run_source(
            "create stack \"S\"\nset the defaultStack to \"S\"\nset the rect of stack \"S\" to 10,20,310,220\nset the fullscreen of stack \"S\" to true\nset the fullscreenMode of stack \"S\" to \"showAll\"\nset the fullscreenMode of stack \"S\" to empty",
            &mut host,
        )
        .expect("script should run");
    let mut host = Capture::default();
    interp
        .run_source("save stack \"S\" as \"s.xtstack.html\"", &mut host)
        .expect("the stack should save");
    let props = &host.files["s.xtstack.html"].props;
    let prop = |name: &str| {
        props
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.text().to_string())
    };
    assert_eq!(prop("rect").as_deref(), Some("10,20,310,220"));
    assert_eq!(prop("fullscreen"), None);
}

/// WIN-52: what the page asks for when no script handled Escape.
#[test]
fn win_52_escape_leaves_fullscreen() {
    let mut host = OnScreen::default();
    let mut interp = Interpreter::new();
    interp
        .run_source(
            "set the rect of this stack to 10,20,310,220\nset the script of this stack to \"on resizeStack w, h; put w & comma & h; end resizeStack\"\nset the fullscreen of this stack to true",
            &mut host,
        )
        .expect("script should run");
    interp.leave_fullscreen("stack id 1").unwrap();
    interp.run(&mut host).unwrap();
    interp
        .run_source(
            "put the fullscreen of this stack && the rect of this stack",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.0 .0.out,
        ["1024,768", "300,200", "false 10,20,310,220"]
    );
}

#[test]
fn scripts_can_list_and_read_a_pictures_pack() {
    // PIC-3.
    let mut interp = Interpreter::new();
    interp
        .add_pictures(include_str!("../../../../web/pictures/metacard.tsv"))
        .unwrap();
    let mut host = Capture::default();
    interp
        .run_source(
            "put line 1 to 2 of xtPackNumbers(\"icon\")\n\
             put the number of lines of xtPackNumbers(\"cursor\")\n\
             put byte 2 to 4 of xtPackPicture(\"icon\", 302)\n\
             put xtPackPicture(\"icon\", 7) is empty",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["301\n302", "18", "PNG", "true"]);
}

#[test]
fn an_images_id_can_be_set_to_one_that_is_free() {
    // IMG-24.
    let out = run("create image \"A\"\n\
         create button \"B\"\n\
         put the long id of image \"A\" into was\n\
         set the id of image \"A\" to 231001\n\
         put the id of image \"A\" && the short name of image id 231001 && there is a was\n\
         create image \"C\"\n\
         put the id of image \"C\"\n\
         try\n set the id of image \"C\" to 4\ncatch e\n put e\nend try\n\
         set the id of image \"C\" to 0\n\
         set the id of image \"C\" to -5\n\
         put the id of image \"C\"\n\
         try\n set the id of button \"B\" to 900\ncatch e\n put e\nend try");
    assert_eq!(
        out,
        [
            "231001 A false",
            "231002",
            "Another object of this stack has the id 4",
            // As OXT-Beyond ignores both (IMG-25).
            "231002",
            "The id of an object can't be changed",
        ]
    );
}

#[test]
fn img_25_an_image_from_hypercard_can_be_numbered_below_0() {
    let source = r##"set the HCAddressing of this stack to true
create image "Sound"
set the svgXML of image "Sound" to "<svg><path/></svg>"
set the id of image "Sound" to -16491
put the id of image "Sound" && the short name of image id -16491 && there is an image id -16491
put the short name of image id -16491 of this card && the width of image id -16491
put the long id of image "Sound" into tRef
put the short name of tRef && there is a tRef
create button "B"
put the id of button "B"
set the icon of button "B" to -16491
put there is an image id -7 && there is an image id (0 - 16491)"##;
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source(source, &mut host).unwrap();
    assert_eq!(
        host.out,
        [
            "-16491 Sound true",
            "Sound 100",
            "Sound true",
            "4",
            "false true"
        ]
    );
    let view = interp.view().unwrap();
    let text = crate::json::to_json(&view, crate::json::Layout::Minified, None);
    assert!(text.contains("\"icon\":\"data:image/svg+xml"), "{text}");
    // And the stack opens again with it, but not with another's so.
    let mut tree = interp.export_stack("stack id 1").unwrap();
    Interpreter::new().import_stack(&tree).unwrap();
    tree.children[0].children[1].id = -3;
    assert!(Interpreter::new().import_stack(&tree).is_err());
}

#[test]
fn a_picture_becomes_a_buttons_icon_and_is_kept_in_its_files_resources() {
    // IDE-30, and SUB-4: each file has a "Resources" of its own. The
    // picture keeps its number; one from 1 to 1000 or in use gets another.
    let out = run("create stack \"One\"\n\
         create button \"B\"\n\
         create stack \"Two\"\n\
         create button \"B\"\n\
         create stack \"Lib\"\n\
         create image \"P\"\n\
         set the svgXML of image \"P\" to \"<svg xmlns='http://www.w3.org/2000/svg' width='20' height='30'><path d='M0 0L9 9'/></svg>\"\n\
         set the id of image \"P\" to 231001\n\
         create image \"Q\"\n\
         put the long id of image \"P\" into p\n\
         put the long id of image \"Q\" into q\n\
         repeat for each item s in \"One,Two,Two\"\n\
         xtPictureAsIcon p, the long id of button \"B\" of stack s\n\
         put the result && the number of images of card 1 of stack \"Resources\" of stack s\n\
         end repeat\n\
         xtPictureAsIcon q, the long id of button \"B\" of stack \"Two\", 500\n\
         put the result && the icon of button \"B\" of stack \"Two\"\n\
         put the substacks of stack \"One\" && the substacks of stack \"Two\"\n\
         put the short name of this stack && (\"Resources\" is among the lines of the openStacks)\n\
         put there is a stack \"Resources\" of stack \"Lib\"\n\
         set the cantModify of stack \"One\" to true\n\
         xtPictureAsIcon q, the long id of button \"B\" of stack \"One\"\n\
         put (the result is empty) && the icon of button \"B\" of stack \"One\"");
    assert_eq!(
        out,
        [
            "231001 1",
            "231001 1",
            "231001 1",
            "200001 200001",
            "Resources Resources",
            "Lib false",
            "false",
            "true 231001",
        ]
    );
}

#[test]
fn an_icon_is_looked_for_in_its_own_file_before_other_stacks() {
    // ICN-3: here "Other" is older, and has an image of the same number.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let svg = |w: u32| format!("<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='9'/>");
    let script = format!(
        "create stack \"Other\"\ncreate image \"I\"\nset the svgXML of image \"I\" to \"{}\"\nset the id of image \"I\" to 5000\n\
         create stack \"Main\"\ncreate stack \"Sub\"\nset the mainStack of stack \"Sub\" to \"Main\"\ncreate image \"I\"\nset the svgXML of image \"I\" to \"{}\"\nset the id of image \"I\" to 5000\n\
         go stack \"Main\"\ncreate button \"B\"\nset the icon of button \"B\" to 5000",
        svg(11),
        svg(22)
    );
    interp.run_source(&script, &mut host).unwrap();
    let view = interp.view().unwrap();
    let text = crate::json::to_json(&view, crate::json::Layout::Minified, None);
    let from = text.find("\"icon\":\"data:").expect("an icon") + 8;
    let url = &text[from..from + text[from..].find('"').unwrap()];
    let data = crate::base64::decode(url.split("base64,").nth(1).unwrap()).unwrap();
    let shown = String::from_utf8(data).unwrap();
    assert!(shown.contains("22"), "{shown}");
}

/// A pack line for HCI tests.
#[cfg(test)]
const HYPERCARD_PACK: &str = "hypercard\t1011\tHome\t<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"32\" height=\"32\" viewBox=\"0 0 32 32\"><path d=\"M0 0h9v9z\"/></svg>
hypercard\t21574\t\t<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"32\" height=\"32\" viewBox=\"0 0 32 32\"><path d=\"M0 0h1v1z\"/></svg>
hypercard\t8538\tMagnify\t<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"32\" height=\"32\" viewBox=\"0 0 32 32\"><path d=\"M0 0h2v2z\"/></svg>
hypercard\t2002\tBill\t<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"32\" height=\"32\" viewBox=\"0 0 32 32\"><path d=\"M0 0h3v3z\"/></svg>";

#[test]
fn ide_30_an_icon_numbered_below_0_is_renumbered_only_outside_hypercard_stacks() {
    // IMG-25: an ordinary stack can't hold the number, so there it loses
    // its sign.
    let out = run("create stack \"Jam\"\n\
         set the HCAddressing of stack \"Jam\" to true\n\
         create button \"B\"\n\
         create image \"P\"\n\
         set the svgXML of image \"P\" to \"<svg xmlns='http://www.w3.org/2000/svg' width='9' height='9'/>\"\n\
         set the id of image \"P\" to -3970\n\
         put the long id of image \"P\" into p\n\
         create stack \"New\"\n\
         create button \"B\"\n\
         create stack \"Old\"\n\
         set the HCAddressing of stack \"Old\" to true\n\
         create button \"B\"\n\
         repeat for each item s in \"New,Old\"\n\
         xtPictureAsIcon p, the long id of button \"B\" of stack s\n\
         put the icon of button \"B\" of stack s && the id of image 1 of card 1 of stack \"Resources\" of stack s\n\
         end repeat");
    assert_eq!(out, ["3970 3970", "-3970 -3970"]);
}

#[test]
fn cur_5_hypercards_cursor_numbers_are_not_its_icons() {
    let cursor = |hypercard: bool| {
        let mut interp = Interpreter::new();
        let script = format!(
            "set the HCAddressing of this stack to {hypercard}\n\
             create image \"Alert\"\n\
             set the svgXML of image \"Alert\" to \"<svg xmlns='http://www.w3.org/2000/svg' width='9' height='9'/>\"\n\
             set the id of image \"Alert\" to 4\n\
             put the id of image \"Alert\"\n\
             lock cursor\n\
             set the cursor to 4"
        );
        let mut host = Capture::default();
        interp.run_source(&script, &mut host).unwrap();
        assert_eq!(host.out, ["4"]);
        let view = interp.view().unwrap();
        crate::json::to_json(&view, crate::json::Layout::Minified, None)
    };
    assert!(cursor(true).contains("\"cursor\":\"watch\""));
    assert!(!cursor(false).contains("\"cursor\":\"watch\""));
}

#[test]
fn hci_4_the_systems_alert_icons_are_metacards_pictures() {
    let metacard = include_str!("../../../../web/pictures/metacard.tsv");
    let of = |number: &str| {
        let line = metacard.lines().find(|l| l.starts_with(number)).unwrap();
        line.split('\t').nth(3).unwrap()
    };
    let (note, caution) = (of("icon\t997\t"), of("icon\t995\t"));
    // The pictures a view has, in a stack from HyperCard or not, with more
    // lines of script first.
    let view = |hypercard: bool, more: &str| {
        let mut interp = Interpreter::new();
        interp.add_pictures(metacard).unwrap();
        let script = format!(
            "set the HCAddressing of this stack to {hypercard}\n{more}\n\
             create button \"A\"\nset the icon of it to 1\n\
             create button \"B\"\nset the icon of it to 2\n\
             put the icon of button \"A\" && there is an image id 1"
        );
        let mut host = Capture::default();
        interp.run_source(&script, &mut host).unwrap();
        // Scripts see the number they know, and there is no image.
        assert_eq!(host.out, ["1 false"]);
        let view = interp.view().unwrap();
        crate::json::to_json(&view, crate::json::Layout::Minified, None)
    };
    let shown = view(true, "");
    assert!(shown.contains(note) && shown.contains(caution));
    let shown = view(false, "");
    assert!(!shown.contains(note) && !shown.contains(caution));

    let node = |kind: &str, id: i64, props: &[(&str, &str)], children| crate::PartNode {
        kind: kind.to_string(),
        id,
        props: props
            .iter()
            .map(|(k, v)| (k.to_string(), Value::from(*v)))
            .collect(),
        children,
        ..crate::PartNode::default()
    };
    // They aren't missing, and an icon of the stack's own wins.
    let buttons = vec![
        node("button", 3, &[("icon", "1")], vec![]),
        node("button", 4, &[("icon", "777")], vec![]),
    ];
    let svg = "<svg xmlns='http://www.w3.org/2000/svg' width='9' height='9'/>";
    let mine = node("image", 1, &[("svgxml", svg)], vec![]);
    let icons = node("card", 5, &[], vec![mine]);
    let icons = node("stack", 2, &[("name", "Icons")], vec![icons]);
    let card = node("card", 2, &[], buttons);
    let mut tree = node("stack", 1, &[("hcaddressing", "true")], vec![card]);
    let missing = crate::pictures::missing_icons_note(&tree).unwrap();
    assert!(missing.ends_with(": 777"), "{missing}");
    tree.children.push(icons);
    let mut interp = Interpreter::new();
    interp.add_pictures(metacard).unwrap();
    let stack = interp.import_stack(&tree).unwrap();
    let go = format!("go {stack}");
    interp.run_source(&go, &mut Capture::default()).unwrap();
    let view = interp.view().unwrap();
    let shown = crate::json::to_json(&view, crate::json::Layout::Minified, None);
    assert!(shown.contains("data:image/svg+xml") && !shown.contains(note));
}

#[test]
fn hci_2_a_hypercard_stack_gets_the_built_in_icons_it_uses() {
    let node = |kind: &str, id: i64, props: &[(&str, &str)]| crate::PartNode {
        kind: kind.to_string(),
        id,
        props: props
            .iter()
            .map(|(k, v)| (k.to_string(), Value::from(*v)))
            .collect(),
        ..crate::PartNode::default()
    };
    let mut tree = node("stack", 0, &[("hcaddressing", "true"), ("name", "Old")]);
    tree.imported = true;
    // One frame by number, one icon by name, and one the pack hasn't.
    tree.script = "on idle\n  set icon of btn 1 to 21574\n  set the icon of btn 2 to \"magnify\"\n  put 2002 into x\nend idle".to_string();
    let mut card = node("card", 5, &[]);
    card.children = vec![
        node("button", 6, &[("icon", "1011")]),
        node("button", 7, &[("icon", "777")]),
        node("button", 8, &[("icon", "2002")]),
    ];
    // The stack's own icon 2002 stays.
    let mut own = node("stack", 1, &[("name", "Icons")]);
    let mut shown = node("card", 2003, &[]);
    shown.children = vec![node("image", 2002, &[("name", "Mine")])];
    own.children = vec![shown];
    tree.children = vec![card, own];
    tree.notes = vec![crate::pictures::missing_icons_note(&tree).unwrap()];
    assert!(tree.notes[0].ends_with(": 777, 1011"), "{}", tree.notes[0]);

    let mut interp = Interpreter::new();
    interp.add_pictures(HYPERCARD_PACK).unwrap();
    let stack = interp.import_stack(&tree).unwrap();
    let mut host = Capture::default();
    interp
        .run_source(
            &format!(
                "put the long id of {stack} into tOld\n\
                 repeat with i = 1 to the number of images of card 1 of stack \"Resources\" of tOld\n\
                 put the short id of image i of card 1 of stack \"Resources\" of tOld && the rect of image i of card 1 of stack \"Resources\" of tOld\n\
                 end repeat\n\
                 put the short name of image id 1011 of stack \"Resources\" of tOld\n\
                 put the svgXML of image id 1011 of stack \"Resources\" of tOld contains \"h9v9\"\n\
                 put xtPackName(\"hypercard\", 8538) && the number of lines of xtPackNumbers(\"hypercard\")\n\
                 go {stack}"
            ),
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out,
        [
            "1011 8,8,40,40",
            "8538 56,8,88,40",
            "21574 104,8,136,40",
            "Home",
            "true",
            "Magnify 4"
        ]
    );
    let view = interp.view().unwrap();
    let text = crate::json::to_json(&view, crate::json::Layout::Minified, None);
    assert!(text.contains("\"icon\":\"data:image/svg+xml"), "{text}");

    // What is still missing is said; a stack not from HyperCard gets none.
    let pack = |p: &mut crate::pictures::Pictures| p.add(HYPERCARD_PACK).unwrap();
    let mut pictures = crate::pictures::Pictures::default();
    pack(&mut pictures);
    let (mut filled, mut notes) = (tree.clone(), tree.notes.clone());
    pictures.add_hypercard_icons(&mut filled, &mut notes);
    assert_eq!(notes.len(), 1);
    assert!(notes[0].ends_with(": 777"), "{}", notes[0]);
    let mut other = tree.clone();
    other.props.remove(0);
    let before = other.clone();
    pictures.add_hypercard_icons(&mut other, &mut notes);
    assert_eq!(other, before);
}

#[test]
fn hci_1_the_icons_that_come_with_librextalk_are_drawings_of_their_own() {
    let pack = include_str!("../../../../web/pictures/hypercard.tsv");
    let mut pictures = crate::pictures::Pictures::default();
    pictures.add(pack).unwrap();
    let kind = crate::pictures::PictureKind::HyperCard;
    assert!(pictures.numbers(kind).len() >= 181);
    // No picture inside a file, which could be one of HyperCard's.
    for line in pack.lines().filter(|l| !l.starts_with('#')) {
        let file = line.split('\t').nth(3).unwrap();
        assert!(
            !file.contains("<image") && !file.contains("data:"),
            "{}",
            &line[..40]
        );
    }
}

// CUR-4: a script that fails lets go of the cursor and the locks too.
#[test]
fn a_failed_script_leaves_no_busy_cursor() {
    for (lock, kept) in [("", false), ("lock cursor\n", true)] {
        let mut interp = Interpreter::new();
        let mut host = Capture::default();
        let source = format!("{lock}set the cursor to watch\nlock screen\nnoSuchCommand");
        assert!(interp.run_source(&source, &mut host).is_err());
        let view = interp.view().unwrap();
        let view = crate::json::to_json(&view, crate::json::Layout::Minified, None);
        assert_eq!(view.contains("\"cursor\":\"watch\""), kept, "{view}");
        interp.run_source("put the lockScreen", &mut host).unwrap();
        assert_eq!(host.out.last().map(String::as_str), Some("false"));
    }
}

#[test]
fn a_cursor_that_is_not_there_is_warned_about_once() {
    // CUR-7: a number may be an image of a stack not open yet.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "repeat 3\n  set cursor to fancy\nend repeat\nset cursor to busy\nset cursor to 4000\nset cursor to IBEAM",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.warnings.len(), 1, "{:?}", host.warnings);
    assert!(format!("{:?}", host.warnings[0]).contains("no cursor"));
}

#[test]
fn an_image_says_its_pictures_own_size() {
    // MSR-3: however large it is shown, as in OpenXTalk.
    // The start of a PNG, and of a JPEG with a part before its frame header.
    let png = "89504E470D0A1A0A0000000D494844520000001400000010";
    let jpeg = "FFD8FFE000044A46FFC0000B08000700090101110000";
    let size = "put the formattedWidth of image \"Pin\" && the formattedHeight of image \"Pin\"";
    let out = run(&format!(
        "create image \"Pin\"\nset the rect of image \"Pin\" to 0,0,60,40\nput binaryEncode(\"H*\", \"{png}\") into tPng\nset the text of image \"Pin\" to tPng\n{size}\nset the svgXML of image \"Pin\" to \"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 18'><path d='M0 0H24V18z'/></svg>\"\n{size}\nput binaryEncode(\"H*\", \"{jpeg}\") into tJpeg\nset the text of image \"Pin\" to tJpeg\n{size}"
    ));
    assert_eq!(out, ["20 16", "24 18", "9 7"]);
}

#[test]
fn a_hot_spot_is_picked_on_a_large_picture() {
    // CUR-8: 12 pixels wide each here; outside, the nearest.
    let out = run("create image \"Pin\"\nset the rect of image \"Pin\" to 0,0,20,16\nxtEditHotSpot the long id of image \"Pin\"\nput the defaultStack\nput the rect of image \"Shown\" of stack \"Hot Spot\"\nxtHotSpotPick \"117,57\"\nput the hotSpot of image \"Pin\"\nput the text of field \"About\" of stack \"Hot Spot\"\nxtHotSpotPick \"900,0\"\nput the hotSpot of image \"Pin\"\nput xtObjectMenuItems() contains \"Set Hot Spot\"");
    assert_eq!(
        out,
        [
            "stack \"Untitled\"",
            "16,16,256,208",
            "9,4",
            "Click where it points: 9,4",
            "20,1",
            "true"
        ]
    );
}
