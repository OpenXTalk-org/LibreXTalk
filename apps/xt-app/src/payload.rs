//! Where the app's page comes from (STA-3). A native standalone is this
//! program plus the single-file player page of one stack:
//!
//! - appended to the program itself (Windows, Linux): the page's bytes,
//!   then the 8 bytes `XTPAGE01`, then the page's length as 8 bytes,
//!   little-endian (byte order is always explicit, R20);
//! - or `stack.html` in the app bundle's Resources folder (macOS), which
//!   keeps the program's code signature whole;
//! - or a page file named on the command line, for trying one out.

use std::path::{Path, PathBuf};

pub const MAGIC: &[u8; 8] = b"XTPAGE01";

/// The page appended to a program's bytes, if there is one.
pub fn appended(program: &[u8]) -> Option<&[u8]> {
    let n = program.len();
    if n < 16 || &program[n - 16..n - 8] != MAGIC {
        return None;
    }
    let len = u64::from_le_bytes(program[n - 8..].try_into().ok()?) as usize;
    let start = (n - 16).checked_sub(len)?;
    Some(&program[start..n - 16])
}

/// The program with a page appended, as the packager writes it.
pub fn append(program: &[u8], page: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(program.len() + page.len() + 16);
    out.extend_from_slice(program);
    out.extend_from_slice(page);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(page.len() as u64).to_le_bytes());
    out
}

/// `Name.app/Contents/MacOS/Name` -> `Name.app/Contents/Resources/stack.html`.
pub fn bundled(exe: &Path) -> Option<PathBuf> {
    let contents = exe.parent()?.parent()?;
    let page = contents.join("Resources").join("stack.html");
    page.is_file().then_some(page)
}

/// Find the page: appended, then bundled, then the command line.
pub fn find() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    if let Ok(bytes) = std::fs::read(&exe) {
        if let Some(page) = appended(&bytes) {
            return String::from_utf8(page.to_vec()).map_err(|e| e.to_string());
        }
    }
    let path = bundled(&exe).or_else(|| std::env::args_os().nth(1).map(PathBuf::from));
    match path {
        Some(p) => std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display())),
        None => Err("No stack here. Build one with: node tools/standalone.mjs --native Game.xtstack.html, or open a page: xt-app Game.html".to_string()),
    }
}

/// The arguments the person gave this app (SYS-9). A bare `xt-app` takes
/// its page from the first one (`find`), which isn't the stack's.
pub fn arguments() -> Vec<String> {
    let has_page = std::env::current_exe().is_ok_and(|exe| {
        bundled(&exe).is_some() || std::fs::read(&exe).is_ok_and(|b| appended(&b).is_some())
    });
    std::env::args_os()
        .skip(if has_page { 1 } else { 2 })
        .map(|a| a.to_string_lossy().into_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_appended_comes_back() {
        let program = b"\x7fELF pretend program".to_vec();
        let page = b"<!doctype html><title>Game</title>";
        let fused = append(&program, page);
        assert_eq!(appended(&fused), Some(&page[..]));
        assert_eq!(appended(&program), None);
        // A length larger than the file is refused, not trusted.
        let mut bad = fused.clone();
        let n = bad.len();
        bad[n - 8..].copy_from_slice(&(u64::MAX / 2).to_le_bytes());
        assert_eq!(appended(&bad), None);
    }
}
