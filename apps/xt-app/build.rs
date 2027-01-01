//! Gives the Windows program its icon (STA-33), which the Explorer shows.
//!
//! Windows looks for it in the program's "resources". Microsoft's linker
//! takes those as a `.res` file, a simple list of records, so this writes one
//! from `web/icon/librextalk.ico` rather than adding a crate that needs
//! Microsoft's resource compiler. The format is in Microsoft's documentation
//! ("Resource File Formats", RESOURCEHEADER and GRPICONDIR).
//!
//! A build script runs before the program is compiled; Cargo finds it by its
//! name.

use std::path::Path;
use std::{env, fs};

/// The kinds of resource an icon takes: each picture, and the table of them.
const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;

fn main() {
    let ico = "../../web/icon/librextalk.ico";
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={ico}");
    // Cargo describes the system the program is for in these, which needn't
    // be the one this runs on.
    let set = |name: &str| env::var(name).unwrap_or_default();
    if set("CARGO_CFG_TARGET_OS") != "windows" || set("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    let bytes = fs::read(ico).expect("web/icon/librextalk.ico is in the repository");
    let out = Path::new(&set("OUT_DIR")).join("icon.res");
    fs::write(&out, resources(&bytes)).expect("Cargo's own folder can be written");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

/// A `.res` file holding the icon `ico`.
fn resources(ico: &[u8]) -> Vec<u8> {
    let count = usize::from(u16::from_le_bytes([ico[4], ico[5]]));
    let mut res = Vec::new();
    // Every such file starts with an empty record.
    record(&mut res, 0, 0, &[]);
    // The table is the .ico's own, but naming each picture by its number
    // (2 bytes) where the .ico says how far into the file it is (4 bytes).
    let mut table = ico[..6].to_vec();
    for (entry, number) in ico[6..].as_chunks::<16>().0.iter().take(count).zip(1u16..) {
        let at = |i: usize| {
            u32::from_le_bytes([entry[i], entry[i + 1], entry[i + 2], entry[i + 3]]) as usize
        };
        let (size, start) = (at(8), at(12));
        record(&mut res, RT_ICON, number, &ico[start..start + size]);
        table.extend_from_slice(&entry[..12]);
        table.extend_from_slice(&number.to_le_bytes());
    }
    // Windows takes the program's first icon table as its icon.
    record(&mut res, RT_GROUP_ICON, 1, &table);
    res
}

/// Add one record: its header, then the data, filled up to 4 bytes.
fn record(res: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    res.extend_from_slice(&(data.len() as u32).to_le_bytes());
    res.extend_from_slice(&32u32.to_le_bytes()); // this header's length
    for number in [kind, name] {
        res.extend_from_slice(&[0xff, 0xff]); // a number, not a word, follows
        res.extend_from_slice(&number.to_le_bytes());
    }
    res.extend_from_slice(&0u32.to_le_bytes()); // data version
                                                // Flags Windows no longer reads, then the language: none in particular.
    res.extend_from_slice(&[0; 4]);
    res.extend_from_slice(&[0; 8]); // version and characteristics
    res.extend_from_slice(data);
    res.resize(res.len().next_multiple_of(4), 0);
}
