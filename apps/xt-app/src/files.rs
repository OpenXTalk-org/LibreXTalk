//! Real files for the stack's scripts (STA-5).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use xt_core::{FileInfo, Value};

use crate::json::{field, js_array, js_string};

/// A leading `~` is the home folder, as in `xt`.
pub fn local_path(path: &str) -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    match (path.strip_prefix('~'), home) {
        (Some(""), Some(home)) => PathBuf::from(home),
        (Some(rest), Some(home)) if rest.starts_with('/') => PathBuf::from(home).join(&rest[1..]),
        _ => PathBuf::from(path),
    }
}

/// A path as scripts write it: with `/`, on Windows too (FLD-1).
pub fn script_path(path: &Path) -> String {
    let path = path.to_string_lossy();
    if cfg!(windows) {
        path.replace('\\', "/")
    } else {
        path.into_owned()
    }
}

/// Is this one of the requests `answer` does?
pub fn handles(op: &str) -> bool {
    matches!(
        op,
        "read" | "write" | "save" | "list" | "exists" | "createFolder" | "deletePath"
    )
}

/// Do a request about files; the answer is JavaScript. The engine has
/// already checked that the script may touch this file (URL-3).
pub fn answer(request: &Value) -> Result<String, String> {
    let path = field(request, "path");
    let file = local_path(path);
    let cant = |verb: &str, e: std::io::Error| format!("Can't {verb} \"{path}\": {e}");
    let data = || xt_core::base64::decode(field(request, "data")).map_err(|e| e.to_string());
    let is = |name: &str| field(request, name) == "true";
    match field(request, "op") {
        "read" => {
            let coded = xt_core::base64::encode(&fs::read(&file).map_err(|e| cant("read", e))?);
            let coded: String = coded.chars().filter(|c| !c.is_whitespace()).collect();
            Ok(js_string(&coded))
        }
        "write" => {
            let data = data()?;
            fs::OpenOptions::new()
                .create(true)
                .write(true)
                .append(is("append"))
                .truncate(!is("append"))
                .open(&file)
                .and_then(|mut f| f.write_all(&data))
                .map_err(|e| cant("write", e))?;
            Ok("null".into())
        }
        // A stack: the new file replaces the old one only once it is whole,
        // so a failed save leaves the old stack as it was.
        "save" => {
            let data = data()?;
            let mut temp = file.clone().into_os_string();
            temp.push(".saving");
            fs::write(&temp, data)
                .and_then(|()| fs::rename(&temp, &file))
                .map_err(|e| {
                    let _ = fs::remove_file(&temp);
                    cant("save", e)
                })?;
            Ok("null".into())
        }
        "list" => {
            let lines = folder_lines(&file, is("folders"), is("detailed"))?;
            Ok(js_array(&lines))
        }
        // VFS-1: `there is a file|folder`, `create folder` (with the folders
        // above it, URL-5), and `delete file|folder` (an empty folder).
        "exists" => {
            let folder = is("folder");
            let there = fs::metadata(&file).is_ok_and(|m| m.is_dir() == folder);
            Ok(there.to_string())
        }
        "createFolder" => {
            fs::create_dir_all(&file).map_err(|e| cant("make the folder", e))?;
            Ok("null".into())
        }
        "deletePath" => {
            let done = if is("folder") {
                fs::remove_dir(&file)
            } else {
                fs::remove_file(&file)
            };
            done.map_err(|e| cant("delete", e))?;
            Ok("null".into())
        }
        other => Err(format!("This app can't do \"{other}\"")),
    }
}

/// `the files` and `the folders` (FLD-2), or their detailed lines (FLD-3).
fn folder_lines(folder: &Path, folders: bool, detailed: bool) -> Result<Vec<String>, String> {
    // LiveCode's words, so a script can test for them.
    let entries = fs::read_dir(folder).map_err(|_| "can't open directory".to_string())?;
    let mut found: Vec<(String, fs::Metadata)> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            Some((name, fs::metadata(e.path()).ok()?))
        })
        .filter(|(_, meta)| meta.is_dir() == folders)
        .collect();
    found.sort_by_key(|(name, _)| name.to_lowercase());
    let seconds = |time: std::io::Result<SystemTime>| {
        Some(time.ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs())
    };
    let line = |(name, meta): (String, fs::Metadata)| {
        if !detailed {
            return name;
        }
        FileInfo {
            name,
            size: (!meta.is_dir()).then_some(meta.len()),
            created: seconds(meta.created()),
            modified: seconds(meta.modified()),
            accessed: seconds(meta.accessed()),
            ..Default::default()
        }
        .line()
    };
    Ok(found.into_iter().map(line).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_written_read_saved_and_listed() {
        let dir = std::env::temp_dir().join(format!("xt-app-{}", crate::app::new_key()));
        fs::create_dir(&dir).unwrap();
        let file = script_path(&dir.join("a.txt"));
        let ask = |op: &str, more: &str| {
            let json = format!(r#"{{"op":"{op}","path":{}{more}}}"#, js_string(&file));
            answer(&xt_core::json::from_json(&json).unwrap())
        };
        // "SGk=" is "Hi".
        ask("write", r#","data":"SGk=","append":false"#).unwrap();
        ask("write", r#","data":"SGk=","append":true"#).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "HiHi");
        ask("save", r#","data":"SGk=""#).unwrap();
        assert_eq!(ask("read", "").unwrap(), r#""SGk=""#);
        assert_eq!(folder_lines(&dir, false, false).unwrap(), ["a.txt"]);
        assert!(folder_lines(&dir, false, true).unwrap()[0].starts_with("a.txt,2,"));
        assert!(folder_lines(&dir, true, false).unwrap().is_empty());
        fs::remove_dir_all(&dir).unwrap();
        assert!(ask("read", "").unwrap_err().starts_with("Can't read"));
        assert!(ask("explode", "").is_err());
    }
}
