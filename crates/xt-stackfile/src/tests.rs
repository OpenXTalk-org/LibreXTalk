//! Tests for the stack file formats.

use crate::{decode, encode, format_for_path, html, Format, PartNode};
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
    let field = &stack.children[1].children[0];
    assert_eq!(
        field.props,
        vec![("text".to_string(), Value::from("one bold word\ntwo"))]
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
    let expected = r#"    <xt-button id="3" name="OK">
      <xt-prop name="profile" type="array">
        {
          "langs": [
            "xTalk",
            "Rust &amp; &lt;Wasm&gt;"
          ],
          "name": "Ada",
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
    // A behavior can't be kept, and the notes say so.
    let with = decode(b"script \"Lib\" with behavior \"Base\"\non x\nend x").unwrap();
    assert!(
        with.notes[0].contains("behavior (stack \"Base\")"),
        "{:?}",
        with.notes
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
    // decode says what it is and what isn't built yet.
    let err = decode(&stack(b"REVO8100", 3)).unwrap_err();
    assert!(
        err.message.contains("file format 8100") && err.message.contains("isn't built yet"),
        "{}",
        err.message
    );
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
