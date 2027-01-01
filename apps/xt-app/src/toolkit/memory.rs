//! A limit on the memory the page may use, on macOS (STA-32).
//!
//! The page runs in a process of its own that WebKit starts. On 2026-12-31
//! something made that process grow to 152 GB, and macOS ran out of memory
//! and stopped answering: the whole Mac had to be turned off. So a thread
//! here looks at how much it uses, and ends it long before that.
//!
//! It is a thread, not the event loop, because a page that runs away can
//! keep the main thread waiting too.
//!
//! This file is `unsafe` where it asks the system: each use says why it is
//! sound.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use objc2::runtime::NSObjectProtocol;
use objc2::{msg_send, sel};
use wry::{WebView, WebViewExtMacOS};

/// How often to look. The page that ran away took about 40 GB a second.
const EVERY: Duration = Duration::from_millis(100);

const MB: u64 = 1 << 20;
const GB: u64 = 1 << 30;

/// What the watching thread and the main thread share.
#[derive(Clone)]
pub struct Limit {
    bytes: u64,
    /// The page's process, 0 until it is known.
    pid: Arc<AtomicI32>,
    /// Whether the limit ended the page, for the message about it.
    passed: Arc<AtomicBool>,
}

impl Limit {
    /// Start watching. Nothing is looked at until `follow` finds the page.
    pub fn start() -> Self {
        let limit = Limit {
            bytes: limit_for(
                physical_memory(),
                std::env::var("XT_APP_PAGE_LIMIT_MB").ok().as_deref(),
            ),
            pid: Arc::default(),
            passed: Arc::default(),
        };
        let watching = limit.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(EVERY);
            watching.look();
        });
        limit
    }

    /// The page's process, which WebKit may have started again. Called on
    /// the main thread, where web views live.
    pub fn follow(&self, webview: &WebView) {
        let view = webview.webview();
        // Not in WebKit's published interface, so a later macOS may not
        // have it: then there is no limit, as before.
        if !view.respondsToSelector(sel!(_webProcessIdentifier)) {
            return;
        }
        // SAFETY: the view answers this message (just asked); it takes
        // nothing and gives a `pid_t`, which is an `i32`.
        let pid: i32 = unsafe { msg_send![&*view, _webProcessIdentifier] };
        self.pid.store(pid, Ordering::Relaxed);
    }

    fn look(&self) {
        let pid = self.pid.load(Ordering::Relaxed);
        // 0 and below would mean a group of processes to `kill`.
        if pid <= 0 || footprint(pid).is_none_or(|used| used <= self.bytes) {
            return;
        }
        self.passed.store(true, Ordering::Relaxed);
        self.pid.store(0, Ordering::Relaxed);
        // SAFETY: `kill` only takes numbers. The process is the page's own,
        // as its footprint could just be read under that number.
        unsafe { libc::kill(pid, libc::SIGKILL) };
    }

    /// What to tell the person when the page's process has ended, and why.
    pub fn ended_message(&self) -> String {
        let why = if self.passed.swap(false, Ordering::Relaxed) {
            format!(
                "was stopped because it used more than {} of memory",
                in_words(self.bytes)
            )
        } else {
            "stopped unexpectedly".to_string()
        };
        format!("This program {why}. Changes that weren't saved are lost.")
    }
}

/// A quarter of the computer's memory, but at least 3 GB, so a large stack
/// still opens on a small Mac, and at most 8 GB. `asked`, in megabytes, is
/// for tests, and for a stack that needs more.
fn limit_for(physical: u64, asked: Option<&str>) -> u64 {
    match asked.and_then(|mb| mb.trim().parse::<u64>().ok()) {
        Some(mb) if mb > 0 => mb.saturating_mul(MB),
        _ => (physical / 4).clamp(3 * GB, 8 * GB),
    }
}

fn in_words(bytes: u64) -> String {
    if bytes.is_multiple_of(GB) {
        format!("{} GB", bytes / GB)
    } else if bytes > GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else {
        format!("{} MB", bytes / MB)
    }
}

/// The computer's memory in bytes; 0 if the system doesn't say.
fn physical_memory() -> u64 {
    // SAFETY: `sysconf` only takes a number and gives one, -1 on failure.
    let (pages, size) = unsafe {
        (
            libc::sysconf(libc::_SC_PHYS_PAGES),
            libc::sysconf(libc::_SC_PAGESIZE),
        )
    };
    u64::try_from(pages).unwrap_or(0) * u64::try_from(size).unwrap_or(0)
}

/// The memory a process is charged for, as Activity Monitor shows it. Not
/// its resident size: memory the system has compressed isn't in that, and
/// the page that ran away was nearly all compressed.
fn footprint(pid: i32) -> Option<u64> {
    let mut usage = std::mem::MaybeUninit::<libc::rusage_info_v4>::zeroed();
    // SAFETY: the system fills in a `rusage_info_v4`, which is what
    // `RUSAGE_INFO_V4` says `usage` is and has room for.
    let failed =
        unsafe { libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V4, usage.as_mut_ptr().cast()) };
    // SAFETY: it is all numbers, so zeros are a valid one even if the
    // system had filled in nothing.
    (failed == 0).then(|| unsafe { usage.assume_init() }.ri_phys_footprint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_is_a_quarter_of_the_memory_within_bounds() {
        // STA-32.
        assert_eq!(limit_for(24 * GB, None), 6 * GB);
        assert_eq!(limit_for(8 * GB, None), 3 * GB);
        assert_eq!(limit_for(128 * GB, None), 8 * GB);
        // A system that doesn't say how much it has.
        assert_eq!(limit_for(0, None), 3 * GB);
        assert_eq!(limit_for(24 * GB, Some("500")), 500 * MB);
        assert_eq!(limit_for(24 * GB, Some("0")), 6 * GB);
        assert_eq!(limit_for(24 * GB, Some("lots")), 6 * GB);
    }

    #[test]
    fn a_process_past_the_limit_is_ended_and_one_under_it_is_not() {
        // STA-32. `sleep` stands in for the page.
        let mut page = std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .expect("sleep runs");
        let pid = page.id() as i32;
        assert!(footprint(pid).is_some_and(|used| used > 0));
        let mut limit = Limit {
            bytes: GB,
            pid: Arc::new(AtomicI32::new(pid)),
            passed: Arc::default(),
        };
        limit.look();
        assert!(page.try_wait().expect("its state").is_none());
        assert!(limit.ended_message().contains("stopped unexpectedly"));

        limit.bytes = 1;
        limit.look();
        assert!(!page.wait().expect("it ended").success());
        assert!(limit.ended_message().contains("more than"));
        // Said once: the next end has its own reason.
        assert!(limit.ended_message().contains("stopped unexpectedly"));
    }

    #[test]
    fn a_process_that_is_gone_has_no_footprint() {
        assert_eq!(footprint(i32::MAX), None);
    }
}
