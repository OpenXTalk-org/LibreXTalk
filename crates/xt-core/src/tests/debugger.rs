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
    let go = "set the script of button \"Go\" of stack \"Debugger\" to \"on tell pLine; do pLine; end tell\"";
    interp.run_source(go, &mut host).unwrap();
    // Its own, so the library's palette (DBG-16) stays away.
    let quiet = "set the script of stack \"Debugger\" to \"on traceBreak; end traceBreak\" & return & \"on traceDone; end traceDone\"";
    interp.run_source(quiet, &mut host).unwrap();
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

/// Run one line in the debugger's own button, as its window would.
fn tell(interp: &mut Interpreter, host: &mut Capture, line: &str) -> Result<Status, XtError> {
    let go = "button \"Go\" of stack \"Debugger\"";
    interp
        .send_event_with(go, "tell", vec![line.to_string()])
        .unwrap();
    interp.run(host)
}

const NESTED: &str = "local sCount
on mouseUp
put 1 into x
put 5 into sCount
set the itemDelimiter to \"/\"
inner 7
put x && sCount && the itemDelimiter
end mouseUp
on inner n
put n * 2 into x
get \"mine\"
breakpoint
put x && it
end inner";

#[test]
fn debug_do_runs_in_a_paused_handler() {
    // DBG-13
    let (mut interp, mut host) = debugging(NESTED);
    interp.send_event(B, "mouseUp").unwrap();
    interp.run(&mut host).unwrap();
    let mut say = |line: &str| {
        host.out.clear();
        let status = tell(&mut interp, &mut host, line);
        (status.map_err(|e| e.message), host.out.join("|"))
    };
    let paused = Ok(Status::AtBreakpoint);
    assert_eq!(
        say("debugDo \"put n && x && it && sCount && the short name of me\""),
        (paused.clone(), "7 14 mine 5 B".to_string())
    );
    // The handler that called it, by its line or its number.
    assert_eq!(
        say("set the debugContext to line 1 of the executionContexts; debugDo \"put x && item 1 of \" & quote & \"a/b\" & quote; put the debugContext is line 1 of the executionContexts"),
        (paused.clone(), "1 a|true".to_string())
    );
    assert_eq!(say("debugDo \"put 100 into x; add 1 to sCount\"").0, paused);
    assert_eq!(
        say("set the debugContext to 2; debugDo \"add 1 to x; do \" & quote & \"add 1 to x\" & quote; put the itemDelimiter"),
        (paused.clone(), ",".to_string())
    );
    // A mistake in it ends only the debugger's own handler.
    assert!(say("debugDo \"put 9 into x; noSuchThing\"").0.is_err());
    assert!(say("set the debugContext to 8").0.is_err());
    assert_eq!(
        say("set the debugContext to empty; debugDo \"put x\"").1,
        "9"
    );
    host.out.clear();
    go(&mut interp, &mut host, DebugStep::Continue);
    assert_eq!(host.out, ["9 mine", "100 6 /"]);
    // With nothing paused it is `do`.
    assert_eq!(run("put 2 into x\ndebugDo \"add 1 to x\"\nput x"), ["3"]);
}

#[test]
fn the_debugger_is_worked_by_the_known_properties() {
    // DBG-11, DBG-14
    let (mut interp, mut host) = debugging(CALLS);
    tell(
        &mut interp,
        &mut host,
        "set the breakpoints to (the long id of button \"B\" of stack 1) & \",4\" & return & \"button 99 of stack 1,2\" & return & \"junk\"; put the breakpoints is (the long id of button \"B\" of stack 1) & \",4\"; put the traceReturn",
    )
    .unwrap();
    assert_eq!(host.out, ["true", "false"]);
    host.out.clear();
    interp.send_event(B, "mouseUp").unwrap();
    interp.run(&mut host).unwrap();
    let mut steps = Vec::new();
    for how in [
        "set the traceReturn to \"over\"",
        "set the traceReturn to \"over\"",
        "set the traceReturn to \"over\"",
    ] {
        steps.push(at(&interp));
        tell(&mut interp, &mut host, how).unwrap();
    }
    assert_eq!(steps, ["mouseUp 2", "mouseUp 3", "mouseUp 4"]);
    for (how, place) in [
        (
            "set the traceStack to \"Main\"; set the traceReturn to true",
            "count 13",
        ),
        ("set the traceReturn to \"into\"", "count 13"),
        ("set the traceReturn to \"out\"", "count 14"),
    ] {
        tell(&mut interp, &mut host, how).unwrap();
        assert_eq!(at(&interp), place, "{how}");
    }
    assert!(tell(
        &mut interp,
        &mut host,
        "set the traceReturn to \"sideways\""
    )
    .is_err());
    let end =
        "set the traceStack to empty; set the traceAbort to true; set the traceReturn to true";
    assert_eq!(tell(&mut interp, &mut host, end).unwrap(), Status::Finished);
    assert!(!interp.is_paused());
    // Without a debugger they do nothing.
    assert_eq!(
        run("set the breakpoints to \"card 1,2\"\nset the traceReturn to true\nput \"[\" & the breakpoints & the debugContext & \"]\" && the traceReturn"),
        ["[] false"]
    );
}

#[test]
fn what_is_done_to_the_persons_windows_waits() {
    // DBG-4: windows, menus, typing, and the IDE's own go on.
    let (mut interp, mut host) =
        debugging("on mouseUp\nbreakpoint\nput the rect of this stack\nend mouseUp");
    interp
        .run_source(
            "set the rect of stack 1 to 0,0,200,100\ncreate field \"F\" in card 1 of stack 1\nset the script of stack 1 to \"on suspendStack\" & return & \"put 1\" & return & \"end suspendStack\"\ngo stack 1",
            &mut host,
        )
        .unwrap();
    interp.send_event(B, "mouseUp").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    interp.move_stack("stack 1", "50,50,250,150").unwrap();
    interp.resize_stack("stack 1", "0,0,300,300").unwrap();
    interp.iconify_stack("stack 1", true).unwrap();
    interp.close_stack("stack 1").unwrap();
    interp
        .set_property("field \"F\" of card 1 of stack 1", "text", "typed")
        .unwrap();
    // The debugger's window can be used, and the other isn't told.
    interp.focus_stack("stack \"Debugger\"").unwrap();
    interp
        .move_stack("stack \"Debugger\"", "10,10,110,110")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    assert_eq!(
        go(&mut interp, &mut host, DebugStep::Continue),
        Status::Finished
    );
    let after =
        "put the iconic of stack 1 && field \"F\" of card 1 of stack 1 & \"/\" & the rect of stack \"Debugger\"";
    interp.run_source(after, &mut host).unwrap();
    assert_eq!(host.out, ["0,0,200,100", "false /10,10,110,110"]);
}

#[test]
fn messages_in_time_go_on_for_the_ide_alone() {
    // DBG-4: a palette's own timer runs while a script is paused.
    let (mut interp, mut host) = debugging("on mouseUp\nbreakpoint\nput 2\nend mouseUp");
    let timers = "send \"tell \" & quote & \"put 1\" & quote to button \"Go\" of stack \"Debugger\" in 0 seconds\nsend \"late\" to button \"B\" of stack 1 in 0 seconds";
    interp.set_variable("tscript", timers).unwrap();
    let set = "set the script of button \"B\" of stack 1 to \"on mouseUp\" & return & tScript & return & \"breakpoint\" & return & \"put 2\" & return & \"end mouseUp\" & return & \"on late\" & return & \"put 3\" & return & \"end late\"";
    interp.run_source(set, &mut host).unwrap();
    interp.send_event(B, "mouseUp").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    assert_eq!(host.out, ["1"]);
    assert_eq!(interp.debug_wait(), None, "the script's own timer waits");
    go(&mut interp, &mut host, DebugStep::Continue);
    while let Status::Idle(_) = interp.run(&mut host).unwrap() {}
    assert_eq!(host.out, ["1", "2", "3"]);
}

#[test]
fn the_debugger_is_told_where_a_script_stops_and_ends() {
    // DBG-15: to the first of its stacks that there is, never the script's.
    let (mut interp, mut host) = debugging(
        "on mouseUp\nbreakpoint\nget 1\nend mouseUp\non traceBreak\nput \"no\"\nend traceBreak",
    );
    interp.set_debugger_stacks(&["Not There", "Debugger"]);
    let listen = "set the script of stack \"Debugger\" to \"on traceBreak pHandler, pLine, pObject\" & return & \"put pHandler && pLine && word 1 of pObject\" & return & \"end traceBreak\" & return & \"on traceDone\" & return & \"put the executionContexts is not empty\" & return & \"end traceDone\"";
    interp.run_source(listen, &mut host).unwrap();
    interp.send_event(B, "mouseUp").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    assert_eq!(host.out, ["mouseUp 2 button"]);
    go(&mut interp, &mut host, DebugStep::Over);
    go(&mut interp, &mut host, DebugStep::Stop);
    assert_eq!(host.out, ["mouseUp 2 button", "mouseUp 3 button", "true"]);
    // Once only, and not for a script that never stopped.
    interp.run_source("get 1", &mut host).unwrap();
    assert_eq!(host.out.len(), 3);
}

#[test]
fn a_debuggers_stack_may_be_numbered() {
    // DBG-6: the Script Editor's windows are (IDE-10).
    let (mut interp, mut host) = debugging("on mouseUp\nput 1\nend mouseUp");
    interp
        .run_source("set the name of stack 1 to \"Debugger 12\"", &mut host)
        .unwrap();
    interp
        .set_breakpoints("button \"B\" of stack 1", &[2])
        .unwrap();
    interp.send_event(B, "mouseUp").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
}

#[test]
fn the_palette_shows_handlers_and_variables() {
    // DBG-16
    let (mut interp, mut host) = debugging("on mouseUp\nput 2 into tCount\nput \"a\" into tList[1]\nadd twice(tCount) to tCount\nput tCount && (the short name of the topStack is the short name of stack 1)\nend mouseUp\nfunction twice pN\nlocal tHalf\nput pN into tHalf\nbreakpoint\nreturn tHalf * 2\nend twice");
    interp
        .run_source(
            "close stack \"Debugger\"\ndelete stack \"Debugger\"",
            &mut host,
        )
        .unwrap();
    interp.set_debugger_stacks(&["Debugger", "Script Editor"]);
    interp
        .send_event("button \"B\" of stack 1", "mouseUp")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    let text = |interp: &Interpreter, field: &str| {
        let reference = format!("field \"{field}\" of stack \"Debugger\"");
        let id = interp.world.lookup_ref(&reference).unwrap();
        interp.world.get_prop(id, "text").unwrap()
    };
    assert_eq!(
        text(&interp, "Handlers"),
        "twice line 10, button \"B\"\nmouseUp line 4, button \"B\""
    );
    assert_eq!(
        text(&interp, "Variables"),
        "pN = 2   (parameter)\ntHalf = 2\nthe result = "
    );
    // A click on the other handler.
    let handlers = "field \"Handlers\" of stack \"Debugger\"";
    interp.list_click(handlers, 2, false, false).unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    assert_eq!(
        text(&interp, "Variables"),
        "tCount = 2\ntList = array of 1\nthe result = "
    );
    // A double-click changes a variable.
    let variables = "field \"Variables\" of stack \"Debugger\"";
    interp.list_click(variables, 1, false, false).unwrap();
    host.asks.push(Some("10".into()));
    interp.send_event(variables, "mouseDoubleUp").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    assert!(text(&interp, "Variables").starts_with("tCount = 10\n"));
    let press = |interp: &mut Interpreter, host: &mut Capture, name: &str| {
        let button = format!("button \"{name}\" of stack \"Debugger\"");
        interp.send_event(&button, "mouseUp").unwrap();
        interp.run(host).unwrap()
    };
    assert_eq!(
        press(&mut interp, &mut host, "Step Over"),
        Status::AtBreakpoint
    );
    assert!(text(&interp, "Handlers").starts_with("twice line 11"));
    assert_eq!(
        press(&mut interp, &mut host, "Step Out"),
        Status::AtBreakpoint
    );
    assert_eq!(text(&interp, "Handlers"), "mouseUp line 5, button \"B\"");
    // Closing the palette lets the script go on, with its own front stack,
    // though the Script Editor had come before it (DBG-5).
    interp.close_stack("stack \"Debugger\"").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    // 2 + 4: `add` had read tCount before it called the function.
    assert_eq!(host.out, ["6 true"]);
    assert!(host.warnings.is_empty(), "{:?}", host.warnings);
    interp
        .run_source(
            "put \"Debugger\" is among the lines of the openStacks",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out.last().unwrap(), "false");
}

#[test]
fn breakpoints_are_dots_beside_the_script() {
    // DBG-17: they move with their lines, and count once applied.
    let (mut interp, mut host) = debugging("on mouseUp\nput 1\nput 2\nput 3\nend mouseUp");
    interp.set_debugger_stacks(&["Debugger", "Script Editor"]);
    let run = |interp: &mut Interpreter, host: &mut Capture, script: &str| {
        host.out.clear();
        interp.run_source(script, host).unwrap();
        host.out.clone()
    };
    run(
        &mut interp,
        &mut host,
        "edit the script of button \"B\" of stack 1",
    );
    let column = "field \"Breakpoints\" of stack \"Script Editor\"";
    let click = |interp: &mut Interpreter, host: &mut Capture, line: usize| {
        interp.list_click(column, line, false, false).unwrap();
        interp.run(host).unwrap();
    };
    click(&mut interp, &mut host, 2);
    click(&mut interp, &mut host, 4);
    click(&mut interp, &mut host, 2);
    let dots = "put the last item of the breakpoints && the number of lines of the breakpoints\nrepeat with i = 1 to 5\nif line i of field \"Breakpoints\" of stack \"Script Editor\" is not space then put i\nend repeat";
    assert_eq!(run(&mut interp, &mut host, dots), ["4 1", "4"]);
    // A line typed above it: the dot moves at once, the engine's at Apply.
    let typed = "set the defaultStack to \"Script Editor\"\nput \"-- more\" & return before line 2 of field \"Script\"\nselect before line 3 of field \"Script\"\nsend \"textChanged\" to field \"Script\"\n";
    assert_eq!(
        run(&mut interp, &mut host, &format!("{typed}{dots}")),
        ["4 1", "5"]
    );
    assert_eq!(
        run(&mut interp, &mut host, &format!("xtEditorApply\n{dots}")),
        ["5 1", "5"]
    );
    // And back, deleting two lines: its own goes too, so the next has it.
    let deleted = "set the defaultStack to \"Script Editor\"\ndelete line 2 to 3 of field \"Script\"\nselect before line 2 of field \"Script\"\nsend \"textChanged\" to field \"Script\"\nxtEditorApply\n";
    assert_eq!(
        run(&mut interp, &mut host, &format!("{deleted}{dots}")),
        ["3 1", "3"]
    );
    host.out.clear();
    interp
        .send_event("button \"B\" of stack 1", "mouseUp")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::AtBreakpoint);
    assert_eq!((at(&interp).as_str(), host.out.len()), ("mouseUp 3", 1));
}
