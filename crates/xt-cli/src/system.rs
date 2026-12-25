//! Renaming files, and facts about the system: `rename`, `the tempName`,
//! `the diskSpace`, `the volumes`, and so on (SYS-2 to SYS-9).
//!
//! What Rust's standard library can't tell comes from a small program every
//! system has: `df`, `sysctl`, `uname`, `hostname`, and PowerShell on
//! Windows. Nothing here uses the network. `apps/xt-app` uses this file
//! too, so it depends on nothing but `xt-core`.

use std::path::Path;
use std::process::Command;

use xt_core::SystemFact;

/// `rename` (SYS-2). The system writes over a file that is already at `to`
/// on macOS and Linux, and OpenXTalk leaves it at that; on Windows
/// OpenXTalk's rename fails instead, while Rust's would write over it, so
/// there it is checked first.
pub fn rename(from: &Path, to: &Path) -> std::io::Result<()> {
    if cfg!(windows) && to.exists() {
        // The same file, to change only its capitals, is no conflict.
        let same = match (from.canonicalize(), to.canonicalize()) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        };
        if !same {
            return Err(std::io::ErrorKind::AlreadyExists.into());
        }
    }
    std::fs::rename(from, to)
}

/// A fact as text; empty when the system doesn't say.
pub fn fact(what: &SystemFact) -> String {
    match what {
        SystemFact::TempName => temp_name(),
        SystemFact::DiskSpace { folder } => disk_space(folder)
            .map(|n| n.to_string())
            .unwrap_or_default(),
        SystemFact::Volumes => volumes().join("\n"),
        SystemFact::Machine => machine(),
        SystemFact::HostName => host_name(),
        SystemFact::ProcessId => std::process::id().to_string(),
        SystemFact::CommandName => std::env::args_os()
            .next()
            .map(|a| a.to_string_lossy().into_owned())
            .unwrap_or_default(),
        // Which of them are the script's, the program knows.
        SystemFact::CommandArguments => String::new(),
    }
}

/// What a program prints, or empty if it can't run or fails.
fn output(command: &mut Command) -> String {
    match command.output() {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        _ => String::new(),
    }
}

/// SYS-4: a new name each time, which no other program can guess: Rust asks
/// the system for the keys of its hash tables.
fn temp_name() -> String {
    use std::hash::{BuildHasher, RandomState};
    loop {
        let name = format!("xt.{:016x}", RandomState::new().hash_one(0));
        let path = std::env::temp_dir().join(name);
        if !path.exists() {
            return path.to_string_lossy().replace('\\', "/");
        }
    }
}

/// SYS-5: the bytes free on the disk a folder is on.
fn disk_space(folder: &str) -> Option<u64> {
    if cfg!(windows) {
        // PowerShell reads the path from the environment, so nothing in it
        // is taken as a command.
        let script =
            "(New-Object IO.DriveInfo ([IO.Path]::GetPathRoot($env:XT_FOLDER))).AvailableFreeSpace";
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("XT_FOLDER", folder);
        return output(&mut c).parse().ok();
    }
    // -P: one line a disk, in POSIX's own order; -k: in kilobytes.
    let text = output(Command::new("df").args(["-P", "-k", "--"]).arg(folder));
    free_in_df(&text)
}

/// The free bytes from what `df -P -k` prints: the number before the
/// percentage. Counted from there because a disk's name may have spaces.
fn free_in_df(text: &str) -> Option<u64> {
    let words: Vec<&str> = text.lines().nth(1)?.split_whitespace().collect();
    let percent = words.iter().position(|w| {
        w.strip_suffix('%')
            .is_some_and(|n| n.parse::<u64>().is_ok())
    })?;
    let free: u64 = words.get(percent.checked_sub(1)?)?.parse().ok()?;
    free.checked_mul(1024)
}

/// SYS-6: the names of the disks in use.
fn volumes() -> Vec<String> {
    if cfg!(target_os = "macos") {
        // /Volumes has a link to `/` with the startup disk's name.
        let startup = std::fs::read_dir("/Volumes").ok().and_then(|all| {
            all.filter_map(Result::ok)
                .find(|e| std::fs::read_link(e.path()).is_ok_and(|to| to == Path::new("/")))
                .map(|e| e.file_name().to_string_lossy().into_owned())
        });
        let text = output(&mut Command::new("mount"));
        mac_volumes(&text, startup.as_deref().unwrap_or("/"))
    } else if cfg!(windows) {
        ('A'..='Z')
            .map(|letter| format!("{letter}:"))
            .filter(|drive| Path::new(&format!("{drive}\\")).exists())
            .collect()
    } else {
        // Linux has no names for disks, only the folders they are at.
        mounted(&std::fs::read_to_string("/proc/mounts").unwrap_or_default())
    }
}

/// The disks in what macOS's `mount` prints (`/dev/disk3s1 on /Volumes/My
/// Disk (apfs, local)`), each named for the folder it is at. The system's own
/// parts of the startup disk, `Preboot` and so on, are among them, as in
/// OpenXTalk (observed in OXT-Beyond, 2026-12-25).
fn mac_volumes(mounts: &str, startup: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in mounts.lines() {
        let (Some(at), Some(kind)) = (line.find(" on /"), line.rfind(" (")) else {
            continue;
        };
        // `/dev` and the automounter's folders are no disks.
        let what = &line[kind + 2..];
        if what.starts_with("devfs") || what.starts_with("autofs") {
            continue;
        }
        match line.get(at + 4..kind) {
            Some("/") => names.push(startup.to_string()),
            Some(path) => names.push(path.rsplit('/').next().unwrap_or(path).to_string()),
            None => {}
        }
    }
    names
}

/// The folders real disks are at, from Linux's list of mounts (`/dev/sda1 /
/// ext4 ...`), where a space in a name is written `\040`.
fn mounted(mounts: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in mounts.lines() {
        let mut words = line.split(' ');
        if let (Some(device), Some(at)) = (words.next(), words.next()) {
            let at = at.replace("\\040", " ");
            if device.starts_with("/dev/") && !found.contains(&at) {
                found.push(at);
            }
        }
    }
    found
}

/// SYS-7: the model of the computer on macOS (`MacBookPro18,1`), else its
/// kind of processor, as `uname -m` says it.
fn machine() -> String {
    if cfg!(target_os = "macos") {
        output(Command::new("sysctl").args(["-n", "hw.model"]))
    } else if cfg!(windows) {
        std::env::var("PROCESSOR_ARCHITECTURE").unwrap_or_default()
    } else {
        output(Command::new("uname").arg("-m"))
    }
}

/// The computer's own name for itself; no lookup on the network.
fn host_name() -> String {
    if let Ok(name) = std::fs::read_to_string("/proc/sys/kernel/hostname") {
        return name.trim().to_string();
    }
    output(&mut Command::new("hostname"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn df_gives_the_free_bytes_even_with_spaces_in_a_name() {
        let head = "Filesystem 1024-blocks Used Available Capacity Mounted on\n";
        let plain = format!("{head}/dev/disk1 1000 400 600 40% /");
        assert_eq!(free_in_df(&plain), Some(600 * 1024));
        let spaced = format!("{head}//me@host/My Files 1000 400 7 40% /Volumes/My Files");
        assert_eq!(free_in_df(&spaced), Some(7 * 1024));
        assert_eq!(free_in_df(""), None);
        assert_eq!(free_in_df(&format!("{head}40% /")), None);
    }

    #[test]
    fn mac_mounts_are_named_for_their_folders() {
        let text = "/dev/disk3s1 on / (apfs, sealed, local)\ndevfs on /dev (devfs, local)\n/dev/disk3s6 on /System/Volumes/VM (apfs, local)\nmap auto_home on /System/Volumes/Data/home (autofs, automounted)\n/dev/disk5s1 on /Volumes/My Disk (1) (hfs, local)\n";
        assert_eq!(mac_volumes(text, "Main"), ["Main", "VM", "My Disk (1)"]);
    }

    #[test]
    fn linux_mounts_are_the_real_disks_once_each() {
        let text = "proc /proc proc rw 0 0\n/dev/sda1 / ext4 rw 0 0\n/dev/sdb1 /media/My\\040Disk vfat rw 0 0\n/dev/sda1 / ext4 rw 0 0\n";
        assert_eq!(mounted(text), ["/", "/media/My Disk"]);
    }

    #[test]
    fn facts_have_the_right_shape() {
        // Only shapes: what this computer is called is nobody's business.
        let temp = fact(&SystemFact::TempName);
        assert_ne!(temp, fact(&SystemFact::TempName));
        assert!(Path::new(&temp).is_absolute() && !Path::new(&temp).exists());
        let folder = std::env::temp_dir().to_string_lossy().into_owned();
        assert!(fact(&SystemFact::DiskSpace { folder })
            .parse::<u64>()
            .is_ok());
        let missing = SystemFact::DiskSpace {
            folder: "/no/such/folder".to_string(),
        };
        assert!(cfg!(windows) || fact(&missing).is_empty());
        let id = std::process::id().to_string();
        assert_eq!(fact(&SystemFact::ProcessId), id);
        assert!(!fact(&SystemFact::CommandName).is_empty());
        assert!(!fact(&SystemFact::Machine).is_empty());
    }

    #[test]
    fn a_rename_moves_and_writes_over_a_file_except_on_windows() {
        let dir = std::env::temp_dir().join(format!("xt-rename-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("in")).unwrap();
        let (a, b) = (dir.join("a.txt"), dir.join("in").join("b.txt"));
        std::fs::write(&a, "new").unwrap();
        rename(&a, &b).unwrap();
        assert!(!a.exists());
        std::fs::write(&a, "newer").unwrap();
        let again = rename(&a, &b);
        let now = std::fs::read_to_string(&b).unwrap();
        if cfg!(windows) {
            assert!(again.is_err());
            assert_eq!(now, "new");
        } else {
            assert!(again.is_ok());
            assert_eq!(now, "newer");
        }
        assert!(rename(&dir.join("none"), &a).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
