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
