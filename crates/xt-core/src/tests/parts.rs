//! Tests of scripted parts, players, and browsers.

use super::*;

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

const BADGE_FILE: &str = "-- badge.xtpart, version 1\npart Badge extends button\n  property level default 1 type integer\n  function shout\n    return \"level \" & the level of me\n  end shout\nend part\n";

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
        // SCK-8: it goes to another program and back unchanged.
        let sent = crate::SocketCall::from_wire(&call.to_wire()).unwrap();
        assert_eq!(format!("{sent:?}"), format!("{call:?}"));
        let done = match call.request {
            R::Open { to, from, kind } => {
                if !from.is_empty() || kind != crate::SocketKind::Stream {
                    self.out.push(format!("{to} from [{from}] {kind:?}"));
                }
                self.open.push(to.clone());
                if let Some(m) = call.callback {
                    self.events.push(crate::HostEvent {
                        target: call.owner,
                        message: m,
                        args: vec![to.clone().into()],
                    });
                }
                // As a host says that no one answered (SCK-4).
                Ok(if to.contains("nowhere") {
                    b"no one".to_vec()
                } else {
                    Vec::new()
                })
            }
            R::Secure { socket, how } => {
                self.out.push(format!("{socket} {how:?}"));
                Ok(Vec::new())
            }
            R::Address { socket, peer } => Ok(format!("{socket} {peer}").into_bytes()),
            R::Resolve { name } if name == "nowhere" => Err(XtError::new("no such name")),
            R::Resolve { name } => Ok(format!("10.0.0.1\n{name}").into_bytes()),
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
            R::Accept { port: 1, .. } => Ok(b"not allowed".to_vec()),
            R::Accept { port, kind } => {
                if let crate::SocketKind::Secure(how) = &kind {
                    self.out.push(format!("{} {}", how.certificate, how.key));
                }
                let other = kind == crate::SocketKind::Datagram;
                Ok(format!("{}", port + u16::from(other)).into_bytes())
            }
            R::NameOf { address } => Ok(format!("name of {address}").into_bytes()),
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

// ----- JavaScript (JS-1) -------------------------------------------------------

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
fn a_player_can_be_mirrored_and_show_a_badge() {
    // PLY-10, PLY-11: LiveCode's mirrored and showBadge, both off at first.
    let src = r#"create player "Clip"
put the mirrored of player 1 && the showBadge of player 1
set the mirrored of player 1 to true
set the showController of player 1 to false
set the showBadge of player 1 to true
put the mirrored of player 1 && the showBadge of player 1"#;
    assert_eq!(run(src), vec!["false false", "true true"]);
    let err = run_err("create player\nset the mirrored of player 1 to sideways");
    assert!(err.message.contains("true or false"), "{}", err.message);
}

#[test]
fn a_web_video_is_a_player_for_a_video_site() {
    // PLY-9: it extends player, so it has a player's properties and starts
    // and stops as one.
    let src = r#"
on playStarted
  put "started " & the short name of the target
end playStarted
create webVideo "Clip"
set the filename of webVideo "Clip" to "https://youtu.be/aqz-KE-bpKQ"
put the number of webVideos && the paused of webVideo 1 && the timeScale of webVideo 1
start webVideo "Clip"
put the paused of webVideo "Clip"
"#;
    assert_eq!(run(src), vec!["1 true 1000", "started Clip", "false"]);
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

fn echo_net(script: &str) -> Vec<String> {
    let mut host = EchoNet::default();
    let mut engine = Interpreter::new();
    engine.load(script).expect("loads");
    engine.run_to_end(&mut host).expect("runs");
    host.out
}

#[test]
fn sck_3_secure_sockets_say_how_they_are_verified() {
    let out = echo_net(
        r#"put "/certs/ours.pem" into tFile
set the sslCertificates to tFile
open secure socket to "a.org:443"
set the sslCertificates to empty
open secure socket "b.org:443" without verification
open secure socket from ":99" to "c.org:443" with verification for host "d.org" using certificate "c" & ".pem" and key "k.pem"
open socket to "e.org:25"
secure socket "e.org:25" with verification for host "f.org"
open datagram socket from ":8080" to "g.org:53"
put the openSockets"#,
    );
    let how = |verify: bool, host: &str, trusted: &str, c: &str, k: &str| {
        format!("SecureOptions {{ verify: {verify}, host: \"{host}\", trusted: [{trusted}], certificate: \"{c}\", key: \"{k}\" }}")
    };
    assert_eq!(
        out,
        [
            format!(
                "a.org:443 from [] Secure({})",
                how(true, "", "\"/certs/ours.pem\"", "", "")
            ),
            format!("b.org:443 from [] Secure({})", how(false, "", "", "", "")),
            format!(
                "c.org:443 from [:99] Secure({})",
                how(true, "d.org", "", "c.pem", "k.pem")
            ),
            format!("e.org:25 {}", how(true, "f.org", "", "", "")),
            "g.org:53 from [:8080] Datagram".to_string(),
            "a.org:443\nb.org:443\nc.org:443\ne.org:25\ng.org:53".to_string(),
        ]
    );
}

#[test]
fn sck_4_a_socket_that_cannot_open_leaves_the_result() {
    let out = echo_net(
        r#"open socket to "nowhere:1"
put "[" & the result & "]"
open socket to "a.org:1"
put "[" & the result & "]"
accept connections on port 80 with message "x"
put it
accept datagram connections on port 80 with message "x"
put it
accept connections on port 1 with message "x"
put "[" & it & "]" && the result
accept secure connections on port 90 with message "x" using certificate "c.pem" and key "k.pem"
put it
put hostAddressToName("10.0.0.1")"#,
    );
    let secure = ["c.pem k.pem", "90", "name of 10.0.0.1"];
    assert_eq!(out[..5], ["[no one]", "[]", "80", "81", "[] not allowed"]);
    assert_eq!(out[5..], secure);
    // SCK-7: a secure server must say who it is.
    let err = crate::parse_script("accept secure connections on port 9 with message \"x\"")
        .err()
        .map(|e| e.message)
        .unwrap_or_default();
    assert!(err.contains("using certificate"), "{err}");
}

#[test]
fn sck_5_addresses_of_sockets_and_names() {
    let out = echo_net(
        r#"set the script of this card to "on found pAddress" & return & "put line 1 of pAddress" & return & "end found"
put the hostAddress of "a.org:1" && "and" && peerAddress("a.org:1")
put hostNameToAddress("a.org")
get hostNameToAddress("nowhere")
put "[" & it & "]" && the result
get hostNameToAddress("b.org", "found")
put "[" & it & "]""#,
    );
    assert_eq!(
        out,
        [
            "a.org:1 false and a.org:1 true",
            "10.0.0.1\na.org",
            "[] no such name",
            "[]",
            "10.0.0.1"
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
on secure x
  put \"secure\" && x
end secure
on accept x
  put \"accept\" && x
end accept
read 1
accept 2";
    assert_eq!(run(src), vec!["read 1", "accept 2"]);
}

#[test]
fn each_kind_knows_the_messages_it_receives_and_passes_them_on() {
    // PRT-16: every control and the card receive the generic part's
    // messages (mouseUp); a field adds the typing ones (returnInField),
    // which a button doesn't get; a kind that extends field receives them
    // too, and what it declares; the template is a field like any other.
    let src = r#"
part Notes extends field
  messages notesSaved
end part
part Journal extends Notes
  messages entryAdded, returnInField
end part
create button "b"
create field "f"
create image "i"
create Journal "j"
put ("mouseUp" is among the lines of the xtMessages of button "b") && ("returnInField" is among the lines of the xtMessages of button "b") && ("menuPick" is among the lines of the xtMessages of button "b")
put ("returnInField" is among the lines of the xtMessages of field "f") && ("mouseUp" is among the lines of the xtMessages of image "i") && ("newImage" is among the lines of the xtMessages of image "i")
put line -2 to -1 of the xtMessages of Journal "j"
put ("returnInField" is among the lines of the xtMessages of Journal "j") && ("mouseUp" is among the lines of the xtMessages of Journal "j")
put ("mouseUp" is among the lines of the xtMessages of this card) && ("openCard" is among the lines of the xtMessages of this card)
put ("mouseUp" is among the lines of the xtMessages of this stack) && ("libraryStack" is among the lines of the xtMessages of this stack)
put ("openField" is among the lines of the xtMessages of the templateField)
put the number of lines of the xtMessages of Journal "j" - the number of lines of the xtMessages of field "f"
"#;
    assert_eq!(
        run(src),
        vec![
            "true false true",
            "true true true",
            "notesSaved\nentryAdded",
            "true true",
            "true true",
            "false true",
            "true",
            "2"
        ]
    );
}

#[test]
fn a_messages_line_needs_names() {
    let err = run_err("part P extends button\n  messages\nend part");
    assert!(err.message.contains("Expected"), "{}", err.message);
}

#[test]
fn every_control_has_the_generic_part_s_properties() {
    // PRT-17: an image and a graphic get enabled, cantDelete, altId and
    // margins from part, as a button does; a field's own margins win;
    // disabled is the opposite of enabled; a scripted kind has them through
    // its base kind; the template has them too.
    let src = r#"
part Badge extends graphic
  property tone default "plain"
end part
create image "i"
create graphic "g"
create field "f"
create Badge "b"
put the enabled of image "i" && the cantDelete of graphic "g" && the altId of image "i" && the margins of graphic "g" && the margins of field "f"
set the disabled of graphic "g" to true
put the enabled of graphic "g" && the disabled of graphic "g" && the disabled of image "i"
set the enabled of graphic "g" to true
put the disabled of graphic "g"
put the enabled of Badge "b" && the margins of Badge "b" && the tone of Badge "b"
put the margins of the templateImage
"#;
    assert_eq!(
        run(src),
        vec![
            "true false 0 4 8",
            "false true false",
            "false",
            "true 4 plain",
            "4"
        ]
    );
    let err = run_err("create image \"i\"\nset the disabled of image \"i\" to maybe");
    assert!(err.message.contains("true or false"), "{}", err.message);
}

#[test]
fn in_the_ide_only_a_button_starts_with_threed_on() {
    // PRT-23: the IDE's templates make new fields, graphics, images, and
    // groups flat; the engine's own default stays OXT's (PRT-18).
    let src = r#"
create field "before"
xtFlatTemplates
create button "b"
create field "f"
create image "i"
create graphic "g"
create group "p"
put the threeD of field "before"
put the threeD of button "b" && the threeD of field "f" && the threeD of image "i" && the threeD of graphic "g" && the threeD of group "p"
"#;
    assert_eq!(run(src), vec!["true", "true false false false false"]);
}

#[test]
fn each_kind_starts_with_oxt_s_look_and_style_and_flags_stay_in_step() {
    // PRT-18, as OXT-Beyond gives them (observed 2026-12-17).
    let src = r#"
create button "b"
create field "f"
create image "i"
create graphic "g"
create group "p"
put the opaque of button "b" && the showBorder of button "b" && the threeD of button "b" && the borderWidth of button "b" && the shadow of button "b" && the shadowOffset of button "b"
put the style of field "f" && the showBorder of image "i" && the opaque of graphic "g" && the showBorder of graphic "g" && the opaque of group "p" && the showBorder of group "p"
set the style of button "b" to "shadow"
put the shadow of button "b" && the showBorder of button "b" && the opaque of button "b"
set the shadow of button "b" to false
put the style of button "b"
set the opaque of button "b" to false
put the style of button "b"
set the showBorder of button "b" to false
put the style of button "b"
set the opaque of button "b" to true
put the style of button "b"
set the shadow of field "f" to true
put the style of field "f"
set the style of field "f" to "transparent"
put the opaque of field "f" && the showBorder of field "f" && the shadow of field "f"
set the showBorder of field "f" to true
put the style of field "f"
set the style of button "b" to "roundRect"
set the shadow of button "b" to true
put the style of button "b" && the shadow of button "b"
"#;
    assert_eq!(
        run(src),
        vec![
            "true true true 2 false 4",
            "rectangle false false false false false",
            "true true true",
            "standard",
            "transparent",
            "transparent",
            "opaque",
            "shadow",
            "false false false",
            "transparent",
            "roundRect true"
        ]
    );
    let err = run_err("create button \"b\"\nset the shadow of button \"b\" to sometimes");
    assert!(err.message.contains("true or false"), "{}", err.message);
}

#[test]
fn the_parser_knows_the_same_properties_without_parsing_the_library() {
    // EXP-7: the parser's table is read from the library's `property`
    // lines as text, so parsing the library never waits on the table it is
    // building (a handler with `item i of x` in a part once hung the
    // engine). It must name exactly what parsing the library would.
    assert_eq!(
        crate::objects::property_names_for_parsing(),
        crate::objects::property_names()
    );
}

#[test]
fn the_gradient_ramp_editor_keeps_its_stops_as_oxt_does() {
    // GRE-1 to GRE-3, observed in OXT-Beyond 2026-12-17.
    let script = r##"
create widget "R" as "com.livecode.widget.gradientrampeditor"
put the width of widget "R" & "," & the height of widget "R"
put the gradientStops of widget "R"
set the gradientStops of widget "R" to "0,1,2,3" & return & return & "0.30,4,5,6,7"
put the gradientStops of widget "R"
set the selectedStop of widget "R" to 2
put the selectedStop of widget "R"
set the gradientStops of widget "R" to "0.5,1,2,3"
put the selectedStop of widget "R"
put "gradientStopsChanged" is among the lines of the xtMessages of widget "R"
"##;
    assert_eq!(
        run(script),
        vec![
            "128,32",
            "0,255,0,0,255\n0.5,0,255,0,128\n1,0,0,255,255",
            "0,1,2,3,255\n0.3,4,5,6,7",
            "2",
            "0",
            "true"
        ]
    );
    for (bad, says) in [
        (
            "set the selectedStop of widget 1 to 4",
            "0 to the number of stops (3)",
        ),
        ("set the selectedStop of widget 1 to \"x\"", "not \"x\""),
        (
            "set the gradientStops of widget 1 to \"0,red\"",
            "offset,red,green,blue,alpha",
        ),
    ] {
        let err = run_err(&format!(
            "create widget \"R\" as \"com.livecode.widget.gradientrampeditor\"\n{bad}"
        ))
        .to_string();
        assert!(err.contains(says), "{bad}: {err}");
    }
}

#[test]
fn a_graphics_filled_is_its_opaque() {
    // GRC-16: filled and showFill are a graphic's opaque; the global filled
    // stays the paint tools' setting.
    let out = run("create graphic \"G\"
put the filled of graphic \"G\"
set the showFill of graphic \"G\" to true
put the opaque of graphic \"G\" && the filled of graphic \"G\"
set the filled to false
put the filled && the opaque of graphic \"G\"");
    assert_eq!(out, ["false", "true true", "false true"]);
}

#[test]
fn an_array_editor_shows_a_nested_array_folded_and_unfolds_what_is_chosen() {
    // TRV-1: rows indented by depth, arrays folded with a triangle, keys in
    // order (numbers as numbers), a value's first line. TRV-2: choosing an
    // element unfolds the arrays it is in. The Tree View widget opens as one.
    let src = "create arrayEditor \"T\"
put 1 into tA[\"b\"]
put \"x\" & return & \"y\" into tA[\"a\"][\"k2\"]
put 2 into tA[\"a\"][\"k1\"]
put 3 into tA[10]
put 4 into tA[9]
delete variable tA[\"b\"]
put 1 into tB[10]
put 2 into tB[9]
set the arrayData of arrayEditor \"T\" to tB
put the text of arrayEditor \"T\"
set the arrayData of arrayEditor \"T\" to tA
put the text of arrayEditor \"T\"
set the hilitedElement of arrayEditor \"T\" to \"a,k1\"
put the text of arrayEditor \"T\"
put the hilitedLine of arrayEditor \"T\"
put the arrayData of arrayEditor \"T\" is an array
create widget \"W\" as \"com.livecode.widget.treeview\"
put the name of widget \"W\"";
    assert_eq!(
        run(src),
        vec![
            "  9\t2\n  10\t1",
            "  10\t3\n  9\t4\n▸ a",
            "  10\t3\n  9\t4\n▾ a\n     k1\t2\n     k2\tx …",
            "4",
            "true",
            "arrayEditor \"W\"",
        ]
    );
}

#[test]
fn a_search_field_is_a_combo_box_button_with_an_icon() {
    // SCH-1, SCH-2: it is a button too, and its icon is any SVG path; the
    // page gets the box around the path, and none for one it can't read.
    let src = "create searchField \"Find\"
put the menuMode of button \"Find\" && the style of button \"Find\"
put char 1 to 5 of the iconPath of searchField \"Find\"
put the number of searchFields && the name of button 1
create widget \"W\" as \"org.librextalk.part.searchfield\"
put the name of widget \"W\"
set the iconPath of searchField \"Find\" to \"M0,0 L10,5 L0,10 Z\"
put the iconPath of searchField \"Find\"";
    assert_eq!(
        run(src),
        vec![
            "comboBox menu",
            "M10,3",
            "1 searchField \"Find\"",
            "searchField \"W\"",
            "M0,0 L10,5 L0,10 Z",
        ]
    );
}

#[test]
fn prepare_video_clip_finds_the_clip_and_says_when_it_is_missing() {
    // PLY-6: written as play takes it (looping, at a place); media streams
    // as it plays, so a clip or file that is there leaves the result empty.
    let src = "create videoClip \"Intro\"
prepare videoClip \"Intro\" looping at 100,100
put \"[\" & the result & \"]\"
prepare videoClip \"nothere.mov\"
put the result";
    assert_eq!(run(src), vec!["[]", "invalid URL: nothere.mov"]);
}

/// A piano named "P" on a new card, then the script.
fn piano(script: &str) -> Vec<String> {
    run(&format!("create piano \"P\"\n{script}"))
}

#[test]
fn a_new_piano_is_the_widgets_size_and_octaves() {
    // PNO-1, PNO-2: the widget's kind, size, and first octaves.
    assert_eq!(
        piano(
            "put the widgetKind of piano 1\nput the rect of widget \"P\"\nput the lowOctave of piano 1 && the highOctave of piano 1 && the octaveCount of piano 1\nput the number of pianos\nput the borderWidth of piano 1"
        ),
        vec!["org.openxtalk.widget.pianowidget", "0,0,600,100", "1 4 4", "1", "0.5"]
    );
    // create widget as the widget's kind makes one too.
    assert_eq!(
        run("create widget \"W\" as \"org.openxtalk.widget.pianowidget\"\nput word 1 of the name of widget \"W\""),
        vec!["piano"]
    );
}

#[test]
fn a_pianos_octaves_follow_each_other() {
    // PNO-2: a low octave above the high one moves it, and the other way;
    // -1 to 9 only; octaveCount is read only.
    assert_eq!(
        piano("set the lowOctave of piano 1 to 6\nput the lowOctave of piano 1 && the highOctave of piano 1 && the octaveCount of piano 1\nset the highOctave of piano 1 to -1\nput the lowOctave of piano 1 && the highOctave of piano 1\nset the highOctave of piano 1 to 9\nput the octaveCount of piano 1"),
        vec!["6 6 1", "-1 -1", "11"]
    );
    for (bad, says) in [
        (
            "set the lowOctave of piano 1 to 10",
            "The lowOctave is -1 to 9, not \"10\"",
        ),
        (
            "set the highOctave of piano 1 to \"x\"",
            "The highOctave is -1 to 9, not \"x\"",
        ),
        (
            "set the octaveCount of piano 1 to 3",
            "The octaveCount can't be set",
        ),
    ] {
        let e = run_err(&format!("create piano \"P\"\n{bad}"));
        assert!(e.message.contains(says), "{bad}: {}", e.message);
    }
}

#[test]
fn a_pianos_lit_keys_are_named_by_number_or_note() {
    // PNO-3, PNO-4: numbers, names with octaves (sharp, flat, or both), and
    // names alone for every octave; read back as numbers and names.
    assert_eq!(
        piano(
            "set the hilitedNotes of piano 1 to \"C#,60,D#4,Gb5,Eb4,x,200\"\nput the hilitedNotes of piano 1\nset the addHilitedNotes of piano 1 to \"C-1,127\"\nset the unhiliteNotes of piano 1 to \"C#\"\nput line 1 of the hilitedNotes of piano 1\nput the addHilitedNotes of piano 1 & the unhiliteNotes of piano 1 & \"|\"\nset the hilitedNotes of piano 1 to the hilitedNotes of piano 1\nput line 2 of the hilitedNotes of piano 1\nset the hilitedNotes of piano 1 to empty\nput the hilitedNotes of piano 1 & \"|\""
        ),
        vec![
            "1,13,25,37,49,60,61,63,73,78,85,97,109,121\nC#Db-1,C#Db0,C#Db1,C#Db2,C#Db3,C4,C#Db4,D#Eb4,C#Db5,F#Gb5,C#Db6,C#Db7,C#Db8,C#Db9",
            "0,60,63,78,127",
            "|",
            "C-1,C4,D#Eb4,F#Gb5,G9",
            "|",
        ]
    );
}

#[test]
fn a_pianos_keys_take_colors() {
    // PNO-5: lines of a color and keys; read back a line a color; reset.
    assert_eq!(
        piano(
            "set the colorNotes of piano 1 to \"255,255,255,127 C#4,60\" & return & \"127,127,127 G#4\"\nset the colorNotes of piano 1 to \"10,20,30 60\"\nput the colorNotes of piano 1\nset the colorNotes of piano 1 to \"reset\"\nput the colorNotes of piano 1 & \"|\""
        ),
        vec![
            "10,20,30,255 60 C4\n127,127,127,255 68 G#Ab4\n255,255,255,127 61 C#Db4",
            "|"
        ]
    );
    let e = run_err("create piano \"P\"\nset the colorNotes of piano 1 to \"red C4\"");
    assert!(e.message.contains("A colorNotes line is"), "{}", e.message);
}

#[test]
fn a_pianos_chords_and_presets() {
    // PNO-6: whole numbers but 0; presets set the formula and read "...".
    assert_eq!(
        piano(
            "set the chordFormula of piano 1 to \"-5, -8,0,1.5,x,12\"\nput the chordFormula of piano 1\nset the chordPreset of piano 1 to \"Minor 7th\"\nput the chordFormula of piano 1 && the chordPreset of piano 1\nset the chordPreset of piano 1 to \"no such\"\nput the chordFormula of piano 1\nset the chordPreset of piano 1 to \"...\"\nput the chordFormula of piano 1 & \"|\"\nput the number of lines of the chordPresets of piano 1"
        ),
        vec!["-5,-8,12", "3,7,10 ...", "3,7,10", "|", "8"]
    );
}

#[test]
fn a_piano_locks_to_a_scale() {
    // PNO-7: names, octaves left off, sharps and flats as both; a root and
    // half steps or steps; setting either puts the lights out.
    assert_eq!(
        piano(
            "set the hilitedNotes of piano 1 to 60\nset the lockToScale of piano 1 to \"C#,D#4,F#Gb,G#,12,c#\"\nput the lockToScale of piano 1\nput the hilitedNotes of piano 1 & \"|\"\nset the lockToTonicWithScale of piano 1 to \"C 1,3,4\"\nput the lockToTonicWithScale of piano 1\nset the lockToTonicWithScale of piano 1 to \"D W,W,H,W,W,W\"\nput the lockToScale of piano 1\nset the lockToTonicWithScale of piano 1 to \"A H,3H,w\"\nput the lockToScale of piano 1\nset the lockToScale of piano 1 to empty\nput the lockToScale of piano 1 & \"|\""
        ),
        vec![
            "C#Db,D#Eb,F#Gb,G#Ab",
            "|",
            "C,C#Db,D#Eb,E",
            "D,E,F#Gb,G,A,B,C#Db",
            "A,A#Bb,C#Db,D#Eb",
            "|"
        ]
    );
}

#[test]
fn a_pianos_colors_and_names() {
    // PNO-8: red,green,blue[,alpha]; the widget's other names; and PNO-3:
    // its own handlers for names, from the piano's script.
    assert_eq!(
        piano(
            "set the whiteKeysColor of piano 1 to \"1,2,3\"\nput the naturalsColor of piano 1\nset the blackKeysColor of piano 1 to \"4,5,6,7\"\nput the accidentalsColor of piano 1\nput the clickedHiliteColor of piano 1\nset the borderWidth of piano 1 to 3.5\nput the borderWidth of piano 1\nset the script of piano 1 to \"function names; return getChromaticNumberForNoteName(\" & quote & \"Eb\" & quote & \") && getChromaticNumberForNoteName(\" & quote & \"B\" & quote & \") && getChromaticNumberForNoteName(\" & quote & \"H\" & quote & \") && getSharpOrFlatToSharpAndFlat(\" & quote & \"Gb\" & quote & \"); end names\"\nput value(\"names()\", piano 1)\nput the SVGIconPath of piano 1 is not empty"
        ),
        vec!["1,2,3,255", "4,5,6,7", "100,95,244,127", "3.5", "4 12 -1 F#Gb", "true"]
    );
    let e = run_err("create piano \"P\"\nset the naturalsColor of piano 1 to \"300,0,0\"");
    assert!(
        e.message.contains("The naturalsColor is red,green,blue"),
        "{}",
        e.message
    );
}

#[test]
fn pressing_a_pianos_key_sends_its_notes() {
    // PNO-9: a press lights the key and its chord and sends noteOn with
    // numbers and names; the release puts them out and sends noteOff; a
    // locked key does nothing, and a chord's locked keys don't sound.
    let script = r#"set the chordPreset of piano 1 to "Major Triad"
set the script of piano 1 to "on noteOn n, m" & return & "put n && m" & return & "end noteOn" & return & "on noteOff n, m" & return & "put n && m" & return & "end noteOff"
send "xtPianoPress 60" to piano 1
put line 1 of the hilitedNotes of piano 1
send "xtPianoPress 62" to piano 1
send "xtPianoRelease" to piano 1
put the hilitedNotes of piano 1 & "|"
send "xtPianoRelease" to piano 1
set the lockToTonicWithScale of piano 1 to "C W,W,H,W,W,W"
send "xtPianoPress 61" to piano 1
send "xtPianoPress 62" to piano 1
send "xtPianoRelease" to piano 1"#;
    assert_eq!(
        piano(script),
        vec![
            "60,64,67 C4,E4,G4",
            "60,64,67",
            "60,64,67 C4,E4,G4",
            "62,66,69 D4,F#Gb4,A4",
            "62,66,69 D4,F#Gb4,A4",
            "|",
            "62,69 D4,A4",
            "62,69 D4,A4",
        ]
    );
}

#[test]
fn a_piano_opens_with_what_the_widget_saved() {
    // PNO-11: the widget's saved state, as its OnSave wrote it; the scale
    // and the lit keys are both kept.
    let script = r#"put "4" into tState["lowOctave"]
put "5" into tState["highOctave"]
put "3,7" into tState["chordFormula"]
put "C,D#Eb" into tState["lockToScale"]
put "60,63" & return & "C4,D#Eb4" into tState["hilitedNotes"]
put "2" into tState["borderWidth"]
put "180,180,200,255" into tState["naturalsColor"]
put "0,0,127,255" into tState["accidentalsColor"]
put "254,254,255,255" into tState["clickedHiliteColor"]
put "255,0,0,255" into tState["borderColor"]
dispatch "OnLoad" to piano 1 with tState
put the lowOctave of piano 1 && the highOctave of piano 1 && the chordFormula of piano 1
put the lockToScale of piano 1 && line 1 of the hilitedNotes of piano 1
put the borderWidth of piano 1 && the naturalsColor of piano 1 && the accidentalsColor of piano 1 && the clickedHiliteColor of piano 1
put the borderColor of piano 1 && the showBorder of piano 1"#;
    assert_eq!(
        piano(script),
        vec![
            "4 5 3,7",
            "C,D#Eb 60,63",
            "2 180,180,200,255 0,0,127,255 254,254,255,255",
            "255,0,0 false"
        ]
    );
}

#[test]
fn play_piano_is_still_the_voice() {
    // PNO-1: `piano` names the kind, but after play it is the voice.
    assert_eq!(run("play piano c4\nput the result & \"|\""), vec!["|"]);
}

// SCB-1: a scrollbar's style is a standard scrollbar, a scale, or a
// progress bar (OXT's dictionary, "style").
#[test]
fn scb_1_a_scrollbar_has_three_styles() {
    let out = run("create scrollbar\nput the style of scrollbar 1\nset the style of scrollbar 1 to \"progress\"\nput the style of scrollbar 1");
    assert_eq!(out, ["scrollbar", "progress"]);
}

// SCB-2: its orientation is its shape, and can't be set (OXT's
// dictionary, "orientation").
#[test]
fn scb_2_a_scrollbars_orientation_is_its_shape() {
    let out = run("create scrollbar\nput the orientation of scrollbar 1\nset the rect of scrollbar 1 to 0,0,200,20\nput the orientation of scrollbar 1\nset the rect of scrollbar 1 to 0,0,20,20\nput the orientation of scrollbar 1");
    assert_eq!(out, ["vertical", "horizontal", "vertical"]);
    let err = run_err("create scrollbar\nset the orientation of scrollbar 1 to \"horizontal\"");
    assert!(
        err.message.contains("change its width and height"),
        "{}",
        err.message
    );
}
