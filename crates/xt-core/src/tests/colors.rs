//! Tests of colors and themes.

use super::*;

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
fn the_pixels_are_the_colors_as_numbers() {
    // CLR-7: red * 65536 + green * 256 + blue; empty when unset; the
    // synonyms and ordinals name the same colors.
    let script = r##"
create graphic "G"
put "[" & the backPixel of graphic "G" & "]"
set the backColor of graphic "G" to "navy"
put the backgroundPixel of graphic "G"
put the secondPixel of graphic "G"
set the firstPixel of graphic "G" to 16711680
put the foreColor of graphic "G"
set the eighthPixel of graphic "G" to 65280
put the focusColor of graphic "G"
set the backPixel of graphic "G" to empty
put "[" & the backColor of graphic "G" & "]"
try
  set the borderPixel of graphic "G" to 16777216
catch e
  put "too big"
end try
"##;
    assert_eq!(
        run(script),
        vec!["[]", "128", "128", "255,0,0", "0,255,0", "[]", "too big"]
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

#[test]
fn every_openxtalk_color_name_is_known_with_its_values() {
    // CLR-3: every name OpenXTalk knows, as MetaCard's IDE uses them
    // (`lightblue3`, `yellow2`), with OXT's values (observed in OXT-Beyond
    // 2026-12-17), which are MetaCard's, not today's X11 ones.
    let out =
        run("set the backColor of this card to \"LightBlue3\"\nput the backColor of this card");
    assert_eq!(out, vec!["LightBlue3"]);
    let c = |n: &str| crate::color::named(n);
    let rgb = |r, g, b| Some(crate::color::Color::rgb8(r, g, b));
    assert_eq!(c("LightBlue3"), rgb(149, 185, 199));
    assert_eq!(c("yellow2"), rgb(238, 233, 23));
    assert_eq!(c("Pale Violet Red 1"), rgb(247, 120, 161));
    assert_eq!(c("brown"), rgb(152, 5, 23));
    assert_eq!(c("gray50"), rgb(128, 128, 128));
    assert_eq!(c("grey90"), rgb(230, 230, 230));
    // A name OpenXTalk lacks keeps X11's or CSS's value.
    assert_eq!(c("rebeccapurple"), rgb(102, 51, 153));
    assert_eq!(c("gray101"), None);
    assert_eq!(c("gray050"), None);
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
        // Nothing sets the button's foreColor: the light theme's control
        // text, as `r,g,b` (THM-7); colors that were set keep their form.
        vec![
            "white",
            "gray",
            "navy",
            "#FF0000",
            "gold",
            "[#FF0000] [29,29,31]"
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
fn effective_of_a_property_that_does_not_inherit_is_its_value() {
    // EFF-1 (was: an error for anything but colors, rects, and the
    // appearance).
    let out = run("create button \"B\"\nset the label of button \"B\" to \"Go\"\nput the effective label of button \"B\"");
    assert_eq!(out, vec!["Go"]);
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
    // As `r,g,b`, the form OpenXTalk gives scripts (THM-7).
    assert_eq!(
        run(script),
        vec![
            "255,255,255",
            "240,240,242",
            "255,255,255",
            "29,29,31",
            "179,209,255"
        ]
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
    assert_eq!(run(script), vec!["30,30,32", "236,236,240", "255,255,255"]);
}

#[test]
fn the_system_appearance_chooses_the_theme() {
    // This host says the system is dark.
    let out = run_informed("put the effective backColor of this card").unwrap();
    assert_eq!(out, vec!["30,30,32"]);
}

#[test]
fn scripts_read_theme_colors_as_red_green_blue() {
    // THM-7 (maintainer, 2026-12-23): as in OXT-Beyond (observed
    // 2026-12-23), a color nobody set reads as `r,g,b`, with no alpha, so
    // `item 1 of` it is its red; one set as hex or as numbers keeps that
    // form; the eight effective colors are each `r,g,b` too.
    let script = r##"
create button "B"
put the effective shadowColor of button "B"
put item 1 of the effective hiliteColor of button "B" is a number
set the hiliteColor of button "B" to "#FF0000"
put the effective hiliteColor of button "B"
set the hiliteColor of button "B" to "10,20,30"
put the effective hiliteColor of button "B"
put the number of items of line 1 of the effective colors of button "B"
"##;
    assert_eq!(
        run(script),
        vec!["0,0,0", "true", "#FF0000", "10,20,30", "3"]
    );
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

#[test]
fn the_colors_are_the_eight_colors_one_a_line() {
    // CLR-6, as OpenXTalk's dictionary describes: lines 1 to 8 are the
    // foreColor, backColor, hiliteColor, borderColor, topColor,
    // bottomColor, shadowColor, and focusColor; an unset one is empty.
    let script = r##"
create button "B"
set the foreColor of button "B" to "red"
set the focusColor of button "B" to "#00FF00"
put the number of lines of the colors of button "B"
put line 1 of the colors of button "B"
put "[" & line 2 of the colors of button "B" & "]"
put line 8 of the colors of button "B"
put the number of lines of the effective colors of button "B"
put "[" & line 2 of the effective colors of button "B" & "]" is not "[]"
"##;
    assert_eq!(run(script), vec!["8", "red", "[]", "#00FF00", "8", "true"]);
}

#[test]
fn setting_the_colors_leaves_empty_lines_alone() {
    // CLR-6: an empty line leaves that color as it is; the colors of one
    // object copy to another; a bad line is an error and changes nothing;
    // more than eight lines is an error.
    let script = r#"
create button "A"
set the hiliteColor of button "A" to "gray"
set the colors of button "A" to "blue" & return & return & "yellow"
put the foreColor of button "A" && the hiliteColor of button "A"
set the backColor of button "A" to "white"
set the colors of button "A" to return & "black"
put the foreColor of button "A" && the backColor of button "A"
create button "C"
set the colors of button "C" to the colors of button "A"
put the colors of button "C" is the colors of button "A"
try
  set the colors of button "C" to "green" & return & "nonsense"
catch e
  put "refused" && the foreColor of button "C"
end try
try
  set the colors of button "C" to "red" & return & "1" & return & "2" & return & "3" & return & "4" & return & "5" & return & "6" & return & "7" & return & "8"
catch e
  put "refused" && the foreColor of button "C"
end try
"#;
    assert_eq!(
        run(script),
        vec![
            "blue yellow",
            "blue black",
            "true",
            "refused blue",
            "refused blue"
        ]
    );
}

// ----- the colors of scripts (IDE-8) ------------------------------------------

/// Each colored piece of a script, as `kind:text`.
fn colored(script: &str) -> Vec<String> {
    let chars: Vec<char> = script.chars().collect();
    crate::script_colors::words(script)
        .iter()
        .map(|p| {
            let text: String = chars[p.start..p.start + p.len].iter().collect();
            format!("{}:{text}", p.kind.name())
        })
        .collect()
}

#[test]
fn a_scripts_words_are_told_apart() {
    assert_eq!(
        colored("on mouseUp pWhich -- go\n  put the width of me & \"é\" into tWide\n  if tWide > 3.5 then doIt round(tWide), empty\nend mouseUp"),
        [
            "keyword:on", "message:mouseUp", "variable:pWhich", "comment:-- go",
            "command:put", "property:width", "object:me", "string:\"é\"", "variable:tWide",
            "keyword:if", "variable:tWide", "number:3.5", "keyword:then", "message:doIt",
            "function:round", "variable:tWide", "constant:empty",
            "keyword:end", "message:mouseUp",
        ]
    );
}

#[test]
fn comments_of_every_form_are_found() {
    assert_eq!(
        colored("put 1 /* a\nb */ + 2 # c\nput \\ -- d\n 3 // e"),
        [
            "command:put",
            "number:1",
            "comment:/* a",
            "comment:b */",
            "number:2",
            "comment:# c",
            "command:put",
            "comment:-- d",
            "number:3",
            "comment:// e",
        ]
    );
}

#[test]
fn a_script_half_typed_still_has_its_colors() {
    assert_eq!(
        colored("put \"no end\nbeep ' 2\n/* open"),
        [
            "command:put",
            "string:\"no end",
            "command:beep",
            "number:2",
            "comment:/* open"
        ]
    );
    assert!(colored("").is_empty());
}

#[test]
fn the_standard_script_colors_can_be_read_in_light_and_dark() {
    // At least 4.5 to 1 against a field's surface, the usual measure (WCAG)
    // for text.
    fn light_of(hex: &str) -> f64 {
        let part = |i: usize| {
            let v = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5)
    }
    let set = crate::script_colors::ColorSet::parse("").unwrap();
    let look = crate::theme::Look::builtin(false);
    for dark in [false, true] {
        let surface = light_of(look.color(crate::theme::Role::FieldSurface, dark));
        for (kind, color) in set.colors(dark).filter(|(_, c)| !c.is_empty()) {
            let c = light_of(color);
            let ratio = (c.max(surface) + 0.05) / (c.min(surface) + 0.05);
            assert!(ratio >= 4.5, "{kind} dark={dark}: {ratio:.1}");
        }
    }
}

#[test]
fn a_color_set_is_plain_text_and_says_what_is_wrong_with_it() {
    use crate::script_colors::ColorSet;
    let set = ColorSet::parse("-- mine\nname, Mine\ncomment, red\nstring, #00ff00, none").unwrap();
    let get = |dark, kind| {
        set.colors(dark)
            .find(|(k, _)| *k == kind)
            .unwrap()
            .1
            .to_string()
    };
    assert_eq!(get(false, "comment"), get(true, "comment"));
    assert_eq!(get(false, "string"), "#00FF00");
    assert_eq!(get(true, "string"), "");
    // Left out: the standard one's.
    assert_eq!(get(false, "keyword"), "#7A1FA2");
    let e = run_err("set the xtScriptColors to \"comment, red\" & return & \"words, blue\"");
    assert!(
        e.message.contains("Line 2") && e.message.contains("words"),
        "{}",
        e.message
    );
    let e = run_err("set the xtScriptColors of this stack to \"comment, reddish\"");
    assert!(e.message.contains("isn't a color"), "{}", e.message);
}

#[test]
fn a_field_of_script_is_drawn_with_its_stacks_color_set() {
    let colors = |more: &str| {
        let mut interp = Interpreter::new();
        let mut host = Capture::default();
        let script =
            format!("create field \"F\"\nset the xtColorScript of field \"F\" to true\n{more}");
        interp.run_source(&script, &mut host).unwrap();
        let view = interp.view().unwrap();
        crate::json::to_json(&view, crate::json::Layout::Minified, None)
    };
    assert!(colors("").contains("\"keyword\":\"#7A1FA2\""));
    assert!(colors("set the stackAppearance of this stack to \"dark\"")
        .contains("\"keyword\":\"#D69CF0\""));
    assert!(colors("set the xtScriptColors to \"keyword, #010203\"")
        .contains("\"keyword\":\"#010203\""));
    assert!(colors("set the xtScriptColors to \"keyword, #010203\"\nset the xtScriptColors of this stack to \"keyword, #040506\"").contains("\"keyword\":\"#040506\""));
    // The text itself is untouched, and the standard set is there to copy.
    assert_eq!(
        run("put word 1 to 2 of line 6 of the xtScriptColors"),
        ["name, Standard"]
    );
}

#[test]
fn the_ides_color_sets_can_be_used_and_listed() {
    // IDE-8: each of the IDE's own reads without a mistake, and the Script
    // Editor's menu checks the one in use.
    let out = run("edit the script of this card
put line 5 to 7 of the text of button \"View\" of stack \"Script Editor\"
xtUseScriptColors \"High Contrast\"
put line 5 to 7 of the text of button \"View\" of stack \"Script Editor\"
put line 1 of the xtScriptColors
xtUseScriptColors \"Plain\"
put the number of lines of the xtScriptColors
xtPickScriptColors \"Standard\"
put line 5 of the text of button \"View\" of stack \"Script Editor\"");
    assert_eq!(
        out,
        [
            "!cStandard\nHigh Contrast\nPlain",
            "Standard\n!cHigh Contrast\nPlain",
            "name, High Contrast",
            "11",
            "!cStandard"
        ]
    );
}

// ----- graphic effects (FX-1 to FX-3) -----------------------------------------

#[test]
fn an_effect_gets_every_setting_and_its_color_as_numbers() {
    // Observed in OXT-Beyond 2026-12-17: one key brings OXT's defaults, the
    // color reads back as numbers, a number out of range is brought in,
    // and empty takes the effect away.
    let script = r##"
create button "B"
set the dropShadow["color"] of button "B" to "red"
put the dropShadow["color"] of button "B"
put the dropShadow["angle"] of button "B" & "," & the dropShadow["distance"] of button "B" & "," & the dropShadow["knockout"] of button "B"
put the number of lines of the keys of the dropShadow of button "B"
set the innerGlow["Opacity"] of button "B" to 999
put the innerGlow["opacity"] of button "B" & "," & the innerGlow["source"] of button "B" & "," & the innerGlow["color"] of button "B"
put the number of lines of the keys of the colorOverlay of button "B"
set the dropShadow of button "B" to empty
put "[" & the keys of the dropShadow of button "B" & "]"
create graphic "G"
set the outerGlow["size"] of graphic "G" to 12
put the outerGlow["size"] of graphic "G" & "," & the outerGlow["range"] of graphic "G"
"##;
    assert_eq!(
        run(script),
        vec![
            "255,0,0",
            "60,5,true",
            "9",
            "255,edge,0,0,0",
            "0",
            "[]",
            "12,255"
        ]
    );
    assert!(run_err(
        "create button \"B\"\nset the dropShadow[\"color\"] of button \"B\" to \"nonsense\""
    )
    .to_string()
    .contains("isn't a color"));
    assert!(run_err(
        "create button \"B\"\nset the dropShadow[\"size\"] of button \"B\" to \"big\""
    )
    .to_string()
    .contains("is a number"));
}

// ----- gradients (GRD-1 to GRD-4) ---------------------------------------------

#[test]
fn a_gradient_gets_every_setting_placed_in_its_rect() {
    // Observed in OXT-Beyond 2026-12-17: one key brings the rest, the
    // points placed in the rect; stops are written with five decimals; the
    // points move and stretch with the rect; a button has no fillGradient.
    let script = r##"
create graphic "G"
set the rect of graphic "G" to 64,64,192,192
set the fillGradient["type"] of graphic "G" to "Radial"
put the fillGradient["type"] of graphic "G" & "|" & the fillGradient["from"] of graphic "G" & "|" & the fillGradient["to"] of graphic "G" & "|" & the fillGradient["via"] of graphic "G"
put the number of lines of the keys of the fillGradient of graphic "G"
set the fillGradient["ramp"] of graphic "G" to "0,255,0,0" & return & "0.5,0,255,0,128"
put line 2 of the fillGradient["ramp"] of graphic "G"
set the rect of graphic "G" to 100,100,356,228
put the fillGradient["from"] of graphic "G" & "|" & the fillGradient["to"] of graphic "G" & "|" & the fillGradient["via"] of graphic "G"
put the backGradient["type"] of graphic "G"
set the foreGradient["repeat"] of graphic "G" to 300
put the strokeGradient["repeat"] of graphic "G"
set the fillGradient of graphic "G" to empty
put "[" & the keys of the fillGradient of graphic "G" & "]"
create button "B"
set the backGradient["type"] of button "B" to "diamond"
put the backGradient["type"] of button "B"
set the backGradient["mirror"] of this card to true
put the backGradient["mirror"] of this card
"##;
    assert_eq!(
        run(script),
        vec![
            "radial|128,128|176,128|128,176",
            "9",
            "0.50000,0,255,0,128",
            "228,164|324,164|228,212",
            "radial",
            "255",
            "[]",
            "diamond",
            "true"
        ]
    );
    for (bad, says) in [
        (
            "set the fillGradient[\"type\"] of button 1 to \"linear\"",
            "Only a graphic",
        ),
        (
            "set the backGradient[\"type\"] of button 1 to \"bogus\"",
            "sqrtxy",
        ),
        (
            "set the backGradient[\"from\"] of button 1 to \"10\"",
            "a point",
        ),
        (
            "set the backGradient[\"ramp\"] of button 1 to \"0,red\"",
            "gradient stop",
        ),
        (
            "set the backGradient[\"wrap\"] of button 1 to \"maybe\"",
            "true or false",
        ),
    ] {
        let err = run_err(&format!("create button \"B\"\n{bad}")).to_string();
        assert!(err.contains(says), "{bad}: {err}");
    }
}

#[test]
fn a_template_gives_new_objects_its_gradient_and_effects() {
    // GRD-8: an array property set on a template (TPL-3) goes to the
    // objects made from it, its points placed in their rect.
    let script = r##"
set the fillGradient["ramp"] of the templateGraphic to "0,255,0,0,255" & return & "1,0,0,255,255"
set the dropShadow["size"] of the templateGraphic to 9
create graphic "g"
set the rect of graphic "g" to 200,200,300,260
put the fillGradient["ramp"] of graphic "g"
put the fillGradient["from"] of graphic "g"
put the dropShadow["size"] of graphic "g"
reset the templateGraphic
create graphic "h"
put the keys of the fillGradient of graphic "h" is empty
"##;
    assert_eq!(
        run(script),
        vec![
            "0.00000,255,0,0,255\n1.00000,0,0,255,255",
            "250,230",
            "9",
            "true"
        ]
    );
}

// ----- patterns (PAT-1 to PAT-3) ------------------------------------------------

#[test]
fn a_pattern_takes_the_place_of_its_color() {
    // With what OXT-Beyond does (observed 2026-12-20).
    let out = run("create graphic \"G\"
put \"[\" & the backgroundPattern of graphic \"G\" & \"]\" && the number of lines of the patterns of graphic \"G\"
repeat for each item n in \"5,0,-3,999999,2.5\"
  set the backPattern of graphic \"G\" to n
  put the fillPat of graphic \"G\" & comma after tAll
end repeat
put tAll
set the backColor of graphic \"G\" to \"red\"
put \"[\" & the backPattern of graphic \"G\" & \"]\"
set the backPattern of graphic \"G\" to empty
put the backColor of graphic \"G\"
set the backPattern of graphic \"G\" to 1234
put \"[\" & the backColor of graphic \"G\" & \"]\"
set the backColor of graphic \"G\" to empty
put the backPattern of graphic \"G\"
set the textPattern of graphic \"G\" to 8
set the patterns of graphic \"G\" to empty & return & 7
put the forePattern of graphic \"G\" && the backPattern of graphic \"G\"
try
  set the backPattern of graphic \"G\" to \"x\"
catch e
  put e
end try
create button \"B\"
set the backPattern of this stack to 1234
set the backColor of this card to \"red\"
put \"[\" & the backPattern of button \"B\" & \"]\" && the effective backPattern of button \"B\" && the effective backColor of button \"B\" && line 2 of the effective patterns of button \"B\"");
    assert_eq!(
        out,
        [
            "[] 7",
            "5,,,999999,3,",
            "[]",
            "red",
            "[]",
            "1234",
            "8 7",
            "A pattern is the id of an image, not \"x\"",
            "[] 1234 red 1234",
        ]
    );
}

// ----- the effective value of any property (EFF-1 to EFF-6) -------------------
// As OXT-Beyond gives them (observed 2026-12-23; CLEANROOM.md).

#[test]
fn the_text_font_and_size_inherit_from_groups_the_card_and_the_stack() {
    // EFF-2. A graphic has no textSize of its own, so it inherits one too;
    // so does a button, which starts with none (EFF-7, as in OpenXTalk).
    let script = r#"
set the textFont of this stack to "Courier"
set the textSize of this stack to 18
create group "G"
create button "B" in group "G"
create graphic "Gr" in group "G"
put the effective textFont of button "B"
put the effective textFont of graphic "Gr" && the effective textSize of graphic "Gr"
set the textFont of this card to "Monaco"
put the effective textFont of button "B"
set the textFont of group "G" to "Times"
put the effective textFont of button "B"
set the textFont of button "B" to "Helvetica"
put the effective textFont of button "B"
put the effective textSize of button "B"
"#;
    assert_eq!(
        run(script),
        vec![
            "Courier",
            "Courier 18",
            "Monaco",
            "Times",
            "Helvetica",
            "18"
        ]
    );
}

#[test]
fn buttons_and_fields_start_with_no_text_font_or_size_and_inherit_them() {
    // EFF-7 (maintainer, 2026-12-23): as in OXT-Beyond (observed
    // 2026-12-23), every kind starts with an empty textFont, textSize,
    // textStyle, and textHeight, so a stack's or a group's carries down.
    // A field's textHeight follows the size it inherits (TBL-4); a size a
    // script or an import set is kept.
    let script = r#"
create button "B"
create field "F"
put "[" & the textSize of button "B" & "][" & the textFont of button "B" & "][" & the textSize of field "F" & "][" & the textFont of field "F" & "]"
put the effective textSize of button "B" && the effective textSize of field "F"
set the textSize of this stack to 18
set the textFont of this stack to "Courier"
put the effective textSize of field "F" && the effective textFont of field "F" && the textHeight of field "F" && the effective textHeight of field "F"
set the textSize of button "B" to 12
put the textSize of button "B" && the effective textSize of button "B"
"#;
    assert_eq!(
        run(script),
        vec!["[][][][]", "12 12", "18 Courier 24 24", "12 12"]
    );
}

#[test]
fn with_nothing_set_the_font_is_empty_and_the_size_twelve() {
    // EFF-2: the size the page draws with when nothing sets one.
    let script = r#"
create graphic "Gr"
put "[" & the effective textFont of graphic "Gr" & "]" && the effective textSize of graphic "Gr"
"#;
    assert_eq!(run(script), vec!["[] 12"]);
}

#[test]
fn the_text_style_does_not_inherit() {
    // EFF-3: OpenXTalk's quirk (docs/oxt-quirks.md): plain, whatever its
    // group, card, or stack says.
    let script = r#"
create group "G"
create button "B" in group "G"
set the textStyle of group "G" to "bold"
set the textStyle of this card to "italic"
set the textStyle of this stack to "underline"
put the effective textStyle of button "B"
set the textStyle of button "B" to "bold,italic"
put the effective textStyle of button "B"
"#;
    assert_eq!(run(script), vec!["plain", "bold,italic"]);
}

#[test]
fn the_effective_text_height_is_four_thirds_of_the_size() {
    // EFF-4: rounded down, as OXT gives 12 for 9 points, 13 for 10, 17 for
    // 13, 18 for 14, and 24 for 18; a textHeight that was set is kept.
    let script = r#"
create graphic "Gr"
repeat for each item s in "9,10,13,14,18,36"
  set the textSize of graphic "Gr" to s
  put the effective textHeight of graphic "Gr" & " " after out
end repeat
put out
create field "F"
set the textSize of field "F" to 18
set the textHeight of field "F" to 30
put the effective textHeight of field "F"
"#;
    assert_eq!(run(script), vec!["12 13 17 18 24 48 ", "30"]);
}

#[test]
fn the_effective_visible_looks_at_the_groups() {
    // EFF-5: hidden when it or a group it is in is hidden.
    let script = r#"
create group "G"
create button "B" in group "G"
hide group "G"
put the visible of button "B" && the effective visible of button "B"
show group "G"
put the effective visible of button "B"
hide button "B"
put the effective visible of button "B" && the effective invisible of button "B"
"#;
    assert_eq!(run(script), vec!["true false", "true", "false true"]);
}

#[test]
fn any_other_property_gives_its_own_value() {
    // EFF-1: effective works for every property; one that doesn't inherit
    // is its plain value.
    let script = r#"
create button "B"
set the ink of button "B" to "srcOr"
set the blendLevel of button "B" to 40
set the lockLocation of button "B" to true
put the effective ink of button "B" && the effective blendLevel of button "B"
put the effective lockLocation of button "B" && the effective showName of button "B"
put the effective layer of button "B" && the effective enabled of button "B"
"#;
    assert_eq!(run(script), vec!["srcOr 40", "true true", "1 true"]);
}

#[test]
fn a_chunk_s_effective_style_comes_from_its_run_then_its_field() {
    // EFF-6. The font of a single run is OpenXTalk's quirk: the field's
    // (docs/oxt-quirks.md); a range whose runs differ is mixed.
    let script = r#"
set the textFont of this stack to "Courier"
create field "F"
set the textSize of field "F" to 20
set the foreColor of field "F" to "green"
put "one two three four" into field "F"
set the textFont of word 2 of field "F" to "Times"
set the textColor of char 3 of field "F" to "blue"
set the textStyle of word 3 of field "F" to "bold"
set the textSize of word 4 of field "F" to 30
put the textFont of word 2 of field "F" && the effective textFont of word 2 of field "F"
put the effective textFont of word 1 of field "F" && the effective textSize of word 1 of field "F"
put the effective textSize of word 4 of field "F"
put the effective textColor of char 3 of field "F" && the effective textColor of char 1 of field "F"
put the effective textStyle of word 3 of field "F" && the effective textStyle of word 1 of field "F"
put the effective textFont of word 1 to 2 of field "F"
"#;
    assert_eq!(
        run(script),
        vec![
            "Times Courier",
            "Courier 20",
            "30",
            // A run's own color as `r,g,b`, as OXT gives it (THM-7); the
            // field's, set by the script, as written.
            "0,0,255 green",
            "bold plain",
            "mixed"
        ]
    );
}

#[test]
fn the_effective_patterns_list_the_eight_used() {
    // EFF-1 with PAT-2: the eight patterns, set or inherited.
    let script = r#"
create button "B"
set the backPattern of this card to 3
put "[" & line 1 of the effective patterns of button "B" & "]" && line 2 of the effective patterns of button "B"
"#;
    assert_eq!(run(script), vec!["[] 3"]);
}
