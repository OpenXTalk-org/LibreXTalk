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

/// A B*-tree node of 512 bytes with these records, and the offsets list at
/// its end.
fn node(flink: u32, kind: u8, records: &[Vec<u8>]) -> Vec<u8> {
    let mut n = vec![0u8; 512];
    n[0..4].copy_from_slice(&flink.to_be_bytes());
    n[8] = kind;
    n[10..12].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut at = 14;
    for (i, r) in records.iter().enumerate() {
        n[512 - 2 * (i + 1)..512 - 2 * i].copy_from_slice(&(at as u16).to_be_bytes());
        n[at..at + r.len()].copy_from_slice(r);
        at += r.len();
    }
    let i = records.len();
    n[512 - 2 * (i + 1)..512 - 2 * i].copy_from_slice(&(at as u16).to_be_bytes());
    n
}

/// A header node whose first leaf is node 1, or none.
fn header_node(first_leaf: u32) -> Vec<u8> {
    let mut n = node(0, 1, &[]);
    n[0x18..0x1c].copy_from_slice(&first_leaf.to_be_bytes());
    n[0x20..0x22].copy_from_slice(&512u16.to_be_bytes());
    n
}

fn cat_key(parent: u32, name: &[u8]) -> Vec<u8> {
    let mut k = vec![(6 + name.len()) as u8, 0];
    k.extend_from_slice(&parent.to_be_bytes());
    k.push(name.len() as u8);
    k.extend_from_slice(name);
    if k.len() % 2 == 1 {
        k.push(0);
    }
    k
}

fn folder_record(parent: u32, name: &[u8], id: u32) -> Vec<u8> {
    let mut r = cat_key(parent, name);
    let mut d = vec![0u8; 70];
    d[0] = 1;
    d[6..10].copy_from_slice(&id.to_be_bytes());
    r.extend_from_slice(&d);
    r
}

#[allow(clippy::too_many_arguments)]
fn file_record(
    parent: u32,
    name: &[u8],
    kind: &[u8; 4],
    creator: &[u8; 4],
    id: u32,
    data: (usize, [(u16, u16); 3]),
    rsrc: (usize, [(u16, u16); 3]),
) -> Vec<u8> {
    let mut r = cat_key(parent, name);
    let mut d = vec![0u8; 102];
    d[0] = 2;
    d[4..8].copy_from_slice(kind);
    d[8..12].copy_from_slice(creator);
    d[0x14..0x18].copy_from_slice(&id.to_be_bytes());
    d[0x1a..0x1e].copy_from_slice(&(data.0 as u32).to_be_bytes());
    d[0x24..0x28].copy_from_slice(&(rsrc.0 as u32).to_be_bytes());
    for (base, ext) in [(0x4a, data.1), (0x56, rsrc.1)] {
        for (i, (s, c)) in ext.iter().enumerate() {
            d[base + i * 4..base + i * 4 + 2].copy_from_slice(&s.to_be_bytes());
            d[base + i * 4 + 2..base + i * 4 + 4].copy_from_slice(&c.to_be_bytes());
        }
    }
    r.extend_from_slice(&d);
    r
}

/// An 800 KB HFS volume named "Disk": a folder "Stacks" holding "Home"
/// (a STAK of 2000 bytes in four blocks, the fourth found through the
/// extents overflow file, and a resource fork), and "ReadMe" at the top.
fn hfs_volume(home: &[u8], rsrc: &[u8]) -> Vec<u8> {
    let mut v = vec![0u8; 1600 * 512];
    let block = |n: usize| (4 + n) * 512; // allocation blocks start at block 4
    let mdb = 1024;
    v[mdb..mdb + 2].copy_from_slice(&0x4244u16.to_be_bytes());
    v[mdb + 0x14..mdb + 0x18].copy_from_slice(&512u32.to_be_bytes());
    v[mdb + 0x1c..mdb + 0x1e].copy_from_slice(&4u16.to_be_bytes());
    v[mdb + 0x24] = 4;
    v[mdb + 0x25..mdb + 0x29].copy_from_slice(b"Disk");
    // The extents file: allocation blocks 0 and 1; the catalog: 2 and 3.
    v[mdb + 0x82..mdb + 0x86].copy_from_slice(&1024u32.to_be_bytes());
    v[mdb + 0x86..mdb + 0x8a].copy_from_slice(&[0, 0, 0, 2]);
    v[mdb + 0x92..mdb + 0x96].copy_from_slice(&1024u32.to_be_bytes());
    v[mdb + 0x96..mdb + 0x9a].copy_from_slice(&[0, 2, 0, 2]);
    let mut overflow = vec![7, 0, 0, 0, 0, 20, 0, 3];
    overflow.extend_from_slice(&[0, 16, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
    v[block(0)..block(1)].copy_from_slice(&header_node(1));
    v[block(1)..block(2)].copy_from_slice(&node(0, 0xff, &[overflow]));
    let leaf = node(
        0,
        0xff,
        &[
            folder_record(1, b"Disk", 2),
            folder_record(2, b"Stacks", 16),
            file_record(
                2,
                b"ReadMe",
                b"TEXT",
                b"ttxt",
                21,
                (5, [(18, 1), (0, 0), (0, 0)]),
                (0, [(0, 0); 3]),
            ),
            file_record(
                16,
                b"Home",
                b"STAK",
                b"WILD",
                20,
                (home.len(), [(10, 1), (12, 1), (14, 1)]),
                (rsrc.len(), [(20, 1), (0, 0), (0, 0)]),
            ),
        ],
    );
    v[block(2)..block(3)].copy_from_slice(&header_node(1));
    v[block(3)..block(4)].copy_from_slice(&leaf);
    for (i, n) in [10, 12, 14, 16].into_iter().enumerate() {
        let part = &home[(i * 512).min(home.len())..((i + 1) * 512).min(home.len())];
        v[block(n)..block(n) + part.len()].copy_from_slice(part);
    }
    v[block(18)..block(18) + 5].copy_from_slice(b"hello");
    v[block(20)..block(20) + rsrc.len()].copy_from_slice(rsrc);
    v
}

fn check_disk(out: &Unwrapped, home: &[u8], rsrc: &[u8]) {
    assert!(out.notes.is_empty(), "{:?}", out.notes);
    let names: Vec<String> = out.files.iter().map(|f| show(&f.name)).collect();
    assert_eq!(names, ["Disk:ReadMe", "Disk:Stacks:Home"]);
    let stack = &out.files[1];
    assert_eq!((stack.file_type, stack.creator), (*b"STAK", *b"WILD"));
    assert_eq!(stack.data, home);
    assert_eq!(stack.rsrc, rsrc);
    assert_eq!(out.files[0].data, b"hello");
}

#[test]
fn an_hfs_disk_gives_every_file_with_its_folders_and_forks() {
    // MAF-12: the catalog's leaves, a folder's path, a fork in four
    // extents (the last from the overflow file), and a resource fork.
    let home: Vec<u8> = (0..2000u32).map(|i| (i % 251) as u8).collect();
    let rsrc = stack_file().rsrc;
    let vol = hfs_volume(&home, &rsrc);
    let out = unwrap(&vol).expect("a disk image");
    assert_eq!(out.format, "disk image");
    check_disk(&out, &home, &rsrc);
}

#[test]
fn a_diskcopy_image_and_a_partitioned_disk_give_the_same_files() {
    // MAF-10, MAF-11
    let home: Vec<u8> = (0..2000u32).map(|i| (i % 13) as u8).collect();
    let rsrc = stack_file().rsrc;
    let vol = hfs_volume(&home, &rsrc);
    let mut dc = vec![0u8; 0x54];
    dc[0] = 4;
    dc[1..5].copy_from_slice(b"Disk");
    dc[0x40..0x44].copy_from_slice(&(vol.len() as u32).to_be_bytes());
    dc[0x50] = 1;
    dc[0x51] = 0x22;
    dc[0x52..0x54].copy_from_slice(&0x0100u16.to_be_bytes());
    dc.extend_from_slice(&vol);
    let out = unwrap(&dc).expect("DiskCopy");
    assert_eq!(out.format, "DiskCopy");
    check_disk(&out, &home, &rsrc);
    // A partition map: the map itself, then an HFS partition at block 64.
    let mut apm = vec![0u8; 64 * 512];
    apm[0..2].copy_from_slice(b"ER");
    for (i, (start, len, kind)) in [
        (1u32, 2u32, &b"Apple_partition_map"[..]),
        (64, (vol.len() / 512) as u32, &b"Apple_HFS"[..]),
    ]
    .into_iter()
    .enumerate()
    {
        let at = 512 * (1 + i);
        apm[at..at + 2].copy_from_slice(b"PM");
        apm[at + 4..at + 8].copy_from_slice(&2u32.to_be_bytes());
        apm[at + 8..at + 12].copy_from_slice(&start.to_be_bytes());
        apm[at + 12..at + 16].copy_from_slice(&len.to_be_bytes());
        apm[at + 0x30..at + 0x30 + kind.len()].copy_from_slice(kind);
    }
    apm.extend_from_slice(&vol);
    check_disk(&unwrap(&apm).expect("a partitioned disk"), &home, &rsrc);
}

#[test]
fn disks_this_reader_doesnt_read_say_so() {
    // MAF-2, MAF-13: MFS and HFS+ volumes are named, not dropped.
    let mut mfs = vec![0u8; 800 * 1024];
    mfs[1024..1026].copy_from_slice(&0xD2D7u16.to_be_bytes());
    let out = unwrap(&mfs).expect("a disk image");
    assert!(out.files.is_empty());
    assert!(out.notes[0].contains("MFS"), "{:?}", out.notes);
    mfs[1024..1026].copy_from_slice(b"H+");
    assert!(unwrap(&mfs).unwrap().notes[0].contains("HFS+"));
}
