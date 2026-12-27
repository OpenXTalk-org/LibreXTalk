//! Real files for the stack's scripts (STA-5).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use xt_core::{FileInfo, SystemFact, Value};

use crate::json::{field, js_array, js_string};
use crate::system;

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

/// The system's folders by `specialFolderPath` name (STR-7, VFS-3), as a
/// JavaScript object for the page: the same list `xt` gives
/// (`crates/xt-cli/src/main.rs`, `special_folder`). The page's own
/// `preferences`, `support` and `xtVFS` are the page's (VFS-2), so they
/// are left out.
pub fn special_folders() -> String {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let home = if cfg!(windows) {
        env("USERPROFILE")
    } else {
        env("HOME")
    };
    let under = |rest: &str| home.as_ref().map(|h| format!("{h}/{rest}"));
    let mac = cfg!(target_os = "macos");
    let pick = |name: &str| -> Option<String> {
        match name {
            "home" => home.clone(),
            "desktop" => under("Desktop"),
            "documents" => under("Documents"),
            "downloads" => under("Downloads"),
            "temporary" => Some(std::env::temp_dir().to_string_lossy().into_owned()),
            "fonts" if mac => under("Library/Fonts"),
            "fonts" if cfg!(windows) => env("WINDIR").map(|w| format!("{w}/Fonts")),
            "fonts" => under(".local/share/fonts"),
            "applications" if mac => Some("/Applications".to_string()),
            "applications" if cfg!(windows) => env("ProgramFiles"),
            "applications" => Some("/usr/share/applications".to_string()),
            "system" if mac => Some("/System".to_string()),
            "system" if cfg!(windows) => env("WINDIR").map(|w| format!("{w}/System32")),
            "start" if cfg!(windows) => {
                env("APPDATA").map(|a| format!("{a}/Microsoft/Windows/Start Menu"))
            }
            "cache" if mac => under("Library/Caches"),
            "cache" if cfg!(windows) => env("LOCALAPPDATA"),
            "cache" => env("XDG_CACHE_HOME").or_else(|| under(".cache")),
            "library" if mac => under("Library"),
            "engine" | "resources" => std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.to_string_lossy().into_owned())),
            _ => None,
        }
    };
    let names = [
        "home",
        "desktop",
        "documents",
        "downloads",
        "temporary",
        "fonts",
        "applications",
        "system",
        "start",
        "cache",
        "library",
        "engine",
        "resources",
    ];
    let pairs: Vec<String> = names
        .iter()
        .filter_map(|name| {
            let path = pick(name)?.replace('\\', "/");
            let path = match path.trim_end_matches('/') {
                "" => "/".to_string(),
                p => p.to_string(),
            };
            Some(format!("{}:{}", js_string(name), js_string(&path)))
        })
        .collect();
    format!("{{{}}}", pairs.join(","))
}

/// Is this one of the requests `answer` does?
pub fn handles(op: &str) -> bool {
    matches!(
        op,
        "read"
            | "readStack"
            | "write"
            | "save"
            | "list"
            | "exists"
            | "createFolder"
            | "deletePath"
            | "renamePath"
            | "systemFact"
    )
}

/// Do a request about files; the answer is JavaScript. The engine has
/// already checked that the script may touch this file (URL-3).
/// `shell` is whether scripts may run shell commands (ENV-7).
pub fn answer(request: &Value, shell: bool) -> Result<String, String> {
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
        // A file opened as a stack: as `read`, but a StuffIt archive only
        // the user's own unar opens whole goes to it, and the page gets the
        // stack inside as an AppleSingle file (MAF-18). Without unar, the
        // archive itself, which opens as far as the engine reads it.
        "readStack" => {
            let mut bytes = fs::read(&file).map_err(|e| cant("read", e))?;
            if xt_stackfile::needs_outside_tool(&bytes) {
                if let Some(stack) = xt_stackfile::outside::stack_bytes(&file.to_string_lossy()) {
                    bytes = stack.map_err(|e| format!("Can't open \"{path}\": {e}"))?;
                }
            }
            let coded = xt_core::base64::encode(&bytes);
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
        // SYS-2: `rename`, both paths on the disk.
        "renamePath" => {
            let to = local_path(field(request, "to"));
            system::rename(&file, &to).map_err(|e| cant("rename", e))?;
            Ok("null".into())
        }
        // SYS-3: a fact about the system, as text.
        "systemFact" => {
            let what = SystemFact::from_name(field(request, "what"), field(request, "folder"))
                .ok_or("This app doesn't know that about the system")?;
            Ok(js_string(&match what {
                SystemFact::DiskSpace { folder } => system::fact(&SystemFact::DiskSpace {
                    folder: local_path(&folder).to_string_lossy().into_owned(),
                }),
                SystemFact::CommandArguments => crate::payload::arguments().join("\0"),
                what => system::fact_or_shell(&what, shell),
            }))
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
    #[test]
    fn the_page_gets_the_systems_folders() {
        // VFS-3: a JavaScript object, with the home folder in it.
        let folders = super::special_folders();
        assert!(
            folders.starts_with('{') && folders.ends_with('}'),
            "{folders}"
        );
        assert!(folders.contains("\"home\":"), "{folders}");
        assert!(!folders.contains('\\'), "{folders}");
    }

    use super::*;

    #[test]
    fn files_are_written_read_saved_and_listed() {
        let dir = std::env::temp_dir().join(format!("xt-app-{}", crate::app::new_key()));
        fs::create_dir(&dir).unwrap();
        let file = script_path(&dir.join("a.txt"));
        let ask = |op: &str, more: &str| {
            let json = format!(r#"{{"op":"{op}","path":{}{more}}}"#, js_string(&file));
            answer(&xt_core::json::from_json(&json).unwrap(), false)
        };
        // "SGk=" is "Hi".
        ask("write", r#","data":"SGk=","append":false"#).unwrap();
        ask("write", r#","data":"SGk=","append":true"#).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "HiHi");
        ask("save", r#","data":"SGk=""#).unwrap();
        assert_eq!(ask("read", "").unwrap(), r#""SGk=""#);
        // MAF-18: a file that is no StuffIt archive opens as it is.
        assert_eq!(ask("readStack", "").unwrap(), r#""SGk=""#);
        assert_eq!(folder_lines(&dir, false, false).unwrap(), ["a.txt"]);
        assert!(folder_lines(&dir, false, true).unwrap()[0].starts_with("a.txt,2,"));
        assert!(folder_lines(&dir, true, false).unwrap().is_empty());
        fs::remove_dir_all(&dir).unwrap();
        assert!(ask("read", "").unwrap_err().starts_with("Can't read"));
        assert!(ask("explode", "").is_err());
    }
}
