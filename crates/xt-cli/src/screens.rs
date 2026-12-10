//! The computer's screens, for the screen functions on the command line
//! (WIN-4, SCN-1, SCN-4).
//!
//! `xt` draws no windows, but a script may still draw in a way of its own,
//! or place another program's windows, so it can ask about the monitors:
//! their rectangles, working areas, pixel scales, and depth, the main
//! screen first. Each system is asked with a program it already has, as
//! `system_colors` does:
//!
//! - macOS: AppKit's `NSScreen`, through JavaScript for Automation
//!   (`osascript`). The first of `NSScreen.screens` is the one with the
//!   menu bar; AppKit counts up from the bottom, so the rectangles are
//!   turned over to count down from the main screen's top.
//! - Linux and other X11 systems: `xrandr --query`, the primary output
//!   first. It knows no working areas, so they are the whole screens.
//! - Windows: `System.Windows.Forms.Screen` through PowerShell.
//!
//! Where none answers (no display, as over SSH), there are no screens and
//! the functions give empty, as before. The answer is kept for a moment,
//! since a script may read several screen functions in a row.

use std::cell::RefCell;
use std::time::{Duration, Instant};

/// One screen: `left,top,right,bottom` of the whole screen and of its
/// working area, device pixels per script pixel, and bits per pixel.
#[derive(Debug, Clone, PartialEq)]
pub struct Screen {
    pub rect: [i64; 4],
    pub working: [i64; 4],
    pub scale: f64,
    pub depth: u32,
}

/// The screens, the main one first, asked for again after a short while
/// (a screen may be plugged in or moved while a script runs).
#[derive(Default)]
pub struct Screens {
    kept: RefCell<Option<(Instant, Vec<Screen>)>>,
}

const KEEP_FOR: Duration = Duration::from_secs(2);

impl Screens {
    pub fn get(&self) -> Vec<Screen> {
        if let Some((when, screens)) = &*self.kept.borrow() {
            if when.elapsed() < KEEP_FOR {
                return screens.clone();
            }
        }
        let screens = ask_the_system();
        *self.kept.borrow_mut() = Some((Instant::now(), screens.clone()));
        screens
    }
}

/// `left,top,right,bottom`, as the screenRects gives each line.
pub fn rect_text(r: &[i64; 4]) -> String {
    format!("{},{},{},{}", r[0], r[1], r[2], r[3])
}

fn ask_the_system() -> Vec<Screen> {
    if cfg!(target_os = "macos") {
        run("osascript", &["-l", "JavaScript", "-e", MAC_SCRIPT])
            .map_or_else(Vec::new, |o| parse_lines(&o))
    } else if cfg!(windows) {
        run(
            "powershell",
            &["-NoProfile", "-NonInteractive", "-Command", WINDOWS_SCRIPT],
        )
        .map_or_else(Vec::new, |o| parse_lines(&o))
    } else {
        run("xrandr", &["--query"]).map_or_else(Vec::new, |o| parse_xrandr(&o))
    }
}

/// A program's output, or nothing if it isn't there or fails.
fn run(program: &str, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new(program)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Each screen as `l,t,r,b l,t,r,b scale depth` (the whole screen, then
/// its working area), in top-down coordinates from the main screen's
/// top-left.
const MAC_SCRIPT: &str = r#"ObjC.import('AppKit');
const all = $.NSScreen.screens;
const lines = [];
if (all.count > 0) {
  const top = all.objectAtIndex(0).frame.size.height;
  const rect = (f) => [f.origin.x, top - (f.origin.y + f.size.height), f.origin.x + f.size.width, top - f.origin.y].map(Math.round).join(',');
  for (let i = 0; i < all.count; i++) {
    const s = all.objectAtIndex(i);
    // 24-bit color is kept in 32 bits a pixel, which LiveCode-style
    // engines report (OXT-Beyond on macOS, observed 2026-12-10: 32).
    const bits = Number($.NSBitsPerPixelFromDepth(s.depth));
    lines.push(rect(s.frame) + ' ' + rect(s.visibleFrame) + ' ' + s.backingScaleFactor + ' ' + (bits === 24 ? 32 : bits));
  }
}
lines.join('\n');"#;

/// The same lines from Windows, the primary screen first.
const WINDOWS_SCRIPT: &str = "Add-Type -AssemblyName System.Windows.Forms; \
[System.Windows.Forms.Screen]::AllScreens | Sort-Object { -not $_.Primary } | ForEach-Object { \
$b = $_.Bounds; $w = $_.WorkingArea; \
'{0},{1},{2},{3} {4},{5},{6},{7} 1 {8}' -f $b.Left, $b.Top, $b.Right, $b.Bottom, $w.Left, $w.Top, $w.Right, $w.Bottom, $_.BitsPerPixel }";

/// Read `l,t,r,b l,t,r,b scale depth` lines; lines that don't fit are
/// skipped.
pub fn parse_lines(output: &str) -> Vec<Screen> {
    output
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let rect = four(words.next()?)?;
            let working = four(words.next()?)?;
            let scale = words.next()?.parse().ok()?;
            let depth = words.next()?.parse().ok()?;
            Some(Screen {
                rect,
                working,
                scale,
                depth,
            })
        })
        .collect()
}

fn four(text: &str) -> Option<[i64; 4]> {
    let n: Vec<i64> = text
        .split(',')
        .map(|v| v.trim().parse::<f64>().ok().map(|f| f.round() as i64))
        .collect::<Option<_>>()?;
    n.try_into().ok()
}

/// Read `xrandr --query`: each `NAME connected [primary] WxH+X+Y ...` line
/// is a screen in use, the primary one first.
pub fn parse_xrandr(output: &str) -> Vec<Screen> {
    let mut screens = Vec::new();
    for line in output.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.get(1) != Some(&"connected") {
            continue;
        }
        let primary = words.get(2) == Some(&"primary");
        let Some(rect) = words.iter().find_map(|w| geometry(w)) else {
            continue;
        };
        let screen = Screen {
            rect,
            working: rect,
            scale: 1.0,
            depth: 24,
        };
        if primary {
            screens.insert(0, screen);
        } else {
            screens.push(screen);
        }
    }
    screens
}

/// `1920x1080+0+0` as `left,top,right,bottom`.
fn geometry(word: &str) -> Option<[i64; 4]> {
    let (size, place) = word.split_once('+')?;
    let (w, h) = size.split_once('x')?;
    let (x, y) = place.split_once('+')?;
    let [w, h, x, y]: [i64; 4] = [w, h, x, y].map(|n| n.parse().unwrap_or(-1));
    (w > 0 && h > 0 && x >= 0 && y >= 0).then_some([x, y, x + w, y + h])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_from_macos_and_windows_are_read() {
        let screens = parse_lines(
            "0,0,1352,878 0,35,1352,878 2 24\n-1920,-200,0,880 -1920,-200,0,840 1 32\nnonsense\n",
        );
        assert_eq!(screens.len(), 2);
        assert_eq!(screens[0].rect, [0, 0, 1352, 878]);
        assert_eq!(screens[0].working, [0, 35, 1352, 878]);
        assert_eq!(screens[0].scale, 2.0);
        assert_eq!(screens[1].rect, [-1920, -200, 0, 880]);
        assert_eq!(screens[1].depth, 32);
    }

    #[test]
    fn xrandr_puts_the_primary_screen_first() {
        let output = "Screen 0: minimum 8 x 8, current 4480 x 1440, maximum 32767 x 32767\n\
            HDMI-1 connected 2560x1440+1920+0 (normal left inverted right) 597mm x 336mm\n\
               2560x1440     59.95*+\n\
            eDP-1 connected primary 1920x1080+0+180 (normal left inverted right) 344mm x 194mm\n\
            DP-1 disconnected (normal left inverted right x axis y axis)\n\
            DP-2 connected (normal left inverted right x axis y axis)\n";
        let screens = parse_xrandr(output);
        let rects: Vec<String> = screens.iter().map(|s| rect_text(&s.rect)).collect();
        // DP-2 is plugged in but off: it has no place, so it isn't a screen.
        assert_eq!(rects, vec!["0,180,1920,1260", "1920,0,4480,1440"]);
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn macos_answers_with_whole_rectangles() {
        // A Mac with no display session (some build machines) has none.
        for s in ask_the_system() {
            assert!(s.rect[2] > s.rect[0] && s.rect[3] > s.rect[1], "{s:?}");
            assert!(s.scale >= 1.0, "{s:?}");
        }
    }
}
