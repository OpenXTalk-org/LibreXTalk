//! The web engine's JSON answers, tested as ordinary Rust.

use crate::Engine;
use xt_core::HostReply;

/// A fixed page clock: 2026-11-28 00:00:00 UTC, in milliseconds.
const NOW: f64 = 1_795_996_800_000.0;

#[test]
fn a_script_runs_and_its_output_comes_back() {
    let mut e = Engine::new();
    assert_eq!(
        e.load("put \"hello\"\nput 1 + 2"),
        r#"{"status":"loaded","messages":[]}"#
    );
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["hello","3"]}"#
    );
    // Messages are handed over once.
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":[]}"#);
}

#[test]
fn text_is_escaped_as_json() {
    let mut e = Engine::new();
    e.load("put quote & \"a\\b\" & tab & return & \"end\"");
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["\"a\\b\t\nend"]}"#
    );
}

#[test]
fn a_wait_comes_back_as_sleeping() {
    let mut e = Engine::new();
    e.load("put 1\nwait 30 ticks\nput 2");
    assert_eq!(
        e.run(NOW),
        r#"{"status":"sleeping","messages":["1"],"ms":500}"#
    );
}

#[test]
fn a_dialog_waits_for_the_page() {
    let mut e = Engine::new();
    e.load("answer \"Sure?\" with \"Yes\" or \"No\"\nput it");
    assert_eq!(
        e.run(NOW),
        r#"{"status":"waiting","messages":[],"request":{"kind":"answer","prompt":"Sure?","buttons":["Yes","No"]}}"#
    );
    assert_eq!(
        e.reply(HostReply::Button(1)),
        r#"{"status":"replied","messages":[]}"#
    );
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":["No"]}"#);
}

#[test]
fn every_request_is_described() {
    let mut e = Engine::new();
    e.load(
        r#"
ask "Name?" with "Ada"
answer file "Open:" of type "txt"
save this stack as "s.xtstack.html"
open stack "t.xtstack.html"
"#,
    );
    let first = e.run(NOW);
    assert!(first.contains(r#""request":{"kind":"ask","prompt":"Name?","default":"Ada"}"#));
    e.reply(HostReply::Text(None));
    assert!(e.run(NOW).contains(
        r#""request":{"kind":"dialog","form":"answer file","prompt":"Open:","default":"","types":["txt"]}"#
    ));
    e.reply(HostReply::Text(Some("/a.txt".to_string())));
    let save = e.run(NOW);
    assert!(save
        .contains(r#""request":{"kind":"save","path":"s.xtstack.html","text":"<!doctype html>\n"#));
    // VER-6: a saved stack says which versions made, saved, and changed it.
    assert!(save.contains(r#"<xt-stack id=\"1\" name=\"Untitled\" version=\""#));
    e.reply(HostReply::Saved(Ok(())));
    assert!(e
        .run(NOW)
        .contains(r#""request":{"kind":"open","path":"t.xtstack.html"}"#));
}

#[test]
fn an_opened_file_becomes_a_stack() {
    let mut e = Engine::new();
    e.load("open stack \"t.xtstack.html\"\nput the short name of this stack");
    e.run(NOW);
    let file = r#"<xt-stack id="7" name="From the page"><xt-card id="1"></xt-card></xt-stack>"#;
    assert_eq!(
        e.reply_opened(file),
        r#"{"status":"replied","messages":[]}"#
    );
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["From the page"]}"#
    );
}

#[test]
fn a_bad_file_is_an_error_the_script_can_catch() {
    let mut e = Engine::new();
    e.load("try\n  open stack \"t\"\ncatch err\n  put \"caught\"\nend try");
    e.run(NOW);
    e.reply_opened("not a stack");
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":["caught"]}"#);
}

#[test]
fn errors_say_what_and_where() {
    let mut e = Engine::new();
    assert_eq!(
        e.load("put 1\nput (2"),
        r#"{"status":"error","messages":[],"error":{"message":"Expected a closing parenthesis here","line":2}}"#
    );
    e.load("put 1\nput 1 + \"x\"");
    let answer = e.run(NOW);
    assert!(answer.starts_with(r#"{"status":"error","messages":["1"],"error":{"message":"#));
    assert!(answer.ends_with(r#""line":2}}"#));
}

#[test]
fn a_reply_when_nothing_waits_is_an_error() {
    let mut e = Engine::new();
    assert!(e
        .reply(HostReply::Button(0))
        .contains("Nothing is waiting for a reply"));
}

#[test]
fn the_time_comes_from_the_page() {
    let mut e = Engine::new();
    e.load("put the seconds\nput the milliseconds");
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["1795996800","1795996800000"]}"#
    );
}

#[test]
fn the_environment_is_browser() {
    let mut e = Engine::new();
    e.load("put the environment");
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["browser"]}"#
    );
}

#[test]
fn the_page_sends_events_and_reads_the_view() {
    let mut e = Engine::new();
    e.load("create button \"Go\"\nset the script of button 1 to \"on mouseUp; put clicked; end mouseUp\"");
    e.run(NOW);
    let view = e.view();
    assert!(
        view.starts_with(r#"{"status":"view","messages":[],"view":{"#),
        "{view}"
    );
    assert!(view.contains(r#""card":{"ref":"card id 2"#), "{view}");
    assert!(view.contains(r#""kind":"button""#), "{view}");
    assert!(
        view.contains(r#""ref":"button id 3 of stack id 1""#),
        "{view}"
    );
    assert_eq!(
        e.send(r#"{"ref": "button id 3 of stack id 1", "message": "mouseUp"}"#),
        r#"{"status":"sent","messages":[]}"#
    );
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["clicked"]}"#
    );
}

#[test]
fn the_page_sets_a_field_s_text() {
    let mut e = Engine::new();
    e.load("create field \"Notes\"");
    e.run(NOW);
    assert_eq!(
        e.set_property(r#"{"ref": "field id 3 of stack id 1", "name": "text", "value": "hi"}"#),
        r#"{"status":"set","messages":[]}"#
    );
    e.load("put field \"Notes\"");
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":["hi"]}"#);
    assert!(e.send("not json").contains(r#""status":"error""#));
    assert!(e.send(r#"{"ref": "x"}"#).contains("has no \\\"message\\\""));
}

#[test]
fn the_page_sets_the_screen_and_moves_windows() {
    let mut e = Engine::new();
    // Stack "Two" first, so it is stack id 2: the first `put` makes the
    // Message Box palette (MSG-3), the next stack.
    e.load("create stack \"Two\"\nset the script of stack \"Two\" to \"on moveStack; put the rect of me; end moveStack\"\ngo stack \"Untitled\"");
    e.run(NOW);
    e.load("put \"[\" & the screenRect & \"]\"");
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":["[]"]}"#);
    e.set_screen(1024, 600);
    e.load("put the screenRect");
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["0,0,1024,600"]}"#
    );
    assert_eq!(
        e.window(r#"{"action": "move", "ref": "stack id 2", "rect": "10,40,410,340"}"#),
        r#"{"status":"done","messages":[]}"#
    );
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["10,40,410,340"]}"#
    );
    e.window(r#"{"action": "focus", "ref": "stack id 1"}"#);
    e.run(NOW);
    e.load("put the topStack");
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["stack \"Untitled\""]}"#
    );
    e.window(r#"{"action": "close", "ref": "stack id 2"}"#);
    e.run(NOW);
    e.load("put the openStacks");
    // The Message Box palette, shown by the puts, stays open (the page
    // draws palettes above other windows whatever this order).
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["Untitled\nMessage Box"]}"#
    );
    assert!(e
        .window(r#"{"action": "fly", "ref": "stack id 1"}"#)
        .contains("Unknown window action"));
}

#[test]
fn the_page_chooses_menu_items() {
    let mut e = Engine::new();
    e.load("create button \"Edit\"\nset the style of button 1 to \"menu\"\nset the text of button 1 to \"Copy\" & return & \"Paste\"\nset the script of button 1 to \"on menuPick p; put p; end menuPick\"");
    e.run(NOW);
    assert!(e.view().contains(r#""menu":[{"#));
    assert_eq!(
        e.menu(r#"{"ref": "button id 3 of stack id 1", "item": "Paste"}"#),
        r#"{"status":"chosen","messages":[]}"#
    );
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":["Paste"]}"#);
}

#[test]
fn a_modal_stack_parks_the_script_until_it_closes() {
    let mut e = Engine::new();
    e.load("create stack \"Ask\"\ngo stack \"Untitled\"");
    e.run(NOW);
    e.load("modal stack \"Ask\"\nput \"after\"");
    assert_eq!(e.run(NOW), r#"{"status":"modal","messages":[]}"#);
    e.window(r#"{"action": "close", "ref": "stack id 2"}"#);
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":["after"]}"#);
}

#[test]
fn the_page_tells_the_library_about_the_system() {
    let mut e = Engine::new();
    assert_eq!(
        e.set_host_info(r#"{"appearance": "dark"}"#),
        r#"{"status":"set","messages":[]}"#
    );
    e.load("put the systemAppearance");
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":["dark"]}"#);
}

#[test]
fn a_timer_makes_the_engine_idle_until_it_is_due() {
    let mut e = Engine::new();
    e.load("set the script of this card to \"on ping; put pong; end ping\"\nsend ping to this card in 500 milliseconds");
    assert_eq!(e.run(1000.0), r#"{"status":"idle","messages":[],"ms":500}"#);
    assert_eq!(e.run(1200.0), r#"{"status":"idle","messages":[],"ms":300}"#);
    assert_eq!(
        e.run(1500.0),
        r#"{"status":"finished","messages":["pong"]}"#
    );
}

#[test]
fn the_page_s_system_colors_replace_the_built_in_theme() {
    let mut e = Engine::new();
    e.set_host_info(r#"{"color.window.light": "250,250,240", "color.window.dark": "10,10,20"}"#);
    e.load("put the effective backColor of this card\nset the stackAppearance of this stack to dark\nput the effective backColor of this card");
    // Scripts read theme colors as r,g,b (THM-7).
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["250,250,240","10,10,20"]}"#
    );
}

#[test]
fn a_new_appearance_sends_system_appearance_changed() {
    let mut e = Engine::new();
    e.load("set the script of this card to \"on systemAppearanceChanged; put the effective backColor of me; end systemAppearanceChanged\"");
    e.run(NOW);
    // The first report is not a change.
    e.set_host_info(r#"{"appearance": "light"}"#);
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":[]}"#);
    e.set_host_info(r#"{"appearance": "dark"}"#);
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["30,30,32"]}"#
    );
    // The same again is not a change.
    e.set_host_info(r#"{"appearance": "dark"}"#);
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":[]}"#);
}

#[test]
fn events_carry_arguments_and_report_whether_they_were_passed() {
    let mut e = Engine::new();
    e.load("create field \"F\"\nset the script of field \"F\" to \"on keyDown k; if k is 7 then put no; else pass keyDown; end keyDown\"");
    e.run(NOW);
    e.send(r#"{"ref": "field id 3 of stack id 1", "message": "keyDown", "args": ["7"]}"#);
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":["no"]}"#);
    assert_eq!(
        e.event_passed(),
        r#"{"status":"passed","messages":[],"passed":false}"#
    );
    e.send(r#"{"ref": "field id 3 of stack id 1", "message": "keyDown", "args": ["x"]}"#);
    e.run(NOW);
    assert_eq!(
        e.event_passed(),
        r#"{"status":"passed","messages":[],"passed":true}"#
    );
}

#[test]
fn the_page_reports_the_pointer() {
    let mut e = Engine::new();
    e.pointer(r#"{"x": 12.4, "y": 30, "down": true, "click": true}"#);
    e.load("put the mouseLoc && the clickLoc && the mouse");
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["12,30 12,30 down"]}"#
    );
}

#[test]
fn the_web_engine_has_compression() {
    let mut e = Engine::new();
    e.load("put decompress(compress(\"packed\"))");
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":["packed"]}"#);
}

#[test]
fn the_page_tells_of_several_screens() {
    // WIN-4: the main screen first; the Mac's numbers are OpenXTalk's.
    let mut e = Engine::new();
    e.set_screen(300, 200);
    e.load("put the working screenRect && the screenLoc");
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["0,0,300,200 150,100"]}"#
    );
    e.set_host_info(
        r#"{"screenRects": "0,0,1512,982\n1512,-98,3432,982", "workingScreenRects": "0,38,1512,982\n1512,-60,3432,982"}"#,
    );
    e.load("put the screenRect && screenLoc() && line 2 of the screenRects\nput the working screenRect && the effective working screenRect && line 2 of the working screenRects");
    assert_eq!(
        e.run(NOW),
        r#"{"status":"finished","messages":["0,0,1512,982 756,491 1512,-98,3432,982","0,38,1512,982 0,38,1512,982 1512,-60,3432,982"]}"#
    );
    // WIN-31: 1 a screen until the page says, then the page's.
    e.load("put the screenPixelScales into t; put line 1 of t && line 2 of t");
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":["1 1"]}"#);
    e.set_host_info(r#"{"screenPixelScales": "2\n1.5"}"#);
    e.load("put the screenPixelScale && line 2 of the screenPixelScales");
    assert_eq!(e.run(NOW), r#"{"status":"finished","messages":["2 1.5"]}"#);
}
