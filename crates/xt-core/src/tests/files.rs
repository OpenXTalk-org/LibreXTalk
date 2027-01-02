//! Tests of stack files, urls, dialogs, processes, sockets, and sound.

use super::*;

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
                Status::Paused | Status::AtBreakpoint => {}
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
    /// SND-11: the sound playing ends after this many sleeps, and the
    /// sleeps the engine asked for are counted.
    sound_ends_after: Option<u32>,
    slept: u32,
}

impl Disk {
    /// A folder is there when a file is in it.
    fn there(&self, path: &str, folder: bool) -> bool {
        let prefix = format!("{}/", path.trim_end_matches('/'));
        if folder {
            self.files.keys().any(|k| k.starts_with(&prefix))
        } else {
            self.files.contains_key(path)
        }
    }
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
    fn sleep(&mut self, _: std::time::Duration) {
        self.slept += 1;
        if self.sound_ends_after.is_some_and(|n| self.slept >= n) {
            self.playing = false;
        }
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
    // A preferences folder, and none for support (IDE-2).
    fn host_info(&mut self, key: &str) -> Option<String> {
        (key == "folder.preferences").then(|| "/home/me/.config".to_string())
    }
    // A folder is a file named for it with "/." after (only for this test
    // host, whose files are a map of paths).
    fn create_folder(&mut self, path: &str) -> Pending<Result<(), XtError>> {
        self.calls.push(format!("create folder {path}"));
        self.files.insert(format!("{path}/."), Vec::new());
        Pending::Ready(Ok(()))
    }
    fn path_exists(&mut self, path: &str, folder: bool) -> Pending<bool> {
        Pending::Ready(self.there(path, folder))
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
        if names.is_empty() && !self.there(path, true) {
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
            P::ListIds => return Err(XtError::new("no numbers here")),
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

fn disk6() -> Disk {
    Disk {
        ceiling: 6,
        ..Disk::default()
    }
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

// ----- pick (PCK-1, PCK-2) ---------------------------------------------------

/// Run `script` with scripted picks; what it put, and what the dialogs showed.
fn picked(script: &str, picks: Vec<(usize, Vec<usize>)>) -> (Vec<String>, Vec<String>) {
    let mut host = Capture {
        picks,
        ..Capture::default()
    };
    Interpreter::new().run_source(script, &mut host).unwrap();
    (host.out, host.prompts)
}

#[test]
fn pick_puts_the_chosen_line_numbers_in_it() {
    // PCK-1: the list is lines; the last button chooses; `it` is the line
    // number, or numbers by commas with `multiple`, in order, once each.
    let (out, prompts) = picked(
        "put \"Ace\" & return & \"King\" & return & \"Queen\" into cards\n\
         pick \"Which card?\" from cards\nput it\n\
         pick multiple \"Which cards?\" from cards with \"OK\" at 10,20\nput it",
        vec![(1, vec![2]), (0, vec![3, 1, 3])],
    );
    assert_eq!(out, vec!["2", "1,3"]);
    assert_eq!(
        prompts,
        vec![
            "Which card?|Ace/King/Queen|Cancel/OK|one",
            "Which cards?|Ace/King/Queen|OK|multiple|at 10,20"
        ]
    );
}

#[test]
fn pick_s_other_buttons_give_0_and_minus_1() {
    // PCK-2: with two buttons the first gives 0; with three the second
    // gives 0 and the first -1; a single choice keeps one line; numbers
    // past the list are dropped.
    let (out, _) = picked(
        "pick \"One\" from \"a\" & return & \"b\" with \"No\" or \"Yes\"\nput it\n\
         pick \"Two\" from \"a\" with \"Quit\" or \"Skip\" or \"Go\"\nput it\n\
         pick \"Three\" from \"a\" with \"Quit\" or \"Skip\" or \"Go\"\nput it\n\
         pick \"Four\" from \"a\" & return & \"b\"\nput it\n\
         pick \"Six\" from \"a\" with 1 or 2 or 3 or 4 or 5 or 6\nput it\n\
         pick \"Six\" from \"a\" with 1 or 2 or 3 or 4 or 5 or 6\nput it",
        vec![
            (0, vec![1]),
            (1, vec![1]),
            (0, vec![1]),
            (1, vec![2, 1, 9]),
            (0, vec![1]),
            (5, vec![1]),
        ],
    );
    // PCK-4: counting back from the button before the last.
    assert_eq!(out, vec!["0", "0", "-1", "1", "-4", "1"]);
}

#[test]
fn pick_without_a_person_chooses_nothing_and_a_pick_handler_still_runs() {
    // PCK-1: a headless host presses the last button with nothing chosen;
    // more than six buttons is an error (PCK-4); `pick` without `from` calls a
    // script's own handler.
    let (out, _) = picked("pick \"Any?\" from \"a\"\nput \"[\" & it & \"]\"", vec![]);
    assert_eq!(out, vec!["[]"]);
    let mut host = Capture::default();
    let err = Interpreter::new()
        .run_source(
            "pick \"x\" from \"a\" with 1 or 2 or 3 or 4 or 5 or 6 or 7",
            &mut host,
        )
        .unwrap_err();
    assert!(err.to_string().contains("at most six buttons"), "{err}");
    let (out, _) = picked(
        "on pick what\n  put \"mine: \" & what\nend pick\non tryIt\n  pick \"apples\"\nend tryIt\ntryIt",
        vec![],
    );
    assert_eq!(out, vec!["mine: apples"]);
}

#[test]
fn pick_can_wait_for_the_page() {
    let mut interp = Interpreter::new();
    let mut host = later_host();
    interp
        .load("pick multiple \"Which?\" from \"a\" & return & \"b\" & return\nput it")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    assert_eq!(host.prompts, vec!["Which?|a/b|Cancel/OK|multiple"]);
    interp.reply(HostReply::Picked(1, vec![2, 1])).unwrap();
    interp.run(&mut host).unwrap();
    assert_eq!(host.out, vec!["1,2"]);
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

// ----- shell access ----------------------------------------------------------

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

// ----- dialog forms of answer and ask (DLG-1 to DLG-3) -----------------------

#[test]
fn each_dialog_form_reaches_the_host() {
    let script = r#"
answer file "Open which?" of type "txt" or "md"
ask file "Save as:" with "notes.txt"
answer folder "Where?"
answer color with "red"
answer colour
answer effect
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
    // Its name, and the versions a save stamps (VER-7).
    let names: Vec<&str> = stack.props.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["name", "version"]);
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

    interp
        .run_source("put the number of stacks", &mut host)
        .expect("should run");
    assert_eq!(host.out.last().map(String::as_str), Some("1"));

    // OXT-18: a script with an error doesn't stop it opening; its text is
    // kept, and the result says why. Its handler that doesn't compile is
    // commented out (OXT-19).
    tree.children[0].background = None;
    tree.children[0].script = "on mouseUp\nput (\nend mouseUp".to_string();
    host.files.insert("bad".to_string(), tree);
    interp
        .run_source(
            "open stack \"bad\"\nput the result\nput the script of card 1 of stack \"bad\"",
            &mut host,
        )
        .expect("opens");
    let n = host.out.len();
    assert!(
        host.out[n - 2].contains("so it was commented out"),
        "{}",
        host.out[n - 2]
    );
    assert!(host.out[n - 1].contains("-- put ("));
}

#[test]
fn a_stack_file_without_a_name_takes_the_files() {
    // SFM-8: a HyperCard stack's name is its file name, which the file
    // doesn't hold. A ".stak" ending, added by archivers, is left out.
    let mut host = Capture::default();
    let nameless = |id| PartNode {
        kind: "stack".to_string(),
        id,
        children: vec![PartNode {
            kind: "card".to_string(),
            id: id + 1,
            ..PartNode::default()
        }],
        ..PartNode::default()
    };
    host.files
        .insert("old/Home Stack.STAK".to_string(), nameless(10));
    host.files
        .insert("old\\Addresses".to_string(), nameless(20));
    let mut interp = Interpreter::new();
    interp
        .run_source(
            "open stack \"old/Home Stack.STAK\"\nput the short name of this stack\nopen stack \"old\\Addresses\"\nput the short name of this stack",
            &mut host,
        )
        .expect("should run");
    assert_eq!(host.out, ["Home Stack", "Addresses"]);
}

#[test]
fn a_host_without_files_says_so() {
    // SFM-10: the reason is in the result, and the script goes on.
    struct NoFiles(Vec<String>);
    impl Host for NoFiles {
        fn message(&mut self, text: &str) {
            self.0.push(text.to_string());
        }
    }
    let mut host = NoFiles(Vec::new());
    Interpreter::new()
        .run_source("save this stack as \"x\"\nput the result", &mut host)
        .expect("should run");
    assert!(host.0[0].contains("can't save stacks"), "{:?}", host.0);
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

// ----- beep, lock screen, value(expr, object) (SND-1, SCR-1, DO-3) ------------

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

// ----- files and urls (URL-1 to URL-3) ----------------------------------------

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
fn a_byte_order_mark_names_a_text_files_encoding() {
    // UNI-2: open file with no encoding, and url "file:", read the text in
    // the encoding the mark names, without the mark; later reads go on in
    // it. Without a mark, UTF-8.
    let mut disk = Disk {
        ceiling: 6,
        ..Disk::default()
    };
    let utf16be: Vec<u8> = [0xFE, 0xFF, 0, b'A', 0, b'B', 0, b'C'].to_vec();
    let utf32le: Vec<u8> = [0xFF, 0xFE, 0, 0, b'A', 0, 0, 0, b'B', 0, 0, 0].to_vec();
    disk.files.insert("be.txt".to_string(), utf16be);
    disk.files.insert("le32.txt".to_string(), utf32le);
    disk.files.insert(
        "bom8.txt".to_string(),
        [0xEF, 0xBB, 0xBF, b'h', b'i'].to_vec(),
    );
    disk.files.insert("plain.txt".to_string(), b"hi".to_vec());
    run_disk(
        &mut disk,
        r#"
open file "be.txt" for read
read from file "be.txt" for 2 bytes
put it
read from file "be.txt" until eof
put it
close file "be.txt"
put url "file:le32.txt"
put the number of chars of url "file:bom8.txt"
open file "bom8.txt" for read
read from file "bom8.txt" until eof
put it
close file "bom8.txt"
put url "file:plain.txt"
put the number of bytes in url "binfile:be.txt"
"#,
    )
    .unwrap();
    assert_eq!(disk.out, vec!["A", "BC", "AB", "2", "hi", "hi", "8"]);
}

#[test]
fn an_svg_file_goes_into_an_image() {
    // DRW-2: the file's own bytes, so accented letters stay right.
    let mut disk = Disk {
        ceiling: 6,
        ..Disk::default()
    };
    run_disk(
        &mut disk,
        r#"
put "<svg xmlns='http://www.w3.org/2000/svg'><title>é</title></svg>" into tSVG
put tSVG into url "file:clock.svg"
put textDecode(drawingSvgCompileFile("clock.svg")) is tSVG
try
  put drawingSvgCompileFile("missing.svg")
catch tError
  put "missing.svg" is in tError
end try
"#,
    )
    .unwrap();
    assert_eq!(disk.out, vec!["true", "true"]);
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
fn dot_dot_does_not_leave_a_chosen_folder() {
    // S-2 (audit 2026-12-13), URL-7: the paths are compared with `..` worked out.
    let mut disk = Disk {
        ceiling: 5,
        ..Disk::default()
    };
    disk.files.insert("/tmp/t/secret.txt".into(), b"x".to_vec());
    disk.chosen = Some("/tmp/t/ok".into());
    for script in [
        "answer folder \"Where?\"\nput url (\"file:\" & it & \"/../secret.txt\")",
        "answer folder \"Where?\"\nput \"pwned\" into url (\"file:\" & it & \"/../../t/written.txt\")",
        "answer folder \"Where?\"\nput url (\"file:\" & it & \"\\..\\secret.txt\")",
    ] {
        let err = run_disk(&mut disk, script).unwrap_err();
        assert!(err.message.contains("level 6"), "{script}: {}", err.message);
    }
    // Inside the folder, `.` and `..` that stay in it are fine (the test's
    // disk keeps paths as written, so it is read back the same way).
    run_disk(
        &mut disk,
        "answer folder \"Where?\"\nput \"in\" into url (\"file:\" & it & \"/a/../b/./c.txt\")\nput url (\"file:\" & it & \"/a/../b/./c.txt\")",
    )
    .unwrap();
    assert_eq!(disk.out.last().map(String::as_str), Some("in"));
}

#[test]
fn saving_a_stack_to_a_new_file_and_opening_one_need_level_6() {
    // S-3 (audit 2026-12-13), URL-8: `save stack ... as` and `open stack` once
    // skipped the file check, so a restricted stack could overwrite others.
    let mut disk = Disk {
        ceiling: 5,
        ..Disk::default()
    };
    for script in [
        "create stack \"zz\"\nsave stack \"zz\" as \"/tmp/t/zz.xtstack.html\"",
        "open stack \"/tmp/t/other.xtstack.html\"",
    ] {
        let err = run_disk(&mut disk, script).unwrap_err();
        assert!(err.message.contains("level 6"), "{script}: {}", err.message);
    }
}

#[test]
fn url_needs_a_known_kind_and_a_variable_named_url_still_works() {
    let err = run_err("put url \"gopher://x\"");
    assert!(err.message.contains("isn't a url"), "{}", err.message);
    assert_eq!(run("put 5 into url\nput url + 1"), vec!["6"]);
}

// ----- players and browsers (PRT-11) ------------------------------------------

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
fn file_dialogs_take_filters_and_every_file() {
    // DLG-11: what the host is asked for.
    for (types, asked) in [
        ("with filter \"Text Files,*.txt\"", "txt"),
        ("with filter \"Pictures,*.png;*.gif\"", "png/gif"),
        ("with filter (\"Text Files\" & return & \"*.txt\")", "txt"),
        ("with filter \"All Files,*.*\"", ""),
        (
            "with type (\"Text|txt|TEXT\" & return & \"Notes|md|\")",
            "txt/md",
        ),
        ("with type \"Text|txt|TEXT\" or type \"All|*|*\"", ""),
        ("of type \"TEXT\" or \"csv\"", "TEXT/csv"),
        ("with type \"Text|txt|\" titled \"Notes\" as sheet", "txt"),
    ] {
        let mut host = Capture::default();
        Interpreter::new()
            .run_source(&format!("answer file \"Pick\" {types}"), &mut host)
            .unwrap();
        assert_eq!(host.dialogs, vec![format!("AnswerFile|Pick||{asked}")]);
    }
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

// ----- files, processes, and standard streams (STR-1 to STR-6) ---------------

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
fn the_folder_is_the_default_folder_and_dot_dot_gives_the_parent() {
    // FLD-4: `the folder` and `the directory` are OXT's synonyms; a path
    // with `..` is stored worked out.
    let mut disk = Disk {
        ceiling: 6,
        folder: "/home/ada".into(),
        ..Disk::default()
    };
    disk.files
        .insert("/home/ada/notes/n.txt".into(), b"x".to_vec());
    run_disk(
        &mut disk,
        "set the folder to \"notes\"\nput the folder\nset the directory to \"..\"\nput the defaultFolder\nput 1 into folder\nput folder",
    )
    .unwrap();
    assert_eq!(disk.out, vec!["/home/ada/notes", "/home/ada", "1"]);
}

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
    // FLD-3: eleven comma-separated items, the name URL-encoded. The last
    // is empty, so the line's trailing comma ends the tenth and the count
    // is 10, as in OpenXTalk (CHK-18).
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
            "10"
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
fn snd_11_a_loop_waiting_for_the_sound_sees_it_end() {
    // SND-11: Monty Python Sounds 1's keyboard waits for each note with
    // `repeat while the sound is not "done"`. Asking while a sound plays
    // gives the host a moment each time, so the page can hear it end;
    // here it ends after three, and the loop stops.
    let mut disk = disk6();
    disk.sound_ends_after = Some(3);
    run_disk(
        &mut disk,
        r#"
play "harpsichord" tempo 30 "c4"
put 0 into n
repeat while the sound is not "done"
  add 1 to n
end repeat
put n && the sound
"#,
    )
    .unwrap();
    assert_eq!(disk.out, ["3 done"]);
    assert_eq!(disk.slept, 3);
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

// ----- controls asked of a stack (OBJ-25) ------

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

#[test]
fn stop_playing_takes_a_clip_by_any_name_and_short_words() {
    // SND-7: `vc` and `ac` are OXT's short names (observed 2026-12-23),
    // and the clip's name may be a variable, as generalmusic writes it.
    let mut disk = disk6();
    run_disk(
        &mut disk,
        r#"create audioClip "chime"
set the text of audioClip "chime" to numToByte(1) & numToByte(2)
put "chime" into tName
play ac tName
put the sound
stop playing vc tName
put the sound
play audioClip "chime"
stop playing audioClip tName
put the sound"#,
    )
    .unwrap();
    assert_eq!(disk.out, vec!["chime", "done", "done"]);
}

#[test]
fn the_movie_is_the_video_clip_playing_or_done() {
    // PLY-12: MetaCard and LiveCode's `the movie`; a sound isn't a movie.
    let mut disk = Disk {
        ceiling: 6,
        ..Disk::default()
    };
    run_disk(
        &mut disk,
        r#"put the movie
create videoClip "intro"
set the text of videoClip "intro" to numToByte(1) & numToByte(2)
play videoClip "intro"
put the movie && the movies
create audioClip "chime"
set the text of audioClip "chime" to numToByte(1)
play audioClip "chime"
put the movie
play videoClip "intro"
stop playing
put the movie"#,
    )
    .unwrap();
    assert_eq!(disk.out, vec!["done", "intro intro", "done", "done"]);
}

// ----- styled text (STY-1 to STY-5) ------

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
    // PRN-1: a script that prints compiles, and says so where it can't.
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
    assert_eq!(
        out,
        ["ok", "This program doesn't draw stacks, so it can't print"]
    );
}

#[test]
fn the_ide_has_a_folder_of_its_own() {
    // IDE-2: xtFolder is the system's folder of a kind with libreXTalk in
    // it, made only the first time; empty when there is no such folder.
    let mut interp = Interpreter::new();
    let mut host = disk6();
    interp
        .run_source(
            "put xtFolder(\"preferences\")
put xtFolder(\"preferences\")
put xtFolder(\"support\") is empty
put \"hi\" into url (\"file:\" & xtFolder(\"preferences\") & \"/Note.txt\")
put url (\"file:/home/me/.config/libreXTalk/Note.txt\")",
            &mut host,
        )
        .unwrap();
    assert_eq!(
        host.out,
        [
            "/home/me/.config/libreXTalk",
            "/home/me/.config/libreXTalk",
            "true",
            "hi"
        ]
    );
    let made: Vec<_> = host
        .calls
        .iter()
        .filter(|c| c.starts_with("create folder"))
        .collect();
    assert_eq!(made, ["create folder /home/me/.config/libreXTalk"]);
}

#[test]
fn a_stack_says_whether_it_has_changes_not_saved() {
    // IDE-4: `the xtChanged` of a stack is true after a change in it or a
    // substack, and false once it is saved, opened, or just made; moving
    // its window and going to another card aren't changes. It can't be set.
    let host = run_choosing(
        r#"
create stack "Work"
put the xtChanged of stack "Work"
create card
put the xtChanged of stack "Work"
save stack "Work" as "work.xtstack.html"
put the xtChanged of stack "Work"
set the rect of stack "Work" to 100,100,500,400
go card 2 of stack "Work"
put the xtChanged of stack "Work"
create stack "Part"
set the mainStack of stack "Part" to "Work"
put the xtChanged of stack "Work"
save stack "Work"
set the script of stack "Part" to "on mouseUp" & return & "end mouseUp"
put the xtChanged of stack "Work" && the xtChanged of stack "Part"
try
  set the xtChanged of stack "Work" to false
catch tError
  put tError
end try
"#,
        vec![],
    );
    assert_eq!(
        host.out,
        [
            "false",
            "true",
            "false",
            "false",
            "true",
            "true true",
            "The xtchanged of an object can't be changed"
        ]
    );
    // Opened again, it has nothing to lose.
    let host = run_twice(
        BUILD_DEMO,
        "open stack \"demo.xtstack.html\"\nput the xtChanged of this stack\nset the label of this stack to \"Changed\"\nput the xtChanged of this stack",
    );
    assert_eq!(host.out[host.out.len() - 2..], ["false", "true"]);
}

/// SHL-1: a host that runs shell commands itself, answering later, as the
/// native app does for the engine in its web view.
mod host_runs_shell {
    use super::*;
    use crate::{HostReply, Status};

    #[derive(Default)]
    struct AppShell {
        out: Vec<String>,
        asked: Vec<String>,
        allowed: bool,
    }

    impl Host for AppShell {
        fn message(&mut self, text: &str) {
            self.out.push(text.to_string());
        }
        fn allow_shell(&mut self, _: &str, _: &str) -> bool {
            self.allowed
        }
        fn run_shell(
            &mut self,
            _: &str,
            command: &str,
        ) -> Option<Pending<Result<String, XtError>>> {
            self.asked.push(command.to_string());
            Some(Pending::Later)
        }
    }

    fn start(script: &str, allowed: bool) -> (Interpreter, AppShell, Status) {
        let mut interp = Interpreter::new();
        let mut host = AppShell {
            allowed,
            ..Default::default()
        };
        interp.load(script).unwrap();
        let status = interp.run(&mut host).unwrap();
        (interp, host, status)
    }

    #[test]
    fn the_host_runs_the_command_and_the_script_waits_for_it() {
        let (mut interp, mut host, status) = start(
            "put shell(\"ls -l\") into t\nput t & \"|\" & the result",
            true,
        );
        assert!(matches!(status, Status::Waiting));
        assert_eq!(host.asked, ["ls -l"]);
        interp
            .reply(HostReply::Script(Ok("3\nsome output\n".into())))
            .unwrap();
        assert!(matches!(interp.run(&mut host).unwrap(), Status::Finished));
        assert_eq!(host.out, ["some output\n|3"]);
    }

    #[test]
    fn a_failure_goes_in_the_result() {
        let (mut interp, mut host, _) = start(
            "put shell(\"x\") into t\nput \"[\" & t & \"]\" & the result",
            true,
        );
        interp
            .reply(HostReply::Script(Err(XtError::new(
                "Shell commands aren't allowed",
            ))))
            .unwrap();
        interp.run(&mut host).unwrap();
        assert_eq!(host.out, ["[]Shell commands aren't allowed"]);
    }

    #[test]
    fn do_as_shell_puts_the_output_in_it() {
        // SHL-3: the host runs it, the output goes in `it`.
        let (mut interp, mut host, status) =
            start("do \"pwd\" as bash\nput it & \"|\" & the result", true);
        assert!(matches!(status, Status::Waiting));
        assert_eq!(host.asked, ["pwd"]);
        interp
            .reply(HostReply::Script(Ok("0\n/home\n".into())))
            .unwrap();
        assert!(matches!(interp.run(&mut host).unwrap(), Status::Finished));
        assert_eq!(host.out, ["/home\n|0"]);
    }

    #[test]
    fn nothing_is_asked_while_the_host_refuses() {
        let mut interp = Interpreter::new();
        let mut host = AppShell::default();
        interp.load("put shell(\"ls\")").unwrap();
        let err = interp.run(&mut host).unwrap_err();
        assert!(
            err.message.contains("does not allow shell"),
            "{}",
            err.message
        );
        assert!(host.asked.is_empty());
    }
}

#[test]
fn a_stack_named_by_its_path_is_read_from_the_file() {
    // SFM-9: as in MetaCard and LiveCode, `stack "<path>"` reads a stack
    // file that isn't in memory, and then finds that stack by the path;
    // `there is a stack` is true only for a stack file.
    let mut host = Capture::default();
    let prefs = PartNode {
        kind: "stack".to_string(),
        id: 1,
        props: vec![("name".to_string(), Value::from("Prefs"))],
        children: vec![PartNode {
            kind: "card".to_string(),
            id: 2,
            ..PartNode::default()
        }],
        ..PartNode::default()
    };
    host.files.insert("/prefs/Prefs.rev".to_string(), prefs);
    host.disk
        .insert("/prefs/notes.txt".to_string(), "hello".to_string());
    Interpreter::new()
        .run_source(
            r#"
put there is a stack "/prefs/nothing.rev"
put there is a stack "/prefs/notes.txt"
set the uColor of stack "/prefs/Prefs.rev" to "red"
put the short name of stack "/prefs/Prefs.rev"
put the uColor of stack "Prefs"
put there is a stack "/prefs/Prefs.rev"
put the number of lines of the openStacks
"#,
            &mut host,
        )
        .expect("should run");
    assert_eq!(host.out, ["false", "false", "Prefs", "red", "true", "1"]);
}

#[test]
fn delete_file_removes_it_and_a_failure_goes_to_the_result() {
    // URL-9: `delete file` and `delete folder`, as in MetaCard; a file
    // that can't be deleted leaves the reason in the result.
    let mut host = Capture::default();
    host.disk.insert("/tmp/a.txt".to_string(), "hi".to_string());
    Interpreter::new()
        .run_source(
            r#"
put there is a file "/tmp/a.txt"
delete file "/tmp/a.txt"
put there is a file "/tmp/a.txt" & "|" & the result
delete file "/tmp/a.txt"
put the result"#,
            &mut host,
        )
        .expect("script should run");
    // URL-10: the result is in OpenXTalk's words.
    assert_eq!(host.out, vec!["true", "false|", "can't delete that file"]);
}

#[test]
fn a_file_url_that_cant_be_read_is_empty_and_says_so_in_the_result() {
    // URL-10, as OXT-Beyond 9.7.1 does (observed 2026-12-18): no error, an
    // empty value, "can't open file" in the result; success clears it.
    let mut host = Capture::default();
    host.disk.insert("/tmp/b.txt".to_string(), "hi".to_string());
    Interpreter::new()
        .run_source(
            r#"
put "x" into tX
put url "file:/no/such.txt" into tX
put "[" & tX & "] " & the result
put url "binfile:/no/such.txt" into tX
put "[" & tX & "] " & the result
put url "file:/tmp/b.txt" into tX
put "[" & tX & "] [" & the result & "]""#,
            &mut host,
        )
        .expect("script should run");
    assert_eq!(
        host.out,
        vec!["[] can't open file", "[] can't open file", "[hi] []"]
    ); // URL-11: why goes to the host as a warning, in the host's words.
    assert!(
        host.warnings
            .iter()
            .any(|w| w.ends_with("No file /no/such.txt")),
        "{:?}",
        host.warnings
    );
}

#[test]
fn oxtide_is_the_icon_family_from_the_start() {
    // SVI-5: its file is read when icons are first asked for, and a family
    // added before that goes after it. Its Star is a new svgIcon's.
    let icons = include_str!("../../../../web/icons/OpenXtalkSVGIcons.tsv");
    let mut host = Capture::default();
    host.disk
        .insert("icons/OpenXtalkSVGIcons.tsv".to_string(), icons.to_string());
    Interpreter::new()
        .run_source(
            r#"create svgIcon "New"
put "M1 1" into tIcons["dot"]
addIconFamily "Dots", tIcons
put iconFamilies() & "|" & getCurrentIconFamily()
put iconSVGPathFromName("OXTide/Star") is the iconPath of svgIcon "New"
put char 1 to 5 of iconSVGPathFromName("Brush") && char 1 to 5 of iconSVGPathFromName("Brush2")
set the iconPresetName of svgIcon "New" to "dot"
put the iconPath of svgIcon "New""#,
            &mut host,
        )
        .expect("script should run");
    assert_eq!(
        host.out,
        ["OXTide\nDots|OXTide", "true", "M135. M7 14", "M1 1"]
    );
}

#[test]
fn svg_icon_families_load_from_tab_separated_files() {
    // SVI-1 to SVI-4: the API of OXT's SVG icon library, as OXT-Beyond
    // answers it (observed 2026-12-17), and libSVGIcons' "name<tab>path"
    // files. Families keep the order they were added; a bare name is
    // looked for in the current family, then the others; an unknown
    // family is an error.
    let mut host = Capture::default();
    host.disk.insert(
        "/icons/set.tsv".to_string(),
        "# A note\nName\tSVGPath\nup\tM0 0L10 10\ndown\tM10 10L0 0\nbroken line\n".to_string(),
    );
    Interpreter::new()
        .run_source(
            r#"
loadIconSetFromTSVFile "Arrows", "/icons/set.tsv"
put the result
put "M1 1" into tIcons["dot"]["svg"]
put "f100" into tIcons["dot"]["codepoint"]
addIconFamily "Dots", tIcons
put iconFamilies() & "|" & getCurrentIconFamily() & "|" & iconNames()
put iconSVGPathFromName("Dots/dot") & "|" & iconSVGPathFromName("dot") & "|" & iconCodepointFromName("dot") & "|" & iconCodepointFromName("up") & "|" & iconSVGPathFromName("nothing")
create svgIcon "G"
set the iconPresetName of svgIcon "G" to "Arrows/down"
put the iconPath of svgIcon "G"
try
  get setCurrentIconFamily("Nope")
catch tError
  put tError
end try
put setCurrentIconFamily("Dots") & getCurrentIconFamily()"#,
            &mut host,
        )
        .expect("script should run");
    assert_eq!(
        host.out,
        vec![
            "1 lines weren't icons",
            "Arrows\nDots|Arrows|down\nup",
            "M1 1|M1 1|f100|0|",
            "M10 10L0 0",
            "No icon family \"Nope\" is loaded",
            "Dots"
        ]
    );
}

#[test]
fn the_librarys_own_file_reads_warn_of_nothing() {
    // URL-11: the IDE reads a person's snippets, which may not be there
    // yet; that is no news. A script's own read of a missing file warns.
    let mut host = Capture::default();
    let mut interp = Interpreter::new();
    interp
        .run_source("xtReadSnippets", &mut host)
        .expect("script should run");
    assert_eq!(host.warnings, Vec::<String>::new());
    interp
        .run_source("put url \"file:/no/such.txt\" into t", &mut host)
        .expect("script should run");
    assert_eq!(host.warnings.len(), 1, "{:?}", host.warnings);
}

#[test]
fn there_is_a_file_can_wait_for_the_page() {
    // VFS-1: a page answers file questions later; the script waits for it.
    let mut interp = Interpreter::new();
    let mut host = Capture {
        answer_later: true,
        ..Capture::default()
    };
    interp
        .load("put there is a file \"/a.txt\" && there is not a file \"/a.txt\"")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    interp.reply(HostReply::Script(Ok("true".into()))).unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    interp.reply(HostReply::Script(Ok("false".into()))).unwrap();
    interp.run(&mut host).unwrap();
    assert_eq!(host.out, vec!["true true"]);
}

#[test]
fn special_folder_path_resources_is_the_stacks_folder() {
    // VFS-3, as OXT-Beyond 9.7.1 gives it (observed 2026-12-18): the
    // stack's own folder, no slash at the end; an unknown name is empty
    // with "folder not found" in the result.
    let out = run(
        "put \"[\" & specialFolderPath(\"nosuch\") & \"] \" & the result
create stack \"S\"
set the filename of stack \"S\" to \"/tmp/a b/S.xtstack.html\"
set the defaultStack to \"S\"
put specialFolderPath(\"Resources\") & \"|\" & the result",
    );
    assert_eq!(out, vec!["[] folder not found", "/tmp/a b|"]);
}

// ----- packages (PKG-5 to PKG-17) ----------------------------------------

/// A disk holding these files, by path and text.
fn package_disk(files: &[(&str, &str)]) -> Disk {
    let mut disk = disk6();
    for (path, text) in files {
        disk.files
            .insert(path.to_string(), text.as_bytes().to_vec());
    }
    disk
}

/// A script-only library's text, as OpenXTalk saves one.
const GREET_LIB: &str = "-- a comment before the header
script \"org.example.greet\"
on extensionInitialize
  put \"init\" && the short name of me
end extensionInitialize
on extensionFinalize
  put \"final\"
end extensionFinalize
on libraryStack
  put \"libraryStack\"
end libraryStack
on releaseStack
  put \"releaseStack\"
end releaseStack
function greet pWho
  return \"hello\" && pWho
end greet
function myFolder
  set the itemDelimiter to slash
  return item 1 to -2 of the effective filename of me
end myFolder
";

#[test]
fn a_script_only_library_loads_and_unloads() {
    // PKG-5, PKG-6: in the message path, libraryStack then
    // extensionInitialize; extensionFinalize then releaseStack; OXT's
    // result strings (PKG-16); the stack knows its file.
    let mut disk = package_disk(&[("/lib/greet.livecodescript", GREET_LIB)]);
    run_disk(
        &mut disk,
        "load extension from file \"/lib/greet.livecodescript\"
put \"1:\" && the result
put greet(\"you\") && myFolder()
put the loadedPackages
put \"org.example.greet\" is among the lines of the loadedExtensions
put packageInfo(\"org.example.greet\") into tI
put tI[\"format\"]
load extension from file \"/lib/greet.livecodescript\"
put \"2:\" && the result
unload extension \"org.example.greet\"
put \"3:\" && the result && (the loadedPackages is empty)
unload extension \"org.example.greet\"
put \"4:\" && the result
put packageInfo(\"org.example.greet\") is empty",
    )
    .unwrap();
    assert_eq!(
        disk.out,
        vec![
            "libraryStack",
            "init org.example.greet",
            "1: ",
            "hello you /lib",
            "org.example.greet",
            "true",
            "script",
            "2: module already loaded",
            "final",
            "releaseStack",
            "3:  true",
            "4: module not loaded",
            "true",
        ]
    );
}

#[test]
fn a_library_loads_from_data_and_package_is_a_synonym() {
    // PKG-16: `from data`; `load package` and `unload package` are ours;
    // `loadedExtensions()` and `loadedPackages()` are the function forms;
    // an unquoted id unloads, as OXT's Dictionary writes it.
    let out = run("load package from data (\"script\" && quote & \"com.ex.two\" & quote & return & \"function two\" & return & \"return 2\" & return & \"end two\")
put two() && the result
put loadedPackages() & \"|\" & (\"com.ex.two\" is among the lines of loadedExtensions())
unload package com.ex.two
put the result is empty and the loadedPackages is empty");
    assert_eq!(out, vec!["2 ", "com.ex.two|true", "true"]);
}

#[test]
fn set_up_messages_go_only_to_the_library_that_handles_them() {
    // PKG-6: a library without extensionInitialize doesn't set off another
    // loaded library's along the message path.
    let out = run("load extension from data (\"script\" && quote & \"com.ex.a\" & quote & return & \"on extensionInitialize\" & return & \"put \" & quote & \"a init\" & quote & return & \"end extensionInitialize\" & return & \"on extensionFinalize\" & return & \"put \" & quote & \"a final\" & quote & return & \"end extensionFinalize\")
load extension from data (\"script\" && quote & \"com.ex.b\" & quote & return & \"function bee\" & return & \"return 1\" & return & \"end bee\")
unload extension \"com.ex.b\"
put \"b gone\"
unload extension \"com.ex.a\"");
    assert_eq!(out, vec!["a init", "b gone", "a final"]);
}

#[test]
fn a_library_that_does_not_compile_leaves_nothing() {
    // PKG-6: errors unload cleanly; a file without the header is refused.
    let mut disk = package_disk(&[
        (
            "/lib/bad.livecodescript",
            "script \"bad\"\non x\n  put (\nend x\n",
        ),
        ("/lib/plain.txt", "on x\nend x\n"),
    ]);
    run_disk(
        &mut disk,
        "load extension from file \"/lib/bad.livecodescript\"
put the result contains \"doesn't compile\" and the result contains \"script line 3\"
put there is a stack \"bad\"
load extension from file \"/lib/plain.txt\"
put the result
load extension from file \"/lib/none\"
put the result",
    )
    .unwrap();
    assert_eq!(
        disk.out,
        vec![
            "true",
            "false",
            "not a script-only library: it should start with script \"name\"",
            "no such file or folder: /lib/none",
        ]
    );
}

#[test]
fn a_package_folder_with_package_md_loads_after_what_it_requires() {
    // PKG-3, PKG-4 (the folder form), PKG-10: requires, and "module in
    // use" while another needs it.
    let mut disk = package_disk(&[
        ("/lib/greet.livecodescript", GREET_LIB),
        (
            "/pk/org.example.tunes/package.md",
            "---\nid: org.example.tunes\nname: Tunes\nversion: 1.2.0\nkind: library\nauthor: A. Tester\nlicense: MIT\nentry: tunes.xt\nrequires: org.example.greet >= 1.0\n---\n\nPlays *tunes*.\n",
        ),
        (
            "/pk/org.example.tunes/tunes.xt",
            "script \"tunes\"\nfunction tune\n  return greet(\"tune\")\nend tune\n",
        ),
    ]);
    run_disk(
        &mut disk,
        "load package from file \"/pk/org.example.tunes/\"
put the result
load extension from file \"/lib/greet.livecodescript\"
load package from file \"/pk/org.example.tunes\"
put \"1:\" && the result && tune()
put packageInfo(\"org.example.tunes\") into tI
put tI[\"title\"], tI[\"version\"], tI[\"license\"], tI[\"requires\"], tI[\"description\"], tI[\"resources\"]
unload extension \"org.example.greet\"
put \"2:\" && the result
unload package \"org.example.tunes\"
unload extension \"org.example.greet\"
put \"3:\" && the result && (the loadedPackages is empty)",
    )
    .unwrap();
    assert_eq!(
        disk.out,
        vec![
            "requires org.example.greet, which isn't loaded",
            "libraryStack",
            "init org.example.greet",
            // libraryStack and releaseStack travel the message path
            // (LIB-7), so greet's own handlers hear tunes' too.
            "libraryStack",
            "1:  hello tune",
            "Tunes,1.2.0,MIT,org.example.greet,Plays *tunes*.,/pk/org.example.tunes/resources",
            "2: module in use",
            "releaseStack",
            "final",
            "releaseStack",
            "3:  true",
        ]
    );
}

/// An extension folder as OpenXTalk installs one, written for this test
/// in the form of the maintainer's own (PKG-17).
fn dial_folder() -> Disk {
    package_disk(&[
        (
            "/ext/org.example.dial/manifest.xml",
            "<package version=\"0.0\">
  <name>org.example.dial</name>
  <title>Dial &amp; Knob</title>
  <author>A. Tester</author>
  <version>0.2</version>
  <license>MIT</license>
  <type>widget</type>
  <requires name=\"com.livecode.canvas\"/>
  <metadata key=\"preferredSize\">100,100</metadata>
  <property name=\"turnAmount\" get=\"number\" set=\"number\"/>
  <metadata key=\"turnAmount.editor\">com.livecode.pi.number</metadata>
  <metadata key=\"turnAmount.label\">Turn amount</metadata>
  <metadata key=\"turnAmount.default\">15</metadata>
  <metadata key=\"turnAmount.max\">90</metadata>
  <property name=\"borderWidth\" get=\"number\" set=\"number\"/>
  <metadata key=\"borderWidth.default\">2</metadata>
  <handler name=\"spin\" parameters=\"in number\" return=\"nothing\"/>
</package>
",
        ),
        (
            "/ext/org.example.dial/api.lcdoc",
            "Library: org.example.dial

Type: widget

Summary: A dial.

Name: dialTurned

Type: message

Syntax: dialTurned pAmount

Example:
on dialTurned pAmount
  put pAmount
end dialTurned

Description:
Sent when it turns.
Note: one line more.

Name: turnAmount

Type: property
",
        ),
        (
            "/ext/org.example.dial/module.2.lcm",
            "LC\u{2}\u{0}org.example.dial",
        ),
        ("/ext/org.example.dial/support/icon.png", "png"),
    ])
}

#[test]
fn an_extension_folder_gives_its_record_and_docs() {
    // PKG-17: manifest.xml and api.lcdoc read; the .lcm never run.
    let mut disk = dial_folder();
    run_disk(
        &mut disk,
        "load extension from file \"/ext/org.example.dial\"
put the result
put packageInfo(\"org.example.dial\") into tI
put tI[\"title\"], tI[\"kind\"], tI[\"version\"], tI[\"author\"], tI[\"requires\"], tI[\"format\"]
put tI[\"properties\"][\"turnAmount\"][\"label\"], tI[\"properties\"][\"turnAmount\"][\"get\"], tI[\"properties\"][\"turnAmount\"][\"max\"]
put tI[\"handlers\"], tI[\"module\"], tI[\"icon\"], tI[\"widget\"]
put tI[\"docs\"][\"library\"][\"summary\"]
put tI[\"docs\"][\"entries\"][1][\"name\"] & \"|\" & tI[\"docs\"][\"entries\"][1][\"syntax\"] & \"|\" & tI[\"docs\"][\"entries\"][2][\"type\"]
put tI[\"docs\"][\"entries\"][1][\"description\"]
put line 2 of tI[\"docs\"][\"entries\"][1][\"example\"]",
    )
    .unwrap();
    assert_eq!(
        disk.out,
        vec![
            "compiled LiveCode Builder code isn't run",
            "Dial & Knob,widget,0.2,A. Tester,com.livecode.canvas,extension folder",
            "Turn amount,number,90",
            "spin(in number),module.2.lcm,/ext/org.example.dial/support/icon.png,drawn as a gray box",
            "A dial.",
            "dialTurned|dialTurned pAmount|property",
            "Sent when it turns.\nNote: one line more.",
            "  put pAmount",
        ]
    );
}

#[test]
fn a_widget_without_a_stand_in_is_a_gray_box_with_its_properties() {
    // PKG-17: a part kind of its own, with the manifest's defaults (one
    // every part already has keeps its own); unloading takes it away.
    let mut disk = dial_folder();
    run_disk(
        &mut disk,
        "load extension from file \"/ext/org.example.dial\"
create widget \"d\" as \"org.example.dial\"
put the turnAmount of widget \"d\", the widgetKind of widget \"d\"
set the turnAmount of widget \"d\" to 40
put the turnAmount of widget \"d\"
unload extension \"org.example.dial\"
put \"org.example.dial\" is among the lines of the loadedExtensions",
    )
    .unwrap();
    assert_eq!(disk.out, vec!["15,org.example.dial", "40", "false"]);
}

#[test]
fn a_widget_with_a_stand_in_is_drawn_by_it() {
    // PKG-17: the browser widget's id has a stand-in in parts.xt.
    let mut disk = package_disk(&[(
        "/ext/browser/manifest.xml",
        "<package version=\"0.0\">\n  <name>com.livecode.widget.browser</name>\n  <type>widget</type>\n</package>\n",
    )]);
    run_disk(
        &mut disk,
        "load extension from file \"/ext/browser\"
put the result is empty
put packageInfo(\"com.livecode.widget.browser\") into tI
put tI[\"widget\"]",
    )
    .unwrap();
    assert_eq!(disk.out, vec!["true", "drawn by the engine's own stand-in"]);
}

#[test]
fn an_extension_folder_with_a_script_library_runs_it() {
    // PKG-17: generalmusic's form, a manifest.xml beside a script-only
    // library (a byte order mark before its header); no .lcm, so no note.
    let mut disk = package_disk(&[
        (
            "/ext/org.example.music/manifest.xml",
            "<package version=\"0.0\">\n  <name>org.example.music</name>\n  <title>Music</title>\n  <type>library</type>\n  <license>community</license>\n</package>\n",
        ),
        (
            "/ext/org.example.music/music.livecodescript",
            "\u{feff}script \"org.example.music\"\nfunction middleC\n  return 60\nend middleC\n",
        ),
    ]);
    run_disk(
        &mut disk,
        "load extension from file \"/ext/org.example.music\"
put \"[\" & the result & \"]\" && middleC()
put packageInfo(\"org.example.music\") into tI
put tI[\"license\"] & \"|\" & tI[\"notes\"]",
    )
    .unwrap();
    assert_eq!(disk.out, vec!["[] 60", "community|"]);
}

#[test]
fn compiled_and_zipped_packages_are_refused_plainly() {
    // PKG-16: a .lcm is never run. PKG-18: an engine without the
    // compression module (as this bare one is) can't read a zipped one; the
    // zip tests are in crates/xt-compress/tests/packages.rs.
    let out = run("load extension from file \"/x/module.lcm\"
put the result
load extension from file \"/x/org.example.lce\"
put the result
load package from file \"/x/org.example.xtpkg\"
put the result");
    assert_eq!(
        out,
        vec![
            "module format not supported",
            "zipped packages need the compression module, which this program leaves out",
            "zipped packages need the compression module, which this program leaves out",
        ]
    );
}

#[test]
fn load_and_unload_are_still_handler_names() {
    // PKG-16: only `load extension|package from` is the statement.
    let out = run("on load p
  put \"load\" && p
end load
on unload
  put \"unload\"
end unload
load 3
unload");
    assert_eq!(out, vec!["load 3", "unload"]);
}

#[test]
fn the_effective_filename_is_the_main_stacks() {
    // PKG-5: a substack and a control have the main stack's file.
    let out = run("create stack \"M\"
set the filename of stack \"M\" to \"/a/M.xtstack.html\"
create button \"B\"
put the effective filename of button \"B\"
put the effective filename of stack \"M\"");
    assert_eq!(out, vec!["/a/M.xtstack.html", "/a/M.xtstack.html"]);
}

#[test]
fn dlg_10_answer_program_gives_a_programs_path() {
    // DLG-10 (maintainer, 2026-12-24): the host's picker of programs; the
    // choice goes in `it`, as `answer file`'s does. HyperCard 2 used the
    // same words for a program to send Apple events to.
    let script = r#"
answer program "Choose the Finder on the remote machine:"
put it
answer program
put the result
put 3 into program
put program + 1
"#;
    let host = run_choosing(
        script,
        vec![Some("/Applications/TextEdit.app".to_string()), None],
    );
    assert_eq!(
        host.dialogs,
        vec![
            "AnswerProgram|Choose the Finder on the remote machine:||",
            "AnswerProgram|||"
        ]
    );
    assert_eq!(host.out, vec!["/Applications/TextEdit.app", "Cancel", "4"]);
}

#[test]
fn ver_7_a_saved_stack_gets_its_versions() {
    // VER-7 (maintainer, 2026-12-24): made here, then saved: this version
    // four times, and when, in `the seconds`.
    let script = r#"
create stack "Stamped"
put the version of this stack
save this stack as "stamped.xtstack.html"
put the long version into v
put the version of this stack into s
put item 1 to 4 of s is (v & "," & v & "," & v & "," & v)
put abs(item 5 of s - the seconds) < 5
set the version of this stack to "01258000,02108000,02108000,02308000,"
save this stack
put item 1 to 2 of the version of this stack is ("01258000," & v)
"#;
    assert_eq!(run(script), ["", "true", "true", "true"]);
}

/// WID-4, OXT-20: saved in OpenXTalk's format, a stand-in is the widget it
/// stands in for, with what its OnSave returns as the widget's state; the
/// script goes on after the save, and its custom properties are apart.
#[test]
fn wid_4_stand_ins_save_as_their_widgets() {
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(
            "create piano \"P\"\nset the lowOctave of piano 1 to 3\nset the cMine of piano 1 to 7\ncreate widget \"G\" as \"com.livecode.widget.gradientrampeditor\"\ncreate button \"B\"\nsave this stack as \"a.oxtstack\"\nput the result & \"|after\"",
            &mut host,
        )
        .expect("script should run");
    assert_eq!(host.out, ["|after"]);
    let card = &host.files["a.oxtstack"].children[0];
    let piano = &card.children[0];
    assert_eq!((piano.kind.as_str(), piano.part.as_deref()), ("part", None));
    let prop = |node: &PartNode, name: &str| {
        node.props
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
    };
    assert_eq!(
        prop(piano, "widgetkind")
            .map(|v| v.text().to_string())
            .as_deref(),
        Some("org.openxtalk.widget.pianowidget")
    );
    let state = prop(piano, "widgetstate").expect("a state");
    let state = state.as_array().expect("an array");
    assert_eq!(
        state
            .get("lowOctave")
            .map(|v| v.text().to_string())
            .as_deref(),
        Some("3")
    );
    assert_eq!(
        state
            .get("highOctave")
            .map(|v| v.text().to_string())
            .as_deref(),
        Some("4")
    );
    // Its own properties are in the state, not left on it; the script's are
    // apart, in the array without a name.
    assert!(prop(piano, "lowoctave").is_none() && piano.children.is_empty());
    let own = prop(piano, "").expect("its custom properties");
    assert_eq!(
        own.as_array()
            .and_then(|a| a.get("cmine"))
            .map(|v| v.text().to_string())
            .as_deref(),
        Some("7")
    );
    // A stand-in with no OnSave saves its kind alone.
    let ramp = &card.children[1];
    assert_eq!(
        prop(ramp, "widgetkind")
            .map(|v| v.text().to_string())
            .as_deref(),
        Some("com.livecode.widget.gradientrampeditor")
    );
    assert!(prop(ramp, "widgetstate").is_some_and(|s| s.text().is_empty()));
    assert_eq!(card.children[2].kind, "button");
}

/// OXT-33, OXT-34: a searchField, which only libreXTalk has, is saved in
/// OpenXTalk's format as a group of controls OXT has; web/test.mjs opens
/// one again.
#[test]
fn oxt_34_a_search_field_saves_as_a_group() {
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(
            "create stack \"S\"\nset the defaultStack to \"S\"\ncreate searchField \"Find\"\nset the text of button 1 to \"Apple\"\nset the iconPath of button 1 to \"M0,0 L10,5 L0,10 Z\"\nset the cMine of button 1 to 7\ncreate searchField \"Bare\"\nset the iconPath of button 2 to empty\nsave stack \"S\" as \"s.oxtstack\"",
            &mut host,
        )
        .expect("script should run");
    let card = &host.files["s.oxtstack"].children[0];
    let find = &card.children[0];
    assert_eq!((find.kind.as_str(), find.part.as_deref()), ("group", None));
    let prop = |node: &PartNode, name: &str| {
        let found = node.props.iter().find(|(k, _)| k == name);
        found.map(|(_, v)| v.clone())
    };
    assert!(prop(find, "widgetkind").is_none());
    let own = prop(find, "").expect("custom properties");
    let own = |name: &str| {
        own.as_array()
            .and_then(|a| a.get(name).map(|v| v.text().to_string()))
    };
    assert_eq!(own("xtitems").as_deref(), Some("Apple"));
    assert_eq!(own("iconpath").as_deref(), Some("M0,0 L10,5 L0,10 Z"));
    assert_eq!(own("xtpartkind").as_deref(), Some("searchField"));
    assert_eq!(own("cmine").as_deref(), Some("7"));
    let names = |node: &PartNode| {
        let name = |c: &PartNode| prop(c, "name").map(|v| v.text().to_string());
        node.children
            .iter()
            .filter_map(name)
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert_eq!(names(find), "xtBack xtIcon xtText xtClear xtList");
    // With no icon, there is none in the group either.
    assert_eq!(names(&card.children[1]), "xtBack xtText xtClear xtList");
    // The new controls' ids are nobody else's.
    let mut ids: Vec<i64> = card
        .children
        .iter()
        .flat_map(|g| g.children.iter().map(|c| c.id))
        .collect();
    ids.extend(card.children.iter().map(|g| g.id));
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count);
}

/// WID-4: a save in libreXTalk's own format keeps the stand-in as it is.
#[test]
fn wid_4_own_format_keeps_stand_ins() {
    let mut host = Capture::default();
    Interpreter::new()
        .run_source(
            "create piano \"P\"\nsave this stack as \"a.xtstack.html\"",
            &mut host,
        )
        .expect("script should run");
    let piano = &host.files["a.xtstack.html"].children[0].children[0];
    assert_eq!(piano.part.as_deref(), Some("piano"));
}

// ----- sounds and movies kept in a stack (MED-1, MED-2) ------------------------

/// An AU sound: its encoding (3 is 16-bit samples, 1 mu-law), at 8000 Hz,
/// mono, with these bytes.
fn au_file(encoding: u32, data: &[u8]) -> Vec<u8> {
    let mut out = b".snd".to_vec();
    for n in [24, data.len() as u32, encoding, 8000, 1] {
        out.extend_from_slice(&n.to_be_bytes());
    }
    out.extend_from_slice(data);
    out
}

#[test]
fn med_1_import_audioclip_keeps_the_sound_as_wav() {
    // MED-1: an AU (or AIFF) file becomes a WAV file with the same samples;
    // an MP3 is kept as it is; the clip is named after the file, and `it`
    // is its long id.
    let mut disk = disk6();
    disk.files
        .insert("beep.au".into(), au_file(3, &[0x12, 0x34]));
    disk.files
        .insert("song.mp3".into(), b"ID3\x03\0\0\0\0\0\0tune".to_vec());
    run_disk(
        &mut disk,
        r#"
import audioClip from file "beep.au"
put word 1 of it && the short name of it
put char 1 to 4 of the text of audioClip "beep.au" && char 9 to 12 of the text of audioClip "beep.au"
put byteToNum(byte 45 of the text of audioClip 1) && byteToNum(byte 46 of the text of audioClip 1)
import audioClip from file "song.mp3"
put (the text of audioClip "song.mp3" is url "binfile:song.mp3") && the number of audioClips
"#,
    )
    .unwrap();
    assert_eq!(
        disk.out,
        ["audioClip beep.au", "RIFF WAVE", "52 18", "true 2"]
    );
}

/// A mono 8-bit WAV file at 22,050 samples a second.
fn wav8(samples: &[u8]) -> Vec<u8> {
    let mut w = b"RIFF".to_vec();
    w.extend((36 + samples.len() as u32).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend([1, 0, 1, 0]);
    w.extend(22_050u32.to_le_bytes());
    w.extend(22_050u32.to_le_bytes());
    w.extend([1, 0, 8, 0]);
    w.extend(b"data");
    w.extend((samples.len() as u32).to_le_bytes());
    w.extend(samples);
    w
}

#[test]
fn snd_9_notes_play_on_an_audioclips_own_samples() {
    // SND-9: notes after an audioClip's name play its samples, shifted from
    // its base note (72 here, kept in its `smpl` chunk, MED-3): c5 is the
    // sound as it is, c6 twice as fast. A clip that isn't a WAV file can't
    // be shifted, and the result says so.
    let ramp: Vec<u8> = (0..22_050u32).map(|n| (n % 256) as u8).collect();
    let tuned = crate::sound_file::with_tuning(wav8(&ramp), 72, &[]);
    let mut disk = disk6();
    disk.files.insert("tone.wav".into(), tuned);
    disk.files
        .insert("song.mp3".into(), b"ID3\x03\0\0\0\0\0\0tune".to_vec());
    run_disk(
        &mut disk,
        r#"
import audioClip from file "tone.wav"
play "tone.wav" "c5q"
play "tone.wav" "c6q"
play "tone.wav"
import audioClip from file "song.mp3"
play "song.mp3" "c d e"
put the result
"#,
    )
    .unwrap();
    assert_eq!(
        disk.out,
        ["notes can't be played on audioClip \"song.mp3\": it isn't a WAV sound"]
    );
    let sample = |wav: &[u8], n: usize| i16::from_le_bytes([wav[44 + 2 * n], wav[45 + 2 * n]]);
    // SND-10: with no notes, the sound plays whole as middle C: its note
    // is 72, so at half its rate; its samples are as they were.
    let whole = &disk.sounds[2].data;
    let rate = u32::from_le_bytes([whole[24], whole[25], whole[26], whole[27]]);
    assert_eq!(rate, 11_025);
    assert_eq!(&whole[44..44 + 22_050], &ramp[..]);
    // A quarter note at tempo 120: half a second at 22,050 a second.
    let (same, octave) = (&disk.sounds[0].data, &disk.sounds[1].data);
    assert_eq!(same.len(), 44 + 11_025 * 2);
    let expect = |byte: u8| ((byte as f64 - 128.0) / 128.0 * 0.9 * i16::MAX as f64) as i16;
    assert_eq!(sample(same, 300), expect(ramp[300]));
    assert_eq!(sample(octave, 300), expect(ramp[600]));
}

#[test]
fn med_2_import_videoclip_keeps_the_movie_as_it_is() {
    // MED-2: a movie is kept as its file's bytes; one no browser plays
    // (AVI, MPEG-1) is kept too, and the host is warned.
    let mut disk = disk6();
    disk.files
        .insert("intro.mp4".into(), b"\0\0\0\x20ftypisom-movie".to_vec());
    disk.files
        .insert("old.avi".into(), b"RIFF\0\0\0\0AVI LIST".to_vec());
    run_disk(
        &mut disk,
        r#"
import videoClip from file "intro.mp4"
put word 1 of it && (the text of videoClip "intro.mp4" is url "binfile:intro.mp4")
import videoClip from file "old.avi"
put the number of videoClips
"#,
    )
    .unwrap();
    assert_eq!(disk.out, ["videoClip true", "2"]);
}

#[test]
fn med_1_wrong_kinds_and_missing_files_are_errors() {
    let mut disk = disk6();
    disk.files
        .insert("old.avi".into(), b"RIFF\0\0\0\0AVI LIST".to_vec());
    disk.files.insert("notes.txt".into(), b"hello".to_vec());
    disk.files.insert("beep.au".into(), au_file(3, &[0, 0]));
    run_disk(
        &mut disk,
        r#"
try
  import audioClip from file "old.avi"
catch tError
  put tError
end try
try
  import videoClip from file "beep.au"
catch tError
  put tError
end try
try
  import audioClip from file "notes.txt"
catch tError
  put tError
end try
try
  import audioClip from file "none.wav"
catch tError
  put tError
end try
put the number of audioClips && the number of videoClips
"#,
    )
    .unwrap();
    assert!(
        disk.out[0].ends_with("is a movie: use import videoClip"),
        "{:?}",
        disk.out
    );
    assert!(disk.out[1].contains("isn't a movie file"), "{:?}", disk.out);
    assert!(disk.out[2].contains("isn't a sound file"), "{:?}", disk.out);
    assert!(disk.out[3].contains("can't open file"), "{:?}", disk.out);
    assert_eq!(disk.out[4], "0 0");
}

#[test]
fn med_4_an_m4a_is_a_sound_and_not_a_movie() {
    // MED-4: an audioClip takes an M4A as it is, by import and by the
    // Environment Viewer's Replace (EVW-8); a videoClip doesn't.
    let mut disk = disk6();
    disk.files
        .insert("song.m4a".into(), b"\0\0\0\x0cftypM4A tune".to_vec());
    run_disk(
        &mut disk,
        r#"
import audioClip from file "song.m4a"
put the text of audioClip "song.m4a" is url "binfile:song.m4a"
create audioClip "Other"
xtReplaceClip the long id of audioClip "Other", "song.m4a"
put the text of audioClip "Other" is url "binfile:song.m4a"
try
  import videoClip from file "song.m4a"
catch tError
  put tError
end try
"#,
    )
    .unwrap();
    assert_eq!(disk.out[..2], ["true", "true"]);
    assert!(disk.out[2].contains("isn't a movie file"), "{:?}", disk.out);
}

/// As `run_disk`, with a stand-in for what `xt-image` says of a picture
/// file (its format and size), as the engine alone reads none.
fn run_with_pictures(host: &mut Disk, src: &str) -> Result<(), XtError> {
    let mut interp = Interpreter::new();
    interp.register_native("xtPictureInfo", |args| {
        let bytes = args.first().map(|v| v.bytes()).unwrap_or_default();
        Ok(Value::from(match bytes.get(..2) {
            Some(b"GI") => "gif,1,1",
            Some(b"P1") => "paint,2,2",
            _ => "",
        }))
    });
    interp.run_source(src, host)
}

/// The smallest GIF: one clear pixel.
const GIF: &[u8] = b"GIF89a\x01\0\x01\0\x80\0\0\0\0\0\xFF\xFF\xFF!\xF9\x04\x01\0\0\0\0,\0\0\0\0\x01\0\x01\0\0\x02\x02D\x01\0;";

#[test]
fn med_7_embed_keeps_the_linked_file_in_the_stack() {
    // MED-7: read and checked as import does it, and the link goes; what is
    // embedded already stays; a file that is refused changes nothing.
    let mut disk = disk6();
    disk.files
        .insert("beep.au".into(), au_file(3, &[0x12, 0x34]));
    disk.files
        .insert("intro.mp4".into(), b"\0\0\0\x20ftypisom-movie".to_vec());
    disk.files.insert("logo.gif".into(), GIF.to_vec());
    disk.files.insert(
        "logo.svg".into(),
        b"<svg width=\"9\" height=\"9\"/>".to_vec(),
    );
    run_with_pictures(
        &mut disk,
        r#"
create image "Logo"
set the filename of image "Logo" to "logo.gif"
embed image "Logo"
put (the text of image "Logo" is url "binfile:logo.gif") && (the filename of image "Logo" is empty)
embed image "Logo"
put the text of image "Logo" is url "binfile:logo.gif"
create image "Drawn"
set the filename of image "Drawn" to "logo.svg"
put the long id of image "Drawn" into tImage
embed tImage
put (the svgXML of image "Drawn" is not empty) && (the filename of image "Drawn" is empty)
create audioClip "Beep"
set the filename of audioClip "Beep" to "beep.au"
embed audioClip "Beep"
put char 1 to 4 of the text of audioClip "Beep" && (the filename of audioClip "Beep" is empty)
create videoClip "Film"
repeat for each item tFile in ",none.mp4,beep.au"
  set the filename of videoClip "Film" to tFile
  try
    embed videoClip "Film"
  catch tError
    put tError
  end try
  put the filename of videoClip "Film" is tFile
end repeat
embed videoClip "Film" from file "intro.mp4"
put (the text of videoClip "Film" is url "binfile:intro.mp4") && (the filename of videoClip "Film" is empty)
try
  embed videoClip "Film" from file "beep.au"
catch tError
  put the text of videoClip "Film" is url "binfile:intro.mp4"
end try
create button "B"
try
  embed button "B"
catch tError
  put tError
end try
"#,
    )
    .unwrap();
    assert_eq!(
        disk.out[..5],
        [
            "true true",
            "true",
            "true true",
            "RIFF true",
            disk.out[4].as_str()
        ]
    );
    let said = [
        (4, "isn't linked to a file"),
        (6, "can't open file \"none.mp4\""),
        (8, "isn't a movie file"),
        (12, "isn't an image, an audioClip, or a videoClip"),
    ];
    for (n, text) in said {
        assert!(
            disk.out[n].starts_with("embed: ") && disk.out[n].contains(text),
            "{:?}",
            disk.out
        );
    }
    assert_eq!([&disk.out[5], &disk.out[7], &disk.out[9]], ["true"; 3]);
    assert_eq!(disk.out[10..12], ["true true", "true"]);
}

#[test]
fn med_8_reference_links_to_a_file_that_is_there() {
    // MED-8: the file is checked, never written, and what was embedded goes.
    let mut disk = disk6();
    disk.files.insert("logo.gif".into(), GIF.to_vec());
    disk.files.insert("tone.wav".into(), wav8(&[128; 10]));
    disk.files
        .insert("intro.mp4".into(), b"\0\0\0\x20ftypisom-movie".to_vec());
    let before = disk.files.clone();
    run_with_pictures(
        &mut disk,
        r#"
import paint from file "logo.gif"
set the name of it to "Logo"
reference image "Logo" from file "logo.gif"
put the filename of image "Logo" && (the text of image "Logo" is empty)
import audioClip from file "tone.wav"
put it into tClip
put "tone" into tName
reference tClip from file tName & ".wav"
put the filename of tClip && (the text of tClip is empty)
create videoClip "Film"
reference videoClip "Film" of this stack from file "intro.mp4"
put the filename of videoClip "Film"
embed videoClip "Film"
put (the text of videoClip "Film" is url "binfile:intro.mp4") && (the filename of videoClip "Film" is empty)
"#,
    )
    .unwrap();
    assert_eq!(
        disk.out,
        ["logo.gif true", "tone.wav true", "intro.mp4", "true true"]
    );
    assert_eq!(disk.files, before);
}

#[test]
fn med_8_a_refused_file_loses_nothing() {
    // MED-8: a missing file or one of another kind is an error, and what is
    // embedded stays.
    let mut disk = disk6();
    disk.files.insert("logo.gif".into(), GIF.to_vec());
    disk.files
        .insert("old.pbm".into(), b"P1\n2 2\n1 0\n0 1\n".to_vec());
    disk.files.insert("tone.wav".into(), wav8(&[128; 10]));
    disk.files
        .insert("intro.mp4".into(), b"\0\0\0\x20ftypisom-movie".to_vec());
    run_with_pictures(
        &mut disk,
        r#"
import paint from file "logo.gif"
put it into tImage
import audioClip from file "tone.wav"
put it into tSound
import videoClip from file "intro.mp4"
put it into tMovie
create button "B"
repeat for each item tFile in "none.gif,tone.wav,old.pbm"
  try
    reference tImage from file tFile
  catch tError
    put tError
  end try
end repeat
try
  reference tSound from file "intro.mp4"
catch tError
  put tError
end try
try
  reference tMovie from file "tone.wav"
catch tError
  put tError
end try
try
  reference button "B" from file "logo.gif"
catch tError
  put tError
end try
put (the text of tImage is url "binfile:logo.gif") && (the text of tSound is url "binfile:tone.wav") && (the text of tMovie is url "binfile:intro.mp4")
put the filename of tImage & the filename of tSound & the filename of tMovie is empty
"#,
    )
    .unwrap();
    let said = [
        "can't open file \"none.gif\"",
        "isn't a picture file",
        "can only be embedded",
        "isn't a sound file",
        "isn't a movie file",
        "isn't an image, an audioClip, or a videoClip",
    ];
    for (line, text) in disk.out.iter().zip(said) {
        assert!(line.contains(text), "{:?}", disk.out);
    }
    assert_eq!(disk.out[6..], ["true true true", "true"]);
}

#[test]
fn med_10_a_relative_path_is_from_the_default_folder_or_the_stacks() {
    // MED-10: `embed` and `reference` look where an image does: in the
    // default folder, then beside the stack.
    let mut disk = disk6();
    disk.files
        .insert("/stacks/art/logo.gif".into(), GIF.to_vec());
    disk.files.insert("/work/a.txt".into(), b"x".to_vec());
    run_with_pictures(
        &mut disk,
        r#"
set the filename of this stack to "/stacks/S.xtstack.html"
set the defaultFolder to "/work"
create image "Logo"
reference image "Logo" from file "art/logo.gif"
put the filename of image "Logo"
embed image "Logo"
put the text of image "Logo" is url "binfile:/stacks/art/logo.gif"
try
  reference image "Logo" from file "none.gif"
catch tError
  put tError
end try
"#,
    )
    .unwrap();
    assert_eq!(disk.out[..2], ["art/logo.gif", "true"]);
    assert!(disk.out[2].contains("can't open file \"none.gif\""));
}

#[test]
fn med_10_a_clip_plays_from_the_default_folder_or_beside_its_stack() {
    let mut disk = disk6();
    disk.files.insert("/stacks/snd/a.wav".into(), wav8(&[1; 4]));
    disk.files.insert("/stacks/b.wav".into(), wav8(&[2; 4]));
    disk.files.insert("/work/b.wav".into(), wav8(&[3; 4]));
    disk.files
        .insert("/stacks/c.mp4".into(), b"\0\0\0\x20ftypisom-movie".to_vec());
    run_disk(
        &mut disk,
        r#"
set the filename of this stack to "/stacks/S.xtstack.html"
set the defaultFolder to "/work"
create audioClip "A"
reference audioClip "A" from file "snd/a.wav"
play audioClip "A"
put the result & the filename of audioClip "A"
create audioClip "B"
set the filename of audioClip "B" to "b.wav"
play "B"
create videoClip "C"
reference videoClip "C" from file "c.mp4"
play videoClip "C"
put the movie
set the filename of audioClip "B" to "gone.wav"
play "B"
put the result is not empty
embed audioClip "A"
put the text of audioClip "A" is url "binfile:/stacks/snd/a.wav"
"#,
    )
    .unwrap();
    assert_eq!(disk.out, ["snd/a.wav", "C", "true", "true"]);
    // Beside the stack; in both, so the default folder's; a movie.
    let last: Vec<_> = disk.sounds.iter().map(|s| s.data.last()).collect();
    assert_eq!(last, [Some(&1), Some(&3), Some(&b'e')]);
}

#[test]
fn med_10_the_view_gives_the_paths_a_relative_filename_may_mean() {
    let mut disk = disk6();
    disk.files.insert("/work/a.txt".into(), b"x".to_vec());
    let mut interp = Interpreter::new();
    let mut paths = |script: &str| -> Vec<String> {
        interp.run_source(script, &mut disk).unwrap();
        let view = interp.view().unwrap();
        let Value::Array(view) = &view else { panic!() };
        let Some(Value::Array(parts)) = view.get("parts") else {
            panic!()
        };
        let Some(Value::Array(part)) = parts.get("1") else {
            panic!()
        };
        let paths = part.get("filePaths").map(|v| v.text().to_string());
        paths
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    };
    // No folder is known, as in a web page.
    assert!(paths("create image \"I\"\nset the filename of image 1 to \"a.png\"").is_empty());
    assert_eq!(
        paths("set the filename of this stack to \"/stacks/S.xtstack.html\""),
        ["/stacks/a.png"]
    );
    assert_eq!(
        paths("set the defaultFolder to \"/work\""),
        ["/work/a.png", "/stacks/a.png"]
    );
    for full in ["/b/a.png", "C:/a.png", "https://example.com/a.png", ""] {
        let script = format!("set the filename of image 1 to \"{full}\"");
        assert!(paths(&script).is_empty(), "{full}");
    }
}

#[test]
fn med_7_med_8_handlers_named_embed_and_reference_still_work() {
    let mut disk = disk6();
    run_with_pictures(
        &mut disk,
        r#"
on embed pWhat
  put "my embed" && pWhat
end embed
on reference pWhat, pMore
  put "my reference" && pWhat && pMore
end reference
embed "a"
reference "b", "c"
"#,
    )
    .unwrap();
    assert_eq!(disk.out, ["my embed a", "my reference b c"]);
}

#[test]
fn evw_8_replacing_a_clip_keeps_all_but_its_sound_or_movie() {
    // EVW-8: only the clip's `text` changes, converted as import does it
    // (MED-1); the old sound's base note goes with it, being in its WAV.
    let mut disk = disk6();
    disk.files.insert(
        "tone.wav".into(),
        crate::sound_file::with_tuning(wav8(&[128; 100]), 72, &[]),
    );
    disk.files
        .insert("beep.au".into(), au_file(3, &[0x12, 0x34]));
    disk.files
        .insert("intro.mp4".into(), b"\0\0\0\x20ftypisom-movie".to_vec());
    disk.files
        .insert("next.webm".into(), b"\x1A\x45\xDF\xA3-movie".to_vec());
    run_disk(
        &mut disk,
        r#"
import audioClip from file "tone.wav"
put it into tClip
set the name of tClip to "Boing"
set the script of tClip to "-- mine"
set the loudness of tClip to 40
set the credit of tClip to "me"
put the long id of audioClip "Boing" into tBefore
put "base note 72" is in xtEnvClipInfo(tBefore)
xtReplaceClip tBefore, "beep.au"
put (the long id of audioClip "Boing" is tBefore) && the script of tBefore && the loudness of tBefore && the credit of tBefore && the number of audioClips
put xtEnvClipInfo(tBefore)
put byteToNum(byte 45 of the text of tBefore) && byteToNum(byte 46 of the text of tBefore)
import videoClip from file "intro.mp4"
put it into tMovie
xtReplaceClip tMovie, "next.webm"
put the short name of tMovie && (the text of tMovie is url "binfile:next.webm")
"#,
    )
    .unwrap();
    assert_eq!(
        disk.out,
        [
            "true",
            "true -- mine 40 me 1",
            "WAV, 46 bytes\n16-bit, mono, 8000 samples a second, 0 seconds",
            "52 18",
            "intro.mp4 true",
        ]
    );
}

#[test]
fn evw_8_a_refused_file_leaves_the_clip_as_it_was() {
    // EVW-8: the wrong kind, an unknown kind, a missing file, and an object
    // that isn't a clip are errors, and nothing changes.
    let mut disk = disk6();
    disk.files.insert("tone.wav".into(), wav8(&[128; 10]));
    disk.files
        .insert("intro.mp4".into(), b"\0\0\0\x20ftypisom-movie".to_vec());
    disk.files.insert("notes.txt".into(), b"hello".to_vec());
    run_disk(
        &mut disk,
        r#"
import audioClip from file "tone.wav"
put it into tSound
import videoClip from file "intro.mp4"
put it into tMovie
create button "B"
repeat for each line tTry in "s,intro.mp4" & return & "s,notes.txt" & return & "s,none.wav" & return & "m,tone.wav" & return & "b,tone.wav"
  if item 1 of tTry is "s" then put tSound into tClip
  else if item 1 of tTry is "m" then put tMovie into tClip
  else put the long id of button "B" into tClip
  try
    xtReplaceClip tClip, item 2 of tTry
    put "replaced"
  catch tError
    put tError
  end try
end repeat
put (the text of tSound is url "binfile:tone.wav") && (the text of tMovie is url "binfile:intro.mp4")
"#,
    )
    .unwrap();
    let expect = [
        "replace: \"intro.mp4\" is a movie, and an audioClip holds a sound",
        "isn't a sound file",
        "replace: can't open file \"none.wav\"",
        "replace: \"tone.wav\" isn't a movie file",
        "isn't an image, an audioClip, or a videoClip",
        "true true",
    ];
    assert_eq!(disk.out.len(), expect.len(), "{:?}", disk.out);
    for (got, want) in disk.out.iter().zip(expect) {
        assert!(got.contains(want), "{got:?} should say {want:?}");
    }
}

#[test]
fn med_5_a_clip_plays_the_file_or_web_address_it_is_linked_to() {
    // With no text, `play` reads the clip's filename: a path from the
    // defaultFolder, a file url, or a web address.
    let mut disk = disk6();
    disk.files.insert("ding.wav".into(), vec![7, 7]);
    disk.files.insert("/snd/ding.wav".into(), vec![8]);
    disk.files.insert("//a.org/movie.mp4".into(), vec![9]);
    run_disk(
        &mut disk,
        r#"
create audioClip "Linked"
set the filename of audioClip "Linked" to "ding.wav"
play "Linked"
put the result
set the filename of audioClip "Linked" to "file:///snd/ding.wav"
play audioClip "Linked" looping
create videoClip "Film"
set the filename of videoClip "Film" to "https://a.org/movie.mp4"
play videoClip "Film"
put the movie
set the filename of audioClip "Linked" to "gone.wav"
play "Linked"
put the result is not empty
"#,
    )
    .unwrap();
    assert_eq!(disk.out, ["", "Film", "true"]);
    let played: Vec<_> = disk
        .sounds
        .iter()
        .map(|s| (s.name.as_str(), s.data.clone(), s.looping, s.video))
        .collect();
    assert_eq!(
        played,
        [
            ("Linked", vec![7, 7], false, false),
            ("Linked", vec![8], true, false),
            ("Film", vec![9], false, true),
        ]
    );
}

#[test]
fn med_6_an_image_or_clip_is_linked_or_embedded_never_both() {
    let mut disk = disk6();
    run_disk(
        &mut disk,
        r#"
create audioClip "A"
set the text of audioClip "A" to "sound"
set the filename of audioClip "A" to "a.wav"
put "[" & the text of audioClip "A" & "]" && the filename of audioClip "A"
-- An emptied link, or emptied data, leaves the other alone.
set the text of audioClip "A" to empty
put the filename of audioClip "A"
set the text of audioClip "A" to "again"
put the text of audioClip "A" && "[" & the filename of audioClip "A" & "]"
set the filename of audioClip "A" to empty
put the text of audioClip "A"
create image "I"
set the filename of image "I" to "i.png"
set the text of image "I" to "<svg xmlns='http://www.w3.org/2000/svg'/>"
put "[" & the filename of image "I" & "]" && (the svgXML of image "I" is not empty)
set the filename of image "I" to "i.png"
put "[" & the svgXML of image "I" & "]"
-- A player only links; its text is its own.
create player "P"
set the text of player "P" to "note"
set the filename of player "P" to "m.mp4"
put the text of player "P"
"#,
    )
    .unwrap();
    assert_eq!(
        disk.out,
        ["[] a.wav", "a.wav", "again []", "again", "[] true", "[]", "note"]
    );
}
