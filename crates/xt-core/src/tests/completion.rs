//! Completion and snippets where scripts are typed (IDE-9).

use crate::completion::{self, Choice};

/// What is offered at the `|` in a script.
fn at(script: &str, others: &str, snippets: &str) -> Vec<Choice> {
    let caret = script
        .chars()
        .position(|c| c == '|')
        .expect("a | for the caret");
    let snippets = completion::snippets_for(snippets, "button");
    completion::offer(&script.replacen('|', "", 1), caret, others, &snippets).choices
}
fn labels(choices: &[Choice]) -> Vec<&str> {
    choices.iter().map(|c| c.label.as_str()).collect()
}

#[test]
fn words_come_from_the_script_then_others_then_the_language() {
    let found = at(
        "on mouseUp\n  put 1 into theTotal\n  put 2 into thx|\nend mouseUp",
        "",
        "",
    );
    // Letters in order, starting with the same one.
    assert!(!labels(&found).contains(&"theTotal"));
    let found = at(
        "on mouseUp\n  put 1 into widgetCount\n  put wi|\nend mouseUp",
        "on widenAll\nend widenAll",
        "",
    );
    let names = labels(&found);
    let place = |w: &str| names.iter().position(|n| *n == w).unwrap_or(99);
    assert_eq!(place("widgetCount"), 0, "{names:?}");
    assert!(place("widenAll") < 99 && place("width") < 99);
    // The word being typed isn't offered, once or when it is whole.
    assert!(!names.contains(&"wi"));
    assert!(!labels(&at("put wide into x\nput wide|", "", "")).contains(&"wide"));
    assert!(at("beep|", "", "").is_empty());
}

#[test]
fn what_comes_before_decides_which_kind_is_first() {
    assert_eq!(
        at("set the backgroundC|", "", "")[0].label,
        "backgroundColor"
    );
    assert_eq!(at("  ans|", "", "")[0].kind, "command");
    // A snippet comes first where a statement starts, and only there.
    let own = "snippet mouseHandler, x\nend snippet";
    assert_eq!(at("mouse|H", "", own).len(), 0);
    assert_eq!(at("mou|", "", own)[0].kind, "snippet");
    assert_eq!(at("put mou|", "", own)[0].kind, "function");
    let found = at("set the bgc|", "", "");
    assert!(labels(&found).contains(&"backgroundColor"), "{found:?}");
}

#[test]
fn nothing_is_offered_in_comments_strings_or_after_one_letter() {
    for quiet in [
        "-- mous|",
        "put \"mous|",
        "put \"mous|\"",
        "put m|",
        "put 12|",
        "mou|seUp",
        "|",
    ] {
        assert!(at(quiet, "", "").is_empty(), "{quiet}");
    }
    assert!(!at("put \"a\" & mous|", "", "").is_empty());
}

const SNIPPETS: &str = "-- mine
snippet rep, Repeat with a counter
repeat with ${1:i} = 1 to ${2:10}
  $0
end repeat
end snippet

snippet fn, A function
function ${1:name}
  return \"\\$5\"
end $1
end snippet
snippet rep, The IDE's own
never
end snippet";

#[test]
fn a_snippet_is_inserted_with_its_stops_and_the_lines_indentation() {
    let found = at("on go\n    rep|\nend go", "", SNIPPETS);
    let rep = &found[0];
    assert_eq!(
        (rep.kind.as_str(), rep.note.as_str()),
        ("snippet", "Repeat with a counter")
    );
    assert_eq!(
        rep.insert,
        "repeat with i = 1 to 10\n      \n    end repeat"
    );
    let stops: Vec<_> = rep
        .stops
        .iter()
        .map(|s| (s.number, s.start, s.len))
        .collect();
    assert_eq!(stops, [(1, 12, 1), (2, 21, 2), (0, 30, 0)]);
    let all = completion::snippets_for(SNIPPETS, "card");
    // A name used twice, a dollar sign, and the end when there is no $0.
    let function = completion::snippet_named("", 0, &all, "FN").unwrap();
    assert_eq!(function.insert, "function name\n  return \"$5\"\nend name");
    let stops: Vec<_> = function
        .stops
        .iter()
        .map(|s| (s.number, s.start, s.len))
        .collect();
    assert_eq!(stops, [(1, 9, 4), (1, 32, 4), (0, 36, 0)]);
    // Of two with one name, the first.
    assert_eq!(all.len(), 2);
}

#[test]
fn a_snippets_file_with_a_mistake_says_where() {
    let error = |text: &str| completion::parse_snippets(text).unwrap_err().message;
    assert!(error("hello").contains("Line 1"));
    assert!(error("\nsnippet two words, x\nend snippet").contains("Line 2"));
    assert!(error("snippet a, b\nput 1").contains("no `end snippet`"));
}

#[test]
fn the_standard_snippets_compile_and_fit_the_objects_kind() {
    let all = completion::parse_snippets(completion::STANDARD_SNIPPETS).unwrap();
    for snippet in &all {
        let of_one = std::slice::from_ref(snippet);
        let text = completion::snippet_named("", 0, of_one, &snippet.name)
            .unwrap()
            .insert;
        if let Err(e) = crate::parse_script(&text) {
            // A block is right inside a handler.
            let inside = format!("on go\n{text}\nend go");
            assert!(
                crate::parse_script(&inside).is_ok(),
                "{}: {}\n{text}",
                snippet.name,
                e.message
            );
        }
    }
    let names = |kind| {
        let found = completion::snippets_for(completion::STANDARD_SNIPPETS, kind);
        found.into_iter().map(|s| s.name).collect::<Vec<_>>()
    };
    assert!(names("button").contains(&"menuPick".to_string()));
    assert!(!names("field").contains(&"menuPick".to_string()));
    assert!(names("field").contains(&"repeat".to_string()));
}

#[test]
fn a_persons_snippets_come_before_the_standard_ones() {
    use super::{run_err, Capture};
    use crate::Interpreter;
    let mut interp = Interpreter::new();
    let mut host = Capture::default();
    let script = "create field \"F\"
set the xtCompleteFor of field \"F\" to \"button\"
set the xtCompletionText of field \"F\" to \"on zebraCount\"
set the xtSnippets to \"snippet mouseUp, Mine\" & return & \"on mouseUp\" & return & \"end snippet\"
put the number of lines of the xtSnippets > 50
create field \"Plain\"";
    interp.run_source(script, &mut host).unwrap();
    assert_eq!(host.out, ["true"]);
    let field = |name: &str, interp: &Interpreter| {
        let view =
            crate::json::to_json(&interp.view().unwrap(), crate::json::Layout::Minified, None);
        let before = view
            .split(&format!("\"name\":\"{name}\""))
            .next()
            .unwrap()
            .to_string();
        let at = before.rfind("\"ref\":\"").unwrap() + 7;
        before[at..].split('"').next().unwrap().to_string()
    };
    let f = field("F", &interp);
    let offer = interp.complete(&f, "mouseU", 6, "").unwrap();
    assert_eq!((offer.from, offer.choices[0].note.as_str()), (0, "Mine"));
    let offer = interp.complete(&f, "put zeb", 7, "").unwrap();
    assert_eq!(offer.choices[0].label, "zebraCount");
    let offer = interp.complete(&f, "  ", 2, "repeat").unwrap();
    assert!(offer.choices[0].insert.contains("\n  end repeat"));
    let plain = field("Plain", &interp);
    assert!(interp
        .complete(&plain, "mouseU", 6, "")
        .unwrap()
        .choices
        .is_empty());
    assert!(run_err("set the xtSnippets to \"oops\"")
        .message
        .contains("Line 1"));
}

#[test]
fn the_script_editor_offers_the_other_scripts_and_the_handlers_above() {
    let out = super::run(
        "create button \"Go\"
set the script of this stack to \"on stackHelper pX\" & return & \"end stackHelper\"
set the script of this card to \"on cardHelper\" & return & \"put 1 into tInside\" & return & \"end cardHelper\"
create field \"F\"
set the script of field \"F\" to \"on openField\" & return & \"put 1 into tFromField\" & return & \"end openField\"
edit the script of field \"F\"
edit the script of button \"Go\"
put the xtCompletionText of field \"Script\" of stack \"Script Editor\" into t
put (t contains \"on cardHelper\") && (t contains \"on stackHelper\") && (t contains \"tInside\") && (t contains \"tFromField\")
put the xtCompleteFor of field \"Script\" of stack \"Script Editor\"
put the text of button \"Snippets\" of stack \"Script Editor\" into m
put line 1 of m
put (m contains \"openField\") && (m contains \"menuPick:\") && the last line of m",
    );
    assert_eq!(
        out,
        [
            "true true false true",
            "button",
            "mouseUp: When it is clicked",
            "false true Edit My Snippets..."
        ]
    );
}
