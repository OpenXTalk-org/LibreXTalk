//! `rename` and the facts about the system (SYS-2 to SYS-9).

use super::*;
use crate::{HostReply, ProcessCall, ProcessRequest, Status, StreamReply, SystemFact};

/// A host with a few files that knows made-up facts; `later` answers each
/// request afterwards, as the page does.
#[derive(Default)]
struct Machine {
    out: Vec<String>,
    files: Vec<String>,
    later: bool,
    fact: String,
    renamed: Option<Result<(), XtError>>,
    level: u8,
}

impl Host for Machine {
    fn message(&mut self, text: &str) {
        self.out.push(text.to_string());
    }
    fn current_folder(&mut self) -> String {
        "/work".to_string()
    }
    fn user_level_ceiling(&self) -> u8 {
        self.level
    }
    fn rename_path(&mut self, from: &str, to: &str) -> Pending<Result<(), XtError>> {
        self.out.push(format!("{from} -> {to}"));
        let done = match self.files.iter_mut().find(|f| *f == from) {
            Some(file) => {
                *file = to.to_string();
                Ok(())
            }
            None => Err(XtError::new("there is no such file or folder")),
        };
        if self.later {
            self.renamed = Some(done);
            return Pending::Later;
        }
        Pending::Ready(done)
    }
    fn system_fact(&mut self, what: &SystemFact) -> Pending<String> {
        let said = match what {
            SystemFact::DiskSpace { folder } => format!("free on {folder}"),
            SystemFact::Volumes => "One\nTwo".to_string(),
            SystemFact::CommandArguments => "-v\0two words\0".to_string(),
            what @ (SystemFact::ApplicationPath { .. } | SystemFact::ApplicationPaths { .. }) => {
                format!("{}: {}", what.name(), what.about().replace('\0', "|"))
            }
            what => what.name().to_string(),
        };
        if self.later {
            self.fact = said;
            return Pending::Later;
        }
        Pending::Ready(said)
    }
    fn process(&mut self, call: ProcessCall) -> Result<StreamReply, XtError> {
        assert_eq!(call.request, ProcessRequest::ListIds);
        Ok(StreamReply {
            data: b"71\n0".to_vec(),
            eof: false,
        })
    }
}

fn machine(later: bool) -> Machine {
    Machine {
        files: vec!["/work/a.txt".to_string()],
        later,
        level: 6,
        ..Machine::default()
    }
}

/// Run a script to its end, giving the host's answers when it waits.
fn on(mut host: Machine, src: &str) -> Vec<String> {
    let mut interp = Interpreter::new();
    interp.load(src).expect("the script parses");
    while interp.run(&mut host).expect("the script runs") != Status::Finished {
        let reply = match host.renamed.take() {
            Some(done) => HostReply::Saved(done),
            None => HostReply::Script(Ok(std::mem::take(&mut host.fact))),
        };
        interp.reply(reply).expect("the reply it waits for");
    }
    host.out
}

#[test]
fn rename_gives_a_file_a_new_path_and_a_failure_goes_to_the_result() {
    // SYS-2: with or without the word for what it is, from the
    // defaultFolder; the same when the host answers later.
    let src = r#"
rename file "a.txt" to "b.txt"
put "[" & the result & "]"
rename "b.txt" to "/other/" & "c.txt"
rename folder "nowhere" to "x"
put the result
rename directory "/other/c.txt" to "d.txt"
put "[" & the result & "]"
rename file "d.txt" to ""
put the result"#;
    let expected = [
        "/work/a.txt -> /work/b.txt",
        "[]",
        "/work/b.txt -> /other/c.txt",
        "/work/nowhere -> /work/x",
        "can't rename file",
        "/other/c.txt -> /work/d.txt",
        "[]",
        "can't rename file",
    ];
    assert_eq!(on(machine(false), src), expected);
    assert_eq!(on(machine(true), src), expected);
}

#[test]
fn a_handler_or_variable_with_these_names_still_works() {
    // SYS-2, SYS-3: rename is a command only with `to`; the facts are read
    // with `the`, or `()` when the script has no function of the name.
    let src = r#"
on rename pWhat, pNew
  put "mine:" && pWhat && pNew
end rename
function tempName
  return "my own"
end tempName
rename "x", "y"
put "a.txt" into file
rename file to "z.txt"
put 5 into machine
put 6 into volumes
put machine + volumes && tempName()"#;
    assert_eq!(
        on(machine(false), src),
        ["mine: x y", "/work/a.txt -> /work/z.txt", "11 my own"]
    );
}

#[test]
fn rename_needs_the_permission_files_need() {
    // SYS-2: as `delete file` does, for both paths (URL-3).
    let mut host = machine(false);
    host.level = 5;
    let err = Interpreter::new()
        .run_source(r#"rename file "a.txt" to "b.txt""#, &mut host)
        .expect_err("level 5 may not touch files");
    assert!(err.message.contains("need user level 6"), "{}", err.message);
    assert!(host.out.is_empty());
}

#[test]
fn facts_about_the_system_read_with_the_and_as_functions() {
    // SYS-3 to SYS-8, whether the host answers at once or later.
    let src = r#"
put the tempName && tempName()
put the diskSpace
put (the volumes = the drives) && (volumes() = drives()) && line 2 of the volumes
put the machine && machine() && the hostName && hostName()
put the processID && processID() && the commandName && commandName()
put the openProcessIDs & comma & line 1 of openProcessIDs()"#;
    let expected = [
        "tempName tempName",
        "free on /work",
        "true true Two",
        "machine machine hostName hostName",
        "processID processID commandName commandName",
        "71\n0,71",
    ];
    assert_eq!(on(machine(false), src), expected);
    assert_eq!(on(machine(true), src), expected);
}

#[test]
fn the_command_arguments_are_an_array_or_the_one_asked_for() {
    // SYS-9: numbered from 1, an empty one too; one that isn't there is
    // empty.
    let src = r#"
put the commandArguments into a
put the number of elements of a && a[2] && "[" & a[3] & "]"
put commandArguments(1) & "|" & the commandArguments of 2 & "|" & commandArguments(9) & "|" & commandArguments(0) & "|" & commandArguments("x")"#;
    let expected = ["3 two words []", "-v|two words|||"];
    assert_eq!(on(machine(false), src), expected);
    assert_eq!(on(machine(true), src), expected);
}

#[test]
fn a_host_that_knows_nothing_gives_empty() {
    // SYS-3: and an object's own property of such a name is still its own.
    let out = run_full(
        r#"
put "[" & the machine & the hostName & the volumes & the openProcessIDs & "]"
put the number of elements of the commandArguments
create button "b"
set the machine of button "b" to "lathe"
put the machine of button "b""#,
    )
    .out;
    assert_eq!(out, ["[]", "0", "lathe"]);
}

#[test]
fn an_application_is_found_by_its_name() {
    // ENV-5, ENV-6: with the `$PATH` and folders as the script left them;
    // a stack's own property or handler of the name is still its own.
    let src = r#"
put "/a:/b" into $PATH
put appPath("git") && the applicationPath of "git" && appPath()
put appPath("") && the applicationPaths
set the applicationPaths to "/c" & cr & "/d"
put appPath("git") && the applicationPaths
set the applicationPaths to empty
put the applicationPaths
create button "b"
set the appPath of button "b" to "mine"
put the appPath of button "b"
put 3 into appPath
put appPath"#;
    let expected = [
        "applicationPath: git|/a:/b| applicationPath: git|/a:/b| ownPath",
        "applicationPath: |/a:/b| applicationPaths: /a:/b",
        "applicationPath: git|/a:/b|/c\n/d /c\n/d",
        "applicationPaths: /a:/b",
        "mine",
        "3",
    ];
    assert_eq!(on(machine(false), src), expected);
    assert_eq!(on(machine(true), src), expected);
    // It tells which files there are, so it needs what files need.
    let mut host = machine(false);
    host.level = 5;
    let refused = Interpreter::new().run_source("put appPath(\"git\")", &mut host);
    assert!(refused.unwrap_err().message.contains("need user level 6"));
}

/// ENV-1 to ENV-3: a host with a small environment, which writes down what
/// it is told of changes.
#[derive(Default)]
struct Surroundings {
    out: Vec<String>,
    told: Vec<String>,
}

impl Host for Surroundings {
    fn message(&mut self, text: &str) {
        self.out.push(text.to_string());
    }
    fn env_vars(&mut self) -> Vec<(String, String)> {
        [("PATH", "/bin:/usr/bin"), ("0", "xt"), ("1", "two words")]
            .map(|(n, v)| (n.to_string(), v.to_string()))
            .to_vec()
    }
    fn set_env_vars(&mut self, changed: &crate::Environment) {
        self.told
            .push(crate::environment_to_wire(changed).replace('\0', "|"));
    }
}

fn in_surroundings(src: &str) -> Surroundings {
    let mut host = Surroundings::default();
    Interpreter::new().run_source(src, &mut host).unwrap();
    host
}

#[test]
fn environment_variables_are_global_variables() {
    // ENV-2, as observed in OXT-Beyond 9.7.1 (2026-12-27): with no
    // declaration, in any handler, and in any case.
    let host = in_surroundings(
        r#"
put $PATH && $path && word 2 of $1 && $0 && "[" & $NOT_SET & "]"
put "/my/bin:" & $PATH into $PATH
put inHandler()
put "hello" into $XT_NEW
put " there" after $XT_NEW
put "J" into char 1 of $XT_NEW
add 2 to $XT_COUNT
do "add 1 to $XT_COUNT"
put $XT_NEW && $XT_COUNT && value("$XT_COUNT")
put the globalNames
put empty into $XT_NEW
delete variable $XT_COUNT
put "[" & $XT_NEW & $XT_COUNT & "]" && the globalNames
put 5 into $1
put $1
function inHandler
  return char 1 to 8 of $PATH
end inHandler"#,
    );
    assert_eq!(
        host.out,
        [
            "/bin:/usr/bin /bin:/usr/bin words xt []",
            "/my/bin:",
            "Jello there 3 3",
            "$0,$1,$PATH,$XT_COUNT,$XT_NEW",
            "[] $0,$1,$PATH,$XT_NEW",
            "5",
        ]
    );
    // The host knows each change before the next thing runs. Empty is set
    // and empty; deleted is gone; `$1` is no environment variable.
    assert_eq!(host.told[0], "PATH=/my/bin:/bin:/usr/bin");
    assert_eq!(
        host.told.last().unwrap(),
        "PATH=/my/bin:/bin:/usr/bin|XT_COUNT|XT_NEW="
    );
}

#[test]
fn changes_to_the_environment_go_there_and_back_as_text() {
    let mut changed = crate::Environment::new();
    changed.insert("A".into(), Some("x=y\nz".into()));
    changed.insert("B".into(), None);
    changed.insert("C".into(), Some(String::new()));
    let text = crate::environment_to_wire(&changed);
    assert_eq!(crate::environment_from_wire(&text), changed);
    assert!(crate::environment_from_wire("").is_empty());
}

/// A shell command and a process get what the script set.
#[cfg(unix)]
#[test]
fn shell_commands_get_the_changed_environment() {
    let out = run_full(
        r#"
put "a b" into $XT_TEST_VARIABLE
put shell("echo [$XT_TEST_VARIABLE]")
do "echo $XT_TEST_VARIABLE" as "sh"
put it
delete variable $XT_TEST_VARIABLE
put shell("echo ${XT_TEST_VARIABLE-gone}")"#,
    )
    .out;
    let lines: Vec<&str> = out.iter().map(|l| l.trim_end()).collect();
    assert_eq!(lines, ["[a b]", "a b", "gone"]);
}
