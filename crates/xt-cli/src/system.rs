//! Renaming files, and facts about the system: `rename`, `the tempName`,
//! `the diskSpace`, `the volumes`, and so on (SYS-2 to SYS-9).
//!
//! What Rust's standard library can't tell comes from a small program every
//! system has: `df`, `sysctl`, `uname`, `hostname`, and PowerShell on
//! Windows. Nothing here uses the network. `apps/xt-app` uses this file
//! too, so it depends on nothing but `xt-core`.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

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
        SystemFact::OwnPath => std::env::current_exe()
            .map(|p| own_path(&p).to_string_lossy().replace('\\', "/"))
            .unwrap_or_default(),
        SystemFact::ApplicationPaths { path } => folders_text(&application_folders(path)),
        SystemFact::ApplicationPath {
            name,
            path,
            folders,
        } => {
            let folders = match folders.trim() {
                "" => application_folders(path),
                set => set.lines().map(|f| home_folder(f.trim())).collect(),
            };
            find_program(name, &folders)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default()
        }
    }
}

/// ENV-7: a fact, where a program found in no folder is asked of the
/// person's shell, the last resort. Only where scripts may run shell
/// commands, as this runs the shell's setup files; and not when the script
/// chose `the applicationPaths`, since then it said where to look.
pub fn fact_or_shell(what: &SystemFact, shell_allowed: bool) -> String {
    let said = fact(what);
    match what {
        SystemFact::ApplicationPath {
            name,
            path,
            folders,
        } if said.is_empty() && shell_allowed && folders.trim().is_empty() => {
            if is_built_in(name) {
                return name.clone();
            }
            shell_finds(&person_shell(), name, path, SHELL_LIMIT)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default()
        }
        _ => said,
    }
}

/// Is this a command `shell()` has without a file, as `export` is? Then its
/// answer is its own name, as `command -v` gives it (ENV-7).
fn is_built_in(name: &str) -> bool {
    if cfg!(windows) {
        // cmd can't be asked, so these are the ones its documentation lists.
        return CMD_COMMANDS.iter().any(|c| c.eq_ignore_ascii_case(name));
    }
    if !is_plain_name(name) {
        return false;
    }
    // The shell `shell()` runs, not the person's: theirs may have others.
    // It isn't a login shell, so no setup files run.
    let mut command = Command::new("/bin/sh");
    command
        .args(["-c", "command -v \"$XT_NAME\""])
        .env("XT_NAME", name);
    output_within(&mut command, SHELL_LIMIT).is_some_and(|said| said.trim_end() == name)
}

const CMD_COMMANDS: &[&str] = &[
    "assoc", "break", "call", "cd", "chdir", "cls", "color", "copy", "date", "del", "dir", "echo",
    "endlocal", "erase", "exit", "for", "ftype", "goto", "if", "md", "mkdir", "mklink", "move",
    "path", "pause", "popd", "prompt", "pushd", "rd", "rem", "ren", "rename", "rmdir", "set",
    "setlocal", "shift", "start", "time", "title", "type", "ver", "verify", "vol",
];

/// Only a name: never an option, a place, or a pattern.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('-') && !name.contains(['/', '\\', ':', '*', '?', '\0'])
}

/// How long the shell may take: some setup files are slow, and one that
/// waits for something would never end.
const SHELL_LIMIT: Duration = Duration::from_secs(3);

/// The shell the person logs in with; on Windows the `where` program.
fn person_shell() -> PathBuf {
    if cfg!(windows) {
        // By its whole path, so no other `where` can run in its place.
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        return Path::new(&root).join("System32").join("where.exe");
    }
    std::env::var_os("SHELL")
        .map(PathBuf::from)
        .filter(|s| s.is_absolute())
        .unwrap_or_else(|| PathBuf::from("/bin/sh"))
}

/// Ask a shell where a program is (ENV-7). As a login shell it reads the
/// person's setup files, which may add folders our `$PATH` lacks. `which` is
/// for csh and tcsh, which have no `command`.
fn shell_finds(shell: &Path, name: &str, path: &str, limit: Duration) -> Option<PathBuf> {
    if !is_plain_name(name) {
        return None;
    }
    let mut command = Command::new(shell);
    if cfg!(windows) {
        // `$PATH:` keeps it from looking in the current folder first.
        command.arg(format!("$PATH:{name}"));
    } else {
        // csh takes `-l` only alone, and reads `.cshrc` without it.
        let csh = shell.file_name().is_some_and(|n| n == "csh" || n == "tcsh");
        if !csh {
            command.arg("-l");
        }
        // The name goes in the environment, so nothing in it is a command.
        command
            .args(["-c", "command -v \"$XT_NAME\" || which \"$XT_NAME\""])
            .env("XT_NAME", name);
    }
    if !path.is_empty() {
        command.env("PATH", path);
    }
    // A setup file may print something too, and the answer for an alias is no
    // path: take the last line that is a program.
    let said = output_within(&mut command, limit)?;
    let mut paths = said.lines().map(|l| PathBuf::from(l.trim()));
    if cfg!(windows) {
        // `where` lists every one, the first being the one that would run.
        return paths.find(|p| p.is_absolute() && is_program(p));
    }
    paths.rfind(|p| p.is_absolute() && is_program(p))
}

/// What a program prints, unless it takes longer than this; then it is
/// stopped.
fn output_within(command: &mut Command, limit: Duration) -> Option<String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut out = child.stdout.take()?;
    let (send, receive) = mpsc::channel();
    // Reading waits, so another thread does it. If something the shell
    // started keeps the output open, that thread is left behind.
    std::thread::spawn(move || {
        let mut said = Vec::new();
        let _ = out.read_to_end(&mut said);
        let _ = send.send(said);
    });
    let said = receive.recv_timeout(limit).ok();
    // Harmless if it has ended; `wait` then clears it from the system's list.
    let _ = child.kill();
    let _ = child.wait();
    said.map(|s| String::from_utf8_lossy(&s).into_owned())
}

/// The application a program is in: on macOS the `.app` around it, which is
/// what a person sees; else itself.
fn own_path(program: &Path) -> &Path {
    let bundle = program
        .parent()
        .filter(|p| p.ends_with("Contents/MacOS"))
        .and_then(|p| p.ancestors().nth(2))
        .filter(|p| p.extension().is_some_and(|e| e == "app"));
    bundle.unwrap_or(program)
}

/// Where Homebrew (Apple Silicon's, then Intel's) and MacPorts put commands
/// (ENV-4), which the `$PATH` of an app opened from the Finder lacks.
pub const COMMAND_FOLDERS: &[&str] = &[
    "/opt/homebrew/bin",
    "/opt/homebrew/sbin",
    "/usr/local/bin",
    "/usr/local/sbin",
    "/opt/local/bin",
    "/opt/local/sbin",
];

/// ENV-6: the folders of this `$PATH`, first, so a command is the one a
/// shell would run; then the system's for applications. Only those that
/// exist, none twice.
fn application_folders(path: &str) -> Vec<PathBuf> {
    let more: Vec<PathBuf> = if cfg!(target_os = "macos") {
        let applications = [
            "/Applications",
            "/Applications/Utilities",
            "~/Applications",
            "/System/Applications",
            "/System/Applications/Utilities",
        ];
        let all = COMMAND_FOLDERS.iter().chain(&applications);
        all.map(|f| home_folder(f)).collect()
    } else if cfg!(windows) {
        ["ProgramFiles", "ProgramFiles(x86)"]
            .iter()
            .filter_map(|name| std::env::var_os(name).map(PathBuf::from))
            .collect()
    } else {
        COMMAND_FOLDERS.iter().map(PathBuf::from).collect()
    };
    let mut found: Vec<PathBuf> = Vec::new();
    for folder in std::env::split_paths(path).chain(more) {
        if folder.is_absolute() && folder.is_dir() && !found.contains(&folder) {
            found.push(folder);
        }
    }
    found
}

fn folders_text(folders: &[PathBuf]) -> String {
    let lines: Vec<String> = folders
        .iter()
        .map(|f| f.to_string_lossy().replace('\\', "/"))
        .collect();
    lines.join("\n")
}

/// `~/` is the person's own folder.
fn home_folder(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => Path::new(&home).join(rest),
        _ => PathBuf::from(path),
    }
}

/// ENV-5: the first program with this name, as `which` finds it, or an
/// application with or without its ending. A whole path is itself, if there
/// is a program there.
fn find_program(name: &str, folders: &[PathBuf]) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    let endings: &[&str] = if cfg!(target_os = "macos") {
        &["", ".app"]
    } else if cfg!(windows) {
        &["", ".exe", ".com", ".cmd", ".bat"]
    } else {
        &[""]
    };
    let at = |place: PathBuf| {
        endings.iter().find_map(|ending| {
            let mut path = place.clone().into_os_string();
            path.push(ending);
            Some(PathBuf::from(path)).filter(|p| is_program(p))
        })
    };
    if Path::new(name).is_absolute() || name.starts_with("~/") {
        return at(home_folder(name));
    }
    // Only a name: `../x` would leave the folders.
    if name.contains(['/', '\\']) || name == ".." || name == "." {
        return None;
    }
    folders.iter().filter(|f| f.is_absolute()).find_map(|f| {
        // On Windows an application is mostly in a folder of its own name.
        let own = cfg!(windows).then(|| f.join(name).join(name));
        at(f.join(name)).or_else(|| own.and_then(&at))
    })
}

fn is_program(path: &Path) -> bool {
    let ending = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let Ok(about) = path.metadata() else {
        return false;
    };
    if about.is_dir() {
        return cfg!(target_os = "macos") && ending.eq_ignore_ascii_case("app");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        about.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        ["exe", "com", "cmd", "bat"]
            .iter()
            .any(|e| ending.eq_ignore_ascii_case(e))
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

    #[test]
    fn an_application_is_the_bundle_around_its_program() {
        // ENV-5: `appPath()`.
        let own = |p: &str| own_path(Path::new(p)).to_string_lossy().into_owned();
        assert_eq!(own("/A/My.app/Contents/MacOS/my"), "/A/My.app");
        assert_eq!(own("/usr/local/bin/xt"), "/usr/local/bin/xt");
        assert!(Path::new(&fact(&SystemFact::OwnPath)).exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_shell_is_asked_last_and_only_a_program_is_taken() {
        // ENV-7: with shells of our own, so nobody's setup files run.
        use std::os::unix::fs::PermissionsExt;
        let top = std::env::temp_dir().join(format!("xt-shell-{}", std::process::id()));
        std::fs::create_dir_all(&top).unwrap();
        let make = |name: &str, text: &str| {
            let file = top.join(name);
            std::fs::write(&file, format!("#!/bin/sh\n{text}\n")).unwrap();
            let mode = std::fs::Permissions::from_mode(0o755);
            std::fs::set_permissions(&file, mode).unwrap();
            file
        };
        let tool = make("xt-hidden-tool", "");
        // Its setup adds a folder and prints a greeting; then `-l -c <text>`.
        let setup = format!("PATH=\"$PATH:{}\"; echo Hello", top.display());
        let shell = make(
            "myshell",
            &format!("{setup}\n[ \"$1\" = -l ] && eval \"$3\""),
        );
        let csh = make("tcsh", &format!("{setup}\n[ \"$1\" = -c ] && eval \"$2\""));
        let limit = Duration::from_secs(20);
        let find = |shell: &Path, name: &str| shell_finds(shell, name, "/usr/bin:/bin", limit);
        assert_eq!(find(&shell, "xt-hidden-tool"), Some(tool.clone()));
        assert_eq!(find(&csh, "xt-hidden-tool"), Some(tool));
        let mark = top.join("mark");
        let nasty = format!("x; touch {}", mark.display()).replace('/', "$(printf /)");
        // A built-in command is no file; it is known by its name.
        assert!(is_built_in("export") && is_built_in("alias"));
        assert!(!is_built_in("xt-no-such-tool") && !is_built_in(&nasty) && !is_built_in("-v"));
        for none in ["", "-v", "export", "xt-no-such-tool", "../x", &nasty] {
            assert_eq!(find(&shell, none), None, "{none}");
        }
        assert!(!mark.exists());
        assert_eq!(find(&top.join("no-shell"), "ls"), None);
        // One that never ends is stopped.
        let slow = make("slow", "exec sleep 30");
        let start = std::time::Instant::now();
        let none = shell_finds(&slow, "ls", "/bin", Duration::from_millis(200));
        assert_eq!(none, None);
        assert!(start.elapsed() < Duration::from_secs(15));
        std::fs::remove_dir_all(&top).unwrap();
    }

    #[test]
    fn no_shell_is_asked_where_it_isnt_allowed_or_needed() {
        // ENV-7: a name no computer has; with folders of the script's own,
        // or without permission, the answer is empty without asking.
        let ask = |folders: &str, allowed| {
            let what = SystemFact::ApplicationPath {
                name: "xt-no-such-program".into(),
                path: String::new(),
                folders: folders.into(),
            };
            fact_or_shell(&what, allowed)
        };
        assert_eq!(ask("", false), "");
        assert_eq!(ask("/no/such", true), "");
    }

    #[cfg(unix)]
    #[test]
    fn a_program_is_found_in_the_first_folder_that_has_it() {
        // ENV-5, ENV-6: only one that can run, and only by its name.
        use std::os::unix::fs::PermissionsExt;
        let top = std::env::temp_dir().join(format!("xt-find-{}", std::process::id()));
        let (a, b) = (top.join("a"), top.join("b"));
        for (folder, name, mode) in [
            (&a, "tool", 0o644),
            (&b, "tool", 0o755),
            (&a, "other", 0o755),
        ] {
            std::fs::create_dir_all(folder).unwrap();
            std::fs::write(folder.join(name), "").unwrap();
            let mode = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(folder.join(name), mode).unwrap();
        }
        std::fs::create_dir_all(a.join("Pretty.app")).unwrap();
        let folders = [PathBuf::from("."), a.clone(), b.clone()];
        let find = |name: &str| find_program(name, &folders);
        assert_eq!(find("tool"), Some(b.join("tool")));
        assert_eq!(find("other"), Some(a.join("other")));
        for none in ["", ".", "..", "../b/tool", "b/tool", "nothing"] {
            assert_eq!(find(none), None, "{none}");
        }
        let whole = b.join("tool").to_string_lossy().into_owned();
        assert_eq!(find(&whole), Some(b.join("tool")));
        let app = cfg!(target_os = "macos").then(|| a.join("Pretty.app"));
        assert_eq!(find("Pretty"), app);
        // The `$PATH`'s folders come first, each once, if it is there.
        let path = format!("{}:{}:/no/such:{}", b.display(), a.display(), b.display());
        assert_eq!(application_folders(&path)[..2], [b, a]);
        assert_eq!(
            application_folders(&path)
                .iter()
                .filter(|f| f.ends_with("b"))
                .count(),
            1
        );
        std::fs::remove_dir_all(top).unwrap();
    }
}
