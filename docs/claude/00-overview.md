# libreXTalk: project guide for Claude Code

libreXTalk (always written in camelCase, lowercase in crate and file names) is a clean-room, permissively licensed xTalk interpreter and runtime written in Rust. It is a headless engine with pluggable GUI toolkit backends, built to be as extensible as possible and as reducible as possible.

This file is the project's memory.
It was assembled from a long design conversation, so it records decisions, their reasons, what is built, what is only planned, and how to work with the maintainer.
`CLAUDE.md` is the short version, loaded in every session; read the sections here that the job needs.
Where it says **Decided**, do not reopen the question without asking.
Where it says **Provisional** or **Open**, it is fair to propose changes.

> **Status.** Almost all code was written by an AI assistant working with the maintainer. Since 2026-11-27 it is built and tested on every change: as of 2026-11-28 `cargo test --workspace` passes 250 tests natively and 244 as WebAssembly, and CI runs tests on Linux, macOS, and Windows, clippy, rustfmt, `cargo deny`, and the browser tests. In a fresh checkout, run `cargo build` and `cargo test` first and fix whatever breaks, with every fix kept small and explained.

## Recent maintainer decisions (read first)

These came after the first version of this file and change or extend it. Details are in sections 5.7 to 5.12 and the decisions log (section 9).

1. **Out-of-range chunks read as empty, as in other xTalks** (maintainer, 2026-12-02; this reverses the strict error from commit `4835f21`).
   Reading a chunk that does not exist gives empty, is never an error, and leaves `the result` alone (CHK-15); writing past the end never errors either (CHK-16).
   The engine hands a **warning** to `Host::warn` instead (WRN-1), which does nothing by default and which development hosts show (`xt run --warnings`, `:warnings`, the browser console).
   So chunks need no strict/lenient split.
   Tests: `out_of_range_reads_are_empty`, `out_of_range_reads_warn_the_host_and_leave_the_result_alone`, `writes_past_the_end_grow_the_text`.
2. **Strict and lenient modes** are being considered, not decided.
   Lenient is HyperCard-like and avoids errors; strict raises them.
   Core language names and some "protected" standard-library names can never be overridden; others can be, in lenient mode.
   Conflicts are reported as **reserved errors**, and the reserved set can be **dynamic** because the standard library adds names (5.7).
3. **Reserved words:** the direction is a small to medium set of reserved words in the core, in the Smalltalk tradition. This **supersedes** the earlier "no reserved words" decision. The code still has none (5.8).
4. **The standard library provides much of the basic syntax and the platform-specific features** beyond the core language, and it sits just before the engine in the message path (5.3).
5. **Parts are defined with a `part ... end part` syntax, and the standard library creates the standard part set from such definitions at startup.** Built 2026-11-29: the standard kinds' properties now come from `stdlib/parts.xt` (PRT-10); the prototype tables are gone (5.10).
6. **Cached precompiled bytecode is welcome**, as long as the engine can recompile from source on the fly whenever the source changes. The language must be extensible through this mechanism, like LiveCode Builder, but **without a second, side-car language** (5.11).
7. **Interoperability with other xTalks is a long-term goal**: LiveCode and OpenXTalk first, then HyperTalk, then OpenXION, then WebTalk (Tom Perry), SuperCard, Oracle Media Objects, Macromedia Lingo, and others.
   That includes **importing and exporting stack files**, with graceful downgrading and warnings about data loss (5.12).
8. **The stack file format PDF has arrived:**
   `The OXT stack file formats.pdf` (Seth Morrow, 2026-11-19) in the repo root.
   It is published with its author's agreement (he sent it to the maintainer, and it is publicly posted on the OpenXTalk forums, openxtalk.org/forums/), and is committed in `7900431` (2026-11-24).
   It describes the binary REVO format (versions 2700 to 8100, big-endian tagged records) and script-only stacks.
   It was written from GPL engine source, so it is **docs only**: implement from the PDF, never consult the source, do not reuse its C++ function names (section 4, 5.12).
9. **More standard object types:** besides button, image, field, graphic, and so on, the standard set includes **resource objects** (`file`, `url`, `audioClip`/`audioClips`, `videoClip`/`videoClips`) and a **generic `part`** kind.
   `widget(s)` and `control(s)` are synonyms for `part`, as in OpenXTalk, for HyperCard compatibility.
   All are defined with `part ... end part` (5.10, 5.13).
10. **`the platform` and `the processor` are part of the core language**, because libraries use them to choose implementations (for example, allowing AppleScript and JavaScript-for-Automation scripting only on macOS). `the environment` comes later (5.14).
11. **A Nintendo Wii / Wii U PowerPC target** (compiled to `.dol`) joins the list of platforms. It forces the core to be `no_std + alloc` capable and to define byte order in every binary format (5.15).
12. **Not supported: EPS objects** (Display PostScript is gone; PDF replaced it). **Not yet: IDE palettes** (the magnify and colors palette objects). **Later: a player control.** An OXT import that meets any of these lists it in the loss report; it never drops it silently (5.12).
13. **More `ask` and `answer` forms** are planned: `ask file`, `answer file`, `answer folder`, `answer color`, `answer effect`, `answer record`, and similar. Each is a host dialog, so each is a `Host` method with a headless default (5.16).
14. **A stack file format of our own** is being designed: a version-control-friendly text form that is valid HTML (custom `xt-` elements, scripts in `<script type="text/x-xtalk">`, binary resources as wrapped base64 data URLs, so the file renders when opened in a browser), plus a compact binary sibling.
    The prompt needs `open stack` and `save stack` (5.17).
    Extensions: `.xtstack` (binary) and `.xtstack.html` (text).
15. **A stack saved as `.xtstack.html` should run as an offline web page**, interactivity included, using a minimal build of the engine compiled to WebAssembly (5.18).
16. **The browser is a main target and a main test platform** (2026-11-27): WebAssembly/JS/HTML5 builds serve both fused standalone apps and the future IDE.
    The HTML5 backend may use standard DOM elements and HTML5 APIs (canvas, and so on) for rendering and underlying implementation, working around sandboxing and permission limits as needed (5.18).
17. **Core data formats besides text** (2026-11-28): JSON (with prettified and minified output), XML, zip-compressed data, base64, and the styled-text forms (`the styledText`, `the RTFText`, `the HTMLText`, GitHub-flavored Markdown).
    Drop-in replacements for OpenXTalk's externals **mergJSON**, **revZip**, and **revXML**, as compatible as possible, keep scripts portable between libreXTalk, OXT Beyond and LiveCode Community, WebTalk, and others.
    Syntax includes `JSONToArray`, `ArrayToJSON`, `the JSON of tArray`, `the minified JSON of ...`, `the prettified JSON of ...`, and `the JSON of the properties of <part>`.
    JSON and XML also describe objects readably; binary data in text-only files is base64, optionally zip-compressed first (5.20).
18. **User levels, as in HyperCard** (2026-11-28; **default changed 2026-11-29: with no level set, everything is allowed (level 6); the level is an optional restriction, for example for an educator in a classroom**): an engine-wide mode switch, between and beyond browse and edit, so beginners and non-programmers (pre-teen children, grandparents) can build something interactive and fun, and grow into more advanced features as they learn.
    Lower levels turn off features that could do damage (such as `shell()`) or that overwhelm.
    Accessibility for beginners is a goal for the whole project (5.21).
19. **Two more standard parts** (2026-11-28; first step built 2026-11-29, PRT-11): a **`player`** (a media playback controller, the "player control" of item 12) and a **`browser`** part that holds a web page in its own context, with a settable `url` and `htmlText`, like the Browser widget of OpenXTalk Beyond (Community engine).
    Both are defined with `part ... end part` like every other kind (5.19).
20. **JavaScript in the browser** (2026-11-28; `do ... as javascript` in the page built 2026-11-29, JS-1): when a stack runs in a browser, `do tJS as javascript` runs JavaScript in that page, and `do tJS as javascript in control tMyBrowser` runs it inside a browser part's own context, as in OpenXTalk Community (5.19).
21. **Colors in every LiveCode Community format, plus floating point** (2026-11-28): hexadecimal (`#FF0000`), the MetaCard color names (derived long ago from the X11 list), comma-separated triplets and RGBA, and LCB's floating-point form, four numbers from 0.0 to 1.0, where `1.0,0,0,0.5` is full red at 50% opacity.
    Floating point is meant to render better in higher-fidelity and HDR color spaces.
    Named color-swatch lists can later be added from GIMP palette files and from OS color lists (5.22).
22. **In the browser, the engine's renderer is the window manager** (2026-11-28): `the screen` is the browser window, and there is no window manager, so the HTML5 backend draws a window frame around each open stack, by default like common Linux desktop window frames, in light or dark to match the browser's preference, with stack modes and decorations as desktop apps have them (5.23).
23. **Menus: menu buttons and menubars as in LiveCode, plus HyperCard's menu syntax and messages** (2026-11-28): menu buttons, and menubars made of a group of menu buttons, matching LiveCode; and, for HyperTalk compatibility where possible, HyperCard's `create menu`, `put ... into menu ... with menuMessages ...`, `doMenu`, and the `doMenu` and menu messages (5.24).
24. **First-class light and dark themes** (2026-11-29): the card surface and every part's colors follow `the systemAppearance`.
    Unset colors are **inherited** along the owner chain and finally from the **theme**: the operating system's own colors where the host can read them (for example the macOS system color lists, `NSColorList`), or, where there are none (the browser without system colors, the Wii, headless), **generic light and dark defaults** built into the engine, chosen by `the systemAppearance`.
    Color properties on the standard parts must work first; today only graphics have them (5.25).
25. **American English spellings are the default** (2026-11-29): canonical names of properties, commands, functions, and messages use American spelling (`color`, `foreColor`, `colorNames`, `answer color`).
    British spellings (`colour`, `backgroundColour`) are accepted as synonyms where they are common, and are always stored, saved, listed, and reported under the American name.
26. **A syntax dictionary in the repository** (2026-11-29): `docs/dictionary/`, one Markdown file per entry (`<name>.<type>.md`), each with a header giving its type, the layer that implements it, its status, synonyms, rule IDs, and compatibility, then syntax, description, and examples.
    The examples are tests, and a coverage test fails when the engine knows a name the dictionary doesn't (DIC-1 to DIC-3).
    `tools/dictionary.mjs` builds the searchable page published beside the test build.
    It is the start of the formal syntax dictionary; entries are written fresh, never copied from LiveCode's or OXT's dictionaries.
27. **Mac HyperCard stacks are imported with a reader ported from HC** (maintainer, 2026-12-05): HC (cleobuline/hc) is MIT, so its reader is ported with its notice, in its own crate `xt-mhc-stak` (`mhc` for Mac HyperCard, leaving room for Apple IIGS stacks).
    Card and background pictures become images layered as in HyperCard, which scripts don't count as parts (5.12, `docs/design/mhc-import.md`).
28. **`the version` is this build's own** (maintainer, 2026-12-05): `the version`, `the version of the interpreter` (OpenXION), and `the version of HyperCard` give libreXTalk's own version number, not a number imitating HyperCard or LiveCode, even though old scripts comparing it then take their paths for old versions; `the name of the interpreter` is `libreXTalk` (VER-1 to VER-3, section 6).
29. **The message box is a palette stack of our own** (maintainer, 2026-12-05): its own stack window wherever one can be shown, on the web page's stand-in screen as in desktop builds, as in HyperCard and the Community Engine; written in xTalk in the standard library, not ported or host-drawn; HyperCard's other palettes (scroll, tools, patterns) only warn, and a navigator for stack windows across screens is planned instead of a scroll palette (MSG-1 to MSG-3, WIN-18, 5.23).
30. **Painting happens in image parts** (maintainer, 2026-12-05): `the enablePainting` of an image (true by default) allows it; painting adds to the existing pixels and empties the `svgXML` that made them, and setting the `svgXML` redraws the pixels (PNT-1 to PNT-3, DRW-4, 5.20).
31. **The web page is the lXT Web IDE** (maintainer, 2026-12-05): its controls move into stacks, as in HyperCard and LiveCode: Download and Standalone are in the File menu (STA-10), and the Script area is the Message Box's Script tab (MSG-4), its sample a Tour card; the Console and the stack list stay for now (5.18, 5.23).
32. **Only the IDE's own windows are kept on the screen** (maintainer, 2026-12-05): the Message Box and the Tools palette keep their title bars below the top of the working screenRect (WIN-22, MSG-9); people may do what they want with their own stacks' windows: a user-centric ethos. Since 2026-12-20 (maintainer), any stack's window also opens below that top (WIN-41); after that it may go anywhere.
33. **A Home stack for the IDE, in the IDE's preferences folder** (maintainer, 2026-12-09): as HyperCard kept its settings in Home, a stack named `Home` in `xtFolder("preferences")` holds the engine's and the IDE's settings, is their editor, and keeps the recent-file lists and, for the session only, recent card pictures; it is for the IDE alone and never in the message path; a person's own libraries and additions go in the message path's library layer (`start using`), loaded from a folder beside it (`docs/design/home-stack.md`, IDE-2, HOM).
34. **Window behavior follows freedesktop.org's specifications** (maintainer, 2026-12-09): window modes, states, and stacking are defined by EWMH (with ICCCM), so stacks line up with every window manager, Openbox included; OpenStep, Cocoa, the classic Toolbox, and the xTalk dialects back it up and supply names and synonyms; for now, the modes today's xTalk implementations share (`docs/design/window-modes.md`, WIN-23 to WIN-30, window shapes WIN-30); in a browser, which has no window manager, the page is one, playing the spec's window-manager side (WIN-29).
35. **Versions start with the year, and imported stacks see their own engine's** (maintainer, 2026-12-10): libreXTalk's version is the year's two digits, the release, and a fix number: 26.0 after the testing phase, then 26.0.1 (until 2100); a stack imported from MetaCard, LiveCode, or OpenXTalk sees the version of the engine that saved it as `the version`, so MetaCard's IDE and similar checks run unchanged; decision 28 still holds for libreXTalk's own stacks (VER-4).
36. **Painting goes past MetaCard's** (maintainer, 2026-12-11): the paint tools, when built, include HyperCard 1.2's Draw Multiple (`multiple`, `multiSpace`) and Draw Centered (`centered`) and MacPaint's Brush Mirrors (`the brushMirrors`, the maintainer's name, since no xTalk has one) (PNT-5 to PNT-7, 5.20).
37. **HyperCard 1.0 is the baseline xTalk** (maintainer, 2026-12-11): all later xTalk dialects took HyperTalk as their model, so HyperCard 1.0's behavior, as Apple's HyperCard User's Guide (1987) documents it, is the base level of the dialect; later dialects build on it, with OpenXTalk first where they differ (goal 10).
38. **Binary data in its most efficient form** (maintainer, 2026-12-11): binary data, pictures first, is kept in the most compact form that doesn't cost compatibility or much speed, and media stays streamable where it can; an image keeps its picture file, and pixels are made only when needed (IMG-1 to IMG-3, 5.20). The paint options are an image's own properties: `drawCentered`, `brushMultiples`, and `brushMirrors` 0 to 8 (PNT-5 to PNT-7).
39. **Native apps get one system window per stack** (maintainer, 2026-12-11): the baseline native deploy is the web page in the system's web view, with each stack in its own system window and one engine behind them all; truly native toolkits come later, and scripts can be tested this way meanwhile (STA-11 to STA-19, `docs/design/native-windows.md`).
40. **Sound banks: the system's synth on macOS and Windows, RustySynth elsewhere** (maintainer, 2026-12-22): AVFoundation's audio on macOS and the system MIDI synth on Windows, with their own GS banks; the MIT RustySynth as an add-in module on Linux, the BSDs, and the web; Coolsteel's public-domain GM.sf2 (2.18 MB) as the web's default bank, and banks added, replaced, or removed at run time (SF2, SF3, DLS, or a single sound as one instrument) (`docs/design/sound-banks.md`, SBK-1 to SBK-10).

---
