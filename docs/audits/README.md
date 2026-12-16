# Audits

Outside reviews of libreXTalk, kept as they were sent, with what became of each finding. Also here: [field notes](field-notes.md), problems found in use, and [syntax gaps](syntax-gaps.md), what isn't built yet.

## 2026-12-13: security, crashes, dependencies, build (commit 916faac)

[The report (PDF)](2026-12-13-librextalk-audit.pdf), read 2026-12-14. Fix order planned with the maintainer: W-1, W-2, B-2; C-1, C-2; S-2, S-3; S-1 with S-4 (the trust model for stacks from others, a maintainer decision); B-1, B-3, B-4; the rest.

| ID | Severity | Finding | Status |
|---|---|---|---|
| W-1 | High | Windows app: the page is over WebView2's 2 MB string limit, so it can't start | fixed 2026-12-16: the page is served from the app's own address (`xtapp://`); started on macOS by hand, on Windows in CI |
| W-2 | Low | Windows app opens a console window | fixed 2026-12-16: a windowed program in release builds; a start failure shows a dialog |
| S-1 | High | Shell off is no real gate while files and sockets are open; one file turns the app's shell setting on | open |
| S-2 | Medium | `..` escapes a granted folder at restricted levels | fixed 2026-12-16 (URL-7): paths compared with `..` resolved; links on disk are left to the hosts, which do the I/O |
| S-3 | Medium | `save stack ... as` and `open stack` skip the file check | fixed 2026-12-16 (URL-8) |
| S-4 | Medium | Stack JavaScript in the app can take the bridge key | open |
| S-5 | Medium | Web IDE: every stack shares one origin and its storage | open |
| S-6 to S-9 | Low | Sockets on every interface; temporary sound file; unkeyed messages; `javascript:` links | open |
| C-1 | Medium | JSON reader panics on a backslash before a non-ASCII character | fixed 2026-12-16: an "unknown escape" error |
| C-2 | Medium | No depth limit in the parser | fixed 2026-12-16: more than 64 levels of parentheses, `not`, `-`, or blocks is an error (63 measured to fit the browser engine's stack, which overflowed at about 180) |
| C-3 to C-5 | Low | Unbounded allocation; deeply nested arrays; quadratic Markdown and RTF cases | open |
| D-1, D-2 | Low, Info | Native app crates: one unsound, one unmaintained, four yanked; engine clean | open |
| B-1 | Medium | Test release publishes without tests | fixed 2026-12-16: the test release waits for CI on the same commit and publishes only if it passed |
| B-2 | Medium | The app is started in CI only on Linux | fixed 2026-12-16: CI starts it on Windows too |
| B-3 | Low | Actions not pinned to commits | fixed 2026-12-16: pinned to commit hashes, the tag in a comment; Dependabot added 2026-12-16 for the actions, monthly (maintainer) |
| B-4 | Low | Token permissions and `--locked` | fixed 2026-12-16: CI's token is read-only; its cargo commands pass `--locked` |
| B-5 | Low | Unsigned releases, no checksums | open |
