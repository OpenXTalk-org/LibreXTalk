//! SQLite for a web page (DB-6): the same databases as in `xt` and the
//! native app (`xt-database`), as a WebAssembly module of its own, so a
//! page without databases doesn't carry it.
//!
//! A page has no disk. SQLite works on files in this module's memory; the
//! page (`web/database.mjs`) puts a file in before it is opened, and takes
//! it out again to keep it. A file the page hasn't put in can't be opened:
//! SQLite would make a new, empty one of that name, and keeping that would
//! destroy the real one.
//!
//! The page calls the functions below with bytes in this module's memory,
//! as it does the engine's (`xt-wasm`). They are the crate's only `unsafe`,
//! with the one to find SQLite's files (maintainer, 2026-12-26: allowed in
//! small modules that talk to the system).
#![cfg(all(target_family = "wasm", target_os = "unknown"))]

use std::cell::RefCell;
use std::collections::HashSet;

use rsqlite_vfs::memvfs::MemVfsUtil;
use rsqlite_vfs::transfer::DbTransfer;
use rsqlite_vfs::VfsFilesManager;
use xt_database::Databases;

#[derive(Default)]
struct Module {
    databases: Option<Databases>,
    input: Vec<u8>,
    output: Vec<u8>,
}

thread_local! {
    static MODULE: RefCell<Module> = RefCell::default();
    /// The files the page has put in, or said don't exist yet.
    static KNOWN: RefCell<HashSet<String>> = RefCell::default();
}

fn is_known(file: &str) -> bool {
    KNOWN.with(|k| k.borrow().contains(file))
}

/// SQLite's files in memory.
fn files() -> Option<MemVfsUtil> {
    // SAFETY: a page's module has one thread, so all use of SQLite and its
    // files is on it, one call at a time.
    unsafe { MemVfsUtil::get() }.ok()
}

/// Work with the input, its first `name_len` bytes being a name, and keep
/// the answer as the output. Gives 0 if it went well.
fn answer(
    name_len: u32,
    work: impl FnOnce(&mut Databases, &str, &[u8]) -> Result<Vec<u8>, String>,
) -> i32 {
    MODULE.with(|m| {
        let mut m = m.borrow_mut();
        let input = std::mem::take(&mut m.input);
        let (name, rest) = input.split_at(input.len().min(name_len as usize));
        let databases = m
            .databases
            .get_or_insert_with(|| Databases::only_files(is_known));
        let done = work(databases, &String::from_utf8_lossy(name), rest);
        let failed = done.is_err();
        m.output = done.unwrap_or_else(String::into_bytes);
        failed.into()
    })
}

/// Room for `len` bytes of input, for the page to fill before a call.
#[no_mangle]
pub extern "C" fn xtdb_input(len: u32) -> *mut u8 {
    MODULE.with(|m| {
        let mut m = m.borrow_mut();
        m.input = vec![0; len as usize];
        m.input.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn xtdb_output_ptr() -> *const u8 {
    MODULE.with(|m| m.borrow().output.as_ptr())
}

#[no_mangle]
pub extern "C" fn xtdb_output_len() -> u32 {
    MODULE.with(|m| m.borrow().output.len() as u32)
}

/// Call a database function: its name, then its arguments as text (FGN-4).
#[no_mangle]
pub extern "C" fn xtdb_call(name_len: u32) -> i32 {
    answer(name_len, |databases, name, args| {
        let args = String::from_utf8_lossy(args);
        let done = databases.call_by_wire(name, &args);
        done.map(String::into_bytes).map_err(|e| e.message)
    })
}

/// Put a file in: its name, then its bytes; none if it doesn't exist yet.
/// One that is in already stays as it is.
#[no_mangle]
pub extern "C" fn xtdb_put(name_len: u32) -> i32 {
    answer(name_len, |_, name, bytes| {
        if KNOWN.with(|k| !k.borrow_mut().insert(name.to_string())) || bytes.is_empty() {
            return Ok(Vec::new());
        }
        let mut bytes = bytes.to_vec();
        // Bytes 18 and 19 (SQLite's file format, "File format version
        // numbers"): 2 is write-ahead logging, which needs memory shared
        // between programs; 1 is the ordinary journal.
        if bytes.starts_with(b"SQLite format 3\0") && bytes.get(18..20) == Some(&[2, 2]) {
            bytes[18..20].fill(1);
        }
        let files = files().ok_or("SQLite has no files here")?;
        files
            .import_db_unchecked(name, &bytes)
            .map_err(|e| e.to_string())?;
        Ok(Vec::new())
    })
}

/// The names of the files there are to keep, a line each: none while a
/// transaction is open, as they may be half changed.
#[no_mangle]
pub extern "C" fn xtdb_names() -> i32 {
    answer(0, |databases, _, _| {
        let mut names = match files() {
            Some(files) if !databases.in_transaction() => files.names().unwrap_or_default(),
            _ => Vec::new(),
        };
        // SQLite's own helpers.
        names.retain(|n| {
            !["-journal", "-wal", "-shm"]
                .iter()
                .any(|end| n.ends_with(end))
        });
        Ok(names.join("\n").into_bytes())
    })
}

/// A file's bytes.
#[no_mangle]
pub extern "C" fn xtdb_file(name_len: u32) -> i32 {
    answer(name_len, |_, name, _| {
        let files = files().ok_or("SQLite has no files here")?;
        files.export_db(name).map_err(|e| e.to_string())
    })
}

/// Let go of all files once no database is open, so the next one opened is
/// put in afresh. Gives how many are open.
#[no_mangle]
pub extern "C" fn xtdb_let_go() -> u32 {
    MODULE.with(|m| {
        let open = m
            .borrow()
            .databases
            .as_ref()
            .map_or(0, Databases::open_count);
        if open == 0 {
            KNOWN.with(|k| k.borrow_mut().clear());
            if let Some(files) = files() {
                let _ = files.clear();
            }
        }
        open as u32
    })
}

// What the module asks of the page.
#[link(wasm_import_module = "page")]
extern "C" {
    /// Milliseconds since 1970, UTC.
    fn now() -> f64;
    /// Seconds to add to UTC for the person's own time, at a time in
    /// seconds since 1970.
    fn zone(at: f64) -> i32;
    /// A random number below 2 to the 32nd, unpredictable enough for keys.
    fn random() -> u32;
}

// What sqlite-wasm-rs asks of whoever uses it (its README, "Use without
// wasm-bindgen"); 0 means it went well.

/// Only for waiting on another program's lock, and there is none.
#[no_mangle]
extern "C" fn sqlite_wasm_sleep(_microseconds: u32) {}

/// # Safety
/// `out` is SQLite's own room for the answer.
#[no_mangle]
unsafe extern "C" fn sqlite_wasm_now_ms(out: *mut i64) -> i32 {
    *out = now() as i64;
    0
}

/// # Safety
/// `room` has `len` bytes for the answer.
#[no_mangle]
unsafe extern "C" fn sqlite_wasm_random(room: *mut u8, len: usize) -> i32 {
    for byte in std::slice::from_raw_parts_mut(room, len) {
        *byte = random() as u8;
    }
    0
}

/// # Safety
/// `out` is room for the answer.
#[no_mangle]
unsafe extern "C" fn sqlite_wasm_tz_offset(at: i64, out: *mut i32) -> i32 {
    *out = zone(at as f64);
    0
}
