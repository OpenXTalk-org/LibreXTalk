//! The debugger's half in the engine (DBG-2 to DBG-12).

use super::*;
use crate::{DebugScope, DebugStep};

/// An engine with debugging on and a button "B" whose script this is. The
/// debugger's own stack is "Debugger", with a button "Go".
fn debugging(script: &str) -> (Interpreter, Capture) {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create button \"B\"\ncreate stack \"Debugger\"\ncreate button \"Go\"\ngo stack 1",
            &mut host,
        )
        .unwrap();
    interp.set_variable("tscript", script).unwrap();
    interp
        .run_source("set the script of button \"B\" to tScript", &mut host)
        .unwrap();
    interp.set_debugging(true);
    interp.set_debugger_stacks(&["Debugger"]);
    (interp, host)
}

const B: &str = "button \"B\" of stack 1";

fn go(interp: &mut Interpreter, host: &mut Capture, step: DebugStep) -> Status {
    interp.debug_go(step).unwrap();
    interp.run(host).unwrap()
}

/// The line the script is paused at, and in which handler.
fn at(interp: &Interpreter) -> String {
    let places = interp.debug_places();
    let last = places.last().unwrap();
    format!("{} {}", last.handler, last.line)
}

/// Step until the script ends, and give the places it stopped at.
fn walk(interp: &mut Interpreter, host: &mut Capture, step: DebugStep) -> Vec<String> {
    let mut places = Vec::new();
    while interp.is_paused() {
        places.push(at(interp));
        assert!(places.len() < 100, "{places:?}");
        go(interp, host, step);
    }
    places
}

#[test]
fn breakpoint_pauses_only_while_debugging() {
    // DBG-2, DBG-3
    assert_eq!(run("put 1\nbreakpoint\nput 2"), ["1", "2"]);
    let (mut interp, mut host) =
        debugging("on mouseUp\nput 1\nif true then breakpoint\nput 2\nend mouseUp");
    interp.send_event(B, "mouseUp").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    assert_eq!(
        (at(&interp).as_str(), host.out.as_slice()),
        ("mouseUp 3", &["1".to_string()][..])
    );
    // It says so again until told to go on.
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    assert_eq!(
        go(&mut interp, &mut host, DebugStep::Continue),
        Status::Finished
    );
    assert_eq!(host.out, ["1", "2"]);
    assert!(interp.debug_go(DebugStep::Continue).is_err());
    // Turned off while a script is paused, it lets the script go on.
    interp.send_event(B, "mouseUp").unwrap();
    interp.run(&mut host).unwrap();
    interp.set_debugging(false);
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.out, ["1", "2", "1", "2"]);
}

#[test]
fn a_line_with_a_breakpoint_pauses_before_it_runs() {
    // DBG-3, DBG-10: each time round a loop, also one of a single line.
    let (mut interp, mut host) = debugging(
        "on mouseUp\nrepeat with i = 1 to 3\nput i\nend repeat\n\n-- a comment\nput \"end\"\nend mouseUp",
    );
    interp.set_breakpoints(B, &[3, 5]).unwrap();
    interp.send_event(B, "mouseUp").unwrap();
    interp.run(&mut host).unwrap();
    assert!(host.out.is_empty());
    let places = walk(&mut interp, &mut host, DebugStep::Continue);
    // The one on the empty line 5 stops at line 7, the next that runs.
    assert_eq!(places, ["mouseUp 3", "mouseUp 3", "mouseUp 3", "mouseUp 7"]);
    assert_eq!(host.out, ["1", "2", "3", "end"]);
    interp.set_breakpoints(B, &[]).unwrap();
    interp.send_event(B, "mouseUp").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
}

const CALLS: &str = "on mouseUp
breakpoint
put twice(2) into x
if x is 5 then
put \"no\"
end if
count 2
end mouseUp
function twice n
return n * 2
end twice
on count n
if n > 0 then count n - 1
put n
end count";

#[test]
fn stepping_goes_line_by_line() {
    // DBG-7, DBG-8
    let walked = |step| {
        let (mut interp, mut host) = debugging(CALLS);
        interp.send_event(B, "mouseUp").unwrap();
        interp.run(&mut host).unwrap();
        let places = walk(&mut interp, &mut host, step);
        assert_eq!(host.out, ["0", "1", "2"]);
        places.join(", ")
    };
    // Line 5 isn't run, so no step stops there, nor at the handler's end.
    assert_eq!(
        walked(DebugStep::Over),
        "mouseUp 2, mouseUp 3, mouseUp 4, mouseUp 7"
    );
    assert_eq!(
        walked(DebugStep::Into),
        "mouseUp 2, mouseUp 3, twice 10, mouseUp 4, mouseUp 7, count 13, count 13, count 13, count 14, count 14, count 14"
    );
    // Over, in a handler that calls itself, stays in the one it began in.
    let (mut interp, mut host) = debugging(CALLS);
    interp.set_breakpoints(B, &[13]).unwrap();
    interp.send_event(B, "mouseUp").unwrap();
    interp.run(&mut host).unwrap();
    go(&mut interp, &mut host, DebugStep::Continue);
    assert_eq!(
        (at(&interp).as_str(), interp.debug_places().len()),
        ("count 13", 2)
    );
    interp.set_breakpoints(B, &[]).unwrap();
    go(&mut interp, &mut host, DebugStep::Over);
    assert_eq!(
        (at(&interp).as_str(), interp.debug_places().len()),
        ("count 14", 2)
    );
    // Out of a function: the caller's next line.
    let (mut interp, mut host) = debugging(CALLS);
    interp.send_event(B, "mouseUp").unwrap();
    interp.run(&mut host).unwrap();
    go(&mut interp, &mut host, DebugStep::Into);
    go(&mut interp, &mut host, DebugStep::Into);
    assert_eq!(at(&interp), "twice 10");
    go(&mut interp, &mut host, DebugStep::Out);
    assert_eq!(at(&interp), "mouseUp 4");
}

#[test]
fn a_wait_is_one_line_however_often_it_looks() {
    let (mut interp, mut host) = debugging(
        "on mouseUp\nput the milliseconds + 60 into t\nwait until the milliseconds > t\nput \"done\"\nend mouseUp",
    );
    interp.set_breakpoints(B, &[3]).unwrap();
    interp.send_event(B, "mouseUp").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    interp.debug_go(DebugStep::Continue).unwrap();
    interp.run_to_end(&mut host).unwrap();
    assert_eq!(host.out, ["done"]);
}

#[test]
fn the_variables_of_a_paused_handler() {
    let (mut interp, mut host) = debugging(
        "local sCount
on mouseUp
global gName
put 3 into sCount
put \"Ada\" into gName
put 7 into x
get add1(x)
put it && x && sCount && gName
end mouseUp
function add1 pNumber
local tSum
put pNumber + 1 into tSum
breakpoint
return tSum
end add1",
    );
    interp.send_event(B, "mouseUp").unwrap();
    interp.run(&mut host).unwrap();
    let list = |interp: &Interpreter, level: usize| {
        let all = interp.debug_variables(level).into_iter();
        let shown = all.filter(|v| v.scope != DebugScope::Result);
        let text = shown.map(|v| format!("{:?} {} = {}", v.scope, v.name, v.value.text()));
        text.collect::<Vec<_>>().join("; ")
    };
    let places = interp.debug_places();
    assert_eq!(
        list(&interp, places[1].level),
        "Parameter pNumber = 7; Local tsum = 8; Script scount = 3"
    );
    assert_eq!(
        list(&interp, places[0].level),
        "Local x = 7; Script scount = 3; Global gname = Ada"
    );
    assert_eq!((places[0].line, places[1].line), (7, 13));
    interp
        .set_debug_variable(places[1].level, "tSum", "20")
        .unwrap();
    interp
        .set_debug_variable(places[0].level, "sCount", "4")
        .unwrap();
    interp
        .set_debug_variable(places[0].level, "gName", "Bo")
        .unwrap();
    for wrong in ["nobody", "the result"] {
        assert!(interp
            .set_debug_variable(places[0].level, wrong, "1")
            .is_err());
    }
    go(&mut interp, &mut host, DebugStep::Continue);
    assert_eq!(host.out, ["20 7 4 Bo"]);
}

#[test]
fn the_debuggers_own_handlers_leave_no_trace() {
    // DBG-4, DBG-5: what they set, lock, and get wrong stays theirs, and
    // the person's stacks get no events meanwhile.
    let (mut interp, mut host) = debugging(
        "on mouseUp
lock screen
set the itemDelimiter to \"/\"
get \"mine\"
try
send \"answerMe\" to me
breakpoint
put it && the result && item 2 of \"a/b\" && the lockScreen && (the short name of this stack is \"Debugger\")
catch e
put \"caught\" && e
end try
end mouseUp
on answerMe
return 42
end answerMe
on keyDown
put \"heard\"
end keyDown",
    );
    interp
        .run_source(
            "set the script of button \"Go\" of stack \"Debugger\" to \"on mouseUp\" & return & \"breakpoint\" & return & \"get 9\" & return & \"set the itemDelimiter to tab\" & return & \"lock messages\" & return & \"set the cursor to watch\" & return & \"put the lockScreen\" & return & \"noSuchThing\" & return & \"end mouseUp\"",
            &mut host,
        )
        .unwrap();
    interp.send_event(B, "mouseUp").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    interp.send_event(B, "keyDown").unwrap();
    assert!(!interp.event_passed());
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    assert!(host.out.is_empty(), "{:?}", host.out);
    // An error in the debugger isn't caught by the script's `try`, and
    // doesn't end the script.
    interp
        .send_event("button \"Go\" of stack \"Debugger\"", "mouseUp")
        .unwrap();
    assert!(interp.run(&mut host).is_err());
    assert_eq!(host.out, ["false"]);
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    assert_eq!(at(&interp), "mouseUp 7");
    go(&mut interp, &mut host, DebugStep::Continue);
    assert_eq!(host.out, ["false", "mine 42 b true false"]);
}

#[test]
fn stop_ends_every_handler() {
    // DBG-9: also in a stack that can't be interrupted, and Command-period
    // does the same.
    for by_key in [false, true] {
        let (mut interp, mut host) =
            debugging("on mouseUp\nset the cantAbort of this stack to true\ntry\nbreakpoint\ncatch e\nput e\nend try\nput 2\nend mouseUp");
        interp.send_event(B, "mouseUp").unwrap();
        interp.run(&mut host).unwrap();
        if by_key {
            assert!(interp.interrupt());
        } else {
            interp.debug_go(DebugStep::Stop).unwrap();
        }
        assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
        assert!(host.out.is_empty() && !interp.is_paused());
    }
}

#[test]
fn a_script_paused_over_a_modal_stack_keeps_its_opener() {
    let (mut interp, _) = debugging(
        "on mouseUp\nmodal stack \"Ask\"\nput \"closed\"\nend mouseUp\non poke\nbreakpoint\nput \"poked\"\nend poke",
    );
    let mut host = super::windows::Windowed::default();
    let setup = "create stack \"Ask\"\nclose stack \"Ask\"\ngo stack 1\nset the script of button \"Go\" of stack \"Debugger\" to \"on mouseUp; noSuchThing; end mouseUp\"";
    interp.run_source(setup, &mut host).unwrap();
    interp.send_event(B, "mouseUp").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    interp.send_event(B, "poke").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    // The debugger's handler fails: the modal stack's opener still waits.
    interp
        .send_event("button \"Go\" of stack \"Debugger\"", "mouseUp")
        .unwrap();
    assert!(interp.run(&mut host).is_err());
    interp.debug_go(DebugStep::Continue).unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    assert!(interp.is_waiting_for_modal());
    interp.close_stack("stack \"Ask\"").unwrap();
    interp.run(&mut host).unwrap();
    assert_eq!(host.0.out, ["poked", "closed"]);
}

#[test]
fn the_execution_contexts() {
    // DBG-12, without the debugger.
    let out = run("create button \"B\"
set the script of button \"B\" to \"on a\" & return & \"b\" & return & \"end a\" & return & \"on b\" & return & \"put the executionContexts\" & return & \"end b\"
send \"a\" to button \"B\"
put \"[\" & the executionContexts & \"]\"");
    let lines: Vec<&str> = out[0].lines().collect();
    assert_eq!(lines.len(), 2, "{out:?}");
    assert!(lines[0].starts_with("button id ") && lines[0].ends_with(",a,2"));
    assert!(lines[1].ends_with(",b,5"));
    assert_eq!(out[1], "[]");
}
