//! Tests of statements, handlers, variables, errors, timers, and the host.

use super::*;

/// A host that allows levels up to `ceiling` and allows shells.
struct Ceiling(Capture, u8);

impl Host for Ceiling {
    fn message(&mut self, text: &str) {
        self.0.message(text);
    }
    fn allow_shell(&mut self, _: &str, _: &str) -> bool {
        true
    }
    fn user_level_ceiling(&self) -> u8 {
        self.1
    }
}

fn run_at(ceiling: u8, src: &str) -> Result<Vec<String>, XtError> {
    let mut interp = Interpreter::new();
    let mut host = Ceiling(Capture::default(), ceiling);
    interp.run_source(src, &mut host)?;
    Ok(host.0.out)
}

// ----- step 1 behavior still works -------------------------------------------

#[test]
fn hello_world() {
    assert_eq!(run("put \"Hello World\""), vec!["Hello World"]);
}

#[test]
fn concatenation_and_arithmetic() {
    assert_eq!(run("put \"a\" & \"b\""), vec!["ab"]);
    assert_eq!(run("put \"a\" && \"b\""), vec!["a b"]);
    assert_eq!(run("put 2 + 3 * 4"), vec!["14"]);
    assert_eq!(run("put (2 + 3) * 4"), vec!["20"]);
    assert_eq!(run("put -5 + 2"), vec!["-3"]);
    assert_eq!(run("put 2 - -3"), vec!["5"]);
    assert_eq!(run("put 10 / 4"), vec!["2.5"]);
    assert_eq!(run("put 7 div 2"), vec!["3"]);
    assert_eq!(run("put 7 mod 2"), vec!["1"]);
}

#[test]
fn variables() {
    assert_eq!(run("PUT \"Hi\" INTO Greeting\nput greeting"), vec!["Hi"]);
    assert_eq!(run("put banana"), vec!["banana"]);
    assert_eq!(
        run("put \"b\" into x\nput \"a\" before x\nput \"c\" after x\nput x"),
        vec!["abc"]
    );
    assert_eq!(run("get 2 * 21\nput it"), vec!["42"]);
}

#[test]
fn no_reserved_words() {
    assert_eq!(run("put 3 into put\nput put"), vec!["3"]);
}

#[test]
fn comments_blank_lines_and_continuation() {
    assert_eq!(run("\n-- a comment\nput \"x\" -- trailing"), vec!["x"]);
    assert_eq!(run("put \"a\" & ¬\n  \"b\""), vec!["ab"]);
}

// ----- comparisons and logic -------------------------------------------------

#[test]
fn comparisons_and_logic() {
    assert_eq!(run("put 10 > 9"), vec!["true"]);
    assert_eq!(run("put \"apple\" < \"banana\""), vec!["true"]);
    assert_eq!(run("put 1 = 1.0"), vec!["true"]);
    assert_eq!(run("put \"abc\" is \"ABC\""), vec!["true"]);
    assert_eq!(run("put 1 is not 2"), vec!["true"]);
    assert_eq!(run("put 1 <> 1"), vec!["false"]);
    assert_eq!(run("put \"abc\" contains \"B\""), vec!["true"]);
    assert_eq!(run("put \"b\" is in \"abc\""), vec!["true"]);
    assert_eq!(run("put \"z\" is not in \"abc\""), vec!["true"]);
    assert_eq!(run("put not (1 = 2)"), vec!["true"]);
    assert_eq!(run("put 1 < 2 and 2 < 3"), vec!["true"]);
    assert_eq!(run("put 1 > 2 or 2 < 3"), vec!["true"]);
}

// ----- if --------------------------------------------------------------------

#[test]
fn one_line_if() {
    assert_eq!(
        run("if 1 < 2 then put \"yes\" else put \"no\""),
        vec!["yes"]
    );
    assert_eq!(run("if 1 > 2 then put \"yes\" else put \"no\""), vec!["no"]);
    assert_eq!(
        run("if 1 > 2 then put \"yes\"\nput \"after\""),
        vec!["after"]
    );
}

#[test]
fn block_if_with_else_if_chain() {
    let script = r#"
put 5 into x
if x < 3 then
  put "small"
else if x < 10 then
  put "medium"
else
  put "large"
end if
"#;
    assert_eq!(run(script), vec!["medium"]);
}

// ----- repeat ----------------------------------------------------------------

#[test]
fn repeat_times() {
    assert_eq!(
        run("repeat 3 times\n  put \"hi\"\nend repeat"),
        vec!["hi", "hi", "hi"]
    );
    assert_eq!(
        run("repeat for 2 times\n  put \"x\"\nend repeat"),
        vec!["x", "x"]
    );
}

#[test]
fn repeat_with() {
    assert_eq!(
        run("repeat with i = 1 to 3\n  put i\nend repeat"),
        vec!["1", "2", "3"]
    );
    assert_eq!(
        run("repeat with i = 3 down to 1\n  put i\nend repeat"),
        vec!["3", "2", "1"]
    );
}

#[test]
fn repeat_while_and_until() {
    let while_loop = "put 0 into n\nrepeat while n < 3\n  put n\n  put n + 1 into n\nend repeat";
    assert_eq!(run(while_loop), vec!["0", "1", "2"]);
    let until_loop = "put 0 into n\nrepeat until n = 3\n  put n\n  put n + 1 into n\nend repeat";
    assert_eq!(run(until_loop), vec!["0", "1", "2"]);
}

#[test]
fn exit_and_next_repeat() {
    let script = r#"
repeat with i = 1 to 5
  if i = 2 then next repeat
  if i = 4 then exit repeat
  put i
end repeat
"#;
    assert_eq!(run(script), vec!["1", "3"]);

    let counted = r#"
put 0 into n
repeat 5 times
  put n + 1 into n
  if n = 2 then next repeat
  put n
end repeat
"#;
    assert_eq!(run(counted), vec!["1", "3", "4", "5"]);
}

#[test]
fn exit_repeat_leaves_only_the_inner_loop() {
    let script = r#"
repeat with i = 1 to 2
  repeat with j = 1 to 3
    if j = 2 then exit repeat
    put i & j
  end repeat
end repeat
"#;
    assert_eq!(run(script), vec!["11", "21"]);
}

#[test]
fn forever_with_exit() {
    let script = r#"
put 0 into n
repeat forever
  put n + 1 into n
  if n = 3 then exit repeat
end repeat
put n
"#;
    assert_eq!(run(script), vec!["3"]);
}

// ----- handlers --------------------------------------------------------------

#[test]
fn command_handler() {
    let script = r#"
on greet name
  put "Hello, " & name & "!"
end greet

greet "World"
"#;
    assert_eq!(run(script), vec!["Hello, World!"]);
}

#[test]
fn handlers_can_be_defined_after_use() {
    let script = "greet\non greet\n  put \"hi\"\nend greet";
    assert_eq!(run(script), vec!["hi"]);
}

#[test]
fn function_handler_and_recursion() {
    let script = r#"
function double n
  return n * 2
end double

function fact n
  if n <= 1 then return 1
  return n * fact(n - 1)
end fact

put double(21)
put fact(5)
"#;
    assert_eq!(run(script), vec!["42", "120"]);
}

#[test]
fn the_result_holds_what_a_command_returned() {
    let script = "on setx\n  return \"done\"\nend setx\nsetx\nput the result";
    assert_eq!(run(script), vec!["done"]);
}

#[test]
fn both_argument_styles() {
    let script = r#"
on captureArgs a b
  put a && b
end captureArgs

captureArgs "x" "y"
captureArgs 1, 2
captureArgs (1 + 1) "go"
"#;
    assert_eq!(run(script), vec!["x y", "1 2", "2 go"]);
}

#[test]
fn parameters_may_be_separated_by_commas_or_spaces() {
    let script = "on captureArgs a b, c\n  put a & b & c\nend captureArgs\ncaptureArgs 1 2 3";
    assert_eq!(run(script), vec!["123"]);
}

#[test]
fn missing_arguments_are_empty() {
    assert_eq!(
        run("on captureArgs a b\n  put a && b\nend captureArgs\ncaptureArgs \"x\""),
        vec!["x "]
    );
}

#[test]
fn globals_are_shared_between_handlers() {
    let script = r#"
on bump
  global counter
  put counter + 1 into counter
end bump

on start
  global counter
  put 0 into counter
  bump
  bump
  put counter
end start

start
"#;
    assert_eq!(run(script), vec!["2"]);
}

#[test]
fn exit_to_top_stops_everything() {
    let script = r#"
on inner
  exit to top
  put "not reached"
end inner

on outer
  inner
  put "not reached either"
end outer

outer
put "not reached at all"
"#;
    assert!(run(script).is_empty());
}

#[test]
fn exit_handler_leaves_only_that_handler() {
    let script = "on early\n  put \"a\"\n  exit early\n  put \"b\"\nend early\nearly\nput \"c\"";
    assert_eq!(run(script), vec!["a", "c"]);
}

#[test]
fn runaway_recursion_is_an_error_not_a_crash() {
    let err = run_err("on loopy\n  loopy\nend loopy\nloopy");
    assert!(err.message.contains("Too many"));
}

// ----- wait ------------------------------------------------------------------

#[test]
fn wait_asks_the_host_to_sleep() {
    let host = run_full("wait 2 seconds\nwait 30 ticks\nwait 1");
    assert_eq!(
        host.slept,
        vec![
            Duration::from_secs(2),
            Duration::from_millis(500),
            Duration::from_secs_f64(1.0 / 60.0),
        ]
    );
}

#[test]
fn wait_inside_a_function_called_from_an_expression() {
    let script = r#"
function slow n
  wait 1 second
  return n + 1
end slow

put slow(1) + 10
"#;
    let host = run_full(script);
    assert_eq!(host.out, vec!["12"]);
    assert_eq!(host.slept, vec![Duration::from_secs(1)]);
}

#[test]
fn wait_in_a_loop() {
    let host = run_full("repeat 3 times\n  wait 1 tick\nend repeat");
    assert_eq!(host.slept.len(), 3);
}

#[test]
fn wait_until_and_while_with_conditions_already_decided() {
    let host = run_full("wait until 1 = 1\nwait while 1 = 2\nput \"done\"");
    assert_eq!(host.out, vec!["done"]);
    assert!(host.slept.is_empty());
}

#[test]
fn run_returns_sleeping_instead_of_blocking() {
    use crate::Status;
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .load("put \"before\"\nwait 5 seconds\nput \"after\"")
        .unwrap();
    let status = interp.run(&mut host).unwrap();
    assert_eq!(status, Status::Sleeping(Duration::from_secs(5)));
    assert_eq!(host.out, vec!["before"]);
    // The host decides when to resume.
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.out, vec!["before", "after"]);
}

#[test]
fn wait_with_messages_handles_events_meanwhile() {
    // CTL-14: during `wait ... with messages` an event's handler runs, and
    // the wait still lasts its time; a plain wait holds events back.
    use crate::Status;
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create button \"B\"\nset the script of button \"B\" to \"on mouseUp\" & return & \"put clicked\" & return & \"end mouseUp\"\nput the long id of button \"B\"",
            &mut host,
        )
        .unwrap();
    let button = host.out.pop().unwrap();
    interp
        .load("put \"before\"\nwait 5 seconds with messages\nput \"after\"")
        .unwrap();
    assert!(matches!(
        interp.run(&mut host).unwrap(),
        Status::Sleeping(_)
    ));
    assert!(interp.is_waiting_with_messages());
    interp.send_event(&button, "mouseUp").unwrap();
    // The handler runs, then the script waits for the rest of its time.
    assert!(matches!(
        interp.run(&mut host).unwrap(),
        Status::Sleeping(_)
    ));
    assert_eq!(host.out, vec!["before", "clicked"]);
    host.slept.push(Duration::from_secs(5));
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.out, vec!["before", "clicked", "after"]);

    // Without `with messages`, the event waits for the script.
    interp.load("wait 5 seconds\nput \"plain\"").unwrap();
    assert!(matches!(
        interp.run(&mut host).unwrap(),
        Status::Sleeping(_)
    ));
    assert!(!interp.is_waiting_with_messages());
    assert!(interp.send_event(&button, "mouseUp").is_err());
}

#[test]
fn wait_until_with_messages_handles_events_meanwhile() {
    // CTL-14: the condition is checked again after each event's handler.
    use crate::Status;
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "global gDone\ncreate button \"B\"\nset the script of button \"B\" to \"on mouseUp\" & return & \"global gDone\" & return & \"put true into gDone\" & return & \"end mouseUp\"\nput the long id of button \"B\"",
            &mut host,
        )
        .unwrap();
    let button = host.out.pop().unwrap();
    interp
        .load("global gDone\nwait until gDone is true with messages\nput \"done\"")
        .unwrap();
    assert!(matches!(
        interp.run(&mut host).unwrap(),
        Status::Sleeping(_)
    ));
    interp.send_event(&button, "mouseUp").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.out, vec!["done"]);
}

// ----- the prompt's memory ---------------------------------------------------

#[test]
fn variables_and_handlers_persist_between_loads() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source("put 5 into x", &mut host).unwrap();
    interp
        .run_source("function addone n\n  return n + 1\nend addone", &mut host)
        .unwrap();
    interp.run_source("put addone(x)", &mut host).unwrap();
    assert_eq!(host.out, vec!["6"]);
}

#[test]
fn variables_survive_an_error() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source("put 5 into x", &mut host).unwrap();
    assert!(interp.run_source("put 1 / 0", &mut host).is_err());
    interp.run_source("put x", &mut host).unwrap();
    assert_eq!(host.out, vec!["5"]);
}

// ----- errors ----------------------------------------------------------------

#[test]
fn runtime_errors_carry_a_line_number() {
    let err = run_err("put 1\nput 1 / 0");
    assert_eq!(err.message, "Can't divide by zero");
    assert_eq!(err.line, Some(1));
    assert!(run_err("put \"abc\" + 1")
        .message
        .contains("Expected a number"));
    assert!(run_err("if 5 then put 1").message.contains("true or false"));
}

#[test]
fn unknown_handler() {
    assert_eq!(run_err("nosuch").message, "Can't understand \"nosuch\"");
}

#[test]
fn syntax_errors_have_a_position() {
    let err = run_err("put");
    assert_eq!((err.line, err.col), (Some(0), Some(3)));
    let err = run_err("put \"a\" into");
    assert_eq!((err.line, err.col), (Some(0), Some(12)));
    let err = run_err("put 1\nput \"oops");
    assert_eq!((err.line, err.col), (Some(1), Some(4)));
    assert!(err.message.contains("closing quote"));
}

#[test]
fn mixing_argument_styles_is_an_error() {
    let script = "on captureArgs a b\n  put a\nend captureArgs\ncaptureArgs 1 + 1 \"go\"";
    assert!(run_err(script).message.contains("parentheses"));
}

#[test]
fn unfinished_blocks_are_incomplete_not_wrong() {
    assert!(run_err("repeat 3 times\n  put 1").incomplete);
    assert!(run_err("if 1 = 1 then").incomplete);
    assert!(run_err("on foo\n  put 1").incomplete);
    assert!(!run_err("end repeat").incomplete);
    assert!(!run_err("put 1 +").incomplete);
}

#[test]
fn exit_repeat_outside_a_loop_is_a_syntax_error() {
    assert!(run_err("exit repeat").message.contains("inside a repeat"));
}

// ----- chunk expressions -----------------------------------------------------

#[test]
fn a_parts_handlers_are_a_scope_of_their_own() {
    // HND-20 (maintainer, 2026-12-19): the script and each part it defines
    // may have a handler of the same name; two in one part warn.
    let one = "on mouseUp\n  put \"script\"\nend mouseUp\n";
    let part = |name: &str, handlers: &str| format!("part {name}\n{handlers}end part\n");
    let own = |what: &str| format!("on mouseUp\n  put \"{what}\"\nend mouseUp\n");
    let (a, b) = (part("Knob", &own("knob")), part("Dial", &own("dial")));
    let use_them = "create knob \"K\"\ncreate dial \"D\"\nsend \"mouseUp\" to knob \"K\"\nsend \"mouseUp\" to dial \"D\"\nmouseUp";
    let host = run_full(&format!("{one}{a}{b}{use_them}"));
    assert_eq!(host.out, ["knob", "dial", "script"]);
    assert!(host.warnings.is_empty(), "{:?}", host.warnings);
    let twice = part("Knob", &(own("first") + &own("second")));
    let host = run_full(&format!("{one}{twice}"));
    assert_eq!(
        host.warnings,
        ["mouseUp|8|There is more than one command handler named mouseUp in the part Knob; only the first, on line 5, is used"]
    );
}

#[test]
fn two_handlers_with_the_same_name_warn_the_host() {
    // HND-20: case doesn't matter, and the first one is used, as in OXT.
    let host = run_full("on greet\n  put 1\nend greet\non GREET\n  put 2\nend GREET\ngreet");
    assert_eq!(host.out, vec!["1"]);
    assert_eq!(
        host.warnings,
        vec!["GREET|4|There is more than one command handler named GREET in this script; only the first, on line 1, is used"]
    );
    // A later load, as at the prompt, still replaces a handler quietly.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    for n in [1, 2] {
        let source = format!("on greet\n  put {n}\nend greet");
        interp.run_source(&source, &mut host).unwrap();
    }
    interp.run_source("greet", &mut host).unwrap();
    assert_eq!(host.out, vec!["2"]);
    assert!(host.warnings.is_empty(), "{:?}", host.warnings);
}

#[test]
fn each_kind_of_handler_has_its_own_names() {
    // HND-21, as observed in OpenXTalk Beyond: one script can hold a
    // command, a function, a getProp, and a setProp with one name.
    let host = run_full(
        r#"create button "b"
put "on foo" & return & "put 1" & return & "end foo" & return into s
put "function foo" & return & "return 2" & return & "end foo" & return after s
put "getProp foo" & return & "return 3" & return & "end foo" & return after s
put "setProp foo v" & return & "put v" & return & "end foo" & return after s
put "on runIt" & return & "foo" & return & "put foo()" & return & "end runIt" after s
set the script of button "b" to s
send "runIt" to button "b"
put the foo of button "b"
set the foo of button "b" to 4"#,
    );
    assert_eq!(host.out, vec!["1", "2", "3", "4"]);
    assert!(host.warnings.is_empty(), "{:?}", host.warnings);
}

#[test]
fn commands_and_functions_take_separate_paths() {
    // HND-21: the button's command doesn't hide the card's function, and
    // `pass` goes on to the next handler of the same kind.
    let script = r#"create button "b"
put "on foo" & return & "put 1" & return & "end foo" & return into s
put "function foo" & return & "return 2" & return & "end foo" after s
set the script of this card to s
put "on foo" & return & "put 0" & return & "pass foo" & return & "end foo" & return into s
put "on runIt" & return & "put foo()" & return & "foo" & return & "end runIt" after s
set the script of button "b" to s
send "runIt" to button "b"
put "function foo" & return & "pass foo" & return & "end foo" & return into s
put "on runIt" & return & "put foo()" & return & "end runIt" after s
set the script of button "b" to s
send "runIt" to button "b""#;
    assert_eq!(run(script), vec!["2", "0", "1", "2"]);
    // Neither stands in for the other; the error says what was meant.
    let fail = |script: &str| {
        let mut host = Capture::default();
        Interpreter::new()
            .run_source(script, &mut host)
            .unwrap_err()
            .message
    };
    assert_eq!(
        fail("function f\n  return 1\nend f\nf"),
        "Can't understand \"f\": f is a function, so call it as f()"
    );
    assert_eq!(
        fail("on f\nend f\nput f()"),
        "Can't understand \"f\": f is a command, not a function"
    );
}

#[test]
fn same_name_handlers_in_objects_and_parts_warn_too() {
    // HND-20: an object's script, set while a script runs.
    let host = run_full(
        r#"create button "OK"
set the script of button "OK" to "on mouseUp" & return & "end mouseUp" & return & "on mouseup" & return & "end mouseup""#,
    );
    assert_eq!(host.warnings.len(), 1, "{:?}", host.warnings);
    assert!(
        host.warnings[0].starts_with("mouseup|3|")
            && host.warnings[0].contains("in the script of button \"OK\""),
        "{:?}",
        host.warnings
    );
    // A part definition has its own handlers: the same name outside it, or
    // in another part, is no clash.
    let part = |name: &str, body: &str| format!("part {name}\n{body}end part\n");
    let one = "on tick\nend tick\n";
    let fine = format!("{}{}{one}", part("Aa", one), part("Bb", one));
    assert!(run_full(&fine).warnings.is_empty());
    let host = run_full(&part("Aa", &one.repeat(2)));
    assert_eq!(host.warnings.len(), 1, "{:?}", host.warnings);
    assert!(
        host.warnings[0].starts_with("tick|4|") && host.warnings[0].contains("in the part Aa"),
        "{:?}",
        host.warnings
    );
}

#[test]
fn private_handlers_are_only_for_their_own_script() {
    // HND-19, as observed in OpenXTalk Beyond.
    let setup = r#"create button "b"
put "private command foo" & return & "put 1" & return & "end foo" & return into s
put "private function secret" & return & "return 2" & return & "end secret" & return after s
"#;
    // Its own script can call it, also from `do` and `value`.
    let own = r#"put "on runIt" & return & "foo" & return & "put secret()" & return after s
put "do " & quote & "foo" & quote & return & "put value(" & quote & "secret()" & quote & ")" & return & "end runIt" after s
set the script of button "b" to s
send "runIt" to button "b""#;
    assert_eq!(run(&format!("{setup}{own}")), vec!["1", "2", "1", "2"]);
    // `send` and `dispatch` don't find it, even to `me`.
    let sent = r#"put "on runIt" & return & "dispatch " & quote & "foo" & quote & " to me" & return & "put it" & return after s
put "send " & quote & "foo" & quote & " to me" & return & "end runIt" after s
set the script of button "b" to s
try
send "runIt" to button "b"
catch e
put e
end try"#;
    assert_eq!(
        run(&format!("{setup}{sent}")),
        vec!["unhandled", "Can't understand \"foo\""]
    );
    // A call from further along skips the card's private one and finds the
    // stack's.
    let skipped = r#"set the script of this card to s
set the script of this stack to "on foo" & return & "put 3" & return & "end foo"
set the script of button "b" to "on runIt" & return & "foo" & return & "end runIt"
send "runIt" to button "b""#;
    assert_eq!(run(&format!("{setup}{skipped}")), vec!["3"]);
}

#[test]
fn private_handlers_in_parts_and_loaded_source() {
    // HND-19: a part definition is a script of its own.
    let script = r#"part Counter
  private command foo
    put "part"
  end foo
  on runIt
    foo
  end runIt
end part
private command foo
  put "loaded"
end foo
create Counter "c"
set the script of Counter "c" to "on own" & return & "foo" & return & "end own"
send "runIt" to Counter "c"
foo
try
  send "own" to Counter "c"
catch e
  put e
end try"#;
    assert_eq!(
        run(script),
        vec!["part", "loaded", "Can't understand \"foo\""]
    );
}

#[test]
fn part_definitions_have_locals_and_constants() {
    // VAR-5: each instance has its own values, as observed for behaviors in
    // OpenXTalk Beyond, apart from the locals of its own script.
    let script = r#"part Counter
  local sN = 5, sName
  constant kStep = 2
  on bump
    add kStep to sN
    put sN & "[" & sName & "]"
  end bump
end part
create Counter "a"
create Counter "b"
set the script of Counter "a" to "local sN = 100" & return & "on own" & return & "put sN" & return & "end own"
send "bump" to Counter "a"
send "bump" to Counter "a"
send "bump" to Counter "b"
send "own" to Counter "a"
put kStep"#;
    assert_eq!(run(script), vec!["7[]", "9[]", "7[]", "100", "kStep"]);
}

#[test]
fn loaded_source_shares_its_locals_with_its_handlers() {
    // VAR-6: `local` outside the handlers, in a script file.
    let script = r#"local sN = 5
put 1 into tOther
on bump
  add 1 to sN
  put sN && tOther
end bump
on hides
  local sN = "mine"
  put sN
end hides
on viaDo
  do "add 1 to sN"
end viaDo
bump
do "bump"
hides
viaDo
put sN"#;
    assert_eq!(run(script), vec!["6 tOther", "7 tOther", "mine", "8"]);
    // Between runs, as at the prompt; a parameter hides it too.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    for source in [
        "local sN = 5",
        "on bump\n  add 1 to sN\nend bump\non tell sN\n  put sN\nend tell",
        "bump",
        "tell 1",
        "put sN",
    ] {
        interp.run_source(source, &mut host).unwrap();
    }
    assert_eq!(host.out, vec!["1", "6"]);
}

#[test]
fn out_of_range_reads_warn_the_host_and_leave_the_result_alone() {
    // WRN-1: the warning goes to the host, never into `the result`.
    let script = r#"
on readIt
  return "kept"
end readIt
readIt
get word 9 of "a b"
put "[" & the result & "]"
put "[" & it & "]"
"#;
    let host = run_full(script);
    assert_eq!(host.out, vec!["[kept]", "[]"]);
    assert_eq!(host.warnings.len(), 1, "{:?}", host.warnings);
    assert!(
        host.warnings[0].starts_with("|6|Chunk expression out of range: word 9"),
        "{:?}",
        host.warnings
    );
    // In a handler, the warning names it and the line in the source.
    let script = "on f
  get char 10 of \"abc\"
end f
f";
    let host = run_full(script);
    assert!(host.warnings[0].starts_with("f|2|"), "{:?}", host.warnings);
    // Reads that exist warn about nothing.
    assert!(run_full(r#"get word 2 of "a b""#).warnings.is_empty());
}

// ----- built-in functions ----------------------------------------------------

#[test]
fn numeric_functions() {
    assert_eq!(run("put abs(-3)"), vec!["3"]);
    assert_eq!(run("put round(2.5)"), vec!["3"]);
    assert_eq!(run("put round(-2.5)"), vec!["-3"]);
    assert_eq!(run("put trunc(2.9)"), vec!["2"]);
    assert_eq!(run("put sqrt(16)"), vec!["4"]);
    assert_eq!(run("put min(3, 1, 2)"), vec!["1"]);
    assert_eq!(run("put max(3, 1, 2)"), vec!["3"]);
    assert_eq!(run("put mod(7, 2)"), vec!["1"]);
    assert_eq!(run("put div(7, 2)"), vec!["3"]);
    assert_eq!(run("put random(1)"), vec!["1"]);
}

#[test]
fn random_stays_in_range() {
    for _ in 0..20 {
        let n: i64 = run("put random(6)")[0].parse().unwrap();
        assert!((1..=6).contains(&n));
    }
}

#[test]
fn text_functions() {
    assert_eq!(run("put length(\"héllo\")"), vec!["5"]);
    assert_eq!(run("put the length of \"abc\""), vec!["3"]);
    assert_eq!(run("put offset(\"lo\", \"hello\")"), vec!["4"]);
    assert_eq!(run("put offset(\"z\", \"hello\")"), vec!["0"]);
    assert_eq!(run("put toUpper(\"abc\")"), vec!["ABC"]);
    assert_eq!(run("put toLower(\"ABC\")"), vec!["abc"]);
    assert_eq!(run("put numToChar(65)"), vec!["A"]);
    assert_eq!(run("put charToNum(\"A\")"), vec!["65"]);
}

#[test]
fn time_functions() {
    assert_eq!(run("put the seconds > 1700000000"), vec!["true"]);
    assert_eq!(run("put seconds() > 1700000000"), vec!["true"]);
    assert_eq!(run("put the milliseconds > the seconds"), vec!["true"]);
}

#[test]
fn function_errors() {
    assert!(run_err("put abs()").message.contains("expects"));
    assert!(run_err("put abs(1, 2)").message.contains("expects"));
    assert!(run_err("put sqrt(-1)").message.contains("square root"));
    assert!(run_err("put abs(\"x\")")
        .message
        .contains("Expected a number"));
}

#[test]
fn a_user_function_beats_a_built_in() {
    let script = "function length x\n  return \"mine\"\nend length\nput length(\"abc\")";
    assert_eq!(run(script), vec!["mine"]);
}

#[test]
fn parameter_functions() {
    let script = r#"
on captureArgs a b
  put paramCount() & ":" & param(1) & ":" & param(0) & ":" & params()
end captureArgs
captureArgs "x" "y" "z"
"#;
    assert_eq!(
        run(script),
        vec![r#"3:x:captureArgs:captureArgs "x","y","z""#]
    );
}

#[test]
fn the_params_is_the_handler_name_and_quoted_arguments_as_in_oxt() {
    // HND-22: a message handler's after a space, a function's in
    // parentheses; arguments are evaluated first (OXT-Beyond's Dictionary).
    let script = r#"
on demo
  put the params
end demo
function f a, b
  return the params
end f
demo
demo 1+1, "A", "Hello" && "world"
put f("red", "green")
"#;
    assert_eq!(
        run(script),
        vec![
            "demo",
            r#"demo "2","A","Hello world""#,
            r#"f("red","green")"#
        ]
    );
}

// ----- arithmetic commands ---------------------------------------------------

#[test]
fn arithmetic_commands() {
    let script = r#"
put 5 into n
add 3 to n
subtract 1 from n
multiply n by 2
divide n by 4
put n
"#;
    assert_eq!(run(script), vec!["3.5"]);
}

#[test]
fn arithmetic_on_a_chunk() {
    let script = "put \"1,2,3\" into s\nadd 1 to item 2 of s\nput s";
    assert_eq!(run(script), vec!["1,3,3"]);
}

#[test]
fn arithmetic_on_a_word_that_is_no_number_is_an_error() {
    // `add 1 to total` counts from 0 (OPR-7); `total + 1` is the word.
    assert!(run_err("put total + 1")
        .message
        .contains("Expected a number"));
}

// ----- delete ----------------------------------------------------------------

#[test]
fn deleting_chunks() {
    assert_eq!(
        run("put \"a b c\" into s\ndelete word 2 of s\nput s"),
        vec!["a c"]
    );
    assert_eq!(
        run("put \"a,b,c\" into s\ndelete last item of s\nput s"),
        vec!["a,b"]
    );
    assert_eq!(
        run("put \"a,b,c\" into s\ndelete item 1 of s\nput s"),
        vec!["b,c"]
    );
    assert_eq!(
        run("put \"x\" & return & \"y\" into s\ndelete line 1 of s\nput s"),
        vec!["y"]
    );
    assert_eq!(
        run("put \"hello\" into s\ndelete char 2 to 3 of s\nput s"),
        vec!["hlo"]
    );
    assert_eq!(
        run("put \"a b c\" into s\ndelete word 9 of s\nput s"),
        vec!["a b c"]
    );
    assert_eq!(
        run("put \"solo\" into s\ndelete word 1 of s\nput s"),
        vec![""]
    );
}

#[test]
fn deleting_a_chunk_of_a_chunk() {
    let script =
        "put \"a b\" & return & \"c d\" into s\ndelete word 1 of line 2 of s\nput line 2 of s";
    assert_eq!(run(script), vec!["d"]);
}

// ----- try, catch, throw -----------------------------------------------------

#[test]
fn catching_an_error() {
    let script = r#"
try
  put 1 / 0
catch e
  put "caught:" && e
end try
put "after"
"#;
    assert_eq!(run(script), vec!["caught: Can't divide by zero", "after"]);
}

#[test]
fn a_try_that_does_not_fail_skips_the_catch() {
    let script = "try\n  put \"ok\"\ncatch e\n  put \"bad\"\nend try";
    assert_eq!(run(script), vec!["ok"]);
}

#[test]
fn throw_and_catch() {
    let script = "try\n  throw \"boom\"\ncatch err\n  put err\nend try";
    assert_eq!(run(script), vec!["boom"]);
    assert_eq!(run_err("throw \"bad\"").message, "bad");
}

#[test]
fn an_error_in_a_called_handler_is_caught_by_the_caller() {
    let script = r#"
on inner
  put 1 / 0
end inner

on outer
  inner
  put "not reached"
end outer

try
  outer
catch e
  put "caught"
end try
"#;
    assert_eq!(run(script), vec!["caught"]);
}

#[test]
fn runaway_recursion_can_be_caught() {
    let script = "on loopy\n  loopy\nend loopy\ntry\n  loopy\ncatch e\n  put \"caught\"\nend try";
    assert_eq!(run(script), vec!["caught"]);
}

#[test]
fn leaving_a_loop_closes_its_try() {
    // If `exit repeat` left the try open, the division error below would be
    // caught by the stale catch block instead of escaping.
    let script = r#"
repeat 2 times
  try
    exit repeat
  catch e
    put "x"
  end try
end repeat
put 1 / 0
"#;
    assert_eq!(run_err(script).message, "Can't divide by zero");
}

#[test]
fn try_block_shape() {
    // A catch is optional now (CTL-14); an unclosed try still asks for more.
    assert_eq!(run("try\n  put 1\nend try"), vec!["1"]);
    assert!(run_err("try\n  put 1").incomplete);
    assert!(run_err("catch e").message.contains("Unexpected"));
}

// ----- semicolons ------------------------------------------------------------

#[test]
fn a_semicolon_separates_statements() {
    assert_eq!(run("put \"a\"; put \"b\""), vec!["a", "b"]);
    assert_eq!(run("put 1 into x; put x + 1"), vec!["2"]);
    assert_eq!(run("put \"a\";; put \"b\";"), vec!["a", "b"]);
}

#[test]
fn a_semicolon_inside_a_string_or_comment_is_not_a_separator() {
    assert_eq!(run("put \"a;b\""), vec!["a;b"]);
    assert_eq!(run("put \"a\" -- note; put \"b\""), vec!["a"]);
    assert_eq!(
        run("set the itemDelimiter to \";\"; put item 2 of \"a;b;c\""),
        vec!["b"]
    );
}

#[test]
fn blocks_and_handlers_fit_on_one_line() {
    assert_eq!(
        run("repeat 3 times; put \"hi\"; end repeat"),
        vec!["hi", "hi", "hi"]
    );
    assert_eq!(run("on greet; put \"hi\"; end greet; greet"), vec!["hi"]);
    assert_eq!(
        run("if 1 = 1 then; put \"yes\"; else; put \"no\"; end if"),
        vec!["yes"]
    );
    assert_eq!(
        run("repeat with i = 1 to 3; put i; end repeat"),
        vec!["1", "2", "3"]
    );
}

#[test]
fn errors_after_a_semicolon_point_at_the_right_place() {
    let err = run_err("put 1; put");
    assert_eq!((err.line, err.col), (Some(0), Some(10)));
    let err = run_err("put 1; put 1 / 0");
    assert_eq!(err.line, Some(0));
}

// ----- shell access ----------------------------------------------------------

#[test]
fn do_needs_a_known_shell() {
    assert!(run_err("do \"ls\" as klingon")
        .message
        .contains("Unknown language"));
    // Without `as`, the text is xTalk (DO-1), and `ls` is no command.
    assert!(run_err("do \"ls\"").message.contains("Can't understand"));
}

// ----- the message box (MSG-1, MSG-2) ------------------------------------------

#[test]
fn the_message_box_is_a_container() {
    // MSG-1: `msg`, `message box`, `the message`, ... hold what was put
    // last; MSG-2: putting into it shows the value, as a plain `put` does.
    let src = "put 5 into msg
put msg + 1
put \"x\" into the message box
put \" y\" after message box
put \">\" before msg
get the message
put \"hc\" into message
put it && the msg && msg window
if true then put \"z\" into msg window else put 1";
    assert_eq!(
        run(src),
        vec!["5", "6", "x", "x y", ">x y", "hc", ">x y hc hc", "z"]
    );
    // A bare `message` read is still a variable, so a parameter so named
    // works; and a field named "msg" is still a field.
    let src = "function f message
  return message & \"!\"
end f
put f(\"param\")
create field \"msg\"
put \"in field\" into field \"msg\"
put field \"msg\"";
    assert_eq!(run(src), vec!["param!", "in field"]);
}

// ----- the version and the interpreter (VER-1 to VER-3) -----------------------

#[test]
fn the_version_is_the_builds_own() {
    // VER-1: `the version` and the interpreter's version are this build's
    // (maintainer, 2026-12-05), also asked HyperCard's way (VER-3): the
    // year's two digits first (maintainer, 2026-12-10), with no ".0" fix
    // number, so 26.0.0-alpha.1 is 26.0-alpha.1.
    let full = env!("CARGO_PKG_VERSION");
    let (numbers, label) = full.split_once('-').unwrap_or((full, ""));
    let numbers = numbers.strip_suffix(".0").unwrap_or(numbers);
    let v = if label.is_empty() {
        numbers.to_string()
    } else {
        format!("{numbers}-{label}")
    };
    assert!(v.starts_with("26."), "{v}");
    let v = v.as_str();
    let src = "put the version
put the version of the interpreter
put the version of HyperCard
put the short version of hypercard
put the xionVersion";
    assert_eq!(run(src), vec![v, v, v, v, v]);
    // VER-2: its name, as OpenXION gives its own.
    let src = "put the name of the interpreter
put the interpreter
put the xionName";
    assert_eq!(run(src), vec!["libreXTalk"; 3]);
    // An object's own `version` property is untouched.
    let src = "create button \"B\"
set the version of button \"B\" to 7
put the version of button \"B\"";
    assert_eq!(run(src), vec!["7"]);
}

// ----- the platform, the processor, the environment (PLT-1 to PLT-3) ----------

#[test]
fn the_platform_is_what_the_engine_was_built_for() {
    let expected = if cfg!(target_os = "wasi") {
        "WASI"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else {
        "Unix"
    };
    assert_eq!(run("put the platform"), vec![expected]);
    // Compared without regard to case, like all text.
    let check = format!("put the platform is \"{}\"", expected.to_uppercase());
    assert_eq!(run(&check), vec!["true"]);
}

#[test]
fn the_processor_is_what_the_engine_was_built_for() {
    let expected = if cfg!(target_arch = "x86_64") {
        "X86_64"
    } else if cfg!(target_arch = "aarch64") {
        "Arm64"
    } else if cfg!(target_arch = "wasm32") {
        "JS"
    } else {
        std::env::consts::ARCH
    };
    assert_eq!(run("put the processor"), vec![expected]);
}

#[test]
fn the_environment_comes_from_the_host() {
    // The test host keeps the default: the headless engine.
    assert_eq!(run("put the environment"), vec!["command line"]);

    struct Page(Vec<String>);
    impl Host for Page {
        fn message(&mut self, text: &str) {
            self.0.push(text.to_string());
        }
        fn environment(&self) -> String {
            "browser".to_string()
        }
    }
    let mut page = Page(Vec::new());
    Interpreter::new()
        .run_source(
            "if the environment is \"browser\" then put \"in a page\"",
            &mut page,
        )
        .unwrap();
    assert_eq!(page.0, vec!["in a page"]);
}

#[test]
fn platform_information_is_read_only() {
    for name in ["platform", "processor", "environment"] {
        let err = run_err(&format!("set the {name} to \"x\""));
        assert!(err.message.contains("Can't set"), "{name}: {}", err.message);
    }
}

#[test]
fn a_library_can_choose_by_platform() {
    let script = r#"
function speakCommand
  if the platform is "macOS" then return "say"
  if the platform is "Linux" then return "espeak"
  return empty
end speakCommand
put speakCommand()
"#;
    let expected = if cfg!(target_os = "macos") {
        "say"
    } else if cfg!(target_os = "linux") {
        "espeak"
    } else {
        ""
    };
    assert_eq!(run(script), vec![expected]);
}

// ----- windows, step 2: resize, minimize, decorations, close requests ---------

#[test]
fn resizing_a_window_sends_resize_stack_with_sizes() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "set the rect of this stack to \"0,0,400,300\"\nset the script of this stack to \"on resizeStack w, h, ow, oh; put w & comma & h & comma & ow & comma & oh; end resizeStack\"",
            &mut host,
        )
        .unwrap();
    interp.resize_stack("stack id 1", "0,0,500,350").unwrap();
    interp.run(&mut host).unwrap();
    assert_eq!(host.out, vec!["500,350,400,300"]);
}

#[test]
fn a_window_is_dragged_only_within_its_stack_s_limits() {
    // WIN-20: minWidth, maxWidth, minHeight, and maxHeight keep a person's
    // resize within them; the dragged side gives way. Scripts set any rect.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "put the minWidth of this stack && the minHeight of this stack && the maxWidth of this stack && the maxHeight of this stack
set the rect of this stack to \"100,100,400,300\"
set the minWidth of this stack to 200
set the maxWidth of this stack to 350
set the minHeight of this stack to 150",
            &mut host,
        )
        .unwrap();
    let rect = |interp: &mut Interpreter, host: &mut Capture| {
        interp
            .run_source("put the rect of this stack", host)
            .unwrap();
        host.out.last().cloned().unwrap_or_default()
    };
    // The person drags the window to `to`; resizeStack runs; its rect.
    let drag = |interp: &mut Interpreter, host: &mut Capture, to: &str| {
        interp.resize_stack("stack id 1", to).unwrap();
        interp.run(host).unwrap();
        rect(interp, host)
    };
    // The right edge dragged too far in, then too far out.
    assert_eq!(
        drag(&mut interp, &mut host, "100,100,150,300"),
        "100,100,300,300"
    );
    assert_eq!(
        drag(&mut interp, &mut host, "100,100,900,300"),
        "100,100,450,300"
    );
    // The left and top edges: the right and bottom stay where they were.
    assert_eq!(
        drag(&mut interp, &mut host, "440,290,450,300"),
        "250,150,450,300"
    );
    // A script isn't limited; nor is a minimum larger than the maximum an
    // error: the maximum wins.
    interp
        .run_source(
            "set the rect of this stack to \"0,0,10,10\"\nset the minWidth of this stack to 500",
            &mut host,
        )
        .unwrap();
    assert_eq!(rect(&mut interp, &mut host), "0,0,10,10");
    assert_eq!(drag(&mut interp, &mut host, "0,0,20,200"), "0,0,350,200");
    assert_eq!(host.out[0], "0 0 65535 65535");
}

#[test]
fn minimizing_and_restoring_a_window() {
    // WIN-8: the iconic of a stack, iconifyStack and unIconifyStack.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "set the script of this stack to \"on iconifyStack; put iconified; end iconifyStack; on unIconifyStack; put restored; end unIconifyStack\"",
            &mut host,
        )
        .unwrap();
    interp.iconify_stack("stack id 1", true).unwrap();
    interp.run(&mut host).unwrap();
    interp
        .run_source("put the iconic of this stack", &mut host)
        .unwrap();
    // Minimizing twice does nothing more.
    interp.iconify_stack("stack id 1", true).unwrap();
    interp.run(&mut host).unwrap();
    interp.iconify_stack("stack id 1", false).unwrap();
    interp.run(&mut host).unwrap();
    interp
        .run_source("put the iconic of this stack", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["iconified", "true", "restored", "false"]);
    interp
        .run_source(
            "set the iconic of this stack to true\nput the iconic of this stack",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out.last().map(String::as_str), Some("true"));
}

#[test]
fn close_stack_request_can_refuse_to_close() {
    // WIN-9: a closeStackRequest handler that doesn't pass keeps the window open.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"
create stack "Doc"
set the script of stack "Doc" to "on closeStackRequest; put refused; end closeStackRequest; on closeStack; put closing; end closeStack"
"#,
            &mut host,
        )
        .unwrap();
    interp.close_stack("stack id 2").unwrap();
    interp.run(&mut host).unwrap();
    interp.run_source("put the openStacks", &mut host).unwrap();
    assert_eq!(host.out, vec!["refused", "Doc\nUntitled"]);
}

#[test]
fn close_stack_request_passed_on_lets_the_window_close() {
    // WIN-9: passing closeStackRequest lets the window close.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"
create stack "Doc"
set the script of stack "Doc" to "on closeStackRequest; put asked; pass closeStackRequest; end closeStackRequest; on closeStack; put closing; end closeStack"
"#,
            &mut host,
        )
        .unwrap();
    interp.close_stack("stack id 2").unwrap();
    interp.run(&mut host).unwrap();
    interp.run_source("put the openStacks", &mut host).unwrap();
    assert_eq!(host.out, vec!["asked", "closing", "Untitled"]);
}

#[test]
fn without_a_close_request_handler_the_window_closes() {
    // WIN-9: with no handler, the close goes ahead.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source("create stack \"Doc\"", &mut host)
        .unwrap();
    interp.close_stack("stack id 2").unwrap();
    interp.run(&mut host).unwrap();
    interp.run_source("put the openStacks", &mut host).unwrap();
    assert_eq!(host.out, vec!["Untitled"]);
}

#[test]
fn decorations_default_and_can_be_set() {
    // WIN-7: the decorations of a stack.
    let script = r#"
put the decorations of this stack
set the decorations of this stack to "title,close"
put the decorations of this stack
"#;
    assert_eq!(run(script), vec!["default", "title,close"]);
}

// ----- if ... then ... with else on the next line (CTL-7) ---------------------

#[test]
fn else_may_follow_on_the_next_line() {
    let script = r#"
if 1 = 2 then put "a"
else put "b"
if 1 = 1 then put "c"
else put "d"
if 1 = 2 then put "e"
else
  put "f"
  put "g"
end if
if 1 = 2 then put "h"
else if 2 = 2 then put "i"
else put "j"
put "after"
"#;
    assert_eq!(run(script), vec!["b", "c", "f", "g", "i", "after"]);
}

#[test]
fn else_on_the_next_line_works_in_scripts_with_semicolons() {
    let script = r#"
create button "Coin"
set the script of button "Coin" to "on mouseUp; if 1 = 2 then put heads; else put tails; end mouseUp"
send mouseUp to button "Coin"
"#;
    assert_eq!(run(script), vec!["tails"]);
}

// ----- the xTalk Standard Library (LIB-1 to LIB-5) ----------------------------

#[test]
fn library_functions_read_like_properties() {
    let out = run_informed(
        "put the systemAppearance\nput the sysAppearance\nput systemVersion()\nif the sysAppearance is \"DARK\" then put \"night\"",
    )
    .unwrap();
    assert_eq!(out, vec!["dark", "dark", "15.1", "night"]);
}

#[test]
fn a_host_that_does_not_know_gives_empty() {
    assert_eq!(run("put \"[\" & the systemAppearance & \"]\""), vec!["[]"]);
}

#[test]
fn a_script_s_own_handler_overrides_the_library() {
    let out = run_informed(
        "function systemAppearance\n  return \"blue gray\"\nend systemAppearance\nput the sysAppearance\nput the systemAppearance",
    )
    .unwrap();
    // sysAppearance (library) calls systemAppearance, which finds ours.
    assert_eq!(out, vec!["blue gray", "blue gray"]);
}

#[test]
fn an_object_s_handler_overrides_the_library_too() {
    let out = run_informed(
        "set the script of this card to \"function systemVersion; return 99; end systemVersion\"\nput the systemVersion",
    )
    .unwrap();
    assert_eq!(out, vec!["99"]);
}

#[test]
fn only_the_library_may_call_host_info() {
    let err = run_informed("put hostInfo(\"appearance\")").unwrap_err();
    assert!(err.message.contains("standard library"), "{}", err.message);
    let err =
        run_informed("function peek\n  return hostInfo(\"appearance\")\nend peek\nput peek()")
            .unwrap_err();
    assert!(err.message.contains("standard library"), "{}", err.message);
}

#[test]
fn loading_a_script_never_changes_the_library() {
    let mut interp = Interpreter::new();
    let mut host = Informed::default();
    interp
        .run_source(
            "function systemVersion\n  return 1\nend systemVersion",
            &mut host,
        )
        .unwrap();
    // Ours shadows the library's, but the library still has its own.
    assert!(interp
        .library_handlers()
        .iter()
        .any(|n| n == "systemVersion"));
    interp
        .run_source("put the systemVersion", &mut host)
        .unwrap();
    assert_eq!(host.0.out, vec!["1"]);
}

#[test]
fn a_bare_engine_has_no_library() {
    let mut interp = Interpreter::bare();
    let mut host = Informed::default();
    assert!(interp.library_handlers().is_empty());
    let err = interp
        .run_source("put the systemAppearance", &mut host)
        .unwrap_err();
    assert!(err.message.contains("Can't understand"), "{}", err.message);
    // The core language still works.
    interp.run_source("put 1 + 1", &mut host).unwrap();
    assert_eq!(host.0.out, vec!["2"]);
}

#[test]
fn the_library_does_the_go_menu_items() {
    let script = r#"
create card "Two"
create card "Three"
go first card
doMenu "Next"
put the short name of this card
doMenu "Last Card"
put the short name of this card
doMenu "Prev"
put the short name of this card
doMenu "New Card"
put the number of cards
doMenu "Nothing like this"
put "still here"
"#;
    assert_eq!(run(script), vec!["Two", "Three", "Two", "4", "still here"]);
}

#[test]
fn a_stack_s_own_do_menu_comes_before_the_library_s() {
    let script = r#"
create card "Two"
go first card
set the script of this stack to "on doMenu p; put mine && p; end doMenu"
doMenu "Next"
put the number of this card
"#;
    assert_eq!(run(script), vec!["mine Next", "1"]);
}

// ----- local and script locals (VAR-1, VAR-2) ---------------------------------

#[test]
fn a_declared_local_starts_empty_or_with_its_value() {
    let script = r#"
on demo
  local tName, tCount = 3
  put "[" & tName & "]" && tCount
  put tName                       -- empty, not its own name
end demo
demo
"#;
    assert_eq!(run(script), vec!["[] 3", ""]);
}

#[test]
fn locals_belong_to_one_call() {
    let script = r#"
on bump
  local n = 0
  add 1 to n
  put n
end bump
bump
bump
"#;
    assert_eq!(run(script), vec!["1", "1"]);
}

#[test]
fn script_locals_are_shared_by_an_object_s_handlers() {
    let script = r#"
create button "Counter"
set the script of button "Counter" to "local sCount = 10" & return & "on mouseUp; add 1 to sCount; put sCount; end mouseUp" & return & "on reset; put 0 into sCount; end reset"
send mouseUp to button "Counter"
send mouseUp to button "Counter"
send reset to button "Counter"
send mouseUp to button "Counter"
"#;
    assert_eq!(run(script), vec!["11", "12", "1"]);
}

#[test]
fn a_handler_s_own_local_hides_a_script_local() {
    let script = r#"
create button "B"
set the script of button "B" to "local sX = 1" & return & "on mouseUp; local sX = 5; put sX; end mouseUp" & return & "on peek; put sX; end peek"
send mouseUp to button "B"
send peek to button "B"
"#;
    assert_eq!(run(script), vec!["5", "1"]);
}

#[test]
fn an_object_script_may_hold_only_handlers_and_locals() {
    let err = run_err("create button \"B\"\nset the script of button \"B\" to \"put 1\"");
    assert!(
        err.message.contains("local and global declarations"),
        "{}",
        err.message
    );
    let err = run_err("create button \"B\"\nset the script of button \"B\" to \"local x = 1 + 1\"");
    assert!(
        err.message.contains("number or quoted text"),
        "{}",
        err.message
    );
}

// ----- repeat for each over text (CTL-8) --------------------------------------

#[test]
fn repeat_for_each_walks_lines_words_items_and_chars() {
    let script = r#"
put "a b" & return & "c" into tText
repeat for each line tLine in tText
  put "line:" & tLine
end repeat
repeat for each word w in "one  two"
  put w
end repeat
repeat for each item i in "x,y"
  put i
end repeat
put empty into tOut
repeat for each char c in "héllo"
  put c & "." after tOut
end repeat
put tOut
"#;
    assert_eq!(
        run(script),
        vec!["line:a b", "line:c", "one", "two", "x", "y", "h.é.l.l.o."]
    );
}

#[test]
fn repeat_for_each_takes_the_text_once() {
    let script = r#"
put "a,b,c" into t
set the itemDelimiter to ","
repeat for each item i in t
  put "z" into t
  if i is "b" then next repeat
  put i
end repeat
repeat for each line l in empty
  put "never"
end repeat
"#;
    assert_eq!(run(script), vec!["a", "c"]);
}

// ----- switch (CTL-9) ---------------------------------------------------------

#[test]
fn switch_picks_the_matching_case() {
    let script = r#"
on say pWord
  switch pWord
    case "hello"
      put "greeting"
      break
    case 2
      put "two"
      break
    default
      put "other:" && pWord
  end switch
end say
say "HELLO"
say 2.0
say "x"
"#;
    // Comparison is as `=`: case-insensitive text, numeric numbers.
    assert_eq!(run(script), vec!["greeting", "two", "other: x"]);
}

#[test]
fn cases_fall_through_until_break() {
    let script = r#"
on kind pDay
  switch pDay
    case "sat"
    case "sun"
      put "weekend"
      break
    case "fri"
      put "almost"
    default
      put "weekday"
  end switch
end kind
kind "sun"
kind "fri"
kind "mon"
"#;
    assert_eq!(run(script), vec!["weekend", "almost", "weekday", "weekday"]);
}

#[test]
fn a_switch_with_no_subject_tests_conditions() {
    let script = r#"
repeat with n = 1 to 3
  switch
    case n < 2
      put "small"
      break
    case n = 2
      put "two"
      exit repeat
    default
      put "big"
  end switch
end repeat
put "after"
"#;
    assert_eq!(run(script), vec!["small", "two", "after"]);
}

#[test]
fn break_leaves_a_switch_from_inside_try_and_nested_switches() {
    let script = r#"
switch "a"
  case "a"
    switch 1
      case 1
        put "inner"
        break
    end switch
    try
      put "in try"
      break
    catch e
    end try
    put "not reached"
end switch
try
  throw "caught"
catch e
  put e
end try
"#;
    assert_eq!(run(script), vec!["inner", "in try", "caught"]);
}

#[test]
fn switch_syntax_errors() {
    assert!(
        run_err("switch 1\n  case 1\n    put 1\n  default\n  default\nend switch")
            .message
            .contains("one 'default'")
    );
    assert!(run_err("switch 1\n  put 1\nend switch")
        .message
        .contains("Expected 'case'"));
    let err = run_err("switch 1\n  case 1\n");
    assert!(err.incomplete, "an unfinished switch asks for more lines");
}

#[test]
fn case_default_and_break_stay_ordinary_words_outside_a_switch() {
    let script = "on break\n  put \"my break\"\nend break\nput case\nbreak";
    assert_eq!(run(script), vec!["case", "my break"]);
}

// ----- messages sent later (TMR-1 to TMR-5) -----------------------------------

#[test]
fn send_in_delivers_the_message_later() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "set the script of this card to \"on ping; put pong; end ping\"\nsend ping to this card in 2 seconds\nput \"first\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["first", "pong"]);
    // The run slept until the message was due, about two seconds.
    let slept: Duration = host.slept.iter().sum();
    assert!(
        slept > Duration::from_millis(1900) && slept <= Duration::from_secs(2),
        "{slept:?}"
    );
}

#[test]
fn the_secs_and_the_millisecs_are_the_clock_functions() {
    // SYN-1: OpenXTalk's other names for `the seconds` and `the
    // milliseconds`, with `the` and as calls; `the second` stays an ordinal.
    let script = r#"
put the secs - the seconds <= 1
put the sec - the seconds <= 1
put secs() - seconds() <= 1
put the millisecs - the milliseconds <= 1000
put the millisec - the milliseconds <= 1000
put the millisecond - the milliseconds <= 1000
put millisecs() > 0
put the second word of "a b c"
put "secs" is among the lines of the functionNames
put the tick - the ticks <= 1
put 5 into sec
put char sec of "abcdef"
"#;
    let want: Vec<&str> = vec!["true"; 7]
        .into_iter()
        .chain(["b", "true", "true", "e"])
        .collect();
    assert_eq!(run(script), want);
}

#[test]
fn the_long_seconds_ticks_and_milliseconds_have_a_fraction() {
    // SYN-3, DAT-7: each spelling OXT-Beyond accepts (observed
    // 2026-12-23), written with six places at most, as it writes them.
    let script = r#"
put the long seconds - the seconds < 2
put the long secs - the seconds < 2
put the long sec - the seconds < 2
put the long ticks - the ticks < 2
put the long tick - the ticks < 2
put the long milliseconds - the milliseconds < 1000
put the long millisecs - the milliseconds < 1000
put the long millisec - the milliseconds < 1000
put the long millisecond - the milliseconds < 1000
set the itemDelimiter to "."
put the number of chars of item 2 of the long milliseconds <= 6
"#;
    assert_eq!(run(script), vec!["true"; 10]);
}

#[test]
fn every_time_unit_works_in_wait_and_in_send_in() {
    // SYN-2: each unit OpenXTalk accepts, the short and singular forms
    // too, means the same time after `wait` and after `send ... in`
    // (maintainer, 2026-12-23: these must keep working); microseconds are
    // libreXTalk's own.
    let units: &[(&str, f64)] = &[
        ("seconds", 1.0),
        ("second", 1.0),
        ("secs", 1.0),
        ("sec", 1.0),
        ("milliseconds", 0.001),
        ("millisecond", 0.001),
        ("millisecs", 0.001),
        ("millisec", 0.001),
        ("ms", 0.001),
        ("ticks", 1.0 / 60.0),
        ("tick", 1.0 / 60.0),
        // libreXTalk's own, to match `the microseconds`.
        ("microseconds", 0.000_001),
        ("microsecond", 0.000_001),
        ("microsecs", 0.000_001),
        ("microsec", 0.000_001),
    ];
    for (unit, size) in units {
        let host = run_full(&format!("wait 3 {unit}"));
        let want = Duration::from_secs_f64(3.0 * size);
        assert_eq!(host.slept, vec![want], "wait 3 {unit}");

        let mut interp = Interpreter::new();
        let mut host = Capture::default();
        interp
            .run_source(
                &format!(
                    "set the script of this card to \"on ping; put pong; end ping\"\nsend ping to this card in 3 {unit}\nsend \"ping\" to this card in 3 {unit}"
                ),
                &mut host,
            )
            .unwrap_or_else(|e| panic!("send ... in 3 {unit}: {}", e.message));
        assert_eq!(host.out, vec!["pong", "pong"], "send ... in 3 {unit}");
        let slept: Duration = host.slept.iter().sum();
        assert!(
            slept <= want && slept + Duration::from_millis(20) >= want,
            "send ... in 3 {unit}: slept {slept:?}, wanted {want:?}"
        );
    }
}

// ----- idle and the idleRate (IDL-1, IDL-2) -----------------------------------

#[test]
fn idle_goes_to_the_current_card_every_idle_rate_when_handled() {
    let mut interp = Interpreter::new();
    let mut host = Capture {
        idle: true,
        ..Capture::default()
    };
    interp
        .load("set the idleRate to 50\nset the script of this card to \"on idle; put idling; end idle\"")
        .unwrap();
    // Sent at once, then the run waits the idleRate for the next.
    match interp.run(&mut host).unwrap() {
        // About the idleRate: the test's clock is real time, so a little
        // of it has passed.
        Status::Idle(d) => assert!(
            d > Duration::from_millis(40) && d <= Duration::from_millis(50),
            "{d:?}"
        ),
        other => panic!("expected Idle, got {other:?}"),
    }
    assert_eq!(host.out, vec!["idling"]);
    // Too soon: nothing more.
    assert!(matches!(interp.run(&mut host).unwrap(), Status::Idle(_)));
    assert_eq!(host.out.len(), 1);
    // Once the time has passed, again.
    host.slept.push(Duration::from_millis(50));
    assert!(matches!(interp.run(&mut host).unwrap(), Status::Idle(_)));
    assert_eq!(host.out, vec!["idling", "idling"]);
}

#[test]
fn idle_is_not_sent_unheard_or_where_the_host_does_not_ask() {
    // Nothing handles it: the run finishes (no message flooding).
    let mut interp = Interpreter::new();
    let mut host = Capture {
        idle: true,
        ..Capture::default()
    };
    interp.load("put 1").unwrap();
    assert!(matches!(interp.run(&mut host).unwrap(), Status::Finished));
    // A host that doesn't ask (xt run): a handler doesn't keep it running.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .load("set the script of this card to \"on idle; put idling; end idle\"")
        .unwrap();
    assert!(matches!(interp.run(&mut host).unwrap(), Status::Finished));
    assert!(host.out.is_empty());
}

#[test]
fn the_idle_rate_and_the_idle_ticks() {
    let script = "put the idleRate\nput the idleTicks\nset the idleTicks to 30\nput the idleRate\nset the idleRate to 0\nput the idleRate";
    assert_eq!(run(script), vec!["200", "12", "500", "1"]);
    assert!(run_err("set the idleRate to \"soon\"")
        .message
        .contains("is a number"));
}

#[test]
fn run_reports_idle_until_a_timer_is_due() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .load("set the script of this card to \"on ping; put pong; end ping\"\nsend ping to this card in 60 ticks")
        .unwrap();
    match interp.run(&mut host).unwrap() {
        Status::Idle(d) => assert!(d > Duration::from_millis(900), "{d:?}"),
        other => panic!("expected Idle, got {other:?}"),
    }
    // While idle, events and new scripts are welcome.
    interp.load("put \"meanwhile\"").unwrap();
    assert!(matches!(interp.run(&mut host).unwrap(), Status::Idle(_)));
    assert_eq!(host.out, vec!["meanwhile"]);
}

#[test]
fn timers_fire_in_order_and_can_repeat() {
    let script = r#"
set the script of this card to "on tick n; put tick && n; if n < 3 then send (tick && n + 1) to me in 1 second; end tick" & return & "on other; put other; end other"
send "tick 1" to this card in 1 second
send other to this card in 1500 milliseconds
"#;
    assert_eq!(run(script), vec!["tick 1", "other", "tick 2", "tick 3"]);
}

#[test]
fn cancel_and_the_pending_messages() {
    let script = r#"
set the script of this card to "on ping; put pong; end ping"
send ping to this card in 5 seconds
put the result into tId
send ping to this card in 1 second
put the number of lines of the pendingMessages
put item 1 of line 2 of the pendingMessages is tId
put item 3 of line 1 of the pendingMessages
cancel tId
put the number of lines of the pendingMessages
cancel 999
"#;
    assert_eq!(run(script), vec!["2", "true", "ping", "1", "pong"]);
}

#[test]
fn send_passes_parameters_after_the_message_name() {
    let script = r#"
create button "B"
set the script of button "B" to "on greet pWho, pHow; put pHow && pWho; end greet"
send "greet Ada, warmly" to button "B"
send "greet " & quote & "Grace Hopper" & quote & ", kindly" to button "B" in 1 tick
"#;
    assert_eq!(run(script), vec!["warmly Ada", "kindly Grace Hopper"]);
}

#[test]
fn a_timer_for_a_deleted_object_is_dropped() {
    let script = r#"
create button "B"
set the script of button "B" to "on ping; put pong; end ping"
send ping to button "B" in 1 second
delete button "B"
put "done"
"#;
    assert_eq!(run(script), vec!["done"]);
}

// ----- do and value (DO-1, DO-2) ----------------------------------------------

#[test]
fn do_runs_statements_in_the_current_handler() {
    let script = r#"
on demo
  put 2 into x
  do "add 3 to x" & return & "put x * 10 into y"
  put x && y
end demo
demo
"#;
    assert_eq!(run(script), vec!["5 50"]);
}

#[test]
fn value_evaluates_an_expression_with_the_handler_s_variables() {
    let script = r#"
on demo n
  put 4 into x
  put value("x * n + 1")
  put value("word 2 of " & quote & "a b c" & quote)
end demo
demo 3
put value(1 + 1)
"#;
    assert_eq!(run(script), vec!["13", "b", "2"]);
}

#[test]
fn do_sees_me_and_globals_in_an_object_script() {
    let script = r#"
global gCount
put 1 into gCount
create button "B"
set the script of button "B" to "on mouseUp; global gCount; do " & quote & "add 1 to gCount; put the short name of me && gCount" & quote & "; end mouseUp"
send mouseUp to button "B"
put gCount
"#;
    assert_eq!(run(script), vec!["B 2", "2"]);
}

#[test]
fn errors_in_do_are_caught_and_the_variables_survive() {
    let script = r#"
on demo
  put "kept" into x
  try
    do "put 1 into y" & return & "throw boom"
  catch e
    put e && x && y
  end try
  try
    do "put (1 +"
  catch e
    put e contains "do has an error"
  end try
  try
    get value("1 2")
  catch e
    put e contains "value can't evaluate that"
  end try
end demo
demo
"#;
    assert_eq!(run(script), vec!["boom kept 1", "true", "true",]);
}

#[test]
fn do_can_t_define_handlers_and_return_ends_only_the_do() {
    let err = run_err("do \"on x\" & return & \"end x\"");
    assert!(
        err.message.contains("can't define handlers"),
        "{}",
        err.message
    );
    let script = r#"
on demo
  do "return 5"
  put "after:" && the result
end demo
demo
"#;
    assert_eq!(run(script), vec!["after: 5"]);
}

#[test]
fn the_prompt_keeps_variables_set_by_do() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source("do \"put 7 into z\"", &mut host).unwrap();
    interp.run_source("put z", &mut host).unwrap();
    // Even after an error inside do, the prompt's variables are kept.
    let _ = interp.run_source("put 8 into w\ndo \"throw oops\"", &mut host);
    interp.run_source("put w", &mut host).unwrap();
    assert_eq!(host.out, vec!["7", "8"]);
}

// ----- ^, block comments, and type checks (OPR-1, LEX-9, TYP-1) ---------------

#[test]
fn powers_bind_tighter_than_times_and_run_left_to_right() {
    let script = "put 2 ^ 10\nput 2 * 3 ^ 2\nput -2 ^ 2\nput 2 ^ 3 ^ 2\nput 9 ^ 0.5\nput (2 ^ -1)";
    assert_eq!(run(script), vec!["1024", "18", "4", "64", "3", "0.5"]);
    let err = run_err("put -8 ^ 0.5");
    assert!(err.message.contains("no number"), "{}", err.message);
}

#[test]
fn block_comments_may_sit_inside_a_line_or_span_lines() {
    let script = "put 1 /* one */ + 2\n/* a comment\nover lines */\nput \"a/*b\" -- not a comment in a string\nput 4";
    assert_eq!(run(script), vec!["3", "a/*b", "4"]);
    let err = crate::parse_script("put 1\n/* never closed\nput 2").unwrap_err();
    assert!(err.incomplete, "the prompt asks for more lines");
}

#[test]
fn values_can_be_checked_for_their_type() {
    let script = r##"
-- `&&` binds tighter than `is`, so each check is in parentheses.
put (3.5 is a number) && ("x" is a number) && (empty is a number)
put (3 is an integer) && (3.0 is an integer) && (3.5 is an integer)
put ("10,20" is a point) && ("10,20,30,40" is a rect) && ("1,2,3" is a point)
put ("TRUE" is a boolean) && ("yes" is a boolean)
put ("navy" is a color) && ("#F00" is a colour) && ("blurple" is a color)
put "x" is not a number
put a is a
"##;
    assert_eq!(
        run(script),
        vec![
            "true false false",
            "true true false",
            "true true false",
            "true false",
            "true true false",
            "true",
            "true"
        ]
    );
}

// ----- binary data (BIN-1 to BIN-7) -------------------------------------------

#[test]
fn text_encode_and_decode_choose_the_bytes() {
    let script = r#"
put textEncode("é", "UTF-8") into u
put the number of bytes in u
put textDecode(u, "UTF-8")
put the number of bytes in textEncode("é", "ISO-8859-1")
put the number of bytes in textEncode("hi", "UTF-16")
put textDecode(textEncode("€", "utf-16be"), "UTF-16BE")
"#;
    assert_eq!(run(script), vec!["2", "é", "1", "4", "€"]);
}

// ----- native standard-library functions (LIB-6) ------------------------------

#[test]
fn a_native_function_is_called_like_any_other() {
    let mut interp = Interpreter::new();
    interp.register_native("shout", |args: &[Value]| {
        Ok(Value::from(
            args.first()
                .map(|a| a.text().to_uppercase())
                .unwrap_or_default(),
        ))
    });
    let mut host = Capture::default();
    interp
        .run_source(
            "put shout(\"hi\")\nshout \"cmd\"\nput the result",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["HI", "CMD"]);
    // Listed with the engine's own (MED-1's sound helpers), sorted.
    assert_eq!(
        interp.native_functions(),
        vec!["shout", "xtSoundAsWav", "xtSoundKind"]
    );
}

#[test]
fn a_script_s_handler_overrides_a_native_function_and_errors_pass_through() {
    let mut interp = Interpreter::new();
    interp.register_native("check", |_: &[Value]| Err(XtError::new("native trouble")));
    let mut host = Capture::default();
    let err = interp.run_source("put check()", &mut host).unwrap_err();
    assert!(err.message.contains("native trouble"));
    interp
        .run_source(
            "function check\n  return \"mine\"\nend check\nput check()",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["mine"]);
}

// ----- user levels (ULV-1 to ULV-4) -------------------------------------------

#[test]
fn the_user_level_starts_at_the_host_s_ceiling_and_can_go_down_and_back() {
    assert_eq!(run_at(6, "put the userLevel").unwrap(), vec!["6"]);
    assert_eq!(run_at(5, "put the userLevel").unwrap(), vec!["5"]);
    let out = run_at(
        5,
        "set the userLevel to 2\nput the userLevel\nset the userLevel to 5\nput the userLevel",
    )
    .unwrap();
    assert_eq!(out, vec!["2", "5"]);
}

#[test]
fn a_script_can_t_raise_the_level_above_the_ceiling() {
    let err = run_at(5, "set the userLevel to 6").unwrap_err();
    assert!(
        err.message.contains("can't go above 5 (Scripting)"),
        "{}",
        err.message
    );
    let err = run_at(6, "set the userLevel to 7").unwrap_err();
    assert!(err.message.contains("1 to 6"), "{}", err.message);
}

#[cfg(unix)]
#[test]
fn shells_need_level_6_and_say_why() {
    let err = run_at(5, "put shell(\"echo hi\")").unwrap_err();
    assert!(
        err.message.contains("Shell commands need user level 6 (Advanced), and this program allows only up to level 5 (Scripting)"),
        "{}",
        err.message
    );
    let err = run_at(6, "set the userLevel to 4\ndo \"echo hi\" as shell").unwrap_err();
    assert!(
        err.message.contains("the userLevel is 4 (Authoring); if this stack is to be trusted with that, set the userLevel to 6"),
        "{}",
        err.message
    );
    assert_eq!(run_at(6, "put shell(\"echo hi\")").unwrap(), vec!["hi\n"]);
}

#[test]
fn the_view_tells_the_backend_the_level() {
    let mut interp = Interpreter::new();
    let mut host = Ceiling(Capture::default(), 5);
    interp
        .run_source("set the userLevel to 1", &mut host)
        .unwrap();
    let view = interp.view_with(&mut host).unwrap();
    assert_eq!(
        view.as_array()
            .and_then(|a| a.get("userLevel"))
            .map(|v| v.text().to_string())
            .as_deref(),
        Some("1")
    );
}

// ----- JavaScript (JS-1) -------------------------------------------------------

#[test]
fn do_as_javascript_puts_the_value_in_the_result() {
    let mut host = Js(Vec::new(), 6);
    Interpreter::new()
        .run_source(
            "do \"1 + 1\" as javascript\nput the result\ndo \"x\" as js\nput the result\ntry\n  do \"bad\" as javascript\ncatch e\n  put e\nend try",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.0, vec!["ran 1 + 1", "ran x", "JavaScript error: bad"]);
}

// ----- players and browsers (PRT-11) ------------------------------------------

#[test]
fn command_is_a_synonym_for_on() {
    // HND-13, as in LiveCode and OpenXTalk.
    let src = "command greet pName\n  put \"hi \" & pName\nend greet\ngreet \"Ada\"";
    assert_eq!(run(src), vec!["hi Ada"]);
    // A variable named command still works.
    assert_eq!(run("put 3 into command\nput command + 1"), vec!["4"]);
}

#[test]
fn livecode_line_continuation_and_wait_with_messages() {
    // LEX-10 and CTL-10, as in LiveCode and OpenXTalk.
    assert_eq!(run("put \"a\" & \\\n  \"b\""), vec!["ab"]);
    assert_eq!(run("wait 0 ticks with messages\nput 1"), vec!["1"]);
    // A backslash elsewhere is still not part of the language.
    assert!(crate::parse_script("put 1 \\ 2").is_err());
}

#[test]
fn an_imported_stack_keeps_scripts_it_cant_compile_and_notes_them() {
    // OXT-6: the stack opens; the script's text is kept; the result says why.
    let mut interp = Interpreter::new();
    let mut tree = interp.export_stack("stack id 1").unwrap();
    tree.imported = true;
    tree.script = "on mouseUp\n  put (1 + ) into frobnicate\nend mouseUp".to_string();
    tree.id = 77;
    let reference = interp.import_stack(&tree).unwrap();
    let mut host = Capture::default();
    interp
        .run_source(&format!("put the script of {reference}"), &mut host)
        .unwrap();
    assert!(host.out[0].contains("frobnicate"));
    // Not imported (a saved copy of one, say): it opens too (OXT-18).
    tree.imported = false;
    tree.id = 78;
    assert!(interp.import_stack(&tree).is_ok());
}

#[test]
fn lines_outside_an_imported_script_s_handlers_are_ignored() {
    // OXT-15, as in OpenXTalk: the handlers run, and the text is whole.
    let mut interp = Interpreter::new();
    let mut tree = interp.export_stack("stack id 1").unwrap();
    tree.imported = true;
    tree.id = 77;
    tree.script =
        "NULL VALUE\n#on closeWindow\n  save\nend closeWindow\non hello\n  put \"hi\"\nend hello"
            .to_string();
    let reference = interp.import_stack(&tree).unwrap();
    let mut host = Capture::default();
    let script = format!("send \"hello\" to {reference}\nput line 1 of the script of {reference}");
    interp.run_source(&script, &mut host).unwrap();
    assert_eq!(host.out, vec!["hi", "NULL VALUE"]);
}

#[test]
fn more_livecode_forms_from_real_stacks() {
    // OPR-2: begins with, ends with; FN-1: len.
    assert_eq!(
        run("put \"rgb(1,2,3)\" begins with \"RGB(\"\nput \"notes.txt\" ends with \".md\"\nput len(\"abc\")"),
        vec!["true", "false", "3"]
    );
    // OPR-3: is [not] among the items|words|lines|chars of.
    assert_eq!(
        run("put \"b\" is among the items of \"a,b,c\"\nput \"x\" is not among the words of \"a x\"\nput \"Two\" is among the lines of (\"one\" & return & \"two\")"),
        vec!["true", "false", "true"]
    );
    // CTL-11: a bare repeat repeats forever.
    assert_eq!(
        run("put 0 into n\nrepeat\n  add 1 to n\n  if n = 3 then exit repeat\nend repeat\nput n"),
        vec!["3"]
    );
    // SET-1: a comma list as the value of set.
    assert_eq!(
        run("create button\nput 10 into r\nset the rect of button 1 to 0, 0, r, (r * 2)\nput the rect of button 1"),
        vec!["0,0,10,20"]
    );
}

#[test]
fn start_using_stack_adds_a_library_to_the_message_path() {
    // LIB-7: after the object chain, before the standard library.
    let src = r#"
create stack "Lib"
set the script of stack "Lib" to "on libraryStack" & return & "put " & quote & "loaded" & quote & return & "end libraryStack" & return & "function greet p" & return & "return " & quote & "hi " & quote & " & p" & return & "end greet"
create stack "Main"
start using stack "Lib"
put greet("Ada")
put the stacksInUse
stop using stack "Lib"
try
  put greet("Ada")
catch e
  put "gone"
end try
"#;
    assert_eq!(run(src), vec!["loaded", "hi Ada", "Lib", "gone"]);
    // TL-1: choose ... tool and the tool.
    assert_eq!(
        run("put the tool\nchoose pointer tool\nput the tool"),
        vec!["browse tool", "pointer tool"]
    );
}

#[test]
fn choosing_another_tool_sends_new_tool() {
    // EDM-1: to the object whose script chose, and only for a change.
    let src = r#"
create button "B"
set the script of button "B" to "on go; choose pointer tool; choose pointer tool; set the tool to browse; end go" & return & "on newTool pTool; put pTool && the short name of me; end newTool"
send "go" to button "B"
lock messages
choose pointer tool
put the tool
"#;
    assert_eq!(run(src), vec!["pointer B", "browse B", "pointer tool"]);
}

#[test]
fn double_slash_comments_are_like_double_dash() {
    // LEX-11 (maintainer, 2026-11-29): `//` is a single-line comment,
    // equivalent to `--`; `--` stays the canonical form.
    assert_eq!(
        run("put 6 / 2 // half\n// a whole-line comment\nput 1 -- also"),
        vec!["3", "1"]
    );
    assert_eq!(run("put \"a//b\""), vec!["a//b"]);
}

#[test]
fn livecode_forms_survey_batch_two() {
    // OPR-4: is within.
    assert_eq!(
        run("put \"5,5\" is within \"0,0,10,10\"\nput \"10,5\" is not within \"0,0,10,10\""),
        vec!["true", "true"]
    );
    // HND-15: a space before a call's parenthesis, outside space-style
    // arguments; space-style arguments keep their meaning.
    assert_eq!(
        run("function twice x\n  return x * 2\nend twice\nget twice (21)\nput it\non show2 a, b\n  put a & \"/\" & b\nend show2\nshow2 x (1 + 1)"),
        vec!["42", "x/2"]
    );
    // CHK-11: on as a preposition; EXP-7: a property without `the`.
    assert_eq!(
        run("create button \"B\"\nput the number of buttons on this card\nset the loc of button \"B\" to 40,40\nput loc of button \"B\"\nput number of words of \"a b c\""),
        vec!["1", "40,40", "3"]
    );
    // OBJ-21: cd fld and bg btn; DLG-6: ask password.
    let mut host = Capture::default();
    Interpreter::new()
        .run_source("create field \"F\"\nput \"hi\" into cd fld \"F\"\nput cd fld \"F\"\nask password clear \"Code?\" with \"x\"\nput it", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["hi", "x"]);
}

#[test]
fn an_imported_stack_leaves_out_values_it_cant_keep() {
    // OXT-10: an unknown color in another program's stack is noted, not
    // fatal; in libreXTalk's own file it is still an error.
    let mut interp = Interpreter::new();
    let mut tree = interp.export_stack("stack id 1").unwrap();
    tree.children[0]
        .props
        .push(("backcolor".into(), Value::from("Aquamarine9")));
    tree.imported = true;
    tree.id = 70;
    let reference = interp.import_stack(&tree).unwrap();
    let mut host = Capture::default();
    interp
        .run_source(&format!("put the short name of {reference}"), &mut host)
        .unwrap();
    tree.imported = false;
    tree.id = 71;
    assert!(interp
        .import_stack(&tree)
        .unwrap_err()
        .message
        .contains("Aquamarine9"));
}

#[test]
fn reference_parameters_give_their_value_back() {
    // HND-16: `@p` copies the caller's variable in and back out.
    let src = "on addOne @pCount, pOther
  add 1 to pCount
  put 99 into pOther
end addOne
function grow @pList
  put \"!\" after pList
  return the length of pList
end grow
put 5 into n
put 1 into m
addOne n, m
put n && m
put \"ab\" into t
put grow(t) && t
addOne 7
put \"no variable is fine\"";
    assert_eq!(run(src), vec!["6 1", "3 ab!", "no variable is fine"]);
}

#[test]
fn try_without_catch_and_finally() {
    // CTL-14: catch and finally are optional.
    let src = "try
  throw \"ignored\"
end try
put \"after\"
try
  put 1
finally
  put \"cleanup\"
end try
try
  throw \"bad\"
catch e
  put \"caught\" && e
finally
  put \"done\"
end try";
    assert_eq!(
        run(src),
        vec!["after", "1", "cleanup", "caught bad", "done"]
    );
}

#[test]
fn repeat_with_step() {
    // CTL-15
    let src = "put empty into a
repeat with i = 1 to 9 step 2
  put i & \",\" after a
end repeat
put a
put empty into a
repeat with i = 10 down to 0 step -5
  put i & \",\" after a
end repeat
put a
put empty into a
repeat with i = 10 down to 4 step 3
  put i & \",\" after a
end repeat
put a
put empty into a
repeat with i = 0 to 1 step 0.25
  if i = 0.5 then next repeat
  put i & \",\" after a
end repeat
put a";
    assert_eq!(
        run(src),
        vec!["1,3,5,7,9,", "10,5,0,", "10,7,4,", "0,0.25,0.75,1,"]
    );
}

#[test]
fn a_command_with_a_negative_first_argument() {
    // HND-17: a space, then a minus stuck to a number or name.
    let src = "on setHome a, b
  put a + b
end setHome
put 7 into L
setHome -100,50
setHome -L,1
put L - 1
put L -1";
    assert_eq!(run(src), vec!["-50", "-6", "6", "6"]);
}

#[test]
fn the_before_parentheses_and_a_property_without_of() {
    // EXP-8, EXP-9
    let src = "create button \"b\"
set the rect of button \"b\" to \"10,20,110,60\"
put the (top of button \"b\") + 5
put the enabled btn \"b\"
put the visible button \"b\" = false
put the (word 2 of \"a b c\")";
    assert_eq!(run(src), vec!["25", "true", "false", "b"]);
}

#[test]
fn do_in_a_widget_and_create_folder_need_a_host() {
    // JS-2, URL-5: the test host has neither.
    assert!(!run_err("create button \"b\"\ndo \"1\" in widget \"b\"")
        .message
        .is_empty());
    // URL-10: a folder that can't be made is in the result, as in OpenXTalk.
    assert_eq!(
        run("create folder \"x\"\nput the result"),
        vec!["can't create that directory"]
    );
}

#[test]
fn a_block_if_closed_by_a_one_line_else() {
    // CTL-16
    let src = "put 0 into n
repeat
  if n < 3 then
    add 1 to n
  else exit repeat
end repeat
put n
if n = 1 then
  put \"one\"
else if n = 3 then
  put \"three\"
else put \"other\"
if n = 3 then
  put \"a\"
else if n = 4 then put \"b\"
end if
put \"done\"";
    assert_eq!(run(src), vec!["3", "three", "a", "done"]);
}

#[test]
fn hypercard_if_forms() {
    // CTL-19: `then` after a comment line; CTL-20: `if a then if b then`
    // with a block owning the `end if`; CTL-21: a repeat block after `then`
    // or `else`. All from real HyperCard stacks (MHC survey, 2026-12-05).
    let src = "function onNext x
  if x
  -- a comment line
  then
    return \"yes\"
  end if
  return \"no\"
end onNext
function both a, b
  put \"none\" into r
  if a then if b then
    put \"both\" into r
    put r & \"!\" into r
  end if
  return r
end both
function voice w
  put empty into r
  if w is \"k\" then put \"kathy\" into r
  else if w is \"f\" then put \"fred\" into r
  else repeat with i = 1 to 3
    put i after r
  end repeat
  return r
end voice
put onNext(true) && onNext(false)
put both(true, true) && both(true, false) && both(false, true)
put voice(\"k\") && voice(\"f\") && voice(\"x\")
if true then repeat 2 times
  put \"rep\"
end repeat
put \"after\"";
    assert_eq!(
        run(src),
        [
            "yes no",
            "both! none none",
            "kathy fred 123",
            "rep",
            "rep",
            "after"
        ]
    );
    // A try block still needs its own lines.
    assert!(run_err("if true then try")
        .message
        .contains("its own lines"));
}

#[test]
fn slips_real_stacks_contain_are_read() {
    // TOL-1 to TOL-10: lenient reading, the switch a strict mode would
    // turn off (CLAUDE.md 5.7).
    let src = "create card \"cd7\"
go to card 1
put 7 into n
go to card \"cd\" & n
put the short name of this card
create button \"b\"
put the short name the owner of button \"b\"
put the the short name of button \"b\"
set the cX of of button \"b\" to 3
put the cX of button \"b\"
put \"x\" to tY
put tY
create field \"f\"
put \"abc\" into the field \"f\"
put the field \"f\"
put the max(1, 5)
create button \"c\"
put the long id of button \"c\" into tObj
if there is a tObj then put \"there\"
set the cDrop[\"color\"] of button \"c\" to \"red\"
put cDrop[\"color\"] of button \"c\"
visual effect open iris
visual effect \"reveal right\"
unlock screen with push right very fast
answer info \"Done\"";
    assert_eq!(
        run(src),
        vec!["cd7", "cd7", "b", "3", "x", "abc", "5", "there", "red"]
    );
}

#[test]
fn private_handlers_are_read() {
    // HND-19: `private command` and `private function`, called as usual.
    let src = "private command greet pName\n  put \"hi\" && pName\nend greet\nprivate function twice x\n  return x * 2\nend twice\ngreet \"Ada\"\nput twice(21)";
    assert_eq!(run(src), vec!["hi Ada", "42"]);
    // Inside an object's script too.
    let src = "create button \"B\"\nset the script of button \"B\" to \"private function f\" & return & \"return 7\" & return & \"end f\" & return & \"on mouseUp\" & return & \"put f()\" & return & \"end mouseUp\"\nsend \"mouseUp\" to button \"B\"";
    assert_eq!(run(src), vec!["7"]);
    // `private` alone is still an ordinary word.
    assert_eq!(run("put \"x\" into private\nput private"), vec!["x"]);
}

#[test]
fn names_may_hold_symbols_and_question_marks() {
    // LEX-13: `∆x`, `tDone?`, `isImage?()`.
    let src = "function isImage?\n  return true\nend isImage?\nput 3 into ∆x\nput isImage?() into tDone?\nput ∆x && tDone?";
    assert_eq!(run(src), vec!["3 true"]);
    // `≠` is still not-equal, and `¬` still continues a line.
    assert_eq!(run("put (1 ≠ 2) ¬\n  & \"!\""), vec!["true!"]);
}

#[test]
fn local_lists_may_end_with_a_comma() {
    // VAR-3: a comma left at the end of a `local` line.
    let src = "on tryIt\n  local a, b,\n  put 1 into a\n  put a & b\nend tryIt\ntryIt";
    assert_eq!(run(src), vec!["1"]);
}

#[test]
fn num_counts_like_number() {
    // EXP-11: `num` for `number` where it counts.
    let src = "create button \"A\"\ncreate button \"B\"\nput the num of words of \"a b c\"\nput num of lines of (\"x\" & return & \"y\")\nput the num of buttons\nput \"7\" into num\nput num";
    assert_eq!(run(src), vec!["3", "2", "2", "7"]);
}

#[test]
fn any_property_reads_without_the_before_an_object() {
    // EXP-10: a custom property without `the`, when an object follows `of`.
    let src = "create button \"B\"\nset the thumbPos of button \"B\" to 12\nput thumbPos of button \"B\"\nput thumbPos of button \"B\" + 1";
    assert_eq!(run(src), vec!["12", "13"]);
    // An index is still an index, and `it` still a variable.
    let src = "create field \"F\"\nput \"a b\" & return & \"c d\" into field \"F\"\nput 2 into i\nput line i of field \"F\"\nput word 1 to i of line 1 of field \"F\"\nput \"x,y\" into it\nput item 2 of it";
    assert_eq!(run(src), vec!["c d", "a b", "y"]);
    // `sb` and `sbs` for scrollbars.
    let src = "create scrollbar \"S\"\nput the short name of sb 1\nput the number of sbs";
    assert_eq!(run(src), vec!["S", "1"]);
}

#[test]
fn if_conditions_compare_comma_lists() {
    // OPR-5: in an `if` condition, a comma list is one value.
    let src = "put \"0,0,0\" into tColor\nif tColor is 0,0,0 then put \"black\"\nif 5,5 is within 0,0,10,10 then put \"in\"\nif tColor is not 1,1,1 then put \"not white\"";
    assert_eq!(run(src), vec!["black", "in", "not white"]);
    // Inside parentheses and argument lists, commas still separate.
    let src = "function two a, b\n  return a & \"+\" & b\nend two\nif two(1 is 1, 2) is \"true+2\" then put \"args\"\nif max(3, 9) is 9 then put \"max\"";
    assert_eq!(run(src), vec!["args", "max"]);
}

#[test]
fn filter_keeps_or_drops_matching_lines() {
    // FLT-1: wildcard patterns over lines (or items), into the same or
    // another container.
    let src = "put \"apple\" & return & \"Banana\" & return & \"cherry\" & return & \"avocado\" into t\nfilter t with \"a*\"\nput t\nput \"apple,banana,cherry\" into u\nfilter items of u without \"*an*\" into v\nput v\nput u\nput \"cat\" & return & \"cut\" & return & \"coat\" into w\nfilter lines of w matching wildcard pattern \"c?t\"\nput w\nput \"x1\" & return & \"y2\" & return & \"x3\" into z\nfilter z not matching \"[xz]*\"\nput z";
    assert_eq!(
        run(src),
        vec![
            "apple\navocado",
            "apple,cherry",
            "apple,banana,cherry",
            "cat\ncut",
            "y2"
        ]
    );
    // Case is ignored unless the caseSensitive is true; a handler named
    // filter still works.
    let src = "put \"Ant\" & return & \"bee\" into t\nfilter t with \"a*\"\nput t\nput \"Ant\" & return & \"ant\" into t\nset the caseSensitive to true\nfilter t with \"a*\"\nput t\non filter x\n  put \"handler\" && x\nend filter\nfilter 3";
    assert_eq!(run(src), vec!["Ant", "ant", "handler 3"]);
}

#[test]
fn constants_read_as_their_values() {
    // CST-1: script-wide and per-handler constants.
    let src = "constant kGreeting = \"Hello\", kMax = 3\non report\n  constant kLocal = -2\n  put kGreeting && kMax && kLocal\nend report\nreport\nput kLocal\nconstant kTab = tab\nput length(kTab)";
    assert_eq!(run(src), vec!["Hello 3 -2", "kLocal", "1"]);
    // In an object's script.
    let src = "create button \"B\"\nset the script of button \"B\" to \"constant kWord = 7\" & return & \"on mouseUp\" & return & \"put kWord * 2\" & return & \"end mouseUp\"\nsend \"mouseUp\" to button \"B\"";
    assert_eq!(run(src), vec!["14"]);
    // A constant can't be changed.
    let e = Interpreter::new()
        .run_source(
            "constant kMax = 3\nput 4 into kMax",
            &mut Capture::default(),
        )
        .unwrap_err();
    assert!(e.message.contains("constant"), "{}", e.message);
}

// ----- quick fixes from the collection survey ------

#[test]
fn a_language_can_be_named_in_quotes() {
    // DO-4: `do x as "AppleScript"`; an unknown name is still an error.
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let err = interp
        .run_source("do \"x\" as \"VBScript\"", &mut host)
        .unwrap_err();
    assert!(err.message.contains("Unknown language"), "{}", err.message);
    // Read as bash, then refused by a host that allows no shell.
    let err = interp
        .run_source("do \"echo hi\" as \"Bash\"", &mut Silent)
        .unwrap_err();
    assert!(!err.message.contains("Unknown language"), "{}", err.message);
}

#[test]
fn among_the_keys_and_lenient_slips() {
    // OPR-6, TOL-11, TOL-2 for set, OBJ-21 after an ordinal, TOL-7 for
    // elements.
    let out = run(r#"
put {"a":1} into t
put "a" is among the keys of t
put "b" is not among the keys of t
put empty into e
if e not empty then put "full" else put "empty"
create field "f"
create field "h"
set the scroll fld "f" to 10
put the scroll of fld "f"
set name of last cd field to "g"
put the short name of fld 2
put {} into s
if there is not a s["x"] then put "none"
put the long id of this card into s["x"]
if there is a s["x"] then put "found"
"#);
    assert_eq!(
        out,
        vec!["true", "true", "empty", "10", "g", "none", "found"]
    );
}

#[test]
fn a_stray_comment_end_and_a_comma_list_after_do() {
    // TOL-12, DO-5: both from a stack made in OpenXTalk Beyond.
    let out = run(r#"
*/
put 6 * 2 / 3
do "put " & quote & 1, 2, 3 & quote
"#);
    assert_eq!(out, vec!["4", "1,2,3"]);
    // Between an object's handlers too, but not inside one.
    let script = |text: &str| {
        Interpreter::new().run_source(
            &format!("create button \"b\"\nset the script of button 1 to \"{text}\""),
            &mut Silent,
        )
    };
    assert!(script("on a; end a; */; on b; end b").is_ok());
    assert!(script("on a; */; end a").is_err());
}

#[test]
fn a_global_outside_the_handlers_is_for_those_below() {
    // VAR-4. A parameter or a handler's own local hides it.
    let out = run(r#"
put "on before; put gA; end before" & return into s
put "global gA, gB" & return after s
put "on a; put 5 into gA; end a" & return after s
put "on b; add 1 to gA; put gA; end b" & return after s
put "on c gA; put gA; end c" & return after s
put "on d; local gA; put gA & 0; end d" after s
create button "x"
set the script of button 1 to s
send "a" to button 1
send "b" to button 1
send "c 9" to button 1
send "d" to button 1
send "before" to button 1
global gA
put gA
"#);
    assert_eq!(out, vec!["6", "9", "0", "gA", "6"]);
}

// ----- styled text (STY-1 to STY-5) ------

#[test]
fn format_works_like_printf() {
    // FMT-1, with the examples of OpenXTalk's dictionary.
    for (args, want) in [
        (
            r#""%3s|%03s|%-3s|%s", "H", "H", "H", "Hello""#,
            "  H|00H|H  |Hello",
        ),
        (r#""%2c%c", 65, 66"#, " AB"),
        (
            r#""%2d %d %d %05d %+d", 2.3, 2.5, -2.5, -42, 7"#,
            " 2 3 -3 -0042 +7",
        ),
        (
            r#""%3o %4x %X %u", 10.7, 30.3, 30.3, -1"#,
            " 13   1e 1E 4294967295",
        ),
        (
            r#""%.2f %f %7.1f", 2.345, 1, 3.14159"#,
            "2.35 1.000000     3.1",
        ),
        (
            r#""%1.3e %3.2e %.1E", 865.3, 232.4, 0.00012"#,
            "8.653e+02 2.32e+02 1.2E-04",
        ),
        (r#""%g %g %g", 1.5, 1000000, 0.0001"#, "1.5 1e+06 0.0001"),
        (r#""100%%\ta\\b\x41\101\n.""#, "100%\ta\\bAA\n."),
        (r#""say \"%s\" now", "hi""#, "say \"hi\" now"),
    ] {
        assert_eq!(run(&format!("put format({args})")), [want], "{args}");
    }
    assert!(run_err("put format(\"%d\")").message.contains("no value"));
    assert!(run_err("put format(\"%q\", 1)").message.contains("%"));
    // A backslash is an ordinary character in other text.
    assert_eq!(run("put \"a\\\" && \"b\""), ["a\\ b"]);
}

#[test]
fn a_button_s_text_is_read_and_changed_like_a_field_s() {
    // BTN-3, as observed in OpenXTalk.
    let out = run("create button \"Edit\"
set the text of button 1 to \"Cut\" & return & \"Copy\" & return & \"Paste\"
put \"X\" into menuItem 2 of btn \"Edit\"
put \"Y\" into line 3 of btn \"Edit\"
put \"Z\" after btn \"Edit\"
put btn 1
put menuItem 1 of btn \"Edit\" && the number of lines of btn 1
disable menuItem 1 of button \"Edit\"
put line 1 of btn 1
create stack \"Other\"
put 1 into i
enable menuItem i + 0 of btn \"Edit\" of stack \"Untitled\"
put line 1 of btn 1 of stack \"Untitled\"");
    assert_eq!(out, ["Cut\nX\nYZ", "Cut 3", "(Cut", "Cut"]);
}

#[test]
fn an_else_if_on_one_line_may_end_the_if() {
    // CTL-18: both ways work, OpenXTalk's without `end if` and ours with.
    let out = run("function nuts x, u
  if x < 0 then return \"NA\"
  else
    if u is \"points\" then
      return x
    else if u is \"cms\" then return x * 2
  else if u is \"inches\" then return x * 3
end if
end nuts
on ours x
  if x is 1 then
    put \"one\"
  else if x is 2 then put \"two\"
  end if
  put \"after\"
end ours x
on theirs x
  if x is 1 then
    put \"one\"
  else if x is 2 then put \"two\"
  put \"after\"
end theirs
on nested x
  if x is 1 then
    put \"one\"
  else if x is 2 then
    if 1 is 2 then
      put \"no\"
    else put \"two\"
  end if
end nested
put nuts(-1, \"cms\") && nuts(4, \"points\") && nuts(4, \"cms\") && nuts(4, \"inches\")
ours 2
theirs 2
theirs 3
nested 2");
    assert_eq!(
        out,
        ["NA 4 8 12", "two", "after", "two", "after", "after", "two"]
    );
}

#[test]
fn a_library_passes_a_message_on() {
    // LIB-7: it used to find itself again, forever.
    let out = run(r#"create stack "A"
create stack "B"
set the script of stack "A" to "on hello; put 1; pass hello; end hello"
set the script of stack "B" to "on hello; put 2; pass hello; end hello"
start using stack "A"
start using stack "B"
create stack "Other"
go stack "Other"
hello
put "end""#);
    assert_eq!(out, ["2", "1", "end"]);
}

#[test]
fn scripts_go_to_the_front_and_the_back_of_the_message_path() {
    // LIB-8
    let out = run(r#"create button "Front"
create button "Back"
create button "B"
set the script of button "Front" to "on hello; put 1 && the short name of the target; pass hello; end hello"
set the script of button "Back" to "on hello; put 4; end hello"
set the script of button "B" to "on hello; put 2; pass hello; end hello"
insert script of button "Front" into front
insert the script of button "Back" into back
send "hello" to button "B"
put the frontScripts is the long id of button "Front"
remove the script of button "Front" from front
remove script of button "Back" from back
send "hello" to button "B"
put the number of lines of the frontScripts && the number of lines of the backScripts
-- The same object twice on the path, and the latest first.
set the script of this card to "on hello; put 3; pass hello; end hello"
insert script of button "Back" into back
insert script of this card into front
insert script of button "Front" into front
send "hello" to button "B"
delete button "Front"
put the number of lines of the frontScripts"#);
    assert_eq!(
        out,
        ["1 B", "2", "4", "true", "2", "0 0", "1 B", "3", "2", "3", "4", "1"]
    );
}

#[test]
fn quit_stops_every_script() {
    // QIT-1: nothing after it runs, in the handler or in its caller; the
    // host is asked to end the program. An exit code must be a number.
    let out = run(r#"on stopHere
  put "before"
  quit 3
  put "after, in the handler"
end stopHere
stopHere
put "after, in the caller""#);
    assert_eq!(out, ["before"]);
    let out = run("try\n  quit \"soon\"\ncatch e\n  put e\nend try");
    assert_eq!(
        out,
        ["quit takes a whole number as its exit code, not \"soon\""]
    );
}

#[test]
fn a_stack_can_have_a_version_of_its_own() {
    // VER-4: its scripts, and its substacks', see its compatibleVersion as
    // `the version`, and as `the version of HyperCard`; the interpreter's
    // stays this build's, and so does a script outside the stack.
    let out = run(r#"set the compatibleVersion of this stack to "5.0"
create button "B"
set the script of button "B" to "on mouseUp" & return & "put the version && the version of HyperCard && (the version of the interpreter is the xionVersion)" & return & "end mouseUp"
send "mouseUp" to button "B"
put the version is the xionVersion
set the compatibleVersion of this stack to empty
send "mouseUp" to button "B""#);
    assert_eq!(out[0], "5.0 5.0 true");
    assert_eq!(out[1], "true");
    assert!(out[2].starts_with("26."), "{}", out[2]);
}

#[test]
fn the_ides_settings_are_remembered_and_checked() {
    // SET-5: MetaCard's and LiveCode's settings, with their defaults; a
    // choice is kept as the Dictionary writes it; `do` sets them as
    // MetaCard's preferences do.
    let out = run(
        r#"put the lookAndFeel && "|" && the raisePalettes && the pointerFocus && the stackFileVersion && the backdrop && the selectionHandleColor
set the lookAndFeel to "motif"
set the raisePalettes to FALSE
set the backdrop to "black"
put the lookAndFeel && the raisePalettes && the backdrop
do "set the" && "emacsKeyBindings" && "to true"
put the emacsKeyBindings
try
  set the lookAndFeel to "Aqua"
catch e
  put e
end try
try
  set the stackFileVersion to 9
catch e
  put e
end try"#,
    );
    assert_eq!(
        out,
        [
            "Appearance Manager | true true 8.1 none 0,0,0",
            "Motif false black",
            "true",
            "The lookAndFeel is one of Appearance Manager, Macintosh, Motif, Windows 95, not \"Aqua\"",
            "The stackFileVersion is one of 2.4, 2.7, 5.5, 7.0, 8.0, 8.1, not \"9\""
        ]
    );
}

#[test]
fn a_comma_list_is_one_value_for_get_put_and_set() {
    // SET-1: expressions joined with commas, in `get` as in `put` and `set`.
    let out = run(r#"get "1,2,3"
put item 1 of it, item 2 of it, item 3 of it
get 3 + 4, 5
put it
put 1, 2 into x
put x
set the loc of the templateButton to 10 + 5, 20
put the loc of the templateButton"#);
    assert_eq!(out, ["1,2,3", "7,5", "1,2", "15,20"]);
}

#[test]
fn the_lists_of_what_the_engine_knows_and_holds() {
    // LST-1: commandNames, functionNames, propertyNames and the globals,
    // as an IDE such as MetaCard reads them.
    let out = run("global gOne, gTwo\n\
         put the globals\n\
         put \"domenu\" is among the lines of the commandNames\n\
         put \"if\" is among the lines of the commandNames\n\
         put \"abs\" is among the lines of the functionNames\n\
         put \"mouseH\" is among the lines of the functionNames\n\
         put \"rect\" is among the lines of the propertyNames\n\
         put line 1 of the commandNames\n\
         put the commandNames = commandNames()");
    assert_eq!(
        out,
        vec![
            "gOne,gTwo",
            "true",
            "true",
            "true",
            "true",
            "true",
            "accept",
            "true"
        ]
    );
}

#[test]
fn the_main_stacks_the_windows_and_the_menubar() {
    // LST-1: substacks aren't main stacks; windows are front to back; the
    // menubar is the group in use, else empty.
    let out = run("create stack \"Alpha\"\n\
         create stack \"Beta\"\n\
         set the mainstack of stack \"Beta\" to \"Alpha\"\n\
         put \"Beta\" is among the lines of the mainStacks\n\
         put \"Alpha\" is among the lines of the mainStacks\n\
         put line 1 of the windows\n\
         put \"[\" & the menubar & \"]\"\n\
         create group \"Menus\"\n\
         set the menubar of this stack to \"Menus\"\n\
         put the menubar\n\
         put the menubar of this stack");
    assert_eq!(
        out,
        vec![
            "false",
            "true",
            "Beta",
            "[]",
            "group \"Menus\" of card id 2 of stack \"Beta\"",
            "Menus"
        ]
    );
}

#[test]
fn utf_32_text_is_encoded_and_decoded() {
    // UNI-1: as observed in OXT-Beyond 9.7.1 (2026-12-10): "UTF-32" is
    // little-endian; textDecode keeps a byte order mark as U+FEFF.
    let script = r#"
put textEncode("A", "UTF-32") into t
put the number of bytes in t && byteToNum(byte 1 of t)
put byteToNum(byte 4 of textEncode("A", "UTF-32BE"))
put textDecode(textEncode("é😀", "UTF-32BE"), "utf-32be")
put textDecode(textEncode("é😀", "UTF-32LE"), "UTF-32")
put charToNum(char 1 of textDecode(numToByte(255) & numToByte(254) & "A" & numToByte(0), "UTF-16"))
put textDecode(numToByte(0) & numToByte(17) & numToByte(0) & numToByte(0), "UTF-32BE") is numToChar(65533)
"#;
    assert_eq!(
        run(script),
        vec!["4 65", "65", "é😀", "é😀", "65279", "true"]
    );
}

#[test]
fn mac_roman_and_cp1252_text_is_decoded_and_encoded() {
    // UNI-3, UNI-4: as observed in OXT-Beyond on macOS (2026-12-23).
    // Bytes 138, 165, 201, 240 are ä • … and Apple's logo (U+F8FF); a
    // character MacRoman lacks is written as "?"; "macintosh" and "Mac" are
    // errors there, so they are here too.
    let script = r#"
put numToByte(138) & numToByte(165) & numToByte(201) & numToByte(240) into b
put textDecode(b, "MacRoman") into t
put t && charToNum(char 4 of t)
put textDecode(b, "macroman") is t
repeat for each byte y in textEncode("é•€✓", "MacRoman")
  put byteToNum(y) & "." after o
end repeat
put o
put textDecode(numToByte(128) & numToByte(138), "CP1252")
put byteToNum(textEncode("€", "CP1252")) && textEncode("≠", "CP1252")
try
  get textDecode(b, "macintosh")
catch e
  put word 1 to 4 of line 1 of e
end try
"#;
    assert_eq!(
        run(script),
        vec![
            "ä•…\u{F8FF} 63743",
            "true",
            "142.165.219.63.",
            "€Š",
            "128 ?",
            "Unknown text encoding \"macintosh\"",
        ]
    );
}

#[test]
fn native_and_ascii_follow_the_platform() {
    // UNI-5, UNI-6: "Native" is MacRoman on a Mac (OXT-Beyond, 2026-12-23),
    // CP1252 on Windows, ISO-8859-1 elsewhere; "ASCII" reads like Native
    // and writes "?" past 127, as OXT-Beyond does.
    let script = r#"
put textDecode(numToByte(138), "Native") is textDecode(numToByte(138), "ASCII")
repeat for each byte y in textEncode("é≠", "ASCII")
  put byteToNum(y) & "." after o
end repeat
put o
put charToNum(numToNativeChar(65)) && nativeCharToNum("A") && nativeCharToNum("✓")
put nativeCharToNum("A") is strictly an integer
put charToNum(numToNativeChar(138))
"#;
    let native = crate::charsets::native_for(&crate::interp::platform());
    let n138 = (native.char_of(138) as u32).to_string();
    assert_eq!(
        run(script),
        vec!["true", "63.63.", "65 65 63", "true", n138.as_str()]
    );
}

#[test]
fn mac_to_iso_and_iso_to_mac() {
    // UNI-7: OXT-Beyond (2026-12-23): macToISO(numToChar(138)) is 228 (ä),
    // isoToMac(numToChar(228)) is 138; a character MacRoman lacks is "?".
    let script = r#"
put charToNum(macToISO(numToChar(138))) && charToNum(isoToMac(numToChar(228)))
put isoToMac("✓") && the macToISO of numToChar(142)
put macToISO("abc✓")
put empty into o
repeat with i = 0 to 255
  if charToNum(isoToMac(macToISO(numToChar(i)))) is not i then put i & " " after o
end repeat
put "[" & o & "]"
"#;
    assert_eq!(run(script), vec!["228 138", "? é", "abc✓", "[]"]);
}

#[test]
fn uni_encode_and_uni_decode() {
    // UNI-9: OpenXTalk's deprecated pair, as its dictionary describes it:
    // a zero byte after each byte (little-endian), every second byte taken
    // out again; a language reads or writes the single-byte side.
    let script = r#"
repeat for each byte y in uniEncode("AB")
  put byteToNum(y) & "." after o
end repeat
put o
put uniDecode(uniEncode("AB")) && uniDecode("ABCDE")
put textDecode(uniEncode("é", "UTF8"), "UTF-16")
put textDecode(uniEncode(numToByte(142), "Roman"), "UTF-16")
put uniDecode(textEncode("€", "UTF-16"), "Roman") is numToChar(219)
put textDecode(uniDecode(textEncode("é€", "UTF-16"), "UTF8"), "UTF-8")
put the length of uniEncode("é", "Unicode")
try
  get uniEncode("x", "Japanese")
catch e
  put word 1 to 3 of line 1 of e
end try
"#;
    assert_eq!(
        run(script),
        vec![
            "65.0.66.0.",
            "AB AC",
            "é",
            "é",
            "true",
            "é€",
            "1",
            "uniEncode: the Japanese",
        ]
    );
}

// ----- existence, kinds, and number literals (OBJ-45, TYP-2, VAL-16 to 18) --
// Each matches OXT-Beyond 9.7.1, observed 2026-12-11.

#[test]
fn a_chunk_is_not_an_object_but_a_field_chunk_is_its_field() {
    // OBJ-45: false even when the line is there; a field's chunk is the field.
    let src = "put \"x\" & return & \"y\" into t
create field \"F\"
put exists(line 1 of t) && exists(line 3 of t) && exists(word 1 of \"a b\")
put exists(line 1 of field \"F\") && exists(line 1 of field \"Nope\")
put (there is a line 1 of t) && (there is no line 3 of t)
put there is a line 2 of field \"F\"";
    assert_eq!(
        run(src),
        vec!["false false false", "true false", "false true", "true"]
    );
}

#[test]
fn there_is_a_process_looks_in_the_open_processes() {
    // OBJ-45: no process by that name is open.
    assert_eq!(
        run("put there is a process \"nope\"\nput there is no process \"nope\""),
        vec!["false", "true"]
    );
}

#[test]
fn ascii_strings() {
    // TYP-2: no character above 127.
    let src = "put \"abc\" is an ascii string
put numToCodepoint(233) is an ascii string
put empty is an ascii string
put \"é\" is not an ascii string";
    assert_eq!(run(src), vec!["true", "false", "true", "true"]);
}

#[test]
fn hex_and_exponent_numbers() {
    // VAL-16: literals keep their spelling until used as numbers; text
    // reads the same way; bare hex digits are not a number.
    let src = "put 0x1F && 1e3 && 2.5E-2
put (0x1F + 0) && (1e3 + 1) && (\"0xff\" + 1) && (\"-0x10\" + 0) && (\"3e2\" + 0)
put (\"0x3E\" is a number) && (\"3E\" is a number) && (\"inf\" is a number) && (\"0x\" is a number)
put 3 + 1e2";
    assert_eq!(
        run(src),
        vec![
            "0x1F 1e3 2.5E-2",
            "31 1001 256 -16 300",
            "true false false false",
            "103"
        ]
    );
}

#[test]
fn a_word_after_a_number_stays_a_word() {
    // VAL-16: `e` with no digits after it isn't an exponent.
    let src = "put 3 into e\nput 2*e\nput item 1 of \"1e,2\"";
    assert_eq!(run(src), vec!["6", "1e"]);
}

#[test]
fn code_points_and_bases() {
    // VAL-17, VAL-18.
    let src = "put codepointToNum(numToCodepoint(8364))
put baseConvert(\"3E\", 16, 10) && baseConvert(255, 10, 16) && baseConvert(0, 10, 2) && baseConvert(\"zz\", 36, 10)
try
  put baseConvert(\"G\", 16, 10)
catch e
  put \"error\"
end try
try
  put baseConvert(5, 10, 37)
catch e
  put \"error\"
end try";
    assert_eq!(run(src), vec!["8364", "62 FF 0 1295", "error", "error"]);
}

// ----- is strictly and as (TYP-3, TYP-4, TYP-5) ------------------------------
// Each matches OXT-Beyond 9.7.1, observed 2026-12-11 (103 cases compared).

/// The kind `is strictly` sees in a value, as one word.
const KIND_OF: &str = "function kindOf pV
  if pV is strictly nothing then return \"nothing\"
  if pV is strictly a boolean then return \"boolean\"
  if pV is strictly an integer then return \"integer\"
  if pV is strictly a real then return \"real\"
  if pV is strictly a string then return \"string\"
  if pV is strictly a binary string then return \"binary\"
  if pV is strictly an array then return \"array\"
  return \"none\"
end kindOf
";

#[test]
fn is_strictly_sees_how_a_value_was_made() {
    // TYP-3, with OXT's quirks: literals are strings, even `5`; all
    // arithmetic is real, even `2 + 3`, `trunc` and `random`; counts and
    // positions are integers; comparisons and `true` are booleans.
    let src = format!(
        "{KIND_OF}global gNever
function noReturn
end noReturn
put kindOf(5) && kindOf(\"true\") && kindOf(empty) && kindOf(1 & 2)
put kindOf(2 + 3) && kindOf(-5) && kindOf(trunc(5.5)) && kindOf(random(5)) && kindOf(the ticks)
put kindOf(the length of \"abc\") && kindOf(the number of lines of \"a\") && kindOf(offset(\"b\", \"abc\")) && kindOf(charToNum(\"A\"))
put kindOf(1 < 2) && kindOf(true) && kindOf(not true) && kindOf(5 is a number) && kindOf(isNumber(5))
put kindOf(gNever) && kindOf(noReturn()) && kindOf(numToByte(65)) && kindOf([1, 2])
put 2 + 3 into tSum
put (tSum is strictly a real) && (tSum is not strictly a string) && (\"x\" is not strictly nothing)"
    );
    assert_eq!(
        run(&src),
        vec![
            "string string string string",
            "real real real real real",
            "integer integer integer integer",
            "boolean boolean boolean boolean boolean",
            "nothing nothing binary array",
            "true true true",
        ]
    );
}

#[test]
fn kinds_never_change_what_a_value_reads_as() {
    // TYP-3: a value's kind matters only to `is strictly`.
    let src = "put 2 + 3 into a
put \"5\" into b
put (a = b) && (a is b) && (a & \"!\") && (a is among the items of \"4,5\")
put true into t
put (t = \"true\") && (t and true)";
    assert_eq!(run(src), vec!["true true 5! true", "true true"]);
}

#[test]
fn as_converts_or_stops() {
    // TYP-4: `as` takes the value just before it, so `1 + 2 as a string`
    // converts the 2.
    let src = format!(
        "{KIND_OF}put (\"5\" as an integer) && kindOf(\"5\" as an integer)
put (\" 0x10 \" as a number) && kindOf(\"7\" as a number) && (empty as a number)
put (\"TRUE\" as a boolean) && kindOf(\"false\" as a boolean)
put kindOf((2 + 3) as a string) && kindOf(1 + 2 as a string) && kindOf(5 as an integer as a string)
put kindOf(\"ab\" as a binary string) && kindOf(numToByte(65) as a string) && kindOf(empty as an array)
put (\"1e2\" as an integer) && (5.0 as an integer) && kindOf(-2147483647 as an integer)
put \"done\""
    );
    assert_eq!(
        run(&src),
        vec![
            "5 integer",
            "16 real 0",
            "true boolean",
            "string real string",
            "binary string array",
            "100 5 real",
            "done",
        ]
    );
}

#[test]
fn as_refuses_what_cannot_be_that_kind() {
    // TYP-4: each of these is an error in OXT too.
    for case in [
        "5.5 as an integer",
        "2147483648 as an integer",
        "\"abc\" as a number",
        "1 as a boolean",
        "empty as a boolean",
        "5 as an array",
        "(1 < 2) as an integer",
    ] {
        let src =
            format!("try\n  put {case}\n  put \"no error\"\ncatch e\n  put \"error\"\nend try");
        assert_eq!(run(&src), vec!["error"], "{case}");
    }
    // `as` keeps its old meaning where no kind follows.
    assert_eq!(run("put \"x\" into palette\nput palette"), vec!["x"]);
}

#[test]
fn is_number_is_a_function() {
    // TYP-5.
    assert_eq!(
        run("put isNumber(5) && isNumber(\"x\") && isNumber(empty) && isNumber(\" 0x1F \")"),
        vec!["true false false true"]
    );
}

#[test]
fn not_starts_one_argument_not_two() {
    // HND-12: `f(not x)` is one argument, the negation; a space-separated
    // list of arguments can't start with the `not` operator. Also `as`
    // (TYP-4) keeps an argument whole.
    let src = "function k p, q\n  return p & \"|\" & q\nend k\nput k(not true)\nput k(\"5\" as an integer)";
    assert_eq!(run(src), vec!["false|", "5|"]);
}

// ----- the microseconds (DAT-8) ----------------------------------------------

#[test]
fn the_microseconds_and_the_long_microseconds() {
    let out = run(
        "put the long microseconds into a\nput the microsecs into b\nput the milliseconds into c\nput b >= trunc(a) and b - trunc(a) < 1000000\nput c - (b div 1000) < 1000\nput b is an integer\nput 5 into microseconds\nput microseconds\nput \"microseconds\" is among the lines of the functionNames\nput \"long microseconds\" is among the lines of the functionNames",
    );
    assert_eq!(out, ["true", "true", "true", "5", "true", "false"]);
}

#[test]
fn the_long_microseconds_keeps_the_clocks_fraction() {
    use crate::builtins::long_microseconds;
    use std::time::Duration;
    assert_eq!(
        long_microseconds(Duration::new(1_000, 123_456_789)),
        "1000123456.789"
    );
    assert_eq!(
        long_microseconds(Duration::new(1_000, 123_456_700)),
        "1000123456.7"
    );
    assert_eq!(
        long_microseconds(Duration::new(1_000, 123_456_000)),
        "1000123456"
    );
}

#[test]
fn break_works_after_then_and_else_on_one_line() {
    // CTL-9
    let out = run("repeat with i = 1 to 3
switch i
case 1
if i is 1 then break
put \"not reached\"
case 2
if i is 3 then put \"no\" else break
case 3
if i is 3 then break else put \"no\"
end switch
put i
end repeat");
    assert_eq!(out, ["1", "2", "3"]);
}

#[test]
fn a_doubled_of_reads_as_one() {
    // CHK-19: as OpenXTalk reads it (observed in OXT-Beyond 2026-12-17).
    let out = run("put line 2 of of (\"abc\" & return & \"def\")");
    assert_eq!(out, vec!["def"]);
}

#[test]
fn a_chunk_s_of_may_be_left_out_before_a_name() {
    // CHK-20: as OpenXTalk reads it (observed in OXT-Beyond 2026-12-23):
    // "ba" and "b" there. Before a keyword, `of` is still needed.
    let out = run(r#"put "abc" into theBits
put 2 into x
put char x theBits into r
put char 1 theBits after r
put r & "|" & word 2 "a b c" & "|" & (char 1 of theBits is "a")
put item 2 to 3 "a,b,c,d"
put the number of chars of line 1 theBits"#);
    assert_eq!(out, vec!["ba|b|true", "b,c", "3"]);
}

#[test]
fn a_second_bare_else_in_an_else_block_is_skipped() {
    // CTL-22: OpenXTalk gives B B one (observed in OXT-Beyond 2026-12-17):
    // what follows the second `else` is part of the first else block.
    let out = run(r#"
function t which, i
  put "none" into doit
  if i is 1
  then put "one" into doit
  else
    if which is "a" then
      put "A" into doit
    end if
  else
    put "B" into doit
  end if
  return doit
end t
put t("a", 2) && t("b", 2) && t("a", 1)"#);
    assert_eq!(out, vec!["B B one"]);
}

#[test]
fn send_takes_more_parameters_after_commas() {
    // HND-23: OpenXTalk gives 4:1,,2, (observed in OXT-Beyond 2026-12-17).
    let out = run(r#"
create button "B"
set the script of button "B" to "on startDebug" & return & "put the paramCount & colon & param(1) & comma & param(2) & comma & param(3) & comma & param(4)" & return & "end startDebug"
send "startDebug" && 1, empty, 2, empty to button "B""#);
    assert_eq!(out, vec!["4:1,,2,"]);
}

#[test]
fn subtract_ends_its_value_at_from() {
    // CHK-10: `from` here ends the value, not names a container.
    let out = run(r#"
create button "B"
set the width of button "B" to 30
put 100 into x
subtract the width of button "B" from x
put x"#);
    assert_eq!(out, vec!["70"]);
}

#[test]
fn the_sys_error_comes_from_the_host() {
    // SYS-1: a host with no system, as the test's, gives 0, in both forms.
    assert_eq!(run("put the sysError && sysError()"), vec!["0 0"]);
}

#[test]
fn return_for_value_and_for_error() {
    // HND-18, as OpenXTalk's dictionary has it: for error, the result is the
    // value and a function gives empty (a command empties `it`); for value,
    // the result is empty and a function gives the value (a command puts it
    // into `it`).
    let src = "function f1
  return 1 for value
end f1
function f2
  return 2 for error
end f2
command c1
  return 3 for value
end c1
command c2
  return 4 for error
end c2
put \"[\" & f1() & \"|\" & the result & \"]\"
put \"[\" & f2() & \"|\" & the result & \"]\"
put \"x\" into it
c1
put \"[\" & it & \"|\" & the result & \"]\"
c2
put \"[\" & it & \"|\" & the result & \"]\"";
    assert_eq!(run(src), vec!["[1|]", "[|2]", "[3|]", "[|4]"]);
}

#[test]
fn and_and_or_stop_when_the_left_side_decides() {
    // EXP-13: short-circuit evaluation, as OpenXTalk's Dictionary says: the
    // right side of `false and x` and of `true or x` is never evaluated;
    // otherwise it is, and must be true or false.
    let out = run(r#"
put false and (the text of button "None" is 1)
put true or (the text of button "None" is 1)
put (true and false) && (false or true) && (1 < 2 and 2 < 3)
"#);
    assert_eq!(out, ["false", "true", "false true true"]);
    let err = run_err("put true and 5");
    assert!(
        err.message.to_lowercase().contains("true or false") || err.message.contains("boolean"),
        "{}",
        err.message
    );
}

#[test]
fn the_statistics_functions_give_openxtalks_values() {
    // NUM-14, SYN-6: each value as OXT-Beyond gave it (2026-12-23), under
    // each of its names; no numbers give 0.
    let script = r#"
set the numberFormat to "0.######"
put variance(8,10,12) && sampleVariance(8,10,12) && sampVariance(8,10,12)
put populationVariance(8,10,12) && popVariance(8,10,12)
put standardDeviation(8,10,12) && stdDev("8,10,12") && sampStdDev(8,10,12) && sampleStandardDeviation(8,10,12)
put populationStandardDeviation(8,10,12) && popStdDev(8,10,12)
put averageDeviation(8,10,12) && avgDev(8,10,12)
put median(1,5,2,8) && median(1,2,3,4) && median(3)
put sum(1,2,3.5) && sum(1,"",2) && sum("")
put arithmeticMean(1,2,4) && geometricMean(2,8) && geometricMean(2,8,0) && harmonicMean(1,4,4) && harmonicMean(1,2)
put floor(-6.3) && the floor of 2.9 && ceiling(-6.3) && ceil(4.99) && the ceiling of 2.1
put variance(5) && stdDev(5) && avgDev(5) && popVariance(5) && variance("")
"#;
    assert_eq!(
        run(script),
        vec![
            "4 4 4",
            "2.666667 2.666667",
            "2 2 2 2",
            "1.632993 1.632993",
            "1.333333 1.333333",
            "3.5 2.5 3",
            "6.5 3 0",
            "2.333333 4 0 2 1.333333",
            "-7 2 -6 5 3",
            "0 0 0 0 0",
        ]
    );
}

#[test]
fn the_short_forms_of_global_words() {
    // SYN-5: `the cmdKey` and `the ctrlKey` are the commandKey and the
    // controlKey, as OpenXTalk lists them (2026-12-23).
    let out = run("put (the cmdKey is the commandKey) && (the ctrlKey is the controlKey)");
    assert_eq!(out, ["true true"]);
}

// MHC-24: the addColor stand-in runs and does nothing; a stack's own
// handler comes before it.
#[test]
fn mhc_24_addcolor_is_a_quiet_stand_in() {
    assert_eq!(
        run("addColor install, 8\naddColor colorCard, barnDoorOpen, 45\nput \"ok\""),
        ["ok"]
    );
    let out = run("set the script of this stack to \"on addColor p\" & return & \"put p\" & return & \"end addColor\"\naddColor \"mine\"");
    assert_eq!(out, ["mine"]);
}

#[test]
fn mnu_40_show_and_hide_menubar_are_quiet_stand_ins() {
    assert_eq!(run("hide menubar\nshow the menubar\nput \"ok\""), ["ok"]);
    let out = run("set the script of this stack to \"on xtHideMenubar\" & return & \"put 1\" & return & \"end xtHideMenubar\"\nhide menuBar");
    assert_eq!(out, ["1"]);
}

#[test]
fn hnd_30_send_to_hypercard_runs_the_message_as_a_command() {
    assert_eq!(
        run("send \"put 5\" to HyperCard\nsend \"hide menubar\" to hypercard\nput 6"),
        ["5", "6"]
    );
}

#[test]
fn oxt_19_a_handler_that_doesnt_compile_is_commented_out() {
    // OXT-19 (maintainer, 2026-12-24): the other handlers run, and the one
    // that doesn't compile stays in the script behind `--`, saying why.
    let mut interp = Interpreter::new();
    let mut tree = interp.export_stack("stack id 1").unwrap();
    tree.imported = true;
    tree.id = 77;
    tree.script = "on hello\n  put \"hi\"\nend hello\non broken\n  put (1 + ) into x\nend broken\nfunction twice n\n  return n * 2\nend twice".to_string();
    let reference = interp.import_stack(&tree).unwrap();
    let mut host = Capture::default();
    let script = format!(
        "put the result into tNotes\nsend \"hello\" to {reference}\nput value(\"twice(4)\", {reference})\nput line 4 to 7 of the script of {reference}\nput tNotes contains \"broken\""
    );
    interp.run_source(&script, &mut host).unwrap();
    assert_eq!(host.out[0], "hi");
    assert_eq!(host.out[1], "8");
    let lines: Vec<&str> = host.out[2].lines().collect();
    assert!(
        lines[0].starts_with("-- libreXTalk commented this handler out: it doesn't compile here ("),
        "{}",
        lines[0]
    );
    assert_eq!(
        &lines[1..],
        ["-- on broken", "--   put (1 + ) into x", "-- end broken"]
    );
}

// EXP-14: `value of x` and `the value of x`, HyperCard's forms of
// `value(x)`, and `version of HyperCard` without `the`, as HyperCard 2
// stacks write them with `≥` (observed in real stacks, MHC-27).
#[test]
fn exp_14_value_of_and_version_of_without_the() {
    let out = run(
        "put value of (\"1+2\")\nput length of value of \"10*10\"\nput the value of \"2+2\" + 1\nput version of HyperCard ≥ 2.1\nput version of HyperCard ≤ 0 or 1 ≠ 1",
    );
    assert_eq!(out, ["3", "3", "5", "true", "false"]);
}

// EXP-15: parentheses close an object's selector off from what follows,
// so `of` inside them belongs to the expression: `go cd (selectedText of
// me)`, from a HyperCard stack.
#[test]
fn exp_15_parentheses_in_a_selector_read_of_inside() {
    let out = run(
        "create field \"F\"\nput \"3\" into field \"F\"\ncreate card\ncreate card\ngo cd (char 1 of field \"F\" of card 1)\nput the number of this card",
    );
    assert_eq!(out, ["3"]);
}

// HND-31: `send` without `to` sends to the object whose handler sends it,
// as OpenXTalk's dictionary has it (HyperCard stacks write `send
// "tabKey"`).
#[test]
fn hnd_31_send_without_to_goes_to_me() {
    let out = run(
        "create button \"B\"\nset the script of button \"B\" to \"on mouseUp\" & return & \"send \" & quote & \"hi 2\" & quote & return & \"end mouseUp\" & return & \"on hi n\" & return & \"put n && the short name of me\" & return & \"end hi\"\nsend \"mouseUp\" to button \"B\"",
    );
    assert_eq!(out, ["2 B"]);
}

#[test]
fn hnd_32_a_sent_statement_runs_in_the_target() {
    // HND-32: a message nothing handles, but which is a statement, runs with
    // the target as `me` and its script's functions, now or later, as the
    // maintainer's Piano Widget demo sends its notes. A handler of that
    // name still comes first, and anything else is the usual error.
    let out = run(r#"
create button "Piano"
set the script of button "Piano" to "function note pName; put pName && the short name of me; end note; on greet pWho; put pWho; end greet"
send "get note(" & quote & "D#Eb5" & quote & ")" to button "Piano" in 2 ticks
send "get note(" & quote & "C4" & quote & ")" to button "Piano"
send "greet Ada" to button "Piano"
send "hide me" to button "Piano"
put the visible of button "Piano"
send "mouseUp" to button "Piano"
try
  send "sing C4" to button "Piano"
catch tError
  put tError
end try
try
  send "get" to button "Piano"
catch tError
  put tError
end try
wait 4 ticks with messages
"#);
    assert_eq!(out[..3], ["C4 Piano", "Ada", "false"]);
    assert!(out[3].contains("Can't understand \"sing\""), "{out:?}");
    assert!(out[4].contains("Can't understand \"get\""), "{out:?}");
    assert_eq!(out[5..], ["D#Eb5 Piano"]);
}

#[test]
fn ver_5_and_6_the_long_version() {
    // VER-5: HyperCard's 8-digit form (Goodman, The Complete HyperCard 2.0
    // Handbook, p. 640): this build's, or a stack's compatibleVersion.
    let own = run("put the long version");
    assert_eq!(own[0].len(), 8, "{own:?}");
    assert!(own[0].chars().all(|c| c.is_ascii_digit()));
    assert_eq!(run("put the long version of HyperCard"), own);
    let script = "set the compatibleVersion of this stack to \"2.2\"\nset the script of this stack to \"on t\" & return & \"put the long version\" & return & \"end t\"\nt";
    assert_eq!(run(script), ["02208000"]);
    // A beta and an alpha, in the stages Apple's form has (60 and 40).
    assert_eq!(run(&script.replace("2.2", "26.0.0-beta.4")), ["26006004"]);
    assert_eq!(run(&script.replace("2.2", "2.1.1-alpha.29")), ["02114029"]);
    // VER-6: a stack's version, which an imported one keeps; `long` reads
    // the same, as its numbers are long already.
    let stack = "set the version of this stack to \"01258000,02108000,02108000,02308000,\"\nput the long version of this stack\nput item 4 of the version of this stack";
    assert_eq!(
        run(stack),
        ["01258000,02108000,02108000,02308000,", "02308000"]
    );
}

#[test]
fn a_long_script_gives_the_host_turns_and_can_be_stopped() {
    // INT-1, INT-2 (maintainer, 2026-12-26)
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.set_turn(100);
    let forever = "put 1 into a\ntry\nrepeat forever\nadd 1 to a\nend repeat\ncatch e\nput \"caught\"\nend try\nput \"after\"";
    interp.load(forever).unwrap();
    for _ in 0..3 {
        assert_eq!(interp.run(&mut host).unwrap(), Status::Paused);
    }
    assert!(interp.interrupt());
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert!(host.out.is_empty());
    // Nothing runs, so there is nothing to stop, now or in what comes next.
    assert!(!interp.interrupt());
    interp
        .run_source("put (a > 10) && the interrupt", &mut host)
        .unwrap();
    assert_eq!(host.out, ["true false"]);
    // A wait ends too.
    interp.load("wait 3600 seconds\nput \"after\"").unwrap();
    assert!(matches!(interp.run(&mut host), Ok(Status::Sleeping(_))));
    assert!(interp.interrupt());
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.out.len(), 1);
}

#[test]
fn a_script_that_may_not_be_stopped_is_told_instead() {
    // INT-3 (OpenXTalk's Dictionary)
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.set_turn(100);
    let until = "set the allowInterrupts to false
put the allowInterrupts && the interrupt
repeat until the interrupt
end repeat
put \"told\" && interrupt()";
    // One that never asks needn't look for keys.
    interp
        .load("set the allowInterrupts to false\nrepeat 500\nget 1\nend repeat\nset the allowInterrupts to true")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Paused);
    assert!(!interp.heeds_interrupts());
    interp.run_to_end(&mut host).unwrap();
    interp.load(until).unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Paused);
    assert!(interp.heeds_interrupts());
    assert!(!interp.interrupt());
    interp.run_to_end(&mut host).unwrap();
    // It lasts as long as the script; the allowInterrupts until it is set.
    interp
        .run_source(
            "put the interrupt && the allowInterrupts\nset the allowInterrupts to true",
            &mut host,
        )
        .unwrap();
    // A stack's own way: any handler of its scripts that is running.
    let stack = "create button \"B\"
set the script of button \"B\" to \"on go\" & return & \"repeat until the interrupt\" & return & \"end repeat\" & return & \"end go\"
put the cantAbort of this stack
set the cantAbort of this stack to true
send \"go\" to button \"B\"
put \"done\"";
    interp.load(stack).unwrap();
    while !host.out.contains(&"false".to_string()) {
        assert_eq!(interp.run(&mut host).unwrap(), Status::Paused);
    }
    interp.run(&mut host).unwrap();
    assert!(!interp.interrupt());
    interp.run_to_end(&mut host).unwrap();
    assert_eq!(
        host.out,
        ["false false", "told true", "false false", "false", "done"]
    );
    assert!(interp
        .run_source("set the allowInterrupts to maybe", &mut host)
        .is_err());
}

// MHC-30, MHC-31: what HyperCard stacks do as they open and are resumed.
#[test]
fn show_groups_and_the_heap_space_let_hypercard_stacks_open() {
    assert_eq!(
        run("show groups\nhide groups\nif true then show groups else hide groups\nput \"ok\" && (the heapSpace > 200000) && (heapSpace() is an integer)"),
        ["ok true true"]
    );
    // A stack can have its own, and a group still shows and hides.
    let out = run("set the script of this stack to \"on xtShowGroups\" & return & \"put 1\" & return & \"end xtShowGroups\"\nshow groups\ncreate button \"B\"\ngroup button \"B\"\nhide group 1\nput the visible of group 1");
    assert_eq!(out, ["1", "false"]);
}

// OPR-7: comparisons in words are the same as the signs'.
#[test]
fn comparisons_can_be_written_in_words() {
    for (words, sign) in [
        ("is equal to", "="),
        ("is not equal to", "<>"),
        ("does not equal", "<>"),
        ("is greater than", ">"),
        ("is more than", ">"),
        ("is bigger than", ">"),
        ("is after", ">"),
        ("comes after", ">"),
        ("is less than", "<"),
        ("is fewer than", "<"),
        ("is smaller than", "<"),
        ("is before", "<"),
        ("comes before", "<"),
        ("is not greater than", "<="),
        ("is not more than", "<="),
        ("is not bigger than", "<="),
        ("is not after", "<="),
        ("is not less than", ">="),
        ("is not fewer than", ">="),
        ("is not smaller than", ">="),
        ("is not before", ">="),
    ] {
        for (a, b) in [
            ("9", "10"),
            ("10", "9"),
            ("2", "2.0"),
            ("\"b\"", "\"A\""),
            ("\"a\"", "\"B\""),
        ] {
            let out = run(&format!("put {a} {words} {b}\nput {a} {sign} {b}"));
            assert_eq!(out[0], out[1], "{a} {words} {b}");
        }
    }
    // They bind as the signs do, and the words still work as plain words.
    let script = r#"
put 1 + 1 is less than 3 and not (3 is fewer than 2)
put "before" into tWhere
if tWhere is before then put "itself"
if tWhere is not after then put "nor that"
put "x" into less
if less is less then put "a variable"
put 1 into t
put 2 after t
put t is 12
"#;
    assert_eq!(
        run(script),
        ["true", "itself", "nor that", "a variable", "true"]
    );
}
