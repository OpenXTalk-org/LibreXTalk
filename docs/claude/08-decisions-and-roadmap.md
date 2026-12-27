## 9. Open questions and decisions log

**Open (also tracked in the Dialect Spec)**

1. ~~Associativity of `^`; whether `not` binds as tightly as unary minus.~~ **Decided (2026-11-29), following HyperTalk's precedence table:**
   `^` binds tighter than `*` and looser than unary minus and `not` (so `-2^2` is 4), and runs left to right like every xTalk operator (`2^3^2` is 64); `not` binds as tightly as unary minus.
   **Compatibility (maintainer asked, 2026-11-29):**
   `^` is the power operator in HyperTalk, SuperTalk, LiveCode, and OpenXTalk, and this precedence is HyperTalk's published table; whether LiveCode chains `^` left to right is to check against OXT's documentation.
   LiveCode's related math functions `exp2`, `exp10`, `log2`, and `log10` (as remembered; there is no `pow()`) are built (NUM-2).
2. Number formatting for very large and very small values, and exponent notation (open).
   **`the numberFormat` is built (NUM-1, 2026-11-29):** a pattern of zeros and `#` signs, per handler (each starts at the default; `do` shares its handler's), shaping only computed numbers.
   **Decided:** our default is `0.##########` (up to ten decimals), not HyperCard's and LiveCode's `0.######`, because values are text here, as in HyperCard, and a six-decimal default makes chained arithmetic lose precision (`1/3 * 3` gives `0.999999`; LiveCode avoids this by keeping numbers as numbers).
   Revisit if values ever hold numbers directly.
3. ~~`//` as a comment form.~~ **Decided (maintainer, 2026-11-29):** `//` is a single-line comment equivalent to `--`, because historical LiveCode scripts use it (LEX-11); `--` stays the canonical form, as in HyperCard, in docs, tools, and examples. Block comments `/* */` are built (LEX-9).
4. Whether a user handler may shadow a built-in command.
5. Boolean strictness; case-sensitive comparison design.
6. Missing properties: empty (current) or error.
7. Whether argument styles may ever be mixed in one call.
8. Alias policy for dialect profiles.
9. ~~Dates and times: time zones and formats.~~ **Decided (2026-11-29):**
   LiveCode's English formats as remembered (DAT-1); the host gives the local UTC offset (`Host::utc_offset`), the current one for every date, so dates across a daylight-saving change may be an hour off (to improve); two-digit years up to 35 are 20xx (DAT-4).
   Still open: system (localized) date formats, `the centuryCutoff`, and Windows time zones in `xt`.
10. ~~Asynchronous dialogs for GUI hosts.~~ **Done (2026-11-27):** `Pending`, `Status::Waiting`, and `Interpreter::reply` (5.5). Still open: whether `shell()` and future `url` access should also answer through this instead of polling.
11. Strict-variables mode (unassigned variable is an error).
12. Background shell commands that return at once and send a message; finer shell permissions than all-or-nothing.
13. Standard library details: the exact set of native primitives, the `hostInfo` key names, manifest and documentation metadata, how "immutable" is enforced (proposal: library handlers are installed once, outside any object's script table, and `set the script` cannot reach them).
14. Whether built-ins like `length` should be reachable as the same names whether native or xTalk (assumed yes: same layer, same lookup).
15. **Strict and lenient modes:** whether there are two, where the mode lives, the default, and the list of mode-dependent behaviors (5.7).
16. **Reserved words:** which words are reserved in the core, and how the standard library adds dynamic reservations (5.8).
17. **Syntax extension:** the pattern language and scope rules for declaring grammar in xTalk (5.9).
18. **Part definitions:** the exact `part` syntax for property schemas, observers, presentation roles, and capability flags (5.10, section 11).
19. **Bytecode cache:** file format, key, and location (5.11).
20. **Stack formats:** the capability matrix and loss report design (5.12); our own text and binary formats (5.17).
21. **Dialect profiles:** how HyperTalk, OpenXION, WebTalk, SuperCard, MediaTalk, and Lingo are packaged (5.12).
22. **Resource objects:** ownership and storage of clips in stack files; whether `file` and `url` access blocks or runs in the background; their permission model (5.13).
23. **Platform and processor values:** exact value sets, how the BSDs, Wii, vWii, and non-HTML5 WebAssembly report, and whether to add `the byteOrder` (5.14).
24. **`the environment` values:** `command line`, `development`, `standalone application`, `browser`, `mobile`, plus `javavm`, `wasm`, and others; LiveCode's exact spellings to check (5.14).
25. **Wii versus Wii U:** one target or two; whether a `.dol` runs on the Wii U only in vWii mode; the exact nightly toolchain recipe and custom target definition (5.15).
26. **Data formats:** the JSON mapping rules and OXT's exact function signatures; the binary data value and its conversions; the compression library; the XML form of objects; how closely revZip and revXML can be matched (5.20).
27. **User levels:** names and number of levels, ladder or switches, the capability list, the ceiling rule, and how they meet strict/lenient mode (5.21).
28. **Player and browser parts:** property and message names, time units, `htmlText` read-back, the page-to-xTalk bridge, and per-part permissions (5.19).
29. **Colors:** telling triplets from floating point, `#RGB` and `#RRGGBBAA`, error or clamp for ratios outside 0 to 1, color spaces, what a color property reads back, and the named color lists (5.22).
30. **Browser windows:** the exact mode, decoration, and message names (check OXT's docs), how `the screenRect` changes are announced, the taskbar for minimized windows, and the default frame look (5.23).
31. **Menus:** the exact LiveCode item markup and menuModes, HyperCard's menu commands and properties to support, the order of menu messages, `menuPick`, and `doMenu`, and where the menubar is drawn in the browser (5.24).
32. **Themes:** the role list, the per-kind mapping of the eight colors to roles, the generic light and dark values, the appearance-change message, and light/dark color pairs (5.25).
33. **Callback syntax** (maintainer, 2026-12-02: "we will want some syntax for callbacks, since there's likely to be a lot more multithreading").
    Today every background operation uses LiveCode's `with message <name>` (sockets, SCK-1; file and process reads and writes, STR-6), and the message arrives through the host-events queue.
    Open: whether that stays the one form, or grows a handler reference, an `await`-like form that pauses only the handler, or a way to wait for several at once; and how timeouts and errors reach the callback (sockets use `socketError` and `socketTimeout`).
    Correction (2026-12-13): OpenXTalk's dictionary (via OXT-Beyond) has `with message` only on `read from socket`; on file and process reads it is libreXTalk's own extension (STR-6), and OXT's `open process` entry polls with `send ... in 50 millisecs`.
    STR-8 (built 2026-12-13, `xt` only): `open process <p> for ... with callback <handler>` (also `with message`) sends `<handler> pProcess, pData, pEnd` as output arrives, in chunks of any size, and a last one with `eof` in `pEnd`; no re-arming, unlike a `read ... with message`, which reads one amount once.
    To plan (maintainer, 2026-12-13): `open process` in the native app (the app keeps each process: its input, output, and end); whether text mode sends whole lines; a callback for standard error and the exit status; whether `with callback` spreads to sockets and files; and how it compares to `read ... with message` (one read, its amount chosen by the script) and to OXT's polling.
    Design principle (maintainer, 2026-12-13): one standard for callback handlers across the engine, the same form and parameter order wherever a callback is given: processes, sockets, files, and later libFFI calls and foreign objects (pointers, NSObjects, and similar).
    It must keep streaming possible and guard against "run ahead" concurrency: data handed to a callback in order, a callback not entered again while it runs (a lock or queue per source), and nothing changing under a handler while it works.
    Next (maintainer, 2026-12-13): the rest of the process and socket management syntax: `kill`, `the openProcessIDs`, `the openProcesses`, and a new list joining the two (name and PID on one line); keeping the engine's own sub-processes apart from the system's other processes; and what a callback's parameters hold, such as the sending sub-process's PID.

**Decided in the conversation (do not reopen without asking)**

- **No multi-line text literals** (maintainer, 2026-12-02): `"""` blocks were built (LEX-14, #108) and removed again.
  `set the script of ...` takes ordinary text, as in HyperCard and LiveCode.
  Stacks whose behavior matters (the page's Tour) are kept as stack files with their scripts inside, not built by a script.

- The name is libreXTalk; license MIT OR Apache-2.0.
- Rust; hand-written parser (not a parser generator); bytecode VM with its own frame stack for suspension.
- ~~No reserved words; contextual parsing with limited backtracking.~~ **Superseded:** a small to medium set of reserved words in the core (5.8). The implementation still parses contextually until the set is chosen.
- Cached bytecode is allowed, as long as it can always be recompiled from source (5.11).
- Parts are defined with `part ... end part` by the standard library at startup (5.10).
- Stacks and cards are engine prototypes; toolkits only realize them. Native widgets with drawn fallback.
- `exit to top` is the escape-all statement name.
- `of`/`in`/`from` are synonyms in chunk expressions.
- Constants cannot be assigned. `cr`, `return`, `linefeed`, `lf` are all a newline.
- A semicolon ends a statement.
- Shell access is off unless the host allows it.
- The standard library may contain native Rust modules (maintainer confirmed), sits just before the engine, is immutable but overridable, and may hold non-essential parts of the core syntax.
- `getProp`/`setProp` and `on`/`function` stay the familiar handler forms.

---

## 10. Roadmap

Do these in order. Each ends with `cargo test` green and the spec updated.

**A. Housekeeping**
1. ~~Create the git repo; licenses, `.gitignore`, `CLEANROOM.md`, `deny.toml`, and GitHub Actions.~~ **Done** (2026-11-28): `LICENSE` (MIT) and `LICENSE-APACHE`, `CLEANROOM.md`, `deny.toml`, and CI (tests on three systems, fmt, clippy, deny, wasm), test releases, and GitHub Pages.
2. ~~Compile everything, fix errors, make `cargo test` and clippy pass.~~ **Done.**
3. Export the two Claude Docs: the Part Prototype Table is exported (`Part Prototype Table/Part Prototype Table.md`, with `.docx` and `.pdf`); the Dialect Spec is not yet.
4. Rename crates to `librextalk-*`; keep the binary `xt`.

**B. Layer refactor (the big one)**
1. Split `shell`, the object model, and built-ins into separate crates or features; verify a bare-core build.
2. Add the user-library and standard-library layers to the message path.
3. Replace the parser's hard-coded built-in and `the` handling with a generic "the NAME [of X]" node resolved at run time (section 5.3).
4. Add the native module registry and the xTalk source loader (`include_str!`); mark library handlers immutable.
5. Add `hostInfo(key)` to the `Host` trait with a read-only trust rule.
6. Write an Architecture and Goals document and update the spec (message path rule HND-7, `the` resolution EXP-6 and PRP-1, a new Standard Library section).
7. Exit criteria: all existing tests pass; a library handler `function sysAppearance` works as `the sysAppearance`; a user handler overrides it; a bare-core build still runs core scripts.

**B2. Parts, modes, and syntax extension** (after B; design first)
1. Choose the reserved word set and the strict/lenient behaviors; add a `Mode` value and reserved errors at load time.
2. Design and implement the `syntax` declaration mechanism (5.9), then move commands such as `add`, `answer`, `create`, `go`, `show`, and `hide` out of the parser into the standard library where the mechanism allows.
3. Implement `part ... end part`; move the part prototypes out of `objects.rs` into standard library definitions created at startup.
4. Add the bytecode cache (5.11) with recompilation on source change.
5. Exit criteria: the standard part set exists only because the library defines it; a script that defines a handler named like a core word gets a reserved error; the cache can be deleted at any time without changing behavior.

**B3. Platform information and a `no_std` core** (alongside B)
1. Implement `the platform` and `the processor` as core forms from `cfg(target_os)` and `cfg(target_arch)`, with tests that check the value matches the host the tests run on. `the environment` follows later.
2. Make `librextalk-core` build with `#![no_std]` plus `alloc` (default `std` feature): replace `HashMap`, move `std::time`, threads, `std::process`, and `std::io` out of the core, use `libm` for floating-point functions. Verify by building for a bare-metal or WASM target in CI.
3. Define byte order in the bytecode cache and every other binary format.
4. Exit criteria: a `no_std` build of the core runs the conformance tests under a host harness; the bytecode cache round-trips on a big-endian target.

**B4. Standard kinds** (with B2): define the generic `part` kind with synonyms `widget` and `control`, the resource kinds `file`, `url`, `audioClip`, and `videoClip`, and the existing visual kinds, all through `part ... end part` in the standard library.
Resource kinds come with the permission layer.
Then the `player` and `browser` parts (5.19), headless first (properties only), with their HTML5 backend elements (`<video>`/`<audio>`, a sandboxed `<iframe>`) next.

**C. Standard library content**: system information (`systemVersion`, `sysAppearance`/`systemAppearance`, `screenRect`, `processor`, ...), moving non-essential built-ins out of the engine, documented metadata per handler.

**D. Toolkit trait and first GUI**: `WidgetFactory` per presentation role, property binding table, synchronous `measure`, headless backend plus a drawn backend (`winit` with `tiny-skia`, or `egui`), pointer and key events turned into messages (`mouseUp`, ...), async `answer`/`ask` for GUI hosts.

**E. Authoring and messaging**: a block syntax for object scripts (for example `on mouseUp in button "Greet"` or a multi-line script literal), `getProp`/`setProp`, scripted `part ... end part` definitions, timers (`send ... in n seconds`), arguments on `send`, plain `do` and `value()`. Later, when a stack needs them (maintainer, 2026-12-11): OpenXTalk's `before <message>` and `after <message>` handlers beside `on <message>`, which line up with the before-and-after notifications of Cocoa and GNUstep.

**F. Platform**: stack files (zip container plus unpacked text form; substacks are built, SUB-1 to SUB-3), extension manifest and C ABI, `libloading` and `libffi` externals, `do ... as` for JavaScript/Lua/AppleScript, the fused-executable packager, WASM and iOS static registration, legacy import (Mac file and resource readers, HyperCard stack importer with WOBA, optional 68K XCMD emulation).

**G. Interoperability and stack formats**: (PDF received) design the capability matrix and loss report; write importers and exporters for the OpenXTalk and LiveCode formats first, then HyperCard (including the legacy import work in F) and the other dialects in the priority order of 5.12; package each dialect as a profile.

**G2. Binary data, readably** (maintainer, 2026-12-02; later): typed reads such as `read from file f for 4 bytes as signed integer` and `... as float`, the `the unsigned 32-bit big-endian integer at byte 5 of tData` container, and `record ... end record` layouts (5.20).

**G3. Music** (maintainer, 2026-12-02; later): a richer player for play sentences, based on UDI's public-domain PlayPMD library: much more of the MIDI 1.0 specification, still in HyperCard's ABC note names (or MIDI pitch numbers); instruments from SoundFont 2 or DLS sound banks, or from a single sample file pitch-shifted to each note as `play` does now; and possibly a callback message from the player when a sequence finishes, pauses, or is otherwise stopped.
(The maintainer's recorded `boing` is built in as a sample voice, pitch-shifted per note, 2026-12-02.)
Chord notation in play sentences comes later, on instruments that sound at least 10 notes at once (SBK-9, maintainer, 2026-12-22).
**The notation (maintainer, 2026-12-22):** the extended play sentence is a superset of HyperTalk's ABC notation, extended with forms based on MIDI data as UDI's PlayPMD and makeSMF do (both public domain), built on the maintainer's own `org.openxtalk.library.generalmusic` (PlayPMD/makeSMF work, SoundFont and DLS instrument-name readers, MIDI functions). Neither is in the repo or read yet; they come first (task `soundbanks.md`, slice 0), and the grammar is written from them.
Where its instruments come from is decided (maintainer, 2026-12-22): the system's synth on macOS and Windows, RustySynth elsewhere (`docs/design/sound-banks.md`, SBK-1 to SBK-10).

**H. Console targets (Wii, then Wii U)**: after B3.
Confirm the toolchain recipe (nightly, `-Zbuild-std`, custom target, devkitPPC, `elf2dol`); get `Hello World` running as a `.dol` in an emulator; build the console backend (drawn widgets, controller input); add the Homebrew Channel metadata; add a CI job.
Then decide whether the Wii U needs its own native build.

**I. Small items noted for later (2026-12-11, from the session that built #291 to #301):**
- Native windows, steps 3 to 5 (`docs/design/native-windows.md`): palettes and modal dialogs; closing a window waits for the engine (today a `closeStackRequest` that doesn't pass gets a new window); the development environment's stacks; Windows and Linux.
- A player's edges, pushed in (PRT-24), once there is a `templatePlayer` the IDE can make flat (PRT-23); `shadowPattern` on scrollbars and inactive tabs.
- An `embed` command and its opposite (maintainer, 2026-12-27: "we can put 'embed' command in the planning list"), for images, audioClips, and videoClips, which are either linked or embedded (MED-6).
  Embed reads the file or web address in the object's `filename` into the stack, with the checks `import` makes, and drops the link.
  The opposite needs a path: it writes what is embedded to that file, and links to it only once the file is written, so nothing can be lost.
  To decide: the words (`embed image "Logo"`; `link image "Logo" to file "logo.png"`?), and whether players join in, whose media is never kept in the stack today.
  Until then: set the `filename` to link, and Replace in the Inspector or the Environment Viewer to embed.
- Media in the IDE (maintainer, 2026-12-24; MED-1 and MED-2 built): tell where any image, clip, or player's media comes from (embedded or a path or url, its format and size, its stack and whether that is a file or only in memory, and for an icon id the image `resolve image` picks); File > Import As Control (embed) and New Referenced Control (a path or url), with a warning above 16 MB a file offering to reference it instead (maintainer, 2026-12-24; no hard cap); a Media tab in the Environment Viewer that lists, replaces, and deletes the media and references of a stack and its substacks; raw PCM with its rate and sample size asked for; SVG for `import paint`. Images given to the page as Blob URLs, as sounds are: built 2026-12-25 (IMG-23).
- Read and write property list files (`.plist`, maintainer 2026-12-24): Apple's XML form and NeXTSTEP/OpenStep's text form (`{ key = value; list = (a, b); }`), perhaps the binary form, to and from arrays (dictionaries, sequences, binary data, dates), as JSON is (5.20); from Apple's and GNUstep's published format documentation only. Also wanted for macOS and GNUstep native work (maintainer: Cocoa and GNUstep keep settings and app descriptions in them; the native IDE app's Info.plist is written by `tools/standalone.mjs` today). Not SenseTalk's `property list`, which is only a name for a dictionary (ARR-19).
- Let a stack or a theme change the player controller's colors (PLY-13's CSS variables), as properties of the player or of a theme.
- Run the array and dictionary probes again once the maintainer installs the newer OXT-Beyond (they were run on 9.7.1).
- Check whether keypad Enter presses the default button in OXT-Beyond: on 9.7.1 it crashed the IDE once, with the Claude bridge on (`docs/oxt-dictionary-notes.md`); try with the bridge off first.

---

