//! Tests that run whole scripts through the engine.

use std::time::Duration;

use std::collections::HashMap;

use crate::{
    Array, DialogRequest, Host, HostReply, Interpreter, PartNode, Pending, Status, Value, XtError,
};

#[derive(Default)]
struct Capture {
    out: Vec<String>,
    slept: Vec<Duration>,
    /// Prompts shown by `answer` and `ask`, for the tests to check.
    prompts: Vec<String>,
    /// Button choices for `answer`, used in order. Empty means the first button.
    answers: Vec<usize>,
    /// Replies for `ask`, used in order. Empty means accept the default.
    asks: Vec<Option<String>>,
    /// Dialog forms shown, as `form|prompt|default|types`.
    dialogs: Vec<String>,
    /// Replies for dialog forms, used in order. Empty means the headless
    /// default: accept the suggested value, or cancel if there is none.
    choices: Vec<Option<String>>,
    /// Stacks saved by `save stack`, by file name: an in-memory disk.
    files: HashMap<String, PartNode>,
    /// When true, every dialog and file call answers `Later`, like a
    /// browser host; the test then gives the reply.
    later: bool,
    /// Plain files for `url` and `start using file`, by path.
    disk: HashMap<String, String>,
    /// Warnings (WRN-1), as `handler|line|message`.
    warnings: Vec<String>,
}

impl Host for Capture {
    fn message(&mut self, text: &str) {
        self.out.push(text.to_string());
    }

    fn warn(&mut self, w: &crate::Warning) {
        let line = w.line.map(|l| l.to_string()).unwrap_or_default();
        self.warnings
            .push(format!("{}|{line}|{}", w.handler, w.message));
    }

    fn read_url(&mut self, url: &str) -> Pending<Result<Vec<u8>, XtError>> {
        let (_, path) = crate::url_parts(url).unwrap();
        Pending::Ready(
            self.disk
                .get(path)
                .map(|t| t.as_bytes().to_vec())
                .ok_or_else(|| XtError::new(format!("No file {path}"))),
        )
    }

    fn allow_shell(&mut self, _shell: &str, _script: &str) -> bool {
        true
    }

    fn answer(&mut self, prompt: &str, buttons: &[String]) -> Pending<usize> {
        self.prompts.push(format!("{prompt}|{}", buttons.join("/")));
        if self.later {
            return Pending::Later;
        }
        if self.answers.is_empty() {
            Pending::Ready(0)
        } else {
            Pending::Ready(self.answers.remove(0))
        }
    }

    fn ask(&mut self, prompt: &str, default: &str) -> Pending<Option<String>> {
        self.prompts.push(format!("{prompt}|{default}"));
        if self.later {
            return Pending::Later;
        }
        if self.asks.is_empty() {
            Pending::Ready(Some(default.to_string()))
        } else {
            Pending::Ready(self.asks.remove(0))
        }
    }

    fn choose(&mut self, request: &DialogRequest) -> Pending<Option<String>> {
        self.dialogs.push(format!(
            "{:?}|{}|{}|{}",
            request.form,
            request.prompt,
            request.default,
            request.types.join("/")
        ));
        if self.later {
            return Pending::Later;
        }
        if !self.choices.is_empty() {
            return Pending::Ready(self.choices.remove(0));
        }
        Pending::Ready((!request.default.is_empty()).then(|| request.default.to_string()))
    }

    fn save_stack(&mut self, path: &str, stack: &PartNode) -> Pending<Result<(), XtError>> {
        self.files.insert(path.to_string(), stack.clone());
        if self.later {
            return Pending::Later;
        }
        Pending::Ready(Ok(()))
    }

    fn open_stack(&mut self, path: &str) -> Pending<Result<PartNode, XtError>> {
        if self.later {
            return Pending::Later;
        }
        Pending::Ready(
            self.files
                .get(path)
                .cloned()
                .ok_or_else(|| XtError::new(format!("No such file: {path}"))),
        )
    }

    // Record waits instead of really sleeping, so tests stay fast.
    fn sleep(&mut self, duration: Duration) {
        self.slept.push(duration);
    }

    // The clock moves on by the time the test "slept", so messages sent
    // `in` some time come due without really waiting.
    fn now(&mut self) -> Duration {
        let real = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        real + self.slept.iter().sum::<Duration>()
    }
}

fn run_full(src: &str) -> Capture {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(src, &mut host)
        .expect("script should run");
    host
}

fn run(src: &str) -> Vec<String> {
    run_full(src).out
}

fn run_err(src: &str) -> XtError {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(src, &mut host)
        .expect_err("script should fail")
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
fn reading_words_items_lines_and_characters() {
    assert_eq!(run("put word 2 of \"alpha beta gamma\""), vec!["beta"]);
    assert_eq!(run("put item 2 of \"a,b,c\""), vec!["b"]);
    assert_eq!(run("put char 3 of \"hello\""), vec!["l"]);
    assert_eq!(run("put character 2 of \"héllo\""), vec!["é"]);
    let script = "put \"one\" & return & \"two\" & return & \"three\" into x\nput line 2 of x";
    assert_eq!(run(script), vec!["two"]);
}

#[test]
fn ordinals() {
    assert_eq!(
        run("put the first word of \"alpha beta gamma\""),
        vec!["alpha"]
    );
    assert_eq!(run("put last word of \"alpha beta gamma\""), vec!["gamma"]);
    assert_eq!(run("put the third item of \"a,b,c,d\""), vec!["c"]);
    assert_eq!(run("put the middle word of \"a b c d e\""), vec!["c"]);
    assert_eq!(run("put the middle word of \"a b c d\""), vec!["c"]);
    assert_eq!(run("put mid item of \"a,b,c\""), vec!["b"]);
}

#[test]
fn ranges() {
    assert_eq!(run("put word 2 to 3 of \"a b c d\""), vec!["b c"]);
    assert_eq!(run("put item 2 to 3 of \"a,b,c,d\""), vec!["b,c"]);
    assert_eq!(run("put char 2 to 4 of \"hello\""), vec!["ell"]);
}

#[test]
fn out_of_range_reads_are_empty() {
    // CHK-15: as in HyperCard, LiveCode, and OpenXTalk, a chunk that does
    // not exist reads as empty, and the script goes on.
    let script = r#"
put "[" & character 5 of "1234" & "]"
put "[" & word 9 of "a b" & "]"
put "[" & word 0 of "a b" & "]"
put "[" & word 5 to 9 of "a b c d" & "]"
put "[" & word 3 to 2 of "a b c d" & "]"
put "[" & line 2 of empty & "]"
put "[" & item 4 of "a,b" & "]"
"#;
    assert_eq!(run(script), vec!["[]"; 7]);
    // A range that starts inside the text gives what is there.
    assert_eq!(run(r#"put word 3 to 9 of "a b c d""#), vec!["c d"]);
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

#[test]
fn nested_chunks() {
    let script = r#"
put "a b c" & return & "d e f g" into x
put word 3 of line 2 of x
put the last word of the first line of x
"#;
    assert_eq!(run(script), vec!["f", "c"]);
}

#[test]
fn of_in_and_from_are_interchangeable() {
    assert_eq!(run("put word 2 in \"a b c\""), vec!["b"]);
    assert_eq!(run("put word 2 from \"a b c\""), vec!["b"]);
}

#[test]
fn an_index_can_be_an_expression() {
    assert_eq!(run("put 1 into i\nput word i + 1 of \"a b c\""), vec!["b"]);
}

#[test]
fn a_chunk_binds_to_the_nearest_operand() {
    assert_eq!(run("put first word of \"a b\" & \"!\""), vec!["a!"]);
}

#[test]
fn counting_chunks() {
    assert_eq!(run("put the number of words in \"a b c\""), vec!["3"]);
    assert_eq!(run("put number of items in \"a,b,,d\""), vec!["4"]);
    assert_eq!(run("put the number of chars in \"héllo\""), vec!["5"]);
    assert_eq!(run("put the number of words in \"\""), vec!["0"]);
    let script = "put \"a\" & return & \"b\" into s\nput the number of lines in s";
    assert_eq!(run(script), vec!["2"]);
}

#[test]
fn chunk_words_are_still_ordinary_variable_names() {
    assert_eq!(run("put 5 into word\nput word"), vec!["5"]);
    assert_eq!(
        run("put 7 into word\nput word into line\nput line"),
        vec!["7"]
    );
    assert_eq!(run("put 3 into first\nput first"), vec!["3"]);
}

#[test]
fn a_line_can_start_with_a_chunk_expression() {
    assert_eq!(run("word 2 of \"a b c\""), vec!["b"]);
    assert_eq!(run("the first word of \"x y\""), vec!["x"]);
}

#[test]
fn a_chunk_can_be_stored() {
    assert_eq!(run("put word 2 of \"a b c\" into y\nput y"), vec!["b"]);
}

#[test]
fn any_picks_one_of_the_chunks() {
    assert_eq!(run("put any word of \"a a a\""), vec!["a"]);
    let out = run("put any item of \"x,y\"");
    assert!(out == vec!["x"] || out == vec!["y"]);
}

#[test]
fn item_delimiter() {
    assert_eq!(run("put the itemDelimiter"), vec![","]);
    assert_eq!(
        run("set the itemDelimiter to \";\"\nput item 2 of \"a;b;c\""),
        vec!["b"]
    );
    assert_eq!(
        run("set the itemDelimiter to \"::\"\nput item 2 of \"a::b::c\""),
        vec!["b"]
    );
    assert!(run_err("set the itemDelimiter to \"\"")
        .message
        .contains("empty"));
    assert!(run_err("set the colour to 1")
        .message
        .contains("itemDelimiter"));
}

#[test]
fn putting_into_chunks() {
    let base = "put \"a b c\" into s\n";
    assert_eq!(
        run(&format!("{base}put \"X\" into word 2 of s\nput s")),
        vec!["a X c"]
    );
    assert_eq!(
        run(&format!("{base}put \"X\" before word 2 of s\nput s")),
        vec!["a Xb c"]
    );
    assert_eq!(
        run(&format!("{base}put \"X\" after word 2 of s\nput s")),
        vec!["a bX c"]
    );
    assert_eq!(
        run(&format!("{base}put \"Z\" into last word of s\nput s")),
        vec!["a b Z"]
    );
    assert_eq!(
        run("put \"abc\" into s\nput \"X\" into char 2 of s\nput s"),
        vec!["aXc"]
    );
    assert_eq!(
        run("put \"a b c d\" into s\nput \"X\" into word 2 to 3 of s\nput s"),
        vec!["a X d"]
    );
}

#[test]
fn putting_into_a_chunk_of_a_chunk() {
    let script = r#"
put "one two" & return & "three four" into s
put "X" into word 2 of line 2 of s
put line 1 of s
put line 2 of s
"#;
    assert_eq!(run(script), vec!["one two", "three X"]);
}

#[test]
fn writes_past_the_end_grow_the_text() {
    assert_eq!(
        run("put \"a,b\" into s\nput \"z\" into item 4 of s\nput s"),
        vec!["a,b,,z"]
    );
    assert_eq!(
        run("put \"x\" into item 3 of fresh\nput fresh"),
        vec![",,x"]
    );
    assert_eq!(
        run("put \"a\" into s\nput \"z\" into line 3 of s\nput s"),
        vec!["a\n\nz"]
    );
    // CHK-16: words and characters have no empty pieces to add, so the
    // text goes at the end, never an error.
    assert_eq!(
        run("put \"a b\" into s\nput \"x\" into word 5 of s\nput s"),
        vec!["a bx"]
    );
    assert_eq!(
        run("put \"abc\" into s\nput \"x\" into char 10 of s\nput s"),
        vec!["abcx"]
    );
    assert_eq!(run("put \"x\" into word 2 of fresh\nput fresh"), vec!["x"]);
    // A range that runs past the end replaces what is there.
    assert_eq!(
        run("put \"a b c\" into s\nput \"x\" into word 2 to 9 of s\nput s"),
        vec!["a x"]
    );
    assert_eq!(
        run("put \"a,b\" into s\nput \"z\" into item 4 to 6 of s\nput s"),
        vec!["a,b,,z"]
    );
    // Before the start, and a range that ends before it starts: inserted
    // there.
    assert_eq!(
        run("put \"abc\" into s\nput \"x\" into char 0 of s\nput s"),
        vec!["xabc"]
    );
    assert_eq!(
        run("put \"abcd\" into s\nput \"x\" into char 3 to 2 of s\nput s"),
        vec!["abxcd"]
    );
    // `before` and `after` past the end, too.
    assert_eq!(
        run("put \"a b\" into s\nput \"x\" after word 7 of s\nput s"),
        vec!["a bx"]
    );
    // Deleting a chunk that doesn't exist does nothing.
    assert_eq!(
        run("put \"a b\" into s\ndelete word 7 of s\nput s"),
        vec!["a b"]
    );
}

#[test]
fn you_can_only_put_into_a_variable_or_a_chunk_of_one() {
    assert!(run_err("put 1 into \"abc\"").message.contains("variable"));
}

#[test]
fn looping_over_words() {
    let script = r#"
put "red green blue" into colors
repeat with i = 1 to the number of words in colors
  put word i of colors
end repeat
"#;
    assert_eq!(run(script), vec!["red", "green", "blue"]);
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
    assert_eq!(run(script), vec!["3:x:captureArgs:x,y,z"]);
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
fn arithmetic_on_an_unassigned_variable_is_an_error() {
    assert!(run_err("add 1 to total")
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

#[test]
fn delete_of_a_variable_needs_an_object_in_it() {
    // OBJ-23: `delete x` deletes the object x refers to.
    assert!(run_err("put 1 into x\ndelete x")
        .message
        .contains("Expected an object"));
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

// ----- answer and ask --------------------------------------------------------

#[test]
fn answer_stores_the_chosen_button() {
    let mut interp = Interpreter::new();
    let mut host = Capture {
        answers: vec![1],
        ..Capture::default()
    };
    let script = "answer \"Continue?\" with \"Yes\" or \"No\" or \"Cancel\"\nput it";
    interp.run_source(script, &mut host).unwrap();
    assert_eq!(host.out, vec!["No"]);
    assert_eq!(host.prompts, vec!["Continue?|Yes/No/Cancel"]);
}

#[test]
fn answer_without_buttons_has_ok() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source("answer \"Hi\"\nput it", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["OK"]);
    assert_eq!(host.prompts, vec!["Hi|OK"]);
}

#[test]
fn ask_stores_the_reply() {
    let mut interp = Interpreter::new();
    let mut host = Capture {
        asks: vec![Some("Bob".to_string())],
        ..Capture::default()
    };
    interp
        .run_source("ask \"Name?\" with \"Anon\"\nput it", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["Bob"]);
    assert_eq!(host.prompts, vec!["Name?|Anon"]);
}

#[test]
fn cancelling_ask_sets_the_result() {
    let mut interp = Interpreter::new();
    let mut host = Capture {
        asks: vec![None],
        ..Capture::default()
    };
    interp
        .run_source("ask \"Name?\"\nput it & \"/\" & the result", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["/Cancel"]);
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

// ----- the cr constant -------------------------------------------------------

#[test]
fn cr_is_a_newline() {
    assert_eq!(run("put \"a\" & CR & \"b\""), vec!["a\nb"]);
    assert_eq!(run("put \"a\" & cr & \"b\""), vec!["a\nb"]);
    assert_eq!(run("put \"a\" & Cr & \"b\""), vec!["a\nb"]);
    assert_eq!(run("put cr = return"), vec!["true"]);
    assert_eq!(run("put cr = linefeed"), vec!["true"]);
    assert_eq!(run("put length(cr)"), vec!["1"]);
    assert_eq!(
        run("put the number of lines in (\"a\" & cr & \"b\")"),
        vec!["2"]
    );
    assert_eq!(run("put line 2 of (\"a\" & CR & \"b\")"), vec!["b"]);
}

#[test]
fn constants_cannot_be_assigned() {
    assert!(run_err("put 5 into cr").message.contains("constant"));
    assert!(run_err("put 5 into return").message.contains("constant"));
    assert!(run_err("add 1 to pi").message.contains("constant"));
    assert!(run_err("put 1 into word 2 of space")
        .message
        .contains("constant"));
    assert!(run_err("repeat with space = 1 to 3; put 1; end repeat")
        .message
        .contains("constant"));
}

// ----- more character constants ----------------------------------------------

#[test]
fn character_constants() {
    assert_eq!(run("put \"a\" & tab & \"b\""), vec!["a\tb"]);
    assert_eq!(run("put \"a\" & comma & \"b\""), vec!["a,b"]);
    assert_eq!(run("put \"a\" & colon & \"b\""), vec!["a:b"]);
    assert_eq!(run("put \"a\" & slash & \"b\""), vec!["a/b"]);
    assert_eq!(run("put \"a\" & backslash & \"b\""), vec!["a\\b"]);
    assert_eq!(run("put \"a\" & space & \"b\""), vec!["a b"]);
    assert_eq!(run("put quote & \"hi\" & quote"), vec!["\"hi\""]);
    assert_eq!(run("put \"a\" & crlf & \"b\""), vec!["a\r\nb"]);
}

#[test]
fn character_constants_have_the_right_codes() {
    assert_eq!(run("put charToNum(tab)"), vec!["9"]);
    assert_eq!(run("put charToNum(return)"), vec!["10"]);
    assert_eq!(run("put charToNum(cr)"), vec!["10"]);
    assert_eq!(run("put charToNum(lf)"), vec!["10"]);
    assert_eq!(run("put charToNum(linefeed)"), vec!["10"]);
    assert_eq!(run("put charToNum(formfeed)"), vec!["12"]);
    assert_eq!(run("put charToNum(eof)"), vec!["4"]);
    assert_eq!(run("put charToNum(null)"), vec!["0"]);
    assert_eq!(run("put charToNum(space)"), vec!["32"]);
    assert_eq!(run("put charToNum(quote)"), vec!["34"]);
    assert_eq!(run("put charToNum(comma)"), vec!["44"]);
    assert_eq!(run("put charToNum(colon)"), vec!["58"]);
    assert_eq!(run("put charToNum(slash)"), vec!["47"]);
    assert_eq!(run("put charToNum(backslash)"), vec!["92"]);
    assert_eq!(run("put length(crlf)"), vec!["2"]);
    assert_eq!(run("put lf = linefeed"), vec!["true"]);
}

#[test]
fn constants_are_case_insensitive() {
    assert_eq!(run("put length(CRLF)"), vec!["2"]);
    assert_eq!(run("put TAB = tab"), vec!["true"]);
    assert_eq!(run("put Comma = comma"), vec!["true"]);
}

#[test]
fn a_tab_can_be_the_item_delimiter() {
    let script = "set the itemDelimiter to tab\nput item 2 of (\"a\" & tab & \"b\" & tab & \"c\")";
    assert_eq!(run(script), vec!["b"]);
}

#[test]
fn the_new_constants_cannot_be_assigned_either() {
    assert!(run_err("put 1 into null").message.contains("constant"));
    assert!(run_err("put 1 into slash").message.contains("constant"));
    assert!(run_err("put 1 into crlf").message.contains("constant"));
}

// ----- shell access ----------------------------------------------------------

/// A host that implements only what is required, so it denies shell access.
struct Silent;

impl Host for Silent {
    fn message(&mut self, _text: &str) {}
}

#[test]
fn shell_access_is_denied_unless_the_host_allows_it() {
    let mut interp = Interpreter::new();
    let mut host = Silent;
    let err = interp
        .run_source("put shell(\"echo hi\")", &mut host)
        .unwrap_err();
    assert!(err.message.contains("does not allow"));
    let err = interp
        .run_source("do \"echo hi\" as sh", &mut host)
        .unwrap_err();
    assert!(err.message.contains("does not allow"));
}

#[test]
fn do_needs_a_known_shell() {
    assert!(run_err("do \"ls\" as klingon")
        .message
        .contains("Unknown language"));
    // Without `as`, the text is xTalk (DO-1), and `ls` is no command.
    assert!(run_err("do \"ls\"").message.contains("Can't understand"));
}

#[cfg(unix)]
mod shell_tests {
    use super::*;
    use crate::Status;

    #[test]
    fn the_shell_function_returns_standard_output() {
        assert_eq!(run("put shell(\"printf hello\")"), vec!["hello"]);
        assert_eq!(run("put shell(\"echo hi\")"), vec!["hi\n"]);
        assert_eq!(run("put word 2 of shell(\"printf 'a b c'\")"), vec!["b"]);
        assert_eq!(run("put the length of shell(\"uname\") > 0"), vec!["true"]);
    }

    #[test]
    fn the_shell_function_sets_the_result_to_the_exit_status() {
        assert_eq!(
            run("put shell(\"exit 3\") & \"/\" & the result"),
            vec!["/3"]
        );
        assert_eq!(run("put shell(\"true\") & the result"), vec!["0"]);
    }

    #[test]
    fn standard_error_is_discarded() {
        assert_eq!(run("put shell(\"printf out; echo err 1>&2\")"), vec!["out"]);
        assert_eq!(
            run("put shell(\"printf out; echo err 1>&2\") is \"out\""),
            vec!["true"]
        );
    }

    #[test]
    fn do_as_shell_stores_output_in_it() {
        assert_eq!(run("do \"printf hi\" as sh\nput it"), vec!["hi"]);
        assert_eq!(run("do \"printf hi\" as shell\nput it"), vec!["hi"]);
        assert_eq!(run("do \"exit 2\" as sh\nput the result"), vec!["2"]);
    }

    #[test]
    fn do_as_shell_pauses_the_script_but_not_the_host() {
        let mut interp = Interpreter::new();
        let mut host = Capture::default();
        interp
            .load("put \"before\"\ndo \"sleep 0.2; printf done\" as sh\nput it")
            .unwrap();
        let status = interp.run(&mut host).unwrap();
        assert!(matches!(status, Status::Sleeping(_)));
        assert_eq!(host.out, vec!["before"]);
        // Keep resuming, as a host's event loop would.
        loop {
            match interp.run(&mut host).unwrap() {
                Status::Finished => break,
                Status::Sleeping(_) => std::thread::sleep(Duration::from_millis(10)),
                Status::Waiting => panic!("nothing here answers later"),
                Status::Idle(_) => panic!("nothing here sends messages later"),
            }
        }
        assert_eq!(host.out, vec!["before", "done"]);
    }

    #[test]
    fn a_missing_command_is_an_exit_status_not_an_error() {
        let script = "put shell(\"nosuchcommand_xyz 2>/dev/null\") & \"/\" & the result";
        assert_eq!(run(script), vec!["/127"]);
    }
}

// ----- the object model ------------------------------------------------------

#[test]
fn a_new_engine_has_one_stack_with_one_card() {
    assert_eq!(run("put the number of stacks"), vec!["1"]);
    assert_eq!(run("put the number of cards"), vec!["1"]);
    assert_eq!(run("put the number of backgrounds"), vec!["0"]);
    assert_eq!(run("put the short name of this stack"), vec!["Untitled"]);
    assert_eq!(run("put the number of this card"), vec!["1"]);
}

#[test]
fn the_object_tree_can_be_listed() {
    let interp = Interpreter::new();
    let listing = interp.describe_objects();
    assert!(listing.contains("stack id 1 \"Untitled\" *"));
    assert!(listing.contains("card id 2 \"\" *"));
}

#[test]
fn creating_and_reading_controls() {
    assert_eq!(
        run("create button \"OK\"\nput it"),
        vec!["button id 3 of card id 2 of stack \"Untitled\""]
    );
    let script = "create button \"OK\"\nput the short name of button 1\nput the number of buttons";
    assert_eq!(run(script), vec!["OK", "1"]);
    assert_eq!(
        run("create button \"OK\"\nput the short name of button id 3"),
        vec!["OK"]
    );
}

#[test]
fn objects_by_number_name_and_position() {
    let script = r#"
create button "A"
create button "B"
put the short name of button 2
put the short name of button "A"
put the short name of the first button
put the short name of last button
"#;
    assert_eq!(run(script), vec!["B", "A", "A", "B"]);
}

#[test]
fn a_field_is_a_container() {
    let script = r#"
create field "msg"
put "hello world" into field "msg"
put field "msg"
put word 2 of field "msg"
put the text of field 1
put "big" before field "msg"
put field "msg"
put "X" into word 2 of field "msg"
put field 1
"#;
    assert_eq!(
        run(script),
        vec![
            "hello world",
            "world",
            "hello world",
            "bighello world",
            "bighello X"
        ]
    );
}

#[test]
fn arithmetic_and_delete_work_on_fields() {
    let script =
        "create field \"n\"\nput 5 into field \"n\"\nadd 2 to field \"n\"\nput field \"n\"";
    assert_eq!(run(script), vec!["7"]);
    let script = "create field \"f\"\nput \"a b c\" into field \"f\"\ndelete word 2 of field \"f\"\nput field \"f\"";
    assert_eq!(run(script), vec!["a c"]);
}

#[test]
fn only_fields_and_buttons_hold_text() {
    let err = run_err("create graphic \"G\"\nput \"x\" into graphic 1");
    assert!(err.message.contains("only put text into a field"));
}

#[test]
fn rectangles() {
    let script = r#"
create button "B"
set the rect of button 1 to "10,20,110,50"
put the width of button 1
put the height of button 1
put the left of button 1
set the left of button 1 to 50
put the rect of button 1
set the width of button 1 to 40
put the rect of button 1
set the loc of button 1 to "100,100"
put the rect of button 1
"#;
    assert_eq!(
        run(script),
        vec![
            "100",
            "30",
            "10",
            "50,20,150,50",
            "50,20,90,50",
            "80,85,120,115"
        ]
    );
}

#[test]
fn show_hide_and_boolean_properties() {
    let script = "create button \"B\"\nput the visible of button 1\nhide button 1\nput the visible of button 1\nshow button 1\nput the visible of button 1";
    assert_eq!(run(script), vec!["true", "false", "true"]);
    let err = run_err("create button \"B\"\nset the visible of button 1 to maybe");
    assert!(err.message.contains("true or false"));
}

#[test]
fn custom_properties() {
    let script = "create button \"B\"\nput the colour of button 1 & \"|\"\nset the colour of button 1 to red\nput the colour of button 1";
    assert_eq!(run(script), vec!["|", "red"]);
}

#[test]
fn some_properties_are_read_only() {
    assert!(run_err("set the id of this card to 5")
        .message
        .contains("can't be changed"));
    assert_eq!(
        run("create button \"B\"\nput the id of button 1 > 0"),
        vec!["true"]
    );
    assert_eq!(
        run("create button \"B\"\nput the number of button 1"),
        vec!["1"]
    );
}

#[test]
fn objects_inside_other_objects() {
    let script = r#"
create card
create button "Two"
go to card 1
put the short name of button 1 of card 2
put the number of buttons of card 2
put the number of buttons
"#;
    assert_eq!(run(script), vec!["Two", "1", "0"]);
}

#[test]
fn an_object_reference_can_be_kept_in_a_variable() {
    let script =
        "create button \"A\"\nput it into r\nset the name of r to \"Z\"\nput the short name of button 1";
    assert_eq!(run(script), vec!["Z"]);
}

#[test]
fn moving_between_cards() {
    let script = r#"
create card
put the number of cards
put the number of this card
go to card 1
put the number of this card
go next
put the number of this card
go previous
put the number of this card
go last
put the number of this card
go first
put the number of this card
"#;
    assert_eq!(run(script), vec!["2", "2", "1", "2", "1", "2", "1"]);
}

#[test]
fn going_to_a_card_sends_close_and_open_messages() {
    let script = r#"
create card
set the script of card 1 to "on closeCard; put leaving; end closeCard"
set the script of card 2 to "on openCard; put arriving; end openCard"
go to card 1
go to card 2
"#;
    assert_eq!(run(script), vec!["leaving", "arriving"]);
}

#[test]
fn several_stacks() {
    let script = r#"
create stack "Second"
put the short name of this stack
put the number of stacks
go to stack "Untitled"
put the short name of this stack
put the number of this card
"#;
    assert_eq!(run(script), vec!["Second", "2", "Untitled", "1"]);
}

#[test]
fn deleting_objects() {
    let script = "create button \"A\"\ncreate button \"B\"\ndelete button 1\nput the number of buttons\nput the short name of button 1";
    assert_eq!(run(script), vec!["1", "B"]);
    assert!(run_err("delete card 1").message.contains("last card"));
    assert_eq!(
        run("create card\ndelete card 2\nput the number of this card"),
        vec!["1"]
    );
    let err =
        run_err("create button \"A\"\nput it into r\ndelete button 1\nput the short name of r");
    assert!(err.message.contains("no longer exists"));
}

#[test]
fn object_errors() {
    assert!(run_err("put the short name of button 9")
        .message
        .contains("There is no button"));
    assert!(run_err("put the short name of x")
        .message
        .contains("Expected an object"));
    assert!(run_err("create button \"A\" in card 9")
        .message
        .contains("There is no card"));
}

// ----- the generic part kind and resource objects (OBJ-13, OBJ-14) ------------

#[test]
fn part_control_and_widget_mean_any_control() {
    let script = r#"
create graphic "OK"
create field "Notes"
put the number of parts
put the number of controls
put the number of widgets
put the short name of part 2
put part 1
put "hello" into field "Notes"
put control "Notes"
"#;
    // `part 1` is a graphic, so its value is its reference; `control "Notes"`
    // is a field, so its value is its text, as for any field reference.
    assert_eq!(
        run(script),
        vec![
            "2",
            "2",
            "2",
            "Notes",
            "graphic id 3 of stack id 1",
            "hello"
        ]
    );
}

#[test]
fn a_part_reference_by_id_finds_any_control() {
    let script = r#"
create button "OK"
put the short name of part id 3
put the short name of button id 3
"#;
    assert_eq!(run(script), vec!["OK", "OK"]);
    // A button id is not a field id, but it is a part id.
    assert!(
        run_err("create button \"OK\"\nput the short name of field id 3")
            .message
            .contains("There is no field id 3")
    );
}

#[test]
fn a_plain_part_can_be_created() {
    let script = r#"
create part "Spacer"
put it
put the rect of part "Spacer"
set the width of part "Spacer" to 40
put the rect of it
"#;
    assert_eq!(
        run(script),
        vec![
            "part id 3 of card id 2 of stack \"Untitled\"",
            "0,0,100,100",
            "0,0,40,100"
        ]
    );
}

#[test]
fn clips_belong_to_the_stack() {
    let script = r#"
create audioClip "beep"
put it
create videoClip "intro"
put it
put the number of audioClips
put the number of videoClips
put the loudness of audioClip "beep"
put the owner of videoClip 1
put the number of parts
"#;
    assert_eq!(
        run(script),
        vec![
            "audioClip id 3 of stack \"Untitled\"",
            "videoClip id 4 of stack \"Untitled\"",
            "1",
            "1",
            "100",
            "stack id 1",
            "0"
        ]
    );
}

#[test]
fn clips_have_no_rect_and_stay_with_their_stack() {
    let script = r#"
create audioClip "beep"
put the width of audioClip 1
create card
put the number of audioClips
delete audioClip "beep"
put the number of audioClips
"#;
    assert_eq!(run(script), vec!["", "1", "0"]);
    assert!(run_err("create audioClip \"beep\" in card 1")
        .message
        .contains("An audioClip can only be made in a stack"));
}

#[test]
fn a_clip_script_handles_a_message_and_passes_to_the_stack() {
    let script = r#"
create videoClip "intro"
set the script of videoClip 1 to "on play; put the short name of me; pass play; end play"
set the script of this stack to "on play; put stack; end play"
send play to videoClip "intro"
"#;
    assert_eq!(run(script), vec!["intro", "stack"]);
}

// ----- object scripts and messages -------------------------------------------

#[test]
fn a_button_script_handles_a_message() {
    let script = r#"
create button "OK"
set the script of button 1 to "on mouseUp; put clicked; end mouseUp"
send mouseUp to button 1
"#;
    assert_eq!(run(script), vec!["clicked"]);
    assert_eq!(
        run("create button \"OK\"\nset the script of button 1 to \"on mouseUp; put clicked; end mouseUp\"\nput the script of button 1"),
        vec!["on mouseUp; put clicked; end mouseUp"]
    );
}

#[test]
fn a_message_travels_up_the_path() {
    let script = r#"
create button "OK"
set the script of this card to "on mouseUp; put handledbycard; end mouseUp"
send mouseUp to button 1
"#;
    assert_eq!(run(script), vec!["handledbycard"]);
}

#[test]
fn pass_sends_the_message_on() {
    let script = r#"
create button "OK"
set the script of this card to "on mouseUp; put second; end mouseUp"
set the script of button 1 to "on mouseUp; put first; pass mouseUp; end mouseUp"
send mouseUp to button 1
"#;
    assert_eq!(run(script), vec!["first", "second"]);
    let script = r#"
create button "OK"
set the script of button 1 to "on mouseUp; put first; pass mouseUp; put never; end mouseUp"
send mouseUp to button 1
"#;
    assert_eq!(run(script), vec!["first"]);
}

#[test]
fn me_and_the_target() {
    let script = r#"
create button "OK"
set the script of this card to "on mouseUp; put the short name of the target; end mouseUp"
send mouseUp to button "OK"
"#;
    assert_eq!(run(script), vec!["OK"]);
    let script = r#"
create button "OK"
set the script of button 1 to "on mouseUp; put the short name of me; end mouseUp"
send mouseUp to button 1
"#;
    assert_eq!(run(script), vec!["OK"]);
    assert!(run_err("put the short name of me").message.contains("'me'"));
}

#[test]
fn engine_level_handlers_are_the_last_stop() {
    let script = "on hello\n  put hi\nend hello\ncreate button \"OK\"\nsend hello to button 1";
    assert_eq!(run(script), vec!["hi"]);
}

#[test]
fn unhandled_messages() {
    let script = "create button \"OK\"\nsend mouseUp to button 1\nput done";
    assert_eq!(run(script), vec!["done"]);
    let err = run_err("create button \"OK\"\nsend nosuchmessage to button 1");
    assert!(err.message.contains("Can't understand"));
}

#[test]
fn a_script_can_call_a_handler_further_up() {
    let script = r#"
create button "OK"
set the script of this card to "on helper; put helped; end helper"
set the script of button 1 to "on mouseUp; helper; end mouseUp"
send mouseUp to button 1
helper
"#;
    assert_eq!(run(script), vec!["helped", "helped"]);
}

#[test]
fn an_object_script_can_define_a_function() {
    let script = "set the script of this card to \"function double n; return n * 2; end double\"\nput double(4)";
    assert_eq!(run(script), vec!["8"]);
}

#[test]
fn script_errors_are_reported_when_the_script_is_set() {
    let err = run_err("set the script of this card to \"on foo; put 1\"");
    assert!(err.message.contains("script has an error"));
    let err = run_err("set the script of this card to \"put 1\"");
    assert!(err.message.contains("only contain handlers"));
}

// ----- dialog forms of answer and ask (DLG-1 to DLG-3) -----------------------

/// Run a script with these dialog replies and return the host afterwards.
fn run_choosing(src: &str, choices: Vec<Option<String>>) -> Capture {
    let mut interp = Interpreter::new();
    let mut host = Capture {
        choices,
        ..Capture::default()
    };
    interp
        .run_source(src, &mut host)
        .expect("script should run");
    host
}

#[test]
fn each_dialog_form_reaches_the_host() {
    let script = r#"
answer file "Open which?" of type "txt" or "md"
ask file "Save as:" with "notes.txt"
answer folder "Where?"
answer color with "red"
answer colour
answer effect
answer record
"#;
    let host = run_choosing(script, vec![]);
    assert_eq!(
        host.dialogs,
        vec![
            "AnswerFile|Open which?||txt/md",
            "AskFile|Save as:|notes.txt|",
            "AnswerFolder|Where?||",
            "AnswerColor||red|",
            "AnswerColor|||",
            "AnswerEffect|||",
            "AnswerRecord|||",
        ]
    );
}

#[test]
fn a_dialog_choice_goes_in_it() {
    let script = r#"
answer file "Open:"
put it
put the result
"#;
    let host = run_choosing(script, vec![Some("/tmp/a.txt".to_string())]);
    assert_eq!(host.out, vec!["/tmp/a.txt", ""]);
}

#[test]
fn a_cancelled_dialog_empties_it_and_sets_the_result() {
    let script = r#"
put "old" into it
answer folder "Where?"
put "[" & it & "]"
put the result
"#;
    let host = run_choosing(script, vec![None]);
    assert_eq!(host.out, vec!["[]", "Cancel"]);
}

#[test]
fn the_headless_default_accepts_the_suggestion_or_cancels() {
    let script = r#"
ask file "Save as:" with "notes.txt"
put it
answer file "Open:"
put the result
"#;
    assert_eq!(run(script), vec!["notes.txt", "Cancel"]);
}

#[test]
fn dialog_parts_can_be_expressions() {
    let script = r#"
put "notes" into tName
ask file "Save" && tName & ":" with tName & ".txt"
put it
"#;
    let host = run_choosing(script, vec![]);
    assert_eq!(host.dialogs, vec!["AskFile|Save notes:|notes.txt|"]);
    assert_eq!(host.out, vec!["notes.txt"]);
}

#[test]
fn dialog_words_are_still_variables_elsewhere() {
    // `file` and `color` are not reserved: these answer a variable's value.
    let script = r#"
put "a.txt" into file
answer file & "!"
put it
put "blue" into color
answer color & " sky"
put it
"#;
    let host = run_full(script);
    assert!(host.dialogs.is_empty());
    assert_eq!(host.prompts, vec!["a.txt!|OK", "blue sky|OK"]);
    assert_eq!(host.out, vec!["OK", "OK"]);
}

// ----- saving and opening stacks (SFM-1 to SFM-6) ----------------------------

/// Run `first` in one engine, then `second` in a new engine that sees the
/// files the first one saved, as if the program had been started again.
fn run_twice(first: &str, second: &str) -> Capture {
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(first, &mut host)
        .expect("first script should run");
    host.out.clear();
    Interpreter::new()
        .run_source(second, &mut host)
        .expect("second script should run");
    host
}

const BUILD_DEMO: &str = r#"
create stack "Demo"
set the script of this stack to "on hello; put stackGreeting; end hello"
create button "OK"
set the rect of button "OK" to "10,10,90,34"
set the script of button "OK" to "on mouseUp; hello; end mouseUp"
create field "Notes"
put "line one" & return & "line two" into field "Notes"
set the shoeSize of button "OK" to 42
create card "Second"
create audioClip "beep"
save this stack as "demo.xtstack.html"
"#;

#[test]
fn a_saved_stack_opens_again_with_its_parts_and_scripts() {
    let host = run_twice(
        BUILD_DEMO,
        r#"
open stack "demo.xtstack.html"
put the short name of this stack
put the number of cards
put the short name of card 2
put the rect of button "OK" of card 1
put line 2 of field "Notes" of card 1
put the shoeSize of button "OK" of card 1
put the number of audioClips
send mouseUp to button "OK" of card 1
put the filename of this stack
"#,
    );
    assert_eq!(
        host.out,
        vec![
            "Demo",
            "2",
            "Second",
            "10,10,90,34",
            "line two",
            "42",
            "1",
            "stackGreeting",
            "demo.xtstack.html"
        ]
    );
}

#[test]
fn a_saved_tree_holds_only_what_differs_from_the_defaults() {
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(
            "create button \"OK\"\nset the hilite of button 1 to true\nsave this stack as \"a\"",
            &mut host,
        )
        .expect("script should run");
    let stack = &host.files["a"];
    assert_eq!(stack.kind, "stack");
    assert_eq!(
        stack.props,
        vec![("name".to_string(), Value::from("Untitled"))]
    );
    let card = &stack.children[0];
    assert_eq!(card.kind, "card");
    assert_eq!(card.background, None);
    let button = &card.children[0];
    assert_eq!(
        button.props,
        vec![
            ("hilite".to_string(), Value::from("true")),
            ("name".to_string(), Value::from("OK"))
        ]
    );
}

#[test]
fn saving_again_uses_the_same_file() {
    let host = run_twice(
        r#"
save this stack as "a.xtstack.html"
create button "Later"
save this stack
"#,
        r#"
open stack "a.xtstack.html"
put the number of buttons
"#,
    );
    assert_eq!(host.out, vec!["1"]);
}

#[test]
fn saving_needs_a_file_name_the_first_time() {
    assert!(run_err("save this stack")
        .message
        .contains("This stack has no file yet"));
    assert!(run_err("save stack \"Untitled\" as \"\"")
        .message
        .contains("empty"));
}

#[test]
fn only_a_clashing_stack_id_changes() {
    // Every new engine starts with stack id 1, so a saved copy of the
    // default stack clashes when opened in a new engine. The stack gets a
    // new id; the objects in it keep theirs (SFM-3, OBJ-15).
    let host = run_twice(
        r#"
create button "OK"
save this stack as "u"
"#,
        r#"
open stack "u"
put the number of stacks
put the id of this stack
put the id of button "OK"
put the short name of button id 3
"#,
    );
    assert_eq!(host.out, vec!["2", "2", "3", "OK"]);
}

#[test]
fn ids_are_kept_when_they_are_free() {
    let host = run_twice(
        BUILD_DEMO,
        r#"
open stack "demo.xtstack.html"
put the id of button "OK" of card 1
"#,
    );
    // Background 1, card 2, button 3, as in the first engine.
    assert_eq!(host.out, vec!["3"]);
}

#[test]
fn opening_a_file_twice_does_not_load_it_twice() {
    let host = run_twice(
        BUILD_DEMO,
        r#"
open stack "demo.xtstack.html"
open stack "demo.xtstack.html"
put the number of stacks
"#,
    );
    assert_eq!(host.out, vec!["2"]);
}

#[test]
fn opening_a_stack_sends_open_card() {
    let host = run_twice(
        r#"
create stack "Greeter"
set the script of this stack to "on openCard; put welcome; end openCard"
save this stack as "g"
"#,
        "open stack \"g\"",
    );
    assert_eq!(host.out, vec!["welcome"]);
}

#[test]
fn a_broken_stack_is_not_opened_at_all() {
    let mut host = Capture::default();
    let mut tree = PartNode {
        kind: "stack".to_string(),
        id: 10,
        ..PartNode::default()
    };
    tree.children.push(PartNode {
        kind: "card".to_string(),
        id: 11,
        background: Some(99),
        ..PartNode::default()
    });
    host.files.insert("bad".to_string(), tree.clone());
    let mut interp = Interpreter::new();
    let err = interp
        .run_source("open stack \"bad\"", &mut host)
        .expect_err("should fail");
    assert!(err.message.contains("background id 99"));

    // A script with an error also stops the whole stack from opening.
    tree.children[0].background = None;
    tree.children[0].script = "on mouseUp\nput (\nend mouseUp".to_string();
    host.files.insert("bad".to_string(), tree);
    let err = interp
        .run_source("open stack \"bad\"", &mut host)
        .expect_err("should fail");
    assert!(err.message.contains("In the script of card"));
    interp
        .run_source("put the number of stacks", &mut host)
        .expect("should run");
    assert_eq!(host.out.last().map(String::as_str), Some("1"));
}

#[test]
fn a_host_without_files_says_so() {
    struct NoFiles;
    impl Host for NoFiles {
        fn message(&mut self, _text: &str) {}
    }
    let err = Interpreter::new()
        .run_source("save this stack as \"x\"", &mut NoFiles)
        .expect_err("should fail");
    assert!(err.message.contains("can't save stacks"));
}

#[test]
fn save_and_open_are_still_handler_names() {
    let script = r#"
on save
  put "saving"
end save
on open what
  put "opening" && what
end open
save
open "door"
"#;
    assert_eq!(run(script), vec!["saving", "opening door"]);
}

// ----- host calls answered later (HST-1 to HST-3) ----------------------------

/// A host that answers every dialog and file call later, as a browser host
/// does. The test plays the person (or the browser) by calling `reply`.
fn later_host() -> Capture {
    Capture {
        later: true,
        ..Capture::default()
    }
}

#[test]
fn a_dialog_answered_later_pauses_the_script() {
    let mut interp = Interpreter::new();
    let mut host = later_host();
    interp
        .load("put \"before\"\nanswer \"Sure?\" with \"Yes\" or \"No\"\nput it")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    assert!(interp.is_waiting());
    assert_eq!(host.out, vec!["before"]);
    // Running again without a reply just keeps waiting, and asks nothing new.
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    assert_eq!(host.prompts.len(), 1);

    interp.reply(HostReply::Button(1)).unwrap();
    assert!(!interp.is_waiting());
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.out, vec!["before", "No"]);
}

#[test]
fn every_kind_of_host_call_can_be_answered_later() {
    let mut interp = Interpreter::new();
    let mut host = later_host();
    interp
        .load(
            r#"
ask "Name?"
put "name: " & it
answer file "Open:"
put "file: " & it & " " & the result
save this stack as "s"
put "saved " & the filename of this stack
open stack "other"
put "opened " & the short name of this stack
"#,
        )
        .unwrap();
    let mut other = PartNode {
        kind: "stack".to_string(),
        id: 50,
        props: vec![("name".to_string(), Value::from("Other"))],
        ..PartNode::default()
    };
    other.children.push(PartNode {
        kind: "card".to_string(),
        id: 51,
        ..PartNode::default()
    });
    let replies = vec![
        HostReply::Text(Some("Ada".to_string())),
        HostReply::Text(None),
        HostReply::Saved(Ok(())),
        HostReply::Opened(Ok(other)),
    ];
    for reply in replies {
        assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
        interp.reply(reply).unwrap();
    }
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(
        host.out,
        vec!["name: Ada", "file:  Cancel", "saved s", "opened Other"]
    );
}

#[test]
fn a_function_can_wait_in_the_middle_of_an_expression() {
    // The VM keeps its own frames, so a dialog inside a function called
    // from an expression pauses and resumes like any other.
    let mut interp = Interpreter::new();
    let mut host = later_host();
    interp
        .load(
            r#"
function pick
  ask "Number?"
  return it * 2
end pick
put pick() + 1
"#,
        )
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    interp
        .reply(HostReply::Text(Some("20".to_string())))
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.out, vec!["41"]);
}

#[test]
fn an_error_given_as_a_reply_can_be_caught() {
    let mut interp = Interpreter::new();
    let mut host = later_host();
    interp
        .load(
            r#"
try
  open stack "missing"
catch e
  put "caught: " & e
end try
"#,
        )
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    interp
        .reply(HostReply::Opened(Err(XtError::new("no such file"))))
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
    assert_eq!(host.out, vec!["caught: no such file"]);
}

#[test]
fn wrong_or_extra_replies_are_refused() {
    let mut interp = Interpreter::new();
    let mut host = later_host();
    assert!(interp
        .reply(HostReply::Button(0))
        .unwrap_err()
        .message
        .contains("Nothing is waiting"));
    interp.load("ask \"Name?\"").unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    assert!(interp
        .reply(HostReply::Button(0))
        .unwrap_err()
        .message
        .contains("waiting for a text reply"));
    interp.reply(HostReply::Text(None)).unwrap();
    assert!(interp
        .reply(HostReply::Text(None))
        .unwrap_err()
        .message
        .contains("already been given"));
    assert_eq!(interp.run(&mut host).unwrap(), Status::Finished);
}

#[test]
fn run_to_end_cannot_wait_for_a_host() {
    let mut interp = Interpreter::new();
    let mut host = later_host();
    let err = interp.run_source("answer \"Hi\"", &mut host).unwrap_err();
    assert!(err.message.contains("use run and reply"));
    // The engine is ready for the next script, with nothing left waiting.
    assert!(!interp.is_waiting());
    host.later = false;
    interp.run_source("put 1", &mut host).unwrap();
    assert_eq!(host.out, vec!["1"]);
}

// ----- ids are numbered per stack (OBJ-15, OBJ-16) ---------------------------

#[test]
fn each_stack_numbers_its_own_objects() {
    let script = r#"
create button "First"
put it into a
create stack "Two"
create button "Second"
put it into b
put a
put b
put the short name of a
put the short name of b
put the short name of button id 3
put the short name of button id 3 of stack "Untitled"
put the id of this stack
"#;
    assert_eq!(
        run(script),
        vec![
            "button id 3 of card id 2 of stack \"Untitled\"",
            "button id 3 of card id 2 of stack \"Two\"",
            "First",
            "Second",
            "Second",
            "First",
            "2"
        ]
    );
}

#[test]
fn a_short_reference_means_the_current_stack() {
    let script = r#"
create button "First"
create stack "Two"
create button "Second"
put the short name of "button id 3"
go stack "Untitled"
put the short name of "button id 3"
"#;
    assert_eq!(run(script), vec!["Second", "First"]);
}

#[test]
fn a_reference_to_a_deleted_stack_says_so() {
    let script = r#"
create stack "Two"
create button "B"
put it into b
delete stack "Two"
put the short name of b
"#;
    assert!(run_err(script)
        .message
        .contains("button id 3 of card id 2 of stack \"Two\" no longer exists"));
}

// ----- the value type: text or array (VAL-10 to VAL-15) ----------------------

/// An array {"name": "Ada", "langs": {"1": "xTalk", "2": "Rust"}}, built in
/// Rust because there is no array syntax yet.
fn sample_array() -> Value {
    let mut langs = Array::new();
    langs.set("1", Value::from("xTalk"));
    langs.set("2", Value::from("Rust"));
    let mut person = Array::new();
    person.set("name", Value::from("Ada"));
    person.set("langs", Value::from(langs));
    Value::from(person)
}

/// Run `src` with the variable `a` holding the sample array.
fn with_array(src: &str) -> (Interpreter, Capture) {
    let mut interp = Interpreter::new();
    interp.set_variable("a", sample_array()).unwrap();
    let mut host = Capture::default();
    interp
        .run_source(src, &mut host)
        .expect("script should run");
    (interp, host)
}

#[test]
fn an_array_survives_put_get_and_globals() {
    let (interp, _) = with_array(
        r#"
put a into b
get b
put it into c
global g
put c into g
"#,
    );
    for name in ["b", "c", "it", "g"] {
        assert_eq!(
            interp.variable(name),
            Some(sample_array()),
            "variable {name}"
        );
    }
}

#[test]
fn an_array_passes_through_handlers_and_the_result() {
    let (interp, _) = with_array(
        r#"
function same x
  return x
end same
on keep x
  return x
end keep
put same(a) into b
keep a
put the result into c
"#,
    );
    assert_eq!(interp.variable("b"), Some(sample_array()));
    assert_eq!(interp.variable("c"), Some(sample_array()));
}

#[test]
fn an_array_used_as_text_is_empty() {
    let (_, host) = with_array(
        r#"
put a
put a & "x"
put the length of a
put a is empty
"#,
    );
    assert_eq!(host.out, vec!["", "x", "0", "true"]);
}

#[test]
fn built_in_functions_see_an_array_argument_as_empty_text() {
    let (_, host) = with_array(
        r#"
on report x
  put "[" & param(1) & "]"
end report
report a
"#,
    );
    assert_eq!(host.out, vec!["[]"]);
}

#[test]
fn putting_text_before_or_after_an_array_makes_text() {
    let (interp, _) = with_array("put \"x\" after a");
    assert_eq!(interp.variable("a"), Some(Value::from("x")));
}

#[test]
fn the_prompt_lists_an_array_as_an_array() {
    let (interp, _) = with_array("put 1 into n");
    let vars = interp.variables();
    assert!(vars.contains(&("a".to_string(), "(an array of 2 entries)".to_string())));
    assert!(vars.contains(&("n".to_string(), "1".to_string())));
}

#[test]
fn set_variable_refuses_constants() {
    let mut interp = Interpreter::new();
    assert!(interp
        .set_variable("Empty", Value::from("x"))
        .unwrap_err()
        .message
        .contains("constant"));
    assert_eq!(interp.variable("never set"), None);
}

// ----- array syntax (ARR-1 to ARR-7) -----------------------------------------

#[test]
fn elements_are_stored_and_read_by_key() {
    let script = r#"
put "Ada" into a["name"]
put 36 into a["age"]
put a["name"]
put a["NAME"]
put a["age"] + 1
put "[" & a["missing"] & "]"
"#;
    assert_eq!(run(script), vec!["Ada", "Ada", "37", "[]"]);
}

#[test]
fn a_number_key_is_its_text() {
    // a[1] and a["1"] are one element, as in LiveCode Script.
    let script = r#"
put "first" into a[1]
put a["1"]
put "second" into a["2"]
put a[1 + 1]
put the number of elements in a
"#;
    assert_eq!(run(script), vec!["first", "second", "2"]);
}

#[test]
fn keys_can_be_any_expression() {
    let script = r#"
put "k" into tKey
put 1 into a[tKey & 2]
put a["k2"]
repeat with i = 1 to 3
  put i * i into squares[i]
end repeat
put squares[3]
"#;
    assert_eq!(run(script), vec!["1", "9"]);
}

#[test]
fn arrays_nest() {
    let script = r#"
put "Madrid" into capitals["Spain"]["name"]
put 3165000 into capitals["Spain"]["population"]
put capitals["spain"]["NAME"]
put the number of elements in capitals["Spain"]
put capitals["Spain"] is an array
put "[" & capitals["Spain"]["missing"]["deeper"] & "]"
"#;
    assert_eq!(run(script), vec!["Madrid", "2", "true", "[]"]);
}

#[test]
fn the_keys_come_one_per_line_sorted() {
    let script = r#"
put 1 into a["banana"]
put 2 into a["Apple"]
put 3 into a["cherry"]
put the keys of a
put the number of lines of the keys of a
put "[" & the keys of "plain text" & "]"
"#;
    assert_eq!(run(script), vec!["Apple\nbanana\ncherry", "3", "[]"]);
}

#[test]
fn is_an_array_tells_arrays_from_text() {
    let script = r#"
put 1 into a["x"]
put "hello" into t
put a is an array
put t is an array
put t is not an array
put a is not an array
put a is a array
"#;
    assert_eq!(run(script), vec!["true", "false", "true", "false", "true"]);
}

#[test]
fn storing_an_element_into_text_makes_an_array() {
    let script = r#"
put "plain" into v
put 1 into v["k"]
put v is an array
put v["k"]
"#;
    assert_eq!(run(script), vec!["true", "1"]);
}

#[test]
fn repeat_for_each_walks_keys_and_elements() {
    let script = r#"
put 1 into a["b"]
put 2 into a["a"]
put 3 into a["c"]
repeat for each key k in a
  put k & "=" & a[k]
end repeat
repeat for each element e in a
  put e
end repeat
repeat for each key k in "not an array"
  put "never"
end repeat
"#;
    assert_eq!(run(script), vec!["a=2", "b=1", "c=3", "2", "1", "3"]);
}

#[test]
fn next_and_exit_repeat_work_in_for_each() {
    let script = r#"
repeat with i = 1 to 5
  put i into a[i]
end repeat
repeat for each element e in a
  if e = 2 then next repeat
  if e = 4 then exit repeat
  put e
end repeat
"#;
    assert_eq!(run(script), vec!["1", "3"]);
}

#[test]
fn changing_the_array_inside_for_each_does_not_change_the_walk() {
    let script = r#"
put 1 into a["x"]
put 2 into a["y"]
repeat for each key k in a
  put 99 into a["z" & k]
  delete variable a["y"]
  put k
end repeat
put the number of elements in a
"#;
    assert_eq!(run(script), vec!["x", "y", "3"]);
}

#[test]
fn delete_variable_removes_elements_or_the_variable() {
    let script = r#"
put 1 into a["x"]
put 2 into a["y"]
put 3 into a["n"]["deep"]
delete variable a["x"]
delete a["y"]
delete variable a["n"]["deep"]
delete variable a["never there"]
put the keys of a
put the number of elements in a["n"]
delete variable a
put a
"#;
    // An unset variable evaluates to its own name, as in classic HyperTalk.
    assert_eq!(run(script), vec!["n", "0", "a"]);
}

#[test]
fn put_before_after_and_arithmetic_work_on_elements() {
    let script = r#"
put "middle" into a["s"]
put "<" before a["s"]
put ">" after a["s"]
put a["s"]
put 10 into a["count"]
add 5 to a["count"]
multiply a["count"] by 2
put a["count"]
"#;
    assert_eq!(run(script), vec!["<middle>", "30"]);
}

#[test]
fn chunks_of_elements_can_be_read_changed_and_deleted() {
    let script = r#"
put "one two three" into a["words"]
put word 2 of a["words"]
put "TWO" into word 2 of a["words"]
put a["words"]
delete word 1 of a["words"]
put a["words"]
"#;
    assert_eq!(run(script), vec!["two", "one TWO three", "TWO three"]);
}

#[test]
fn copies_of_arrays_are_independent() {
    let script = r#"
on change x
  put "changed" into x["k"]
  return x["k"]
end change
put "original" into a["k"]
put a into b
put "copy" into b["k"]
change a
put the result
put a["k"]
put b["k"]
"#;
    assert_eq!(run(script), vec!["changed", "original", "copy"]);
}

#[test]
fn global_arrays_work_across_handlers() {
    let script = r#"
on remember k, v
  global gStore
  put v into gStore[k]
end remember
remember "a", 1
remember "b", 2
global gStore
put the keys of gStore
"#;
    assert_eq!(run(script), vec!["a\nb"]);
}

#[test]
fn array_syntax_errors() {
    assert!(run_err("put a[1").message.contains("Expected ']' here"));
    assert!(run_err("put 1 into empty[\"x\"]")
        .message
        .contains("constant"));
    assert!(run_err("repeat for each thing w in x\nend repeat")
        .message
        .contains("Expected key, element, line"));
}

// ----- array and list literals (ARR-8, ARR-9) ---------------------------------

#[test]
fn an_array_literal_makes_a_keyed_array() {
    let script = r#"
put {"name": "Alice", "role": "Admin", "active": true} into tUser
put tUser["name"]
put tUser["active"]
put the keys of tUser
put tUser is an array
"#;
    assert_eq!(
        run(script),
        vec!["Alice", "true", "active\nname\nrole", "true"]
    );
}

#[test]
fn a_list_literal_numbers_its_items_from_one() {
    let script = r#"
put ["red", "green", "blue"] into tColors
put tColors[1]
put tColors[3]
put the number of elements in tColors
put the keys of tColors
"#;
    assert_eq!(run(script), vec!["red", "blue", "3", "1\n2\n3"]);
}

#[test]
fn literals_nest() {
    let script = r#"
put {"ports": [80, 443], "meta": {"version": 2}} into tConfig
put tConfig["ports"][2]
put tConfig["meta"]["version"]
put tConfig["ports"] is an array
"#;
    assert_eq!(run(script), vec!["443", "2", "true"]);
}

#[test]
fn literal_keys_and_values_are_expressions() {
    let script = r#"
put "na" into tPrefix
put 5 into n
put {tPrefix & "me": "Ada", 1: n * 2, "list": [n, n + 1]} into a
put a["name"]
put a["1"]
put a[1]
put a["list"][2]
"#;
    assert_eq!(run(script), vec!["Ada", "10", "10", "6"]);
}

#[test]
fn empty_literals_are_empty_arrays() {
    let script = r#"
put {} into a
put [] into b
put a is an array
put b is an array
put the number of elements in a
"#;
    assert_eq!(run(script), vec!["true", "true", "0"]);
}

#[test]
fn a_literal_replaces_the_whole_variable() {
    let script = r#"
put 1 into a["old"]
put {"new": 2} into a
put the keys of a
"#;
    assert_eq!(run(script), vec!["new"]);
}

#[test]
fn a_repeated_key_keeps_its_last_value() {
    assert_eq!(
        run("put {\"k\": 1, \"K\": 2} into a\nput a[\"k\"]\nput the number of elements in a"),
        vec!["2", "1"]
    );
}

#[test]
fn literals_may_span_lines_and_end_with_a_comma() {
    let script = r#"
put {
  "name": "Ada",
  "langs": [
    "xTalk",
    "Rust",
  ],
} into a
put a["langs"][2]
"#;
    assert_eq!(run(script), vec!["Rust"]);
}

#[test]
fn for_each_walks_a_long_list_in_order() {
    let script = r#"
put ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"] into tList
repeat for each element e in tList
  put e after tLetters
end repeat
put tLetters
"#;
    assert_eq!(run(script), vec!["abcdefghijk"]);
}

#[test]
fn literals_can_be_arguments_and_return_values() {
    let script = r#"
function pair a, b
  return [a, b]
end pair
on report x
  put the number of elements in x
end report
put pair("x", "y") into p
put p[2]
report {"a": 1, "b": 2}
report [1, 2, 3], "ignored"
"#;
    assert_eq!(run(script), vec!["y", "2", "3"]);
}

#[test]
fn an_unfinished_literal_asks_for_more_lines() {
    let err = crate::parse_script("put {\"a\": 1,").unwrap_err();
    assert!(err.incomplete, "{}", err.message);
    let err = crate::parse_script("put [1, 2").unwrap_err();
    assert!(err.incomplete, "{}", err.message);
}

#[test]
fn literal_syntax_errors() {
    assert!(run_err("put {\"a\" 1} into x")
        .message
        .contains("Expected ':' here"));
    assert!(run_err("put [1 2] into x")
        .message
        .contains("Expected ',' or ']' here"));
    assert!(run_err("put {\"a\": 1 \"b\": 2} into x")
        .message
        .contains("Expected ',' or '}' here"));
}

// ----- split and combine (ARR-10, ARR-11) ------------------------------------

#[test]
fn split_by_one_delimiter_numbers_the_pieces() {
    let script = r#"
put "red,green,blue" into tColors
split tColors by comma
put tColors is an array
put tColors[2]
put the number of elements in tColors
"#;
    assert_eq!(run(script), vec!["true", "green", "3"]);
}

#[test]
fn split_by_two_delimiters_makes_keys_and_values() {
    let script = r#"
put "name:Ada" & return & "lang:Rust:2018" & return & "flag" into tData
split tData by return and colon
put tData["name"]
put tData["lang"]
put "[" & tData["flag"] & "]"
put the keys of tData
"#;
    // Only the first colon divides; a piece with none is a key, empty value.
    assert_eq!(
        run(script),
        vec!["Ada", "Rust:2018", "[]", "flag\nlang\nname"]
    );
}

#[test]
fn split_keeps_empty_pieces_but_not_a_trailing_one() {
    let script = r#"
put "a,,b," into t
split t by comma
put the number of elements in t
put "[" & t[2] & "]"
put empty into e
split e by comma
put e is an array
put the number of elements in e
"#;
    assert_eq!(run(script), vec!["3", "[]", "true", "0"]);
}

#[test]
fn combine_reverses_split() {
    let script = r#"
put "one two three" into t
split t using space
combine t with space
put t
put "k1=v1;k2=v2" into p
split p by ";" and "="
combine p by ";" and "="
put p
"#;
    assert_eq!(run(script), vec!["one two three", "k1=v1;k2=v2"]);
}

#[test]
fn combine_joins_in_key_order() {
    let script = r#"
put ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"] into t
combine t by empty & "-"
put t
put {"b": 2, "a": 1} into m
combine m by comma and ":"
put m
put "plain" into x
combine x by comma
put x
"#;
    assert_eq!(
        run(script),
        vec!["a-b-c-d-e-f-g-h-i-j-k", "a:1,b:2", "plain"]
    );
}

#[test]
fn split_and_combine_work_on_elements() {
    let script = r#"
put "x,y" into a["list"]
split a["list"] by comma
put a["list"][2]
combine a["list"] by "+"
put a["list"]
"#;
    assert_eq!(run(script), vec!["y", "x+y"]);
}

#[test]
fn split_needs_a_delimiter() {
    assert!(run_err("put \"a\" into t\nsplit t by empty")
        .message
        .contains("not empty"));
}

#[test]
fn split_and_combine_are_still_handler_names() {
    let script = r#"
on split what
  put "my split: " & what
end split
on combine
  put "my combine"
end combine
split "logs"
combine
"#;
    assert_eq!(run(script), vec!["my split: logs", "my combine"]);
}

// ----- JSON (JSN-1 to JSN-6) and the properties of an object (PRP-2) ----------

#[test]
fn json_to_array_reads_json() {
    let script = r#"
put "{" & quote & "name" & quote & ": " & quote & "Ada" & quote & ", " & quote & "langs" & quote & ": [1, 2.50, true, null]}" into tJSON
put JSONToArray(tJSON) into a
put a["name"]
put a["langs"][2]
put a["langs"][3]
put "[" & a["langs"][4] & "]"
put a["langs"] is an array
"#;
    assert_eq!(run(script), vec!["Ada", "2.50", "true", "[]", "true"]);
}

#[test]
fn array_to_json_writes_minified_or_prettified() {
    let script = r#"
put {"name": "Ada", "langs": ["xTalk", "Rust"], "age": 36} into a
put ArrayToJSON(a)
put ArrayToJSON(a, "", true)
"#;
    assert_eq!(
        run(script),
        vec![
            r#"{"age":36,"langs":["xTalk","Rust"],"name":"Ada"}"#,
            "{\n  \"age\": 36,\n  \"langs\": [\n    \"xTalk\",\n    \"Rust\"\n  ],\n  \"name\": \"Ada\"\n}"
        ]
    );
}

#[test]
fn array_to_json_can_force_the_root_type() {
    let script = r#"
put ArrayToJSON({}, "array")
put ArrayToJSON(["x"], "object")
"#;
    assert_eq!(run(script), vec!["[]", r#"{"1":"x"}"#]);
    assert!(run_err("put ArrayToJSON({}, \"list\")")
        .message
        .contains("object, array, or empty"));
}

#[test]
fn the_json_of_forms() {
    let script = r#"
put [1, {"a": "b"}] into a
put the JSON of a
put the minified JSON of a
put the prettified JSON of a
put the JSON of "plain text"
put the json of 42
"#;
    assert_eq!(
        run(script),
        vec![
            r#"[1,{"a":"b"}]"#,
            r#"[1,{"a":"b"}]"#,
            "[\n  1,\n  {\n    \"a\": \"b\"\n  }\n]",
            "\"plain text\"",
            "42"
        ]
    );
}

#[test]
fn json_round_trips_through_arrays() {
    let script = r#"
put {"ports": [80, 443], "meta": {"version": 2, "note": "a" & return & "b"}} into a
put the JSON of a into j
put JSONToArray(j) into b
put the JSON of b is j
put b["meta"]["note"] is ("a" & return & "b")
"#;
    assert_eq!(run(script), vec!["true", "true"]);
}

#[test]
fn bad_json_is_an_error_a_script_can_catch() {
    let script = r#"
try
  put JSONToArray("{" & quote & "a" & quote & " 1}") into a
catch e
  put e
end try
"#;
    let out = run(script);
    assert!(
        out[0].contains("This isn't valid JSON (line 1, column 6)"),
        "{}",
        out[0]
    );
}

#[test]
fn a_handler_named_like_a_json_function_overrides_it() {
    let script = r#"
function JSONToArray x
  return "mine"
end JSONToArray
put JSONToArray("[]")
"#;
    assert_eq!(run(script), vec!["mine"]);
}

#[test]
fn the_properties_of_an_object_are_an_array() {
    let script = r#"
create button "OK"
set the hilite of button "OK" to true
set the shoeSize of button "OK" to 42
put the properties of button "OK" into p
put p is an array
put p["name"]
put p["hilite"]
put p["shoesize"]
put p["id"]
put p["script"] is empty
"#;
    assert_eq!(run(script), vec!["true", "OK", "true", "42", "3", "true"]);
}

#[test]
fn the_json_of_the_properties_of_a_part() {
    let script = r#"
create button "OK"
put JSONToArray(the JSON of the properties of button "OK") into p
put p["rect"]
put the prettified JSON of the properties of button 1 contains (quote & "name" & quote & ": " & quote & "OK" & quote)
"#;
    assert_eq!(run(script), vec!["0,0,100,24", "true"]);
}

#[test]
fn setting_the_properties_sets_each_one() {
    let script = r#"
create button "A"
create button "B"
set the rect of button "A" to "10,10,50,30"
set the label of button "A" to "Hi"
put the properties of button "A" into p
put "Copy" into p["name"]
set the properties of button "B" to p
put the short name of button 2
put the rect of button 2
put the label of button 2
put the id of button 2
"#;
    // The id is skipped: button B keeps its own.
    assert_eq!(run(script), vec!["Copy", "10,10,50,30", "Hi", "4"]);
    assert!(
        run_err("create button \"A\"\nset the properties of button 1 to \"x\"")
            .message
            .contains("only be set to an array")
    );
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

// ----- arrays in properties and saved stacks (PRP-3, SFH-7) -------------------

#[test]
fn a_custom_property_can_hold_an_array() {
    let script = r#"
create button "OK"
set the myData of button "OK" to {"name": "Ada", "langs": ["xTalk", "Rust"]}
put the myData of button "OK" into d
put d is an array
put d["langs"][2]
put "[" & the myData of button "OK" & "]"
put the myData of button "OK" is an array
"#;
    // In a text position an array property is empty, like any array.
    assert_eq!(run(script), vec!["true", "Rust", "[]", "true"]);
}

#[test]
fn a_built_in_property_cannot_hold_an_array() {
    for prop in ["rect", "name", "visible", "label", "width"] {
        let script = format!("create button \"OK\"\nset the {prop} of button 1 to [1, 2]");
        let err = run_err(&script);
        assert!(
            err.message.contains("can't be an array"),
            "{prop}: {}",
            err.message
        );
    }
}

#[test]
fn array_properties_travel_with_the_properties_of() {
    let script = r#"
create button "A"
create button "B"
set the prefs of button "A" to {"theme": "dark", "sizes": [10, 12]}
set the properties of button "B" to the properties of button "A"
put the prefs of button 2 into p
put p["sizes"][2]
put the JSON of the prefs of button 2
put the short name of button 2
"#;
    // The properties include the name, so button B is now named A too.
    assert_eq!(
        run(script),
        vec!["12", r#"{"sizes":[10,12],"theme":"dark"}"#, "A"]
    );
}

#[test]
fn array_properties_survive_saving_and_opening() {
    let host = run_twice(
        r#"
create stack "Data"
create button "Store"
set the records of button "Store" to [{"n": 1}, {"n": 2}]
save this stack as "data.xtstack.html"
"#,
        r#"
open stack "data.xtstack.html"
put the records of button "Store" into r
put the number of elements in r
put r[2]["n"]
"#,
    );
    assert_eq!(host.out, vec!["2", "2"]);
}

#[test]
fn a_script_must_be_plain_text() {
    // Directly, and through `set the properties of`: both refuse an array
    // and leave the old script in place (PRP-4).
    for set in [
        "set the script of button 1 to [1, 2]",
        "set the properties of button 1 to {\"script\": [1, 2]}",
    ] {
        let script = format!(
            "create button \"OK\"\nset the script of button 1 to \"on mouseUp; put kept; end mouseUp\"\ntry\n  {set}\ncatch e\n  put e\nend try\nsend mouseUp to button 1"
        );
        let out = run(&script);
        assert!(
            out[0].contains("must be plain text, not an array"),
            "{set}: {}",
            out[0]
        );
        assert_eq!(out[1], "kept", "{set}");
    }
}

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
        vec![
            "palette",
            "stack \"Tools\"",
            "modal",
            "modeless",
            "toplevel"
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
        vec![
            "Main window toplevel top=false parts=0",
            "Tools palette top=true parts=1"
        ]
    );
}

#[test]
fn the_screen_rect_comes_from_the_host() {
    assert_eq!(run("put \"[\" & the screenRect & \"]\""), vec!["[]"]);
}

// ----- menus, LiveCode style (MNU-1 to MNU-4) ---------------------------------

/// Run `setup`, then choose `choice` from `menu`, and return what was shown.
fn choose(setup: &str, menu: &str, choice: &str) -> (Interpreter, Vec<String>) {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source(setup, &mut host).unwrap();
    host.out.clear();
    interp.choose_menu_item(menu, choice).unwrap();
    interp.run(&mut host).unwrap();
    (interp, host.out)
}

const EDIT_MENU: &str = r#"
create button "Edit"
set the style of button "Edit" to "menu"
put "&Copy/C" & return & "(Paste/V" & return & "-" & return & "Recent" & return & tab & "a.txt" into tItems
set the text of button "Edit" to tItems
set the script of button "Edit" to "on menuPick pItem; put picked && pItem; end menuPick"
"#;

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
fn minimizing_and_restoring_a_window() {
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
    let script = r#"
put the decorations of this stack
set the decorations of this stack to "title,close"
put the decorations of this stack
"#;
    assert_eq!(run(script), vec!["default", "title,close"]);
}

// ----- finding parts by name in groups and backgrounds (OBJ-17) ---------------

#[test]
fn a_named_control_is_found_inside_groups_and_the_background() {
    let script = r#"
create background
create group "Box"
create button "Inside" in group "Box"
create button "Behind" in this background
create group "Bar" in this background
create button "Deep" in group "Bar" of this background
put the short name of button "Inside"
put the short name of button "Behind"
put the short name of button "Deep"
put the short name of group "Bar"
put the number of buttons
"#;
    // Counts and numbers include them all (OBJ-34).
    assert_eq!(run(script), vec!["Inside", "Behind", "Deep", "Bar", "3"]);
}

#[test]
fn the_first_control_with_a_name_is_meant() {
    let script = r#"
create group "Box"
create button "Same" in group "Box"
set the label of button "Same" of group "Box" to "nested"
create button "Same"
set the label of the last button to "on card"
put the label of button "Same"
"#;
    assert_eq!(run(script), vec!["nested"]);
}

#[test]
fn the_hypercard_menubar_group_is_found_by_name() {
    let script = r#"
create menu "Tools"
put the short name of button "Tools" of group "Menubar"
"#;
    assert_eq!(run(script), vec!["Tools"]);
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

// ----- a modal stack makes its opener wait (WIN-11) ---------------------------

/// A test host that shows windows, so modal stacks make scripts wait.
#[derive(Default)]
struct Windowed(Capture);
impl Host for Windowed {
    fn message(&mut self, text: &str) {
        self.0.message(text);
    }
    fn answer(&mut self, prompt: &str, buttons: &[String]) -> Pending<usize> {
        self.0.answer(prompt, buttons)
    }
    fn shows_windows(&self) -> bool {
        true
    }
}

const MODAL_SETUP: &str = r#"
create stack "Ask"
create button "OK"
set the script of button "OK" to "on mouseUp; put clicked; close stack " & quote & "Ask" & quote & "; end mouseUp"
go stack "Untitled"
"#;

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
    assert_eq!(host.0.out, vec!["after modal"]);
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

const VIEW_MENU: &str = r#"
create menu "View"
put "Ruler,Grid,Zoom" into menu "View" with menuMessages "showRuler,,zoomIn"
"#;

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

// ----- the xTalk Standard Library (LIB-1 to LIB-5) ----------------------------

/// A host that knows a few things about its system.
#[derive(Default)]
struct Informed(Capture);
impl Host for Informed {
    fn message(&mut self, text: &str) {
        self.0.message(text);
    }
    fn host_info(&mut self, key: &str) -> Option<String> {
        match key {
            "appearance" => Some("dark".into()),
            "systemVersion" => Some("15.1".into()),
            _ => None,
        }
    }
}

fn run_informed(src: &str) -> Result<Vec<String>, XtError> {
    let mut interp = Interpreter::new();
    let mut host = Informed::default();
    interp.run_source(src, &mut host)?;
    Ok(host.0.out)
}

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

// ----- getProp and setProp handlers (PRP-5 to PRP-7) --------------------------

#[test]
fn a_getprop_handler_answers_for_a_custom_property() {
    let script = r#"
create button "B"
set the score of button "B" to 7
set the script of button "B" to "getProp doubled; return the score of me * 2; end doubled"
put the doubled of button "B"
put the score of button "B"
"#;
    assert_eq!(run(script), vec!["14", "7"]);
}

#[test]
fn a_getprop_handler_that_passes_gives_the_stored_value() {
    let script = r#"
create button "B"
set the mood of button "B" to "calm"
set the script of button "B" to "getProp mood; put asked; pass mood; end mood"
put the mood of button "B"
"#;
    assert_eq!(run(script), vec!["asked", "calm"]);
}

#[test]
fn a_setprop_handler_decides_whether_the_property_is_stored() {
    let script = r#"
create button "B"
set the script of button "B" to "setProp count pValue; if pValue < 0 then exit count; pass count; end count"
set the count of button "B" to 5
set the count of button "B" to -1
put the count of button "B"
"#;
    assert_eq!(run(script), vec!["5"]);
}

#[test]
fn a_property_handler_can_use_its_own_property_without_recursion() {
    let script = r#"
create button "B"
set the script of button "B" to "setProp label2 v; set the label2 of me to toUpper(v); end label2" & return & "getProp label2; return (the label2 of me) && done; end label2"
set the label2 of button "B" to "hi"
put the label2 of button "B"
"#;
    assert_eq!(run(script), vec!["HI done"]);
}

#[test]
fn property_handlers_follow_the_message_path() {
    // The card holds the handler; the target is the button.
    let script = r#"
create button "B"
set the script of this card to "setProp color2 v; put the short name of the target && v; pass color2; end color2"
set the color2 of button "B" to "red"
put the color2 of button "B"
"#;
    assert_eq!(run(script), vec!["B red", "red"]);
}

#[test]
fn built_in_properties_never_go_to_property_handlers() {
    let script = r#"
create button "B"
set the script of button "B" to "setProp rect v; put trapped; end rect" & return & "getProp name; return wrong; end name"
set the rect of button "B" to "1,2,3,4"
put the rect of button "B"
put the short name of button "B"
"#;
    assert_eq!(run(script), vec!["1,2,3,4", "B"]);
}

#[test]
fn getprop_and_a_function_of_the_same_name_live_side_by_side() {
    let script = r#"
create button "B"
set the script of button "B" to "function size; return f; end size" & return & "getProp size; return g; end size" & return & "on mouseUp; put size() && the size of me; end mouseUp"
send mouseUp to button "B"
"#;
    assert_eq!(run(script), vec!["f g"]);
}

#[test]
fn global_properties_from_property_handlers() {
    let script = r#"
setProp speed v
  global gSpeed
  put v * 10 into gSpeed
end speed
getProp speed
  global gSpeed
  return gSpeed
end speed
set the speed to 3
put the speed
"#;
    assert_eq!(run(script), vec!["30"]);
}

#[test]
fn setting_an_unknown_global_property_is_still_an_error() {
    let err = run_err("set the warpFactor to 9");
    assert!(err.message.contains("Can't set"), "{}", err.message);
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

// ----- color properties (CLR-1 to CLR-5) and the stackAppearance (THM-4) ------

#[test]
fn every_visible_part_has_the_eight_colors() {
    let script = r##"
create button "B"
create field "F"
create scrollbar "S"
create group "G"
set the backColor of this card to "white"
set the foreColor of button "B" to "#FF0000"
set the hiliteColor of field "F" to "0,0,255"
set the borderColor of scrollbar "S" to "1.0,0,0,0.5"
set the shadowColor of group "G" to "Light Steel Blue"
set the topColor of this stack to "gray50"
put the backColor of this card
put the foreColor of button "B"
put the hiliteColor of field "F"
put the borderColor of scrollbar "S"
put the shadowColor of group "G"
put the topColor of this stack
put "[" & the focusColor of button "B" & "]"
"##;
    // Colors read back as they were written; unset ones are empty.
    assert_eq!(
        run(script),
        vec![
            "white",
            "#FF0000",
            "0,0,255",
            "1.0,0,0,0.5",
            "Light Steel Blue",
            "gray50",
            "[]"
        ]
    );
}

#[test]
fn a_bad_color_is_an_error_and_changes_nothing() {
    let err = run_err("create button \"B\"\nset the foreColor of button \"B\" to \"blurple\"");
    assert!(err.message.contains("isn't a color"), "{}", err.message);
    let script = r#"
create button "B"
set the backColor of button "B" to "red"
try
  set the backColor of button "B" to "300,0,0"
catch e
  put e
end try
put the backColor of button "B"
"#;
    let out = run(script);
    assert!(out[0].contains("out of range"), "{}", out[0]);
    assert_eq!(out[1], "red");
}

#[test]
fn colors_are_not_custom_properties() {
    // No getProp for them, and they can't hold arrays.
    let script = r#"
create button "B"
set the script of button "B" to "getProp backColor; return wrong; end backColor"
set the backColor of button "B" to "navy"
put the backColor of button "B"
"#;
    assert_eq!(run(script), vec!["navy"]);
    let err = run_err("create button \"B\"\nset the backColor of button \"B\" to [1, 2]");
    assert!(err.message.contains("can't be an array"), "{}", err.message);
}

#[test]
fn an_empty_color_inherits_and_is_not_saved() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            r#"create button "B"
set the foreColor of button "B" to "red"
set the backColor of button "B" to "blue"
set the backColor of button "B" to empty
set the stackAppearance of this stack to "Dark"
put the stackAppearance of this stack
save this stack as "c.xtstack.html""#,
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["dark"]);
    let stack = &host.files["c.xtstack.html"];
    assert!(stack
        .props
        .iter()
        .any(|(k, v)| k == "stackappearance" && v.text() == "dark"));
    let card = &stack.children.iter().find(|c| c.kind == "card").unwrap();
    let button = card.children.iter().find(|c| c.kind == "button").unwrap();
    let colors: Vec<&str> = button
        .props
        .iter()
        .filter(|(k, _)| k.ends_with("color"))
        .map(|(k, _)| k.as_str())
        .collect();
    assert_eq!(colors, vec!["forecolor"]);
}

#[test]
fn the_stack_appearance_is_system_light_or_dark() {
    assert_eq!(run("put the stackAppearance of this stack"), vec!["system"]);
    let err = run_err("set the stackAppearance of this stack to \"sepia\"");
    assert!(
        err.message.contains("system, light, or dark"),
        "{}",
        err.message
    );
}

#[test]
fn the_color_names_lists_the_known_names() {
    let out = run("put line 1 of the colorNames\nput the number of lines of the colorNames > 100");
    assert_eq!(out, vec!["aliceblue", "true"]);
}

// ----- property synonyms (PRP-8) ----------------------------------------------

#[test]
fn color_properties_have_their_common_synonyms() {
    let script = r#"
create button "B"
set the textColor of button "B" to "red"
put the foreColor of button "B"
set the foregroundColor of button "B" to "blue"
put the textColor of button "B"
set the backgroundColor of button "B" to "navy"
put the backColor of button "B"
set the highlightColor of button "B" to "gold"
put the hiliteColor of button "B" && the highliteColor of button "B"
set the focusColour of button "B" to "white"
set the backgroundColour of button "B" to "black"
put the focusColor of button "B" && the backColour of button "B"
"#;
    assert_eq!(
        run(script),
        vec!["red", "blue", "navy", "gold gold", "white black"]
    );
}

#[test]
fn synonyms_are_stored_under_one_name() {
    let script = r#"
create button "B"
set the textColor of button "B" to "red"
set the highlight of button "B" to true
put the keys of the properties of button "B" contains "textcolor"
put the hilite of button "B" && the hilited of button "B"
set the myColour of button "B" to 5
put the myColour of button "B" && ("[" & the myColor of button "B" & "]")
"#;
    // A custom property spelled with `colour` keeps its own name.
    assert_eq!(run(script), vec!["false", "true true", "5 []"]);
}

// ----- color inheritance and the effective colors (THM-1, THM-4) ---------------

#[test]
fn an_unset_color_comes_from_the_nearest_owner() {
    let script = r##"
create background
create group "G"
create button "B" in group "G"
set the backColor of this stack to "white"
put the effective backColor of button "B"
set the backColor of this background to "gray"
put the effective backColor of button "B"
set the backColor of this card to "navy"
put the effective backColor of button "B"
set the backColor of group "G" to "#FF0000"
put the effective backgroundColor of button "B"
set the backColor of button "B" to "gold"
put the effective backColor of button "B"
put "[" & the backColor of group "G" & "]" && "[" & the effective foreColor of button "B" & "]"
"##;
    assert_eq!(
        run(script),
        // Nothing sets the button's foreColor: the light theme's control text.
        vec![
            "white",
            "gray",
            "navy",
            "#FF0000",
            "gold",
            "[#FF0000] [#1D1D1F]"
        ]
    );
}

#[test]
fn a_background_part_inherits_from_the_background_and_stack() {
    let script = r#"
create background
create button "Behind" in this background
set the foreColor of this card to "red"
set the foreColor of this stack to "blue"
put the effective textColor of button "Behind"
set the foreColor of this background to "green"
put the effective foreColor of button "Behind"
"#;
    // Not from the card: a background part belongs to the background.
    assert_eq!(run(script), vec!["blue", "green"]);
}

#[test]
fn effective_works_only_for_colors_rects_and_the_appearance() {
    let err = run_err("create button \"B\"\nput the effective label of button \"B\"");
    assert!(err.message.contains("works for colors"), "{}", err.message);
}

#[test]
fn the_effective_stack_appearance_is_light_or_dark() {
    // No host answer: light.
    assert_eq!(
        run("put the effective stackAppearance of this stack"),
        vec!["light"]
    );
    // The system says dark; a stack set to light keeps light.
    let out = run_informed(
        "create button \"B\"\nput the effective stackAppearance of button \"B\"\nset the stackAppearance of this stack to light\nput the effective stackAppearance of this card",
    )
    .unwrap();
    assert_eq!(out, vec!["dark", "light"]);
}

// ----- the built-in light and dark themes (THM-2) -----------------------------

#[test]
fn unset_colors_come_from_the_theme_by_role() {
    let script = r#"
create button "B"
create field "F"
put the effective backColor of this card
put the effective backColor of button "B"
put the effective backColor of field "F"
put the effective foreColor of field "F"
put the effective hiliteColor of field "F"
"#;
    assert_eq!(
        run(script),
        vec!["#FFFFFF", "#F0F0F2", "#FFFFFF", "#1D1D1F", "#B3D1FF"]
    );
}

#[test]
fn a_dark_stack_uses_the_dark_theme() {
    let script = r#"
create button "B"
set the stackAppearance of this stack to "dark"
put the effective backColor of this card
put the effective foreColor of button "B"
set the stackAppearance of this stack to "system"
put the effective backColor of this card
"#;
    assert_eq!(run(script), vec!["#1E1E20", "#ECECF0", "#FFFFFF"]);
}

#[test]
fn the_system_appearance_chooses_the_theme() {
    // This host says the system is dark.
    let out = run_informed("put the effective backColor of this card").unwrap();
    assert_eq!(out, vec!["#1E1E20"]);
}

#[test]
fn a_color_set_anywhere_up_the_chain_beats_the_theme() {
    let script = r#"
create button "B"
set the stackAppearance of this stack to "dark"
set the backColor of this card to "ivory"
put the effective backColor of button "B"
"#;
    assert_eq!(run(script), vec!["ivory"]);
}

// ----- the appearance-change message (THM-6) ----------------------------------

#[test]
fn a_change_of_appearance_sends_a_message_to_the_current_card() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "set the script of this stack to \"on systemAppearanceChanged; put changed; end systemAppearanceChanged\"",
            &mut host,
        )
        .unwrap();
    interp.system_appearance_changed().unwrap();
    interp.run_to_end(&mut host).unwrap();
    assert_eq!(host.out, vec!["changed"]);
    // Nobody has to handle it.
    let mut quiet = Interpreter::new();
    quiet.system_appearance_changed().unwrap();
    quiet.run_to_end(&mut host).unwrap();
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

// ----- replace, sort, and the offset functions (TXT-1 to TXT-3) ---------------

#[test]
fn replace_changes_every_match_ignoring_case() {
    let script = r#"
put "The cat sat on the CAT mat" into t
replace "cat" with "dog" in t
put t
create field "F"
put "a-b-c" into field "F"
replace "-" with "+" in field "F"
put field "F"
put "one two" into u
replace "two" with "2" in word 2 of u
put u
"#;
    assert_eq!(
        run(script),
        vec!["The dog sat on the dog mat", "a+b+c", "one 2"]
    );
}

#[test]
fn a_handler_named_replace_still_works() {
    let script = "on replace x\n  put \"mine\" && x\nend replace\nreplace 5";
    assert_eq!(run(script), vec!["mine 5"]);
}

#[test]
fn sort_orders_lines_or_items() {
    let script = r#"
put "pear" & return & "Apple" & return & "fig" into t
sort t
put t
sort lines of t descending
put t
put "10,9,100,x,2" into n
sort items of n numeric
put n
sort items of n descending numeric
put n
"#;
    assert_eq!(
        run(script),
        vec![
            "Apple\nfig\npear",
            "pear\nfig\nApple",
            "2,9,10,100,x",
            "100,10,9,2,x"
        ]
    );
}

#[test]
fn sort_by_a_key_uses_each_and_keeps_ties_in_order() {
    let script = r#"
put "Ada 36" & return & "Bob 25" & return & "Cy 36" & return & "Di 19" into t
sort lines of t numeric by word 2 of each
put t
"#;
    assert_eq!(run(script), vec!["Di 19\nBob 25\nAda 36\nCy 36"]);
}

#[test]
fn the_offset_functions_find_pieces_and_can_skip() {
    let script = r#"
put offset("a", "banana")
put offset("a", "banana", 2)
put wordOffset("ell", "say hello world")
put itemOffset("c", "a,b,c,c", 3)
put lineOffset("B", "a" & return & "b")
put wordOffset("zz", "a b")
"#;
    assert_eq!(run(script), vec!["2", "2", "2", "1", "2", "0"]);
}

// ----- dates and times (DAT-1 to DAT-6) ---------------------------------------

/// A host at a fixed moment, 2026-11-29 15:05:12 UTC (a Sunday), eight
/// hours behind UTC.
#[derive(Default)]
struct Pacific(Capture);
impl Host for Pacific {
    fn message(&mut self, text: &str) {
        self.0.message(text);
    }
    fn now(&mut self) -> Duration {
        Duration::from_secs(1_795_964_712)
    }
    fn utc_offset(&mut self) -> i64 {
        -8 * 3600
    }
}

fn run_pacific(src: &str) -> Vec<String> {
    let mut interp = Interpreter::new();
    let mut host = Pacific::default();
    interp.run_source(src, &mut host).unwrap();
    host.0.out
}

#[test]
fn the_date_and_time_in_every_form() {
    let script = r#"
put the date
put the short date
put the abbreviated date
put the long date
put the time
put the long time
put the internet date
set the twelveHourTime to false
put the long time
put the twelveHourTime
"#;
    assert_eq!(
        run_pacific(script),
        vec![
            "11/29/26",
            "11/29/26",
            "Sun, Nov 29, 2026",
            "Sunday, November 29, 2026",
            "7:05 AM",
            "7:05:12 AM",
            "Sun, 29 Nov 2026 07:05:12 -0800",
            "7:05:12",
            "false"
        ]
    );
}

#[test]
fn convert_reads_any_format_and_writes_others() {
    let script = r#"
put "11/29/26" into d
convert d to long date
put d
convert d to dateItems
put d
add 40 to item 3 of d
convert d to abbreviated date
put d
put "Sun, Nov 29, 2026 3:05 PM" into t
convert t from abbreviated date and short time to long date and long time
put t
put "not a date" into x
convert x to seconds
put x && the result
"#;
    assert_eq!(
        run_pacific(script),
        vec![
            "Sunday, November 29, 2026",
            "2026,11,29,0,0,0,1",
            "Fri, Jan 8, 2027",
            // The text gave no seconds, so they are 0.
            "Sunday, November 29, 2026 3:05:00 PM",
            // Not a date: unchanged, and the result says why.
            "not a date invalid date"
        ]
    );
}

#[test]
fn dates_are_a_type_and_sort_by_date() {
    let script = r#"
put ("11/29/26" is a date) && ("tomorrow" is a date)
put "Dec 1, 2026" & return & "11/29/26" & return & "junk" & return & "2026-01-05" into t
sort lines of t datetime
put t
"#;
    assert_eq!(
        run_pacific(script),
        vec!["true false", "2026-01-05\n11/29/26\nDec 1, 2026\njunk"]
    );
}

// ----- the numberFormat and the power functions (NUM-1, NUM-2) ----------------

#[test]
fn the_number_format_shapes_computed_numbers() {
    let script = r##"
put the numberFormat
set the numberFormat to "0.00"
put 1 / 3
put 1 + 1
put 3.14159 -- typed, not computed: left as written
put sqrt(2)
set the numberFormat to "#.##"
put 1 / 2
set the numberFormat to "000"
put 7 + 0
set the numberFormat to "0.######"
put 1 / 3
put -0.0000001 * 1
"##;
    assert_eq!(
        run(script),
        vec![
            "0.##########",
            "0.33",
            "2.00",
            "3.14159",
            "1.41",
            ".5",
            "007",
            "0.333333",
            "0"
        ]
    );
}

#[test]
fn the_number_format_belongs_to_one_handler() {
    let script = r#"
on inner
  put 2 / 3
end inner
on outer
  set the numberFormat to "0.0"
  put 2 / 3
  inner
  do "put 1 / 3"
  put the numberFormat
end outer
outer
put 2 / 3
"#;
    assert_eq!(
        run(script),
        vec!["0.7", "0.6666666667", "0.3", "0.0", "0.6666666667"]
    );
}

#[test]
fn a_bad_number_format_is_an_error() {
    let err = run_err("set the numberFormat to \"abc\"");
    assert!(
        err.message.contains("isn't a number format"),
        "{}",
        err.message
    );
}

#[test]
fn powers_and_logarithms_of_two_and_ten() {
    let script = "put exp2(10)\nput exp10(3)\nput log2(1024)\nput log10(0.001)";
    assert_eq!(run(script), vec!["1024", "1000", "10", "-3"]);
    assert!(run_err("put log2(0)").message.contains("above 0"));
}

// ----- the forms of names and ids (NAM-1) -------------------------------------

#[test]
fn names_and_ids_come_in_short_long_and_abbreviated_forms() {
    let script = r#"
set the name of this card to "Main"
create group "G"
create button "OK" in group "G"
put the name of button "OK"
put the short name of button "OK"
put the abbreviated name of button "OK"
put the long name of button "OK"
put the id of button "OK"
put the short id of button "OK"
put the abbreviated id of button "OK"
put the long id of button "OK"
put the name of this stack
create button
-- "OK" is button 1, though it is in a group (OBJ-34).
put the name of button 2
put the short name of button 2
"#;
    assert_eq!(
        run(script),
        vec![
            "button \"OK\"",
            "OK",
            "button \"OK\"",
            "button \"OK\" of group \"G\" of card \"Main\" of stack \"Untitled\"",
            "4",
            "4",
            "button id 4",
            "button id 4 of group id 3 of card id 2 of stack \"Untitled\"",
            "stack \"Untitled\"",
            "button id 5",
            "button id 5"
        ]
    );
}

#[test]
fn the_long_id_works_as_a_reference() {
    let script = r#"
create button "B"
put the long id of button "B" into tRef
set the label of tRef to "Go"
put the label of button "B"
"#;
    assert_eq!(run(script), vec!["Go"]);
}

#[test]
fn a_saved_stack_s_long_name_uses_its_file() {
    let script = r#"
save this stack as "demo.xtstack.html"
put the long name of this card
"#;
    assert_eq!(
        run(script),
        vec!["card id 2 of stack \"demo.xtstack.html\""]
    );
}

// ----- the caseSensitive and the wholeMatches (TXT-4) -------------------------

#[test]
fn the_case_sensitive_respects_case_for_the_rest_of_the_handler() {
    let script = r#"
on demo
  put "Abc" = "abc"
  set the caseSensitive to true
  put "Abc" = "abc"
  put "Hello" contains "hello"
  put "aAa" into t
  replace "a" with "x" in t
  put t
  put offset("B", "abB")
  put the caseSensitive
  inner
end demo
on inner
  put the caseSensitive && ("A" = "a")
end inner
demo
"#;
    assert_eq!(
        run(script),
        vec!["true", "false", "false", "xAx", "3", "true", "false true"]
    );
}

#[test]
fn the_whole_matches_needs_the_whole_piece() {
    let script = r#"
put wordOffset("ell", "say hello")
set the wholeMatches to true
put wordOffset("ell", "say hello")
put wordOffset("HELLO", "say hello")
"#;
    assert_eq!(run(script), vec!["2", "0", "2"]);
}

// ----- beep, lock screen, value(expr, object) (SND-1, SCR-1, DO-3) ------------

#[derive(Default)]
struct Beeper(Capture, u32);
impl Host for Beeper {
    fn message(&mut self, text: &str) {
        self.0.message(text);
    }
    fn beep(&mut self, times: u32) {
        self.1 += times;
    }
}

#[test]
fn beep_asks_the_host() {
    let mut interp = Interpreter::new();
    let mut host = Beeper::default();
    interp.run_source("beep\nbeep 3", &mut host).unwrap();
    assert_eq!(host.1, 4);
    // A host without sound stays quiet, and the script goes on.
    assert_eq!(run("beep\nput \"still here\""), vec!["still here"]);
}

#[test]
fn the_lock_screen_is_released_when_the_script_ends() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "lock screen\nput the lockScreen\nunlock screen\nput the lockScreen\nlock screen",
            &mut host,
        )
        .unwrap();
    interp.run_source("put the lockScreen", &mut host).unwrap();
    assert_eq!(host.out, vec!["true", "false", "false"]);
}

#[test]
fn value_can_be_worked_out_in_an_object_s_context() {
    let script = r#"
create button "B"
set the script of button "B" to "local sCount = 41"
put value("the short name of me", button "B")
put value("sCount + 1", button "B")
"#;
    assert_eq!(run(script), vec!["B", "42"]);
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

// ----- binary data (BIN-1 to BIN-7) -------------------------------------------

#[test]
fn base64_round_trips_text_and_binary() {
    let script = r#"
put base64Encode("Hello, world")
put base64Decode("SGVsbG8sIHdvcmxk")
put base64Decode(base64Encode("héllo")) is "héllo"
put numToByte(0) & numToByte(255) & numToByte(256 + 7) into tData
put base64Encode(tData)
put the length of base64Decode("AP8H")
"#;
    assert_eq!(
        run(script),
        vec!["SGVsbG8sIHdvcmxk", "Hello, world", "true", "AP8H", "3"]
    );
}

#[test]
fn binary_data_is_one_character_per_byte() {
    let script = r#"
put base64Decode("AP8H") into tData
put the number of bytes in tData
put byteToNum(byte 2 of tData)
put byteToNum(char 2 of tData)
put byteToNum(last byte of tData)
put numToByte(65) into byte 1 of tData
put byteToNum(byte 1 of tData) && the number of bytes in tData
repeat for each byte b in base64Decode("AQI=")
  put byteToNum(b)
end repeat
"#;
    assert_eq!(run(script), vec!["3", "255", "255", "7", "65 3", "1", "2"]);
}

#[test]
fn text_has_bytes_in_utf8_when_wider_than_a_byte() {
    let script = r#"
put "€" into t
put the number of chars in t && the number of bytes in t
put byteToNum(byte 1 of t)
put base64Encode(t)
"#;
    assert_eq!(run(script), vec!["1 3", "226", "4oKs"]);
    let err = run_err("put \"€x\" into t\nput \"y\" into byte 1 of t");
    assert!(err.message.contains("wider than a byte"), "{}", err.message);
}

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

#[test]
fn binary_data_shows_its_size_at_the_prompt_and_is_not_a_script() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source("put base64Decode(\"AP8H\") into tData", &mut host)
        .unwrap();
    let vars = interp.variables();
    assert!(
        vars.iter()
            .any(|(k, v)| k == "tdata" && v == "(binary data, 3 bytes)"),
        "{vars:?}"
    );
    let err =
        run_err("create button \"B\"\nset the script of button \"B\" to base64Decode(\"AA==\")");
    // Set through a property, data arrives as text; a stray byte is a
    // syntax error, never a silent change.
    assert!(err.message.contains("script"), "{}", err.message);
    let err = run_err("put base64Decode(\"a$\")");
    assert!(err.message.contains("not base64"), "{}", err.message);
}

// ----- binary data in properties, images, and stack files (BIN-8, BIN-9) ------

const PNG_1X1: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

#[test]
fn an_image_keeps_its_picture_as_binary_data() {
    let script = format!(
        r#"
create image "Dot"
set the text of image "Dot" to base64Decode("{PNG_1X1}")
put the number of bytes in the text of image "Dot"
put byteToNum(byte 2 of the text of image "Dot")
set the sound of button 1 to base64Decode("AP8H")
"#
    );
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp.run_source("create button \"B\"", &mut host).unwrap();
    interp.run_source(&script, &mut host).unwrap();
    assert_eq!(host.out, vec!["70", "80"]);
    // The view hands the backend a data: address, not the bytes.
    let view = interp.view().unwrap();
    let text = crate::json::to_json(&view, crate::json::Layout::Minified, None);
    assert!(
        text.contains("\"src\":\"data:image/png;base64,iVBORw0KGgo"),
        "{text}"
    );
    assert!(!text.contains("\\u0089PNG"), "no raw bytes in the view");
}

#[test]
fn binary_data_is_saved_and_opened_unchanged() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            &format!(
                "create image \"Dot\"\nset the text of image \"Dot\" to base64Decode(\"{PNG_1X1}\")\nset the blob of this card to base64Decode(\"AP8H\")\nsave this stack as \"pic.xtstack.html\""
            ),
            &mut host,
        )
        .unwrap();
    let stack = &host.files["pic.xtstack.html"];
    let card = stack.children.iter().find(|c| c.kind == "card").unwrap();
    assert!(card.props.iter().any(|(k, v)| k == "blob" && v.is_data()));
    // Opening the saved tree in a new engine gives back the same bytes.
    let saved = host.files.clone();
    let mut other = Interpreter::new();
    let mut host2 = Capture {
        files: saved,
        ..Capture::default()
    };
    other
        .run_source(
            "open stack \"pic.xtstack.html\"\nput base64Encode(the blob of this card)\nput the number of bytes in the text of image \"Dot\"",
            &mut host2,
        )
        .unwrap();
    assert_eq!(host2.out, vec!["AP8H", "70"]);
}

// ----- binaryEncode and binaryDecode (BIN-10, BIN-11) -------------------------

#[test]
fn binary_encode_builds_records() {
    let script = r#"
put binaryEncode("A4Mn", "RIFF", 1024, -2) into tData
put the number of bytes in tData
put byte 1 to 4 of tData
put byteToNum(byte 7 of tData) && byteToNum(byte 9 of tData) && byteToNum(byte 10 of tData)
put byteToNum(binaryEncode("B*", "01111111"))
"#;
    assert_eq!(run(script), vec!["10", "RIFF", "4 255 254", "127"]);
}

#[test]
fn binary_decode_fills_variables_and_counts_them() {
    let script = r#"
put binaryEncode("a4MnC", "WAVE", 70000, -5, 200) into tData
put binaryDecode("a4MnC", tData, tKind, tSize, tShift, tByte)
put tKind && tSize && tShift && tByte
put binaryDecode("x4m2", tData, tSkip, tHigh, tLow) && tHigh && tLow
put binaryDecode("NN", numToByte(1), tA, tB)
"#;
    // 70000 is 0x00011170: as two big-endian 16-bit halves, 1 and 4464.
    assert_eq!(run(script), vec!["4", "WAVE 70000 -5 200", "2 1 4464", "0"]);
}

#[test]
fn binary_decode_needs_variable_names() {
    let err = run_err("put binaryDecode(\"n\", \"ab\", 3)");
    assert!(err.message.contains("variable names"), "{}", err.message);
    let err = run_err("put binaryEncode(\"n\")");
    assert!(err.message.contains("another value"), "{}", err.message);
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
    assert_eq!(interp.native_functions(), vec!["shout"]);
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

// ----- selection and find (SEL-1 to SEL-3, FND-1, FND-2) ----------------------

#[test]
fn select_chooses_text_and_the_selected_functions_describe_it() {
    let script = r#"
create field "F"
put "one two three" & return & "four five" into field "F"
select word 2 of field "F"
put the selectedText
put the selectedChunk
put the selectedLine && the selectedField
select line 2 of field 1
put the selectedText
select after word 1 of field 1
put the selectedChunk
select text of field 1
put the number of chars in the selectedText
select empty
put "[" & the selectedText & "]"
"#;
    assert_eq!(
        run(script),
        vec![
            "two",
            "char 5 to 7 of field 1",
            "line 1 of field 1 field 1",
            "four five",
            "char 4 to 3 of field 1",
            "23",
            "[]"
        ]
    );
}

#[test]
fn select_takes_a_chunk_within_a_chunk() {
    // SEL-1
    let script = r#"
create field "F"
put "one two" & return & "three four five" into field "F"
select word 2 of line 2 of field "F"
put the selectedText
select char 1 to 2 of word 3 of line 2 of field "F"
put the selectedText
select after word 1 of line 2 of field "F"
put the selectedChunk
"#;
    assert_eq!(run(script), vec!["four", "fi", "char 14 to 13 of field 1"]);
}

#[test]
fn the_backend_reports_what_the_person_selected() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create field \"F\"\nput \"héllo world\" into field \"F\"",
            &mut host,
        )
        .unwrap();
    interp
        .set_selection("field id 3 of stack id 1", 6, 11)
        .unwrap();
    interp
        .run_source("put the selectedText", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["world"]);
}

#[test]
fn find_goes_to_the_card_and_selects_the_match() {
    let script = r#"
create field "Notes"
put "apples and pears" into field "Notes"
create card "Two"
create field "Notes"
put "a pearl of wisdom" into field "Notes"
create card "Three"
go first card
find "pear"
put the short name of this card && the foundText && the foundChunk
find "pear"
put the short name of this card && the foundChunk
find whole "pear"
put the result
find string "ear"
put the foundText && the selectedText && the foundLine
find "zebra"
put the result && "[" & the foundText & "]"
"#;
    assert_eq!(
        run(script),
        vec![
            "card id 2 pear char 12 to 15 of field 1",
            "Two char 3 to 6 of field 1",
            "not found",
            "ear ear line 1 of field 1",
            "not found []"
        ]
    );
}

#[test]
fn find_in_a_field_and_whole_words() {
    let script = r#"
create field "A"
put "cat catalog" into field "A"
create field "B"
put "catalog" into field "B"
find whole "catalog" in field "B"
put the foundField && the foundChunk
find whole "cat"
put the foundChunk
"#;
    assert_eq!(
        run(script),
        vec!["field 2 char 1 to 7 of field 2", "char 1 to 3 of field 1"]
    );
}

// ----- visual effects (VFX-1 to VFX-3) ----------------------------------------

fn transition_of(interp: &Interpreter) -> Option<String> {
    let view = interp.view().unwrap();
    view.as_array()
        .and_then(|a| a.get("transition"))
        .map(|v| v.text().to_string())
}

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

// ----- user levels (ULV-1 to ULV-4) -------------------------------------------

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

// ----- files and urls (URL-1 to URL-3) ----------------------------------------

/// A host with an in-memory disk, a user-level ceiling, and a file dialog
/// that answers `chosen`.
#[derive(Default)]
struct Disk {
    out: Vec<String>,
    files: HashMap<String, Vec<u8>>,
    ceiling: u8,
    chosen: Option<String>,
    /// Processes (STR-3): each echoes back what is written to it.
    procs: HashMap<String, Vec<u8>>,
    /// What was written to standard output and error.
    stdout: Vec<u8>,
    calls: Vec<String>,
    /// The current folder (FLD-1); the files' keys are paths.
    folder: String,
    /// Sounds played (SND-2); the last plays until `play stop`.
    sounds: Vec<crate::Sound>,
    playing: bool,
}
impl Host for Disk {
    fn play(&mut self, sound: &crate::Sound) -> Result<(), XtError> {
        if sound.name == "broken" {
            return Err(XtError::new("can't play that"));
        }
        self.sounds.push(sound.clone());
        self.playing = true;
        Ok(())
    }
    fn stop_sound(&mut self) {
        self.playing = false;
    }
    fn sound(&mut self) -> String {
        match self.sounds.last() {
            Some(s) if self.playing => s.name.clone(),
            _ => "done".into(),
        }
    }
    fn current_folder(&mut self) -> String {
        self.folder.clone()
    }
    fn path_exists(&mut self, path: &str, folder: bool) -> bool {
        let prefix = format!("{}/", path.trim_end_matches('/'));
        if folder {
            self.files.keys().any(|k| k.starts_with(&prefix))
        } else {
            self.files.contains_key(path)
        }
    }
    fn list_folder(
        &mut self,
        path: &str,
        folders: bool,
        detailed: bool,
    ) -> Pending<Result<Vec<u8>, XtError>> {
        let prefix = format!("{}/", path.trim_end_matches('/'));
        let mut names: Vec<String> = self
            .files
            .keys()
            .filter_map(|k| k.strip_prefix(&prefix))
            .filter_map(|rest| match rest.split_once('/') {
                Some((dir, _)) if folders => Some(dir.to_string()),
                None if !folders => Some(rest.to_string()),
                _ => None,
            })
            .collect();
        names.sort();
        names.dedup();
        if detailed {
            for name in &mut names {
                let size = self
                    .files
                    .get(&format!("{prefix}{name}"))
                    .map(|d| d.len() as u64);
                *name = crate::FileInfo {
                    name: name.clone(),
                    size,
                    modified: Some(1_700_000_000),
                    permissions: Some(0o100644),
                    ..Default::default()
                }
                .line();
            }
        }
        if names.is_empty() && !self.path_exists(path, true) {
            return Pending::Ready(Err(XtError::new("can't open directory")));
        }
        Pending::Ready(Ok(names.join("\n").into_bytes()))
    }
    fn allow_shell(&mut self, _: &str, _: &str) -> bool {
        true
    }
    fn process(&mut self, call: crate::ProcessCall) -> Result<crate::StreamReply, XtError> {
        use crate::{ProcessRequest as P, StreamReply};
        match call.request {
            P::Open { name, mode } => {
                self.calls.push(format!("open {name} {mode:?}"));
                self.procs.insert(name, Vec::new());
            }
            P::Write { name, data } => self
                .procs
                .get_mut(&name)
                .ok_or_else(|| XtError::new("Process is not open"))?
                .extend(data),
            P::Read { name, amount } => {
                let buf = self.procs.get_mut(&name).unwrap();
                let end = crate::take_amount(buf, &amount, true).unwrap();
                let data: Vec<u8> = buf.drain(..end).collect();
                return Ok(StreamReply {
                    eof: buf.is_empty(),
                    data,
                });
            }
            P::Close { name } => {
                self.procs.remove(&name);
            }
            P::Kill { name, signal } => self.calls.push(format!("kill {signal} {name}")),
            P::Launch { what, kind, with } => {
                self.calls.push(format!("launch {kind:?} {what} {with:?}"))
            }
            P::List => {
                let mut names: Vec<&String> = self.procs.keys().collect();
                names.sort();
                let list: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
                return Ok(StreamReply {
                    data: list.join("\n").into_bytes(),
                    eof: false,
                });
            }
            P::WriteStd { data, error } => {
                if error {
                    self.stdout.extend_from_slice(b"[err]");
                }
                self.stdout.extend(data);
            }
            P::ReadStdin { .. } => return Err(XtError::new("no input")),
        }
        Ok(StreamReply::default())
    }
    fn message(&mut self, text: &str) {
        self.out.push(text.to_string());
    }
    fn user_level_ceiling(&self) -> u8 {
        self.ceiling
    }
    fn choose(&mut self, _: &DialogRequest) -> Pending<Option<String>> {
        Pending::Ready(self.chosen.clone())
    }
    fn read_url(&mut self, url: &str) -> Pending<Result<Vec<u8>, XtError>> {
        let (_, path) = crate::url_parts(url).unwrap();
        Pending::Ready(
            self.files
                .get(path)
                .cloned()
                .ok_or_else(|| XtError::new(format!("No file {path}"))),
        )
    }
    fn write_url(&mut self, url: &str, data: &[u8], append: bool) -> Pending<Result<(), XtError>> {
        let (_, path) = crate::url_parts(url).unwrap();
        let file = self.files.entry(path.to_string()).or_default();
        if !append {
            file.clear();
        }
        file.extend_from_slice(data);
        Pending::Ready(Ok(()))
    }
}

fn run_disk(host: &mut Disk, src: &str) -> Result<(), XtError> {
    Interpreter::new().run_source(src, host)
}

#[test]
fn files_are_read_and_written_as_text_or_bytes() {
    let mut disk = Disk {
        ceiling: 6,
        ..Disk::default()
    };
    run_disk(
        &mut disk,
        r#"
put "héllo" & return & "world" into url "file:notes.txt"
put "!" after url "file:notes.txt"
put url "file:notes.txt"
put the number of bytes in url "binfile:notes.txt"
put base64Decode("AP8=") into url "binfile:raw.bin"
put byteToNum(byte 2 of url "binfile:raw.bin")
"#,
    )
    .unwrap();
    assert_eq!(disk.out, vec!["héllo\nworld!", "13", "255"]);
    assert_eq!(disk.files["raw.bin"], vec![0, 255]);
}

#[test]
fn files_not_chosen_need_level_6_and_chosen_ones_don_t() {
    let mut disk = Disk {
        ceiling: 5,
        ..Disk::default()
    };
    disk.files.insert("secret.txt".into(), b"x".to_vec());
    let err = run_disk(&mut disk, "put url \"file:secret.txt\"").unwrap_err();
    assert!(
        err.message
            .contains("Files the person didn't choose in a dialog need user level 6"),
        "{}",
        err.message
    );
    // The person chooses it: then it may be read, at level 5.
    disk.chosen = Some("secret.txt".into());
    run_disk(
        &mut disk,
        "answer file \"Which?\"\nput url (\"file:\" & it)",
    )
    .unwrap();
    assert_eq!(disk.out, vec!["x"]);
}

#[test]
fn a_chosen_folder_opens_the_files_in_it() {
    let mut disk = Disk {
        ceiling: 5,
        ..Disk::default()
    };
    disk.chosen = Some("docs".into());
    run_disk(
        &mut disk,
        "answer folder \"Where?\"\nput \"made\" into url \"file:docs/new.txt\"\nput url \"file:docs/new.txt\"",
    )
    .unwrap();
    assert_eq!(disk.out, vec!["made"]);
    let err = run_disk(
        &mut disk,
        "answer folder \"Where?\"\nput url \"file:documents.txt\"",
    )
    .unwrap_err();
    assert!(
        err.message.contains("level 6"),
        "a name that only starts like the folder is not in it"
    );
}

#[test]
fn url_needs_a_known_kind_and_a_variable_named_url_still_works() {
    let err = run_err("put url \"ftp://x\"");
    assert!(err.message.contains("isn't a url"), "{}", err.message);
    assert_eq!(run("put 5 into url\nput url + 1"), vec!["6"]);
}

// ----- JavaScript (JS-1) -------------------------------------------------------

/// A host that "runs" JavaScript by echoing it, with a ceiling.
struct Js(Vec<String>, u8);
impl Host for Js {
    fn message(&mut self, text: &str) {
        self.0.push(text.to_string());
    }
    fn user_level_ceiling(&self) -> u8 {
        self.1
    }
    fn run_javascript(&mut self, code: &str) -> Pending<Result<String, XtError>> {
        if code.contains("bad") {
            return Pending::Ready(Err(XtError::new("JavaScript error: bad")));
        }
        Pending::Ready(Ok(format!("ran {code}")))
    }
}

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

#[test]
fn javascript_needs_level_6_and_a_host_that_has_it() {
    let mut host = Js(Vec::new(), 5);
    let err = Interpreter::new()
        .run_source("do \"1\" as javascript", &mut host)
        .unwrap_err();
    assert!(
        err.message
            .contains("JavaScript commands need user level 6"),
        "{}",
        err.message
    );
    assert!(run_err("do \"1\" as javascript")
        .message
        .contains("JavaScript isn't available here"));
    // In a part: it must be a browser part (PRT-11).
    assert!(
        run_err("create button \"web\"\ndo \"1\" as javascript in button \"web\"")
            .message
            .contains("needs a browser part")
    );
}

// ----- scripted parts (PRT-1 to PRT-6) ---------------------------------------

const COUNTER: &str = r#"
part Counter extends group
  property count default 0 type integer
  property step default 1 type number
  contains
    button "minus" at 0,0 size 24,24 with label "-"
    field "display" at 28,0 size 60,24
    button "plus" at 92,0 size 24,24 with label "+"
  end contains
  getProp doubled
    return the count of me * 2
  end doubled
  setProp count pValue
    if pValue < 0 then throw "count must be 0 or more"
    pass count
  end count
  on bump
    set the count of me to the count of me + the step of me
    put the count of me into field "display" of me
  end bump
end part
"#;

#[test]
fn a_part_definition_makes_a_kind_with_parts_and_properties() {
    let src = format!(
        "{COUNTER}\ncreate Counter \"c1\"\nput the name of Counter 1\nput the number of Counters\nput the number of buttons of Counter \"c1\"\nput the label of button \"plus\" of Counter 1\nput the rect of button \"plus\" of Counter 1\nput the count of Counter 1\nput the doubled of Counter 1"
    );
    assert_eq!(
        run(&src),
        vec!["Counter \"c1\"", "1", "2", "+", "92,0,116,24", "0", "0"]
    );
}

#[test]
fn a_part_s_handlers_run_with_me_the_instance_and_its_types_are_checked() {
    let src = format!(
        "{COUNTER}\ncreate Counter \"c1\"\nset the step of Counter 1 to 5\nsend \"bump\" to Counter 1\nsend \"bump\" to Counter 1\nput the count of Counter 1\nput field \"display\" of Counter 1\nput the doubled of Counter 1"
    );
    assert_eq!(run(&src), vec!["10", "10", "20"]);
    let err = run_err(&format!(
        "{COUNTER}\ncreate Counter\nset the count of Counter 1 to 1.5"
    ));
    assert!(err.message.contains("whole number"), "{}", err.message);
    let err = run_err(&format!(
        "{COUNTER}\ncreate Counter\nset the count of Counter 1 to -1"
    ));
    assert!(
        err.message.contains("count must be 0 or more"),
        "{}",
        err.message
    );
}

#[test]
fn the_instance_s_own_script_comes_first_and_can_pass_to_its_part() {
    let src = format!(
        "{COUNTER}\ncreate Counter\nset the script of Counter 1 to \"on bump\" & return & \"put \" & quote & \"mine\" & quote & return & \"pass bump\" & return & \"end bump\"\nsend \"bump\" to Counter 1\nput the count of Counter 1"
    );
    assert_eq!(run(&src), vec!["mine", "1"]);
}

#[test]
fn a_part_can_extend_another_and_pass_to_it() {
    let src = r#"
part Base extends button
  property tone default "plain"
  on hello
    put "base " & the tone of me
  end hello
end part
part Fancy extends Base
  on hello
    put "fancy"
    pass hello
  end hello
end part
create Fancy "f"
send "hello" to Fancy "f"
put the number of Bases
put the style of Fancy 1
"#;
    assert_eq!(run(src), vec!["fancy", "base plain", "1", "standard"]);
}

#[test]
fn part_definitions_are_checked_when_loaded() {
    let bad = |src: &str, want: &str| {
        let err = run_err(src);
        assert!(err.message.contains(want), "{want}: {}", err.message);
    };
    bad("part Button extends group\nend part", "built-in kind");
    bad("part P extends card\nend part", "can extend a control");
    bad("part P extends Nothing\nend part", "no kind of object");
    bad(
        "part P extends button\n  property rect default 1\nend part",
        "already has a rect",
    );
    bad(
        "part P\n  property n default x type number\nend part",
        "default of n",
    );
    bad(
        "part P extends button\n  contains\n    field \"f\"\n  end contains\nend part",
        "Only a part that extends group",
    );
    bad("part P\n  put 1\nend part", "Inside a part");
    let err = crate::parse_script("part P\n  property n").unwrap_err();
    assert!(err.incomplete);
}

#[test]
fn a_variable_named_like_nothing_still_works_and_plurals_can_be_given() {
    let src = "part Mouse plural Mice extends graphic\nend part\ncreate Mouse\ncreate Mouse\nput the number of Mice\nput 3 into counter\nput counter";
    assert_eq!(run(src), vec!["2", "3"]);
}

#[test]
fn parts_in_a_stack_s_script_are_saved_and_opened_with_it() {
    let mut host = Capture::default();
    let mut interp = Interpreter::new();
    interp
        .set_variable("tScript", Value::from(COUNTER))
        .unwrap();
    interp
        .run_source("set the script of this stack to tScript", &mut host)
        .unwrap();
    // A kind set by `set the script` is known to scripts parsed after it.
    interp
        .run_source(
            "create Counter \"kept\"\nset the count of Counter 1 to 7\nsave this stack as \"c.xtstack.html\"",
            &mut host,
        )
        .unwrap();
    let tree = &host.files["c.xtstack.html"];
    let group = &tree.children[0].children[0];
    assert_eq!(group.kind, "group", "saved as the kind it extends");
    assert_eq!(group.part.as_deref(), Some("Counter"));
    // A fresh engine: opening the stack compiles its script, which
    // defines the kind again.
    let mut other = Interpreter::new();
    other
        .run_source(
            "open stack \"c.xtstack.html\"\nput the count of Counter \"kept\"\nput the doubled of Counter 1",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["7", "14"]);
}

#[test]
fn an_instance_whose_definition_is_missing_keeps_everything() {
    let mut node = PartNode {
        kind: "group".into(),
        id: 3,
        part: Some("Gadget".into()),
        ..PartNode::default()
    };
    node.props.push(("name".into(), Value::from("g")));
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    interp
        .run_source(
            "create group \"g\"\nput the long id of this stack into x",
            &mut host,
        )
        .unwrap();
    // Without the definition, the instance is an ordinary group named by
    // its kind, and it is saved back with that kind.
    let stack_ref = interp.variable("x").unwrap().text().to_string();
    let mut tree = interp.export_stack(&stack_ref).unwrap();
    tree.children[0].children = vec![node];
    let mut fresh = Interpreter::new();
    let reference = fresh.import_stack(&tree).unwrap();
    let back = fresh.export_stack(&reference).unwrap();
    assert_eq!(back.children[0].children[0].part.as_deref(), Some("Gadget"));
}

#[test]
fn an_unknown_kind_is_found_when_the_script_runs_and_space_calls_still_work() {
    let err = run_err("put the count of Gizmo \"g\"");
    assert!(
        err.message.contains("There is no Gizmo \"g\""),
        "{}",
        err.message
    );
    let err = run_err("create Gizmo \"g\"");
    assert!(
        err.message.contains("no part definition named Gizmo"),
        "{}",
        err.message
    );
    let src = "on greet a, b\n  put a && b\nend greet\nput \"Ada\" into tName\ngreet tName \"hi\"";
    assert_eq!(run(src), vec!["Ada hi"]);
}

// ----- part files (PRT-7, PRT-8) ----------------------------------------------

const BADGE_FILE: &str = "-- badge.xtpart, version 1\npart Badge extends button\n  property level default 1 type integer\n  function shout\n    return \"level \" & the level of me\n  end shout\nend part\n";

#[test]
fn start_using_file_loads_its_parts_for_every_stack_and_stop_removes_them() {
    let mut host = Capture::default();
    host.disk
        .insert("parts/badge.xtpart".into(), BADGE_FILE.into());
    let mut interp = Interpreter::new();
    interp
        .run_source("start using file \"parts/badge.xtpart\"", &mut host)
        .unwrap();
    interp
        .run_source(
            "create Badge \"b\"\nset the level of Badge 1 to 3\nput the number of Badges\nput the level of Badge \"b\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["1", "3"]);
    // Gone, but the instance keeps everything, its kind mark included, so
    // it is a Badge again when the file is loaded again.
    interp
        .run_source(
            "stop using file \"badge.xtpart\"\nput the name of button 1\nput the level of button 1",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out[2..], ["Badge \"b\"", "3"]);
}

#[test]
fn a_saved_stack_carries_its_part_files_and_opens_without_them() {
    let mut host = Capture::default();
    host.disk.insert("badge.xtpart".into(), BADGE_FILE.into());
    let mut first = Interpreter::new();
    first
        .run_source("start using file \"badge.xtpart\"", &mut host)
        .unwrap();
    first
        .run_source(
            "set the name of this stack to \"S\"\ncreate Badge \"b\"\nsave this stack as \"s.xtstack.html\"",
            &mut host,
        )
        .unwrap();
    let tree = host.files["s.xtstack.html"].clone();
    assert_eq!(
        tree.part_files,
        vec![("badge.xtpart".to_string(), BADGE_FILE.to_string())]
    );
    // A fresh engine without the file: the copy defines the kind.
    host.disk.clear();
    let mut second = Interpreter::new();
    second
        .run_source("open stack \"s.xtstack.html\"\ngo stack \"S\"", &mut host)
        .unwrap();
    second
        .run_source("put the level of Badge \"b\"", &mut host)
        .unwrap();
    assert_eq!(host.out.last().map(String::as_str), Some("1"));
}

#[test]
fn a_loaded_part_file_wins_over_a_different_copy_and_part_files_are_checked() {
    let mut host = Capture::default();
    host.disk.insert("badge.xtpart".into(), BADGE_FILE.into());
    let mut first = Interpreter::new();
    first.run_source("start using file \"badge.xtpart\"\ncreate Badge\nsave this stack as \"s.xtstack.html\"", &mut host).unwrap();
    let newer = BADGE_FILE.replace("default 1", "default 2");
    host.disk.insert("badge.xtpart".into(), newer);
    let mut second = Interpreter::new();
    second
        .run_source(
            "start using file \"badge.xtpart\"\nopen stack \"s.xtstack.html\"\nput the result",
            &mut host,
        )
        .unwrap();
    assert!(
        host.out
            .last()
            .unwrap()
            .contains("Using the loaded part file badge.xtpart"),
        "{:?}",
        host.out
    );
    host.disk.insert("bad.xtpart".into(), "put 1".into());
    let err = Interpreter::new()
        .run_source("start using file \"bad.xtpart\"", &mut host)
        .unwrap_err();
    assert!(
        err.message.contains("only part definitions"),
        "{}",
        err.message
    );
    let err = Interpreter::new()
        .run_source("start using file \"missing.xtpart\"", &mut host)
        .unwrap_err();
    assert!(
        err.message.contains("No file missing.xtpart"),
        "{}",
        err.message
    );
}

#[test]
fn the_built_in_kinds_properties_are_data() {
    // PRT-9, PRT-10: each kind's properties, defaults, and types are in
    // the world's registry, from the standard library's part definitions.
    let world = Interpreter::new().world;
    let button = world.kinds.props(crate::ast::ObjKind::Button);
    let hilite = button.iter().find(|d| d.name == "hilite").unwrap();
    assert_eq!(
        (hilite.default.as_str(), hilite.ty.as_str()),
        ("false", "boolean")
    );
    let style = world
        .kinds
        .decl(crate::ast::ObjKind::Button, "style")
        .unwrap();
    assert_eq!(
        (style.default.as_str(), style.ty.as_str()),
        ("standard", "text")
    );
    assert!(world
        .kinds
        .is_builtin(crate::ast::ObjKind::Field, "locktext"));
    assert!(!world.kinds.is_builtin(crate::ast::ObjKind::Field, "score"));
    // And the engine behaves as before: a boolean is checked.
    assert!(
        run_err("create button\nset the hilite of button 1 to maybe")
            .message
            .contains("true or false")
    );
}

#[test]
fn moving_a_group_moves_its_parts_and_resizing_it_does_not() {
    // OBJ-18
    let src = "create group \"G\"\ncreate button \"B\" in group \"G\"\nset the rect of button \"B\" to \"10,10,50,30\"\nset the loc of group \"G\" to \"150,150\"\nput the rect of group \"G\"\nput the rect of button \"B\"\nset the width of group \"G\" to 300\nput the rect of button \"B\"";
    assert_eq!(
        run(src),
        vec!["100,100,200,200", "110,110,150,130", "110,110,150,130"]
    );
}

#[test]
fn the_standard_kinds_come_from_the_library_and_a_bare_engine_has_none() {
    // PRT-10: `stdlib/parts.xt` defines them; without it, a button is a
    // button with no properties of its own, and nothing else breaks.
    assert_eq!(
        run("create button\nput the style of button 1"),
        vec!["standard"]
    );
    let mut bare = Interpreter::bare();
    let mut host = Capture::default();
    bare.run_source(
        "create button \"B\"\nput the style of button 1\nput the short name of button 1",
        &mut host,
    )
    .unwrap();
    assert_eq!(host.out, vec!["", "B"]);
    assert!(bare
        .world
        .kinds
        .props(crate::ast::ObjKind::Button)
        .is_empty());
    // Only the library may define a built-in kind.
    assert!(run_err("part button\nend part")
        .message
        .contains("built-in kind"));
}

// ----- players and browsers (PRT-11) ------------------------------------------

#[test]
fn a_player_is_a_standard_part_that_starts_and_stops() {
    let src = r#"
on playStarted
  put "started " & the short name of the target
end playStarted
on playStopped
  put "stopped"
end playStopped
create player "Song"
set the filename of player "Song" to "song.mp3"
put the paused of player 1
start player "Song"
put the paused of player 1
stop player "Song"
put the paused of player 1 && the number of players && the name of player 1
put the playRate of player 1 && the showController of player 1
"#;
    assert_eq!(
        run(src),
        vec![
            "true",
            "started Song",
            "false",
            "stopped",
            "true 1 player \"Song\"",
            "1 true"
        ]
    );
    assert!(run_err("create button\nstart button 1")
        .message
        .contains("Only a player"));
    let err = run_err("create player\nset the playRate of player 1 to fast");
    assert!(err.message.contains("a number"), "{}", err.message);
}

#[test]
fn a_browser_part_holds_a_page_and_javascript_goes_to_the_host() {
    struct InPart(Vec<String>);
    impl Host for InPart {
        fn message(&mut self, text: &str) {
            self.0.push(text.to_string());
        }
        fn run_javascript_in(
            &mut self,
            part: &str,
            code: &str,
        ) -> Pending<Result<String, XtError>> {
            Pending::Ready(Ok(format!("{code} in {part}")))
        }
    }
    let mut host = InPart(Vec::new());
    Interpreter::new()
        .run_source(
            "create browser \"Web\"\nset the htmlText of browser \"Web\" to \"<p>hi</p>\"\nput the htmlText of browser 1\ndo \"1+1\" as javascript in browser \"Web\"\nput the result",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.0[0], "<p>hi</p>");
    assert!(host.0[1].starts_with("1+1 in part id "), "{}", host.0[1]);
    // A program without browser parts says so.
    assert!(
        run_err("create browser\ndo \"1\" as javascript in browser 1")
            .message
            .contains("doesn't show browser parts")
    );
}

#[test]
fn the_kind_words_come_from_the_library_and_match_the_old_list() {
    // PRT-12: the words for the standard kinds are read from the first
    // lines of stdlib/parts.xt. This is the engine's old fixed list.
    use crate::ast::ObjKind::*;
    let old = [
        ("stack", Stack, false),
        ("stacks", Stack, true),
        ("background", Background, false),
        ("bkgnd", Background, false),
        ("bg", Background, false),
        ("backgrounds", Background, true),
        ("bkgnds", Background, true),
        ("bgs", Background, true),
        ("card", Card, false),
        ("cd", Card, false),
        ("cards", Card, true),
        ("cds", Card, true),
        ("group", Group, false),
        ("groups", Group, true),
        ("button", Button, false),
        ("btn", Button, false),
        ("buttons", Button, true),
        ("btns", Button, true),
        ("field", Field, false),
        ("fld", Field, false),
        ("fields", Field, true),
        ("flds", Field, true),
        ("scrollbar", Scrollbar, false),
        ("scrollbars", Scrollbar, true),
        ("image", Image, false),
        ("images", Image, true),
        ("graphic", Graphic, false),
        ("graphics", Graphic, true),
        ("part", Part, false),
        ("widget", Part, false),
        ("control", Part, false),
        ("parts", Part, true),
        ("widgets", Part, true),
        ("controls", Part, true),
        ("audioclip", AudioClip, false),
        ("audioclips", AudioClip, true),
        ("videoclip", VideoClip, false),
        ("videoclips", VideoClip, true),
    ];
    for (word, kind, plural) in old {
        assert_eq!(
            crate::objects::kind_of_word(word),
            Some((kind, plural)),
            "{word}"
        );
        assert_eq!(
            crate::objects::kind_of_word(&word.to_uppercase()),
            Some((kind, plural)),
            "{word} in capitals"
        );
    }
    for not_a_kind in ["player", "browser", "word", "plural", "synonyms", "foo"] {
        assert_eq!(
            crate::objects::kind_of_word(not_a_kind),
            None,
            "{not_a_kind}"
        );
    }
    // A script's own kind can't have synonyms yet.
    let err = run_err("part Gadget synonyms gdg\nend part");
    assert!(
        err.message.contains("only for the standard kinds"),
        "{}",
        err.message
    );
}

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
    // Not imported: a stack with a broken script doesn't open.
    tree.imported = false;
    tree.id = 78;
    assert!(interp.import_stack(&tree).is_err());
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
fn livecode_forms_bare_object_names_answer_icons_and_there_is() {
    // OBJ-19: a bare word names an object (its own name when it isn't a
    // variable, a variable's value when it is).
    let src = "create stack \"revTools\"\nput the short name of stack revTools\nput \"revTools\" into tName\nput the short name of stack tName";
    assert_eq!(run(src), vec!["revTools", "revTools"]);
    // DLG-5: answer's icon word is read and set aside.
    let mut host = Capture::default();
    Interpreter::new()
        .run_source("answer warning \"Careful\"\nput warning & \"!\"", &mut host)
        .unwrap();
    assert_eq!(host.prompts, vec!["Careful|OK"]);
    assert_eq!(host.out, vec!["warning!"]);
    // OBJ-20: there is a / there is no.
    let src = "create button \"OK\"\nput there is a button \"OK\"\nput there is no button \"OK\"\nput there is a card 9\nput there is not a field 1 of card 9";
    assert_eq!(run(src), vec!["true", "false", "false", "true"]);
}

#[test]
fn answer_file_takes_livecode_type_descriptions() {
    // DLG-4: `with type "label|extensions|mac types"`, repeatable.
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(
            "answer file \"Pick\" with type \"JSON Files|json|JSON\" with type \"Text|txt,md|TEXT\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.dialogs, vec!["AnswerFile|Pick||json/txt/md"]);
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
fn a_very_long_chain_of_operators_compiles() {
    // CMP-1: a widget's base64 in a real stack was an 850-line chain of
    // `&`; compiling it must not run out of stack.
    let mut src = String::from("put \"x\"");
    for _ in 0..5000 {
        src.push_str(" & \"x\"");
    }
    src.push_str(" into t\nput the length of t");
    assert_eq!(run(&src), vec!["5001"]);
}

#[test]
fn livecode_forms_from_the_collection_survey() {
    // SET-2: set without `the`; PRP-9: itemDel; SET-3: cursor hints.
    assert_eq!(
        run("set itemdel to \"/\"\nput item 2 of \"a/b\"\nset cursor to watch\nput the cursor\nset lockCursor to true\nput the lockcursor"),
        vec!["b", "watch", "true"]
    );
    assert_eq!(
        run("create button\nset loc of button 1 to 50,50\nput the loc of button 1"),
        vec!["50,50"]
    );
    // CTL-12: exit to MetaCard; CTL-13: then on the next line.
    assert_eq!(
        run("on t\n  put 1\n  exit to MetaCard\n  put 2\nend t\nt"),
        vec!["1"]
    );
    assert_eq!(run("if 1 = 1\nthen put \"yes\""), vec!["yes"]);
    // HND-14: empty arguments; comma lists in put and return.
    assert_eq!(
        run("function f a, b, c\n  return a & \"|\" & b & \"|\" & c\nend f\nput f(,,3)\nput 1,2 into x\nput x"),
        vec!["||3", "1,2"]
    );
    // grp and img; a `the` expression as an object's name.
    assert_eq!(
        run("create group \"G\"\ncreate image \"I\"\nput the short name of grp \"G\" & the short name of img 1\nput the short name of grp the short name of grp 1"),
        vec!["GI", "G"]
    );
    // SEL-4: the selectedText of a field.
    assert_eq!(
        run("create field \"F\"\nput \"hello world\" into field \"F\"\nselect word 2 of field \"F\"\nput the selectedText of field \"F\"\ncreate field \"G\"\nput \"[\" & the selectedText of field \"G\" & \"]\""),
        vec!["world", "[]"]
    );
    // OXT-9: create widget ... as; DSP-1: dispatch.
    assert_eq!(
        run("create widget \"Piano\" as \"org.example.piano\"\nput the widgetKind of widget \"Piano\""),
        vec!["org.example.piano"]
    );
    assert_eq!(
        run("on greet a, b\n  put a && b\nend greet\ndispatch \"greet\" with \"hi\", \"there\"\nput it\ndispatch \"nobody\"\nput it"),
        vec!["hi there", "handled", "unhandled"]
    );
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
fn livecode_forms_survey_batch_three() {
    // PRP-10: keyed entries of array custom properties.
    assert_eq!(
        run("create image \"P\"\nset the moveCircular[\"centerY\"] of image \"P\" to 40\nset the moveCircular[\"r\"] of image \"P\" to 5\nput the moveCircular[\"centerY\"] of image \"P\"\nput the number of elements of the moveCircular of image \"P\""),
        vec!["40", "2"]
    );
    // grc; (a, b) as one value; dotted names; go invisible.
    assert_eq!(
        run("create graphic \"G\"\nput the short name of grc 1\nput (1, 2)\non Lib.greet\n  put \"dotted\"\nend Lib.greet\nLib.greet\ngo invisible to card 1\nput \"went\""),
        vec!["G", "1,2", "dotted", "went"]
    );
    // DLG-7: and between buttons, as sheet.
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(
            "answer question \"Sure?\" with \"No\" and \"Yes\" as sheet",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.prompts, vec!["Sure?|No/Yes"]);
    // URL-4: a host that knows no files says none exist.
    assert_eq!(
        run("put there is a file \"nowhere.txt\"\nput there is no folder \"x\""),
        vec!["false", "true"]
    );
}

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
fn an_imported_stack_leaves_out_values_it_cant_keep() {
    // OXT-10: an unknown color in another program's stack is noted, not
    // fatal; in libreXTalk's own file it is still an error.
    let mut interp = Interpreter::new();
    let mut tree = interp.export_stack("stack id 1").unwrap();
    tree.children[0]
        .props
        .push(("backcolor".into(), Value::from("Aquamarine3")));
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
        .contains("Aquamarine3"));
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
fn reference_parameters_reach_globals() {
    let src = "on bump @p
  put p * 2 into p
end bump
on twice
  global gN
  put 4 into gN
  bump gN
  put gN
end twice
twice";
    assert_eq!(run(src), vec!["8"]);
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
fn negative_chunk_numbers_count_from_the_end() {
    // CHK-12
    let src = "put \"a,b,c\" into x
put item -1 of x
put item -2 to -1 of x
put \"z\" into item -1 of x
put x
delete item -3 of x
put x
put char -1 of \"hello\"";
    assert_eq!(run(src), vec!["c", "b,c", "a,b,z", "b,z", "o"]);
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
fn create_invisible_and_delete_global() {
    // OBJ-22, ARR-3
    let src = "create invisible button \"b\"
put the visible of button \"b\"
global gA
put 1 into gA[\"x\"]
put 2 into gA[\"y\"]
delete global gA[\"x\"]
put the keys of gA
delete local tNone
put \"ok\"";
    assert_eq!(run(src), vec!["false", "y", "ok"]);
}

#[test]
fn select_before_or_after_a_field() {
    // SEL-1
    let src = "create field \"f\"
put \"hello\" into field \"f\"
select after field \"f\"
put the selectedChunk
select before field \"f\"
put the selectedChunk";
    let out = run(src);
    assert_eq!(out.len(), 2);
    assert!(out[0].starts_with("char 6 to 5"), "{out:?}");
    assert!(out[1].starts_with("char 1 to 0"), "{out:?}");
}

#[test]
fn focus_on_a_field_and_the_font_names() {
    // SEL-5, FNT-1
    let src = "create field \"f\"
put \"abc\" into field \"f\"
create button \"b\"
focus on button \"b\"
put the selectedField
focus on field \"f\"
put the selectedChunk
focus on nothing
put the selectedField
put line 1 of the fontNames
put \"Courier\" is among the lines of the fontNames";
    let out = run(src);
    assert_eq!(out[0], "");
    assert!(out[1].starts_with("char 4 to 3"), "{out:?}");
    assert_eq!(&out[2..], ["", "sans-serif", "true"]);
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
fn split_as_set() {
    // ARR-12
    let src = "put \"red,green,red\" into t
split t by comma as set
put the keys of t
put t[\"green\"]";
    assert_eq!(run(src), vec!["green\nred", "true"]);
}

#[test]
fn put_into_the_selection() {
    // SEL-6
    let src = "create field \"f\"
put \"hello world\" into field \"f\"
select word 2 of field \"f\"
put \"there\" into the selection
put field \"f\"
put \"!\" after the selectedText
put field \"f\"
put the selectedChunk";
    let out = run(src);
    assert_eq!(&out[..2], ["hello there", "hello there!"]);
    assert!(out[2].starts_with("char 13 to 12"), "{out:?}");
}

#[test]
fn do_in_a_widget_and_create_folder_need_a_host() {
    // JS-2, URL-5: the test host has neither.
    assert!(!run_err("create button \"b\"\ndo \"1\" in widget \"b\"")
        .message
        .is_empty());
    assert!(run_err("create folder \"x\"").message.contains("folder"));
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
fn small_compatibility_forms() {
    // VFX-5, EDT-1, DLG-5, DLG-8, SET-4, ARR-13, HND-18, CHK-13, DAT-7, ENV-1
    let src = "create button \"b\"
visual effect barn open
lock screen for visual effect in rect \"0,0,10,10\"
unlock screen
start editing button \"b\"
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
fn delete_through_a_variable_and_the_selection() {
    // OBJ-23, SEL-6
    let src = "create button \"b\"
put it into tObj
delete tObj
put the number of buttons
create field \"f\"
put \"hello world\" into field \"f\"
select word 1 of field \"f\"
delete the selection
put field \"f\"
select line -1 of field \"f\"
put the selectedText
exit \"nothing\"";
    assert_eq!(run(src), vec!["0", " world", " world"]);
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
fn move_without_waiting_finishes_later() {
    let src = "create button \"b\"
set the rect of button \"b\" to \"0,0,20,20\"
move button \"b\" to 200,200 in 4 ticks without waiting
put the loc of button \"b\"
set the script of this card to \"on report\" & return & \"put the loc of button 1\" & return & \"end report\"
send \"report\" to this card in 30 ticks";
    assert_eq!(run(src), vec!["10,10", "200,200"]);
}

#[test]
fn a_handler_named_move_still_works() {
    let src = "on move pX
  put \"moved\" && pX
end move
move 5";
    assert_eq!(run(src), vec!["moved 5"]);
}

/// A pretend network for the socket tests (SCK-1, SCK-2): every socket
/// echoes back what is written to it.
#[derive(Default)]
struct EchoNet {
    out: Vec<String>,
    open: Vec<String>,
    buffered: std::collections::HashMap<String, Vec<u8>>,
    waiting: Vec<(String, String, String)>, // socket, owner, message
    events: Vec<crate::HostEvent>,
}

impl Host for EchoNet {
    fn message(&mut self, text: &str) {
        self.out.push(text.to_string());
    }
    fn socket(&mut self, call: crate::SocketCall) -> Pending<Result<Vec<u8>, XtError>> {
        use crate::SocketRequest as R;
        let done = match call.request {
            R::Open { to } => {
                self.open.push(to.clone());
                if let Some(m) = call.callback {
                    self.events.push(crate::HostEvent {
                        target: call.owner,
                        message: m,
                        args: vec![to.clone().into()],
                    });
                }
                Ok(to.into_bytes())
            }
            R::Write { socket, data } => {
                self.buffered
                    .entry(socket.clone())
                    .or_default()
                    .extend(data);
                // A read waiting in the background gets the data now.
                if let Some(at) = self.waiting.iter().position(|w| w.0 == socket) {
                    let (s, owner, m) = self.waiting.remove(at);
                    let data = std::mem::take(self.buffered.get_mut(&s).unwrap());
                    self.events.push(crate::HostEvent {
                        target: owner,
                        message: m,
                        args: vec![s.into(), Value::from(data)],
                    });
                }
                Ok(Vec::new())
            }
            R::Read { socket, .. } => match call.callback {
                Some(m) => {
                    self.waiting.push((socket, call.owner, m));
                    Ok(Vec::new())
                }
                None => Ok(std::mem::take(self.buffered.entry(socket).or_default())),
            },
            R::Close { socket } => {
                self.open.retain(|s| *s != socket);
                Ok(Vec::new())
            }
            R::Accept { .. } => Ok(Vec::new()),
            R::List => Ok(self.open.join("\n").into_bytes()),
        };
        Pending::Ready(done)
    }
    fn poll_events(&mut self) -> Vec<crate::HostEvent> {
        std::mem::take(&mut self.events)
    }
    fn expects_events(&self) -> bool {
        !self.waiting.is_empty() || !self.events.is_empty()
    }
}

#[test]
fn sockets_through_the_host() {
    let src = "set the script of this card to \"on opened s\" & return & \"put \" & quote & \"opened \" & quote & \" & s\" & return & \"end opened\" & return & \"on got s, d\" & return & \"put \" & quote & \"got \" & quote & \" & d\" & return & \"end got\"
open socket to \"example.org:7\" with message \"opened\"
write \"hello\" & return to socket \"example.org:7\"
read from socket \"example.org:7\" until return
put \"read\" && line 1 of it
read from socket \"example.org:7\" with message \"got\"
write \"later\" to socket \"example.org:7\"
put the openSockets
close socket \"example.org:7\"
put \"[\" & the openSockets & \"]\"
put the socketTimeoutInterval";
    let mut host = EchoNet::default();
    let mut engine = Interpreter::new();
    engine.load(src).expect("loads");
    engine.run_to_end(&mut host).expect("runs");
    assert_eq!(
        host.out,
        vec![
            "read hello",
            "example.org:7",
            "[]",
            "10000",
            "opened example.org:7",
            "got later"
        ]
    );
}

#[test]
fn sockets_need_a_host_that_has_them() {
    assert!(run_err("open socket to \"a:1\"")
        .message
        .contains("Sockets aren't available"));
}

#[test]
fn handlers_named_like_socket_commands_still_work() {
    let src = "on read x
  put \"read\" && x
end read
on accept x
  put \"accept\" && x
end accept
read 1
accept 2";
    assert_eq!(run(src), vec!["read 1", "accept 2"]);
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
fn smaller_gaps_from_real_stacks() {
    // OBJ-24, CTL-13, CTL-17, CHK-14, LEX-10
    let src = "create button \"c\"
show button \"c\" at 50,60
put the loc of button \"c\" && the visible of button \"c\"
put 7 into n
if n = 7
then put \"next-line then\"
repeat for each item i in 1,2,3
  put i after tSum
end repeat
put tSum
put number of codepoints of \"h\u{e9}llo\"
put \"a\" & \\ -- a comment
   \"b\"";
    assert_eq!(
        run(src),
        vec!["50,60 true", "next-line then", "123", "5", "ab"]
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
fn answer_files_and_answer_directory() {
    // DLG-9: `answer files` picks several, one path a line; every path
    // picked may then be used (URL-3). `answer directory` is `answer folder`.
    let mut host = Capture {
        choices: vec![
            Some("/tmp/a.txt\n/tmp/b.txt".to_string()),
            Some("/tmp/d".to_string()),
        ],
        ..Capture::default()
    };
    Interpreter::new()
        .run_source(
            "answer files \"Pick some\" with type \"Text|txt|TEXT\"\nput the number of lines of it\nanswer directory \"Where?\"\nput it",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.dialogs,
        vec!["AnswerFiles|Pick some||txt", "AnswerFolder|Where?||"]
    );
    assert_eq!(host.out, vec!["2", "/tmp/d"]);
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
    // LCK-2: read and remembered; they change nothing yet.
    let src = "lock moves\nlock recent\nlock error dialogs\nput the lockMoves && the lockRecent && the lockErrorDialogs\nunlock moves\nput the lockMoves\nlock cursor\nput the lockCursor\non lock x\n  put \"handler\" && x\nend lock\nlock 5";
    assert_eq!(
        run(src),
        vec!["true true true", "false", "true", "handler 5"]
    );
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

#[test]
fn filter_with_regex_is_an_error_only_when_it_runs() {
    // FLT-1: `regex pattern` compiles, and stops with a clear error when run.
    assert_eq!(
        run("if false then filter t with regex pattern \"^a\"\nput \"ok\""),
        vec!["ok"]
    );
    let e = Interpreter::new()
        .run_source(
            "put \"a\" into t\nfilter t with regex pattern \"^a\"",
            &mut Capture::default(),
        )
        .unwrap_err();
    assert!(e.message.contains("regular expression"), "{}", e.message);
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

// ----- files, processes, and standard streams (STR-1 to STR-6) ---------------

fn disk6() -> Disk {
    Disk {
        ceiling: 6,
        ..Disk::default()
    }
}

#[test]
fn files_open_read_write_and_close() {
    // STR-1, STR-2.
    let mut disk = disk6();
    disk.files
        .insert("in.txt".into(), b"one\r\ntwo\nthree four\n".to_vec());
    run_disk(
        &mut disk,
        r#"
open file "in.txt" for read
put the openFiles
read from file "in.txt" for 1 line
put it
read from file "in.txt" for 3 chars
put it & "|" & the result
read from file "in.txt" until space
put it & "|"
read from file "in.txt" until eof
put it & "|" & the result
read from file "in.txt" at 1 for 3
put it
write "x" to file "in.txt"
put the result
close file "in.txt"
put "[" & the openFiles & "]"
open file "out.txt" for write
write "hello" & return to file "out.txt"
write "J" to file "out.txt" at 1
close file "out.txt"
put url "file:out.txt"
open file "out.txt" for append
write "more" to file "out.txt"
close file "out.txt"
open file "out.txt" for update
write "W" to file "out.txt" at -1
close file "out.txt"
put url "file:out.txt"
read from file "nope.txt" for 1 line
put the result
open file "missing.txt" for read
put the result
"#,
    )
    .unwrap();
    assert_eq!(
        disk.out,
        vec![
            "in.txt",
            "one\n",
            "two|",
            "\nthree |",
            "four\n|eof",
            "one",
            "File is not open for write",
            "[]",
            "Jello\n",
            "Jello\nmorW",
            "File is not open",
            "No file missing.txt"
        ]
    );
}

#[test]
fn binary_files_and_callbacks() {
    // STR-1: binary data as it is; STR-6: with message.
    let mut disk = disk6();
    disk.files.insert("raw.bin".into(), vec![0, 255, 7]);
    let mut interp = Interpreter::new();
    interp
        .run_source(
            r#"
on gotData pName, pData
  put pName && byteToNum(byte 2 of pData)
end gotData
on wrote pName
  put "wrote" && pName
end wrote
open file "raw.bin" for binary update
read from file "raw.bin" for 2 bytes with message "gotData"
put "read started"
write numToByte(9) to file "raw.bin" at end with message "wrote"
close file "raw.bin"
"#,
            &mut disk,
        )
        .unwrap();
    assert_eq!(
        disk.out,
        vec!["read started", "raw.bin 255", "wrote raw.bin"]
    );
    assert_eq!(disk.files["raw.bin"], vec![0, 255, 7, 9]);
}

#[test]
fn processes_go_through_the_host_and_need_level_6() {
    // STR-3 to STR-5.
    let mut disk = disk6();
    run_disk(
        &mut disk,
        r#"
open process "cat" for update
write "hi" & return & "there" & return to process "cat"
read from process "cat" for 1 line
put it
put the openProcesses
read from process "cat" until eof
put it & "|" & the result
kill 9 process "cat"
close process "cat"
put "[" & the openProcesses & "]"
write "out" & return to stdout
write "bad" to stderr
launch document "a.txt" with "Editor"
launch url "https://example.org"
read from stdin for 1 line
put the result
write "x" to process "gone"
put the result
"#,
    )
    .unwrap();
    assert_eq!(
        disk.out,
        vec![
            "hi\n",
            "cat",
            "there\n|eof",
            "[]",
            "no input",
            "Process is not open"
        ]
    );
    assert_eq!(disk.stdout, b"out\n[err]bad".to_vec());
    assert_eq!(
        disk.calls,
        vec![
            "open cat Update",
            "kill 9 cat",
            "launch Document a.txt Some(\"Editor\")",
            "launch Url https://example.org None"
        ]
    );
    // Below level 6 a process is refused, as shell commands are.
    let mut low = Disk {
        ceiling: 5,
        ..Disk::default()
    };
    let err = run_disk(&mut low, "open process \"ls\" for read").unwrap_err();
    assert!(err.message.contains("need user level 6"), "{}", err.message);
}

#[test]
fn stream_words_stay_usable_as_handler_names() {
    // STR-1: each is a command only with the word that names a stream.
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(
            "on open x\n put \"open\" && x\nend open\non launch\n put \"launched\"\nend launch\nopen 5\nlaunch\nput file",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, vec!["open 5", "launched", "file"]);
}

#[test]
fn files_open_with_an_encoding() {
    // STR-1: `for "UTF-16" text write`, as LiveCode 7 has it, and the
    // `-ing` slip real stacks hold.
    let mut disk = disk6();
    run_disk(
        &mut disk,
        r#"
put "UTF-16" into tEncoding
open file "u.txt" for tEncoding text write
write "hé" to file "u.txt"
close file "u.txt"
open file "u.txt" for "UTF-16" text read
read from file "u.txt" until eof
put it
close file "u.txt"
open file "b.bin" for binary writing
write numToByte(1) to file "b.bin"
close file "b.bin"
put the number of bytes in url "binfile:b.bin"
"#,
    )
    .unwrap();
    assert_eq!(disk.out, vec!["hé", "1"]);
    assert_eq!(disk.files["u.txt"], vec![b'h', 0, 0xE9, 0]);
    // A misspelled encoding is an error at once.
    let err = run_disk(&mut disk, "open file \"x\" for \"UTF-99\" text read").unwrap_err();
    assert!(err.message.contains("UTF-99"), "{}", err.message);
}

// ----- the default folder, files, and folders (FLD-1, FLD-2) ------------------

#[test]
fn the_default_folder_and_what_it_holds() {
    let mut disk = Disk {
        ceiling: 6,
        folder: "/home/ada".into(),
        ..Disk::default()
    };
    for path in [
        "/home/ada/a.txt",
        "/home/ada/B.txt",
        "/home/ada/notes/n.txt",
        "/home/ada/pics/p.png",
        "/tmp/t.txt",
    ] {
        disk.files.insert(path.into(), b"x".to_vec());
    }
    run_disk(
        &mut disk,
        r#"
put the defaultFolder
put the files
put the folders
put files("notes") && folders("/home") && files("/tmp")
put "hello" into url "file:new.txt"
put there is a file "new.txt"
set the defaultFolder to "notes"
put the result & "|" & the defaultFolder
open file "n.txt" for read
read from file "n.txt" until eof
put it
close file "n.txt"
set the defaultFolder to "/nowhere"
put the result & "|" & the directory
put files("/missing") & "|" & the result
"#,
    )
    .unwrap();
    assert_eq!(
        disk.out,
        vec![
            "/home/ada",
            "B.txt\na.txt",
            "notes\npics",
            "n.txt ada t.txt",
            "true",
            "|/home/ada/notes",
            "x",
            "can't open directory|/home/ada/notes",
            "|can't open directory"
        ]
    );
    assert_eq!(disk.files["/home/ada/new.txt"], b"hello".to_vec());
    // Listing a folder needs what files need (URL-3).
    let mut low = Disk {
        ceiling: 5,
        folder: "/home/ada".into(),
        ..Disk::default()
    };
    let err = run_disk(&mut low, "put the files").unwrap_err();
    assert!(err.message.contains("need user level 6"), "{}", err.message);
}

#[test]
fn files_stays_a_variable_name() {
    // FLD-2: only `the files` and `files(...)` list a folder.
    let mut host = Capture::default();
    Interpreter::new()
        .run_source("put 3 into files\nput files + 1\nput folders", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["4", "folders"]);
}

#[test]
fn the_detailed_files() {
    // FLD-3: eleven comma-separated items, the name URL-encoded.
    let mut disk = Disk {
        ceiling: 6,
        folder: "/d".into(),
        ..Disk::default()
    };
    disk.files
        .insert("/d/my notes, 2.txt".into(), b"hello".to_vec());
    disk.files.insert("/d/sub/x".into(), Vec::new());
    run_disk(
        &mut disk,
        "put the detailed files\nput the long folders\nput the number of items of the detailed files",
    )
    .unwrap();
    assert_eq!(
        disk.out,
        vec![
            "my+notes%2C+2.txt,5,,,1700000000,,,,,644,",
            "sub,,,,1700000000,,,,,644,",
            "11"
        ]
    );
}

#[test]
fn url_encode_and_decode() {
    // URL-6.
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(
            r#"put urlEncode("a b&c/é-._*~")
put urlDecode("a+b%26c%2f%E9%zz%")
put textDecode(urlDecode(urlEncode(textEncode("€ ok", "UTF-8"))), "UTF-8")"#,
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out,
        vec!["a+b%26c%2F%E9-._*%7E", "a b&c/é%zz%", "€ ok"]
    );
}

// ----- play (SND-2 to SND-4) -----------------------------------------------

#[test]
fn play_clips_notes_and_files() {
    let mut disk = Disk {
        ceiling: 6,
        folder: "/d".into(),
        ..Disk::default()
    };
    disk.files
        .insert("/d/ding.wav".into(), b"RIFF....WAVEfmt ".to_vec());
    disk.files.insert("/d/broken".into(), b"x".to_vec());
    run_disk(
        &mut disk,
        r#"
put the sound
create audioClip "chime"
set the text of audioClip "chime" to numToByte(1) & numToByte(2)
play "chime"
put the sound
play stop
put the sound
play "harpsichord" "c4q e g c5h"
play "flute" looping
play audioClip "chime" looping
play "ding.wav"
play "nothing here"
put the result
play audioClip "missing"
put the result
create audioClip "silent"
play "silent"
put the result
play "broken"
put the result
"#,
    )
    .unwrap();
    assert_eq!(
        disk.out,
        vec![
            "done",
            "chime",
            "done",
            "can't find sound \"nothing here\"",
            "no such audioClip \"missing\"",
            "audioClip \"silent\" has no sound yet",
            "can't play that"
        ]
    );
    let played: Vec<(&str, bool)> = disk
        .sounds
        .iter()
        .map(|s| (s.name.as_str(), s.looping))
        .collect();
    assert_eq!(
        played,
        vec![
            ("chime", false),
            ("harpsichord", false),
            ("flute", true),
            ("chime", true),
            ("ding.wav", false)
        ]
    );
    assert_eq!(disk.sounds[0].data, vec![1, 2]);
    // The notes became a WAV: 0.5 + 0.5 + 0.5 + 1 seconds at the default
    // tempo, 120 (SND-3).
    assert_eq!(crate::music::sound_type(&disk.sounds[1].data), "wav");
    assert_eq!(disk.sounds[1].data.len(), 44 + (22_050 * 5 / 2) * 2);
    // An unreadable note is skipped (SND-4); a tempo that isn't above 0 is
    // an error a script can catch.
    run_disk(&mut disk, r#"play "flute" "c4z e""#).unwrap();
    let err = run_disk(&mut disk, r#"play "flute" tempo 0 "c""#).unwrap_err();
    assert!(err.message.contains("tempo"), "{}", err.message);
}

#[test]
fn play_stays_a_handler_name() {
    // SND-2: `play` with nothing after it calls a handler.
    let mut host = Capture::default();
    Interpreter::new()
        .run_source("on play\n  put \"played\"\nend play\nplay", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["played"]);
}

#[test]
fn a_note_without_a_length_letter_warns_and_plays() {
    // SND-4: `e.` is not a note HyperCard reads; it plays at the last
    // note's length, and the host gets a warning, not an error.
    let host = run_full("play \"flute\" \"c4q e. g zz\"\nput \"played\"");
    assert_eq!(host.out, vec!["played"]);
    assert_eq!(host.warnings.len(), 2, "{:?}", host.warnings);
    assert!(host.warnings[0].contains("\"e.\""), "{:?}", host.warnings);
    // An unreadable note is skipped, as HyperCard skipped it.
    assert!(
        host.warnings[1].contains("\"zz\", so it is skipped"),
        "{:?}",
        host.warnings
    );
}

#[test]
fn unquoted_play_sentences() {
    // SND-5: an unquoted sentence runs to the end of the line; sharps and
    // dots stay in their notes; `\` and `¬` continue it; a `#` after a
    // space is still a comment; one word that isn't a note is a variable.
    let mut disk = Disk {
        ceiling: 6,
        ..Disk::default()
    };
    run_disk(
        &mut disk,
        "play harpsichord c4q d#5e. 60q bb3 # a comment
play \"flute\" tempo 60 c4w \\
  e g ¬
  c5
put \"c d\" into tNotes
play flute tNotes
play \"flute\" c d; put \"after\"
play boing
play zither c e g",
    )
    .unwrap();
    assert_eq!(disk.out, vec!["after"]);
    let names: Vec<&str> = disk.sounds.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["harpsichord", "flute", "flute", "flute", "boing", "zither"]
    );
    // 4 notes at 120: c4q, d#5e. (dotted eighth), 60q, and bb3 carrying the
    // quarter: 0.5 + 0.375 + 0.5 + 0.5 seconds.
    let secs = |i: usize| (disk.sounds[i].data.len() - 44) as f64 / 2.0 / 22_050.0;
    assert!((secs(0) - 1.875).abs() < 0.001, "{}", secs(0));
    // Four whole notes at 60, carried: 16 seconds.
    assert!((secs(1) - 16.0).abs() < 0.001, "{}", secs(1));
    // From the variable: two quarter notes.
    assert!((secs(2) - 1.0).abs() < 0.001, "{}", secs(2));
    // An unknown voice plays the default, the harpsichord.
    assert_eq!(
        disk.sounds[5].data,
        crate::music::render_wav(
            "harpsichord",
            &crate::music::parse_notes("c e g", 120.0).unwrap().0
        )
    );
}

#[test]
fn hash_comments_still_work_outside_play() {
    let mut host = Capture::default();
    Interpreter::new()
        .run_source("put \"a\"# a comment\nput \"b\" # another", &mut host)
        .unwrap();
    assert_eq!(host.out, vec!["a", "b"]);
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

// ----- substacks (SUB-1 to SUB-3) ------

#[test]
fn a_stack_becomes_a_substack_of_another() {
    let out = run(r#"
set the name of this stack to "Main"
set the script of this stack to "on hello; put the short name of the target; end hello"
create stack "Tools"
put the mainStack of stack "Tools"
set the mainStack of stack "Tools" to "Main"
put the mainStack of stack "Tools"
put the substacks of stack "Main"
put the mainStack of stack "Main"
put the short name of the owner of stack "Tools"
-- Messages go on from the substack to its mainstack.
send "hello" to card 1 of stack "Tools"
create stack "Palette"
set the mainStack of stack "Palette" to "Main"
put the substacks of stack "Main"
-- And a substack can be a mainstack again.
set the mainStack of stack "Palette" to "Palette"
put the substacks of stack "Main"
"#);
    assert_eq!(
        out,
        vec![
            "Tools",
            "Main",
            "Tools",
            "Main",
            "Main",
            "card id 2",
            "Tools\nPalette",
            "Tools"
        ]
    );
}

#[test]
fn substacks_cant_have_substacks() {
    let err = run_err(
        r#"set the name of this stack to "Main"
create stack "A"
create stack "B"
set the mainStack of stack "A" to "Main"
set the mainStack of stack "B" to "A""#,
    );
    assert!(
        err.message.contains("can't have substacks"),
        "{}",
        err.message
    );
    let err = run_err(
        r#"set the name of this stack to "Main"
create stack "A"
set the mainStack of stack "A" to "Main"
set the mainStack of stack "Main" to "A""#,
    );
    assert!(
        err.message.contains("substacks of its own"),
        "{}",
        err.message
    );
    assert!(run_err("set the substacks of this stack to \"x\"")
        .message
        .contains("mainStack"));
}

#[test]
fn substacks_are_saved_and_opened_with_their_mainstack() {
    let mut host = Capture::default();
    let mut first = Interpreter::new();
    first
        .run_source(
            r#"set the name of this stack to "Main"
create stack "Tools"
create button "Hammer"
set the script of button "Hammer" to "on mouseUp; put 1; end mouseUp"
set the mainStack of stack "Tools" to "Main"
-- Saving the substack saves its mainstack's file.
save stack "Main" as "main.xtstack.html"
save stack "Tools""#,
            &mut host,
        )
        .unwrap();
    let saved = &host.files["main.xtstack.html"];
    assert_eq!(
        saved.children.iter().filter(|c| c.kind == "stack").count(),
        1
    );
    let mut second = Interpreter::new();
    second
        .run_source(
            r#"open stack "main.xtstack.html"
put the short name of this stack
put the substacks of this stack
put the short name of button 1 of card 1 of stack "Tools"
put the number of cards of stack "Tools"
put the openStacks
-- Deleting the mainstack deletes its substacks.
go stack "Untitled"
delete stack "Main"
put there is a stack "Tools""#,
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out[host.out.len() - 6..],
        ["Main", "Tools", "Hammer", "1", "Main\nUntitled", "false"]
    );
}

// ----- graphic shapes and points (GRC-1, GRC-2) ------

#[test]
fn a_graphics_points_fit_its_rect_and_follow_it() {
    let out = run(r#"
create graphic "Path"
set the style of graphic "Path" to "line"
set the lineSize of graphic "Path" to 2
set the points of graphic "Path" to "10,20" & return & "50,80" & return & "90,20"
put the rect of graphic "Path"
-- Moving the graphic moves its points.
set the left of graphic "Path" to 109
put the points of graphic "Path"
-- Resizing it stretches them.
set the width of graphic "Path" to 162
put line 3 of the points of graphic "Path"
put the polySides of graphic "Path" && the roundRadius of graphic "Path" && the endArrow of graphic "Path"
-- Moving a group moves its graphics' points too.
create group "G"
create graphic "Tri" in group "G"
set the points of graphic "Tri" to "0,0" & return & "10,0" & return & "5,5"
set the left of group "G" to (the left of group "G" + 100)
put line 2 of the points of graphic "Tri"
"#);
    assert_eq!(
        out,
        vec![
            "9,19,91,81",
            "110,20\n150,80\n190,20",
            "269,20",
            "4 15 false",
            "110,0",
        ]
    );
}

#[test]
fn graphic_points_are_saved_and_opened_unchanged() {
    let mut host = Capture::default();
    let mut first = Interpreter::new();
    first
        .run_source(
            r#"create graphic "P"
set the style of graphic "P" to "polygon"
set the points of graphic "P" to "5,5" & return & "45,5" & return & "" & return & "25,40"
save this stack as "p.xtstack.html""#,
            &mut host,
        )
        .unwrap();
    let mut second = Interpreter::new();
    second
        .run_source(
            "open stack \"p.xtstack.html\"\nput the points of graphic \"P\"\nput the rect of graphic \"P\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out[host.out.len() - 2..],
        ["5,5\n45,5\n\n25,40", "4,4,46,41"]
    );
}

// ----- controls asked of a stack (OBJ-25) ------

#[test]
fn a_control_of_a_stack_is_on_its_current_card() {
    let out = run(r#"
create stack "Tools"
create button "Hammer"
create field "Note"
put "hi" into field "Note"
create card
create button "Saw"
go stack "Untitled"
-- Tools shows its second card, so that is where its controls are found.
put the short name of button 1 of stack "Tools"
go card 1 of stack "Tools"
go stack "Untitled"
put the short name of button 1 of stack "Tools"
put the short name of button "Hammer" of stack "Tools"
put field "Note" of stack "Tools"
put the number of buttons of stack "Tools"
put the number of controls of stack "Tools"
set the label of button 1 of stack "Tools" to "Hit"
put the label of btn "Hammer" of stack "Tools"
put "there" after field 1 of stack "Tools"
put field 1 of stack "Tools"
put there is a button "Hammer" of stack "Tools"
put there is a button "Saw" of stack "Tools"
put the short name of card 1 of stack "Tools"
"#);
    assert_eq!(
        out,
        vec![
            "Saw",
            "Hammer",
            "Hammer",
            "hi",
            "1",
            "2",
            "Hit",
            "hithere",
            "true",
            "false",
            "card id 2"
        ]
    );
}

#[test]
fn stop_playing_stops_the_sound() {
    // SND-6: LiveCode's `stop playing`, with or without a clip.
    let mut disk = Disk {
        ceiling: 6,
        ..Disk::default()
    };
    run_disk(
        &mut disk,
        r#"create audioClip "chime"
set the text of audioClip "chime" to numToByte(1) & numToByte(2)
play audioClip "chime"
put the sound
stop playing audioClip "chime"
put the sound
play "chime"
stop playing
put the sound"#,
    )
    .unwrap();
    assert_eq!(disk.out, vec!["chime", "done", "done"]);
}

// ----- quick fixes from the collection survey ------

#[test]
fn objects_named_by_chunks_and_this_card_of_a_stack() {
    // OBJ-26 to OBJ-28, SFM-7.
    let out = run(r#"
create button "a"
put the id of btn 1 into tList
set the width of btn id item 1 of tList to \
  50
put the width of btn 1
put "a,b" into tNames
put the short name of btn item 1 of tNames
create stack "Other"
create card
create background
go stack "Untitled"
put the short id of this card of stack "Other"
put the short id of this bg of stack "Other"
put the short name of this stack
open stack "Other" of this stack
put the short name of this stack
put item 2 of tNames
"#);
    assert_eq!(out, vec!["50", "a", "3", "4", "Untitled", "Other", "b"]);
}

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

#[test]
fn type_puts_text_into_the_selection() {
    // SEL-7.
    let out = run(r#"
create field "f"
put "ac" into fld "f"
select after char 1 of fld "f"
type "b"
type "!" with shiftKey
put fld "f"
"#);
    assert_eq!(out, vec!["ab!c"]);
}

#[test]
fn a_scripts_own_type_handler_wins() {
    // SEL-7: `type` steps aside for a handler the script defines.
    let out = run(r#"
on type pWhat
  put "mine:" & pWhat
end type
type "x"
"#);
    assert_eq!(out, vec!["mine:x"]);
}

// ----- styled text (STY-1 to STY-5) ------

#[test]
fn chunks_of_fields_have_styles() {
    let out = run(r#"
create field "f"
put "a cat and a cat" & return & "second line" into fld "f"
set the textStyle of word 2 of fld "f" to "bold"
set the textStyle of word 5 of line 1 of fld "f" to "italic, bold"
set the textColor of line 2 of fld "f" to "red"
put the htmlText of fld "f"
put the textStyle of word 2 of fld "f"
put the textStyle of word 1 to 2 of fld "f"
put the textStyle of word 3 of fld "f"
put the foreColor of char 1 of line 2 of fld "f"
-- Replacing keeps every match styled as before (STY-2).
replace "cat" with "tiger" in fld "f"
put the htmlText of line 1 of fld "f"
put "the " before fld "f"
put the htmlText of line 1 of fld "f"
set the textStyle of line 1 of fld "f" to "plain"
put the htmlText of line 1 of fld "f"
"#);
    assert_eq!(
        out,
        vec![
            "<p>a <b>cat</b> and a <b><i>cat</i></b></p>\n<p><font color=\"red\">second line</font></p>",
            "bold",
            "mixed",
            "",
            "red",
            "<p>a <b>tiger</b> and a <b><i>tiger</i></b></p>",
            "<p>the a <b>tiger</b> and a <b><i>tiger</i></b></p>",
            "<p>the a tiger and a tiger</p>",
        ]
    );
}

#[test]
fn html_and_styled_text_set_a_fields_text_and_styles() {
    let out = run(r#"
create field "f"
set the htmlText of fld "f" to "<p>x <b>y</b></p><p>z &amp; <i>w</i></p>"
put fld "f"
put the textStyle of char 3 of fld "f"
put the styledText of fld "f" into s
put s[1]["runs"][2]["text"] && the keys of s[1]["runs"][2]["style"]["textStyle"]
put the number of elements of s
set the htmlText of fld "f" to empty
set the styledText of fld "f" to s
put the htmlText of fld "f"
set the htmlText of word 1 of fld "f" to "<u>An</u>"
put the htmlText of line 1 of fld "f"
"#);
    assert_eq!(
        out,
        vec![
            "x y\nz & w",
            "bold",
            "y bold",
            "2",
            "<p>x <b>y</b></p>\n<p>z &amp; <i>w</i></p>",
            "<p><u>An</u> <b>y</b></p>",
        ]
    );
}

#[test]
fn bad_text_styles_and_chunks_of_variables_are_errors() {
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let err = interp
        .run_source(
            "create field \"f\"\nput \"a\" into fld \"f\"\nset the textStyle of char 1 of fld \"f\" to \"sparkly\"",
            &mut host,
        )
        .unwrap_err();
    assert!(
        err.message.contains("isn't a text style"),
        "{}",
        err.message
    );
}

#[test]
fn styled_fields_are_saved_and_opened() {
    let mut host = Capture::default();
    let mut first = Interpreter::new();
    first
        .run_source(
            r#"create field "f"
put "a cat & a dog" & return & "x < y" into fld "f"
set the textStyle of word 2 of fld "f" to "bold"
set the textColor of line 2 of fld "f" to "red"
save this stack as "s.xtstack.html""#,
            &mut host,
        )
        .unwrap();
    let mut second = Interpreter::new();
    second
        .run_source(
            "open stack \"s.xtstack.html\"\nput the htmlText of fld \"f\"\nput fld \"f\"",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out[host.out.len() - 2..],
        [
            "<p>a <b>cat</b> &amp; a dog</p>\n<p><font color=\"red\">x &lt; y</font></p>",
            "a cat & a dog\nx < y"
        ]
    );
}

#[test]
fn html_text_keeps_spaces_tabs_and_carriage_returns() {
    // STY-4: text survives its htmlText exactly.
    let out = run(r#"
create field "f"
put "  a b  " & return & tab & "c" & numToChar(13) & "d" into tText
put tText into fld "f"
set the textStyle of word 2 of fld "f" to "bold"
put the htmlText of fld "f" into tHTML
set the htmlText of fld "f" to tHTML
put (fld "f" is tText) && (the length of fld "f" = the length of tText)
"#);
    assert_eq!(out, vec!["true true"]);
}

#[test]
fn the_selection_has_styles() {
    // STY-9: what a Font, Size, or Style menu does.
    let out = run(r#"
create field "F"
put "one two three" into field "F"
set the textSize of the selection to 99
select word 2 of field "F"
set the textSize of the selection to 20
set the textStyle of the selectedText to "bold"
set the textColor of the selectedChunk to "red"
put the textSize of the selection && the textStyle of the selection
put the htmlText of field "F"
"#);
    assert_eq!(
        out,
        vec![
            "20 bold",
            "<p>one <font size=\"20\" color=\"red\"><b>two</b></font> three</p>",
        ]
    );
}

#[test]
fn fields_as_rtf_and_markdown() {
    // STY-6, STY-7.
    let out = run(r##"
create field "F"
set the markdownText of field "F" to "# Title" & return & "a **b** [c](u)" & return & "- one"
put field "F"
put the textStyle of word 2 of line 2 of field "F"
put the markdownText of field "F"
put the markdownText of word 2 of line 2 of field "F"
put the RTFText of field "F" into tRTF
put tRTF begins with "{\rtf1"
create field "G"
set the rtfText of field "G" to tRTF
put the markdownText of field "G" is the markdownText of field "F"
set the markdownText of word 1 of line 2 of field "G" to "*x*"
put the htmlText of word 1 of line 2 of field "G"
try
  set the rtfText of field "G" to "not rtf"
catch e
  put e
end try
put line 3 of field "G"
"##);
    assert_eq!(
        out,
        vec![
            "Title\na b c\n• one",
            "bold",
            "# Title\na **b** [c](u)\n- one",
            "**b**",
            "true",
            "true",
            "<p><i>x</i></p>",
            "The RTFText must be RTF, which starts with {\\rtf",
            "• one",
        ]
    );
}

#[test]
fn objects_can_be_selected() {
    // SEL-8.
    let out = run(r#"
create button "A"
create button "B"
create field "F"
put "one two" into field "F"
select button "A" and field "F"
repeat for each line x in the selectedObjects
  put the name of x
end repeat
put the selected of button "A" && the selected of button "B"
set the selected of button "B" to true
put the number of lines in the selectedObjects
select the selectedObject
put the number of lines in the selectedObject
select button "B"
set the label of the selectedObject to "Hi"
put the label of button "B"
put the selectedText is empty
put the selectedObject into tObj
select word 1 of field "F"
put the selectedText && (the selectedObject is empty)
select tObj
put the name of the selectedObject
delete the selectedObject
put (the selectedObject is empty) && the number of buttons
select button "A"
select empty
put the selectedObject is empty
try
  select this card
catch e
  put e
end try
"#);
    assert_eq!(
        out,
        vec![
            "button \"A\"",
            "field \"F\"",
            "true false",
            "3",
            "3",
            "Hi",
            "true",
            "one true",
            "button \"B\"",
            "true 1",
            "true",
            "Only controls can be selected, not card id 2",
        ]
    );
}

#[test]
fn selecting_objects_tells_the_card() {
    // SEL-8: only when the selection changes.
    let out = run(r#"
create button "A"
set the script of this card to "on selectedObjectChanged; put the number of lines in the selectedObjects; end selectedObjectChanged"
select button "A"
select button "A"
set the selected of button "A" to false
"#);
    assert_eq!(out, vec!["1", "0"]);
}

#[test]
fn a_handler_named_select_still_works() {
    let out = run("on select x\nput \"mine\" && x\nend select\nselect 3");
    assert_eq!(out, vec!["mine 3"]);
}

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

const LAYERS: &str = "create background
create field \"CardF\"
create button \"CardB\"
create field \"BgF\" in this background
create button \"BgB\" in this background
";

#[test]
fn card_and_background_controls() {
    // OBJ-30: the prefix says which layer, by number and by name.
    let src = format!(
        "{LAYERS}put the short name of card field 1 && the short name of bg field 1
put the short name of last bg button && the short name of first card button
put there is a bg field \"CardF\" && there is a card field \"BgF\" && there is a field \"BgF\"
create field \"Second\"
put the number of card fields && the number of bkgnd fields
create card \"Two\"
put the number of card fields && the number of card fields of card 1
put the short name of bg field 1 of card 1"
    );
    assert_eq!(
        run(&src),
        [
            "CardF BgF",
            "BgB CardB",
            "false false true",
            "2 1",
            "0 2",
            "BgF"
        ]
    );
    let e = run_err(&format!("{LAYERS}put bg field \"CardF\""));
    assert!(e.message.contains("no background field"), "{}", e.message);
}

#[test]
fn hc_addressing() {
    // OBJ-31, as observed in OpenXTalk.
    let src = format!(
        "{LAYERS}put the HCAddressing of this stack && the name of field \"BgF\"
set the HCAddressing of this stack to true
put the short name of field 1 && the short name of button 1 && the number of fields
put there is a field \"CardF\" && there is a field \"BgF\" && there is a button \"BgB\" && there is a button \"CardB\"
put the name of bg field 1 & \",\" & the abbreviated name of button 1
put the abbreviated id of card field 1
put the short name of card field 1
put the long id of bg field 1 into tRef
put the short name of tRef
put the long name of bg field 1 begins with \"bkgnd field\"
set the style of button 1 to \"menu\"
put the style of button 1
set the style of button 1 to \"popup\"
set the HCAddressing of this stack to false
put the style of button \"CardB\""
    );
    assert_eq!(
        run(&src),
        [
            "false field \"BgF\"",
            "BgF CardB 1",
            "false true false true",
            "bkgnd field \"BgF\",card button \"CardB\"",
            "card field id 4",
            "CardF",
            "BgF",
            "true",
            "popup",
            "menu",
        ]
    );
}

#[test]
fn each_card_has_its_own_background_text() {
    // OBJ-32, as observed in OpenXTalk.
    assert_eq!(
        run("create background
create field \"N\" in this background
put \"one\" into field \"N\"
create card \"Two\"
put \"[\" & field \"N\" & \"]\"
put \"two\" into field \"N\"
put field \"N\" of card 1
put \"uno\" into field \"N\" of card 1
put \" dos\" after field \"N\" of card 1
put \"X\" into char 1 of field \"N\" of card 1
put field \"N\" of card 1 & \",\" & field \"N\" of card 2 & \",\" & the text of field \"N\" of card 1
set the text of field \"N\" of card 1 to \"uno\"
go card 1
put field \"N\" & \",\" & field \"N\" of card 2
go card 2
set the sharedText of field \"N\" to true
put field \"N\" of card 1 & \",\" & field \"N\" of card 2
put \"both\" into field \"N\"
go card 1
put field \"N\"
go card 2
set the sharedText of field \"N\" to false
put field \"N\" of card 1 & \",\" & field \"N\" of card 2"),
        [
            "[]",
            "one",
            "Xno dos,two,Xno dos",
            "uno,two",
            "two,two",
            "both",
            "uno,both",
        ]
    );
}

#[test]
fn each_card_can_have_its_own_hilites_and_styles() {
    // OBJ-32: hilites are shared unless sharedHilite is false.
    assert_eq!(
        run("create background
create button \"C\" in this background
create field \"N\" in this background
put \"bold\" into field \"N\"
set the textStyle of char 1 to 4 of field \"N\" to \"bold\"
set the hilite of button \"C\" to true
create card \"Two\"
put the hilite of button \"C\"
set the sharedHilite of button \"C\" to false
set the hilite of button \"C\" to false
go card 1
set the hilite of button \"C\" to true
put the textStyle of char 1 of field \"N\"
go card 2
put the hilite of button \"C\" && the hilite of button \"C\" of card 1
put \"plain\" into field \"N\"
put the textStyle of char 1 of field \"N\" is \"bold\"
put the textStyle of char 1 of field \"N\" of card 1"),
        ["true", "bold", "false true", "false", "bold"]
    );
}

#[test]
fn texts_for_each_card_are_found_saved_and_deleted() {
    // OBJ-32
    let mut host = Capture::default();
    let mut vm = Interpreter::new();
    vm.run_source(
        "create background
create field \"N\" in this background
put \"apple\" into field \"N\"
create card \"Two\"
put \"pear\" into field \"N\"
create card \"Three\"
put \"apple pie\" into field \"N\"
go card 1
find \"pear\"
put the short name of this card && the foundText
find \"pie\"
put the short name of this card && the foundText
go card 2",
        &mut host,
    )
    .unwrap();
    assert_eq!(host.out, ["Two pear", "Three pie"]);

    let tree = vm.export_stack("stack id 1").unwrap();
    let texts: Vec<_> = tree
        .children
        .iter()
        .flat_map(|c| c.own.iter().map(|(_, _, v)| v.text().to_string()))
        .collect();
    assert_eq!(texts, ["apple", "pear", "apple pie"]);

    let mut host = Capture::default();
    let mut other = Interpreter::new();
    let opened = other.import_stack(&tree).unwrap();
    let mut again = other.export_stack(&opened).unwrap();
    again.id = tree.id;
    assert_eq!(again, tree);
    other
        .run_source(
            &format!(
                "go card 1 of {opened}
put field \"N\"
go card 3
put field \"N\"
delete card 3
put field \"N\" & \",\" & field \"N\" of card 1"
            ),
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["apple", "apple pie", "pear,apple"]);

    // A file from before had one text for all cards, and still has.
    let mut old = tree.clone();
    for c in &mut old.children {
        c.own.clear();
        for f in &mut c.children {
            f.props.push(("text".to_string(), Value::from("same")));
        }
    }
    let mut host = Capture::default();
    let mut vm = Interpreter::new();
    let opened = vm.import_stack(&old).unwrap();
    vm.run_source(
        &format!("go card 2 of {opened}\nput field \"N\" && the sharedText of field \"N\""),
        &mut host,
    )
    .unwrap();
    assert_eq!(host.out, ["same true"]);
}

#[test]
fn a_background_is_a_group_several_cards_show() {
    // OBJ-33, as observed in OpenXTalk, but a background goes to the back.
    assert_eq!(
        run("create button \"B\"
create group \"Nav\"
create button \"Home\" in group \"Nav\"
put the backgroundBehavior of group \"Nav\" && the sharedBehavior of group \"Nav\"
set the backgroundBehavior of group \"Nav\" to true
put the backgroundBehavior of group \"Nav\" && the sharedBehavior of group \"Nav\"
put the short name of this background && the number of backgrounds
create card \"Two\"
put there is a button \"Home\" && the short name of group 1
create group \"Extra\"
set the sharedBehavior of group \"Extra\" to true
place group \"Extra\" onto card 1
create card \"Three\"
put there is a group \"Nav\" && there is a group \"Extra\"
remove group \"Nav\" from card 3
put there is a group \"Nav\" && there is a background \"Nav\"
place background \"Nav\" onto card 3
put there is a group \"Nav\"
go card 1
put there is a group \"Extra\"
delete card 2
put there is a button \"Home\" && there is a group \"Extra\"
delete background \"Nav\"
put there is a button \"Home\" && the number of backgrounds"),
        [
            "false false",
            "true true",
            "Nav 1",
            "true Nav",
            "true false",
            "false true",
            "true",
            "true",
            "true true",
            "false 1",
        ]
    );
    let e = run_err("put the short name of this background");
    assert!(e.message.contains("no background"), "{}", e.message);
    let e = run_err("create group \"A\"\ncreate group \"B\" in group \"A\"\nset the sharedBehavior of group \"B\" to true");
    assert!(e.message.contains("inside another group"), "{}", e.message);
    // Handlers of these names still work.
    assert_eq!(run("on place x\nput x\nend place\nplace 3"), ["3"]);
}

#[test]
fn messages_pass_through_every_background() {
    // OBJ-33, in the order OpenXTalk sends them.
    let script = "create button \"B\"
create background \"G1\"
create button \"In1\" in background \"G1\"
create background \"G2\"
repeat for each item tName in \"G1,G2\"
put \"on ping\" & return & \"put\" && quote & tName & quote & return & \"pass ping\" & return & \"end ping\" into tScript
set the script of background tName to tScript
end repeat
set the script of this card to \"on ping\" & return & \"put\" && quote & \"card\" & quote & return & \"pass ping\" & return & \"end ping\"
set the script of this stack to \"on ping\" & return & \"put\" && quote & \"stack\" & quote & return & \"end ping\"
";
    let from = |name: &str| run(&format!("{script}send \"ping\" to button \"{name}\""));
    assert_eq!(from("B"), ["card", "G2", "G1", "stack"]);
    assert_eq!(from("In1"), ["G1", "card", "G2", "stack"]);
}

#[test]
fn shared_groups_are_saved_and_keep_their_texts() {
    // OBJ-33 with OBJ-32
    let mut host = Capture::default();
    let mut vm = Interpreter::new();
    vm.run_source(
        "create background \"A\"
create field \"F\" in background \"A\"
put \"one\" into field \"F\"
create button \"Own\"
create background \"B\"
create group \"S\"
create field \"G\" in group \"S\"
put \"kept\" into field \"G\"
set the sharedBehavior of group \"S\" to true
create card \"Two\"
put \"two\" into field \"F\"
remove background \"A\" from card 2
place background \"A\" onto card 2
put field \"F\" && field \"F\" of card 1
place group \"S\" of card 1 onto card 2
put \"[\" & field \"G\" & \"]\" && field \"G\" of card 1",
        &mut host,
    )
    .unwrap();
    assert_eq!(host.out, ["two one", "[] kept"]);
    let tree = vm.export_stack("stack id 1").unwrap();
    let mut other = Interpreter::new();
    let opened = other.import_stack(&tree).unwrap();
    let mut again = other.export_stack(&opened).unwrap();
    again.id = tree.id;
    assert_eq!(again, tree);

    // A background nothing uses, from a file of before, is left out.
    let mut old = tree.clone();
    old.children.push(PartNode {
        kind: "background".into(),
        id: 900,
        ..PartNode::default()
    });
    let mut other = Interpreter::new();
    let opened = other.import_stack(&old).unwrap();
    let back = other.export_stack(&opened).unwrap();
    assert!(back.children.iter().all(|c| c.id != 900));
}

#[test]
fn controls_are_numbered_in_layer_order() {
    // OBJ-34, as observed in OpenXTalk.
    let make = "create button \"A\"
create group \"G\"
create button \"In\" in group \"G\"
create group \"Deep\" in group \"G\"
create button \"In2\" in group \"Deep\"
create button \"Z\"
create group \"Bg\"
create button \"BgB\" in group \"Bg\"
set the backgroundBehavior of group \"Bg\" to true
";
    let out = run(&format!(
        "{make}put the number of buttons && the number of groups && the number of controls
put the number of cd buttons && the number of bg buttons && the number of cd controls && the number of bg controls
put the number of buttons of group 1 && the number of controls of group 1 && the number of backgrounds
repeat with i = 1 to 8
put the short name of control i & space after tNames
end repeat
put tNames
put the short name of button 5 && the short name of last button && the short name of group 3
put the short name of cd button 3 && the short name of bg button 1 && the short name of button 2 of group 1
put the short name of this background && the short name of background 2
put the number of button \"In2\" && the number of button \"BgB\""
    ));
    assert_eq!(
        out,
        [
            "5 3 8",
            "4 1 6 2",
            "2 3 2",
            "A G In Deep In2 Z Bg BgB ",
            "BgB BgB Bg",
            "In2 BgB In2",
            "G Bg",
            "3 5",
        ]
    );
}

#[test]
fn the_current_card_is_this_card() {
    // OBJ-35, from scripts of the MetaCard IDE.
    let out = run("set the name of this card to \"One\"
put the short name of the current card
put the short name of current card of this stack && the short name of the current stack
put 5 into current
put current");
    assert_eq!(out, ["One", "One Untitled", "5"]);
}

#[test]
fn or_type_separates_the_types_of_a_file_dialog() {
    // DLG-4, from scripts of the MetaCard IDE.
    for more in [
        "",
        " or type \"All Files|*\"",
        " or type \"B|b\" or type \"C|c\"",
    ] {
        run(&format!(
            "on x\nanswer file \"Open\" with type \"Stacks|mc\"{more}\nput 1\nend x"
        ));
    }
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
fn an_object_s_name_works_as_a_reference() {
    // NAM-2: scripts keep names in variables.
    let out = run("set the name of this card to \"Main\"
create group \"G\"
create button \"OK of it\" in group \"G\"
put the long name of button 1 into tLong
put the name of button 1 into tName
set the label of tLong to \"Go\"
put the label of tName && tLong
create card \"Two\"
put the label of tLong && there is a button \"OK of it\"
put the short name of card 1 into tCard
put the number of card tCard
put \"button 1 of card 1\" into t
put the short name of t");
    assert_eq!(
        out,
        [
            "Go button \"OK of it\" of group \"G\" of card \"Main\" of stack \"Untitled\"",
            "Go false",
            "1",
            "OK of it",
        ]
    );
    assert!(
        run_err("put \"button \" & quote & \"X\" & quote into t\nput the label of t")
            .message
            .contains("Expected an object")
    );
}

#[test]
fn controls_and_cards_have_layers() {
    // OBJ-36, as observed in OpenXTalk.
    let out = run("create button \"A\"
create button \"B\"
create group \"G\"
create button \"In\" in group \"G\"
create button \"In2\" in group \"G\"
create button \"C\"
on move pWhat, pTo
set the layer of button pWhat to pTo
names
end move
on names
repeat with i = 1 to the number of controls
put the short name of control i & space after t
end repeat
put t
end names
move \"A\", 2
move \"A\", 3
move \"A\", 4
move \"A\", 99
move \"C\", 1
move \"C\", 0
move \"B\", \"top\"
move \"B\", \"bottom\"
move \"C\", 4
set the layer of group \"G\" to top
names
put the layer of button \"In\"
create card \"Two\"
create card \"Three\"
set the layer of card \"Three\" to 1
put the short name of card 1 && the layer of card \"Two\" && the short name of this card
set the layer of card \"Three\" to top
put the short name of card 3");
    assert_eq!(
        out,
        [
            "B A G In In2 C ",
            "B G In In2 A C ",
            "B A G In In2 C ",
            "B G In In2 C A ",
            "C B G In In2 A ",
            "C B G In In2 A ",
            "C G In In2 A B ",
            "B C G In In2 A ",
            "B C G In In2 A ",
            "B C A G In In2 ",
            "5",
            "Three 3 Three",
            "Three",
        ]
    );
    let e = run_err("create group \"G\"\ncreate button \"B\" in group \"G\"\nset the layer of button \"B\" to top");
    assert!(e.message.contains("inside a group"), "{}", e.message);
}

#[test]
fn cards_of_a_background() {
    // OBJ-36
    let out = run("create background \"A\"
create card \"Two\"
create card \"Three\"
remove background \"A\" from card 3
create background \"B\"
put the number of cards of background \"A\" && the number of cards of background \"B\"
put the short name of card 2 of background \"A\"
go first card of background \"A\"
go next card of background \"A\"
put the short name of this card
go background \"B\"
put the short name of this card");
    assert_eq!(out, ["2 1", "Two", "Two", "Three"]);
}

#[test]
fn a_long_id_says_where_the_object_is() {
    // NAM-1, as observed in OpenXTalk, for a background's controls too.
    let out = run("create group \"G\"
create field \"F\" in group \"G\"
put it
set the backgroundBehavior of group \"G\" to true
put the long id of field \"F\" into tRef
put tRef
put the long id of group \"G\" && the long id of this card && the long id of this stack
put \"one\" into field \"F\"
create card \"Two\"
put \"two\" into field \"F\"
put the text of tRef && the text of the long id of field \"F\"");
    let field = "field id 4 of group id 3 of card id 2 of stack \"Untitled\"";
    let rest = "group id 3 of card id 2 of stack \"Untitled\" card id 2 of stack \"Untitled\" stack \"Untitled\"";
    assert_eq!(out, [field, field, rest, "one two"]);
}

#[test]
fn long_ids_work_whatever_the_stack_is_called() {
    // NAM-1: a name of two words makes a reference of eleven.
    for name in [
        "A",
        "Two Words",
        "Of Three Words",
        "id 3",
        "a of b",
        "stack id 1",
    ] {
        let out = run(&format!(
            "set the name of this stack to \"{name}\"
create button \"B\"
put it into tButton
create group \"G\"
create button \"In\" in group \"G\"
put the short name of tButton && the short name of it
put the short name of the long id of this card is the short name of this card
put the short name of the long name of button \"In\""
        ));
        assert_eq!(out, ["B In", "true", "In"], "{name}");
    }
}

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
fn tokens_are_the_words_and_symbols_of_a_script() {
    // CHK-17, as observed in OpenXTalk.
    let out = run(r#"on tks t
repeat with i = 1 to the number of tokens of t
put "[" & token i of t & "]" after tOut
end repeat
put tOut
end tks
tks "someFunction(a+b)"
tks "put" && quote & "hi there" & quote && "&& x1 -- note"
tks "a.b a_b 3.5 a<=b x;y & z <> w"
tks "a/*c*/b {c} [1,2]"
tks "put" && quote & "open"
put "one two(three" into k
put "X" into token 3 of k
put k
put 5 into token
put token"#);
    assert_eq!(
        out,
        [
            "[someFunction][(][a][+][b][)]",
            "[put][hi there][&&][x1]",
            "[a.b][a_b][3.5][a][<=][b][x][y][&][z][<>][w]",
            "[a][b][{][c][}][[][1][,][2][]]",
            "[put]",
            "one twoXthree",
            "5",
        ]
    );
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
fn forms_the_metacard_ide_uses() {
    // Each as observed in OpenXTalk.
    let out = run("create button \"B\"
create group \"G\"
create button \"In\" in group \"G\"
put the number of layers && the number of layers in control 2
set the label btn 1 to \"one\"
set label btn 1 to the label of btn 1 & \"!\"
put the label of btn 1
put the \"MetaCard\"
create card \"Two\"
create card \"Three\"
put 652 into tCard
go to card tCard - 650 of stack \"Untitled\"
put the short name of this card
go card 4 - 1
put the short name of this card");
    assert_eq!(out, ["3 1", "one!", "MetaCard", "Two", "Three"]);
}

#[test]
fn marked_cards_are_a_kind_of_card() {
    // MRK-1, MRK-2
    let out = run("create card \"Two\"
create card \"Three\"
create card \"Four\"
put the number of marked cards
mark card \"Two\"
mark this card
unmark card 1
put the number of marked cards && the short name of first marked card && the short name of last marked card
go to first marked card
go next marked card
put the short name of this card
go card 3
go next marked card
put the short name of this card
go card 3
go previous marked card
put the short name of this card && the short name of marked card 2
unmark all cards
put the number of marked cards
mark all cards
put the number of marked cards && the marked of card 1");
    assert_eq!(
        out,
        ["0", "2 Two Four", "Four", "Four", "Two Four", "0", "4 true"]
    );
    let none = run_err("go next marked card");
    assert!(
        none.message.contains("There is no marked card"),
        "{}",
        none.message
    );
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
fn more_forms_from_old_stacks() {
    // Each compiles in OpenXTalk.
    let out = run("create button \"B\"
put short name of button 1 into x
put 7 into a[short name of btn 1]
put x && a[\"B\"] && \"<\" & short name of btn 1 & \">\"
put \"a-b\" into t
replace \"-\" with \"+\" on t
put t
set the loc of this wd to 100,100
put the loc of window 1
put 2 into k[1]
put line k[1] of \"x\" & return & \"y\" into z
put \"a,b\" into w
put the number words in \"a b c\" && item k[1] of w
set the wide of btn 1 to 30
set the width of btn 1 to wide of btn 1
put the width of btn 1");
    assert_eq!(out, ["B 7 <B>", "a+b", "100,100", "3 b", "30"]);
    // PRN-1: a script that prints compiles, and says so where it prints.
    let out = run("on f x
  if x then print this card from 1,2 to 3,4 else put \"ok\"
  if x then answer page setup
end f
f false
try
  f true
catch e
  put e
end try");
    assert_eq!(out, ["ok", "libreXTalk can't print yet"]);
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
    // MSR-1: estimated here; a host that draws text measures it.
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
            "68 56",
            "128 40",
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
fn every_object_with_a_rect_has_its_corners() {
    // OBJ-40, as observed in OpenXTalk.
    let out = run(r#"set the rect of this stack to "50,60,350,260"
create button "b"
set the rect of btn "b" to "10,20,111,61"
put the topLeft of btn "b" && the topRight of btn "b" && the bottomLeft of btn "b" && the bottomRight of btn "b"
set the topLeft of btn "b" to 50,60
put the rect of btn "b"
set the bottomRight of btn "b" to 200,200
put the rect of btn "b"
set the topRight of btn "b" to 101,0
put the rect of btn "b"
set the bottomLeft of btn "b" to 0,41
put the rect of btn "b"
set the topLeft of this stack to 0,10
put the rect of this stack && the bottomRight of this stack
put the rect of this card && the width of this card && the bottomRight of this card && the loc of this card
try
  set the width of this card to 10
catch e
  put e
end try"#);
    assert_eq!(
        out,
        [
            "10,20 111,20 10,61 111,61",
            "50,60,151,101",
            "99,159,200,200",
            "0,0,101,41",
            "0,0,101,41",
            "0,10,300,210 300,210",
            "0,0,300,200 300 300,200 150,100",
            "A card is as big as its stack: set the width of the stack instead",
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
