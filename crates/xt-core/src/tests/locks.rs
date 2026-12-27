//! Tests of the locks (LCK-4 to LCK-9) and the history of cards (HIS-1 to
//! HIS-5).

use super::*;

/// Four cards named A to D, at card A, with nothing visited but them.
const CARDS: &str = r#"
set the name of this card to "A"
lock recent
create card "B"
create card "C"
create card "D"
go card "A"
unlock recent
"#;

fn on_cards(script: &str) -> Vec<String> {
    run(&format!("{CARDS}{script}"))
}

#[test]
fn his_2_go_back_and_forth_move_among_the_cards_visited() {
    let script = r#"
go card "B"
go card "C"
go card "D"
go back
put the short name of this card
go back 2 cards
put the short name of this card
go forth
put the short name of this card
go forward 2
put the short name of this card
put 3 into tSteps
go back tSteps
put the short name of this card
go backward
put the short name of this card
go forth
put the short name of this card
go forth 9
put the short name of this card
"#;
    // Past either end it goes on at the other.
    assert_eq!(
        on_cards(script),
        vec!["C", "A", "B", "D", "A", "D", "A", "B"]
    );
}

#[test]
fn his_2_a_new_card_goes_in_after_the_one_gone_back_to() {
    // Observed in OXT-Beyond 9.7.1, 2026-12-25: the cards ahead stay.
    let script = r#"
go card "B"
go card "C"
go card "D"
go back 2
put the short name of recent card
go card "A"
put replaceText(the recentNames, return, " ")
go forth
put the short name of this card
go back
put the short name of this card
"#;
    assert_eq!(on_cards(script), vec!["A", "A B A D C", "C", "A"]);
}

#[test]
fn his_2_go_back_sends_the_messages_of_go() {
    let script = r#"
go card "B"
set the script of this stack to "on openCard; put the short name of this card; end openCard"
go back
go forth
"#;
    assert_eq!(on_cards(script), vec!["A", "B"]);
}

#[test]
fn his_2_deleted_cards_are_passed_over_and_nowhere_to_go_is_no_error() {
    let script = r#"
go back
go forth
go card "B"
go card "C"
go card "D"
delete card "C"
go back
put the short name of this card
"#;
    assert_eq!(on_cards(script), vec!["B"]);
    assert_eq!(run("go back 3\nput the number of this card"), vec!["1"]);
}

#[test]
fn his_3_start_finish_and_recent() {
    let script = r#"
go card "B"
go card "C"
go start card
put the short name of this card
go finish
put the short name of this card
go card "D"
go recent
put the short name of this card
go recent card
put the short name of this card
"#;
    // `go recent` is `go back`: twice goes two cards back.
    assert_eq!(on_cards(script), vec!["A", "C", "C", "B"]);
}

#[test]
fn his_4_the_recent_cards_and_names_begin_with_this_card() {
    let script = r#"
put the recentNames
go card "B"
go card "C"
go card "B"
put the recentNames
put line 2 of the recentCards is the long id of card "C"
put the recentNames is the backlist
go back 2
put the recentNames
create stack "Other"
set the name of this card to "O"
go stack "Untitled"
go stack "Other"
put the recentNames of stack "Other"
"#;
    assert_eq!(
        on_cards(script),
        vec!["A", "B\nC\nB\nA", "true", "true", "B\nA\nB\nC", "O\nO"]
    );
}

#[test]
fn his_5_the_history_is_bounded() {
    let script = r#"
repeat 80 times
  go card "B"
  go card "C"
end repeat
put the number of lines of the recentCards
go back 500
put the short name of this card
"#;
    assert_eq!(on_cards(script), vec!["32", "C"]);
}

#[test]
fn his_2_words_stay_free_for_scripts() {
    let script = r#"
put 2 into back
put 3 into forth
put back + forth
on back
  put "my back"
end back
back
"#;
    assert_eq!(run(script), vec!["5", "my back"]);
}

#[test]
fn lck_6_locked_recent_keeps_cards_out_of_the_history() {
    let script = r#"
go card "B"
lock recent
go card "C"
put the short name of recent card
go card "D"
unlock recent
put the recentNames
go back
put the short name of this card
set the lockRecent to true
go card "C"
set the lockRecent to false
go card "D"
put the short name of recent card
put the recentNames
"#;
    assert_eq!(on_cards(script), vec!["A", "B\nA", "A", "A", "D\nA\nB"]);
}

#[test]
fn lck_6_opening_a_palette_unlocks_recent() {
    let script = r#"
create stack "P"
close stack "P"
go stack "Untitled"
lock recent
palette stack "P"
put the lockRecent
"#;
    assert_eq!(run(script), vec!["false"]);
}

#[test]
fn lck_4_locks_end_with_the_last_handler_even_with_messages_to_come() {
    let script = r#"
set the script of this stack to "on later; put the lockMoves && the lockRecent && the lockMenus && the lockErrorDialogs && the lockMessages && the lockScreen && the lockColorMap; end later"
send "later" to this stack in 5 ticks
lock moves
lock recent
lock menus
lock error dialogs
lock messages
lock screen
lock colorMap
"#;
    assert_eq!(
        run(script),
        vec!["false false false false false false true"]
    );
}

const TWO_BUTTONS: &str = r#"
create button "X"
set the loc of button "X" to 50,50
create button "Y"
set the loc of button "Y" to 50,100
set the script of this stack to "on moveStopped; put the short name of the target && the loc of the target; end moveStopped"
"#;

#[test]
fn lck_5_locked_moves_start_together_when_unlocked() {
    let script = r#"
lock moves
move button "X" to 250,50 in 20 ticks
move button "Y" relative 100,0 in 20 ticks without waiting
wait 10 ticks with messages
put the loc of button "X" && the loc of button "Y"
unlock moves
put the number of lines of the movingControls
wait 40 ticks with messages
"#;
    let mut said = run(&format!("{TWO_BUTTONS}{script}"));
    // Each looks at the clock by itself, so when the time is up between the
    // two, the second one stops a step before the first.
    said[2..].sort();
    assert_eq!(said, vec!["50,50 50,100", "2", "X 250,50", "Y 150,100"]);
}

#[test]
fn lck_5_held_moves_start_when_the_handlers_end_and_can_be_stopped() {
    let script = r#"
set the lockMoves to true
move button "X" to 250,50 in 20 ticks
move button "X" to 80,50 in 20 ticks
move button "Y" to 150,100 in 20 ticks
stop moving button "Y"
"#;
    assert_eq!(run(&format!("{TWO_BUTTONS}{script}")), vec!["X 80,50"]);
}

#[test]
fn lck_7_locked_menus_keep_the_menu_bar_drawn_as_it_was() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let labels = |interp: &Interpreter| -> String {
        let view = interp.view().unwrap();
        crate::json::to_json(
            view.as_array().unwrap().get("windows").unwrap(),
            crate::json::Layout::Minified,
            None,
        )
    };
    let setup = r#"
create group "Bar"
create button "Files" in group "Bar"
set the menubar of this stack to "Bar"
"#;
    interp.run_source(setup, &mut host).unwrap();
    // A script that waits with menus locked, as when a page draws.
    interp
        .load("lock menus\nset the name of button 1 of group \"Bar\" to \"Changed\"\nwait 1 second\nunlock menus\nwait 1 second\nlock menus\nset the name of button 1 of group \"Bar\" to \"Again\"")
        .unwrap();
    assert!(matches!(interp.run(&mut host), Ok(Status::Sleeping(_))));
    assert!(labels(&interp).contains("Files"));
    assert!(!labels(&interp).contains("Changed"));
    assert!(matches!(interp.run(&mut host), Ok(Status::Sleeping(_))));
    assert!(labels(&interp).contains("Changed"));
    // And it ends with the script.
    assert!(matches!(interp.run(&mut host), Ok(Status::Finished)));
    assert!(labels(&interp).contains("Again"));
}

const ERRORS: &str = r#"
create button "Bad"
set the script of button "Bad" to "on fail" & return & "get 1" & return & "add 1 to card 99" & return & "end fail" & return & "on toss; throw quote & 7 & quote; end toss"
"#;

#[test]
fn lck_8_an_error_goes_to_the_object_that_locked_error_dialogs() {
    let script = r#"
create button "Boss"
set the script of button "Boss" to "on begin" & return & "lock error dialogs" & return & "send fail to button" && quote & "Bad" & quote & return & "put 1" & return & "end begin" & return & "on errorDialog pError" & return & "put the short name of me && item 1 to 2 of pError && the lockErrorDialogs" & return & "end errorDialog"
send "begin" to button "Boss"
put "not reached"
"#;
    assert_eq!(run(&format!("{ERRORS}{script}")), vec!["Boss 0,3 false"]);
}

#[test]
fn lck_8_unlocked_it_goes_to_the_object_with_the_error() {
    let script = r#"
set the script of this card to "on errorDialog pError; put pError && the short name of the target; end errorDialog"
send "toss" to button "Bad"
"#;
    assert_eq!(run(&format!("{ERRORS}{script}")), vec!["\"7\" Bad"]);
}

#[test]
fn lck_8_an_error_nothing_handles_still_reaches_the_host() {
    let err = run_err(&format!(
        "{ERRORS}lock error dialogs\nsend \"fail\" to button \"Bad\""
    ));
    assert!(!err.message.is_empty());
    // Nor does an error in the errorDialog handler start another.
    let err = run_err(&format!(
        "{ERRORS}set the script of this card to \"on errorDialog; throw 5; end errorDialog\"\nsend \"fail\" to button \"Bad\""
    ));
    assert_eq!(err.message, "5");
    // Caught errors send nothing.
    let caught = "set the script of this card to \"on errorDialog; put 1; end errorDialog\"\ntry\nsend \"toss\" to button \"Bad\"\ncatch e\nput \"caught\"\nend try";
    assert_eq!(run(&format!("{ERRORS}{caught}")), vec!["caught"]);
}

#[test]
fn lck_9_the_lock_color_map_is_only_remembered() {
    assert_eq!(
        run("put the lockColorMap\nlock colorMap\nput the lockColorMap\nunlock colorMap\nput the lockColorMap"),
        vec!["false", "true", "false"]
    );
}
