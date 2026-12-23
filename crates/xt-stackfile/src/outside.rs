//! MAF-18 (maintainer, 2026-12-22): StuffIt archives the engine can't read
//! whole (StuffIt 5, and methods 13 and 15, for which no permissively
//! licensed description exists) are handed to `unar`, if the user has
//! installed it, as a separate program, the way HyperZebra runs StuffIt
//! Expander. libreXTalk never bundles it or links to it: unar is LGPL, and
//! running a program the user installed keeps our license as it is.
//!
//! Only unar's documented command-line options are used (`unar -h`,
//! version 1.10.7, read 2026-12-22): `-o` the folder to write to, `-D` no
//! extra folder, `-f` overwrite, `-q` quiet, and `-k visible`, which writes
//! each resource fork, type, and creator as an AppleDouble file named
//! `<file>.rsrc` beside the file. xt-macfile reads those (MAF-5).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{PartNode, XtError};
use xt_macfile::MacFile;

/// The program asked for, found on the PATH.
const TOOL: &str = "unar";

/// Open the stack in a StuffIt archive with unar. `None` when unar isn't
/// installed, so the caller opens the file itself and its notes say what
/// couldn't be read.
pub fn open(path: &str) -> Option<Result<PartNode, XtError>> {
    let opened = extract(path)?.and_then(|files| {
        crate::decode_mac_files(
            "StuffIt",
            files,
            vec!["Opened with unar, an extractor installed on this computer (MAF-18)".into()],
        )
        .map_err(|e| e.message)
    });
    Some(opened.map_err(|e| XtError::new(format!("\"{path}\": {e}"))))
}

/// The Mac files in an archive, extracted by unar: `None` when unar isn't
/// installed. For a host that opens what comes back itself, such as the
/// native app, which hands the page the stack (MAF-18).
pub fn extract(path: &str) -> Option<Result<Vec<MacFile>, String>> {
    let folder = scratch_folder();
    let run = Command::new(TOOL)
        .args(["-q", "-D", "-f", "-k", "visible", "-o"])
        .arg(&folder)
        .arg(path)
        .output();
    let result = match run {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(e) => Err(format!("unar couldn't be started: {e}")),
        Ok(o) if o.status.success() => Ok(gather(&folder)),
        Ok(o) => Err(format!(
            "unar couldn't unpack it: {}",
            String::from_utf8_lossy(&o.stderr).trim()
        )),
    };
    let _ = fs::remove_dir_all(&folder);
    Some(result)
}

/// The first stack in an archive, extracted by unar, as AppleSingle bytes
/// any reader of wrapped files opens (MAF-18): for the native app, whose
/// page opens stacks itself. `None` when unar isn't installed.
pub fn stack_bytes(path: &str) -> Option<Result<Vec<u8>, String>> {
    Some(extract(path)?.and_then(|files| {
        crate::stacks_of(&files)
            .first()
            .map(|f| xt_macfile::applesingle(f))
            .ok_or_else(|| "it holds no HyperCard stack".to_string())
    }))
}

/// A new, empty folder for one extraction, in the system's temporary
/// folder, named for this process and the time so two never meet.
fn scratch_folder() -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    std::env::temp_dir().join(format!("xt-unstuff-{}-{stamp}", std::process::id()))
}

/// The Mac files an extractor wrote under `folder`: each file's data, with
/// the resource fork, type, and creator from its `.rsrc` AppleDouble file
/// when it has one. Names keep their folders, joined with `:` as on a Mac.
pub fn gather(folder: &Path) -> Vec<MacFile> {
    let mut files = Vec::new();
    walk(folder, "", &mut files);
    files.sort_by(|a, b| a.name.cmp(&b.name));
    files
}

fn walk(dir: &Path, prefix: &str, files: &mut Vec<MacFile>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            walk(&path, &format!("{prefix}{name}:"), files);
            continue;
        }
        // A fork beside its file, read with that file. One whose file is
        // missing (a file with no data fork) stands for itself.
        if let Some(base) = name.strip_suffix(".rsrc") {
            if dir.join(base).exists() {
                continue;
            }
        }
        let rsrc_file = dir.join(format!("{name}.rsrc"));
        let (data, side, shown) = if name.ends_with(".rsrc") && !rsrc_file.exists() {
            let base = name.trim_end_matches(".rsrc").to_string();
            (Vec::new(), fs::read(&path).ok(), base)
        } else {
            (
                fs::read(&path).unwrap_or_default(),
                fs::read(&rsrc_file).ok(),
                name,
            )
        };
        let mut file = side
            .and_then(|b| xt_macfile::appledouble(&b).ok())
            .unwrap_or_default();
        file.data = data;
        file.name = mac_roman(&format!("{prefix}{shown}"));
        files.push(file);
    }
}

/// Text in MacRoman, as Mac names are kept: unar writes names as UTF-8.
/// A character MacRoman lacks becomes `?`.
fn mac_roman(text: &str) -> Vec<u8> {
    text.chars()
        .map(|c| {
            if c.is_ascii() {
                return c as u8;
            }
            (128u8..=255)
                .find(|&b| xt_mhc_stak::mac_roman_text(&[b]).starts_with(c))
                .unwrap_or(b'?')
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An AppleDouble file holding a resource fork and a type and creator.
    fn appledouble(file_type: &[u8; 4], creator: &[u8; 4], rsrc: &[u8]) -> Vec<u8> {
        let mut b = vec![0x00, 0x05, 0x16, 0x07, 0x00, 0x02, 0x00, 0x00];
        b.extend([0u8; 16]);
        b.extend(2u16.to_be_bytes());
        let finder_at = 26 + 2 * 12;
        let rsrc_at = finder_at + 32;
        for (id, at, len) in [(9u32, finder_at, 32usize), (2, rsrc_at, rsrc.len())] {
            b.extend(id.to_be_bytes());
            b.extend((at as u32).to_be_bytes());
            b.extend((len as u32).to_be_bytes());
        }
        let mut finder = [0u8; 32];
        finder[..4].copy_from_slice(file_type);
        finder[4..8].copy_from_slice(creator);
        b.extend(finder);
        b.extend(rsrc);
        b
    }

    #[test]
    fn what_an_extractor_wrote_becomes_mac_files_with_their_forks() {
        // MAF-18: a file, its .rsrc fork beside it, and one in a folder.
        let dir = scratch_folder();
        fs::create_dir_all(dir.join("Stacks")).unwrap();
        fs::write(dir.join("Stacks").join("Home"), b"data fork").unwrap();
        fs::write(
            dir.join("Stacks").join("Home.rsrc"),
            appledouble(b"STAK", b"WILD", b"icons"),
        )
        .unwrap();
        fs::write(dir.join("Read Me \u{2022}"), b"text").unwrap();
        let files = gather(&dir);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(files.len(), 2, "the .rsrc file is read with its file");
        let home = files.iter().find(|f| f.name == b"Stacks:Home").unwrap();
        assert_eq!(&home.file_type, b"STAK");
        assert_eq!(&home.creator, b"WILD");
        assert_eq!(home.data, b"data fork");
        assert_eq!(home.rsrc, b"icons");
        // A bullet is 0xA5 in MacRoman.
        assert!(files.iter().any(|f| f.name == b"Read Me \xa5"));
    }

    /// `XT_UNSTUFF_FOLDER=folder cargo test -p xt-cli real_archives -- --nocapture`
    /// imports every archive there that needs unar (no scripts run).
    #[test]
    fn real_archives() {
        let Ok(folder) = std::env::var("XT_UNSTUFF_FOLDER") else {
            return;
        };
        let (mut opened, mut failed) = (0, 0);
        let mut stack = vec![PathBuf::from(folder)];
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                let Ok(bytes) = fs::read(&path) else { continue };
                if !crate::needs_outside_tool(&bytes) {
                    continue;
                }
                // The native app's way: the stack as AppleSingle, opened
                // as the page opens it.
                let app_way = match stack_bytes(path.to_str().unwrap()) {
                    Some(Ok(bytes)) => crate::decode(&bytes).is_ok(),
                    _ => false,
                };
                let cli_way = open(path.to_str().unwrap());
                let opens = matches!(cli_way, Some(Ok(_)));
                assert_eq!(app_way, opens, "the two ways differ: {}", path.display());
                match cli_way {
                    Some(Ok(_)) => opened += 1,
                    Some(Err(e)) => {
                        failed += 1;
                        println!("{}: {}", path.display(), e.message);
                    }
                    None => panic!("unar isn't installed"),
                }
            }
        }
        println!("opened {opened}, not opened {failed}");
    }

    /// `XT_HC_MEASURE=folder cargo test -p xt-stackfile --features outside-tool measure_hypercard -- --nocapture`
    /// opens every stack file in a folder, archives through unar too, and
    /// counts the import notes: the before-and-after measure for the
    /// HyperCard import's pull requests. No script runs; nothing is written
    /// beside the files.
    #[test]
    fn measure_hypercard() {
        let Ok(folder) = std::env::var("XT_HC_MEASURE") else {
            return;
        };
        let (mut opened, mut failed) = (0, 0);
        let mut notes: std::collections::BTreeMap<String, usize> = Default::default();
        let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
        // Parts of each kind, and HyperCard pictures apart (MHC-14).
        fn count_kinds(node: &PartNode, kinds: &mut std::collections::BTreeMap<String, usize>) {
            let picture = node
                .props
                .iter()
                .any(|(k, v)| k == "hcpicture" && v.text() == "true");
            let kind = if picture {
                "picture"
            } else {
                node.kind.as_str()
            };
            // XT_HC_SAMPLE=folder: write a few pictures there to look at.
            if let (true, Ok(dir)) = (
                kind == "picture" || kind == "image",
                std::env::var("XT_HC_SAMPLE"),
            ) {
                let n = kinds.get(kind).copied().unwrap_or(0);
                if n % 20 == 0 {
                    if let Some((_, png)) = node.props.iter().find(|(k, _)| k == "text") {
                        let _ = fs::write(format!("{dir}/{kind}-{n}.png"), png.bytes());
                    }
                }
            }
            *kinds.entry(kind.to_string()).or_default() += 1;
            for child in &node.children {
                count_kinds(child, kinds);
            }
        }
        let mut stack = vec![PathBuf::from(folder)];
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                let Ok(bytes) = fs::read(&path) else { continue };
                let tree = if crate::needs_outside_tool(&bytes) {
                    open(path.to_str().unwrap()).unwrap_or_else(|| crate::decode(&bytes))
                } else if crate::is_stack(&bytes) {
                    crate::decode(&bytes)
                } else {
                    continue;
                };
                match tree {
                    Ok(tree) => {
                        opened += 1;
                        count_kinds(&tree, &mut kinds);
                        for note in &tree.notes {
                            // Counts in notes vary by stack; group them.
                            let key: String = note
                                .split(|c: char| c.is_ascii_digit())
                                .collect::<Vec<_>>()
                                .join("#");
                            *notes.entry(key).or_default() += 1;
                        }
                    }
                    Err(e) => {
                        failed += 1;
                        *notes
                            .entry(format!("not opened: {}", e.message))
                            .or_default() += 1;
                    }
                }
            }
        }
        println!("opened {opened}, not opened {failed}");
        println!("{kinds:?}");
        for (note, n) in notes {
            println!("{n:4}  {note}");
        }
    }

    #[test]
    fn an_archive_opens_with_unar_when_it_is_installed() {
        // MAF-18, end to end, only where unar is installed: a stack file
        // packed in a StuffIt archive by a test isn't possible without a
        // packer, so this checks that a missing archive gives unar's error
        // rather than a crash, and that a missing unar gives None.
        let missing = "/nonexistent/xt-test.sit";
        match open(missing) {
            None => {} // unar isn't installed here
            Some(r) => assert!(r.is_err()),
        }
    }
}
