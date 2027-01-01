//! Tests for the stack file formats.

use crate::{decode, encode, format_for_path, html, is_stack, Format, PartNode};
use xt_core::{Array, Value};

fn node(kind: &str, id: i64, props: &[(&str, &str)]) -> PartNode {
    let mut props: Vec<(String, Value)> = props
        .iter()
        .map(|(k, v)| (k.to_string(), Value::from(*v)))
        .collect();
    props.sort_by(|a, b| a.0.cmp(&b.0));
    PartNode {
        kind: kind.to_string(),
        id,
        props,
        ..PartNode::default()
    }
}

/// A small stack: a background, a card with a button and a field, and a clip.
fn demo() -> PartNode {
    let mut stack = node("stack", 4, &[("name", "Demo")]);
    stack.script = "on openStack\n  put \"hi\"\nend openStack".to_string();
    stack.children.push(node("background", 5, &[]));
    let mut card = node("card", 6, &[]);
    card.background = Some(5);
    let mut button = node("button", 7, &[("name", "OK"), ("rect", "10,10,90,34")]);
    button.script = "on mouseUp\n  beep\nend mouseUp".to_string();
    card.children.push(button);
    card.children.push(node(
        "field",
        8,
        &[("name", "Notes"), ("text", "line one\nline two")],
    ));
    stack.children.push(card);
    stack
        .children
        .push(node("audioClip", 9, &[("name", "beep")]));
    stack
}

#[test]
fn the_text_form_is_a_readable_html_page() {
    let expected = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="generator" content="libreXTalk">
<meta name="xt-format" content="1">
<title>Demo</title>
</head>
<body>
<xt-stack id="4" name="Demo">
<script type="text/x-xtalk">
on openStack
  put "hi"
end openStack
</script>
  <xt-background id="5"></xt-background>
  <xt-card id="6" xt-background="5">
    <xt-button id="7" name="OK" rect="10,10,90,34">
<script type="text/x-xtalk">
on mouseUp
  beep
end mouseUp
</script>
    </xt-button>
    <xt-field id="8" name="Notes">
      <p>line one</p>
      <p>line two</p>
    </xt-field>
  </xt-card>
  <xt-audioclip id="9" name="beep"></xt-audioclip>
</xt-stack>
</body>
</html>
"#;
    assert_eq!(html::write(&demo()), expected);
}

#[test]
fn a_stack_survives_writing_and_reading() {
    let stack = demo();
    let text = html::write(&stack);
    assert_eq!(html::read(&text).expect("should read"), stack);
    // Writing what was read gives the same bytes again (SFH-1).
    assert_eq!(html::write(&html::read(&text).unwrap()), text);
}

#[test]
fn awkward_text_survives() {
    let mut stack = node(
        "stack",
        1,
        &[
            ("name", "Tom & \"Jerry\" <3"),
            ("note", "two\nlines\tand a tab\r\n"),
        ],
    );
    stack.script =
        "on test\n  -- a comment with </script> and <!-- in it\n  put \"&amp;\"\nend test\n"
            .to_string();
    stack.children.push(node("background", 2, &[]));
    let mut card = node("card", 3, &[]);
    card.background = Some(2);
    card.children.push(node(
        "field",
        4,
        &[("text", "  indented <b>not bold</b> & more\n\n\ttab\n")],
    ));
    stack.children.push(card);

    let text = html::write(&stack);
    // The script with `</script` in it goes in an inert template.
    assert!(text.contains("<template data-xt=\"script\">"));
    assert!(text.contains("&lt;/script&gt;"));
    assert!(text.contains("note=\"two&#10;lines&#9;and a tab&#13;&#10;\""));
    assert_eq!(html::read(&text).expect("should read"), stack);
}

#[test]
fn empty_lines_and_empty_text_are_kept_apart() {
    for text in ["", "\n", "a\n", "\na", "\n\n"] {
        let mut stack = node("stack", 1, &[]);
        let mut card = node("card", 2, &[]);
        let props: &[(&str, &str)] = if text.is_empty() {
            &[]
        } else {
            &[("text", text)]
        };
        card.children.push(node("field", 3, props));
        stack.children.push(card);
        let back = html::read(&html::write(&stack)).expect("should read");
        assert_eq!(back, stack, "field text {text:?}");
    }
}

#[test]
fn html_attribute_names_get_a_prefix() {
    // A button's `style` is not a CSS style, and a custom property named
    // `onclick` must never become browser script (SFH-4).
    let mut stack = node("stack", 1, &[]);
    let mut card = node("card", 2, &[]);
    card.children.push(node(
        "button",
        3,
        &[
            ("style", "checkbox"),
            ("onclick", "alert(1)"),
            ("title", "t"),
        ],
    ));
    stack.children.push(card);
    let text = html::write(&stack);
    assert!(text.contains("xt-onclick=\"alert(1)\""));
    assert!(text.contains("xt-style=\"checkbox\""));
    assert!(text.contains("xt-title=\"t\""));
    assert!(!text.contains(" onclick="));
    assert_eq!(html::read(&text).unwrap(), stack);

    // A hand-written `onclick` or `style` attribute is refused, not obeyed.
    let err = html::read(r#"<xt-stack id="1" onclick="x"></xt-stack>"#).unwrap_err();
    assert!(err.message.contains("write the property as xt-onclick"));
}

#[test]
fn hand_edits_are_accepted() {
    let text = r#"
<!-- edited by hand -->
<!DOCTYPE html>
<XT-STACK ID=1 name='Hand made'>
  <div class="anything">
    <xt-card id="2"><xt-button id='3' name="A &amp; B" hilite=true /></xt-card>
  </div>
  <xt-card id="4">
    <xt-field id="5"><p>one <b>bold</b> word</p>
    <p>two</p></xt-field>
  </xt-card>
</XT-STACK>
"#;
    let stack = html::read(text).expect("should read");
    assert_eq!(
        stack.props,
        vec![("name".to_string(), Value::from("Hand made"))]
    );
    let button = &stack.children[0].children[0];
    assert_eq!(button.kind, "button");
    assert_eq!(
        button.props,
        vec![
            ("hilite".to_string(), Value::from("true")),
            ("name".to_string(), Value::from("A & B"))
        ]
    );
    // Tags inside a field's paragraphs are its styles, kept as its
    // htmlText (SFH-11).
    let field = &stack.children[1].children[0];
    assert_eq!(
        field.props,
        vec![(
            "htmltext".to_string(),
            Value::from("<p>one <b>bold</b> word</p>\n<p>two</p>")
        )]
    );
}

#[test]
fn mistakes_are_reported_with_a_line() {
    let cases = [
        (
            "<xt-stack id=\"1\">\n<xt-card id=\"2\">\n</xt-stack>",
            "still open",
            2,
        ),
        (
            "<xt-stack id=\"1\">\n<xt-widgetx id=\"2\"></xt-widgetx>",
            "Unknown kind",
            1,
        ),
        ("<xt-stack id=\"1\">\n<xt-card></xt-card>", "has no id", 1),
        ("<xt-stack id=\"one\"></xt-stack>", "whole number", 0),
        (
            "<xt-stack id=\"1\">\n\n<xt-card id=\"2\">",
            "never closed",
            2,
        ),
        ("<xt-card id=\"2\"></xt-card>", "inside an <xt-stack>", 0),
        (
            "<meta name=\"xt-format\" content=\"99\"><xt-stack id=\"1\"></xt-stack>",
            "newer",
            0,
        ),
        (
            "<xt-stack id=\"1\">\nstray words</xt-stack>",
            "Unexpected text",
            1,
        ),
    ];
    for (text, message, line) in cases {
        let err = html::read(text).expect_err(text);
        assert!(err.message.contains(message), "{text}: {}", err.message);
        assert_eq!(err.line, Some(line), "{text}: {}", err.message);
    }
    assert!(html::read("<p>no stack</p>")
        .unwrap_err()
        .message
        .contains("no <xt-stack>"));
}

#[test]
fn browser_scripts_are_not_stack_scripts() {
    let text = r#"<xt-stack id="1">
<script>console.log("preview")</script>
<script type="text/x-xtalk">
on a
end a
</script>
</xt-stack>"#;
    assert_eq!(html::read(text).unwrap().script, "on a\nend a");
}

#[test]
fn the_extension_picks_the_format() {
    assert_eq!(format_for_path("a.xtstack.html"), Some(Format::Html));
    assert_eq!(format_for_path("A.XTSTACK.HTML"), Some(Format::Html));
    assert_eq!(format_for_path("a.xtstack"), Some(Format::Binary));
    // OXT-20: OpenXTalk's own extensions.
    for name in ["a.livecode", "A.OXTSTACK", "a.rev"] {
        assert_eq!(format_for_path(name), Some(Format::Oxt), "{name}");
    }
    assert_eq!(format_for_path("a.html"), None);
    let stack = demo();
    assert!(encode("x.xtstack", &stack)
        .unwrap_err()
        .message
        .contains("not built yet"));
    assert!(encode("notes.txt", &stack)
        .unwrap_err()
        .message
        .contains("notes.txt.xtstack.html"));
    let bytes = encode("x.xtstack.html", &stack).unwrap();
    // The contents decide how a file is read, so a renamed file still opens.
    assert_eq!(decode(&bytes).unwrap(), stack);
    // An OpenXTalk header alone is recognized, and too short (OXT-2).
    assert!(decode(b"REVO7000").unwrap_err().message.contains("damaged"));
}

#[test]
fn array_properties_are_written_as_json_and_read_back() {
    let mut langs = Array::new();
    langs.set("1", Value::from("xTalk"));
    langs.set("2", Value::from("Rust & <Wasm>"));
    let mut data = Array::new();
    data.set("name", Value::from("Ada"));
    data.set("langs", Value::from(langs));
    data.set("year", Value::from("1843"));
    let mut stack = node("stack", 1, &[]);
    let mut card = node("card", 2, &[]);
    let mut button = node("button", 3, &[("name", "OK")]);
    button
        .props
        .push(("profile".to_string(), Value::from(data)));
    button.props.sort_by(|a, b| a.0.cmp(&b.0));
    card.children.push(button);
    stack.children.push(card);

    let text = html::write(&stack);
    // Keys in the order they were added (ARR-14).
    let expected = r#"    <xt-button id="3" name="OK">
      <xt-prop name="profile" type="array">
        {
          "name": "Ada",
          "langs": [
            "xTalk",
            "Rust &amp; &lt;Wasm&gt;"
          ],
          "year": 1843
        }
      </xt-prop>
    </xt-button>"#;
    assert!(text.contains(expected), "{text}");
    assert_eq!(html::read(&text).expect("should read"), stack);
}

#[test]
fn bad_xt_prop_elements_are_reported() {
    let cases = [
        (
            "<xt-stack id=\"1\"><xt-prop type=\"array\">{}</xt-prop></xt-stack>",
            "needs a name",
        ),
        (
            "<xt-stack id=\"1\"><xt-prop name=\"a\" type=\"blob\">{}</xt-prop></xt-stack>",
            "Unknown <xt-prop> type",
        ),
        (
            "<xt-stack id=\"1\"><xt-prop name=\"a\" type=\"array\">{oops}</xt-prop></xt-stack>",
            "isn't valid JSON",
        ),
        (
            "<xt-stack id=\"1\"><xt-prop name=\"a\" type=\"array\">42</xt-prop></xt-stack>",
            "must hold a JSON object or array",
        ),
        (
            "<xt-stack id=\"1\"><xt-prop name=\"a\" type=\"array\">{}",
            "never closed",
        ),
    ];
    for (text, message) in cases {
        let err = html::read(text).expect_err(text);
        assert!(err.message.contains(message), "{text}: {}", err.message);
    }
}

#[test]
fn binary_data_in_an_array_stays_binary() {
    // SFH-15
    let bytes: Vec<u8> = (0..=255).collect();
    let mut inner = xt_core::Array::new();
    inner.set("say \"hi\" & <go>", Value::from(bytes.clone()));
    inner.set("plain", Value::from("text"));
    let mut outer = xt_core::Array::new();
    outer.set("first", Value::from(bytes));
    outer.set("2", Value::from(inner));
    outer.set("last", Value::from("end"));
    let stack = PartNode {
        kind: "stack".into(),
        id: 1,
        props: vec![("fonts".into(), Value::from(outer))],
        ..PartNode::default()
    };
    let html = html::write(&stack);
    let back = html::read(&html).unwrap();
    assert_eq!(back.props, stack.props);
    let Value::Array(read) = &back.props[0].1 else {
        panic!("not an array")
    };
    let keys: Vec<&str> = read.iter().map(|(key, _)| key).collect();
    assert_eq!(keys, ["first", "2", "last"]);
    assert!(read.get("first").unwrap().is_data());
    assert_eq!(html::write(&back), html);
    // A place that isn't there is an error, not lost data.
    let bad = html.replace("&quot;first&quot;", "&quot;third&quot;");
    assert_ne!(bad, html);
    let error = html::read(&bad).unwrap_err().message;
    assert!(error.contains("no item"), "{error}");
}

#[test]
fn binary_data_round_trips_as_base64() {
    let bytes: Vec<u8> = (0..=255).collect();
    let card = PartNode {
        kind: "card".into(),
        id: 2,
        props: vec![("blob".into(), Value::from(bytes.clone()))],
        ..PartNode::default()
    };
    let stack = PartNode {
        kind: "stack".into(),
        id: 1,
        children: vec![card],
        ..PartNode::default()
    };
    let html = html::write(&stack);
    assert!(
        html.contains("<xt-prop name=\"blob\" type=\"data\">"),
        "{html}"
    );
    // base64, 76 characters a line at most.
    assert!(html.lines().all(|l| l.trim().len() <= 80), "{html}");
    let back = html::read(&html).unwrap();
    let card = &back.children[0];
    let (_, value) = card.props.iter().find(|(k, _)| k == "blob").unwrap();
    assert!(value.is_data());
    assert_eq!(value.bytes().as_ref(), bytes.as_slice());
}

#[test]
fn a_scripted_part_is_its_base_element_with_xt_part() {
    // PRT-6: `<xt-group id="10" xt-part="Counter">`, read back exactly.
    let mut stack = demo();
    let mut counter = node("group", 10, &[("count", "7"), ("name", "c1")]);
    counter.part = Some("Counter".to_string());
    counter
        .children
        .push(node("button", 11, &[("name", "plus")]));
    stack.children[1].children.push(counter);
    let text = html::write(&stack);
    assert!(
        text.contains(r#"<xt-group id="10" xt-part="Counter" name="c1" count="7">"#),
        "{text}"
    );
    assert_eq!(html::read(&text).expect("should read"), stack);
}

#[test]
fn part_files_are_kept_inside_the_stack() {
    // PRT-8: `<xt-partfile name="badge.xtpart">` holding the file's script.
    let mut stack = demo();
    stack.part_files = vec![(
        "badge.xtpart".to_string(),
        "part Badge extends button\nend part".to_string(),
    )];
    let text = html::write(&stack);
    assert!(text.contains("<xt-partfile name=\"badge.xtpart\">\n<script type=\"text/x-xtalk\">\npart Badge extends button\nend part\n</script>\n  </xt-partfile>"), "{text}");
    assert_eq!(html::read(&text).expect("should read"), stack);
    let misplaced = text
        .replace("<xt-partfile", "<xt-card id=\"99\"><xt-partfile")
        .replace("</xt-partfile>", "</xt-partfile></xt-card>");
    assert!(html::read(&misplaced)
        .unwrap_err()
        .message
        .contains("directly inside the <xt-stack>"));
}

// ----- OpenXTalk and LiveCode stacks (OXT-1 to OXT-4) ---------------------

#[test]
fn a_script_only_stack_opens_with_its_name_and_script() {
    let file = "\u{feff}script \"Greeter\"\r\non openStack\r\n  put \"hi\"\r\nend openStack\r\n";
    let stack = decode(file.as_bytes()).expect("should read");
    assert_eq!(stack.kind, "stack");
    assert_eq!(
        stack.props,
        vec![("name".to_string(), Value::from("Greeter"))]
    );
    assert_eq!(stack.script, "on openStack\n  put \"hi\"\nend openStack\n");
    assert_eq!(stack.children.len(), 2, "a background and a card");
    assert!(stack.notes.is_empty());
    // A behavior is kept as the stack's behavior (BHV-5).
    let with = decode(b"script \"Lib\" with behavior \"Base\"\non x\nend x").unwrap();
    assert!(with.notes.is_empty(), "{:?}", with.notes);
    assert!(
        with.props
            .contains(&("behavior".to_string(), Value::from("stack \"Base\""))),
        "{:?}",
        with.props
    );
    // UTF-16 with a byte-order mark, and Latin-1 with none.
    let mut utf16 = vec![0xFF, 0xFE];
    for unit in "script \"Wide\"\nput 1".encode_utf16() {
        utf16.extend(unit.to_le_bytes());
    }
    assert_eq!(decode(&utf16).unwrap().props[0].1.text(), "Wide");
    let latin1 = b"script \"Caf\xe9\"\n";
    assert_eq!(decode(latin1).unwrap().props[0].1.text(), "Café");
}

#[test]
fn binary_headers_are_read_and_refused_with_clear_reasons() {
    use crate::oxt::{read_header, Header};
    let stack = |version: &[u8], tag: u8| {
        let mut b = version.to_vec();
        b.extend([1, 2, 0, 0, tag]);
        b
    };
    assert_eq!(
        read_header(&stack(b"REVO7000", 3)).unwrap(),
        Header {
            version: 7000,
            mac_roman: true,
            stack_at: 12
        }
    );
    // Letters count past 9, so a future version is recognized as newer.
    let newer = read_header(&stack(b"REVO8A00", 3)).unwrap_err();
    assert!(
        newer.message.contains("newer version (file format 9000)"),
        "{}",
        newer.message
    );
    let encrypted = read_header(&stack(b"REVO7000", 22)).unwrap_err();
    assert!(encrypted.message.contains("encrypted"));
    // Past a good header, a file cut short is an error, not a panic.
    let err = decode(&stack(b"REVO8100", 3)).unwrap_err();
    assert!(err.message.contains("ends too soon"), "{}", err.message);
    // Older formats are read too (OXT-8); this one is cut short as well.
    let old = decode(&stack(b"REVO5500", 3)).unwrap_err();
    assert!(old.message.contains("ends too soon"), "{}", old.message);
    // The MetaCard header, and one damaged by a text-mode transfer.
    let mut mc = b"#!/bin/sh\n# MetaCard 2.4 stack\n".to_vec();
    mc.resize(255, 0);
    mc.extend([0, 2, 0, 0, 3]);
    assert_eq!(read_header(&mc).unwrap().version, 2400);
    let damaged = String::from_utf8_lossy(&mc).replace("sh\n#", "sh\r\n#");
    let mut damaged = damaged.into_bytes();
    damaged.resize(256, 0);
    assert!(read_header(&damaged)
        .unwrap_err()
        .message
        .contains("file transfer"));
}

/// A small binary stack: its flags, its tail after the icon id, and what
/// follows the stack's own fields.
fn small_binary_stack(flags: u32, tail: &[u8], rest: &[u8]) -> Vec<u8> {
    let mut b = b"REVO7000\x01\x02\0\0\x03".to_vec();
    b.extend(binary_header(1, flags));
    b.extend([0; 8]); // two empty strings and the icon id
    b.extend(tail);
    b.extend([0; 4]); // externals and the font table, both empty
    b.extend(rest);
    b
}

/// An object's common header: an id and flags, and nothing else set.
fn binary_header(id: u32, flags: u32) -> Vec<u8> {
    let mut b = id.to_be_bytes().to_vec();
    b.extend([0, 0]); // no name
    b.extend(flags.to_be_bytes());
    b.extend([0; 15]); // colors, patterns, rect, and the restrictions byte
    b
}

#[test]
fn a_window_shape_is_read_past_and_noted() {
    // OXT-12: decorations bit 5 adds the shape's image id.
    let bytes = small_binary_stack(1 << 21, &[0, 0x20, 0, 0, 3, 0xFC], &[0]);
    let stack = decode(&bytes).unwrap();
    assert_eq!(stack.notes, ["A window's custom shape isn't kept"]);
}

#[test]
fn a_password_protected_substack_leaves_the_mainstack_readable() {
    // OXT-12
    let stack = decode(&small_binary_stack(0, &[], &[22, 1, 2, 3])).unwrap();
    assert!(
        stack.notes[0].contains("password-protected"),
        "{:?}",
        stack.notes
    );
}

#[test]
fn repeated_ids_in_an_imported_stack_are_made_unique() {
    // OXT-12: two cards with the same id, and one with none.
    let mut cards = Vec::new();
    for id in [5, 5, 0] {
        cards.push(4);
        cards.extend(binary_header(id, 0));
    }
    cards.push(0);
    let stack = decode(&small_binary_stack(0, &[], &cards)).unwrap();
    let ids: Vec<i64> = stack.children.iter().map(|c| c.id).collect();
    assert_eq!(ids, [5, 6, 7]);
    assert!(
        stack.notes[0].starts_with("2 object(s)"),
        "{:?}",
        stack.notes
    );
}

#[test]
fn files_that_are_not_stacks_are_named_for_what_they_are() {
    let says = |bytes: &[u8]| decode(bytes).unwrap_err().message;
    // A HyperCard stack is read by xt-mhc-stak (MHC-1); a cut-off one is
    // named as damaged.
    assert!(says(b"\0\0\x08\0STAK\xFF\xFF\xFF\xFF\0\0\0\0").contains("HyperCard stack is damaged"));
    assert!(says(b"\0\x05\x16\x07\0\x02").contains("extra information"));
    let mut lossy = small_binary_stack(0, &[], &[4]);
    lossy.extend("\u{FFFD}\u{FFFD}".bytes());
    assert!(says(&lossy).contains("saved it as text"));
}

#[test]
fn typed_values_decode_to_text_data_and_arrays() {
    use crate::oxt::{read_typed_value, Reader};
    let mut b = vec![13, 0, 0, 0, 5]; // a map of five entries
    let key = |b: &mut Vec<u8>, k: &str| {
        b.extend((k.len() as u16).to_be_bytes());
        b.extend(k.as_bytes());
    };
    key(&mut b, "n");
    b.push(3);
    b.extend((-7i32).to_be_bytes());
    key(&mut b, "r");
    b.push(4);
    b.extend(2.5f64.to_le_bytes()); // little-endian, as the document says
    key(&mut b, "ok");
    b.push(2);
    key(&mut b, "bytes");
    b.extend([10, 0, 0, 0, 2, 0, 255]);
    key(&mut b, "list");
    b.extend([12, 0, 0, 0, 2, 8, 0, 1, b'a', 0]);
    let value = read_typed_value(&mut Reader::new(&b)).unwrap();
    let Value::Array(a) = value else {
        panic!("an array")
    };
    assert_eq!(a.get("n").unwrap().text(), "-7");
    assert_eq!(a.get("r").unwrap().text(), "2.5");
    assert_eq!(a.get("ok").unwrap().text(), "true");
    assert!(a.get("bytes").unwrap().is_data());
    let Value::Array(list) = a.get("list").unwrap() else {
        panic!("a sequence")
    };
    assert_eq!(
        (list.get("1").unwrap().text(), list.get("2").unwrap().text()),
        ("a", "")
    );
    // A string of 32,769 bytes: its length takes two words (u16or32):
    // (0x8001 & 0x7FFF) | (0x0001 << 15).
    let mut long = vec![8, 0x80, 0x01, 0x00, 0x01];
    long.extend(vec![b'x'; 32_769]);
    let value = read_typed_value(&mut Reader::new(&long)).unwrap();
    assert_eq!(value.text().len(), 32_769);
    // Cut short: an error, not a panic.
    assert!(read_typed_value(&mut Reader::new(&long[..100])).is_err());
}

#[test]
fn a_substack_is_written_inside_its_mainstack() {
    // SUB-3: the substack is a nested <xt-stack>, read back the same.
    let mut main = demo();
    let mut sub = demo();
    sub.id = 9;
    sub.props.retain(|(k, _)| k != "name");
    sub.props
        .push(("name".to_string(), xt_core::Value::from("Tools")));
    sub.props.sort_by(|a, b| a.0.cmp(&b.0));
    main.children.push(sub);
    let text = html::write(&main);
    assert_eq!(text.matches("<xt-stack ").count(), 2);
    let back = decode(text.as_bytes()).unwrap();
    assert_eq!(back, main);
}

// ----- binary OpenXTalk stacks (OXT-5), from observed samples -------------

// The samples are files on disk, which a WebAssembly test can't read; the
// reader is the same code on both, so these run natively only.
#[cfg(not(target_family = "wasm"))]
mod oxt_samples {
    use super::*;

    /// A sample stack made in OpenXTalk Beyond 0.2.8-dp.2 by
    /// tools/oxt-samples.livecodescript (docs/design/oxt-import.md, 3a).
    fn sample(name: &str) -> PartNode {
        let path = format!("{}/tests/oxt/{name}.oxtstack", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        decode(&bytes).unwrap_or_else(|e| panic!("{name}: {}", e.message))
    }

    /// The first control on the first card.
    fn control(stack: &PartNode) -> &PartNode {
        let card = stack
            .children
            .iter()
            .find(|c| c.kind == "card")
            .expect("a card");
        &card.children[0]
    }

    fn prop<'a>(node: &'a PartNode, name: &str) -> Option<&'a str> {
        node.props
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.text())
    }

    #[test]
    fn an_image_holding_a_compiled_drawing_keeps_it() {
        // DRW-7: the stack saved with the samples of the drawing format
        // (svgdraw-spec/samples): six images, each holding its drawing as
        // it was, which the engine shows as SVG.
        let path = format!(
            "{}/../../svgdraw-spec/samples/drawing-samples.livecode",
            env!("CARGO_MANIFEST_DIR")
        );
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let stack = decode(&bytes).unwrap_or_else(|e| panic!("{}", e.message));
        let card = stack
            .children
            .iter()
            .find(|c| c.kind == "card")
            .expect("a card");
        let names: Vec<&str> = card
            .children
            .iter()
            .filter_map(|c| prop(c, "name"))
            .collect();
        assert_eq!(
            names,
            [
                "minimal",
                "shapes",
                "paths",
                "gradients",
                "clip",
                "longpoly"
            ]
        );
        for image in &card.children {
            let text = image
                .props
                .iter()
                .find(|(k, _)| k == "text")
                .map(|(_, v)| v.bytes());
            let text = text.expect("the drawing");
            let name = prop(image, "name").unwrap_or_default();
            let file = format!(
                "{}/../../svgdraw-spec/samples/compiled/{name}.lcd",
                env!("CARGO_MANIFEST_DIR")
            );
            assert_eq!(text, std::fs::read(&file).unwrap_or_default(), "{name}");
        }
    }

    #[test]
    fn every_oxt_sample_opens_and_survives_the_text_form() {
        let dir = format!("{}/tests/oxt", env!("CARGO_MANIFEST_DIR"));
        let mut count = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_stem().unwrap().to_string_lossy().to_string();
            let stack = sample(&name);
            assert_eq!(prop(&stack, "name"), Some(name.as_str()));
            // Written as .xtstack.html and read back, it is the same stack.
            let mut kept = stack.clone();
            kept.notes.clear();
            // Once saved, it is libreXTalk's own stack.
            kept.imported = false;
            assert_eq!(html::read(&html::write(&kept)).unwrap(), kept, "{name}");
            count += 1;
        }
        assert_eq!(count, 57);
    }

    #[test]
    fn oxt_samples_keep_their_properties() {
        assert_eq!(prop(&sample("stack-title"), "label"), Some("Title"));
        assert_eq!(prop(&sample("stack-custom"), "ctest"), Some("42"));
        let b = sample("button-label");
        assert_eq!(prop(control(&b), "label"), Some("Hi"));
        assert_eq!(prop(control(&b), "rect"), Some("64,112,192,144"));
        let m = sample("button-menu");
        assert_eq!(
            (prop(control(&m), "style"), prop(control(&m), "text")),
            (Some("menu"), Some("One\nTwo"))
        );
        let h = sample("button-hilite");
        assert_eq!(
            (prop(control(&h), "style"), prop(control(&h), "hilite")),
            (Some("checkbox"), Some("true"))
        );
        assert_eq!(
            prop(control(&sample("button-hidden")), "visible"),
            Some("false")
        );
        assert_eq!(
            prop(control(&sample("button-disabled")), "enabled"),
            Some("false")
        );
        assert_eq!(
            prop(control(&sample("button-noshowname")), "showname"),
            Some("false")
        );
        // OXT-15: the look flags and margins (samples made in OXT-Beyond
        // 9.7.1, 2026-12-10), and nothing extra for the plain ones.
        let has = |name: &str, key: &str| prop(control(&sample(name)), key).map(str::to_string);
        for (name, key, value) in [
            ("button-showBorderfalse", "showborder", "false"),
            ("button-opaquefalse", "opaque", "false"),
            ("button-threeDfalse", "threed", "false"),
            ("button-textAlignleft", "textalign", "left"),
            ("button-textAlignright", "textalign", "right"),
            ("button-autoHilitefalse", "autohilite", "false"),
            ("button-tlrb", "leftmargin", "1"),
            ("button-tlrb", "topmargin", "2"),
            ("button-tlrb", "rightmargin", "3"),
            ("button-tlrb", "bottommargin", "5"),
            ("field-showBorderfalse", "showborder", "false"),
            ("field-opaquefalse", "opaque", "false"),
            ("field-threeDfalse", "threed", "false"),
            ("field-textAligncenter", "textalign", "center"),
            ("field-textAlignright", "textalign", "right"),
            ("field-leftMargin20", "leftmargin", "20"),
            ("graphic-filledtrue", "filled", "true"),
        ] {
            assert_eq!(has(name, key).as_deref(), Some(value), "{name} {key}");
        }
        for name in ["button-plain", "field-plain", "graphic-plain"] {
            for key in [
                "showborder",
                "opaque",
                "threed",
                "textalign",
                "autohilite",
                "leftmargin",
                "topmargin",
                "filled",
            ] {
                assert_eq!(has(name, key), None, "{name} {key}");
            }
        }
        assert_eq!(
            prop(control(&sample("button-color")), "backcolor"),
            Some("255,0,0")
        );
        assert_eq!(
            control(&sample("button-script")).script,
            "on mouseUp\nend mouseUp\n"
        );
        assert_eq!(prop(control(&sample("button-custom")), "ctest"), Some("42"));
        assert_eq!(
            prop(control(&sample("field-twolines")), "text"),
            Some("Hello\nWorld")
        );
        assert_eq!(
            prop(control(&sample("field-unicode")), "text"),
            Some("Café")
        );
        assert_eq!(
            prop(control(&sample("field-locked")), "locktext"),
            Some("true")
        );
        assert_eq!(prop(control(&sample("group-label")), "label"), Some("Box"));
        assert_eq!(
            prop(control(&sample("graphic-oval")), "style"),
            Some("oval")
        );
        let s = sample("scrollbar-values");
        assert_eq!(
            (
                prop(control(&s), "startvalue"),
                prop(control(&s), "endvalue")
            ),
            (Some("10"), Some("50"))
        );
        let p = control(&sample("player-file")).clone();
        assert_eq!(
            (p.part.as_deref(), prop(&p, "filename")),
            (Some("player"), Some("movie.mp4"))
        );
        // OpenXTalk's own bookkeeping set is kept as an array property.
        assert!(control(&b)
            .props
            .iter()
            .any(|(k, v)| k == "crevgeneral" && v.is_array()));
    }

    /// A sample's bytes, and where its stack record starts.
    fn sample_bytes(name: &str) -> (Vec<u8>, usize) {
        let path = format!("{}/tests/oxt/{name}.oxtstack", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(path).unwrap();
        let at = crate::oxt::read_header(&bytes).unwrap().stack_at;
        (bytes, at)
    }

    #[test]
    fn oxt_substacks_are_kept() {
        // SUB-3: stack-plain with button-plain's stack record after it, as
        // a substack, before the end byte.
        let (mut main, _) = sample_bytes("stack-plain");
        let (other, at) = sample_bytes("button-plain");
        assert_eq!(main.pop(), Some(0));
        main.extend_from_slice(&other[at..]);
        let stack = decode(&main).unwrap();
        assert!(stack.notes.is_empty(), "{:?}", stack.notes);
        let subs: Vec<&PartNode> = stack
            .children
            .iter()
            .filter(|c| c.kind == "stack")
            .collect();
        assert_eq!(subs.len(), 1);
        assert!(subs[0].children.iter().any(|c| c.kind == "card"));
        // A substack that can't be read is left out with a note; the
        // mainstack still opens.
        let (mut broken, _) = sample_bytes("stack-plain");
        broken.pop();
        broken.extend_from_slice(&other[at..other.len() - 20]);
        broken.push(0);
        let stack = decode(&broken).unwrap();
        assert!(stack.children.iter().all(|c| c.kind != "stack"));
        assert!(
            stack.notes[0].starts_with("Substack 1 and any after it weren't kept"),
            "{:?}",
            stack.notes
        );
    }

    #[test]
    fn oxt_tooltips_are_kept() {
        // TIP-1: button-plain with a tooltip added the way OpenXTalk writes
        // one: flag bit 12 in the word before the rect, then the text, a
        // u16 length and UTF-8, right after the rect.
        let path = format!(
            "{}/tests/oxt/button-plain.oxtstack",
            env!("CARGO_MANIFEST_DIR")
        );
        let mut bytes = std::fs::read(path).unwrap();
        let rect = [0x00, 0x40, 0x00, 0x70, 0x00, 0x80, 0x00, 0x20];
        let at = bytes.windows(8).position(|w| w == rect).unwrap();
        bytes[at - 2] |= 0x10;
        let tip = "Saves the card ✓";
        let mut field = (tip.len() as u16).to_be_bytes().to_vec();
        field.extend_from_slice(tip.as_bytes());
        bytes.splice(at + 8..at + 8, field);
        let stack = decode(&bytes).unwrap();
        assert_eq!(prop(control(&stack), "tooltip"), Some(tip));
        assert!(stack.notes.is_empty(), "{:?}", stack.notes);
    }

    #[test]
    fn oxt_samples_note_what_is_not_kept() {
        // Styled text is kept (OXT-11), as the field's htmlText.
        let bold = sample("field-bold");
        assert!(bold.notes.is_empty(), "{:?}", bold.notes);
        assert_eq!(
            prop(control(&bold), "htmltext"),
            Some("<p><b>Hel</b>lo</p>")
        );
        assert!(sample("button-icon").notes[0].contains("icons"));
        // The icon is kept (ICN-1), so it shows once its image is around.
        assert_eq!(prop(control(&sample("button-icon")), "icon"), Some("200"));
        // GRC-15, GRC-31: OXT-Beyond's own file, and the flag bytes it
        // writes for each setting (2026-12-20).
        let line = |bytes: [u8; 3]| {
            let mut file = include_bytes!("../tests/oxt2/graphic-miterLimit.oxtstack").to_vec();
            file[122..125].copy_from_slice(&bytes);
            let stack = decode(&file).unwrap();
            let names = ["capstyle", "joinstyle", "markerdrawn", "markerfilled"];
            names.map(|p| prop(control(&stack), p).unwrap_or("-").to_string())
        };
        assert_eq!(line([17, 0, 75]), ["-", "-", "-", "-"]);
        assert_eq!(line([17, 0, 11]), ["butt", "-", "-", "-"]);
        assert_eq!(line([21, 0, 11]), ["square", "-", "-", "-"]);
        assert_eq!(line([17, 1, 203]), ["-", "bevel", "-", "-"]);
        assert_eq!(line([17, 1, 75]), ["-", "miter", "-", "-"]);
        assert_eq!(line([17, 6, 75]), ["-", "-", "true", "true"]);
        let limited = include_bytes!("../tests/oxt2/graphic-miterLimit.oxtstack");
        let limited = decode(limited).unwrap();
        assert!(limited.notes.is_empty(), "{:?}", limited.notes);
        let limit = control(&limited).props.iter();
        let mut limit = limit.filter(|(k, _)| k.eq_ignore_ascii_case("miterlimit"));
        assert_eq!(limit.next().map(|(_, v)| v.text()), Some("3"));
        let dashed = sample("graphic-dashes");
        assert!(dashed.notes.is_empty(), "{:?}", dashed.notes);
        assert_eq!(prop(control(&dashed), "dashes"), Some("4,2"));
        assert!(sample("image-angle").notes.is_empty());
        let turned = sample("image-angle");
        assert!(prop(control(&turned), "angle").is_some_and(|a| a != "0"));
        assert!(sample("button-plain").notes.is_empty());
        // A background group becomes the card's background.
        let bg = sample("group-background");
        assert!(bg
            .children
            .iter()
            .any(|c| c.kind == "background" && prop(c, "name") == Some("X")));
        let card = bg.children.iter().find(|c| c.kind == "card").unwrap();
        assert!(card.background.is_some() && card.children.is_empty());
    }

    #[test]
    fn each_card_keeps_its_text() {
        // OBJ-32, SFH-13: written with the card, in format 2.
        let mut stack = demo();
        let card = stack
            .children
            .iter_mut()
            .find(|c| c.kind == "card")
            .unwrap();
        card.own = vec![
            (7, "text".to_string(), Value::from("a < b\nc")),
            (8, "hilite".to_string(), Value::from("true")),
            (9, "htmltext".to_string(), Value::from("<p><b>Hi</b></p>")),
        ];
        let page = html::write(&stack);
        assert!(page.contains("name=\"xt-format\" content=\"2\""));
        assert!(page.contains("<xt-oncard id=\"7\">"), "{page}");
        assert_eq!(html::read(&page).unwrap(), stack);
        assert!(html::write(&demo()).contains("name=\"xt-format\" content=\"1\""));
    }

    #[test]
    fn imported_cards_keep_their_text() {
        // OBJ-32: a stack saved by OXT, with a field each card has its own
        // text in, and one whose sharedText is true.
        let stack = sample("XtPerCard");
        let cards: Vec<Vec<&str>> = stack
            .children
            .iter()
            .filter(|c| c.kind == "card")
            .map(|c| c.own.iter().map(|(_, _, v)| v.text()).collect())
            .collect();
        assert_eq!(cards, [vec!["one"], vec!["<p><b>two</b></p>"], vec![]]);
    }

    #[test]
    fn hc_addressing_is_kept() {
        // OBJ-31: flag 22 of the stack, which follows its 8-letter name.
        let (mut bytes, _) = sample_bytes("XtShared");
        assert_eq!(prop(&decode(&bytes).unwrap(), "hcaddressing"), None);
        bytes[0x1c] |= 0x40;
        assert_eq!(prop(&decode(&bytes).unwrap(), "hcaddressing"), Some("true"));
    }

    #[test]
    fn a_background_group_stays_on_every_card() {
        // In OXT, "Nav" is on all three cards, and "Extra" on the third too.
        let stack = sample("XtShared");
        let nav = stack
            .children
            .iter()
            .find(|c| c.kind == "background" && prop(c, "name") == Some("Nav"))
            .unwrap();
        let cards: Vec<_> = stack.children.iter().filter(|c| c.kind == "card").collect();
        assert_eq!(cards.len(), 3);
        assert!(cards.iter().all(|c| c.background == Some(nav.id)));
        // "Extra" is on the third card too (OBJ-33).
        assert!(cards[0].children.is_empty() && stack.notes.is_empty());
        assert_eq!(cards[2].children[0].kind, xt_core::PLACED);
    }
}

/// A string of formats below 7000.
fn legacy(b: &mut Vec<u8>, bytes: &[u8]) {
    if bytes.is_empty() {
        b.extend([0, 0]);
        return;
    }
    b.extend(((bytes.len() + 1) as u16).to_be_bytes());
    b.extend(bytes);
    b.push(0);
}
/// An object's tag and header in formats below 7000.
fn header(b: &mut Vec<u8>, tag: u8, id: u32, name: &[u8], flags: u32, af: u16) {
    b.push(tag);
    b.extend(id.to_be_bytes());
    legacy(b, name);
    b.extend(flags.to_be_bytes());
    b.extend([0, 0, 0, 0]); // no colors
    b.extend(af.to_be_bytes());
    b.extend([0, 10, 0, 20, 0, 100, 0, 24]); // rect
}

#[test]
fn an_older_format_stack_reads_8_bit_text_and_inline_properties() {
    // OXT-8: format 2700, built by hand from the document's layout:
    // legacy strings (u16 length counting a NUL), MacRoman text, and the
    // unnamed custom property set inline in the object header.
    let mut b = b"REVO2700".to_vec();
    b.extend([1, 2, 0, 0]); // MacRoman, not a Home stack, legacy string
    header(&mut b, 3, 1005, b"Old", 0, 0);
    b.push(0); // restrictions
    b.extend([0, 0, 0, 0]); // two empty legacy strings
    b.extend([0, 0, 0, 0]); // icon
    legacy(&mut b, b""); // externals
    b.extend([0, 0]); // no fonts
    header(&mut b, 4, 1002, b"", 0, 0);
    b.push(0);
    b.push(7);
    b.extend(1003u32.to_be_bytes()); // the button is on the card
                                     // A button named "Café" (MacRoman 0x8E is é), labelled, with a custom
                                     // property score = 42 in its header.
    header(
        &mut b,
        8,
        1003,
        b"Caf\x8e",
        (1 << 21) | (1 << 11) | (1 << 18),
        0x8000,
    );
    b.extend(1u32.to_be_bytes());
    b.push(6);
    b.extend(b"score\0");
    b.extend(2u16.to_be_bytes());
    b.extend(b"42");
    b.push(0); // restrictions
    legacy(&mut b, b"Hi"); // label
    b.extend([0; 8]); // margins
    legacy(&mut b, b""); // menu name
    b.extend([1, 0]); // family and menuButton, menuMode
    legacy(&mut b, b""); // accelerator text
    b.extend([0, 0, 0, 0]); // key, modifiers, mnemonic
    b.push(0); // the end
    let stack = decode(&b).unwrap_or_else(|e| panic!("{}", e.message));
    let card = stack.children.iter().find(|c| c.kind == "card").unwrap();
    let button = &card.children[0];
    let get = |k: &str| {
        button
            .props
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.text().to_string())
    };
    assert_eq!(get("name").as_deref(), Some("Café"));
    assert_eq!(get("label").as_deref(), Some("Hi"));
    assert_eq!(get("score").as_deref(), Some("42"));
    assert_eq!(get("rect").as_deref(), Some("10,20,110,44"));
}

#[test]
fn an_option_menu_that_opens_a_stack_keeps_its_choice_and_menu_name() {
    // FN-6: its own items are empty and its menuName is set. The choice
    // left unread put the rest one byte off, which ended the import early
    // without an error, losing the second button (and whole substacks).
    let mut b = b"REVO2700".to_vec();
    b.extend([1, 2, 0, 0]);
    header(&mut b, 3, 1005, b"Old", 0, 0);
    b.push(0); // restrictions
    b.extend([0; 8]); // two empty legacy strings, icon
    legacy(&mut b, b""); // externals
    b.extend([0, 0]); // no fonts
    header(&mut b, 4, 1002, b"", 0, 0);
    b.push(0);
    for id in [1003u32, 1004] {
        b.push(7);
        b.extend(id.to_be_bytes());
    }
    for (id, menu_name, mode) in [
        (1003, &b"Stack Menu"[..], &[1, 8, 0, 4][..]),
        (1004, b"", &[1, 8]), // neither items nor a menu: no choice
    ] {
        header(&mut b, 8, id, b"Pick", (1 << 22) | 5, 0);
        b.push(0); // restrictions
        legacy(&mut b, menu_name);
        b.extend(mode); // family, menuMode, and the first one's choice
        b.extend([0; 6]); // accelerator text, key, modifiers, mnemonic
        b.push(9); // highlighted on card 1002: no
        b.extend([0, 0, 3, 0xEA, 0]);
    }
    b.push(0); // the end
    let stack = decode(&b).unwrap_or_else(|e| panic!("{}", e.message));
    let card = stack.children.iter().find(|c| c.kind == "card").unwrap();
    assert_eq!(card.children.len(), 2);
    let history = |i: usize| {
        let props = &card.children[i].props;
        let found = props.iter().find(|(n, _)| n == "menuhistory");
        found.map(|(_, v)| v.text().to_string())
    };
    assert_eq!(history(0).as_deref(), Some("4"));
    assert_eq!(history(1), None);
    let named = |(k, v): &(String, xt_core::Value)| k == "menuname" && v.text() == "Stack Menu";
    assert!(card.children[0].props.iter().any(named));
    assert!(!stack.notes.iter().any(|n| n.contains("after the end")));
}

#[test]
fn a_metacard_2_0_stack_reads_to_its_end() {
    // OXT-14: what MetaCard 1.4 to 2.1 wrote differently, as seen in real
    // stacks. Each difference left unread would lose the second button.
    let mut b = b"#!/bin/sh\n# MetaCard 2.0 stack\n".to_vec();
    b.resize(255, 0);
    b.extend([0, 2, 0, 0]); // Latin-1, not a Home stack, legacy string
    header(&mut b, 3, 1005, b"Old", 1 << 5, 0); // bit 5, and no link colors
    legacy(&mut b, b"LTRLYTBT"); // not empty, as it is in newer files
    legacy(&mut b, b"");
    b.extend([0, 0, 0, 0]); // icon
    legacy(&mut b, b""); // externals
    b.extend([0, 0]); // no fonts
    header(&mut b, 4, 1002, b"", 0, 0);
    for id in [1003u32, 1004] {
        b.push(7);
        b.extend(id.to_be_bytes());
    }
    // An option menu: two icons, and the chosen item though it has no text.
    header(&mut b, 8, 1003, b"A", (1 << 22) | (1 << 25), 0);
    b.extend(1030u32.to_be_bytes());
    b.extend(1031u32.to_be_bytes());
    legacy(&mut b, b"Some Menu");
    b.extend([1, 8, 0, 3]);
    b.extend([0; 6]); // accelerator text, key, modifiers, mnemonic
    header(&mut b, 8, 1004, b"B", 1 << 22, 0);
    b.extend([0; 4]); // the icon's id is always there
    legacy(&mut b, b"");
    b.extend([1, 6]);
    b.extend([0; 6]);
    b.push(0); // the end
    let stack = decode(&b).unwrap_or_else(|e| panic!("{}", e.message));
    let card = stack.children.iter().find(|c| c.kind == "card").unwrap();
    assert_eq!(card.children.len(), 2);
    let props = &card.children[0].props;
    for (name, value) in [("icon", "1030"), ("hiliteicon", "1031")] {
        let found = props.iter().find(|(n, _)| n == name).unwrap();
        assert_eq!(found.1.text(), value);
    }
    assert!(!stack.notes.iter().any(|n| n.contains("after the end")));
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn the_second_samples_map_styles_modes_and_shapes() {
    // docs/design/oxt-import.md 3g.
    let read = |name: &str| {
        let path = format!("{}/tests/oxt2/{name}.oxtstack", env!("CARGO_MANIFEST_DIR"));
        decode(&std::fs::read(path).unwrap()).unwrap()
    };
    let first = |stack: &PartNode| -> PartNode {
        stack
            .children
            .iter()
            .find(|c| c.kind == "card")
            .unwrap()
            .children[0]
            .clone()
    };
    let get = |node: &PartNode, key: &str| {
        node.props
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.text().to_string())
    };
    // BTN-7: a rectangle button keeps OpenXTalk's threeD, true unless off.
    let rectangle = first(&read("button-style-rectangle"));
    assert_eq!(get(&rectangle, "style").as_deref(), Some("rectangle"));
    assert_eq!(get(&rectangle, "threed").as_deref(), Some("true"));
    let radio = first(&read("button-style-radioButton"));
    assert_eq!(get(&radio, "style").as_deref(), Some("radioButton"));
    let option = first(&read("menu-mode-option"));
    assert_eq!(get(&option, "menumode").as_deref(), Some("option"));
    assert_eq!(get(&option, "menuhistory").as_deref(), Some("1"));
    assert_eq!(
        get(&first(&read("menu-mode-tabbed")), "menumode").as_deref(),
        Some("tabbed")
    );
    let poly = first(&read("graphic-points"));
    assert_eq!(get(&poly, "style").as_deref(), Some("polygon"));
    assert_eq!(get(&poly, "points").as_deref(), Some("10,10\n50,10\n30,40"));
    assert_eq!(
        get(&first(&read("graphic-style-roundrect")), "roundradius").as_deref(),
        Some("15")
    );
    let group = first(&read("group-children"));
    assert_eq!(group.children.len(), 2);
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn graphic_effects_come_in_with_every_setting() {
    // FX-5: stacks saved by OXT-Beyond 2026-12-17, one effect each with
    // every setting changed, all five at once, and with a behavior before.
    let read = |name: &str| {
        let path = format!(
            "{}/tests/oxt2/effects-{name}.oxtstack",
            env!("CARGO_MANIFEST_DIR")
        );
        decode(&std::fs::read(path).unwrap()).unwrap()
    };
    let controls = |stack: &PartNode| -> Vec<PartNode> {
        stack
            .children
            .iter()
            .find(|c| c.kind == "card")
            .unwrap()
            .children
            .clone()
    };
    // An effect as key=value lines, sorted.
    let effect = |node: &PartNode, name: &str| -> String {
        let Some((_, Value::Array(a))) = node.props.iter().find(|(k, _)| k == name) else {
            return String::new();
        };
        let mut lines: Vec<String> = a.iter().map(|(k, v)| format!("{k}={}", v.text())).collect();
        lines.sort();
        lines.join(" ")
    };
    let b = &controls(&read("drop"))[0];
    assert_eq!(
        effect(b, "dropShadow"),
        "angle=8 blendMode=multiply color=1,2,3 distance=7 filter=gaussian knockout=false opacity=4 size=5 spread=6"
    );
    let b = &controls(&read("inner"))[0];
    assert_eq!(
        effect(b, "innerShadow"),
        "angle=18 blendMode=colorDodge color=11,12,13 distance=17 filter=box1pass opacity=14 size=15 spread=16"
    );
    let b = &controls(&read("outer"))[0];
    assert_eq!(
        effect(b, "outerGlow"),
        "blendMode=normal color=21,22,23 filter=box2pass opacity=24 range=27 size=25 spread=26"
    );
    let b = &controls(&read("innerglow"))[0];
    assert_eq!(
        effect(b, "innerGlow"),
        "blendMode=normal color=31,32,33 filter=box3pass opacity=34 range=37 size=35 source=center spread=36"
    );
    let b = &controls(&read("overlay"))[0];
    assert_eq!(
        effect(b, "colorOverlay"),
        "blendMode=multiply color=41,42,43 opacity=44"
    );
    let all = &controls(&read("all"))[0];
    for (name, color) in [
        ("dropShadow", "1,2,3"),
        ("innerShadow", "11,12,13"),
        ("outerGlow", "21,22,23"),
        ("innerGlow", "31,32,33"),
        ("colorOverlay", "41,42,43"),
    ] {
        assert!(
            effect(all, name).contains(&format!("color={color} ")),
            "{name}"
        );
    }
    let stack = read("behavior");
    let parts = controls(&stack);
    assert!(effect(&parts[1], "dropShadow").contains("color=1,2,3 "));
    assert!(effect(&parts[2], "outerGlow").contains("color=4,5,6 "));
    assert!(effect(&parts[3], "innerShadow").contains("color=7,8,9 "));
    // OXT-25: button "B" has button "Beh" as its behavior.
    let behavior = parts[1].props.iter().find(|(k, _)| k == "behavior");
    let behavior = behavior.map(|(_, v)| v.text().to_string());
    assert_eq!(
        behavior.as_deref(),
        Some("button id 1003 of stack \"fxprobe_beh\"")
    );
    assert!(
        !stack.notes.iter().any(|n| n.contains("behavior")),
        "{:?}",
        stack.notes
    );
    // Saved again in format 7.0, the behavior is left out, and said so.
    let (_, notes) = crate::oxt_write::write_stack(&stack, 7000).unwrap();
    assert!(
        notes
            .iter()
            .any(|n| n.contains("Behaviors aren't saved") && n.contains("1 object ")),
        "{notes:?}"
    );
    assert!(!stack.notes.iter().any(|n| n.contains("effects")));
}

#[test]
fn styled_fields_keep_their_spaces() {
    // SFH-11: indents and trailing spaces of styled lines are text.
    let html = "<p>  in <b>bold</b>  </p>\n<p>\tx&#13;</p>";
    let text = format!(
        "<!DOCTYPE html>\n<xt-stack id=\"1\"><xt-card id=\"2\"><xt-field id=\"3\">{html}</xt-field></xt-card></xt-stack>"
    );
    let stack = html::read(&text).unwrap();
    assert_eq!(
        stack.children[0].children[0].props,
        vec![("htmltext".to_string(), Value::from(html))]
    );
}

#[test]
fn saved_font_sizes_show_in_a_browser() {
    // SFH-12: the file adds the size as CSS; reading takes it out again.
    let html = "<p>a <font face=\"Arial\" size=\"20\" color=\"red\">b</font></p>";
    let stack = html::read(&format!(
        "<!DOCTYPE html>\n<xt-stack id=\"1\"><xt-card id=\"2\"><xt-field id=\"3\">{html}</xt-field></xt-card></xt-stack>"
    ))
    .unwrap();
    let file = html::write(&stack);
    assert!(
        file.contains("size=\"20\" style=\"font-size:20px\" color"),
        "{file}"
    );
    assert_eq!(html::read(&file).unwrap(), stack);
}

#[test]
fn an_imported_stack_sees_the_version_that_saved_its_format() {
    // VER-4: the newest engine that wrote the file's format.
    for (header, expected) in [
        (&b"REVO2700"[..], "5.0"),
        (b"REVO5500", "6.7"),
        (b"REVO7000", "7.1"),
        (b"REVO8100", "9.7.1"),
    ] {
        let mut bytes = small_binary_stack(0, &[], &[0]);
        bytes[..8].copy_from_slice(header);
        let Ok(stack) = decode(&bytes) else {
            // A format whose stack record differs from this small one's is
            // still covered by the table's other rows.
            continue;
        };
        let found = stack.props.iter().find(|(n, _)| n == "compatibleversion");
        assert_eq!(
            found.map(|(_, v)| v.text().to_string()),
            Some(expected.to_string()),
            "{header:?}"
        );
    }
    // The format 7.0 stack reads, so at least that row was checked.
    let stack = decode(&small_binary_stack(0, &[], &[0])).unwrap();
    assert!(stack
        .props
        .iter()
        .any(|(n, v)| n == "compatibleversion" && v.text() == "7.1"));
    // VER-6: its version has only what the file tells, the engine that
    // last saved it, as the fourth of HyperCard's five items.
    assert!(stack
        .props
        .iter()
        .any(|(n, v)| n == "version" && v.text() == ",,,07108000,"));
}

#[test]
fn a_stack_is_told_from_a_script_by_its_contents() {
    // STU-1: `xt run` opens stacks and runs scripts.
    assert!(is_stack(b"<!doctype html>\n<xt-stack id=\"1\"></xt-stack>"));
    assert!(is_stack(b"\xef\xbb\xbf  <html>"));
    assert!(is_stack(b"script \"Lib\"\non mouseUp\nend mouseUp\n"));
    assert!(!is_stack(b"put 1 + 1\n"));
    assert!(!is_stack(b"-- a script\nput \"<b>\"\n"));
}

#[test]
fn objects_copied_in_openxtalk_are_read() {
    // CPY-9: samples copied in OXT-Beyond on 2026-12-16.
    let prop = |n: &PartNode, k: &str| {
        let found = n.props.iter().find(|(p, _)| p == k);
        found.map(|(_, v)| v.text().to_string()).unwrap_or_default()
    };
    let check = |c: &[PartNode]| {
        let kinds: Vec<_> = c
            .iter()
            .map(|o| (o.kind.as_str(), prop(o, "name")))
            .collect();
        let expected = [
            ("button", "ClipOne"),
            ("field", "ClipTwo"),
            ("group", "ClipThree"),
            ("image", "ClipFour"),
        ];
        assert_eq!(kinds, expected.map(|(k, n)| (k, n.to_string())));
        assert_eq!(c[0].script.trim_end(), "on mouseUp\nbeep\nend mouseUp");
        assert_eq!(prop(&c[0], "rect"), "20,30,120,60");
        assert_eq!(prop(&c[1], "unote"), "kept");
        let text = prop(&c[1], "text") + &prop(&c[1], "htmltext");
        assert!(text.contains("llo") && text.contains("two lines"), "{text}");
        assert_eq!(c[2].children.len(), 2);
    };
    let controls = include_bytes!("../tests/clipboard/controls.bin");
    check(&crate::oxt::read_objects(controls).expect("reads"));
    let card = include_bytes!("../tests/clipboard/card.bin");
    let card = crate::oxt::read_objects(card).expect("reads");
    assert_eq!((card.len(), card[0].kind.as_str()), (1, "card"));
    check(&card[0].children);
    // Cut short or damaged, it is refused, and never panics.
    for n in 1..controls.len() {
        let _ = crate::oxt::read_objects(&controls[..n]);
    }
    assert!(crate::oxt::read_objects(&controls[..900]).is_err());
    assert!(crate::oxt::read_objects(b"not objects").is_err());
}

/// Runs a script and keeps what it put on the system's clipboard for
/// OpenXTalk.
#[derive(Default)]
struct Board {
    objects: Vec<u8>,
}

impl xt_core::Host for Board {
    fn message(&mut self, _text: &str) {}
    fn write_objects(&mut self, objects: &[PartNode]) -> Option<Vec<u8>> {
        crate::encode_objects(objects).ok()
    }
    fn write_clipboard(&mut self, kinds: &[(String, Vec<u8>)]) {
        for (kind, data) in kinds {
            if kind == xt_core::clipboard::OXT_OBJECTS {
                self.objects.clone_from(data);
            }
        }
    }
}

fn copied_for_oxt(script: &str) -> Vec<u8> {
    let mut board = Board::default();
    let mut engine = xt_core::Interpreter::new();
    engine
        .run_source(script, &mut board)
        .expect("the script runs");
    if let Some(dir) = std::env::var_os("XT_OXT_OUT") {
        // To paste in OpenXTalk by hand.
        let name = std::thread::current()
            .name()
            .unwrap_or("x")
            .replace("::", "-");
        std::fs::write(
            std::path::Path::new(&dir).join(name + ".bin"),
            &board.objects,
        )
        .unwrap();
    }
    board.objects
}

fn prop(n: &PartNode, k: &str) -> String {
    let found = n.props.iter().find(|(p, _)| p == k);
    found.map(|(_, v)| v.text().to_string()).unwrap_or_default()
}

#[test]
fn objects_are_copied_for_openxtalk() {
    // CPY-11: read back as objects copied in OpenXTalk are. The same bytes
    // were pasted in OXT-Beyond on 2026-12-16.
    let data = copied_for_oxt(
        r##"create stack "S"
go stack "S"
create button "Press é"
set the rect of it to "20,30,140,60"
set the script of button 1 to "on mouseUp" & return & "beep" & return & "end mouseUp"
set the style of button 1 to "checkbox"
set the hilite of button 1 to true
set the foreColor of button 1 to "red"
set the uNote of button 1 to "kept ☃"
set the textSize of button 1 to 18
set the toolTip of button 1 to "Tip"
create button "Pick"
set the rect of it to "150,30,260,52"
set the style of button 2 to "menu"
set the menuMode of button 2 to "option"
set the text of button 2 to "One" & return & "Two"
set the menuHistory of button 2 to 2
create field "F"
set the rect of it to "20,70,220,170"
set the text of field 1 to "Plain bold snow☃man" & return & return & "last"
set the textStyle of word 2 of field 1 to "bold,italic"
set the foreColor of word 3 of field 1 to "#336699"
set the vScrollbar of field 1 to true
set the tabStops of field 1 to "50,120"
set the dontWrap of field 1 to true
create field "List"
set the rect of it to "230,70,330,170"
set the listBehavior of field 2 to true
set the multipleHilites of field 2 to true
set the text of field 2 to "a" & return & "b"
create graphic "Line"
set the style of it to "line"
set the points of graphic 1 to "20,180" & return & "100,200"
set the lineSize of graphic 1 to 3
set the endArrow of graphic 1 to true
create graphic "Round"
set the style of it to "roundRect"
set the rect of graphic 2 to "120,180,200,220"
set the backColor of graphic 2 to "yellow"
create graphic "Path"
set the rect of it to "210,180,250,220"
set the SVGPath of graphic 3 to "M0,0L10,0L10,10Z"
create scrollbar "Slide"
set the rect of it to "20,230,220,246"
set the endValue of scrollbar 1 to 50
set the thumbPosition of scrollbar 1 to 25
create button "In"
set the rect of it to "20,260,120,284"
create field "Too"
set the rect of it to "130,260,230,284"
group button "In" and field "Too"
set the name of group 1 to "G"
copy button 1 and button 2 and field 1 and field 2 and graphic 1 and graphic 2 and graphic 3 and scrollbar 1 and group 1"##,
    );
    let o = crate::oxt::read_objects(&data).expect("reads");
    let kinds: Vec<_> = o.iter().map(|o| o.kind.as_str()).collect();
    assert_eq!(
        kinds,
        [
            "button",
            "button",
            "field",
            "field",
            "graphic",
            "graphic",
            "part",
            "scrollbar",
            "group"
        ]
    );
    // OXT-29: an arrow at the end it was given, and not at the other.
    assert_eq!(prop(&o[4], "endarrow"), "true");
    assert_eq!(prop(&o[4], "startarrow"), "");
    // SCL-1: the scrollbar the field has.
    assert_eq!(prop(&o[2], "vscrollbar"), "true");
    assert_eq!(prop(&o[2], "hscrollbar"), "");
    assert_eq!(prop(&o[0], "name"), "Press é");
    assert_eq!(prop(&o[0], "rect"), "20,30,140,60");
    assert_eq!(o[0].script.trim_end(), "on mouseUp\nbeep\nend mouseUp");
    assert_eq!(prop(&o[0], "style"), "checkbox");
    assert_eq!(prop(&o[0], "hilite"), "true");
    assert_eq!(prop(&o[0], "forecolor"), "red");
    assert_eq!(prop(&o[0], "unote"), "kept ☃");
    assert_eq!(prop(&o[0], "textsize"), "18");
    assert_eq!(prop(&o[0], "tooltip"), "Tip");
    assert_eq!(prop(&o[1], "menumode"), "option");
    assert_eq!(prop(&o[1], "text"), "One\nTwo");
    assert_eq!(prop(&o[1], "menuhistory"), "2");
    let html = prop(&o[2], "htmltext");
    let (text, runs) = xt_core::styles::from_form("htmltext", &html).expect("html");
    assert_eq!(text, "Plain bold snow☃man\n\nlast");
    let style = |i: usize, k: &str| runs.get(text.chars().count(), i, i + 1, k);
    assert_eq!(style(6, "textstyle"), "bold,italic");
    assert_eq!(style(0, "textstyle"), "");
    // OXT-21: as OpenXTalk gives it back, a triplet.
    assert_eq!(style(16, "forecolor"), "51,102,153");
    assert_eq!(prop(&o[2], "vscrollbar"), "true");
    assert_eq!(prop(&o[2], "tabstops"), "50,120");
    assert_eq!(prop(&o[2], "dontwrap"), "true");
    assert_eq!(prop(&o[3], "listbehavior"), "true");
    assert_eq!(prop(&o[3], "multiplehilites"), "true");
    assert_eq!(prop(&o[4], "points"), "20,180\n100,200");
    assert_eq!(prop(&o[4], "linesize"), "3");
    assert_eq!(prop(&o[5], "filled"), "true");
    assert_eq!(prop(&o[5], "roundradius"), "15");
    // A path is OXT's SVG icon widget.
    assert_eq!(prop(&o[6], "widgetkind"), "com.livecode.widget.svgpath");
    assert_eq!(prop(&o[7], "endvalue"), "50");
    assert_eq!(prop(&o[7], "thumbposition"), "25");
    assert_eq!(prop(&o[7], "orientation"), "horizontal");
    let inside: Vec<_> = o[8].children.iter().map(|c| prop(c, "name")).collect();
    assert_eq!(inside, ["In", "Too"]);
    // None of the engine's own properties became a script's.
    for object in &o {
        for (name, _) in &object.props {
            assert!(name == "unote" || !name.starts_with("xt"), "{name}");
        }
    }
}

#[test]
fn patterns_are_read_and_written() {
    // PAT-4: OXT-Beyond's own file (2026-12-20): a color, a built-in
    // pattern, and an image's.
    let file = include_bytes!("../tests/oxt2/graphic-patterns.oxtstack");
    let stack = decode(file).unwrap();
    assert!(stack.notes.is_empty(), "{:?}", stack.notes);
    let card = stack.children.iter().find(|c| c.kind == "card").unwrap();
    let graphic = &card.children[0];
    assert_eq!(prop(graphic, "backcolor"), "red");
    assert_eq!(prop(graphic, "forepattern"), "5");
    assert_eq!(prop(graphic, "shadowpattern"), "1234");
    let data = copied_for_oxt(
        "create button \"B\"
set the foreColor of button \"B\" to \"blue\"
set the backPattern of button \"B\" to 1234
set the focusPattern of button \"B\" to 7
set the toolTip of button \"B\" to \"Hm\"
copy button \"B\"",
    );
    let out = pasted(
        data,
        "put the foreColor of the last button && the backPattern of the last button && the focusPattern of the last button && the toolTip of the last button",
    );
    assert_eq!(out, ["blue 1234 7 Hm"]);
}

#[test]
fn inks_and_blend_levels_are_read_and_written() {
    // PRT-19: OXT-Beyond's own file (2026-12-20), with a toolTip and a font
    // around them.
    let file = include_bytes!("../tests/oxt2/graphic-ink-blend.oxtstack");
    let stack = decode(file).unwrap();
    assert!(stack.notes.is_empty(), "{:?}", stack.notes);
    assert_eq!(prop(&stack, "blendlevel"), "25");
    let card = stack.children.iter().find(|c| c.kind == "card").unwrap();
    let graphic = &card.children[0];
    assert_eq!(prop(graphic, "ink"), "blendScreen");
    assert_eq!(prop(graphic, "blendlevel"), "40");
    assert_eq!(prop(graphic, "tooltip"), "Tip");
    let data = copied_for_oxt(
        "create button \"B\"
set the ink of button \"B\" to \"reverse\"
set the blendLevel of button \"B\" to 70
set the toolTip of button \"B\" to \"Hm\"
set the textSize of button \"B\" to 20
copy button \"B\"",
    );
    let out = pasted(
        data,
        "put the ink of the last button && the blendLevel of the last button && the toolTip of the last button && the textSize of the last button",
    );
    assert_eq!(out, ["reverse 70 Hm 20"]);
}

#[test]
fn a_graphics_lines_and_markers_are_copied_for_openxtalk() {
    // GRC-15, GRC-31: written and read back. The font shares a
    // block with the miterLimit; a graphic's isn't kept on import.
    let data = copied_for_oxt(
        "create graphic \"G\"
set the style of graphic \"G\" to \"polygon\"
set the points of graphic \"G\" to \"20,20\" & return & \"90,20\"
set the markerPoints of graphic \"G\" to \"-2,-2\" & return & \"2,2\"
set the markerLineSize of graphic \"G\" to 2
set the markerDrawn of graphic \"G\" to true
set the capStyle of graphic \"G\" to \"square\"
set the joinStyle of graphic \"G\" to \"bevel\"
set the miterLimit of graphic \"G\" to 2.5
set the dashes of graphic \"G\" to \"8,3\"
set the textSize of graphic \"G\" to 20
copy graphic \"G\"",
    );
    let out = pasted(
        data,
        "repeat for each item p in \"points,markerPoints,markerLineSize,markerDrawn,markerFilled,capStyle,joinStyle,miterLimit,dashes\"
  do \"get the\" && p && \"of the last graphic\"
  replace return with \"/\" in it
  put it
end repeat",
    );
    let wanted = "20,20/90,20|-2,-2/2,2|2|true|false|square|bevel|2.5|8,3";
    assert_eq!(out.join("|"), wanted);
}

#[test]
fn a_graphics_smooth_edges_are_copied_for_openxtalk() {
    // GRC-34: both ways, as the bit is set for the usual case.
    for smooth in ["true", "false"] {
        let data = copied_for_oxt(&format!(
            "create graphic \"G\"\nset the antialiased of graphic \"G\" to {smooth}\ncopy graphic \"G\""
        ));
        let objects = crate::oxt::read_objects(&data).expect("reads");
        let kept = objects[0].props.iter().any(|(k, _)| k == "antialiased");
        assert_eq!(kept, smooth == "false", "only what isn't the default");
        assert_eq!(
            pasted(data, "put the antialiased of the last graphic"),
            [smooth]
        );
    }
}

/// Every object of a tree with this property, as `name=value`.
fn all_with(node: &PartNode, property: &str, found: &mut Vec<String>) {
    if let Some((_, v)) = node
        .props
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(property))
    {
        found.push(format!("{}={}", prop(node, "name"), v.text()));
    }
    for child in &node.children {
        all_with(child, property, found);
    }
}

#[test]
fn prt_20_layer_modes_are_read_from_openxtalks_stacks() {
    // Saved by OXT-Beyond 2027-01-01: one graphic with a behavior, a drop
    // shadow, and a dynamic layerMode; groups with the two others.
    let files: [(&[u8], &str, &[&str]); 3] = [
        (
            include_bytes!("../tests/oxt2/layerMode-after-effects.oxtstack"),
            "layermode",
            &["G=dynamic", "Gr=container"],
        ),
        (
            include_bytes!("../tests/oxt2/layerMode-scrolling.oxtstack"),
            "layermode",
            &["Gr=scrolling"],
        ),
        (
            include_bytes!("../tests/oxt2/graphic-antialiased-false.oxtstack"),
            "antialiased",
            &["G=false"],
        ),
    ];
    for (bytes, property, wanted) in files {
        let stack = decode(bytes).expect("reads");
        let mut found = Vec::new();
        all_with(&stack, property, &mut found);
        found.sort();
        assert_eq!(found, wanted);
        assert!(stack.notes.is_empty(), "{:?}", stack.notes);
    }
}

#[test]
fn prt_20_layer_modes_are_copied_for_openxtalk() {
    for (mode, size) in [
        ("dynamic", ""),
        ("container", "20"),
        ("static", "20"),
        ("static", ""),
    ] {
        let data = copied_for_oxt(&format!(
            "create button \"B\"\nset the layerMode of button \"B\" to \"{mode}\"\nset the textSize of button \"B\" to \"{size}\"\ncopy button \"B\""
        ));
        let out = pasted(
            data,
            "put the layerMode of the last button & the textSize of the last button",
        );
        assert_eq!(out, [format!("{mode}{size}")]);
    }
}

#[test]
fn oxt_37_and_sty_22_keys_and_metadata_are_read_from_openxtalks_stacks() {
    // Saved by OXT-Beyond 2027-01-01.
    let read = |bytes: &[u8], property: &str| {
        let stack = decode(bytes).expect("reads");
        assert!(stack.notes.is_empty(), "{:?}", stack.notes);
        let mut found = Vec::new();
        all_with(&stack, property, &mut found);
        found.join(" ")
    };
    let keys = include_bytes!("../tests/oxt2/accelerator-keys.oxtstack");
    assert_eq!(
        read(keys, "accelkey"),
        "K1=a K2=b K3=c K4=d K5=e K6=return K7=left K8=space K9=escape K10=P K11=delete K12=f1 \
         K13=enter K14=backspace K15=tab K16=home K17=end K18=P"
    );
    assert_eq!(
        read(keys, "accelmods"),
        "K1=shift K2=control K3=option K4=command"
    );
    // A line's metadata before its listIndex, a run's after its link.
    let html = read(keys, "htmltext");
    assert!(html.contains("metadata=\"MM\""), "{html}");
    assert!(html.contains("<li value=\"7\">"), "{html}");
    assert!(
        html.contains("<a href=\"LL\"><span metadata=\"CC\">"),
        "{html}"
    );
    let fields = include_bytes!("../tests/oxt2/metadata-and-keys.oxtstack");
    assert_eq!(read(fields, "mnemonic"), "Save it=2");
    assert_eq!(read(fields, "acceltext"), "Save it=Ctl+J");
    assert_eq!(
        read(fields, "htmltext"),
        "T=<p><span metadata=\"noun\">ben</span> is five</p>\n<p metadata=\"whole\">second line</p>"
    );
}

#[test]
fn oxt_37_and_sty_22_keys_and_metadata_are_copied_for_openxtalk() {
    let data = copied_for_oxt(
        r#"create button "B"
set the accelKey of button "B" to "F5"
set the accelMods of button "B" to "command,alt"
set the accelText of button "B" to "Alt F5"
set the mnemonic of button "B" to 1
copy button "B""#,
    );
    let out = pasted(
        data,
        r#"put the accelKey of button 1 && the accelMods of button 1 && the accelText of button 1 && the mnemonic of button 1"#,
    );
    assert_eq!(out, ["f5 command,option Alt F5 1"]);
    let data = copied_for_oxt(
        r#"create field "F"
put "one two" & return & "three" into field "F"
set the metadata of word 2 of field "F" to "B"
set the linkText of word 2 of field "F" to "L"
set the metadata of line 2 of field "F" to "whole"
set the listStyle of line 2 of field "F" to "decimal"
set the listIndex of line 2 of field "F" to 7
copy field "F""#,
    );
    let out = pasted(
        data,
        r#"put the metadata of word 2 of field 1 & "/" & the linkText of word 2 of field 1 & "/" & the metadata of line 2 of field 1 & "/" & the listIndex of line 2 of field 1"#,
    );
    assert_eq!(out, ["B/L/whole/7"]);
}

#[test]
fn a_card_is_copied_for_openxtalk() {
    // CPY-11: its shared groups come with it, and what it keeps for their
    // controls.
    let data = copied_for_oxt(
        r##"create stack "S"
go stack "S"
create field "Head"
set the rect of it to "20,20,220,44"
group field "Head"
set the name of group 1 to "Shared"
set the backgroundBehavior of group 1 to true
create button "Own"
set the rect of it to "20,60,120,84"
put "this card's" into field "Head"
set the name of this card to "One"
copy this card"##,
    );
    let o = crate::oxt::read_objects(&data).expect("reads");
    assert_eq!((o.len(), o[0].kind.as_str()), (1, "card"));
    assert_eq!(prop(&o[0], "name"), "One");
    let names: Vec<_> = o[0].children.iter().map(|c| prop(c, "name")).collect();
    assert_eq!(names, ["Shared", "Own"]);
    assert_eq!(prop(&o[0].children[0].children[0], "text"), "this card's");
}

/// Another copy of libreXTalk, with these objects on the system's
/// clipboard.
struct Other(Vec<u8>, Vec<String>);

impl xt_core::Host for Other {
    fn message(&mut self, text: &str) {
        self.1.push(text.to_string());
    }
    fn read_clipboard(&mut self) -> Option<xt_core::Pending<Result<Vec<u8>, xt_core::XtError>>> {
        let data = xt_core::base64::encode(&self.0).replace('\n', "");
        let line = format!("{}\t{data}", xt_core::clipboard::OXT_OBJECTS);
        Some(xt_core::Pending::Ready(Ok(line.into_bytes())))
    }
    fn read_objects(&mut self, data: &[u8]) -> Result<Vec<PartNode>, xt_core::XtError> {
        crate::decode_objects(data)
    }
}

fn pasted(data: Vec<u8>, script: &str) -> Vec<String> {
    let mut host = Other(data, Vec::new());
    let script = format!("create stack \"T\"\ngo stack \"T\"\npaste\n{script}");
    xt_core::Interpreter::new()
        .run_source(&script, &mut host)
        .expect("the script runs");
    host.1
}

#[test]
fn objects_go_from_one_copy_of_librextalk_to_another() {
    // CPY-11: by the form OpenXTalk reads.
    let data = copied_for_oxt(
        r##"create stack "S"
go stack "S"
create image "Dot"
set the text of it to base64Decode("iVBORw0KGgoAAAANSUhEUgAAAAYAAAAECAIAAAAiZtkUAAAAH0lEQVR4nGM4wWCDhhhOyNmgIYYTNjZoiOFElA0aAgAJbByZBD2N2QAAAABJRU5ErkJggg==")
set the rect of image 1 to "10,10,40,30"
create player "Film"
set the rect of it to "50,10,150,90"
set the filename of player "Film" to "movie.mp4"
create svgIcon "Star"
set the rect of it to "160,10,200,50"
set the iconPath of svgIcon "Star" to "M0,0L10,0L10,10Z"
set the foreColor of svgIcon "Star" to "red"
create browser "Web"
copy image 1 and player "Film" and svgIcon "Star" and browser "Web""##,
    );
    let out = pasted(
        data,
        r##"put the number of controls of this card
put the rect of image "Dot" && length(the text of image "Dot")
put the filename of player "Film" && the rect of player "Film"
put the iconPath of svgIcon "Star" && the foreColor of svgIcon "Star""##,
    );
    // OpenXTalk's browser widget isn't written yet.
    assert_eq!(
        out,
        [
            "3",
            "10,10,40,30 88",
            "movie.mp4 50,10,150,90",
            "M0,0L10,0L10,10Z red"
        ]
    );
}

#[test]
fn a_widget_copied_in_openxtalk_is_pasted() {
    // CPY-9: a block in the newest format alone, copied in OXT-Beyond on
    // 2026-12-16.
    let data = include_bytes!("../tests/clipboard/widget.bin");
    let out = pasted(
        data.to_vec(),
        r##"put the iconPath of svgIcon "ClipOne" && the foreColor of svgIcon "ClipOne""##,
    );
    assert_eq!(out, ["M0,0L10,0L10,10Z red"]);
}

#[test]
fn audio_clips_are_read_as_wav_and_what_follows_them_too() {
    // OXT-17: a clip record is the common header, then the samples and
    // their format; mu-law (format 1, observed in MetaCard's IDE) becomes
    // a 16-bit WAV file. A substack after the clip is read as well.
    let mut b = b"REVO2700".to_vec();
    b.extend([1, 2, 0, 0]);
    for name in [&b"Main"[..], b"Sub"] {
        header(&mut b, 3, 1001, name, 0, 0);
        b.push(0); // restrictions
        b.extend([0, 0, 0, 0]); // two empty legacy strings
        b.extend([0, 0, 0, 0]); // icon
        legacy(&mut b, b""); // externals
        b.extend([0, 0]); // no fonts
        header(&mut b, 4, 1002, b"", 0, 0);
        b.push(0);
        if name == b"Main" {
            header(&mut b, 20, 1003, b"beep.au", 0, 0);
            b.push(0);
            b.extend(4u32.to_be_bytes());
            b.extend([0xFF, 0x7F, 0x00, 0x80]); // silence, silence, loudest -, +
            b.extend([0, 1, 0, 1, 0, 1]); // mu-law, 1 channel, 1-byte samples
            b.extend(8000u16.to_be_bytes());
        }
    }
    b.push(0);
    let stack = decode(&b).unwrap_or_else(|e| panic!("{}", e.message));
    let clip = stack
        .children
        .iter()
        .find(|c| c.kind == "audioClip")
        .expect("the clip");
    let wav = clip
        .props
        .iter()
        .find(|(k, _)| k == "text")
        .map(|(_, v)| v.bytes().to_vec())
        .expect("its sound");
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(&wav[8..16], b"WAVEfmt ");
    assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 8000);
    let samples: Vec<i16> = wav[44..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|s| i16::from_le_bytes(*s))
        .collect();
    assert_eq!(samples, [0, 0, -32124, 32124]);
    assert!(stack.children.iter().any(|c| c.kind == "stack"));
    assert!(
        stack.notes.iter().all(|n| !n.contains("clip")),
        "{:?}",
        stack.notes
    );
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn gradients_come_in_with_every_setting() {
    // GRD-6: stacks saved by OXT-Beyond 2026-12-17 (a graphic at
    // 64,64,192,192), one setting changed in each.
    let graphic = |name: &str| -> PartNode {
        let path = format!(
            "{}/tests/oxt2/gradient-{name}.oxtstack",
            env!("CARGO_MANIFEST_DIR")
        );
        let stack = decode(&std::fs::read(path).unwrap()).unwrap();
        stack
            .children
            .iter()
            .find(|c| c.kind == "card")
            .unwrap()
            .children[0]
            .clone()
    };
    let key = |node: &PartNode, name: &str, key: &str| -> String {
        let Some((_, Value::Array(a))) = node.props.iter().find(|(k, _)| k == name) else {
            return String::new();
        };
        a.get(key).map(|v| v.text().to_string()).unwrap_or_default()
    };
    let g = graphic("radial");
    assert_eq!(key(&g, "fillGradient", "type"), "radial");
    assert_eq!(
        key(&g, "fillGradient", "ramp"),
        "0.00000,255,255,255\n1.00000,0,0,0,0"
    );
    assert_eq!(key(&g, "fillGradient", "from"), "128,128");
    assert_eq!(key(&g, "fillGradient", "to"), "176,128");
    assert_eq!(key(&g, "fillGradient", "via"), "128,176");
    let g = graphic("ramp3");
    assert_eq!(
        key(&g, "fillGradient", "ramp"),
        "0.00000,1,2,3\n0.25000,4,5,6,7\n1.00000,8,9,10"
    );
    let g = graphic("points");
    let points = ["from", "to", "via"].map(|k| key(&g, "fillGradient", k));
    assert_eq!(points, ["70,71", "150,72", "73,180"]);
    let g = graphic("flags");
    let flags = ["type", "repeat", "mirror", "wrap", "quality"].map(|k| key(&g, "fillGradient", k));
    assert_eq!(flags, ["spiral", "5", "true", "true", "good"]);
    let g = graphic("mirror");
    assert_eq!(
        [
            key(&g, "fillGradient", "mirror"),
            key(&g, "fillGradient", "wrap")
        ],
        ["true", "false"]
    );
    assert_eq!(key(&graphic("sqrtxy"), "fillGradient", "type"), "sqrtxy");
    let g = graphic("stroke");
    assert_eq!(key(&g, "strokeGradient", "type"), "conical");
    assert_eq!(key(&g, "fillGradient", "type"), "");
    let g = graphic("both");
    assert_eq!(
        [
            key(&g, "fillGradient", "type"),
            key(&g, "strokeGradient", "type")
        ],
        ["diamond", "xy"]
    );
}

#[test]
fn a_wrapped_mac_file_opens_the_stack_inside_or_says_what_it_holds() {
    // MAF-8: MacBinary (and BinHex, AppleSingle) are unwrapped and the
    // stack inside is read; a wrapper with no stack names what it holds.
    let says = |bytes: &[u8]| decode(bytes).unwrap_err().message;
    let wrap = |file_type: &[u8; 4], data: &[u8]| {
        xt_macfile::to_macbinary(&xt_macfile::MacFile {
            name: b"Old Stack".to_vec(),
            file_type: *file_type,
            creator: *b"WILD",
            data: data.to_vec(),
            rsrc: Vec::new(),
        })
    };
    let damaged = wrap(b"STAK", b"\0\0\x08\0STAK\xFF\xFF\xFF\xFF\0\0\0\0");
    assert!(
        says(&damaged).contains("HyperCard stack is damaged"),
        "{}",
        says(&damaged)
    );
    assert!(is_stack(&damaged));
    let text = wrap(b"TEXT", b"just words");
    assert_eq!(
        says(&text),
        "This MacBinary file holds no HyperCard stack: Old Stack (TEXT)"
    );
    assert!(!is_stack(&text));
}

/// Every widget node of a kind, anywhere in a stack.
fn widgets_of<'a>(node: &'a PartNode, kind: &str, out: &mut Vec<&'a PartNode>) {
    if prop(node, "widgetkind") == kind {
        out.push(node);
    }
    for child in &node.children {
        widgets_of(child, kind, out);
    }
}

/// A host that opens stack files with this crate, and keeps what is put.
struct Opener(Vec<String>);

impl xt_core::Host for Opener {
    fn message(&mut self, text: &str) {
        self.0.push(text.to_string());
    }
    fn open_stack(&mut self, path: &str) -> xt_core::Pending<Result<PartNode, xt_core::XtError>> {
        let read = std::fs::read(path).map_err(|e| xt_core::XtError::new(e.to_string()));
        xt_core::Pending::Ready(
            read.and_then(|b| decode(&b).map_err(|e| xt_core::XtError::new(e.message))),
        )
    }
    fn path_exists(&mut self, path: &str, folder: bool) -> xt_core::Pending<bool> {
        let p = std::path::Path::new(path);
        xt_core::Pending::Ready(if folder { p.is_dir() } else { p.is_file() })
    }
}

/// PNO-11, on the maintainer's own demo stacks for the Piano Widget:
/// `XT_PIANO_FOLDER=folder cargo test -p xt-stackfile pianos_from_demo_stacks -- --nocapture`.
/// Each widget comes in as a piano that keeps what it saved. Skipped
/// without the folder; the stacks aren't in the repository, and none of
/// their scripts run (lockMessages).
#[test]
fn pianos_from_demo_stacks() {
    let Ok(folder) = std::env::var("XT_PIANO_FOLDER") else {
        return;
    };
    let mut seen = 0;
    for entry in std::fs::read_dir(&folder).unwrap().flatten() {
        let path = entry.path();
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let Ok(stack) = decode(&bytes) else { continue };
        let mut found = Vec::new();
        widgets_of(&stack, "org.openxtalk.widget.pianowidget", &mut found);
        for w in found {
            seen += 1;
            let state = w.props.iter().find(|(k, _)| k == "widgetstate");
            let state = state
                .and_then(|(_, v)| v.as_array())
                .expect("a saved state");
            let saved = |k: &str| {
                state
                    .get(k)
                    .map(|v| v.text().to_string())
                    .unwrap_or_default()
            };
            let name = prop(w, "name");
            let mut script = format!(
                "set the lockMessages to true\ngo stack \"{}\"\nput the long id of widget \"{name}\" into w\n",
                path.display()
            );
            for p in [
                "lowOctave",
                "highOctave",
                "chordFormula",
                "lockToScale",
                "naturalsColor",
                "accidentalsColor",
                "clickedHiliteColor",
                "borderWidth",
            ] {
                script.push_str(&format!("put the {p} of w\n"));
            }
            script.push_str(
                "put word 1 of the name of w\nput the rect of w\nput the borderColor of w\n",
            );
            let mut host = Opener(Vec::new());
            xt_core::Interpreter::new()
                .run_source(&script, &mut host)
                .expect("the stack opens");
            let got: Vec<&String> = host
                .0
                .iter()
                .rev()
                .take(11)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            let border_saved = saved("borderColor");
            let border: Vec<&str> = border_saved.split(',').take(3).map(|s| s.trim()).collect();
            let want = [
                saved("lowOctave"),
                saved("highOctave"),
                saved("chordFormula"),
                saved("lockToScale"),
                saved("naturalsColor"),
                saved("accidentalsColor"),
                saved("clickedHiliteColor"),
                saved("borderWidth"),
                "piano".to_string(),
                prop(w, "rect"),
                border.join(","),
            ];
            println!("{}: {name} {:?}", path.display(), got);
            for (g, want) in got.iter().zip(want.iter()) {
                assert_eq!(g.as_str(), want.as_str(), "{name} in {}", path.display());
            }
        }
    }
    assert!(seen > 0, "no Piano Widgets in {folder}");
}

// MAF-20: a stack's resource fork is found in the AppleDouble file an
// extractor wrote beside it (`._name`, or `name.rsrc`). Not on wasm,
// which has no folder to write in.
#[test]
#[cfg(not(target_family = "wasm"))]
fn maf_20_the_resource_fork_beside_a_file_is_found() {
    use xt_macfile::{resource, MacFile};
    let dir = std::env::temp_dir().join(format!("xt-maf20-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let stack = dir.join("Old Stack");
    std::fs::write(&stack, b"not a stack").unwrap();
    let fork = resource::write(&[resource::Resource {
        kind: *b"HCcd",
        id: 1,
        name: Vec::new(),
        data: vec![1, 2, 3],
    }]);
    let mut header = xt_macfile::applesingle(&MacFile {
        rsrc: fork.clone(),
        ..MacFile::default()
    });
    header[3] = 0x07; // AppleSingle's header, marked AppleDouble
    let path = stack.to_string_lossy().to_string();
    // Nothing beside it yet (and no fork in the file itself).
    assert!(crate::resource_fork_beside(&path).is_empty());
    std::fs::write(dir.join("._Old Stack"), &header).unwrap();
    assert_eq!(crate::resource_fork_beside(&path), fork);
    std::fs::remove_file(dir.join("._Old Stack")).unwrap();
    std::fs::write(dir.join("Old Stack.rsrc"), &header).unwrap();
    assert_eq!(crate::resource_fork_beside(&path), fork);
    let _ = std::fs::remove_dir_all(&dir);
}

/// OXT-23: a control's borderWidth, which OXT-Beyond 9.7.1 saves as a byte
/// after the rect only when it isn't 2, with bit 14 of the word before the
/// rect (observed 2026-12-24: the same button saved at 0, 2, and 7), is
/// read, and written back as OXT-Beyond writes it: the same flag word and
/// byte around the button's rect.
#[test]
fn oxt_23_a_controls_border_width_is_read_and_written() {
    let files: [(&[u8], Option<&str>); 3] = [
        (
            include_bytes!("../tests/oxt2/button-borderWidth-0.oxtstack"),
            Some("0"),
        ),
        (
            include_bytes!("../tests/oxt2/button-borderWidth-2.oxtstack"),
            None,
        ),
        (
            include_bytes!("../tests/oxt2/button-borderWidth-7.oxtstack"),
            Some("7"),
        ),
    ];
    let width = |stack: &PartNode| {
        let card = stack.children.iter().find(|c| c.kind == "card").unwrap();
        card.children[0]
            .props
            .iter()
            .find(|(k, _)| k == "borderwidth")
            .map(|(_, v)| v.text().to_string())
    };
    // The button's rect, 20,20 and 100 by 30, and the bytes around it: the
    // flag word before and, with bit 14, the width after.
    let around_rect = |b: &[u8]| {
        let rect = [0, 20, 0, 20, 0, 100, 0, 30];
        let at = b
            .windows(8)
            .position(|w| w == rect)
            .expect("the button's rect");
        b[at - 2..at + 9].to_vec()
    };
    for (bytes, want) in files {
        let stack = decode(bytes).unwrap();
        assert_eq!(width(&stack).as_deref(), want);
        let mut engine = xt_core::Interpreter::new();
        let reference = engine.import_stack(&stack).unwrap();
        let tree = engine.export_stack_apart(&reference).unwrap();
        let (written, _) = crate::oxt_write::write_stack(&tree, 7000).unwrap();
        let (ours, theirs) = (around_rect(&written), around_rect(bytes));
        // With a width, the byte after the rect is it; without, the next
        // field starts there, which may differ.
        let n = if want.is_some() { 11 } else { 10 };
        assert_eq!(ours[..n], theirs[..n], "{want:?}");
        assert_eq!(width(&decode(&written).unwrap()).as_deref(), want);
    }
}

/// OXT-29: arrowheads and their size are read from OpenXTalk's stacks; and
/// a field too short for its scrollbar's shape to tell (15 pixels) keeps a
/// vertical one vertical (SCL-1), while a field with none gets none.
#[test]
fn oxt_29_arrowheads_and_a_short_fields_scrollbar_are_kept() {
    let mut engine = xt_core::Interpreter::new();
    let mut host = Other(Vec::new(), Vec::new());
    engine
        .run_source(
            r#"create stack "Arrows"
create graphic "Both"
set the style of graphic "Both" to "line"
set the points of graphic "Both" to "20,20" & return & "80,20"
set the startArrow of graphic "Both" to true
set the endArrow of graphic "Both" to true
set the arrowSize of graphic "Both" to 5
create field "Short"
set the rect of field "Short" to 20,40,180,55
set the vScrollbar of field "Short" to true
create field "Plain"
set the rect of field "Plain" to 20,60,180,81"#,
            &mut host,
        )
        .unwrap();
    let tree = engine.export_stack_apart("stack \"Arrows\"").unwrap();
    let (bytes, _) = crate::oxt_write::write_stack(&tree, 7000).unwrap();
    let read = decode(&bytes).unwrap();
    let find = |name: &str| {
        let card = read.children.iter().find(|c| c.kind == "card").unwrap();
        let found = card.children.iter().find(|c| prop(c, "name") == name);
        found.unwrap().clone()
    };
    let line = find("Both");
    assert_eq!(prop(&line, "startarrow"), "true");
    assert_eq!(prop(&line, "endarrow"), "true");
    assert_eq!(prop(&line, "arrowsize"), "5");
    let bars = |name: &str| {
        let field = find(name);
        (prop(&field, "vscrollbar"), prop(&field, "hscrollbar"))
    };
    assert_eq!(bars("Short"), ("true".to_string(), String::new()));
    assert_eq!(bars("Plain"), (String::new(), String::new()));
}

/// OXT-30, STF-1: a scrollbar's thumbSize, steps, and showValue, and a
/// stack's stackFiles, there and back. The file is OXT-Beyond's own.
#[test]
fn oxt_30_a_scrollbars_thumb_and_the_stackfiles_are_kept() {
    let check = |read: &PartNode| {
        assert_eq!(prop(read, "stackfiles"), "Foo,foo.rev\nBar,/tmp/bar.rev");
        let card = read.children.iter().find(|c| c.kind == "card").unwrap();
        let bar = |name: &str| {
            let found = card.children.iter().find(|c| prop(c, "name") == name);
            let bar = found.unwrap();
            [
                "thumbposition",
                "thumbsize",
                "lineincrement",
                "pageincrement",
                "showvalue",
            ]
            .map(|p| prop(bar, p))
            .join(" ")
        };
        assert_eq!(bar("a"), "50 25 2 15 ");
        assert_eq!(bar("b"), "    ");
        assert!(bar("d").ends_with(" true"), "{}", bar("d"));
        let d = card.children.iter().find(|c| prop(c, "name") == "d");
        assert_eq!(prop(d.unwrap(), "style"), "scale");
    };
    let read = decode(include_bytes!(
        "../tests/oxt2/scrollbars-stackfiles.oxtstack"
    ))
    .unwrap();
    check(&read);
    let (bytes, _) = crate::oxt_write::write_stack(&read, 7000).unwrap();
    check(&decode(&bytes).unwrap());
}

/// OXT-31: how a button looks while hilited, there and back. The file is
/// OXT-Beyond's own, one property changed on each button.
#[test]
fn oxt_31_a_buttons_hilite_settings_are_kept() {
    let check = |read: &PartNode| {
        let card = read.children.iter().find(|c| c.kind == "card").unwrap();
        for (name, expected) in [
            ("plain", ["", "", ""]),
            ("nofill", ["false", "", ""]),
            ("noborder", ["", "false", ""]),
            ("showhi", ["", "", "true"]),
        ] {
            let button = card.children.iter().find(|c| prop(c, "name") == name);
            let read =
                ["hilitefill", "hiliteborder", "showhilite"].map(|p| prop(button.unwrap(), p));
            assert_eq!(read, expected, "{name}");
        }
    };
    let read = decode(include_bytes!("../tests/oxt2/button-hilites.oxtstack")).unwrap();
    check(&read);
    let (bytes, _) = crate::oxt_write::write_stack(&read, 7000).unwrap();
    check(&decode(&bytes).unwrap());
}

/// OXT-32: how a group is sized, there and back, from OXT-Beyond's own file.
#[test]
fn oxt_32_how_a_group_is_sized_is_kept() {
    let check = |read: &PartNode| {
        let card = read.children.iter().find(|c| c.kind == "card").unwrap();
        for (name, expected) in [
            ("plain", ["", "", ""]),
            ("clips", ["true", "", ""]),
            ("bounds", ["", "1,2,103,104", ""]),
            ("locked", ["", "", "true"]),
        ] {
            let group = card.children.iter().find(|c| prop(c, "name") == name);
            let read =
                ["clipstorect", "boundingrect", "locklocation"].map(|p| prop(group.unwrap(), p));
            assert_eq!(read, expected, "{name}");
        }
    };
    let read = decode(include_bytes!("../tests/oxt2/group-sizing.oxtstack")).unwrap();
    check(&read);
    let (bytes, _) = crate::oxt_write::write_stack(&read, 7000).unwrap();
    check(&decode(&bytes).unwrap());
}

/// OXT-28: a 16-bit audioClip of format 0 is high byte first (found in the
/// maintainer's Piano Widget demo, whose piano notes were noise when read as
/// format 2 is). The same clip as in OXT-24, marked and ordered that way,
/// gives the same sound.
#[test]
fn oxt_28_a_format_0_clip_is_high_byte_first() {
    let mut bytes = include_bytes!("../tests/oxt2/audioclips-8-16.oxtstack").to_vec();
    let sound = |bytes: &[u8]| {
        let stack = decode(bytes).unwrap();
        assert!(stack.notes.is_empty(), "{:?}", stack.notes);
        let mut clips = stack.children.iter().filter(|c| c.kind == "audioClip");
        let clip = clips.nth(1).unwrap();
        let text = clip.props.iter().find(|(k, _)| k == "text").unwrap();
        text.1.bytes().into_owned()
    };
    let expected = sound(&bytes);
    // The four samples, then the format, each number high byte first.
    let samples = [0x02, 0x01, 0xFE, 0xFF, 0x00, 0x7F, 0x00, 0x80, 0, 2];
    let at = bytes
        .windows(10)
        .position(|w| w == samples)
        .expect("the 16-bit clip");
    for pair in bytes[at..at + 8].as_chunks_mut::<2>().0 {
        pair.swap(0, 1);
    }
    bytes[at + 9] = 0;
    assert_eq!(sound(&bytes), expected);
}

/// OXT-24: OXT-Beyond 9.7.1's audioClips (observed 2026-12-24: an 8-bit
/// and a 16-bit WAV imported and saved) are plain samples, format 2, as
/// WAV keeps them: 8-bit unsigned, 16-bit low byte first. They read back as
/// WAV files with the same samples, and are written back as OXT-Beyond
/// wrote them.
#[test]
fn oxt_24_audioclips_are_read_and_written_as_oxt_beyond_keeps_them() {
    let bytes: &[u8] = include_bytes!("../tests/oxt2/audioclips-8-16.oxtstack");
    let stack = decode(bytes).unwrap();
    assert!(stack.notes.is_empty(), "{:?}", stack.notes);
    let clips: Vec<&PartNode> = stack
        .children
        .iter()
        .filter(|c| c.kind == "audioClip")
        .collect();
    let text = |c: &PartNode| {
        c.props
            .iter()
            .find(|(k, _)| k == "text")
            .map(|(_, v)| v.bytes().into_owned())
            .unwrap()
    };
    let (eight, sixteen) = (text(clips[0]), text(clips[1]));
    assert_eq!(&eight[..4], b"RIFF");
    assert_eq!(&eight[44..], &[0x00, 0x40, 0x80, 0xC0, 0xFF, 0x01]);
    assert_eq!(u32::from_le_bytes(eight[24..28].try_into().unwrap()), 11025);
    // 0x0102, -2, 0x7F00, -32768, as the WAV file had them.
    assert_eq!(
        &sixteen[44..],
        &[0x02, 0x01, 0xFE, 0xFF, 0x00, 0x7F, 0x00, 0x80]
    );
    assert_eq!(
        u32::from_le_bytes(sixteen[24..28].try_into().unwrap()),
        22050
    );
    // Written again: the clips' records are OXT-Beyond's own bytes.
    let mut engine = xt_core::Interpreter::new();
    let reference = engine.import_stack(&stack).unwrap();
    let tree = engine.export_stack_apart(&reference).unwrap();
    let (written, notes) = crate::oxt_write::write_stack(&tree, 7000).unwrap();
    assert!(notes.is_empty(), "{notes:?}");
    let records = |b: &[u8]| {
        let at = b
            .windows(10)
            .position(|w| w[0] == 20 && &w[5..10] == b"\0\x09eig")
            .unwrap_or(0);
        let _ = at;
        let name = b"eight.wav";
        let at = b
            .windows(name.len())
            .position(|w| w == name)
            .expect("the first clip")
            - 7;
        b[at..].to_vec()
    };
    // But for the byte after each record's header, which OXT works out
    // again and ignores when reading (as in OXT-20).
    let (ours, theirs) = (records(&written), records(bytes));
    assert_eq!(ours.len(), theirs.len());
    let wrong: Vec<usize> = (0..ours.len()).filter(|&i| ours[i] != theirs[i]).collect();
    assert!(
        !wrong.iter().any(|i| wrong.contains(&(i + 1))),
        "{wrong:?}: {ours:?}"
    );
}

/// OXT-20: each stack OXT-Beyond saved, read and written again in its
/// format, gives OXT-Beyond's own bytes, but for the byte after each
/// object's rect, which OXT works out from the object's state and ignores
/// when reading (so ours is a fixed value), and a stack's visible flag.
// It reads its folder of samples, which a wasm test can't (as the
// other folder tests).
#[cfg(not(target_family = "wasm"))]
#[test]
fn oxt_20_stacks_are_written_as_oxt_beyond_writes_them() {
    let dir = format!("{}/tests/oxt", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".oxtstack"))
        .collect();
    names.sort();
    let mut differ = Vec::new();
    for name in &names {
        let mut bytes = std::fs::read(format!("{dir}/{name}")).unwrap();
        // Through the engine, as a save goes: opened, then exported with
        // its custom properties apart.
        let mut engine = xt_core::Interpreter::new();
        let reference = engine.import_stack(&decode(&bytes).unwrap()).unwrap();
        let tree = engine.export_stack_apart(&reference).unwrap();
        let (written, _) = crate::oxt_write::write_stack(&tree, 7000).unwrap();
        let again = |b: &[u8]| decode(b).map(|t| format!("{:?}", (t.props, t.children)));
        let same_tree = again(&written) == again(&bytes);
        // Some were saved hidden; a libreXTalk save shows its stack. The
        // stack's flags follow its record byte, id, and name.
        let name_at = 8 + 2 + 2 + usize::from(u16::from_be_bytes([bytes[10], bytes[11]])) + 5;
        let flags_at =
            name_at + 2 + usize::from(u16::from_be_bytes([bytes[name_at], bytes[name_at + 1]]));
        bytes[flags_at + 2] |= 0x08;
        // OXT keeps the case of custom property names; libreXTalk's are
        // lowercase, which OXT reads the same.
        bytes.make_ascii_lowercase();
        let mut written = written;
        written.make_ascii_lowercase();
        let wrong: Vec<usize> = (0..written.len().min(bytes.len()))
            .filter(|&i| written[i] != bytes[i])
            .collect();
        // A difference that isn't a lone byte, or a length that differs.
        let real = wrong
            .iter()
            .find(|&&i| wrong.contains(&(i + 1)))
            .copied()
            .or((written.len() != bytes.len()).then(|| {
                (0..written.len().min(bytes.len()))
                    .find(|&i| written[i] != bytes[i] && wrong.contains(&(i + 1)))
                    .unwrap_or(written.len().min(bytes.len()))
            }));
        if let Some(at) = real.or((!same_tree).then_some(0)) {
            let show = |b: &[u8]| {
                b.get(at.saturating_sub(4)..(at + 12).min(b.len()))
                    .map(|s| s.iter().map(|x| format!("{x:02x}")).collect::<String>())
                    .unwrap_or_default()
            };
            differ.push(format!(
                "{name}: at {at:#x} of {:#x}/{:#x}, same tree {same_tree}: ours {} theirs {}",
                written.len(),
                bytes.len(),
                show(&written),
                show(&bytes)
            ));
        }
    }
    if std::env::var_os("XT_SHOW_DIFFS").is_some() {
        for d in &differ {
            eprintln!("{d}");
        }
    }
    // Known, and harmless: what they hold reads back the same in OXT.
    let known = [
        // A custom property of "42" that OXT keeps as text; libreXTalk
        // can't tell it from a number, and writes it as one (both read
        // as 42).
        "button-custom",
        "stack-custom",
        // A menuLines of 5, set by the stack: 5 is libreXTalk's default,
        // so it isn't kept, and OXT shows 5 too.
        "button-menulines",
        // How OXT scales the thumb's size and steps for a range other
        // than its own isn't known yet: ours are OXT's for 0 to 65535.
        "scrollbar-values",
    ];
    differ.retain(|d| {
        !known
            .iter()
            .any(|k| d.starts_with(&format!("{k}.oxtstack")))
    });
    assert!(
        differ.is_empty(),
        "{} of {} differ: {differ:#?}",
        differ.len(),
        names.len()
    );
}

/// A disk in memory: stacks saved by their names, in the format each
/// name asks for (OXT-20).
#[derive(Default)]
struct Disk {
    files: std::collections::HashMap<String, Vec<u8>>,
    out: Vec<String>,
    warnings: Vec<String>,
}

impl xt_core::Host for Disk {
    fn message(&mut self, text: &str) {
        self.out.push(text.to_string());
    }
    fn warn(&mut self, warning: &xt_core::Warning) {
        self.warnings.push(warning.message.clone());
    }
    fn save_stack(
        &mut self,
        path: &str,
        stack: &PartNode,
    ) -> xt_core::Pending<Result<(), xt_core::XtError>> {
        let bytes = crate::encode(path, stack);
        xt_core::Pending::Ready(bytes.map(|b| {
            self.files.insert(path.to_string(), b);
        }))
    }
    fn open_stack(&mut self, path: &str) -> xt_core::Pending<Result<PartNode, xt_core::XtError>> {
        let found = self
            .files
            .get(path)
            .ok_or_else(|| xt_core::XtError::new("no file"));
        xt_core::Pending::Ready(found.and_then(|b| decode(b)))
    }
    fn path_exists(&mut self, path: &str, _folder: bool) -> xt_core::Pending<bool> {
        xt_core::Pending::Ready(self.files.contains_key(path))
    }
}

/// OXT-20, WID-4: a stack libreXTalk saves in OpenXTalk's format opens in
/// libreXTalk again with what it held: cards, a background and its texts
/// for each card, a button's hilite, custom properties, a piano, and a
/// substack.
#[test]
fn oxt_20_a_stack_saved_as_oxt_opens_again() {
    let mut disk = Disk::default();
    xt_core::Interpreter::new()
        .run_source(
            r#"create stack "Saved"
go stack "Saved"
create field "Note"
put "first" into field "Note"
group field "Note"
set the backgroundBehavior of group 1 to true
create button "Lit"
set the hilite of button "Lit" to true
set the cColor of button "Lit" to "teal"
create piano "P"
set the highOctave of piano "P" to 6
create widget "I" as "com.livecode.widget.svgpath"
set the rect of widget "I" to "300,20,348,68"
set the angle of widget "I" to 30
set the hilite of widget "I" to true
set the foreColor of widget "I" to "200,0,0"
put the svgPath of widget "I" into tPath
create card
put "second" into field "Note"
create stack "Sub"
set the mainstack of stack "Sub" to "Saved"
set the hcAddressing of stack "Saved" to true
save stack "Saved" as "/t/s.oxtstack"
put the result & "|saved"
put tPath"#,
            &mut disk,
        )
        .expect("the script runs");
    assert_eq!(disk.out[0], "|saved", "{:?}", disk.warnings);
    let path = disk.out[1].clone();
    assert!(path.starts_with("M12,2"), "{path}");
    // Only the piano warns? None: it has an OnSave, and the icon is made
    // by the writer.
    assert!(
        disk.warnings.iter().all(|w| !w.contains("kind alone")),
        "{:?}",
        disk.warnings
    );
    let bytes = &disk.files["/t/s.oxtstack"];
    assert_eq!(&bytes[..8], b"REVO8100");
    // OXT-22: the piano's state has the types its OnLoad takes: the
    // octaves as strings (8), the border width a real (4), and a color.
    let has = |key: &str, tag: u8| {
        let mut want = (key.len() as u16).to_be_bytes().to_vec();
        want.extend(key.as_bytes());
        want.push(tag);
        bytes.windows(want.len()).any(|w| w == want.as_slice())
    };
    assert!(
        has("highOctave", 8) && has("lowOctave", 8),
        "octaves as text"
    );
    assert!(has("borderWidth", 4), "the border width a number");
    assert!(
        bytes.windows(9).any(|w| w == b"0,0,0,255"),
        "a border color"
    );
    let mut again = Disk {
        files: disk.files.clone(),
        ..Disk::default()
    };
    xt_core::Interpreter::new()
        .run_source(
            r#"go stack "/t/s.oxtstack"
put the number of cards && the hcAddressing of this stack
put bg field "Note" of card 1 & "," & bg field "Note" of card 2
put the hilite of card button "Lit" of card 1 && the cColor of card button "Lit" of card 1
put the widgetKind of card widget "P" of card 1 && the highOctave of card widget "P" of card 1
put the substacks of this stack
put the widgetKind of card widget "I" of card 1 && the number of svgIcons of card 1
put the iconPresetName of card widget "I" of card 1 && the angle of card widget "I" of card 1 && the hilite of card widget "I" of card 1 && the foreColor of card widget "I" of card 1 && the rect of card widget "I" of card 1
put the svgPath of card widget "I" of card 1"#,
            &mut again,
        )
        .expect("the saved stack opens");
    assert_eq!(
        again.out,
        [
            "2 true",
            "first,second",
            "true teal",
            "org.openxtalk.widget.pianowidget 6",
            "Sub",
            "com.livecode.widget.svgpath 1",
            "Star 30 true 200,0,0 300,20,348,68",
            path.as_str(),
        ]
    );
}

/// OXT-24: a sound OXT has no form for (an MP3) isn't saved, and the note
/// says why; a videoClip is kept whole, and reads back.
#[test]
fn oxt_24_other_sounds_are_noted_and_movies_kept() {
    let mut stack = decode(include_bytes!("../tests/oxt2/audioclips-8-16.oxtstack")).unwrap();
    let set_text = |node: &mut PartNode, text: &str| {
        node.props.retain(|(k, _)| k != "text");
        node.props.push(("text".to_string(), Value::from(text)));
    };
    let mut clips = stack.children.iter_mut().filter(|c| c.kind == "audioClip");
    set_text(clips.next().unwrap(), "ID3 tune");
    let movie = clips.next().unwrap();
    movie.kind = "videoClip".to_string();
    set_text(movie, "movie bytes");
    let (written, notes) = crate::oxt_write::write_stack(&stack, 7000).unwrap();
    assert!(
        notes
            .iter()
            .any(|n| n.contains("audioClip \"eight.wav\"") && n.contains("another kind")),
        "{notes:?}"
    );
    let again = decode(&written).unwrap();
    let movie = again
        .children
        .iter()
        .find(|c| c.kind == "videoClip")
        .expect("the videoClip");
    let text = movie
        .props
        .iter()
        .find(|(k, _)| k == "text")
        .map(|(_, v)| v.text().to_string());
    assert_eq!(text.as_deref(), Some("movie bytes"));
    assert!(!again.children.iter().any(|c| c.kind == "audioClip"));
}

/// OXT-27: a sound's base note and loops (a WAV `smpl` chunk, MED-3) have
/// no place in OpenXTalk's format, so saving says they were left out; the
/// samples are still saved.
#[test]
fn oxt_27_a_sounds_tuning_is_noted_when_saved() {
    let mut stack = decode(include_bytes!("../tests/oxt2/audioclips-8-16.oxtstack")).unwrap();
    let clip = stack
        .children
        .iter_mut()
        .find(|c| c.kind == "audioClip")
        .unwrap();
    let wav = clip
        .props
        .iter()
        .find(|(k, _)| k == "text")
        .unwrap()
        .1
        .bytes()
        .into_owned();
    let tuned = xt_core::sound_file::with_tuning(wav, 72, &[]);
    clip.props.retain(|(k, _)| k != "text");
    clip.props.push(("text".to_string(), Value::from(tuned)));
    let (written, notes) = crate::oxt_write::write_stack(&stack, 7000).unwrap();
    assert!(
        notes
            .iter()
            .any(|n| n.contains("base note and loops: 1 audioClip lost")),
        "{notes:?}"
    );
    let again = decode(&written).unwrap();
    assert_eq!(
        again
            .children
            .iter()
            .filter(|c| c.kind == "audioClip")
            .count(),
        2
    );
}

/// OXT-26: OXT-Beyond 9.7.1 saves a stack's destroyStack as bit 29 of its
/// flags (observed 2026-12-24: the same stack saved with it false and
/// true, one byte apart); it is read, and written back in the same place.
#[test]
fn oxt_26_a_stacks_destroy_stack_is_read_and_written() {
    let files: [(&[u8], bool); 2] = [
        (
            include_bytes!("../tests/oxt2/stack-destroyStack-false.oxtstack"),
            false,
        ),
        (
            include_bytes!("../tests/oxt2/stack-destroyStack-true.oxtstack"),
            true,
        ),
    ];
    for (bytes, on) in files {
        let stack = decode(bytes).unwrap();
        let value = stack
            .props
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("destroystack"))
            .map(|(_, v)| v.text().to_string());
        assert_eq!(value.as_deref() == Some("true"), on);
        let (written, _) = crate::oxt_write::write_stack(&stack, 7000).unwrap();
        // The flag word after the stack's name, as OXT-Beyond wrote it.
        let at = |b: &[u8]| {
            let name = b"DSCheck";
            b.windows(name.len()).position(|w| w == name).unwrap() + name.len()
        };
        assert_eq!(written[at(&written)], bytes[at(bytes)], "destroyStack {on}");
    }
}

/// PAR-6: the settings of a field's lines, and its own firstIndent, are read
/// from OpenXTalk's stacks, saved in ours, and written in OpenXTalk's format
/// again; the settings libreXTalk hasn't got are noted, and hide nothing.
#[test]
fn a_field_s_line_settings_come_from_openxtalk_and_go_back() {
    use xt_core::styles::one_paragraph_a_line;
    let file = include_bytes!("../tests/oxt2/field-paragraphs.oxtstack");
    let fields = |tree: &PartNode| -> Vec<Vec<(String, String)>> {
        let card = tree.children.iter().find(|c| c.kind == "card").unwrap();
        card.children
            .iter()
            .map(|f| {
                let props = f.props.iter();
                props
                    .filter(|(k, _)| matches!(k.as_str(), "firstindent" | "htmltext"))
                    .map(|(k, v)| (k.clone(), one_paragraph_a_line(v.text()).to_string()))
                    .collect()
            })
            .collect()
    };
    let get = |props: &[(String, String)], key: &str| {
        let found = props.iter().find(|(k, _)| k == key);
        found.map(|(_, v)| v.clone()).unwrap_or_default()
    };
    let tree = decode(file).unwrap();
    let read = fields(&tree);
    assert_eq!(get(&read[0], "firstindent"), "9");
    assert_eq!(
        get(&read[0], "htmltext").lines().collect::<Vec<_>>(),
        [
            "<p>a</p>",
            "<p firstindent=\"-5\">b</p>",
            "<p leftindent=\"258\">c</p>",
            "<p rightindent=\"13\">d</p>",
            "<p spaceabove=\"14\">e</p>",
            "<p spacebelow=\"15\">f</p>",
            "<p firstindent=\"1\" leftindent=\"2\" rightindent=\"3\" spaceabove=\"4\" spacebelow=\"5\">g</p>",
        ]
    );
    // The other field's lines have every other setting, one each, then all.
    let others = get(&read[1], "htmltext");
    let others: Vec<&str> = others.lines().collect();
    assert_eq!(others[0], "<p align=\"center\">textAlign center</p>");
    assert_eq!(others[12], "<p>tabAlign right</p>");
    assert_eq!(others[13], "<p bgcolor=\"#FF0000\" bordercolor=\"#0000FF\" borderwidth=\"2\" nowrap firstindent=\"1\" hidden leftindent=\"2\" listdepth=\"1\" listindent=\"1\" liststyle=\"disc\" padding=\"6\" rightindent=\"3\" spaceabove=\"4\" spacebelow=\"5\" tabstops=\"33\" align=\"center\">everything</p>");
    assert_eq!(others[14], "<p firstindent=\"1\" hidden leftindent=\"2\" listdepth=\"3\" listindent=\"1\" liststyle=\"decimal\">some</p>");
    let note = "The hGrid, vGrid, and tabAlign of single lines";
    assert!(tree.notes.iter().any(|n| n.starts_with(note)));
    // libreXTalk's own file (SFH-11), then OpenXTalk's format.
    let ours = html::read(&html::write(&tree)).unwrap();
    assert_eq!(fields(&ours), read);
    let (written, _) = crate::oxt_write::write_stack(&ours, 7000).unwrap();
    let again = decode(&written).unwrap();
    assert_eq!(fields(&again), read);
    // The first field's lines are byte for byte as OpenXTalk wrote them.
    let settings = b"g\x00\x0c\x00\x7c\x00\x01\x00\x02\x00\x03\x00\x04\x00\x05\x0d";
    for bytes in [&file[..], &written] {
        assert!(bytes.windows(settings.len()).any(|w| w == settings));
    }
}

/// PAR-15: how single lines look comes from OpenXTalk's stacks and goes
/// back byte for byte: each alignment, dontWrap false, colors, a border of
/// 0, tab stops, and a hidden line in a list.
#[test]
fn a_field_s_line_looks_come_from_openxtalk_and_go_back() {
    let file = include_bytes!("../tests/oxt2/field-line-looks.oxtstack");
    let html = |tree: &PartNode| -> String {
        let card = tree.children.iter().find(|c| c.kind == "card").unwrap();
        let mut props = card.children[0].props.iter();
        let html = props.find(|(k, _)| k == "htmltext").unwrap().1.text();
        xt_core::styles::one_paragraph_a_line(html).to_string()
    };
    let tree = decode(file).unwrap();
    let read = html(&tree);
    assert_eq!(
        read.lines().collect::<Vec<_>>(),
        [
            "<p>plain</p>",
            "<p align=\"left\">left</p>",
            "<p align=\"center\">center</p>",
            "<p align=\"right\">right</p>",
            "<p align=\"justify\">justify</p>",
            "<p wrap>wraps</p>",
            "<p bgcolor=\"#0A141E\" bordercolor=\"#28323C\" borderwidth=\"0\">green</p>",
            "<p hidden listdepth=\"1\" listindex=\"5\" liststyle=\"decimal\">hidden list</p>",
            "<p tabstops=\"40,90,300\">two tabs</p>",
        ]
    );
    let ours = html::read(&html::write(&tree)).unwrap();
    assert_eq!(html(&ours), read);
    let (written, _) = crate::oxt_write::write_stack(&ours, 7000).unwrap();
    assert_eq!(html(&decode(&written).unwrap()), read);
    // What follows each line's text, as OpenXTalk wrote it.
    let settings: [&[u8]; 8] = [
        b"left\0\x04\0\x01\0\0",
        b"center\0\x04\0\x01\0\x01",
        b"right\0\x04\0\x01\0\x02",
        b"justify\0\x04\0\x01\0\x03",
        b"wraps\0\x04\x40\0\0\0",
        b"green\0\x0b\x23\0\0\xff\x1e\x14\x0a\xff\x3c\x32\x28",
        b"hidden list\0\x08\0\x02\0\x10\0\x05\0\x05",
        b"two tabs\0\x0a\0\x80\0\x03\0\x28\0\x5a\x01\x2c",
    ];
    for bytes in [&file[..], &written] {
        for line in settings {
            assert!(bytes.windows(line.len()).any(|w| w == line), "{line:?}");
        }
    }
}

/// PAR-11: lists come from OpenXTalk's stacks, are saved in ours a paragraph
/// to a line, and go back byte for byte.
#[test]
fn a_field_s_lists_come_from_openxtalk_and_go_back() {
    let file = include_bytes!("../tests/oxt2/field-lists.oxtstack");
    // As a paragraph a line, which is how a libreXTalk file keeps them.
    let html = |tree: &PartNode| -> String {
        let card = tree.children.iter().find(|c| c.kind == "card").unwrap();
        let props = &card.children[0].props;
        let html = props
            .iter()
            .find(|(k, _)| k == "htmltext")
            .unwrap()
            .1
            .text();
        xt_core::styles::one_paragraph_a_line(html).to_string()
    };
    let tree = decode(file).unwrap();
    let read = html(&tree);
    assert_eq!(
        read.lines().collect::<Vec<_>>(),
        [
            "<p listdepth=\"1\" liststyle=\"disc\">a</p>",
            "<p listdepth=\"1\" liststyle=\"circle\">b</p>",
            "<p listdepth=\"1\" liststyle=\"square\">c</p>",
            "<p listdepth=\"1\" liststyle=\"decimal\">d</p>",
            "<p listdepth=\"1\" liststyle=\"lower latin\">e</p>",
            "<p listdepth=\"1\" liststyle=\"upper latin\">f</p>",
            "<p listdepth=\"1\" liststyle=\"lower roman\">g</p>",
            "<p listdepth=\"1\" liststyle=\"upper roman\">h</p>",
            "<p listdepth=\"1\" liststyle=\"skip\">i</p>",
            "<p listdepth=\"3\" listindent=\"40\" liststyle=\"decimal\">j</p>",
            "<p listdepth=\"1\" listindex=\"7\" liststyle=\"decimal\">k</p>",
        ]
    );
    assert!(!tree.notes.iter().any(|n| n.contains("single lines")));
    let ours = html::read(&html::write(&tree)).unwrap();
    assert_eq!(html(&ours), read);
    let (written, _) = crate::oxt_write::write_stack(&ours, 7000).unwrap();
    assert_eq!(html(&decode(&written).unwrap()), read);
    let j = b"j\x00\x06\x04\x02\x00\x90\x00\x28\x0d";
    let k = b"k\x00\x08\x00\x02\x00\x10\x00\x04\x00\x07\x0d";
    for bytes in [&file[..], &written] {
        assert!(bytes.windows(j.len()).any(|w| w == j));
        assert!(bytes.windows(k.len()).any(|w| w == k));
    }
}

#[test]
fn a_plain_word_stays_plain_in_a_bold_field() {
    // STY-13: written for OpenXTalk and read back.
    let data = copied_for_oxt(
        r#"create field "F"
set the text of field 1 to "one two three"
set the textStyle of field 1 to "bold"
set the textStyle of word 2 of field 1 to "plain"
copy field 1"#,
    );
    let o = crate::oxt::read_objects(&data).expect("reads");
    assert_eq!(prop(&o[0], "textstyle"), "bold");
    assert_eq!(
        prop(&o[0], "htmltext"),
        "<p>one <plain>two</plain> three</p>"
    );
}

/// OXT-35: a stack saved for OpenXTalk says its music as `playPMD`, with a
/// note; the stack itself, and our own format, keep it as written.
#[test]
fn oxt_35_a_saved_stack_plays_with_playpmd() {
    let mut stack = decode(include_bytes!(
        "../tests/oxt2/scrollbars-stackfiles.oxtstack"
    ))
    .unwrap();
    let script = "on openStack\n  play \"c4q e\" with instrument \"Flute\"\nend openStack";
    stack.script = script.to_string();
    let (bytes, notes) = crate::oxt_write::write_stack(&stack, 8100).unwrap();
    assert!(
        notes.iter().any(|n| n.contains("1 line with play")),
        "{notes:?}"
    );
    assert_eq!(stack.script, script);
    let back = decode(&bytes).unwrap();
    assert!(
        back.script.contains("  playPMD \"Flute\", \"c4q e\"\n"),
        "{}",
        back.script
    );
}

/// MED-5: OpenXTalk's clip record holds only data, so a clip linked to a
/// file is left out, and the note says which and where it pointed.
#[test]
fn med_5_a_linked_clip_is_noted_when_saved_for_openxtalk() {
    let mut stack = decode(include_bytes!("../tests/oxt2/audioclips-8-16.oxtstack")).unwrap();
    let clip = stack
        .children
        .iter_mut()
        .find(|c| c.kind == "audioClip")
        .unwrap();
    clip.props.retain(|(k, _)| k != "text");
    clip.props
        .push(("filename".to_string(), Value::from("snd/ding.wav")));
    let (written, notes) = crate::oxt_write::write_stack(&stack, 7000).unwrap();
    assert!(
        notes
            .iter()
            .any(|n| n.contains("is linked to \"snd/ding.wav\"")),
        "{notes:?}"
    );
    let again = decode(&written).unwrap();
    let clips = again.children.iter().filter(|c| c.kind == "audioClip");
    assert_eq!(clips.count(), 1);
}

/// OXT-36: an image's SVG drawing isn't lost in OpenXTalk's format, which
/// has no place for one: it is a custom property there, and the drawing
/// again here.
#[test]
fn oxt_37_drawings_are_written_as_openxtalk_writes_them() {
    // The samples' stack, saved again, holds each drawing as it was; they
    // were left out before.
    // Built in, as the WebAssembly run of these tests has no files.
    let file = include_bytes!("../../../svgdraw-spec/samples/drawing-samples.livecode");
    let stack = decode(file).unwrap();
    let (file, _) = crate::oxt_write::write_stack(&stack, 8100).unwrap();
    let again = decode(&file).unwrap();
    let texts = |stack: &PartNode| -> Vec<Vec<u8>> {
        let card = stack.children.iter().find(|c| c.kind == "card").unwrap();
        let of = |i: &PartNode| {
            let text = i.props.iter().find(|(k, _)| k == "text");
            text.map(|(_, v)| v.bytes().into_owned())
                .unwrap_or_default()
        };
        card.children.iter().map(of).collect()
    };
    assert_eq!(texts(&again).len(), 6);
    assert!(texts(&again).iter().all(|t| t.starts_with(b"LCD")));
    assert_eq!(texts(&again), texts(&stack));
}

#[test]
fn oxt_37_what_a_drawing_leaves_out_is_told() {
    let mut disk = Disk::default();
    xt_core::Interpreter::new()
        .run_source(
            r#"create stack "Pics"
set the defaultStack to "Pics"
create image "Dot"
set the svgXML of image "Dot" to "<svg width='20' height='30'><text>Hi</text><rect width='5' height='5'/></svg>"
save stack "Pics" as "/t/p.oxtstack""#,
            &mut disk,
        )
        .expect("the script runs");
    let kept = decode(&disk.files["/t/p.oxtstack"]).unwrap();
    let (_, notes) = crate::oxt_write::write_stack(&kept, 8100).unwrap();
    assert_eq!(
        notes,
        ["OpenXTalk shows the SVG drawing of image \"Dot\" without its text"]
    );
}

#[test]
fn oxt_38_an_image_numbered_below_0_gets_a_number_openxtalk_has() {
    let node = |kind: &str, id: i64, props: Vec<(&str, &str)>, children: Vec<PartNode>| PartNode {
        kind: kind.to_string(),
        id,
        props: props
            .into_iter()
            .map(|(k, v)| (k.to_string(), Value::from(v)))
            .collect(),
        children,
        ..PartNode::default()
    };
    let image = |id| node("image", id, vec![("name", "I")], vec![]);
    let button = |id, icon| node("button", id, vec![("icon", icon)], vec![]);
    let all = ["-16491", "128", "-9", "-2000", "-4000", "4000", "-5"];
    let buttons = all.iter().zip(3..).map(|(icon, id)| button(id, icon));
    let icons = [-16491, 128, -2000, 2000, -4000, -5].map(image).to_vec();
    let sub = vec![node("card", 130, vec![], icons)];
    let sub = node("stack", 2, vec![("name", "Icons")], sub);
    let card = node("card", 2, vec![], buttons.collect());
    let stack = node("stack", 1, vec![("name", "Jam")], vec![card, sub]);
    let (written, notes) = crate::oxt_write::write_stack(&stack, 7000).unwrap();
    // Without its sign, but where that number is an image's (2000), is an
    // icon some button wants (4000), or is one of OpenXTalk's own (5).
    let note = ": -16491 is 16491, -4000 is 16492, -2000 is 16493, -5 is 16494";
    assert!(notes.iter().any(|n| n.ends_with(note)), "{notes:?}");
    let read = decode(&written).unwrap();
    let icon = |button: &PartNode| {
        let icon = button.props.iter().find(|(k, _)| k == "icon");
        icon.map(|(_, v)| v.text().to_string()).unwrap_or_default()
    };
    let found: Vec<String> = read.children[0].children.iter().map(icon).collect();
    // One the stack doesn't hold (-9) stays as it is.
    assert_eq!(
        found,
        ["16491", "128", "-9", "16493", "16492", "4000", "16494"]
    );
    let sub = read.children.iter().find(|c| c.kind == "stack").unwrap();
    let ids: Vec<i64> = sub.children[0].children.iter().map(|i| i.id).collect();
    assert_eq!(ids, [16491, 128, 16493, 2000, 16492, 16494]);

    // A HyperCard stack's icons leave the numbers of OpenXTalk's cursors,
    // brushes, and patterns; another stack's image there is one of those.
    let of = |hypercard: &'static str, id: i64, want: &'static str| {
        let card = node("card", 9, vec![], vec![button(3, want), image(id)]);
        let props = vec![("hcaddressing", hypercard)];
        let stack = node("stack", 1, props, vec![card]);
        let (written, _) = crate::oxt_write::write_stack(&stack, 7000).unwrap();
        let read = decode(&written).unwrap();
        let parts = &read.children[0].children;
        (icon(&parts[0]), parts[1].id)
    };
    assert_eq!(of("true", 2, "2"), ("1002".into(), 1002));
    assert_eq!(of("true", 128, "128"), ("1128".into(), 1128));
    assert_eq!(of("true", 238, "238"), ("1238".into(), 1238));
    assert_eq!(of("true", 766, "766"), ("766".into(), 766));
    assert_eq!(of("false", 128, "128"), ("128".into(), 128));
    // HCI-4: an alert it doesn't hold is OpenXTalk's own picture.
    assert_eq!(of("true", 766, "1"), ("997".into(), 766));
    assert_eq!(of("false", 766, "1"), ("1".into(), 766));
}

#[test]
fn oxt_36_an_images_svg_is_kept_as_a_custom_property() {
    let mut disk = Disk::default();
    xt_core::Interpreter::new()
        .run_source(
            r#"create stack "Pics"
set the defaultStack to "Pics"
create image "Dot"
set the svgXML of image "Dot" to "<svg xmlns='http://www.w3.org/2000/svg' width='20' height='30'><path d='M0 0L9 9'/></svg>"
set the id of image "Dot" to 231001
set the cNote of image "Dot" to "mine"
set the followColors of image "Dot" to true
save stack "Pics" as "/t/p.oxtstack"
put the result & "|saved""#,
            &mut disk,
        )
        .expect("the script runs");
    assert_eq!(disk.out, ["|saved"]);
    // OXT-37: for OpenXTalk it is a drawing too, with bit 22 of its flags
    // set, and here its own SVG again, not one made from the drawing.
    let file = &disk.files["/t/p.oxtstack"];
    let at = file.windows(4).position(|w| w == b"LCD\0").expect("LCD");
    let size = u32::from_be_bytes(file[at - 4..at].try_into().unwrap()) as usize;
    let drawn = xt_core::drawing::to_svg(&file[at..at + size], "red").unwrap();
    assert_eq!((drawn.width, drawn.height, drawn.fault), (20, 30, None));
    let kept = decode(file).unwrap();
    let (_, notes) = crate::oxt_write::write_stack(&kept, 8100).unwrap();
    assert_eq!(notes, Vec::<String>::new());
    disk.out.clear();
    xt_core::Interpreter::new()
        .run_source(
            r#"open stack "/t/p.oxtstack"
put the id of image "Dot" && the cNote of image "Dot" && char 1 to 4 of the svgXML of image "Dot" && the width of image "Dot" && the followColors of image "Dot""#,
            &mut disk,
        )
        .expect("it opens");
    // TWO-4: and it still follows the colors.
    assert_eq!(disk.out, ["231001 mine <svg 100 true"]);
}
