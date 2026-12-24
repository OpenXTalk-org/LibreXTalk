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

fn fnv64(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| {
        (h ^ u64::from(x)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[test]
fn lzc_reads_what_unix_compress_wrote() {
    // MAF-16: the fixture is `compress -b 14` output (macOS 15, 2026-12-22)
    // without its 3-byte header, as StuffIt stores method 2: 45,922 bytes
    // of words, random bytes (which fill the table, and make compress clear
    // it once), and words again.
    let out = sit::lzc(include_bytes!("../tests/lzc14.bin"), 14);
    assert_eq!(out.len(), 45922);
    assert_eq!(sit::crc16_arc(&out), 0xba59);
    assert_eq!(fnv64(&out), 0xfad1_bfe6_47ea_5891);
}

/// PackIt's Huffman code for these bytes (method 3): a tree from their
/// counts, written depth first, then each byte's code.
fn huffman_encode(data: &[u8]) -> Vec<u8> {
    #[derive(Clone)]
    enum T {
        Leaf(u8),
        Pair(Box<T>, Box<T>),
    }
    let mut counts = [0usize; 256];
    for &b in data {
        counts[usize::from(b)] += 1;
    }
    let mut pool: Vec<(usize, T)> = (0..256)
        .filter(|&i| counts[i] > 0)
        .map(|i| (counts[i], T::Leaf(i as u8)))
        .collect();
    if pool.len() == 1 {
        pool.push((0, T::Leaf(pool[0].1.clone().leaf())));
    }
    while pool.len() > 1 {
        pool.sort_by_key(|p| std::cmp::Reverse(p.0));
        let (a, ta) = pool.pop().unwrap();
        let (b, tb) = pool.pop().unwrap();
        pool.push((a + b, T::Pair(Box::new(ta), Box::new(tb))));
    }
    impl T {
        fn leaf(self) -> u8 {
            match self {
                T::Leaf(v) => v,
                T::Pair(..) => 0,
            }
        }
    }
    let mut bits: Vec<bool> = Vec::new();
    let mut codes: Vec<Vec<bool>> = vec![Vec::new(); 256];
    fn walk(t: &T, path: &mut Vec<bool>, bits: &mut Vec<bool>, codes: &mut Vec<Vec<bool>>) {
        match t {
            T::Leaf(v) => {
                bits.push(true);
                bits.extend((0..8).rev().map(|i| v >> i & 1 == 1));
                codes[usize::from(*v)] = path.clone();
            }
            T::Pair(l, r) => {
                bits.push(false);
                path.push(false);
                walk(l, path, bits, codes);
                path.pop();
                path.push(true);
                walk(r, path, bits, codes);
                path.pop();
            }
        }
    }
    walk(&pool[0].1, &mut Vec::new(), &mut bits, &mut codes);
    for &b in data {
        bits.extend(codes[usize::from(b)].iter().copied());
    }
    bits.chunks(8)
        .map(|c| {
            c.iter()
                .enumerate()
                .fold(0u8, |a, (i, &x)| a | (u8::from(x) << (7 - i)))
        })
        .collect()
}

fn rle90_encode(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let c = data[i];
        let mut run = 1;
        while i + run < data.len() && data[i + run] == c && run < 255 {
            run += 1;
        }
        if c == 0x90 {
            out.extend_from_slice(&[0x90, 0]);
            i += 1;
        } else if run >= 3 {
            out.extend_from_slice(&[c, 0x90, run as u8]);
            i += run;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// One StuffIt entry: header and forks.
fn sit_entry(
    name: &[u8],
    kind: &[u8; 4],
    methods: (u8, u8),
    rsrc: (&[u8], &[u8]),
    data: (&[u8], &[u8]),
) -> Vec<u8> {
    let mut h = vec![0u8; 112];
    h[0] = methods.0;
    h[1] = methods.1;
    h[2] = name.len() as u8;
    h[3..3 + name.len()].copy_from_slice(name);
    h[0x42..0x46].copy_from_slice(kind);
    h[0x46..0x4a].copy_from_slice(b"WILD");
    h[0x54..0x58].copy_from_slice(&(rsrc.0.len() as u32).to_be_bytes());
    h[0x58..0x5c].copy_from_slice(&(data.0.len() as u32).to_be_bytes());
    h[0x5c..0x60].copy_from_slice(&(rsrc.1.len() as u32).to_be_bytes());
    h[0x60..0x64].copy_from_slice(&(data.1.len() as u32).to_be_bytes());
    h[0x64..0x66].copy_from_slice(&sit::crc16_arc(rsrc.0).to_be_bytes());
    h[0x66..0x68].copy_from_slice(&sit::crc16_arc(data.0).to_be_bytes());
    h.extend_from_slice(rsrc.1);
    h.extend_from_slice(data.1);
    h
}

fn folder_entry(name: &[u8], method: u8) -> Vec<u8> {
    let mut h = vec![0u8; 112];
    h[1] = method;
    h[2] = name.len() as u8;
    h[3..3 + name.len()].copy_from_slice(name);
    h
}

#[test]
fn a_stuffit_archive_gives_its_files_in_their_folders_with_each_method_read() {
    // MAF-14, MAF-15: a folder holding a stack whose resource fork is
    // Huffman coded and data fork RLE90; a stored file; a method 13 file
    // and an encrypted one, noted (MAF-17).
    let home: Vec<u8> = b"STAK block data "
        .iter()
        .copied()
        .cycle()
        .take(3000)
        .chain([0x90, 0x90, 7, 7, 7, 7])
        .collect();
    let rsrc = stack_file().rsrc;
    let mut body = folder_entry(b"Stacks", 32);
    body.extend(sit_entry(
        b"Home",
        b"STAK",
        (3, 1),
        (&rsrc, &huffman_encode(&rsrc)),
        (&home, &rle90_encode(&home)),
    ));
    body.extend(folder_entry(b"Stacks", 33));
    body.extend(sit_entry(
        b"ReadMe",
        b"TEXT",
        (0, 0),
        (b"", b""),
        (b"hello", b"hello"),
    ));
    body.extend(sit_entry(
        b"New",
        b"TEXT",
        (0, 13),
        (b"", b""),
        (b"later", b"xx"),
    ));
    body.extend(sit_entry(
        b"Secret",
        b"TEXT",
        (0, 16 | 1),
        (b"", b""),
        (b"hidden", b"zz"),
    ));
    let mut sit = b"SIT!".to_vec();
    sit.extend_from_slice(&3u16.to_be_bytes());
    sit.extend_from_slice(&((22 + body.len()) as u32).to_be_bytes());
    sit.extend_from_slice(b"rLau");
    sit.push(2);
    sit.extend_from_slice(&[0; 7]);
    sit.extend_from_slice(&body);
    let out = unwrap(&sit).expect("StuffIt");
    assert_eq!(out.format, "StuffIt");
    let names: Vec<String> = out.files.iter().map(|f| show(&f.name)).collect();
    assert_eq!(names, ["Stacks:Home", "ReadMe", "New", "Secret"]);
    assert_eq!(out.files[0].data, home);
    assert_eq!(out.files[0].rsrc, rsrc);
    assert_eq!(out.files[0].file_type, *b"STAK");
    assert_eq!(out.files[1].data, b"hello");
    assert!(
        out.notes
            .iter()
            .any(|n| n.contains("New") && n.contains("method 13")),
        "{:?}",
        out.notes
    );
    assert!(
        out.notes
            .iter()
            .any(|n| n.contains("Secret") && n.contains("encrypted")),
        "{:?}",
        out.notes
    );
    // StuffIt 5 is named, not dropped.
    let five = unwrap(
        b"StuffIt (c)1997-2001 Aladdin Systems, Inc., http://www.aladdinsys.com/StuffIt/\r\n",
    )
    .expect("StuffIt 5");
    assert!(five.notes[0].contains("StuffIt 5"));
}

#[test]
fn a_stuffit_archive_in_binhex_opens_as_one_sit_hqx_file() {
    // MAF-3: the usual .sit.hqx.
    let mut sit = b"SIT!".to_vec();
    let body = sit_entry(b"Home", b"STAK", (0, 0), (b"", b""), (b"stack", b"stack"));
    sit.extend_from_slice(&1u16.to_be_bytes());
    sit.extend_from_slice(&((22 + body.len()) as u32).to_be_bytes());
    sit.extend_from_slice(b"rLau");
    sit.extend_from_slice(&[1, 0, 0, 0, 0, 0, 0, 0]);
    sit.extend_from_slice(&body);
    let hqx = binhex::write(&MacFile {
        name: b"Home.sit".to_vec(),
        file_type: *b"SIT!",
        creator: *b"SIT!",
        data: sit,
        rsrc: vec![],
    });
    let out = unwrap(&hqx).expect("BinHex");
    assert_eq!(out.format, "BinHex");
    assert_eq!(out.files.len(), 1);
    assert_eq!(
        (show(&out.files[0].name), out.files[0].data.as_slice()),
        ("Home".to_string(), &b"stack"[..])
    );
}

/// Real files, when `XT_MAC_FILES` names a folder of them (they stay out of
/// the repository, being other people's): each is unwrapped without a
/// panic, and a line says what it held. Run with `--nocapture` to see them.
#[test]
fn real_files_unwrap_when_given() {
    let Ok(dir) = std::env::var("XT_MAC_FILES") else {
        return;
    };
    let mut stack = vec![std::path::PathBuf::from(dir)];
    let mut paths = Vec::new();
    while let Some(p) = stack.pop() {
        match std::fs::read_dir(&p) {
            Ok(entries) => stack.extend(entries.flatten().map(|e| e.path())),
            Err(_) => paths.push(p),
        }
    }
    paths.sort();
    for path in paths {
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let Some(out) = unwrap(&bytes) else { continue };
        let stacks = out.files.iter().filter(|f| f.file_type == *b"STAK").count();
        println!(
            "{} | {} | {} files, {} stacks | {}",
            path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            out.format,
            out.files.len(),
            stacks,
            out.notes.join(" / ")
        );
    }
}

#[test]
fn a_mac_file_written_as_applesingle_reads_back_whole() {
    // MAF-18: what a host hands the page after unpacking an archive.
    let file = crate::MacFile {
        name: b"Stacks:Home".to_vec(),
        file_type: *b"STAK",
        creator: *b"WILD",
        data: b"the data fork".to_vec(),
        rsrc: b"the resource fork".to_vec(),
    };
    let bytes = crate::applesingle(&file);
    let back = crate::unwrap(&bytes).expect("AppleSingle");
    assert_eq!(back.format, "AppleSingle");
    let got = &back.files[0];
    assert_eq!(got.name, b"Home");
    assert_eq!((&got.file_type, &got.creator), (b"STAK", b"WILD"));
    assert_eq!(got.data, file.data);
    assert_eq!(got.rsrc, file.rsrc);
}

// ----- ProDOS disks (MAF-21) -------------------------------------------

/// A ProDOS directory entry: storage type and name, file type, key block,
/// length, case mask, and auxiliary type.
fn prodos_entry(
    storage: u8,
    name: &[u8],
    kind: u8,
    key: u16,
    eof: u32,
    mask: u16,
    aux: u16,
) -> Vec<u8> {
    let mut e = vec![0; 39];
    e[0] = storage << 4 | name.len() as u8;
    e[1..1 + name.len()].copy_from_slice(name);
    e[0x10] = kind;
    e[0x11..0x13].copy_from_slice(&key.to_le_bytes());
    e[0x15..0x18].copy_from_slice(&eof.to_le_bytes()[..3]);
    e[0x1C..0x1E].copy_from_slice(&mask.to_le_bytes());
    e[0x1F..0x21].copy_from_slice(&aux.to_le_bytes());
    e
}

/// A directory block: the block before and after, then its entries (the
/// first entry of a directory's first block is its header).
fn prodos_dir(next: u16, entries: &[Vec<u8>]) -> Vec<u8> {
    let mut b = vec![0; 512];
    b[2..4].copy_from_slice(&next.to_le_bytes());
    for (i, e) in entries.iter().enumerate() {
        b[4 + i * 39..4 + (i + 1) * 39].copy_from_slice(e);
    }
    b
}

/// An 800K-style disk: a volume "Stacks.Disk" with a "ReadMe" text file
/// (a sapling with a hole), and in the folder "HC" a stack with two forks.
fn prodos_disk(home: &[u8], rsrc: &[u8]) -> Vec<u8> {
    let mut disk = vec![0u8; 512 * 16];
    let mut put = |n: usize, b: &[u8]| disk[n * 512..n * 512 + b.len()].copy_from_slice(b);
    // The volume header: storage type 0xF, the entries' size and count,
    // and its case mask at 0x16 ("Stacks.Disk": lower case from the 2nd).
    let mut head = prodos_entry(0xF, b"STACKS.DISK", 0, 0, 0, 0, 0);
    head[0x16..0x18].copy_from_slice(&0xBE70u16.to_le_bytes());
    head[0x1F] = 39;
    head[0x20] = 13;
    let readme = prodos_entry(2, b"README", 0x04, 4, 512 * 2 + 5, 0xBA00, 0);
    let folder = prodos_entry(0xD, b"HC", 0x0F, 3, 512, 0, 0);
    put(2, &prodos_dir(0, &[head, readme, folder]));
    let sub_head = prodos_entry(0xE, b"HC", 0, 0, 0, 0, 0);
    let stack = prodos_entry(5, b"HOME", 0x55, 8, 512, 0xB800, 0x0001);
    put(3, &prodos_dir(0, &[sub_head, stack]));
    // The ReadMe's index: blocks 5, a hole, then 6.
    let mut index = vec![0u8; 512];
    index[0] = 5;
    index[2] = 6;
    put(4, &index);
    put(5, &[b'a'; 512]);
    put(6, b"hello");
    // The stack's key block: the data fork, a seedling in block 9; the
    // resource fork, a seedling in block 10.
    let mut key = vec![0u8; 512];
    key[0] = 1;
    key[1] = 9;
    key[5..8].copy_from_slice(&(home.len() as u32).to_le_bytes()[..3]);
    key[256] = 1;
    key[257] = 10;
    key[261..264].copy_from_slice(&(rsrc.len() as u32).to_le_bytes()[..3]);
    put(8, &key);
    put(9, home);
    put(10, rsrc);
    disk
}

#[test]
fn maf_21_a_prodos_disk_gives_every_file_with_its_folders_and_forks() {
    let home: Vec<u8> = (0..300u32).map(|i| (i % 251) as u8).collect();
    let rsrc = b"a resource fork".to_vec();
    let disk = prodos_disk(&home, &rsrc);
    let out = unwrap(&disk).expect("a ProDOS disk");
    assert_eq!(out.format, "ProDOS disk");
    assert!(out.notes.is_empty(), "{:?}", out.notes);
    let names: Vec<String> = out.files.iter().map(|f| show(&f.name)).collect();
    // The case masks: "Stacks.Disk", "ReadMe", "Home"; "HC" has none.
    assert_eq!(names, ["Stacks.Disk:ReadMe", "Stacks.Disk:HC:Home"]);
    let readme = &out.files[0].data;
    assert_eq!(readme.len(), 512 * 2 + 5);
    assert!(readme[..512].iter().all(|b| *b == b'a'));
    assert!(
        readme[512..1024].iter().all(|b| *b == 0),
        "a hole reads as zeros"
    );
    assert_eq!(&readme[1024..], b"hello");
    let stack = &out.files[1];
    // As AppleShare writes a ProDOS file's type: 'p', the type, the aux.
    assert_eq!(
        (stack.file_type, stack.creator),
        ([b'p', 0x55, 0x00, 0x01], *b"pdos")
    );
    assert_eq!(stack.data, home);
    assert_eq!(stack.rsrc, rsrc);
}

#[test]
fn maf_21_a_2img_image_holds_the_same_disk() {
    let disk = prodos_disk(b"stack", b"");
    let mut img = b"2IMG".to_vec();
    img.extend(b"XTLK");
    img.extend(64u16.to_le_bytes());
    img.extend(1u16.to_le_bytes());
    img.extend(1u32.to_le_bytes()); // ProDOS order
    img.extend(0u32.to_le_bytes());
    img.extend(16u32.to_le_bytes()); // blocks
    img.extend(64u32.to_le_bytes()); // where the data starts
    img.extend((disk.len() as u32).to_le_bytes());
    img.resize(64, 0);
    img.extend(&disk);
    let out = unwrap(&img).expect("a 2IMG image");
    assert_eq!(out.files.len(), 2);
    assert_eq!(out.files[1].data, b"stack");
}

#[test]
fn maf_21_a_damaged_prodos_disk_says_so() {
    // A directory whose next block is itself.
    let mut disk = prodos_disk(b"stack", b"");
    disk[3 * 512 + 2] = 3;
    let out = unwrap(&disk).expect("a ProDOS disk");
    assert!(out.files.is_empty());
    assert!(
        out.notes.iter().any(|n| n.contains("loop")),
        "{:?}",
        out.notes
    );
    // Not a ProDOS disk at all: text, and an HFS volume.
    assert!(!prodos::is_prodos(&[b' '; 4096]));
}
