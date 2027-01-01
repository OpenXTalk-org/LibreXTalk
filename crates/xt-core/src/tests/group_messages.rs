//! EVT-29: groups hear of their card opening and closing. KEY-16: the arrow
//! keys.

use super::*;

/// Each group says what it hears; `passes` for those that pass it on.
const SAYS: &str = r#"function saying pPass
  repeat for each item m in "preOpenControl,openControl,closeControl"
    put "on" && m & return & "put the short name of me &&" && quote & m & quote & return after t
    if pPass then put "pass" && m & return after t
    put "end" && m & return after t
  end repeat
  return t
end saying
"#;

#[test]
fn evt_29_groups_hear_their_card_open_and_close() {
    let script = format!(
        r#"{SAYS}
lock messages
create card "Two"
go card 1
create group "Back"
set the backgroundBehavior of group "Back" to true
set the script of background "Back" to saying(false)
create group "A"
set the script of group "A" to saying(false)
create group "InA" in group "A"
set the script of group "InA" to saying(false)
create group "B"
create group "InB" in group "B"
set the script of group "InB" to saying(true)
set the script of card 1 to "on openCard" & return & "put" && quote & "openCard" & quote & return & "end openCard" & return & "on closeCard" & return & "put" && quote & "closeCard" & quote & return & "end closeCard"
unlock messages
go card 2
put "--"
go card 1
close this stack"#
    );
    assert_eq!(
        run(&script),
        [
            // Front to back; A handles it, so the group in it doesn't hear.
            // InB passes it on, and a background is on its path.
            "InB closeControl",
            "Back closeControl",
            "A closeControl",
            "closeCard",
            "Back closeControl",
            "--",
            "Back preOpenControl",
            "InB preOpenControl",
            "Back preOpenControl",
            "A preOpenControl",
            "Back openControl",
            "openCard",
            "InB openControl",
            "Back openControl",
            "A openControl",
            "InB closeControl",
            "Back closeControl",
            "A closeControl",
            "closeCard",
            "Back closeControl",
        ]
    );
}

#[test]
fn evt_29_a_card_script_hears_it_for_each_group() {
    let out = run(r#"create card "Two"
go card 1
create group "A"
create group "InA" in group "A"
set the script of card 1 to "on openControl" & return & "put the short name of the target" & return & "end openControl"
go card 2
go card 1"#);
    assert_eq!(out, ["A"]);
}

#[test]
fn key_16_the_navigation_arrows() {
    let out = run(r#"create card "Two"
go card 1
put the navigationArrows
send "arrowKey right" to this card
put the number of this card
set the navigationArrows to false
send "arrowKey right" to this card
put the number of this card && the navigationArrows
try
  set the navigationArrows to "maybe"
catch e
  put e
end try"#);
    assert_eq!(
        out,
        [
            "true",
            "2",
            "2 false",
            "The navigationarrows is true or false, not \"maybe\""
        ]
    );
}
