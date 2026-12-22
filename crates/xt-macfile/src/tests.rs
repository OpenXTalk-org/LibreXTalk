use crate::*;

fn stack_file() -> MacFile {
    MacFile {
        name: b"Home".to_vec(),
        file_type: *b"STAK",
        creator: *b"WILD",
        data: (0..=255u8).cycle().take(700).collect(),
        rsrc: resource::write(&[
            resource::Resource {
                kind: *b"ICON",
                id: 9831,
                name: b"Plane".to_vec(),
                data: vec![0xff; 128],
            },
            resource::Resource {
                kind: *b"ICON",
                id: 1,
                name: vec![],
                data: vec![1, 2, 3],
            },
            resource::Resource {
                kind: *b"snd ",
                id: 7,
                name: b"Boing".to_vec(),
                data: vec![0x90; 10],
            },
        ]),
    }
}

#[test]
fn macbinary_gives_back_the_name_type_and_both_forks() {
    // MAF-4
    let file = stack_file();
    let out = unwrap(&macbinary::write(&file)).expect("MacBinary");
    assert_eq!(out.format, "MacBinary");
    assert_eq!(out.files, vec![file]);
    assert!(out.notes.is_empty());
}

#[test]
fn text_and_pictures_are_not_taken_for_macbinary() {
    assert!(unwrap(b"<!doctype html><html></html>").is_none());
    assert!(unwrap(&[0u8; 300]).is_none());
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.resize(400, 7);
    assert!(unwrap(&png).is_none());
}

#[test]
fn binhex_decodes_with_its_runs_and_checks() {
    // MAF-6
    let file = stack_file();
    let text = binhex::write(&file);
    let out = unwrap(&text).expect("BinHex");
    assert_eq!(out.format, "BinHex");
    assert_eq!(out.files, vec![file]);
    // 0x90 then a count repeats the byte before it.
    assert_eq!(
        binhex::unrun(&[0x11, 0x22, 0x90, 0x06, 0x33]),
        vec![0x11, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x33]
    );
    assert_eq!(
        binhex::unrun(&[0x11, 0x90, 0x00, 0x33]),
        vec![0x11, 0x90, 0x33]
    );
}

#[test]
fn damaged_binhex_is_refused_with_a_note() {
    // MAF-2: never opened damaged, never dropped without a word.
    let mut text = binhex::write(&stack_file());
    let at = text.len() / 2;
    text[at] = if text[at] == b'A' { b'B' } else { b'A' };
    let out = unwrap(&text).expect("still BinHex");
    assert!(out.files.is_empty());
    assert!(
        out.notes[0].contains("damaged") || out.notes[0].contains("check"),
        "{:?}",
        out.notes
    );
}

#[test]
fn applesingle_and_appledouble_give_the_forks_they_hold() {
    // MAF-5
    let file = stack_file();
    let mut b = vec![0x00, 0x05, 0x16, 0x00, 0x00, 0x02, 0x00, 0x00];
    b.extend_from_slice(&[0; 16]);
    b.extend_from_slice(&4u16.to_be_bytes());
    let entries: [(u32, &[u8]); 4] = [
        (3, &file.name),
        (9, b"STAKWILD\0\0\0\0\0\0\0\0"),
        (2, &file.rsrc),
        (1, &file.data),
    ];
    let mut at = 26 + 12 * entries.len();
    let mut bodies = Vec::new();
    for (id, body) in entries {
        b.extend_from_slice(&id.to_be_bytes());
        b.extend_from_slice(&(at as u32).to_be_bytes());
        b.extend_from_slice(&(body.len() as u32).to_be_bytes());
        at += body.len();
        bodies.extend_from_slice(body);
    }
    b.extend_from_slice(&bodies);
    let out = unwrap(&b).expect("AppleSingle");
    assert_eq!(out.format, "AppleSingle");
    assert_eq!(out.files, vec![file.clone()]);
    b[3] = 0x07;
    assert_eq!(unwrap(&b).expect("AppleDouble").format, "AppleDouble");
}

#[test]
fn a_wrapper_inside_a_wrapper_is_unwrapped_too() {
    // MAF-3: MacBinary inside BinHex, as .bin.hqx files were.
    let file = stack_file();
    let inner = MacFile {
        name: b"Home.bin".to_vec(),
        file_type: *b"BINA",
        creator: *b"????",
        data: macbinary::write(&file),
        rsrc: vec![],
    };
    let out = unwrap(&binhex::write(&inner)).expect("BinHex");
    assert_eq!(out.files, vec![file]);
}

#[test]
fn a_resource_fork_lists_each_resource_with_its_type_id_name_and_data() {
    // MAF-7
    let list = resource::read(&stack_file().rsrc).expect("resources");
    assert_eq!(list.len(), 3);
    assert_eq!(
        (
            list[0].kind,
            list[0].id,
            list[0].name.as_slice(),
            list[0].data.len()
        ),
        (*b"ICON", 9831, &b"Plane"[..], 128)
    );
    assert_eq!(
        (list[1].id, list[1].name.is_empty(), list[1].data.as_slice()),
        (1, true, &[1u8, 2, 3][..])
    );
    assert_eq!(
        (list[2].kind, list[2].name.as_slice()),
        (*b"snd ", &b"Boing"[..])
    );
    assert!(resource::read(&[]).unwrap().is_empty());
    assert!(resource::read(&[0, 0, 1]).is_err());
}
