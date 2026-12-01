# libreXTalk: project guide for Claude Code

libreXTalk (always written in camelCase, lowercase in crate and file names) is a clean-room, permissively licensed xTalk interpreter and runtime written in Rust. It is a headless engine with pluggable GUI toolkit backends, built to be as extensible as possible and as reducible as possible.

This file is the project's memory. It was assembled from a long design conversation, so it records decisions, their reasons, what is built, what is only planned, and how to work with the maintainer. Read all of it before changing anything. Where it says **Decided**, do not reopen the question without asking. Where it says **Provisional** or **Open**, it is fair to propose changes.

> **Status.** Almost all code was written by an AI assistant working with the maintainer. Since 2026-11-27 it is built and tested on every change: as of 2026-11-28 `cargo test --workspace` passes 250 tests natively and 244 as WebAssembly, and CI runs tests on Linux, macOS, and Windows, clippy, rustfmt, `cargo deny`, and the browser tests. In a fresh checkout, run `cargo build` and `cargo test` first and fix whatever breaks, with every fix kept small and explained.

## Recent maintainer decisions (read first)

These came after the first version of this file and change or extend it. Details are in sections 5.7 to 5.12 and the decisions log (section 9).

1. **The maintainer changed the code by hand:** a chunk expression that is out of range now raises a `Chunk expression out of range: ...` error. It used to give empty text. This is in the repo (commit `4835f21`, `chunk::read`), and the test is `out_of_range_reads_are_errors` in `crates/xt-core/src/tests.rs`. This is the strict-mode behavior (5.7).
2. **Strict and lenient modes** are being considered, not decided. Lenient is HyperCard-like and avoids errors; strict raises them. Core language names and some "protected" standard-library names can never be overridden; others can be, in lenient mode. Conflicts are reported as **reserved errors**, and the reserved set can be **dynamic** because the standard library adds names (5.7).
3. **Reserved words:** the direction is a small to medium set of reserved words in the core, in the Smalltalk tradition. This **supersedes** the earlier "no reserved words" decision. The code still has none (5.8).
4. **The standard library provides much of the basic syntax and the platform-specific features** beyond the core language, and it sits just before the engine in the message path (5.3).
5. **Parts are defined with a `part ... end part` syntax, and the standard library creates the standard part set from such definitions at startup.** Built 2026-11-29: the standard kinds' properties now come from `stdlib/parts.xt` (PRT-10); the prototype tables are gone (5.10).
6. **Cached precompiled bytecode is welcome**, as long as the engine can recompile from source on the fly whenever the source changes. The language must be extensible through this mechanism, like LiveCode Builder, but **without a second, side-car language** (5.11).
7. **Interoperability with other xTalks is a long-term goal**: LiveCode and OpenXTalk first, then HyperTalk, then OpenXION, then WebTalk (Tom Perry), SuperCard, Oracle Media Objects, Macromedia Lingo, and others. That includes **importing and exporting stack files**, with graceful downgrading and warnings about data loss (5.12).
8. **The stack file format PDF has arrived:** `The OXT stack file formats.pdf` (Seth Morrow, 2026-11-19) in the repo root. It is published with its author's agreement (he sent it to the maintainer, and it is publicly posted on the OpenXTalk forums, openxtalk.org/forums/), and is committed in `7900431` (2026-11-24). It describes the binary REVO format (versions 2700 to 8100, big-endian tagged records) and script-only stacks. It was written from GPL engine source, so it is **docs only**: implement from the PDF, never consult the source, do not reuse its C++ function names (section 4, 5.12).
9. **More standard object types:** besides button, image, field, graphic, and so on, the standard set includes **resource objects** (`file`, `url`, `audioClip`/`audioClips`, `videoClip`/`videoClips`) and a **generic `part`** kind. `widget(s)` and `control(s)` are synonyms for `part`, as in OpenXTalk, for HyperCard compatibility. All are defined with `part ... end part` (5.10, 5.13).
10. **`the platform` and `the processor` are part of the core language**, because libraries use them to choose implementations (for example, allowing AppleScript and JavaScript-for-Automation scripting only on macOS). `the environment` comes later (5.14).
11. **A Nintendo Wii / Wii U PowerPC target** (compiled to `.dol`) joins the list of platforms. It forces the core to be `no_std + alloc` capable and to define byte order in every binary format (5.15).
12. **Not supported: EPS objects** (Display PostScript is gone; PDF replaced it). **Not yet: IDE palettes** (the magnify and colors palette objects). **Later: a player control.** An OXT import that meets any of these lists it in the loss report; it never drops it silently (5.12).
13. **More `ask` and `answer` forms** are planned: `ask file`, `answer file`, `answer folder`, `answer color`, `answer effect`, `answer record`, and similar. Each is a host dialog, so each is a `Host` method with a headless default (5.16).
14. **A stack file format of our own** is being designed: a version-control-friendly text form that is valid HTML (custom `xt-` elements, scripts in `<script type="text/x-xtalk">`, binary resources as wrapped base64 data URLs, so the file renders when opened in a browser), plus a compact binary sibling. The prompt needs `open stack` and `save stack` (5.17). Extensions: `.xtstack` (binary) and `.xtstack.html` (text).
15. **A stack saved as `.xtstack.html` should run as an offline web page**, interactivity included, using a minimal build of the engine compiled to WebAssembly (5.18).
16. **The browser is a main target and a main test platform** (2026-11-27): WebAssembly/JS/HTML5 builds serve both fused standalone apps and the future IDE. The HTML5 backend may use standard DOM elements and HTML5 APIs (canvas, and so on) for rendering and underlying implementation, working around sandboxing and permission limits as needed (5.18).
17. **Core data formats besides text** (2026-11-28): JSON (with prettified and minified output), XML, zip-compressed data, base64, and the styled-text forms (`the styledText`, `the RTFText`, `the HTMLText`, GitHub-flavored Markdown). Drop-in replacements for OpenXTalk's externals **mergJSON**, **revZip**, and **revXML**, as compatible as possible, keep scripts portable between libreXTalk, OXT Beyond and LiveCode Community, WebTalk, and others. Syntax includes `JSONToArray`, `ArrayToJSON`, `the JSON of tArray`, `the minified JSON of ...`, `the prettified JSON of ...`, and `the JSON of the properties of <part>`. JSON and XML also describe objects readably; binary data in text-only files is base64, optionally zip-compressed first (5.20).
18. **User levels, as in HyperCard** (2026-11-28; **default changed 2026-11-29: with no level set, everything is allowed (level 6); the level is an optional restriction, for example for an educator in a classroom**): an engine-wide mode switch, between and beyond browse and edit, so beginners and non-programmers (pre-teen children, grandparents) can build something interactive and fun, and grow into more advanced features as they learn. Lower levels turn off features that could do damage (such as `shell()`) or that overwhelm. Accessibility for beginners is a goal for the whole project (5.21).
19. **Two more standard parts** (2026-11-28; first step built 2026-11-29, PRT-11): a **`player`** (a media playback controller, the "player control" of item 12) and a **`browser`** part that holds a web page in its own context, with a settable `url` and `htmlText`, like the Browser widget of OpenXTalk Beyond (Community engine). Both are defined with `part ... end part` like every other kind (5.19).
20. **JavaScript in the browser** (2026-11-28; `do ... as javascript` in the page built 2026-11-29, JS-1): when a stack runs in a browser, `do tJS as javascript` runs JavaScript in that page, and `do tJS as javascript in control tMyBrowser` runs it inside a browser part's own context, as in OpenXTalk Community (5.19).
21. **Colors in every LiveCode Community format, plus floating point** (2026-11-28): hexadecimal (`#FF0000`), the MetaCard color names (derived long ago from the X11 list), comma-separated triplets and RGBA, and LCB's floating-point form, four numbers from 0.0 to 1.0, where `1.0,0,0,0.5` is full red at 50% opacity. Floating point is meant to render better in higher-fidelity and HDR color spaces. Named color-swatch lists can later be added from GIMP palette files and from OS color lists (5.22).
22. **In the browser, the engine's renderer is the window manager** (2026-11-28): `the screen` is the browser window, and there is no window manager, so the HTML5 backend draws a window frame around each open stack, by default like common Linux desktop window frames, in light or dark to match the browser's preference, with stack modes and decorations as desktop apps have them (5.23).
23. **Menus: menu buttons and menubars as in LiveCode, plus HyperCard's menu syntax and messages** (2026-11-28): menu buttons, and menubars made of a group of menu buttons, matching LiveCode; and, for HyperTalk compatibility where possible, HyperCard's `create menu`, `put ... into menu ... with menuMessages ...`, `doMenu`, and the `doMenu` and menu messages (5.24).
24. **First-class light and dark themes** (2026-11-29): the card surface and every part's colors follow `the systemAppearance`. Unset colors are **inherited** along the owner chain and finally from the **theme**: the operating system's own colors where the host can read them (for example the macOS system color lists, `NSColorList`), or, where there are none (the browser without system colors, the Wii, headless), **generic light and dark defaults** built into the engine, chosen by `the systemAppearance`. Color properties on the standard parts must work first; today only graphics have them (5.25).
25. **American English spellings are the default** (2026-11-29): canonical names of properties, commands, functions, and messages use American spelling (`color`, `foreColor`, `colorNames`, `answer color`). British spellings (`colour`, `backgroundColour`) are accepted as synonyms where they are common, and are always stored, saved, listed, and reported under the American name.
26. **A syntax dictionary in the repository** (2026-11-29): `docs/dictionary/`, one Markdown file per entry (`<name>.<type>.md`), each with a header giving its type, the layer that implements it, its status, synonyms, rule IDs, and compatibility, then syntax, description, and examples. The examples are tests, and a coverage test fails when the engine knows a name the dictionary doesn't (DIC-1 to DIC-3). `tools/dictionary.mjs` builds the searchable page published beside the test build. It is the start of the formal syntax dictionary; entries are written fresh, never copied from LiveCode's or OXT's dictionaries.

---

## 1. Goals and non-goals

**Goals**

1. A fast, readable, hand-written xTalk interpreter in Rust that runs scripts headless.
2. **Reducible:** the core must build and run without the object model, the shell module, the standard library, or any GUI. Every layer can be left out or replaced.
3. **Extensible:** new language features, commands, functions, properties, parts, and whole toolkits arrive through plug-in layers, not by editing the core. The standard library is itself written largely in xTalk.
4. **Separation of concerns:** the object model, the presentation layer, the host (operating system) interface, and the language engine are separate things with narrow interfaces.
5. Build standalone apps for many platforms by fusing a prebuilt runtime with a payload (stack, assets, extensions).
6. Familiar to users of HyperCard, MetaCard, LiveCode, OpenXTalk, and OpenXION: the syntax people already know (`getProp`, `setProp`, `on`, `function`, chunk expressions, `the` forms).
7. Extensible in xTalk itself: libraries and extensions can add handlers, syntax, and parts, and can be compiled to cached bytecode, with no secondary language (5.9, 5.11).
8. Interoperable with other xTalk environments, past and present, including importing and exporting their stack files (5.12).
9. A small core: a small to medium set of reserved words, with the rest of the everyday syntax provided by the standard library (5.8).

**Non-goals**

- Not a HyperCard clone and not a LiveCode clone. Stacks and cards exist as engine prototypes, but nothing in the engine assumes a particular UI.
- Not a native-code compiler or JIT (so far). Caching precompiled **bytecode** is welcome (5.11), provided the source script stays the truth and the engine can recompile it on the fly whenever it changes. The interpreter still ships inside every app.
- Not a copy of any existing engine's source (see the clean-room rules in section 4).

---

## 2. Hard requirements (the maintainer's)

| # | Requirement | Status |
|---|---|---|
| R1 | Very liberal license: MIT OR Apache-2.0 for our code (0BSD would be acceptable). Every dependency must be permissive. Enforce with `cargo-deny`. | Decided |
| R2 | Engine and UI separated. Stacks, cards, backgrounds, groups, buttons, fields and so on are real engine prototypes. A toolkit backend only realizes them on screen (a native `NSButton` on macOS, GTK or Qt elsewhere, or a drawn widget) and reports events. | Decided |
| R3 | Foreign code: load dynamic libraries (`dlopen`/`libloading`) with declarative externals through `libffi`, plus a stable C ABI for extensions. | Planned |
| R4 | Scripted parts: an xTalk-only way to define new objects, controls, and parts with methods, getters, setters, and messages (`part ... end part`, with `getProp`/`setProp`). | Step 1 built (PRT-1 to PRT-6) |
| R5 | Substacks (resource-fork-like containers for graphics, sounds, dialogs) and an extension package format. | Planned |
| R6 | `do <script> as <language>` for foreign languages (JavaScript, Lua, AppleScript, shells). Shells are done; JavaScript in the page is done (JS-1). JavaScript runs in the hosting page in the browser, and `do ... as javascript in control <browser part>` runs it inside a browser part (5.19). | Partly done |
| R7 | A fused-executable packager for many targets. | Web standalones (STA-1, STA-2) and native web-view apps (STA-3) built; native UI kits later |
| R8 | Legacy import: HyperCard stacks, resources, WOBA bitmaps, and optionally 68K XCMD/XFCN through emulation. | Planned, later |
| R9 | **xTalk Standard Library layer** (section 5.3): immutable but overridable, sitting in the message path just before the engine; may contain native Rust modules next to xTalk source modules. | Decided, not yet built |
| R10 | Reducibility and separation of concerns as first-class design constraints (section 5.2). | Decided |
| R11 | Strict and lenient interpreter modes, with protected names and reserved errors (5.7). | Open, under design |
| R12 | A small to medium set of reserved words in the core (Smalltalk tradition) (5.8). | Direction decided, word list open |
| R13 | Syntax extension written in xTalk itself, with no side-car language (5.9). | Open, central design question |
| R14 | The standard part set is created by the standard library from `part ... end part` definitions at startup (5.10). | Built: properties (PRT-10) and kind words (PRT-12) come from `stdlib/parts.xt` |
| R15 | Cached precompiled bytecode, always recompilable from source; libraries and extensions extensible through it (5.11). | Decided direction |
| R16 | Import and export of other xTalk stack formats, with graceful downgrading and loss reports (5.12). | Long-term goal; format PDF received |
| R17 | Standard object kinds include a generic `part` (synonyms `widget`, `control`) and resource objects `file`, `url`, `audioClip`, `videoClip` (5.13). | Decided direction |
| R18 | `the platform` and `the processor` in the core language; `the environment` later (5.14). | Decided |
| R19 | A Wii / Wii U PowerPC target producing `.dol` (5.15). | Roadmap target |
| R20 | The core builds with `no_std` plus `alloc` (feature `std` on by default) and defines byte order in every binary format (5.15). | Decided direction |

---

## 3. Working with the maintainer

- The maintainer is **new to Rust**, runs **macOS**, and wants readable code with comments that explain the why. Explain Rust ideas briefly when you introduce them.
- Work in **small, testable steps**. Each step ends with `cargo test` passing. When a step changes behavior, also update the written spec (section 7 points to the spec documents) and add whole-script tests in `crates/xt-core/src/tests.rs`.
- The maintainer likes: a clear plan, explicit decisions with reasons, numbered rule IDs in the spec, tests for every rule, and short summaries of what changed and what is risky.
- Prefer **one clear recommendation plus its trade-offs**. Do not bury decisions. Ask at most one or two questions at a time.
- When the code does not compile, the maintainer pastes errors. Fix the root cause. Do not paper over errors with `unwrap` or `#[allow]`.
- Do not over-engineer. Keep the dialect small and add commands when a test and a spec rule exist for them.
- Never read, copy, or paraphrase source code from GPL engines (see section 4).

---

## 4. Clean-room and licensing policy

**Rules (Decided)**

1. Work from published documentation, books, and observed behavior of running software. Record the test, product, version, and date for any observed behavior you rely on.
2. **Never read LiveCode's engine source (GPL) or any other GPL engine source** for this project. Reading its public *documentation* is fine; copying its text is not.
3. Apple's HyperCard runtime resources (icons, sounds, cursors, patterns) are not ours. Make original or permissively licensed defaults.
4. Do not bundle ffmpeg (LGPL/GPL). Shelling out to a user-installed tool as a separate process is acceptable.
5. Keep `CLEANROOM.md` (created 2026-11-28) with a **donor register**: source, license, commit or version read, date, use category, what was taken. Use categories: *port* (copy code with notices), *read for design*, *docs only*.
6. Names: do not use trademarked names ("HyperCard", "LiveCode") in the product. The name is libreXTalk.
7. Dependencies: allow only permissive licenses. Initial `cargo-deny` allowlist: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Unicode-3.0, Zlib, 0BSD, CC0-1.0. The line editor `rustyline` is MIT, but on Windows it pulls in `clipboard-win` (Boost, `BSL-1.0`), so add `BSL-1.0` to the allowlist when running `cargo deny`. Keep third-party dependencies out of `xt-core`; today it has none.

**Source register:** kept in `CLEANROOM.md` at the repository root (rules plus every source used, with its license and use). Add a row there for every new source.

---

## 5. Architecture

### 5.1 Layers (Decided)

| Layer | What it holds | Can it be dropped? |
|---|---|---|
| **Engine** | lexer, parser, bytecode compiler, VM with its own frame stack, values, chunk expressions, native primitives. No I/O. | No |
| **Object model** | stacks, backgrounds, cards, groups, controls; properties; scripts; message path | Yes (headless scripting without objects) |
| **Host interface** | the single door to the outside world: messages, dialogs, sleep, shell permission, and (planned) system information | Swappable per application |
| **xTalk Standard Library** | handlers in xTalk source and native Rust modules, seen as one layer | Yes, or replace it |
| **Extensions** | native (C ABI), WASM, or xTalk packages | Yes |
| **Toolkit backends** | realize parts on screen, produce events | Yes (headless is a backend) |
| **Importers and packager** | HyperCard stack import, 68K XCMD emulation, fused-executable builder | Yes |

### 5.2 Reducibility principles (Decided)

- Something is **native only when it must be**: it needs the OS, it needs speed, or it is a primitive the library is built from. Everything else is xTalk.
- Each layer is a Cargo feature or crate. A "bare core" build must compile with no objects, no shell, no standard library, and no GUI.
- Layers talk through narrow traits and data, never through each other's internals.
- Anything that touches the outside world goes through the `Host` trait. The engine must stay testable with a recording host.

### 5.3 The xTalk Standard Library layer (Decided; first step built 2026-11-28)

The maintainer's description, in summary:

- Some common but non-core syntax (`the systemVersion`, `the systemAppearance`, `the screenRect`, `the processor`) belongs in an **xTalk Standard Library**, not in the core.
- It sits in the **message path just before the engine**.
- It works in the spirit of Dan Gelder's HyperCard Simulator "SimScript": the language is extended with **xTalk handlers**. (We could not find documentation for SimScript. Work from this description and ask the maintainer to link or paste details.)
- A handler in this library is **callable as if it were part of the core language**. A `function sysAppearance` can be used as `the sysAppearance`, as in `if the sysAppearance is "blue gray" then ...`, so it reads like English.
- The library is **immutable but overridable**: scripts cannot edit it at run time, but any handler defined earlier in the message path (an object, a stack, a user library) overrides it by name.
- It may hold **non-essential parts of the core syntax** (things that need not be native).
- It may contain **native Rust modules next to xTalk source modules**, behind the same layer. Scripts cannot tell the difference. Speed-critical things such as `length` stay native.
- It provides **much of the basic syntax and the platform-specific features** beyond the core language, and it **creates the standard part set from `part ... end part` definitions at startup** (5.10).
- It can declare **protected** names that scripts may not override (5.7). The set of reserved names therefore depends on which library modules are loaded.

**Message path (target order)**

```
object -> groups -> card -> background -> stack
   -> user libraries (loose handlers; later "start using")
   -> xTalk Standard Library
   -> engine (native primitives)
```

Today's code puts loose `on` handlers at the engine level and keeps built-ins in the engine. Moving to the target order is the next big refactor (section 10).

**Built (2026-11-28), step 1 (LIB-1 to LIB-5):**

- **LIB-1** The library is xTalk source in `crates/xt-core/src/stdlib/*.xt`, compiled into the engine with `include_str!` (`stdlib.rs`, `MODULES`). `Interpreter::new()` loads it; `Interpreter::bare()` leaves it out and still runs the core language. `Interpreter::library_handlers()` lists its handlers; `:library` at the `xt` prompt prints them.
- **LIB-2** Message path: object, groups, card, background, stack, then the handlers a script loaded, then the library, then the native built-ins. A script's or object's handler of the same name wins. The library has its own table, which `load` and `set the script` never touch, so it is immutable. Library handlers run with no `me`, and their errors carry no line number (the lines belong to the library).
- **LIB-3** `the NAME` with nothing after it calls a function handler `NAME` (message path, then library), so `function sysAppearance` reads as `the sysAppearance`. Before, it was a syntax error. `the NAME of X` is unchanged (built-in function or object property).
- **LIB-4** `hostInfo(key)` is callable only from a library handler; anywhere else it is an error. It asks `Host::host_info(key)` (default: unknown, so empty). Keys so far: `appearance` (`light`/`dark`) and `systemVersion`. The `xt` host asks macOS (`defaults read -g AppleInterfaceStyle`, `sw_vers -productVersion`) or `uname -r`; the web host is told by the page (`xt_host_info`, `XtEngine.setHostInfo`), which reports the browser's light or dark setting and its changes.
- **LIB-5** First modules: `system.xt` (`systemAppearance`, its synonym `sysAppearance`, `systemVersion`) and `menus.xt`, a default `on doMenu` that carries out HyperCard's Go-menu items (`Next`, `Prev`/`Previous`, `First`, `Last`, each also with `Card`, and `New Card`) and passes everything else (MNU-14).
- **Built (2026-11-28): getProp and setProp handlers (PRP-5 to PRP-7)**, as remembered from LiveCode's documentation (check against OXT's). `getProp name` and `setProp name newValue` are handler forms next to `on` and `function`, filed under their own keys (`getprop name`), so a `function size` and a `getProp size` can share a name. **PRP-5:** reading a *custom* property (`the score of button 1`) sends `getProp score` along the object's message path; the handler's `return` value is the property, and if it passes the message (or no handler takes it) the stored value is read. **PRP-6:** `set the score of button 1 to v` sends `setProp score v`; the value is stored only if the handler passes the message or no handler takes it, so a handler can check, change, or refuse a value. Built-in and computed properties (`name`, `rect`, `mode`, the kind's prototype properties) never go to handlers. While a property's own handler runs for an object, reading or setting that property of that object goes straight to the stored value, so the handler can use it without calling itself. `me` is the object holding the handler, and `the target` is the object whose property it is. **PRP-7:** with no object, `set the NAME to v` sends `setProp NAME v` from the current object (or card) along the path to loaded handlers and the standard library, and `the NAME`, when no function `NAME` exists, asks a `getProp NAME` handler; this is how the library can offer settable global properties. Setting an unknown global property with no handler is still an error. Not yet: the array-key form (`getProp p[k]` / `the p[k] of x`), `lockMessages`, and custom property sets.
- **Native standard-library functions (built 2026-11-29, LIB-6):** `Interpreter::register_native(name, fn)` adds a Rust function to the library layer: found after the message path, loaded handlers, and the library's xTalk handlers, before the built-ins, so a script's own handler still wins; it takes whole values and works as a function or as a command (setting `the result`); `native_functions()` lists them, and `:library` prints them. A module is a crate with a `register(&mut Interpreter)`; `xt` and the web engine call the ones they include, and a bare engine has none (reducibility). First module: `xt-compress`.
- Not yet: protected names and reserved errors (5.7); native Rust modules registered beside xTalk ones; moving built-ins and the `the` special forms into the library; a separate `librextalk-stdlib` crate; documentation metadata per handler; default items needing the host (Cut, Copy, Paste, Undo, Quit).

**`the NAME` resolution (target design).** The parser should produce a generic "the NAME [of X]" node and the VM resolves it at run time, so the parser needs no hard-coded list of names. Resolution order:

1. Core special forms: `the result`, `the itemDelimiter`, `the platform`, `the processor` (and later `the environment`), `the number of <chunk or object kind>`, chunk expressions.
2. An object property, when `of` names an object.
3. The message path, then the standard library: a `function NAME` or `getProp NAME` handler. `set the NAME to v` calls `setProp NAME`.
4. Native engine primitives.
5. A clear error.

A user handler defined lower in the path wins automatically. A build without the library still parses everything.

**Trust.** Library handlers run with extra trust. They may call a read-only host primitive (planned: `hostInfo(key)`, answered by the `Host` trait) that ordinary scripts cannot call. This keeps system information out of the shell permission gate. When no native answer exists, a library handler may fall back to `shell()` if the host allows it.

**Synonyms.** Names such as `systemAppearance` and `sysAppearance` are synonyms (an alias entry or a one-line handler). See the synonym rules in the Dialect Spec.

### 5.4 Current code layout (as built)

```
Cargo.toml                workspace
crates/xt-core/           the engine library, no third-party dependencies
  src/lib.rs              module list and re-exports
  src/lexer.rs            text -> tokens (Newline tokens, ';' acts as newline, '¬' continuation)
  src/ast.rs              syntax tree, including object specs and targets
  src/parser.rs           hand-written recursive descent parser, contextual words, backtracking
  src/compile.rs          syntax tree -> bytecode (Op), handlers, loop and try bookkeeping
  src/interp.rs           the VM, Host trait, values, constants, objects commands, dispatch
  src/chunk.rs            character/word/item/line spans, read, put, delete
  src/builtins.rs         built-in functions (math, text, time, params)
  src/shell.rs            shell() and background shell jobs
  src/objects.rs          World arena, ObjId, kinds, prototypes, properties, rects
  src/error.rs            XtError { message, line, col, incomplete }
  src/tests.rs            whole-script tests using a recording Capture host
crates/xt-stackfile/      stack file formats: PartNode tree <-> .xtstack.html (binary .xtstack planned)
crates/xt-compress/       compress and decompress (gzip), a native standard-library module (depends on miniz_oxide)
crates/xt-wasm/           the engine as a WebAssembly module (JSON interface, no imports) + js/xt.mjs glue and js/test.mjs
tools/wasi-run.mjs        runs wasm32-wasip1 test programs in Node.js (the runner in .cargo/config.toml)
tools/serve.mjs           a local web server (127.0.0.1 only) for trying the browser host page
tools/bundle.mjs          builds target/web/librextalk.html: the page, its JS, and the engine in ONE file that runs from disk
web/                      the browser host page: index.html, ui.mjs (dialogs), host.mjs, library.mjs, test.mjs
crates/xt-cli/            the `xt` program (rustyline REPL, `xt run file.xt`)
examples/                 hello, countdown, fizzbuzz, chunks, functions, sysinfo, objects (.xt)
```

**Planned crate layout (not yet done; rename to the `librextalk-*` family)**

```
librextalk-core      engine: lexer, parser, compiler, VM, values, chunks, error, Host trait
librextalk-objects   object model (feature)
librextalk-shell     shell access (feature, native only)
librextalk-stdlib    standard library: xTalk sources (include_str!) + native modules + loader
librextalk-cli       binary `xt`
librextalk-backend-* toolkit backends (headless, drawn, native)
librextalk-ext       extension manifest, loader, C ABI
librextalk-pack      fused-executable packager
librextalk-macfiles / -hcimport / -xcmd68k   legacy import (later)
```

Assumed naming (maintainer has not objected): crates `librextalk-*`, binary `xt`, script extension `.xt`.

### 5.5 How the VM works (as built)

- Scripts compile to flat **bytecode** per handler. Expressions use a value stack. Control flow is jumps. Loop counters use hidden variables whose names start with `#`, which the lexer can never produce.
- The VM keeps its **own stack of frames** (handler, program counter, locals, value stack, try entries, `me`, `target`, pending shell job). It does not use the Rust call stack, so a script can pause anywhere, even inside a function called from an expression, and resume later. Runaway recursion is a script error at depth 1000, not a crash.
- `Interpreter::run` returns `Status::Finished`, `Status::Sleeping(duration)`, or `Status::Waiting`. The host decides how to wait. `run_to_end` loops and calls `Host::sleep`. A GUI host should schedule a timer instead of blocking.
- **Host calls can finish later (HST-1 to HST-3).** `answer`, `ask`, the dialog forms, `save stack`, and `open stack` call host methods that return `Pending<T>`: `Ready(value)` now, or `Later`. On `Later` the op stays current and `run` returns `Status::Waiting`; the host calls `Interpreter::reply(HostReply::...)` (`Button`, `Text`, `Saved`, `Opened`) when it has the answer, then `run` again. Running again without a reply keeps waiting without asking twice; a wrong or second reply is refused; an `Err` given as a reply is a runtime error that `try` can catch. Works anywhere, including inside a function called from an expression. `run_to_end` cannot wait, so it reports an error if a host answers `Later`. This is what browser hosts need (5.18).
- `try`/`catch` unwinds across frames: the nearest open `try` anywhere on the frame stack catches a runtime error. `exit repeat` and `next repeat` close the try blocks opened inside their loop.
- Variables of loose statements persist between loads in `main_locals`, so the prompt remembers them. A runtime error keeps them.
- Errors carry line and column for syntax errors. Runtime errors carry a line only for handlers loaded from the source being run; handlers from object scripts carry none (their line numbers belong to the script text).
- `XtError.incomplete` is true when input ended inside a block, so the prompt can ask for more lines.
- Message dispatch: a command or function call starts at `me` (the object whose script is running) or, from loose statements, at the current card. It walks the path, then engine-level handlers, then built-in functions (including `shell`). `send` and the `go` lifecycle messages use the same finder. `pass` ends the handler and continues after the object that held it.

### 5.6 The Host trait (as built)

```rust
pub trait Host {
    fn message(&mut self, text: &str);                              // required: put with no target
    fn now(&mut self) -> Duration { /* the system clock; zero where there is none */ }
    fn environment(&self) -> String { "command line".to_string() }  // the environment
    fn sleep(&mut self, d: Duration) { thread::sleep(d) }           // default sleeps
    fn answer(&mut self, prompt: &str, buttons: &[String]) -> Pending<usize> { Pending::Ready(0) }
    fn ask(&mut self, prompt: &str, default: &str) -> Pending<Option<String>> { Pending::Ready(Some(default.to_string())) }
    fn choose(&mut self, request: &DialogRequest) -> Pending<Option<String>> { /* the default, or cancel */ }
    fn save_stack(&mut self, path: &str, stack: &PartNode) -> Pending<Result<(), XtError>> { /* can't */ }
    fn open_stack(&mut self, path: &str) -> Pending<Result<PartNode, XtError>> { /* can't */ }
    fn allow_shell(&mut self, shell: &str, script: &str) -> bool { false }  // deny by default
}
```

Planned additions: `hostInfo(key)` for system information, screen and display queries, clipboard, file dialogs, and the toolkit events interface.

**Sockets and host events (built 2026-11-29, SCK-1, SCK-2).** `open socket [to] "host:port" [with message m]`, `write <data> to socket s [with message m]`, `read from socket s [until <text> | for <n> [chars|bytes]] [with message m]`, `close socket s` (a port number stops listening), `accept connections on port p with message m`, `the openSockets`, and `the socketTimeoutInterval` (default 10000 ms), with the messages `socketClosed`, `socketError`, and `socketTimeout`; forms and names as remembered from LiveCode's documentation (check against OXT's). Each command is a word only in its own form (`read from socket`, `write ... to socket`, `accept connections`), so handlers with those names still work. All go through one host call, `Host::socket(SocketCall)` (a `SocketRequest`, the owner object's reference, and the callback message), behind the Network capability (level 6); the default has no sockets. Socket data is binary data, as in LiveCode; text is sent one byte a character when it fits, else UTF-8. A read without a message waits (the script's `it`; a timeout is an error `try` catches, plus `socketTimeout`). **Host events (SCK-2), new:** `Host::poll_events()` hands the engine `HostEvent`s (object, message, arguments) that happened on their own: data for a `read ... with message`, a new connection, a closed socket. The run loop files them with the messages sent `in` some time, due at once, so they run only when nothing else does; `Host::expects_events()` keeps a run idle instead of finished while a read or accept waits, so `xt run server.xt` keeps serving. `xt` has real TCP (`crates/xt-cli/src/sockets.rs`, `std::net` and a reader thread per connection, no dependency); the web page has none (browsers offer no TCP; WebSockets would be a different command). Not yet: datagram (UDP) sockets (an error), `secure` (TLS) sockets, `hostAddress`/`peerAddress`, `hostNameToAddress`, `return ... for value`. Example: `examples/sockets.xt`, a server and a client in one script.

### 5.7 Strict and lenient modes (Open, design in progress)

**Paused (maintainer, 2026-11-29): keep today's behavior until the maintainer has discussed it with the community.** A design draft is in pull request #71 (`docs/design/strict-lenient.md`, not merged).

The maintainer has not decided whether there are two modes. The thinking so far:

- **Lenient** works the way HyperCard did and avoids errors wherever it can: an unassigned variable evaluates to its own name, a missing property is empty, an out-of-range chunk is empty, and so on. Stack authors may **override some built-in syntax** with their own handlers.
- **Strict** raises errors for those cases. The maintainer's manual change that makes an out-of-range chunk raise `Chunk expression out of range` is the strict behavior.
- In **both** modes, a script may never override the **core language**, nor the standard-library names that the library marks as **protected** (special cases). A conflict is reported as a **reserved error**, and it should be reported when the script is loaded or compiled (when it defines a handler, variable, part, or property with a reserved name), not when it runs.
- Three tiers of names: **core** (fixed), **protected standard-library** names (declared by library modules, so "dynamically reserved"), and **ordinary standard-library** names (overridable, at least in lenient mode).

Open points: where the mode lives (engine flag, stack property, script pragma, per extension), the default, whether imported legacy stacks run lenient, and the full list of mode-dependent behaviors. Candidates: unassigned variable, out-of-range chunk, missing property, boolean strictness, arithmetic on non-numbers, deleting a nonexistent chunk, shadowing a library name.

Suggested implementation: one `Mode` value read by the VM and the loader, with every mode-dependent behavior behind it, so the question stays cheap to change.

**Lenient reading of slips (built 2026-11-29, TOL-1 to TOL-10).** Real stacks hold slips that their scripts' authors got away with, so the parser reads them when `Parser::lenient` is on. It is always on for now; it is the one switch a strict mode would turn off, and nothing else changes with it:
- **TOL-1:** doubled `the the` and `of of`.
- **TOL-2:** `the short name the owner of me` and `the short id image "x"`, with the `of` left out.
- **TOL-3:** `put x to y` for `into`.
- **TOL-4:** `the field "Name"`, a `the` before an object named by text, a number, or `id`.
- **TOL-5:** `answer info` for `information`.
- **TOL-6:** `the intersect(a, b)`, a `the` before a function call.
- **TOL-7:** `there is a tObj`, a variable holding a reference.
- **TOL-8:** `dropShadow[color] of btn 1`, a keyed property without `the`.
- **TOL-9:** `unlock screen with push right`, with no `visual effect`. An effect given as quoted text or worked out at run time that libreXTalk doesn't know (QuickTime's `"reveal right"`, `the visualEffect of me`) plays as `plain`; an unknown bare word stays an error (VFX-1).
- **TOL-10:** `go to card "cd" & tName`, the name joined on without parentheses.

Plain gaps fixed at the same time, in every mode:
- **LEX-10:** a `\` continuation followed by a comment.
- **OBJ-24:** `show button 1 at 10,20`.
- **CTL-17:** `repeat for each item i in a, b, c`.
- **CHK-14:** `codepoint` chunks, the same as `char`.
- **VFX-5:** `open iris`, the direction first.

Import survey: 398 failing scripts to 333.

### 5.8 Reserved words (direction changed)

The earlier decision was "no reserved words, contextual parsing". The new direction, in the Smalltalk tradition, is a **small to medium set of reserved words in the core**. The code still has none: it decides from context with backtracking (`word` and `line` are still ordinary variables). Plan: reserve a small structural set in strict mode, keep contextual reading of non-core words in lenient mode, and let the standard library add dynamically reserved names. A reserved-name conflict is an error at load time.

A **proposal only** (for discussion) for the core set: structure `on`, `function`, `getProp`, `setProp`, `end`, `part`; flow `if`, `then`, `else`, `repeat`, `exit`, `next`, `pass`, `return`; data `put`, `get`, `set`, `global`, `local`; errors `try`, `catch`, `throw`; special words `me`, `the`, `it`; word operators `and`, `or`, `not`, `is`, `contains`, `div`, `mod`. Commands such as `add`, `delete`, `answer`, `ask`, `create`, `go`, `show`, `hide`, and `wait` would become standard-library features if syntax extension (5.9) can express them.

### 5.9 Syntax extension (Open, the central design question)

If most commands, functions, and properties come from the standard library, authors need a way to declare **grammar** (for example `add 5 to x`, or `answer "Sure?" with "Yes" or "No"`) in xTalk itself, with no side-car language. LiveCode Builder's `syntax` definitions are the model to learn from.

Sketch for discussion, not decided:

```
syntax command "add" <value: expression> "to" <target: container>
  calls addTo(value, target)
end syntax
```

A declaration maps a pattern of literal words and typed slots to a handler call. It is compiled into the parser's tables when the library loads. It is scoped to the layer that declares it. A dialect profile (5.12) is a bundle of such declarations, aliases, and library modules.

**Motivating example: `speak` (`XTStdLibrary_mac.xt`).** The maintainer wrote this handler to show that "natural language" syntax can already be added with plain xTalk and a shell call, with no engine change. It is a demonstration, not a finished library module. Today it relies on space-style calls: in `speak "Hello" with "Alex" to file "~/hi.aiff"` the words `with`, `to`, and `file` arrive as ordinary parameters, and the handler checks them by position (`if pWith is "with" ...`), then runs macOS `say` through `do ... as bash`. That shows what a declaration must improve on:

- Keywords use up parameter slots, so each optional phrase shifts the parameters after it.
- A misspelled keyword (`speak it wth "Alex"`) is not an error; it silently takes another branch.
- Arguments must be single tokens or parenthesized (`speak (line 2 of x)`).
- Nothing marks a slot's type (text, container, file path) or the platform the command needs (`the platform` is `macOS`).

The declared form would let the parser match the keywords and hand the handler only the values:

```
syntax command "speak" <text: expression> ["with" <voice: expression>] ["to" "file" <path: expression>]
  calls speak(text, voice, path)
end syntax
```

Questions: the pattern language; optional phrases (as in `speak`); precedence and ambiguity rules; error messages that name the pattern; by-reference targets such as containers and chunks; whether ordinary scripts or only libraries may declare syntax; interaction with reserved words and protected names.

### 5.10 Parts from `part ... end part` definitions (Decided)

**Design draft for review (2026-11-29):** `docs/design/scripted-parts.md` (syntax, where definitions live, the message path through a definition, typed properties, `contains` composition, presentation roles, moving the standard kinds into `stdlib/parts.xt` in three steps, stack files, and six questions for the maintainer). **Decided (maintainer, 2026-11-29):** the syntax is declarations (`property <name> default <value> [type <type>]` lines and a `contains ... end contains` block); the message path is the instance's own script, then its part definition, then the definitions it extends, then its owners (as LiveCode's behaviors); and definitions can also live in their own files, for sharing: proposed as `.xtpart` files of plain xTalk, loaded with `start using file ...` through the user-level permission check, and copied into each stack that uses them so it stays whole.

**Built (2026-11-29), step 1 (PRT-1 to PRT-6):** `part <Name> [plural <P>] [extends <kind>] ... end part` at the top of any script (loose source or an object's script), with `property <name> [default <v>] [type <t>]` lines, a `contains ... end contains` block (`<kind> ["name"] [at x,y] [size w,h] [with prop v, ...]`), and handlers (PRT-1). The registry is `World::parts` (`PartDef`, by lowercase name); a definition in an object's script replaces that script's earlier ones, and one in loaded source is seen everywhere (scoping to a stack is not built). It extends a control kind (`part` by default) or another definition; a name may not be a built-in kind's. Plurals are automatic (`s`, `es`, `ies`) unless given (Provisional, design question 4). An instance is an object of the base kind with `Object::part` set (PRT-2): `create Counter "c1"`, `Counter "c1"`, `Counter 1`, `first Counter`, `the number of Counters` (instances of kinds that extend it count too), `the name` gives `Counter "c1"`; the parser knows registered kinds and those the same script defines, and where an object must come (after `of`, `to`, in `create`) an unknown word with a name, number, or `id` after it is a kind found at run time, so a script can use the kinds of a stack it opens. Declared properties are custom properties with defaults and types (`text`, `number`, `integer`, `boolean`, `color`, `rect`, `point`, `array`, `data`), checked when set, listed in `the properties of`, and may not reuse a base kind's built-in property (PRT-3). `contains` parts are created with each instance, placed from its top left; only parts that extend `group` contain (PRT-4). Message path (PRT-5): at each object, its own script, then its definition, then the definitions that one extends, then the next owner; `me` is the instance; `pass` goes on from the stop after the running handler (`find_handler_from`, `stop_after`). Stack files (PRT-6): the base kind's element with `xt-part="Counter"` (a third answer to design question 6: a reader without the definition keeps an ordinary group); existing instances keep their children when a definition changes (question 5, as proposed). **Built (2026-11-29), part files (PRT-7, PRT-8):** `start using file <path>` reads a `.xtpart` file through the host (`read_url`, so it may answer later, with the URL-3 permission), which must hold only `part ... end part` blocks; its kinds are seen by every stack (`PartDef::file`), loading it again replaces them, and a kind may not clash with another file's or an object script's. `stop using file` removes them by file name; instances keep their kind mark (PRT-7). Saving a stack copies the part files its instances use into it (`PartNode::part_files`, `<xt-partfile name="...">` holding the script, sorted); opening loads the copies before the stack's scripts are read, unless the file is loaded already, which wins, with a note in `the result` when the copy differs (PRT-8). **Built (2026-11-29), step 2 (PRT-9):** the built-in kinds' properties are data: `World::kinds` (`KindRegistry`) holds each kind's `PropDecl`s (name, default, type, the same declarations a part definition makes), filled at startup from the old tables, which are now only its source; creating objects, saving defaults, "is this built in", and the true/false check (type `boolean`) all read it. Behavior unchanged. **Built (2026-11-29), step 3 (PRT-10):** the standard library's `stdlib/parts.xt` defines all twelve built-in kinds (`part button` ... `end part`, with `property` lines giving each property's default and, for true/false ones, `type boolean`); `stdlib::kinds()` reads them into the registry, which `Interpreter::new` gives the world before the first stack is made. The prototype tables in `objects.rs` are gone; only the generic machinery is left there (the common, rect, color, and computed properties stay engine-level). Only the library may define a built-in kind (a script gets the "built-in kind" error), and for now such a definition holds only properties. `Interpreter::bare()` has an empty registry: kinds exist with no properties of their own (5.10). **Kind words as data (built 2026-11-29, PRT-12):** each definition's first line gives the kind's words, `part card plural cards, cds synonyms cd`; `kind_of_word` reads them once from those lines (`stdlib::PARTS`, without the parser, which itself asks which words are kinds), and a test checks they match the old fixed list. The `ObjKind` enum stays as the generic machinery. Script-defined kinds can't have synonyms yet. Not yet: versions in part files, per-stack scope, roles, handlers and roles in the built-in kinds' definitions, kind names as data, `put Counter 1` and `the number of Counters` for kinds unknown when the script is read.

The standard part set (stack, background, card, group, button, field, scrollbar, image, graphic) is **not hard-coded**. The standard library defines each part with the `part ... end part` syntax, and the engine creates the set at startup. The core provides only generic object machinery: the arena, properties, children, scripts, the message path, and presentation-role declarations.

Consequences: `ObjKind` and the prototype tables in `objects.rs` become data loaded from part definitions (kind names registered at startup, resolved by the parser through a registry, like `the NAME`); a part definition declares its property schema (type, default, read-only, observers), allowed parents and children, system messages, and presentation role; user-defined parts use the same syntax (section 11 sketch); a bare-core build has no parts at all.

### 5.11 Bytecode cache and the extension model (Decided direction)

- The **source script is the truth.** Compiled bytecode may be cached (beside the source, inside a stack file, or inside a package), keyed by source hash, bytecode version, and the enabled syntax extensions. The engine **recompiles on the fly** whenever the source changes, the cache is missing or stale, or the engine version differs. The cache is never required for correctness.
- Use a versioned, hand-written binary format, or a small permissive library if one is clearly better. Do not add heavy dependencies to the core.
- **Extensibility goal:** libraries and extensions are written in xTalk itself, compile to cached bytecode modules, and can declare handlers, syntax, and parts. Trusted modules may call native primitives. This is "like LiveCode Builder, but without a secondary language."
- Open: whether speed-critical modules need a typed or low-level subset of xTalk (still one language, marked by pragmas or types) or whether native Rust modules cover that need.

### 5.12 Interoperability and stack formats (long-term goal)

- **Dialects, in priority order:** LiveCode and OpenXTalk; HyperCard's HyperTalk; OpenXION; then Tom Perry's WebTalk, SuperCard, Oracle Media Objects (MediaTalk), Macromedia Lingo, and others. Mechanism: **dialect profiles**, each a bundle of alias tables, syntax declarations, and library modules, plus importers and exporters.
- **Stack file formats:** the maintainer wants to import from and export to the formats OpenXTalk supports, described in `The OXT stack file formats.pdf`: binary REVO stacks (versions 2700, 5500, 7000, 8000, 8100; OXT writes 7000 unless a widget needs 8000), the older MetaCard header, and script-only stacks. For environments with fewer capabilities (HyperCard 2.4, MetaCard 2.7, and so on) the export must **downgrade as gracefully as possible and tell the user what will be lost** (for example OpenXTalk or LiveCode 8 widgets) before saving. Never drop data silently; keep the original where possible.
- Design needs: a capability matrix per format; a conversion report with three outcomes (lossless, degraded with a substitute, dropped); a warning before saving to an older format; the part definitions (5.10) carrying capability flags that importers and exporters consult.
- **Built (2026-11-29), step 1 (OXT-1 to OXT-4), `xt-stackfile/src/oxt.rs`, design in `docs/design/oxt-import.md`:** script-only stacks open completely (OXT-1); binary headers are read (REVO and MetaCard, versions, charset; newer, encrypted, and damaged files refused with the document's reasons) (OXT-2); typed values decode (OXT-3); and `PartNode::notes` is the loss report, shown in `the result` after `open stack` (OXT-4). **Built (2026-11-29), step 2 (OXT-5, OXT-6):** binary stacks of format 7000 and later are read: the per-kind flag bits and record details the PDF leaves unnumbered were observed from 41 sample stacks made in OpenXTalk Beyond 0.2.8-dp.2 by `tools/oxt-samples.livecodescript`, plus three of the maintainer's real stacks (button icons are bit 25, no margins bit 22) (`docs/design/oxt-import.md` 3a, 3b); reading must end at the end byte or nothing opens; scripts that don't compile are kept as text and listed in the notes (OXT-6, `PartNode::imported`); a property value libreXTalk refuses (an unknown X11 numbered color such as `Aquamarine3`) is left out with a note instead of refusing the stack, while libreXTalk's own files stay strict (OXT-10). **Built (2026-11-29), step 3 (OXT-8):** formats 2700 and 5500 too: legacy 8-bit strings in MacRoman or Latin-1, the unnamed custom property set inline in the header, scripts in the extended block or the long-script field, 5500's UTF-8 titles and tooltips, field text mixing 8-bit and UTF-16 runs, labels in UTF-16 for unicode-tagged fonts. Tried on about 260 `.rev` files from the maintainer's collection: 158 open; most others wait on graphic styles and menu modes (the second sample set), and 8 are encrypted. Data after the end byte (an appended web page, from one download site) is ignored with a note. Not yet: MetaCard (below 2700), clips, substacks, styled text, behaviors, export.

### 5.13 Generic `part`, resource objects, and synonyms (Decided direction)

- The standard kinds, all defined by `part ... end part` in the standard library (5.10): `stack`, `background`, `card`, `group`, `button`, `field`, `scrollbar`, `image`, `graphic`, plus the generic **`part`** and the **resource objects** `file`, `url`, `audioClip` (plural `audioClips`), and `videoClip` (plural `videoClips`). Also planned: the **`player`** and **`browser`** parts (5.19).
- **`part` is the generic kind.** `widget(s)` and `control(s)` are **synonyms for `part`**, as in OpenXTalk, which kept `control` for HyperCard compatibility. So `part 1 of card 1`, `control 2`, and `the number of widgets` all mean parts in general. A `button` is a more specific part. New kinds are defined with `part ... end part` (section 11).
- **Resource objects** have no presentation role (no rect, no visibility). They hold or reach data: audio and video clips belong to a stack and are stored with it; `file` and `url` are container-like (`put url "..." into x`, `put x into file "..."`). Open design points: ownership and storage of clips in stack files. **Files and urls (built 2026-11-29, URL-1 to URL-3):** `url "file:path"` reads text (UTF-8, CRLF read as line breaks), `url "binfile:path"` binary data (URL-1); `put ... into|after url ...` writes or appends (URL-2); the host reads and writes (`Host::read_url`, `write_url`, answering now or `Later`, so a browser can be asynchronous), and the engine does no I/O. **Permission (URL-3):** a file the person chose in `answer file` or `ask file`, or a file inside a folder chosen with `answer folder`, may be used at any user level; any other file, and any web address, needs level 6 (`Capability::Files`, `Capability::Network`). `xt` reads and writes real files (`~` is the home folder); the web page reads the files the person picked (text and bytes) and keeps files scripts write in memory (WebAssembly `readUrl`/`writeUrl` requests, `xt_reply_data`). With everything allowed by default, a web page also reads `http:`/`https:` urls with `fetch`, within the browser's own rules (CORS). Open: `xt` fetching web addresses (needs a network library, a dependency decision); `delete file`, folder listings, `the defaultFolder`.
- The kind registry and the synonym table are data (5.10), so a dialect profile can add its own synonyms.

### 5.14 `the platform`, `the processor`, and `the environment` (Decided; built 2026-11-28)

These are **core language** features, fixed when the engine is built, read-only, and compared without regard to case. They tell a script what the VM was built for and is running on, so libraries can choose the best implementation (for example, enabling the `applescript` and JavaScript-for-Automation languages only when `the platform` is `macOS`).

| Form | Values (initial; more as targets are added) |
|---|---|
| `the platform` | `macOS`, `Windows`, `Linux`, `Unix` (the BSDs and other Unix systems), `iOS`, `Android`, `HTML5`, and later `Wii`, `WiiU` |
| `the processor` | `X86_64`, `X86`, `Arm`, `Arm64`, `PowerPC`, `JS` (for HTML5) |
| `the environment` (later) | `command line` (the headless core, `xt`: no GUI backend), `development` (the IDE), `standalone application` (a fused app), `browser` (an HTML5 page), `mobile`, and possibly more such as `javavm` and `wasm`. Use LiveCode's exact spellings where it has them (it reports `command line`, `development`, and `standalone application`, as remembered; check its docs) |

**Built (PLT-1 to PLT-3):** `the platform` and `the processor` from the build (`cfg!`), with the values in the table; WebAssembly for web pages reports `HTML5` and `JS`; WebAssembly for a WASI runtime (`wasm32-wasip1`, the test runs) reports `WASI`; the BSDs report `Unix`. `the environment` from the new `Host::environment` (default `command line`; the web host says `browser`). All three are read-only and compare without regard to case (`if the platform is "macos"`).

**`the environment` comes from the host, not the build** (maintainer, 2026-11-28): the same engine is `command line` under `xt` and `browser` in a page, so the `Host` reports it (a planned `Host` method). **`command line` tells a script it runs on the headless core with no GUI backend guaranteed:** `answer` and `ask` still work (the terminal asks), but nothing is drawn. A script that wants a real dialog there can still use another language's dialogs through the shell, at a user level that allows the shell (5.21): AppleScript or JavaScript-for-Automation dialogs and alerts on macOS (`osascript`), or the GTK and Qt command-line dialog tools common on Linux (`zenity`, `kdialog`), choosing by `the platform`.

`the platform` and `the processor` are available without the standard library, because they come from build-time configuration (Rust `cfg(target_os)` and `cfg(target_arch)`), so they must also work in a `no_std` build. Open: the exact value sets (whether each BSD reports `Unix` or its own name; whether Wii and the Wii U's Wii mode report the same; the processor name for WebAssembly builds that are not HTML5), and whether to add `the byteOrder`.

### 5.15 Nintendo Wii and Wii U PowerPC target (roadmap target)

The maintainer wants a Rust toolchain target for the **Wii and Wii U (PowerPC)** that produces **`.dol`** executables. What the assistant found while researching (verify before relying on it):

- The community crate **ogc-rs** (MIT) wraps devkitPro's libogc for Rust on the Wii. It is `no_std`, needs **nightly Rust** with the `rust-src` component, Clang, and the devkitPro toolchain. The same group, rust-wii, also has **luma**, described as a Rust rewrite of libogc.
- For the Wii U there is a **rust-wiiu** project (a book and the `wut` and `wups` crates). The Wii U's CPU is "Espresso", a 32-bit **big-endian** PowerPC; the recommended homebrew environment is Aroma; the toolchain is devkitPPC. The assistant believes native Wii U homebrew is packaged as `.rpx` (or `.wuhb`) and that **`.dol` files run on the Wii U only in its Wii compatibility mode** (vWii). Confirm this and decide whether `Wii` and `WiiU` are two targets (a `.dol` for Wii and vWii, and a native Wii U build).

**What this target requires of the project**

1. **A `no_std + alloc` core.** The Wii target has no Rust `std`. `librextalk-core` must compile with `#![no_std]` plus `alloc`, with a default-on `std` feature for the desktop. Concretely: `HashMap` becomes `hashbrown` (MIT or Apache-2.0) or `BTreeMap`; `Rc`, `String`, `Vec`, and `format!` come from `alloc`; trig and `ln`/`exp` come from `libm` (permissive) instead of `f64` methods; `std::time`, threads, `std::process`, and `std::io` live outside the core (the `Host` trait, the shell crate, the CLI); `XtError`'s `std::error::Error` impl is behind the `std` feature. This also serves the reducibility goal and WASM.
2. **Byte order is always explicit.** The Wii is big-endian. Every binary format (the bytecode cache, stack files, packaged payloads) defines its byte order (little-endian is suggested for files) and never relies on in-memory layout. Add a big-endian test run (for example PowerPC under QEMU, or the Dolphin emulator).
3. **No dynamic loading, no processes.** Extensions are statically registered (as already planned for iOS and WASM). `shell()` and `do ... as shell` are unavailable, and `the platform` says so.
4. **Small memory.** The engine and libraries should avoid large fixed buffers and keep the bytecode compact. Treat memory as tight (tens of megabytes).
5. **A console-specific backend** (`librextalk-backend-wii`, later `-wiiu`) that draws with the console's video API and maps the Wii Remote and GameCube controller to pointer and key events. Text entry needs an on-screen keyboard design.
6. **Packaging:** a nightly Rust build with `-Zbuild-std=core,alloc` and a custom target definition, linked with devkitPPC, converted to `.dol` with devkitPro's `elf2dol`, plus the metadata files the Homebrew Channel expects. CI needs a devkitPro container and a nightly job that is allowed to lag the stable jobs.
7. **Licensing:** ogc-rs is MIT. Check libogc, devkitPro, `wut`, and any other dependency against the `cargo-deny` policy before using it. Keep all console code in its own crates so the core stays clean.

### 5.16 Dialog forms of `ask` and `answer` (built; syntax Provisional)

Besides `answer "prompt" with "A" or "B"` and `ask "prompt" with "default"`, the forms below exist. **All of them go through one `Host` method, `choose(&DialogRequest)`** (form, prompt, default, types), so adding a form never adds a method every host must write: a host matches the forms it can show. The default `choose` suits a headless host: it accepts the suggested value, or cancels when there is none. The terminal (`xt`) asks for a typed reply. Provisional rule IDs: DLG-1 (the forms), DLG-2 (`it` and `the result`), DLG-3 (contextual parsing).

| Form | Dialog | Result |
|---|---|---|
| `answer file [prompt] [with folder] [of type t {or t}]` | choose an existing file | the path in `it`, empty if cancelled |
| `ask file [prompt] [with "default name"]` | choose a place to save a file | the path in `it` |
| `answer folder [prompt] [with folder]` | choose a folder | the path in `it` |
| `answer color` / `answer colour` `[with "default"]` | color picker | the color in `it` |
| `answer effect` | preview transition effects and pick one | the chosen visual-effect setting in `it` |
| `answer record` | sound-recording settings | sets the recording parameters used to record the next `audioClip` (see below); today the host's reply goes in `it` |

Cancelling puts empty in `it` and `Cancel` in `the result`. The words are not reserved: `answer file` is the dialog only when the end of the line, `with`, `of`, or a prompt follows, so `answer file & "!"` still shows a variable named `file`. **Recording (maintainer's direction, 2026-11-27; not built):** `answer record` sets the parameters for recording sound, and a recording produces an `audioClip` built from them. Proposed shape: the dialog's choices are kept as global properties (`the recordFormat`, `the recordRate`, `the recordChannels`, `the recordSampleSize`), which scripts may also set; a recording command (for example `record sound "name"` ... `stop recording`) records through the `Host`, behind a microphone permission like shell access, and creates an `audioClip` in the current stack holding the sample data, format, channels, sample size, and rate. Those are the fields an OXT audio clip stores, so a recorded clip exports without loss. A headless host cannot record and reports an error. Needs binary values (clip data) and the generic `the NAME` resolution (5.3) first.

**Visual effects (maintainer's direction, 2026-11-27; not built):** `answer effect` shows the available card-transition effects, lets the person preview them, and returns the chosen setting in `it` (empty and `Cancel` if cancelled). The setting is meant to be used by a transition, so it should be text that the visual-effect syntax accepts as it is, for example `visual effect it` followed by `go next card`, or `go next card with visual effect it`. Proposed: a setting is the effect name plus its options (speed, direction, and so on) in the same words a script would write (`dissolve fast`, `push left slowly`). Effects are drawn by the toolkit backend; a headless host has no previews, and the terminal host takes a typed name. (The `visual effect` command and the page's animations are built: VFX-1 to VFX-3, section 5.18.)

Open: LiveCode's `with type`, choosing several files (`answer files`), the list of effect names and options, the exact recording command and property names, how paths are written on each platform, and whether these move into the standard library once syntax declarations exist (5.9). Paths returned by a dialog should count as permission to touch that file (5.13).

### 5.17 Our own stack file format (text form built; binary form planned)

**Built (2026-11-27):** `save stack ... [as path]` and `open stack path` (SFM rules); the `xt-stackfile` crate with the `.xtstack.html` reader and writer (SFH rules); the `xt` program saves and opens real files. How it fits together: the engine turns a stack into a `PartNode` tree of plain data (kind, id, non-default properties sorted, script, background id, children) and back, and hands trees to `Host::save_stack` and `Host::open_stack`; the host picks the format from the extension and does the file work. So the core still has no I/O and no format code. Details that are now fixed in code and tests:

- Ids are numbered per stack (OBJ-15), so the objects in an opened stack always keep their ids. Only the stack's own id must be unique in the engine: if another open stack has it, the opened stack gets a fresh stack id (SFM-3). This matches HyperCard, LiveCode, and the OXT format.
- A stack's `filename` is kept outside its properties, so it is not written into the file (SFM-6). `save this stack` reuses it. Opening a file that is already open goes to that stack instead of loading a second copy.
- A stack opens completely or not at all: a missing background or a script with an error removes it again.
- In the HTML: attributes in a fixed order (`id`, `xt-background` for a card, `name`, then the rest sorted); a property whose name means something in HTML (`style`, `title`, `hidden`, anything starting with `on`) is written with an `xt-` prefix, so it never becomes CSS or browser script, and a bare one in a hand-edited file is refused (SFH-4); scripts are written verbatim at the left margin inside `<script type="text/x-xtalk">`, or inside an escaped `<template data-xt="script">` if they contain `</script` or `<!--` (SFH-5); a field's text is one `<p>` per line (SFH-6); `<meta name="xt-format" content="1">` versions the form, and newer versions are refused (SFH-9). The reader accepts hand edits (any quoting, comments, other HTML elements around the `xt-` ones) and reports mistakes with a line number.
- Array-valued custom properties are `<xt-prop name="k" type="array">` elements holding prettified JSON (SFH-7); the JSON keeps keys as written, nested arrays, sequences, and exact digits, so it reads back unchanged.
- **Binary data (built 2026-11-29, SFH-10):** a binary property is written as `<xt-prop name="k" type="data">` holding base64, 76 characters a line, and read back exactly.
- Not yet: clip samples (audio and video), substacks, the browser preview script (5.18), the binary form.

**Design:**

- One in-memory **stack document** model (a new crate) that every format converts to and from: our text form, our binary form, OXT REVO, later HyperCard. File access goes through the `Host`.
- **Text form**: a valid HTML5 document. Parts are custom elements with an `xt-` prefix (`<xt-stack>`, `<xt-card>`, `<xt-button>`, `<xt-audioclip>`); scripts are `<script type="text/x-xtalk">`; binary resources are base64 data URLs wrapped at 76 columns; custom properties keep their types (so OXT typed values round-trip); field text is HTML paragraphs and spans. Output is deterministic (fixed attribute order, only non-default properties, LF endings) so diffs are small. An optional, never-changing preview script lays parts out from `rect` in a browser.
- **Binary form**: the same model, little-endian, length-prefixed records a reader can skip, raw blobs, optional bytecode cache section (5.11). Text and binary must round-trip into each other.
- **Foreign records**: parts we do not model (EPS, palettes, players for now, widgets whose extension is missing) are listed in the loss report; whether their raw bytes are also preserved for a lossless OXT round trip is open.
- **Model gap**: OXT lets a card show several shared groups; ours gives each card one background. Proposed: allow several shared groups per card, with `background` as the HyperCard case.
- **File extensions (Decided):** `.xtstack` is the binary form; `.xtstack.html` is the text form, which a browser opens with a double-click and which can carry the engine (5.18).

### 5.18 Stacks that run in a browser (direction decided, not built)

A `.xtstack.html` file should work as a self-contained, offline, interactive web page.

- **Engine:** the core compiled to WebAssembly (not asm.js, which is obsolete). Needs the `no_std` core (B3) with shell, threads, and `std::time` left out.
- **Why it fits:** the VM never blocks. `Status::Sleeping` becomes a `setTimeout` that resumes `run`, so `wait` does not freeze the page.
- **`xt-wasm` crate:** a few exported functions (load a stack, send a message, run until paused, get and set properties) plus a small hand-written JS glue file. Avoid `wasm-bindgen` unless the API grows.
- **Browser host (JS):** `put` writes to a message box element; `answer` and `ask` are in-page dialogs, which needs a "waiting for the person" run status (open question 10); `answer file` uses a file input, `ask file` a download; shell is always denied; `the platform` is `HTML5`.
- **HTML5 backend:** `xt-` custom elements become live widgets; DOM events become messages (`mouseUp`), and property changes update the elements. This is a toolkit backend (roadmap D) aimed at the DOM.
- **Runtime placement, chosen when saving:** *embedded* (the WASM as base64 in the file; works offline from one file; adds the runtime's size to every stack; identical bytes every save, so no diff churn) or *linked* (`<script src="xt-runtime.js">` beside the stack; tiny). Proposed default: linked; `with runtime` embeds. The embedded runtime carries a version so a newer engine can offer to update it. Script source stays the truth; the page compiles scripts when it loads (5.11).
- **Main target (Decided, 2026-11-27):** WebAssembly/JS/HTML5 is a main build target for fused standalone apps and for the IDE, and browsers are a main test platform. The HTML5 backend may use standard DOM elements and HTML5 APIs (canvas, SVG, media, storage) for rendering and implementation, and works around sandbox and permission limits where it must.
- **Presentation roles in the browser:** "native" widgets are DOM elements (button to `<button>`, field to `<textarea>` or a contenteditable block, scrollbar to `<input type="range">`, image to `<img>` or `<canvas>`, graphic to SVG or canvas, card to a positioned container, stack to the page or a window-like container); "drawn" parts render on a `<canvas>`. Same object model and messages either way (R2).
- **Everything in the browser is asynchronous**, so the VM must be able to pause on any host call, not only `wait`: a new run status meaning "waiting for the host" (open question 10) comes first. The VM's own frame stack already makes this possible.
- **Sandbox and permissions, and the planned workaround for each** (to verify per browser):
  - `answer file`: `<input type="file">` needs a user gesture, so the browser host shows an in-page "Choose file" button while the script waits; the file's contents come in through the host, not by path.
  - `ask file` and `save stack`: the File System Access API where it exists (Chromium), otherwise a download; stacks may also be kept in the browser's private storage (OPFS or IndexedDB).
  - `answer color`: `<input type="color">`. `answer record` and recording: `getUserMedia` plus `MediaRecorder`, which need a permission prompt and a secure context (check whether `file://` counts in each browser).
  - `url`: `fetch`, limited by CORS; a page opened from `file://` cannot read other local files.
  - Shell access: never available. `the platform` is `HTML5`.
  - The engine's permission layer maps onto browser permissions instead of replacing them.
- **Testing in browsers:** the engine's conformance tests also run as WebAssembly (in Node.js for speed), and end-to-end page tests run in a real browser. **Built (2026-11-28):** `tools/cdp.mjs` drives headless Chrome through the Chrome DevTools Protocol with only Node's built-in WebSocket client (no dependencies): launch, open a page, evaluate, wait for a condition, and real mouse and keyboard input (move, press, release, drag, insert text). `web/browser.test.mjs` opens the single-file page from `file://` with a per-test script (`#autorun`) and really clicks: card buttons, typing into fields, menubar menus and their items, option menus, dragging a window, the close button's `closeStackRequest`, minimize and the taskbar, and answering a dialog. CI runs it on Linux with `REQUIRE_CHROME=1`; locally it is skipped when no Chrome is found (`CHROME` sets the path). Firefox and WebKit (for example with Playwright) are still open.
- **Built (2026-11-28): `xt-wasm`.** The engine compiles to a WebAssembly module (`cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown`, about 407 KB, 155 KB compressed) that imports nothing and uses no `unsafe`. JS writes text into a buffer the engine hands out (`xt_input`), calls an export (`xt_load`, `xt_run(now_ms)`, `xt_reply_button`, `xt_reply_text`, `xt_reply_cancel`, `xt_reply_saved`, `xt_reply_opened`, `xt_reply_failed`), and reads a JSON answer (`xt_output_ptr`, `xt_output_len`) with a `status` (`loaded`, `finished`, `sleeping` with `ms`, `waiting` with a `request`, `replied`, `error` with `message` and `line`) and the `messages` that `put` showed. The web host answers every dialog and file call `Later` with a request (`answer`, `ask`, `dialog`, `save` with the `.xtstack.html` text, `open`). `crates/xt-wasm/js/xt.mjs` wraps this as `XtEngine` with an async `runScript(source, handlers)` for browsers and Node.js. Tests: Rust tests of the same logic, `node --test crates/xt-wasm/js/test.mjs` against the real module, and the core, stack-file, and web-engine suites run as WebAssembly with `cargo test --target wasm32-wasip1` (Node.js via `tools/wasi-run.mjs`). CI runs all three in a `wasm` job.
- **The clock comes from the host (HST-4):** WebAssembly without an operating system has no clock, and reading it there stopped the engine. `Host::now` supplies the time for `the seconds`, `the ticks`, `the milliseconds`, and the random seed; the default reads the system clock, and the web host uses the page's `Date.now()` passed to `xt_run`. This also helps the `no_std` core (5.15).
- **The page's demo is a tour (2026-11-29):** the editor's script builds a four-card "Tour" stack: visual effects between cards, a scripted `Counter` part with its properties as JSON, colors in every format with a light/dark switch, and dialogs, dates, JavaScript, a timer, find, and HyperCard-style menus behind buttons. Nothing asks a question when Run is pressed; the dialogs wait behind a button.
- **Built (2026-11-28): the browser host page (`web/`).** `node tools/serve.mjs`, then open `http://127.0.0.1:8000/web/`. A script editor, a message box, and in-page dialogs on the HTML `<dialog>` element. `host.mjs` maps each engine request to a "ui" object, so Node.js tests (`node --test web/test.mjs`) run it with the real engine and a fake page. Browser limits handled: no paths, so `answer file` opens the browser's file picker from a button in the dialog (it needs a click) and returns the file's name, which `open stack it` can then use; `ask file` and `answer folder` ask for a name; `save stack` keeps the stack in `localStorage` (or memory when storage is off) and the page lists saved stacks with Download and Remove; `answer color` uses `<input type="color">`; `answer effect` offers a list of effect names (no previews until effects exist); `answer record` says recording isn't available yet and cancels. Classic Mac file types in `of type` map to extensions (`TEXT` to `.txt`, `STAK` to no filter). Not yet tested in a real browser by automation: the DOM dialogs were checked only by hand-reading; browser end-to-end tests (Playwright) are the next step.
- **Built (2026-11-28): a single-file page that runs without a server.** A page opened from `file://` may not fetch other files (so it can't load the `.wasm`), and Chrome refuses JS module imports from files; neither rule stops WebAssembly from running once it has the bytes. `node tools/bundle.mjs` writes `target/web/librextalk.html` with the engine as base64 (about 556 KB in all) and the modules inlined into the page's own module script; the page uses the embedded bytes when they are there and fetches the `.wasm` otherwise. The bundler refuses two modules declaring the same top-level name and any `</script` in inlined code. Checked: `node --test web/bundle.test.mjs` (no imports or external scripts left; the embedded engine runs a script), and headless Chrome loading the file from `file://` reaches "Ready." **No asm.js build for now (maintainer, 2026-11-28).** Every current browser runs WebAssembly. This is the base for embedding the runtime in `.xtstack.html` files.
- **Built (2026-11-28): the first HTML5 backend (`web/backend.mjs`).** The page shows the current card. The engine gives a **view** (`Interpreter::view`, BKD-3): the stack, the card, and the card's parts (the background's first, behind the card's), each with its `ref`, `kind`, `props`, and, for a group, `parts`; it never touches the DOM (R2). `describe(view)` turns that into element descriptions (Node.js tests), and `render` builds them: button as `<button>` (or a checkbox or radio button by `style`, `hilite` checking it), field as `<textarea>` (read-only with `lockText`), scrollbar as `<input type="range">`, image as `<img>` from `filename`, graphic as a CSS-drawn `<div>` (`rectangle`, `roundRect`, `oval`; `foreColor`, `backColor` as `#rrggbb`, names, or `r,g,b[,a]`), group as a container, all placed by `rect` and hidden by `visible`. Events: a click sends `mouseUp` through the message path (`Interpreter::send_event`, BKD-1; handlers can show dialogs and wait); typing sets a field's `text` (`Interpreter::set_property`, BKD-2); a checkbox's `autoHilite` toggles `hilite` first. Events run one at a time, and the card is redrawn after every run and event. The WebAssembly module exports `xt_send`, `xt_set_property`, and `xt_view`; `XtEngine` has `sendEvent`, `setProperty`, `view`. Checked in headless Chrome from `file://` (the `#autorun` address runs the editor's script). Not yet: fonts beyond size and family, text styles, images from stack data, scrolling fields, `mouseWithin`, `enterInField`, `tabKey`, `arrowKey`, and keys outside fields, redrawing only what changed, and visual effects. **Built (2026-11-29), interaction (EVT-1 to EVT-3):** `Interpreter::send_event_with(ref, message, args)` sends an event with parameters, and `event_passed()` then tells the backend whether to do the default action: true when no handler took the message or it was passed off the end of the path (EVT-1). `set_pointer(x, y, down)` and `set_click(x, y)` give `the mouseLoc`, `the mouseH`, `the mouseV`, `the clickLoc`, `the clickH`, `the clickV`, and `the mouse` (`up`/`down`), card-relative (EVT-2). WebAssembly: `xt_send` takes `args`, `xt_event_passed`, `xt_pointer`; `XtEngine.sendEvent(ref, message, handlers, args)`, `eventPassed`, `setPointer`. The page sends `mouseDown` on a press, `mouseStillDown` every 100 ms while held (never overlapping), `mouseEnter`/`mouseLeave`, and for fields `openField` on focus, `closeField` or `exitField` on leaving (changed or not), and `keyDown` with the key and `returnInField` before typing: the key or new line is typed only if the event was passed, so handlers can refuse keys (EVT-3). The page now redraws only when the view changed, and a redraw keeps the focus and text cursor in the same field (open-field state is kept by reference, not on the element). Checked with real clicks and key presses in headless Chrome. **Built (2026-11-29), keys (KEY-1 to KEY-3):** Tab in a field sends `tabKey`; unless a handler takes it, focus moves to the next field on the card (Shift-Tab the previous), wrapping (KEY-1). Outside fields, the arrow keys send `arrowKey left|right|up|down`, Return `returnKey`, and a typed character `keyDown`, to the current card of the front window; not in the script editor, a dialog, or with Command or Control (menu shortcuts) (KEY-2). The standard library's `arrowKey` handler (`stdlib/keys.xt`) does HyperCard's default: left and right go to the previous and next card, wrapping; up and down are passed (KEY-3). **Built (2026-11-29), selection and find:** `select <chunk> [to n] of <field>`, `select text of`, `select before|after ...`, `select empty` (SEL-1); the engine keeps one selection (field and character range), set by `select`, `find`, and the backend (`Interpreter::set_selection`, WebAssembly `xt_selection`, `XtEngine.setSelection`); the view marks the selected field and a `selectionSeq` that rises with each selection a script makes, and the page shows each such selection once, converting between characters and UTF-16 units (SEL-2); `the selectedText`, `selectedChunk` (`char 5 to 7 of field 1`), `selectedLine`, `selectedField`, naming a field that is not the card's own by its id (SEL-3). `find [normal|string|chars|whole|word|words] <text> [in <field>]` searches every field of every card from the current one, wrapping once, ignoring case: plain `find` at word starts, `string` anywhere, `whole` whole words; a repeated find goes on after the last match; found: goes to the card (closeCard, openCard), selects the match, `the result` empty; else `not found` (FND-1); `the foundText`, `foundChunk`, `foundLine`, `foundField` (FND-2). Forms as HyperCard and LiveCode, as remembered; check against OXT's docs. **Built (2026-11-29), visual effects (VFX-1 to VFX-3), `effects.rs`:** effects `plain`, `dissolve`, `wipe|scroll|push left|right|up|down`, `barn door|iris|zoom open|close` (`zoom in|out`), speeds `very slow`, `slow`, `fast`, `very fast` (`slowly`, `quickly`), read into a plain form at parse time, an unknown one a syntax error (VFX-1); `visual [effect] ...` queues an effect for the next card change in the script (dropped when the script ends), `go ... with visual effect ...` sets it for that change (VFX-2); `unlock screen with visual effect ...` plays it on the current card; the view gives the backend `transition` and `transitionSeq`, and the page draws each once with the Web Animations API, laying a copy of the old card over the new one (VFX-3). `answer effect` offers the same names, and its choice works as is in `go ... with visual effect it`. Not yet: `to black`/`to white`/`to card` (read and ignored), effects in native backends.
- **Public test build (2026-11-28):** `.github/workflows/pages.yml` publishes to GitHub Pages, https://openxtalk-org.github.io/LibreXTalk/, on every push to `main` (and by hand from the Actions tab), but only when the browser tests pass. The site is the single-file page (`index.html`, labelled "test build <commit>"), the same file as `librextalk.html` for downloading and using offline, and `engine/xt_wasm.wasm` with `engine/xt.mjs` for embedding. The repository's Pages source is set to **GitHub Actions**, not "Deploy from a branch" (maintainer agreed, 2026-11-28): branch mode only offers the root or `/docs` and publishes committed files, but the site is build output (the bundled page and the `.wasm`), so it would mean committing a fresh ~557 KB build on every change and could go stale; `docs/` is also reserved for the exported spec documents (section 7). If the site ever 404s after a merge, check that the Pages workflow ran for that push (GitHub once skipped the push that merged #17 entirely).
- **Built (2026-11-29): web standalones (STA-1), the first step of R7.** `node tools/standalone.mjs Game.xtstack.html [Game.html]` writes ONE HTML file: the player page (`web/player.html`: the whole window is the screen, no editor or message box; `put` goes to the browser console, a script error shows in a banner), the engine, and the stack, which it opens at once, closing the engine's own empty stack; the page title follows the stack's label or name. It runs offline from disk or any web server. The runtime the test page and players share moved into `web/screen.mjs` (the `Screen` class: engine, event queue, card events, keys, screen size, theme), the screen's styles into `web/screen.css`, and the bundling into `tools/bundler.mjs` (`buildPage`, which also inlines stylesheets and writes `<` in embedded strings as `\u003c`). Input: `.xtstack.html` or a script-only stack. **In the page (STA-2, built 2026-11-29):** each saved stack in the test page's list has a **Standalone** button that downloads `<name>.html`, built in the browser, offline: the single-file build carries the player as a template without its engine (`buildPage(..., { engine: false })`, placeholders `__XT_WASM__`, `__XT_STACK_NAME__`, `__XT_STACK_TEXT__`), and the page fills in its own engine and the stack (about 116 KB more for the template). A page served from source has no template and says how to build one. **Native apps (STA-3, built 2026-11-29; maintainer's choice: wrap the web standalone in the system's web view now, truly native UI kits later):** `apps/xt-app`, its own Cargo project (so the engine and `xt` don't take on its dependencies) with its own `deny.toml`, is one window holding the system's web view (`wry` 0.57.2 and `tao` 0.37.2, from the Tauri project: WKWebView on macOS, WebView2 on Windows, WebKitGTK on Linux) showing the single-file player page, so a stack runs as in a browser. `node tools/standalone.mjs --native Game.xtstack.html` (after `cargo build --release --manifest-path apps/xt-app/Cargo.toml`) writes `Game.app` on macOS (the page in `Contents/Resources/stack.html`, keeping the program's signature whole) or one executable with the page appended on Windows and Linux (`xt-app --fuse page out`; the page, `XTPAGE01`, and its length as a little-endian u64, `payload.rs`); `xt-app page.html` opens a page directly. The page tells the window the stack's title and size through `window.ipc.postMessage` (`fit`, title, width, height), after moving the stack's drawn window to the corner, so the native window is just the stack's window (its drawn frame is still shown inside; a frameless look is to come). `XT_APP_DEBUG=1` prints what the page says. **License exception (maintainer, 2026-11-29):** `wry` requires five MPL-2.0 crates (`cssparser`, `cssparser-macros`, `selectors`, `dtoa-short`, `option-ext`), allowed by name for `xt-app` only (CLEANROOM.md). **Temporary (maintainer, 2026-11-29): to revisit later; the exception may be removed by replacing `wry` with thin per-platform wrappers on permissive crates (`objc2` for WKWebView, `webview2-com`, `webkit2gtk-rs`).** CI builds, tests, and packages it on all three systems and starts it on Linux under a virtual display. Not yet: saving files and downloads from inside the web view, menus in the system menu bar, icons, signing and notarizing, one window per stack.
- **Later: a JavaScript build for browsers without WebAssembly** (Deferred, maintainer 2026-11-28). Browsers on vintage operating systems that can't run current browser versions (WebAssembly arrived in the major browsers in 2017) have no WebAssembly. For them, convert the same module to plain JavaScript with a WebAssembly-to-JS converter such as `wasm2js` from Binaryen (Apache-2.0, a build tool only, never shipped), rather than maintaining a separate asm.js engine. Expect a larger and slower file. To check when it is built: the converter's output must run under the oldest browser targeted (very old engines may lack language features the output uses, such as `BigInt` for 64-bit integers, so the converter's options or a lowering step may be needed); the page then picks the JS build when `typeof WebAssembly === "undefined"`; and the JS glue (`xt.mjs`) and page code must also be written for those older engines (no modules, `async`, or `TextEncoder` there).
- **Order (revised):** the "waiting for the host" run status (done, 5.5); `xt-wasm` (done); the browser host page (done); the single-file page (done) with its JS glue, running the engine tests as WebAssembly; the browser host (message box, dialogs, stack storage); the HTML5 backend (DOM, then canvas for drawn parts); browser tests in CI; then embedding the runtime in `.xtstack.html`. The `no_std` core (B3) is still needed for the Wii, but not for the browser, because `wasm32-unknown-unknown` has a usable `std` (the core already builds for it).
- **Toolchain:** the maintainer uses rustup's stable toolchain (`~/.cargo/bin`, put ahead of Homebrew on PATH in `~/.zprofile`; Homebrew's `rust` stays installed because another formula needs it to build). The `wasm32-unknown-unknown` target is installed, and `cargo build -p xt-core --target wasm32-unknown-unknown` succeeds (2026-11-27). The Wii target (5.15) will need rustup's nightly plus `rust-src`.

### 5.19 The `player` and `browser` parts (first step built)

**Built (2026-11-29), PRT-11:** both are standard kinds defined in `stdlib/parts.xt` (`part player extends part`, `part browser extends part`), registered at startup like a script's kinds (`stdlib::scripted_parts`). Player: `filename` (every object's), `paused` (default true), `looping`, `showController`, `playLoudness`, `playRate`, `currentTime`; `start player`/`stop player` set `paused` and send `playStarted`/`playStopped`; the page's controls send `playStarted`, `playPaused`, and `playStopped` at the end. Browser: `url`, `htmlText`; `browserDocumentLoadComplete <url>` after a load; `do <js> as javascript in browser <b>` goes to `Host::run_javascript_in` (no user level: it reaches only that sandbox) and works for pages given by `htmlText`, which the page prefixes with a small `postMessage` receiver (`RECEIVER`, `runInBrowserPart`); other pages time out with a clear error. In the page both live in a layer beside the screen (`syncEmbeds`): kept between redraws (a video plays on, a page keeps its state), placed over their placeholders, stacked between windows (explicit z-index per window), hidden during visual effects and placed again after. The view gives a scripted instance's kind as `part`. **Built (2026-11-29), PLY-1:** `duration` (reported by the page on `loadedmetadata`), `currentTime` reported where playing pauses or ends, and `the callbacks` (lines of `seconds,message`, sent as playing passes each time; Provisional, LiveCode uses timeScale units). Browsers play only after the person has used the page: a refused `play()` sets `paused` back to true. Not for the web page: `go back`/`go forward` and other sites' titles (a page may not steer or read another site's frame). Not yet: start and end times, network permission for `url`, native backends.

Both are ordinary parts (5.13): a rect, visibility, a script, the message path of a control, and a presentation role a toolkit backend fills. Headless, they keep their properties and do nothing else. Property and message names below are proposals, written to match what OpenXTalk scripts expect where we know it; **check them against OXT's documentation before building** (docs only, section 4).

**`player`: a media playback controller** (presentation role `MediaPlayer`)

- Properties: `filename` (a path or URL to play; the media is not stored in the stack, matching OXT), `currentTime`, `duration` (read-only), `startTime` and `endTime` (the part to play), `playRate`, `looping`, `playLoudness`, `showController` (show the backend's controls), and `callbacks` (times at which to send messages). The OXT format stores exactly a player's filename, start and end time, play rate, and callbacks (format PDF, "Player"), so those round-trip on import and export.
- Commands and messages: `start player "x"`, `stop player "x"`; messages such as `playStarted`, `playStopped`, `playPaused`, and the callback messages.
- Backends: the HTML5 backend uses `<video>`/`<audio>`; native backends use the platform's media framework (AVFoundation, Media Foundation, GStreamer through a permissive binding). **ffmpeg is not bundled** (section 4).
- Open: how a player relates to `videoClip` and `audioClip` (play a stored clip in a player?); time units (milliseconds, or a `timeScale` as in OXT); what a headless host reports for `duration`.

**`browser`: a web page in its own context** (presentation role `WebView`)

- Properties: `url` (load this page; setting it navigates), `htmlText` (set it to show HTML given directly; reading it gives the current page's HTML where the backend can, see the limits below), plus proposals to check: `title` and `canGoBack`/`canGoForward` (read-only), `userAgent`, `scrollbars`, `allowNewWindows`, and `javaScriptHandlers` (the names of xTalk handlers the page may call). `htmlText` here is a property of this kind only; it is unrelated to a field's styled text.
- Commands and messages: `go back`/`go forward`/`reload` in a browser, `do <js> as javascript in control "x"` to run JavaScript in the page (see "JavaScript" below), and messages such as `browserNavigateBegin`, `browserNavigateComplete`, `browserDocumentLoadComplete`, and `browserNavigateFailed`.
- **Its own context (security):** the page runs in a separate, sandboxed document. It never shares the stack's scripts, variables, or objects. It can reach xTalk only through the handlers named in `javaScriptHandlers`, and the stack reaches it only through `do ... in browser` and its properties. Loading a URL is network access, so it goes through the same permission layer as `url` (5.13). A page set through `htmlText` gets a unique origin, never the stack's.
- Backends: the HTML5 backend uses a sandboxed `<iframe>` (`srcdoc` for `htmlText`, `src` for `url`, `sandbox` to keep it separate, `postMessage` for the bridge); native backends use the system web view (WKWebView on macOS and iOS, WebView2 on Windows, WebKitGTK on Linux). Embedding a whole browser engine (for example CEF) is possible but heavy; check licenses first.
- **Browser limits:** a page from another site cannot be read from the hosting page (the same-origin rule), so in the HTML5 backend `htmlText` of a remote page reads as empty unless that site's CORS headers let the host fetch it, and `do ... as javascript in control` works for pages given through `htmlText`, from the same site, or from another site that allows it (see "JavaScript" above). Many sites refuse to be framed at all. Native web views do not have these limits. The headless host keeps `url` and `htmlText` as plain properties and loads nothing.
- **Built (2026-11-29), JS-1:** `do <code> as javascript` (also `as js`) asks `Host::run_javascript`, which may answer later; the value of the code's last expression goes in `the result` (as LiveCode does for other languages; a promise is awaited; nothing is empty; objects and arrays become JSON text), and a JavaScript error is an xTalk error `try` catches. It needs user level 6 (`Capability::JavaScript`, the default) and a host that has JavaScript: the web page runs it with an indirect `eval` in its own global scope (WebAssembly request `javascript`, reply `xt_reply_script`); the default host and `xt` say "JavaScript isn't available here". `do ... as javascript in <object>` is parsed and is an error until browser parts exist. Our shell `do` still puts output in `it`; reconciling the two is open.
- **JavaScript (maintainer's direction, 2026-11-28), as in OpenXTalk Community:**
  - `do tJS as javascript` runs JavaScript **in the page the stack itself is running in**, when the stack runs in a browser (the browser host). It is one more language for `do ... as` (R6), next to the shells.
  - `do tJS as javascript in control tMyBrowser` runs it **inside that browser part's own context** instead: its page, not the stack's. `control` is the generic `part` synonym (5.13), so `in widget "x"`, `in part "x"`, and `in browser "x"` mean the same; the object must be a `browser` part, or it is an error.
  - Both run through the `Host` and may finish later (HST-1 to HST-3), because JavaScript in a browser is asynchronous: a promise is awaited before the script goes on. The JavaScript's value comes back as text (a value that is not text is turned into JSON text, or into an array once arrays have syntax); a JavaScript error is an xTalk runtime error that `try` can catch. Proposed: the value goes in `the result`, as LiveCode does for `do ... as` other languages; check this against OXT's documentation (our shell `do` puts output in `it` and the exit status in `the result`, so the two should be reconciled before building).
  - Where it is available: `do ... as javascript` works when the host offers JavaScript: the browser host (and the HTML5 backend for `in control`), later native hosts through an embedded engine such as QuickJS (section 11) or a native web view for `in control`. Elsewhere it is a clear error ("JavaScript isn't available here"), and `the platform` (5.14) lets a script check first.
  - Permission: JavaScript in the hosting page can reach the whole page (its storage, its DOM), so it is gated like shell access: a host allows it or not. A stack opened from somewhere else into an IDE page must not run JavaScript there without the person's permission. JavaScript in a `browser` part only reaches that part's sandboxed page.
  - Inside a browser part, the HTML5 backend runs the code through `postMessage` to a small receiver in the part's page. That works for pages given through `htmlText`, pages from the same site, **and pages from another site when that site allows it** (maintainer, 2026-11-28), in one of two ways: (a) the other site's page includes the receiver and accepts messages from our page (the usual opt-in for embedded content; CORS does not apply here, and no browser lets a page run code inside a framed page from another site without such cooperation); or (b) the other site's CORS headers allow our page to `fetch` its HTML, which the host then shows through `htmlText`, so the JavaScript runs, but in our sandboxed context rather than as that site, so its cookies and its own same-site requests behave differently. Native web views run code directly (`evaluateJavaScript` and the like) and have none of these limits.
- Stack files: the `.xtstack.html` form stores `url` and `htmlText` as properties (the HTML text is escaped like any value). OXT import: a widget of kind `com.livecode.widget.browser` (the name to verify) maps to a `browser` part, its saved state to properties; anything unmapped goes in the loss report (5.12).
- Open: the exact property and message names; whether `htmlText` reads back the live page or only what was set; how the bridge passes values (text only, or arrays later); per-browser-part permissions (which sites may load).
### 5.20 Data formats: JSON, XML, zip, base64, styled text (planned, design in progress)

The maintainer's list of core data formats besides text, and drop-in replacements for the OpenXTalk externals that provide them today, so scripts move between xTalks unchanged. **Clean room:** revZip and revXML are part of LiveCode's GPL engine and externals, so match their documented commands and functions from the documentation only. mergJSON's license must be checked before using anything beyond its documentation. Names and signatures below are to be checked against OXT's documentation before building.

**JSON (built 2026-11-28, `json.rs`, rules JSN-1 to JSN-6; `the properties of`, PRP-2)**

- Functions, as in OXT Community: `JSONToArray(tJSON)` and `ArrayToJSON(tArray)`, plus the optional arguments OXT has (check the docs, for example a forced root type and a pretty-print flag).
- Property-like forms: `the JSON of tArray`, `the minified JSON of tArray` (no spaces or line breaks), `the prettified JSON of tArray` (indented, one entry per line). `the JSON of` is the minified form unless the docs say otherwise.
- **Objects as data:** `the JSON of the properties of button 1` and `the prettified JSON of tPartRef`. This needs `the properties of <part>` (an array of its properties, also settable, as in LiveCode), which is a small object-model step of its own.
- Mapping, proposed: an array whose keys are exactly 1 to n becomes a JSON array, and any other array a JSON object (in our natural key order, so output is deterministic). Text that is a valid JSON number becomes a number, `true` and `false` become booleans, and everything else becomes a string. When reading, objects and arrays become arrays (JSON arrays with keys 1 to n), numbers keep their exact digits as text, booleans become `true`/`false`, and `null` becomes empty. Bad JSON is an error that `try` catches, with the position.
- Where it lives: a native module with no dependencies, in the core for now (`json.rs`), moving into the standard library layer (5.3) when that exists.
- **As built:** `JSONToArray(tJSON)`; `ArrayToJSON(tValue [, forceRootType [, pretty]])` with `forceRootType` `object`, `array`, or empty, and `pretty` `true` or `false` (minified by default; the argument order is as remembered from OXT's JSON library, to check); `the JSON of x` and `the minified JSON of x` (the same), `the prettified JSON of x` (also `the pretty JSON of x`): two spaces of indent, one entry per line. The mapping is the proposed one above; empty arrays write as `{}` unless forced to `[]`. A script's own handler named `JSONToArray` or `ArrayToJSON` overrides the built-in. Bad JSON is an error with its line and column; nesting deeper than 500 is refused. **Keys ignore case** (VAL-11), so `{"a": 1, "A": 2}` reads as one entry, the last; this is a real difference from JSON, to keep in mind for the case-sensitivity decision.
- **`the properties of <part>`** (PRP-2): an array of the part's stored properties (custom ones included) and its `id`, without the script, as in LiveCode. `set the properties of <part> to tArray` sets each one, skipping `id` (and setting `script` through the script compiler if present), so the array from one part can be set onto another. So `the JSON of the properties of button "OK"` and `the prettified JSON of the properties of button 1` work.

**A binary data value (built 2026-11-29, BIN-1 to BIN-7; was the proposal below)**

- **Built:** `Value::Data` holds bytes (BIN-1). Used as text, each byte is one character 0 to 255 (Latin-1), as LiveCode treats binary strings, made once and kept (BIN-2); so `the length` counts bytes and every text function works on data without loss. Text used as bytes is one byte per character when every character is 0 to 255, else UTF-8, so data that became text becomes the same data again (BIN-3). `byte` chunks: a byte is a character in such text (read, write, delete, `repeat for each byte`); in wider text, the UTF-8 bytes are read and counted and writing one is an error (BIN-4). `base64Encode` (lines of 76) and `base64Decode` (white space skipped, other bad characters an error) (BIN-5); `textEncode`/`textDecode` with UTF-8 (default), UTF-16 (LE; also LE and BE), ISO-8859-1 (also `native`) (BIN-6); `numToByte` (low 8 bits) and `byteToNum` (BIN-7). `:vars` shows `(binary data, N bytes)`; a script can't be binary data. **`binaryEncode` and `binaryDecode` (built 2026-11-29, BIN-10, BIN-11), `binfmt.rs`,** from LiveCode's dictionary entries (docs only, CLEANROOM.md): format letters `a A b B h H c C s S i I n N m M f d x`, each with an amount or `*`; `s S i I f d` in the machine's byte order, `n N m M` big-endian. Choices where the documentation is silent (Provisional): a number too big for its field keeps its low bits; text where a number is needed, or too few values, is an error; decoding stops where the data runs out. `binaryDecode(formats, data, var, ...)` compiles to its own op that writes the variables (the arguments after the data must be variable names); text and bits fill one variable per entry, and each number and hex digit its own (the documentation's rule; its own example disagrees, giving `i5` one variable; to confirm by running `binaryDecode("n2", ...)` in OXT); the result counts the variables filled. **Later (maintainer, 2026-11-29):** a more readable way to read and write multi-byte values and records, such as `the unsigned 32-bit big-endian integer at byte 5 of tData` as a container, and `record ... end record` layouts read into arrays; not designed further yet.

**Kept (BIN-8, BIN-9):** custom properties hold binary data as it is (a built-in text property takes it as text); an image's `text` is its picture's bytes, as in LiveCode, saved with the stack (SFH-10); the view gives the backend an image's picture as a `data:` address with its type recognized from the bytes (PNG, JPEG, GIF, WebP, SVG; `base64::image_type`), never the bytes, and the page draws it. Not yet: compression, `put` into a byte of wide text, putting a file's bytes into an image.

**The proposal it came from:**

- Values are UTF-8 text or arrays today, so a script cannot hold the bytes of a zip file, an image, or audio samples. Proposed: a third kind of value, **binary data** (`Value::Data(Rc<[u8]>)`), as LiveCode has binary strings. Text functions see data as text where it is valid UTF-8, and `the length of` counts bytes for data. Open: the exact conversion rules, `byte` chunks (section 6 lists them as not done), and how data shows at the prompt.

**base64 and compression**

- `base64Encode(data)` and `base64Decode(text)` (core functions in LiveCode), and `compress(data)` and `decompress(data)` (gzip in LiveCode). **Compression built (2026-11-29, ZIP-1 to ZIP-2):** the `xt-compress` crate registers `compress` (gzip: deflate from `miniz_oxide`, MIT OR Zlib OR Apache-2.0; a fixed header with no name or time, so the output is the same every time; CRC-32 and length at the end) and `decompress` (reads any gzip: optional header fields skipped; not gzip, cut short, or a checksum that doesn't match is an error). Checked both ways against the system's `gzip`. The web engine grew by about 57 KB. base64 is small and can be hand-written; compression needs a deflate implementation, for example `miniz_oxide` (check its license; it is pure Rust). Because the core has no third-party dependencies (section 12), compression lives in its own crate as a native standard-library module.
- **In stack files:** the `.xtstack.html` text form stores binary data as base64 (5.17). Data that does not compress already may be deflated first and marked so, for example `data-xt-encoding="deflate"`. Media that is already compressed (PNG, JPEG, MP3, video) is stored as it is: deflating it saves almost nothing, and the uncompressed form lets a browser show it (`<img src="data:image/png;base64,...">`).

**revZip (zip archives) and revXML (XML documents): drop-in libraries**

- revZip: the archive commands and functions (open an archive, add items from data or files, extract items, list items, close). revXML: the tree-based API (create a tree from XML text, read node contents and attributes by path, change and add nodes, produce XML text, delete a tree). Both are standard-library modules, built after the standard library layer exists (roadmap B), each in its own crate. Their file access goes through the `Host` and its permission rules. Matching their names and parameter order exactly is what makes them drop-in replacements.
- XML is also proposed as a second readable form of objects, next to JSON: `the XML of the properties of <part>`. Its exact schema is open.

**Styled text (needs styled text in fields first)**

- `the styledText` (LiveCode's array form of runs and their styles), `the RTFText`, `the HTMLText` (a field's styled text as HTML, unrelated to the browser part's `htmlText`, 5.19), and GitHub-flavored Markdown, as forms of a field's text that can be read and set. These need fields to hold style runs (fonts, sizes, styles, colors, links), which they do not yet; the `.xtstack.html` form already plans to store field text as HTML paragraphs and spans (5.17).

**Suggested order:** (1) JSON with `the JSON of`; (2) `the properties of <part>`, so objects can be written as JSON; (3) the binary data value with base64; (4) compression and zip (revZip) in their own crate; (5) revXML and the XML form of objects; (6) the styled-text forms, after styled field text.

### 5.21 User levels (maintainer's direction, 2026-11-28; design proposal, not built)

HyperCard had `the userLevel`, 1 to 5 (Browsing, Typing, Painting, Authoring, Scripting): each level let a person do more, and the tools and menus followed. libreXTalk brings the idea back for two reasons: **safety** (a beginner's stack, or a stack someone downloaded, cannot use features that could do harm) and **learning** (a beginner meets a small, friendly language first and grows into the rest).

**Proposal (names and numbers open):**

**Levels 1 to 5 are HyperCard's, with its names and meanings** (maintainer, 2026-11-28), so `set the userLevel to 5` in an old stack means what it always did:

| Level | Name | What a person can do |
|---|---|---|
| 1 | Browsing | use stacks: click buttons, go between cards |
| 2 | Typing | also type into fields |
| 3 | Painting | also draw (graphics, painting tools when they exist) |
| 4 | Authoring | also create, move, and delete parts, cards, and backgrounds |
| 5 | Scripting | also write and change scripts, with HyperTalk's reach: everything inside the stack, plus saving and opening stacks and the files and URLs the person picks in dialogs |
| 6 | Advanced scripting (name open) | everything else: `shell()` and `do ... as` shells, JavaScript in the page (5.19), any file or URL without a dialog, and later externals and foreign calls |

The powers HyperCard never had (shells, JavaScript, foreign code) sit above level 5, so a HyperCard-level stack can never reach them. The maintainer's "beginner" and "novice" ideas (a gentler language and fewer features for the newest scripters) could be a scripting **profile** within level 5, for example beginner and novice profiles that hide advanced syntax and give more hints, rather than more numbered levels; open.

**Built (2026-11-29), first step (ULV-1 to ULV-4):** `the userLevel`, 1 to 6, with HyperCard's names for 1 to 5 and `Advanced` for 6 (Provisional) (ULV-1). **By default everything is allowed (Decided, maintainer 2026-11-29):** the level is meant to be set optionally, for example by an educator in a classroom, not to limit anyone by default. The host's ceiling (`Host::user_level_ceiling`) is 6 unless lowered: in `xt` with `--max-user-level N` (prompt or `xt run`), in a web page with the address setting `?maxUserLevel=N` (host info `maxUserLevel`). The level starts at the ceiling; a script may lower it and raise it again, never above the ceiling, so a stack can't undo an educator's limit (ULV-2). A program's own permissions stay separate: shell commands still need `xt --allow-shell` or the prompt, and a browser has none. One capability gate (`Interpreter::require`, `Capability`): shell commands need level 6, and still the host's `allow_shell` too; a refusal names what was needed and either how to raise the level or that this program doesn't allow it (ULV-3). The view gives the backend the level; at Browsing the page makes fields read-only for the person, while scripts can still change them (ULV-4). Levels 1 to 5 limit the person, as in HyperCard, not what a stack's scripts do to the stack. Not yet: the painting, authoring, and scripting tools the levels will govern; JavaScript, files, and foreign code at level 6; a stack declaring the level it needs; the beginner and novice profiles.

**How it works, proposed (the rest):**

- **One capability gate.** Each level is a named set of capabilities (shell, files, network, JavaScript, external code, deleting objects, and so on). Every risky feature asks one engine check, which generalizes today's `Host::allow_shell`: the feature runs only if the current level allows it **and** the host allows it.
- **The host sets the ceiling; scripts can only lower it.** (As built: the ceiling is 6 by default and lowered only on purpose, for example by an educator.) `the userLevel` is readable by any script and settable by scripts, but never above the ceiling the host chose. Otherwise a downloaded stack could raise its own level to switch the shell back on. The IDE lets the person change the ceiling (with an explanation of what each level allows); a fused standalone app fixes it when it is built.
- **Friendly refusals.** A feature above the level is an error that says what was refused, why, and what to do: "Shell commands are turned off at the Beginner scripting level. A grown-up can raise the user level in Preferences." The check happens when the script runs, and ideally also when it is compiled, so the script editor can warn early.
- **Lenient at low levels.** Beginner levels run in the lenient mode (5.7), which avoids errors where it can, and give error messages with hints and examples. Advanced levels may choose strict mode.
- **The IDE follows the level.** Tools, menus, and property inspectors show only what the level allows, as HyperCard's did; this is separate from the browse and edit tool modes, which choose what a click does.
- **Headless and tests:** every program defaults to level 6 (Decided 2026-11-29); `xt run` still needs `--allow-shell` for shell commands, which is the program's own permission, separate from the level.

**Open:** the name of level 6, and the beginner and novice profiles inside level 5; whether the levels are a strict ladder or a set of switches with presets; the exact capability list; whether a stack can declare the level it needs ("this stack needs Novice scripting"); how this meets strict and lenient mode (5.7) and reserved words (5.8); and a beginner-first help system (examples in the error messages, a guided first stack).

### 5.22 Colors (maintainer's direction, 2026-11-28; design, not built)

Every color property (`foreColor`, `backColor`, `hiliteColor`, `borderColor`, and the rest) and `answer color` accept the color formats the LiveCode Community engine does, plus LCB's floating-point form.

| Form | Example | Meaning |
|---|---|---|
| Hexadecimal | `#FF0000` | red, green, blue, two hex digits each (as `answer color` returns today). Proposed also: `#RGB` and `#RRGGBBAA` with alpha; check what LiveCode accepts |
| Color name | `red`, `LightSteelBlue`, `gray50` | the MetaCard color names, originally from the X11 color list; case-insensitive, and (proposed) spaces ignored, so `light steel blue` works too |
| Triplet | `255,0,0` | red, green, blue as whole numbers 0 to 255 |
| RGBA | `255,0,0,128` | the same plus alpha (opacity), 0 to 255 |
| Floating point (as in LCB) | `1.0,0,0,0.5` | red, green, blue, and alpha from 0.0 to 1.0: here full red, half transparent over whatever is underneath |

- **Telling triplets from floating point (proposed):** `1,0,0` reads either as almost-black (0 to 255) or as full red (0.0 to 1.0). Rule: a color given as an **array** of three or four numbers, such as the list literal `[1.0, 0, 0, 0.5]` (LCB passes colors as a list), is always floating point; a color given as **text** is 0 to 255, unless any component has a decimal point (`1.0,0,0,0.5`), in which case it is floating point. Alpha defaults to fully opaque.
- **Inside the engine, each channel is a ratio from 0.0 to 1.0, used like a percentage** (Decided, maintainer 2026-11-28). The engine (or the backend) multiplies the ratio by the range the output channel actually has: with 8 bits per channel (0 to 255), 0.5 gives a red value of 127; with 16 bits per channel (0 to 65535), the same ratio gives 32767. So one stored color drives 8-bit screens, 16-bit-per-channel output, and HDR alike, and the OXT format's 16-bit colors (three `u16`, per the format PDF) fit without loss.
  - Converting: the result is rounded down, as in the maintainer's example (0.5 x 255 = 127.5 gives 127), with a tiny tolerance so that whole numbers come back exactly: 127 set as a 0-to-255 value is stored as 127/255 and must give 127 again, not 126 from floating-point error. Inputs in other ranges become ratios the same way (`n / 255` for 8-bit forms and hex, `n / 65535` for 16-bit stack data).
  - Ratios stay within 0.0 to 1.0: values outside are an error (or clamped; open). Wider or HDR output comes from the range the ratio is multiplied by, not from values above 1.0. Open: a color-space setting (sRGB by default; later Display P3 or Rec. 2020).
  - Storage type: `f64` per channel (proposed), which holds 16-bit values exactly.
- **What a color property gives back (open):** the form it was set in (as LiveCode returns a color name when one was set), or one canonical form. Probably the form it was set in, so `set the foreColor to "navy"` reads back `navy`.
- **Named color lists:** the built-in names come from the X11 list (the X11 `rgb.txt`, believed to be under the permissive X11/MIT license; check, and record it in the source register). Later, more named swatch lists can be added from GIMP palette files (`.gpl`, a plain-text format of `R G B name` lines) and from OS color lists, such as the macOS system color lists (`NSColorList`). Proposed: a `colorNames` function, as in LiveCode, listing the names known.
- **Backends:** the HTML5 backend writes colors as CSS `rgb()`/`color()` values, which accept floating point and wide-gamut color spaces; drawn backends work in float.
- **OXT import and export:** stored colors (`u16` triplets plus color names) and blend levels map onto float RGBA and back; gradients store `0xAARRGGBB` words (format PDF).

### 5.23 Windows in the browser: the renderer as window manager (maintainer's direction, 2026-11-28; design, not built)

On a desktop, the operating system's window manager draws window frames and moves windows; the engine only asks. In a web page there is none: **the screen is the browser window** (its viewport), and the HTML5 backend must be the window manager itself. The same holds for any target with no window manager (the Wii, 5.15), so this belongs to the drawn-window part of the toolkit layer, not to the page.

**The screen**

- `the screenRect` is `0,0,<width>,<height>` of the browser window's viewport, and changes when the browser window is resized (a `resizeScreen`-style message is open). `the rect of stack` is in screen coordinates, as on the desktop, and is the content area (the card), not counting the frame, as in LiveCode.

**Window frames (default appearance)**

- Each open, visible stack is a window: a frame around its current card. The default look is like common Linux desktop windows: a title bar with the stack's title (`the label` or `title`, else its name) centered, window buttons at the right (close, and minimize and maximize when the decorations allow), slightly rounded top corners, a thin border, and a soft shadow; the focused window has a stronger title bar than the others.
- **Light or dark** follows the browser's preference (`prefers-color-scheme`), and later a stack or IDE setting. The frame is drawn with our own CSS: no theme assets are copied (themes such as Adwaita have their own licenses; section 4).
- The card inside keeps its own colors; the frame does not restyle the stack.

**Modes (LiveCode's stack modes, as remembered; check OXT's docs)**

| Mode | How it behaves |
|---|---|
| toplevel (editable) | an ordinary window |
| modeless | an ordinary window that is not for editing |
| palette | a small utility window with a slim title bar, always above ordinary windows |
| modal | in front of everything; the rest of the screen is dimmed and does not take clicks until it closes; the script that opened it waits (the waiting status, 5.5, fits this) |
| sheet | a modal window attached to its parent window, sliding down from the parent's title bar |
| drawer, pulldown, popup, option (menus) | later |

Commands as in LiveCode: `go stack "x" as modal`, `modal stack "x"`, `modeless stack "x"`, `palette stack "x"`, `topLevel stack "x"`, `sheet stack "x"`; `the mode of stack`.

**Decorations**

- `the decorations of stack` lists what the frame shows: `title`, `close`, `minimize`, `maximize`, `menu`, or `default`; empty means no frame at all (a borderless window). `the resizable of stack` adds resize handles at the edges and corners. Exact words and defaults: check OXT's docs.

**Behaviour**

- Dragging the title bar moves the window and sets `the rect` (and `the loc`) of the stack; the engine gets `moveStack`. Resizing sets the rect and sends `resizeStack`. Clicking a window brings it to the front and makes it `the topStack`; the one behind gets `suspendStack`, the front one `resumeStack`. The close button sends `closeStackRequest` (a handler can refuse) and then `closeStack`. Minimize sends `iconifyStack` and moves the window to a strip along the bottom of the screen (our own "taskbar"); clicking it there sends `unIconifyStack`. Maximize fills the screen; again restores. Message names are LiveCode's as remembered.
- Several stacks are shown at once, each in its own window, in front-to-back order. The engine needs `the openStacks` and `the topStack`, and the view (BKD-3) grows into a list of windows, each with its stack, mode, rect, decorations, and current card.
- Accessibility: each window is a labelled region (ARIA `dialog` for modal and sheet), the title bar can be focused, and windows can be moved and closed with the keyboard.
- Native backends (macOS, Windows, Linux toolkits) let the operating system's window manager do all of this; the engine's modes, decorations, and messages stay the same, so a stack behaves alike everywhere.

**Built (2026-11-28), the first step:**

- Engine: the open stacks, front to back (`World::open`; `the openStacks` gives their names, `the topStack` the front one's reference) (WIN-1); each stack remembers the card it shows, so `go stack` returns to it, and every change of current card goes through `World::show`; modes `toplevel`, `modeless`, `palette`, `modal` with `toplevel|modeless|palette|modal stack ...` and `go stack ... as <mode>`, and `the mode of stack` (read-only; not saved in stack files) (WIN-2); `close stack ...` closes the window, keeps the stack in memory, and sends `closeStack` (WIN-3); `the screenRect` from `Host::screen_rect` (empty under `xt`) (WIN-4); for a window manager, `Interpreter::focus_stack` (sends `suspendStack` to the old front stack, then `resumeStack`), `move_stack` (sets the rect, sends `moveStack`), and `close_stack` (WIN-5); the view's `windows`: open stacks back to front with `ref`, `mode`, `title` (label, else name), `rect`, `top`, `visible`, `card`, `parts` (WIN-6). WebAssembly exports `xt_screen(width, height)` and `xt_window` (JSON `{action: focus|move|close, ref, rect}`).
- Page (`web/backend.mjs`, `describeWindows` and `renderScreen`): the Screen panel is the screen; each open stack is a window: a frame around its card (the stack's rect is the card area), a Linux-style title bar with the title centered and a round close button, light or dark with the browser, a slim title bar for palettes. Drag the title bar to move (the engine gets the new rect and `moveStack`), click a window to bring it to the front, close with the button. Palettes stay above ordinary windows; a modal window is above everything, with the rest dimmed and inert. The page reports the Screen panel's size to the engine on load and on resize. Windows are plain `<div>`s with ARIA roles (`region`, or `dialog` with `aria-modal` for modal), so page styles do not leak in. Checked with headless Chrome screenshots in dark and light.
- **Built (2026-11-28), step 2:** `the decorations of stack` (WIN-7, saved with the stack): `default` by mode (ordinary windows: title, minimize, maximize, close; palettes: title, close; modal: title), empty for no frame, or a list of `title`, `close`, `minimize`, `maximize`. `the iconic of stack` (WIN-8, not saved) and `Interpreter::iconify_stack` (sends `iconifyStack`, or `unIconifyStack` and brings the window to the front); minimized windows wait in a taskbar along the bottom of the screen. `Interpreter::resize_stack` (WIN-10) sets the rect and sends `resizeStack newWidth, newHeight, oldWidth, oldHeight`; a resizable stack (`the resizable`, not modal) has a grip in its bottom-right corner. Maximize fills the screen and the same button, or a double-click on the title bar, goes back (the page remembers the earlier rect). **`closeStackRequest`** (WIN-9): the close button sends it first; if a handler takes it and does not `pass` it, the window stays open; once the queued handlers finish, the engine closes the window when the message was passed off the end of the path (it records the last message a `pass` sent past the end) or nobody handled it. The `close stack` command still closes directly. Window actions `resize`, `minimize`, `restore` join `focus`, `move`, `close`.
- **Built (2026-11-28): the opener of a modal stack waits (WIN-11).** `modal stack "x"` (and `go stack "x" as modal`) parks the script until that stack closes or stops being modal, when the host shows windows (`Host::shows_windows`; the web host does; under `xt` nothing could close it, so the script goes on as before). The VM's waits are now a stack, each with the frame depth it began at, and a wait is checked only when the frames are back at that depth; so while the opener is parked, the modal stack's own handlers run above it, and their dialogs nest their own waits. Events (clicks, menus, window actions) are taken while the only thing running is a parked opener (`Interpreter::is_waiting_for_modal`); starting a new script is not. The WebAssembly `run` answers `modal` then, and `XtEngine.runScript` resolves with `"modal"`; the page says it is waiting for the modal window.
- **Not yet:** sheets; resizing from edges; keyboard moving of windows.
- **Planned (maintainer, 2026-11-29): selection in edit mode.** When the person edits a stack (the authoring tools, not built), a selected object shows a temporary dotted border, "marching ants", while it is selected or being resized, with handles for resizing. The backend draws it as an overlay, never as a property of the object, so it is not saved, and it does not change the object's own border (BKD-4: a group shows an edge only with a borderWidth).

**Suggested first step (done, above):** a frame around every open stack (title, close button, drag to move, the topStack on click, light and dark), the `toplevel`, `modeless`, `palette`, and `modal` modes, `the screenRect`, and the messages above; then decorations, resizing, minimize and maximize, and sheets.

### 5.24 Menus (maintainer's direction, 2026-11-28; design, not built)

Two models, one set of menus underneath. Both are as remembered from LiveCode's and HyperTalk's documentation; check every name and rule against OXT's documentation and the HyperTalk references (CLEANROOM.md) before building.

**Built (2026-11-28): LiveCode-style menus (MNU-1 to MNU-4).** `menus.rs` parses a menu button's text with the item markup below (separators, `(` disabled, `!c`/`!n` checks, `/X` shortcuts, `&` mnemonics, tab-indented submenus) into items with a line number and a `parent|child` path (MNU-1). Buttons gain `menuMode` (default `pulldown`) and `menuHistory` (MNU-2); stacks gain `menubar`. `Interpreter::choose_menu_item(ref, choice)` takes a line number, path, or label, refuses separators and disabled items, sets `the menuHistory` (and the `label` of an `option` or `comboBox` menu), and sends `menuPick <path>` through the message path (MNU-3). The view gives each menu button its parsed `menu`, and each window its `menubar` (the buttons of the group the stack's `menubar` names, which is then not drawn on the card) (MNU-4). The page draws pulldown and popup menu buttons, option and comboBox buttons showing their choice, tabbed buttons as tabs, and each window's menubar under its title bar; menus open as floating lists with submenus, checks, and shortcut hints, close on Escape or a click outside, move with the arrow keys, and use ARIA menu roles. WebAssembly export `xt_menu`; `XtEngine.chooseMenuItem`. **Built (2026-11-28): HyperCard's menu syntax (MNU-5 to MNU-9)** on the same menu buttons. `create menu "x"` adds a menu button to the current stack's menubar group, making the group (named `Menubar`, in the current card's background, so every card shares it) and setting the stack's `menubar` when there is none; `delete menu "x"`, `delete menuItem <n or label> of menu "x"` (MNU-5). `put <items> into|before|after menu "x" [with menuMessages <messages>]` (items and messages are comma- or line-separated) and `put <item> into menuItem <n or label> of menu "x"` (MNU-6). `enable`/`disable menu "x"` (its `enabled`) and `enable`/`disable menuItem ... of menu "x"` (the `(` markup) (MNU-7). Menu messages are kept per item in the button's `menuMessages` custom property, one line per item, so they are saved with the stack. **Choosing an item** (a click or `doMenu`) sends, in order of preference: the item's menu message (first word the message, the rest its parameters) to the current card; else `menuPick <path>` to the button if a handler on its path takes it; else `doMenu <item>, <menu>` to the current card (MNU-8). `doMenu "item" [, "menu"]` chooses by label from the named menu or any menu; a disabled item or one no menu has sends only the `doMenu` message, so a stack's own `on doMenu` handler can implement it (MNU-9). `the menus` lists the menubar's menus. The words stay contextual (`enable`, `doMenu`, and the rest are commands only in these forms). **Built (2026-11-28), menu polish (MNU-10 to MNU-13):** properties of one item, read and set as in HyperCard: `the checkMark`, `enabled`, `commandChar` (also `cmdChar`), `name` (also `label`, `text`), and `menuMessage of menuItem <n or label> of menu "x"`; they rewrite that item's line of markup (`menus::LineParts`), so the LiveCode view of the same menu agrees; a bad value (not true or false, a commandChar of more than one character) is an error and changes nothing; unchecking a check item leaves it a check item (`!n`) (MNU-10). `the number of menuItems of menu "x"` (MNU-11). Setting `the menuHistory` of a menu button chooses that line as LiveCode does: the label follows for option and comboBox menus, and `menuPick` is sent if handled (MNU-12). In the page, Command (macOS) or Control plus an item's shortcut letter chooses it from the front window's menubar (`findShortcut` in `backend.mjs`), except while typing in the script editor (MNU-13). Not yet: `markChar`, `textStyle`, the standard library's default `doMenu` items, and finding the background's menubar group with a plain `group "Menubar"` (lookup, see section 8). (A plain `group "Menubar"` now finds the background's menubar group, OBJ-17.) Also not yet for LiveCode menus: mnemonics (Alt plus the letter), comboBox typing, and shortcuts for menu buttons on the card.

**LiveCode's model: menus are buttons**

- A **menu button** is a button whose `style` is `menu`, with a `menuMode`: `pulldown`, `popup`, `option` (a pop-up list showing its choice), `comboBox`, `tabbed`, or `cascade`. Its `text` lists the items, one per line, with LiveCode's item markup: `-` alone is a separator; a leading `(` disables the item; `!c` and `!n` mark checked and unchecked; `/X` gives a keyboard shortcut; `&` before a letter marks its mnemonic; a leading tab makes the line a submenu item under the line above.
- Choosing an item sends **`menuPick pItem`** to the button (for a submenu item, `parent|child`); `the menuHistory` is the chosen line's number, and an `option` button's `label` shows the choice.
- A **menubar** is a group of menu buttons; `set the menubar of stack "x" to "groupName"` makes it the stack's menubar. On macOS it shows in the system menu bar; elsewhere at the top of the window.

**HyperCard's model, added for compatibility: menus by name**

- `create menu "Tools"`, `delete menu "Tools"`, `put "Draw,Erase" into menu "Tools"` (also `before`/`after` and `put ... into menuItem 2 of menu "Tools"`), and `put ... into menu "Tools" with menuMessages "drawIt,eraseIt"`: each item can carry its own message.
- `enable`/`disable menu "Tools"` and `menuItem "Erase" of menu "Tools"`; `the checkMark`, `markChar`, `commandChar`, and `textStyle of menuItem ...`; `the enabled of menu ...`; `the menus` (the menu names, one per line); `the number of menuItems of menu ...`.
- `doMenu "Copy"` (and `doMenu "Copy", "Edit"`) chooses an item from a script, as if the person had.
- Choosing an item sends its **menu message** if it has one; otherwise the **`doMenu itemName, menuName`** message to the current card, which handlers can intercept (`on doMenu pItem, pMenu`) and `pass` on.

**One set of menus underneath (proposed)**

- HyperCard's named menus live in the topStack's menubar group: `create menu "Tools"` makes a menu button named `Tools` there (creating the group, and setting it as the stack's menubar, when the stack has none). So both kinds of script see the same menus: `the menus` lists that group's buttons, and `menu "Tools"` is that button. menuMessages are kept per item alongside the button's `text`.
- **Choosing an item, in order:** if the item has a menu message, send it (HyperCard); otherwise send `menuPick` to the menu button (LiveCode); if nothing handles that, send `doMenu item, menu` to the current card (HyperCard), and if that is not handled either, the standard library's default `doMenu` handlers act on the standard items (Undo, Cut, Copy, Paste, Quit, and so on; planned). `doMenu` from a script starts at the same point.
- Menu shortcuts are keyboard events the backend turns into the same choice.

**Drawing menus (5.23)**

- In the browser window manager, a stack's menubar is drawn under its window's title bar by default (as on Linux and Windows); an option can draw the topStack's menubar along the top of the screen instead (as on macOS). Menus open on click, close on Escape or a click outside, and work with the keyboard (arrows, Enter, mnemonics, shortcuts), with ARIA `menubar`, `menu`, and `menuitem` roles. Pop-up and option menus open at the button.
- Native backends use the platform's menus (the macOS menu bar, Windows and GTK/Qt window menus); the items, markup, and messages stay the same.

### 5.25 Light and dark themes and color inheritance (maintainer's direction, 2026-11-29; design, not built)

**What existed before step 1 (2026-11-29):** only `graphic` had `foreColor` and `backColor` (and the HTML5 backend draws only those two). No other kind has color properties, nothing inherits, and the page draws every card white with `color-scheme: light`, so in dark mode the window frames are dark and the cards are not. All of this is to be replaced.

**Proposed design (names as remembered from LiveCode's documentation; check against OXT's):**

1. **Color properties on every visible part** (stack, background, card, group, button, field, scrollbar, image, graphic, the generic `part`, later player and browser): LiveCode's eight, `foreColor` (text and lines), `backColor` (fill and surface), `hiliteColor` (selection and the hilited state), `borderColor`, `topColor` and `bottomColor` (3-D edges), `shadowColor`, and `focusColor`. Values in every form of 5.22, stored as set. Empty means *inherit*. Patterns (`forePattern`, ...) later.
2. **Inheritance (THM-1):** an empty color comes from the owner: control, then its groups, then the card, then the background, then the stack, and finally **the theme**. `the effective backColor of button 1` gives the color actually used; `the backColor of button 1` gives what was set (empty if inherited). A stack file stores only the colors that were set, so a stack with none follows the theme everywhere it is opened.
3. **The theme (THM-2):** a set of colors by role for light and for dark: window/card surface, text, control face, control text, field surface, field text, selection, selection text, border, focus ring, disabled text, link, and accent. Each part kind maps its eight colors to roles (a button's `backColor` is the control face; a field's is the field surface; a card's is the window surface).
4. **Where the theme comes from (THM-3):** the host, through a new `Host::system_colors(appearance)` that returns colors by role, or nothing. macOS: the semantic system colors (`windowBackgroundColor`, `textColor`, `controlAccentColor`, and the rest, from the System color list); Windows and Linux: the platform theme; the browser: CSS system colors (`Canvas`, `CanvasText`, `ButtonFace`, `ButtonText`, `Highlight`, `AccentColor`) under the matching `color-scheme`. When the host gives nothing, the engine uses its **built-in generic light and dark defaults** for the current `systemAppearance`, so platforms with no window manager, no windows, or no viewport (the Wii, headless) still have a coherent theme. Host colors are read through the host, never by the core (no I/O in the core).
5. **Which appearance (THM-4):** `the systemAppearance` (LIB-4) chooses light or dark, unless the stack says otherwise: **`the stackAppearance of stack`** is `system` (the default), `light`, or `dark` (Decided, maintainer 2026-11-29), so a stack with colors chosen for one look (an old HyperCard import, say) can keep it. When the system appearance changes, the engine sends a message (LiveCode's name, as remembered: `systemAppearanceChanged`; check) to the open stacks, and backends redraw.
6. **Backends (THM-5):** the view (BKD-3) gives each part its **effective** colors, already resolved through inheritance and the theme, so no backend repeats the rules. The HTML5 backend drops its hard-coded card colors and `color-scheme: light` and draws what the view says; native controls get `color-scheme` matching the effective appearance so checkboxes and scrollbars match.
7. **Explicit colors stay explicit:** a color a script set is used in both light and dark. (Open: whether a color can be given as a light/dark pair.)

**Built (2026-11-29), step 1 (CLR-1 to CLR-5, THM-4 property):** `color.rs` reads every form of 5.22 into ratios (`Color`, `parse`, `named`, `channel`, `to_hex`): names ignoring case and spaces (`grey` is `gray`; X11 values where X11 and CSS differ; `gray0` to `gray100`; a few CSS-only names), `#RGB`, `#RRGGBB`, `#RRGGBBAA`, whole numbers 0 to 255 with optional alpha, and ratios 0.0 to 1.0 when any part has a decimal point (CLR-1). Out-of-range parts are an **error** (decided here; 5.22 had left error or clamp open). Channels scale by the output range and round down with a small tolerance, so 0.5 is 127 at 8 bits and 32767 at 16, and every 8-bit value round-trips (CLR-2). `the colorNames` lists the names (CLR-4). Every kind except the clips has the eight colors, empty by default; a color property is checked when set, kept as written, removed when set to empty (so it inherits and is not saved), is a built-in property (no getProp, no arrays), and graphics lost their old empty `foreColor`/`backColor` defaults (CLR-5). Stacks have `stackAppearance` (`system`, `light`, `dark`; saved with the stack). **Property synonyms (PRP-8, maintainer 2026-11-29):** `foreColor` and `backColor` are the canonical, stored names (Decided: the shorter names are cheaper to store); `textColor` and `foregroundColor` are synonyms for `foreColor`; `backgroundColor` for `backColor`; `highlightColor` and `highliteColor` for `hiliteColor`; British `colour` for every color name and synonym (`backgroundColour`, `focusColour`); and `highlight`, `highlighted`, `hilited` for `hilite`. `objects::canonical_prop` maps them at every place a property is read or set, so a synonym is stored, saved, and listed under the one canonical name; a custom property spelled with `colour` keeps its own name. As remembered from LiveCode's and HyperTalk's documentation; check against OXT's. Not yet: the X11 numbered variants (`red1` to `red4` and the like), inheritance and drawing (steps 2 to 4).

**Built (2026-11-29), step 2 (THM-1, part of THM-4):** `the effective <color> of <object>` (any synonym) gives the color used: the object's own if set, else the nearest one set along `World::color_chain`: the object, its groups, its card, the card's background, then the stack; a part on a background goes from the background to the stack, never through a card. When nothing sets it the answer is empty until the themes exist (step 3). `the effective stackAppearance of <object>` gives `light` or `dark`: the object's stack's `stackAppearance`, or, for `system`, the host's `appearance` (light when the host doesn't say). Other `effective` properties are an error for now (LiveCode also has `effective textFont` and the like).

**Built (2026-11-29), step 3 (THM-2):** `theme.rs`. Twelve roles: `window`, `text`, `controlFace`, `controlText`, `fieldSurface`, `fieldText`, `selection`, `border`, `bevelLight`, `bevelDark`, `shadow`, `focusRing`, each with a generic light and dark value of our own (light: white window, `#1D1D1F` text, `#F0F0F2` control face; dark: `#1E1E20` window, `#ECECF0` text, `#3A3A3E` control face; text contrasts with its surface by test). `theme::role_for(kind, prop)` maps the eight colors: `foreColor` is control text for buttons and scrollbars, field text for fields, text otherwise; `backColor` is control face, field surface, or window; `hiliteColor` selection; `topColor`/`bottomColor` the bevels; `shadowColor`, `focusColor`, and `borderColor` their roles. `the effective <color>` now ends there: inheritance first, then the theme color of the object's own kind, in its stack's effective appearance, as `#RRGGBB` (`#RRGGBBAA` for the shadow). Not yet: host system colors per role (step 5), drawing (step 4).

**Built (2026-11-29), step 4 (THM-5):** the view resolves colors for backends. `view_of` gives every part, card, background, and stack its eight effective `colors` (inherited or themed, always as `#RRGGBB[AA]`, so X11 names never reach CSS) and its `appearance`; each window gets its stack's `appearance`. `Interpreter::view_with(host)` resolves `system` with the host's appearance; `view()` treats the system as light. The WebAssembly `xt_view` uses `view_with`. The page (`web/backend.mjs`, `applyColors`, `cardColors`) draws cards with their surface and text colors; buttons with face, text, border, and the hilite color when pressed; fields with surface, text, border, caret, and selection (`--xt-selection`); checkboxes, radio buttons, and scrollbars with `accent-color`; tabs from the button's colors; groups see-through unless they set a backColor; a graphic's outline with its effective foreColor and its fill only from a backColor it sets itself. Each part, card, and window frame gets `color-scheme` and an `xt-light`/`xt-dark` class from its own stack, so a dark stack is dark in a light page and the reverse. The hard-coded white card and `color-scheme: light` are gone. Checked by Node tests and headless Chrome screenshots (a `system` stack and a `dark` stack, with the browser light and dark).

**Built (2026-11-29), step 5 (THM-3), the host's system colors:** `Host::system_color(role, dark)` (default `None`) gives the system's color for a theme role in light or dark, in any color form. `theme::Look` collects, for each of the twelve roles and both appearances, the host's color where it gives a readable one and the built-in theme's otherwise, plus whether the system is dark; `view_with` and `the effective <color>` resolve through it. The WebAssembly host answers from host info named `color.<role>.<light|dark>`. **In the browser only the selection (`Highlight`) and the focus ring (`AccentColor`, where the browser supports it) come from the system** (maintainer's direction to inherit OS colors, applied with care): CSS's other system colors (`Canvas`, `ButtonFace`, `ButtonBorder`, ...) are the browser's defaults for plain form controls, not the operating system's theme, and looked harsh (black borders in light, white on gray in dark; checked by screenshot), so the built-in theme draws surfaces, text, and borders there. The page measures each color under both color schemes and keeps alpha (Chrome's Highlight is translucent). **macOS (built 2026-11-29):** `xt` reads AppKit's named system colors once per session through `osascript -l JavaScript` (`crates/xt-cli/src/system_colors.rs`), resolving each under Aqua and DarkAqua in sRGB: window `windowBackgroundColor`, text `labelColor`, control face `controlColor`, control text `controlTextColor`, field surface `textBackgroundColor`, field text `textColor`, selection `selectedTextBackgroundColor`, border `separatorColor`, bevels `highlightColor` and `shadowColor`, focus ring `keyboardFocusIndicatorColor`; the drop shadow stays built in (AppKit's `shadowColor` is opaque). Several are translucent (label text is black or white at about 85%), and the alpha is kept. If `osascript` fails, the built-in theme is used. Checked on the maintainer's Mac: dark card `#323232`, light `#ECECEC`. Not yet: Windows and Linux system colors for `xt`, and native backends.

**Built (2026-11-29), step 6 (THM-6), the change message:** `Interpreter::system_appearance_changed()` sends `systemAppearanceChanged` (LiveCode's name as remembered; check) to the current card, where the card, background, stack, or library may handle it; nobody has to. The WebAssembly host sends it when host info gives an `appearance` different from the one it had (not the first report, not a repeat); `XtEngine.updateHostInfo` then runs the handlers; the page reports a change of the browser's light or dark setting through its event queue (never into a running script) and redraws. Checked in headless Chrome by emulating the dark color scheme. **With this and the macOS colors above, the plan of 5.25 is built; Windows and Linux system colors and native backends remain.**

**Suggested order:** (1) the color value type and parser of 5.22, and the eight color properties on every visible kind, read and set, saved in stack files; (2) inheritance and `the effective ...`; (3) the built-in generic light and dark themes and roles, chosen by `the systemAppearance`; (4) the view's effective colors and the HTML5 backend drawing them, card surface first; (5) host system colors: the browser's CSS system colors, then macOS in `xt` (and later the native backends); (6) `the stackAppearance of stack` and the change message.

---

## 6. Implementation status (as of this file)

**Done (compiles on the maintainer's machine through the chunk and built-in steps; later steps unverified)**

- Lexer, parser, compiler, VM, REPL, `xt run`.
- Commands: `put` (`into`/`before`/`after`), `get`, `set the itemDelimiter to`, `set the <prop> of <object> to`, `add`/`subtract`/`multiply`/`divide`, `delete` (chunks and objects), `return`, `global`, `exit` (handler, `repeat`, `to top`), `next repeat`, `wait`, `try`/`catch`/`end try`, `throw`, `answer`, `ask`, the dialog forms `answer file|folder|color|effect|record` and `ask file` (5.16), `do <text> as <shell>`, `create`, `go`, `send`, `pass`, `show`, `hide`.
- Control flow: one-line and block `if`/`then`/`else`/`else if`/`end if`, including HyperTalk's one-line `if ... then ...` with `else` on the next line (an `else` statement, an `else` block closed by `end if`, or `else if`) (CTL-7); `repeat forever | while | until | N times | with i = a to|down to b`.
- **Variables (built 2026-11-28):** `local a, b = 5` declares handler locals that start empty (or with the value given) instead of evaluating to their own names; a second `local` of the same name in the same call keeps the value (VAR-1). Outside the handlers of an object's script, `local sCount = 10` declares a **script local**, shared by that script's handlers and kept between messages; first values must be a number or quoted text; setting the script resets them; they are not saved in stack files; a handler's own local of the same name hides it (VAR-2). An object's script may hold only handlers and `local` declarations.
- **`do` and `value` (built 2026-11-28).** `do tScript` (no `as`) runs xTalk statements as if they were written in the current handler: they see and change its local variables and declared globals, `me`, `the target`, and its parameters (DO-1). `value(tExpression)` evaluates one expression the same way and gives its value (DO-2). Both compile the text when they run; a syntax error is a runtime error that `try` catches. The code runs in a frame that borrows the caller's variables and gives them back however it ends (return, error caught further out, abort), so the prompt keeps its variables. `return` in `do` code ends only that code and sets `the result`. `do` can't define handlers. Not yet: `value(expr, object)` and `do ... in` another object's context.
- **Messages sent later (built 2026-11-28, TMR-1 to TMR-5).** `send <message> to <object> in <n> [seconds|ticks|milliseconds]` (ticks by default, as for `wait`) queues the message and puts its id in `the result` (TMR-1). When nothing is running and a timer is due, `run` sends it; when one is waiting but not due, `run` returns the new `Status::Idle(d)`: nothing runs now, call `run` again after `d`, and events or new scripts may come first (TMR-2). `run_to_end` sleeps through `Idle`, so `xt run` (and a line at the prompt) ends only when no timers remain. The WebAssembly `run` answers `idle` with `ms`; `XtEngine.idleMs` and `tick()` let the page wake up for the next one. `cancel <id>` drops one; cancelling an unknown id is fine (TMR-3). `the pendingMessages`: one line per waiting message, `id,seconds from now,message,target`, soonest first (TMR-4). The message text may carry parameters after its name, separated by commas, quotes removed: `send "greet Ada, warmly" to button 1` (TMR-5; LiveCode evaluates them as expressions, Provisional). A timer for a deleted object is dropped. After `in`, an object reference takes only a real object, so `button 1 in 2 seconds` is not read as a container.
- **Names and ids (built 2026-11-29, NAM-1).** `the [short | long | abbreviated] name` and `the [short | long | abbreviated] id` of an object, as in LiveCode (as remembered): `the name` is now `button "OK"` (**changed**: it used to be the bare name; scripts and tests that want the bare name use `the short name`, matching LiveCode and HyperCard scripts), the long name is `button "OK" of group "G" of card "Main" of stack "Untitled"` (the stack's file name once saved), an unnamed object uses its abbreviated id (`card id 2`); `the long id` is the engine's own reference (`button id 3 of stack id 1`), so it works anywhere a reference does (LiveCode's names the card and stack file instead). The stored property and `set the name` are unchanged.
- **Text rules (built 2026-11-29, TXT-4).** `the caseSensitive` (comparisons, `replace`, text sorts, offsets) and `the wholeMatches` (`wordOffset`, `itemOffset`, `lineOffset` need the whole piece) are per handler like `the numberFormat`, false at the start of each, shared by `do`.
- **`beep [n]` (SND-1)** asks the host (`Host::beep`): the terminal's bell, a Web Audio tone in the page (the run answer carries `beeps`). **`lock screen` / `unlock screen` and `the lockScreen` (SCR-1)**: released when the script finishes; a visual effect after `unlock screen` is read and not shown yet. **`value(expr, object)` (DO-3)** works the expression out as if in the object's script.
- **Dates and times (built 2026-11-29, DAT-1 to DAT-6), `datetime.rs`.** `the [short | long | abbreviated] date`, `the [short | long | abbreviated] time`, and `the internet date` in LiveCode's English formats as remembered (`11/29/26`; `Sun, Nov 29, 2026`; `Sunday, November 29, 2026`; `3:05 PM`; `3:05:12 PM`; `Sun, 29 Nov 2026 15:05:12 -0800`); `the twelveHourTime` (default true; false gives `15:05`) (DAT-1). `convert <container> [from <format> [and <format>]] to <format> [and <format>]` with formats `seconds`, `dateItems`, `internet date`, and the date and time forms; it reads every format it writes plus ISO `2026-11-29`, a time alone being today's and a date alone midnight; formats are joined with spaces; text that is not a date stays as it was and `the result` is `invalid date` (DAT-2). dateItems are `year,month,day,hour,minute,second,weekday` (1 is Sunday) and roll over when out of range, for date arithmetic (DAT-3). Two-digit years up to 35 are 20xx (DAT-4). `is a date` and `sort ... datetime` use the same reading (DAT-5). The host gives the time and the local offset from UTC: `xt` runs `date +%z` once (macOS and Linux; Windows UTC for now), the web page sends `utcOffset` (DAT-6). Pure calendar arithmetic (Hinnant's day-number algorithms), no dependencies.
- **Text commands (built 2026-11-29, TXT-1 to TXT-3).** `replace <old> with <new> in <container>` replaces every match, ignoring case; it is a command only when `with` follows the first expression (TXT-1). `sort [lines | items of] <container> [ascending | descending] [text | numeric | international | datetime] [by <key>]`: lines by default; text ignores case (`international` the same for now); numeric puts text that is not a number after the numbers in either direction; `by` works out a key per piece with the piece in the variable `each`; the sort is stable (TXT-2). Both compile to a `put` of the new text back into the container, as `add` does. `offset(find, text [, skip])`, and `wordOffset`, `itemOffset`, `lineOffset(find, text [, skip])`: the first piece that contains `find`, ignoring case, counted after the skipped ones; 0 if none (TXT-3). Containment and case rules are LiveCode's defaults as remembered (`wholeMatches` and `caseSensitive` false); check.
- **`switch` (built 2026-11-28, CTL-9),** as in LiveCode: `switch tValue` with `case <expr>` sections compared as `=` does (case-insensitive text, numbers by value), or a bare `switch` whose cases are conditions; statements fall through into the next case until `break`; at most one `default`, wherever it stands, taken when no case matches. `break` closes `try` blocks opened inside the switch; `exit repeat` and `next repeat` still reach an enclosing loop. `case`, `default`, and `break` are words only inside a switch.
- `repeat for each line|word|item|char x in tText` (CTL-8): the pieces are taken once when the loop starts, as for arrays; items use `the itemDelimiter`.
- Handlers: `on` (also `command`, as in LiveCode and OpenXTalk, HND-13, 2026-11-29) and `function`, parameters separated by spaces or commas or both, calls in either comma style or space style, `the result`, recursion, `global`.
- Chunk expressions (section 7).
- Built-in functions: `abs`, `round`, `trunc`, `sqrt`, `sin`, `cos`, `tan`, `atan`, `ln`, `exp`, `min`, `max`, `random`, `mod`, `div`, `length`, `offset`, `toUpper`, `toLower`, `numToChar`, `charToNum`, `seconds`, `ticks`, `milliseconds`, `param`, `paramCount`, `params`, plus `shell(cmd)`.
- Stack files: `save stack`, `open stack`, and the `.xtstack.html` text form (5.17).
- Object model, headless (section 8), including the generic `part` kind (synonyms `widget`, `control`) and the resource kinds `audioClip` and `videoClip` (5.13).
- CLI: history with arrow keys (stored in `~/.xt_history`), multi-line blocks with a `...` prompt, `:vars`, `:objects`, `:ast <line>`, `:load <file>`, `:help`, `:quit`, Ctrl-C cancels a line, Ctrl-D exits. `:load` reads and runs the script in the prompt's existing interpreter, so loaded handlers and state remain available; quote paths containing spaces. `answer` with one button just prints and continues; with several buttons Return accepts the first (default); `ask` Return accepts the default.

**Not done (do not claim these work)**

- Foreign languages other than shells and JavaScript in the page for `do ... as` (plain `do` and `value()` are done, DO-1, DO-2; JavaScript, JS-1), and `do ... as javascript in` a browser part.
- (`switch` is done, CTL-9; arrays are done, including array properties and saving them in stack files: the value type, subscripts, keys, element counts, `is an array`, `repeat for each key|element`, `delete variable`, literals, `split`/`combine`; section 7).
- The rest of the standard library layer (step 1 is built, 5.3): native module registry, protected names, `setProp` from `set the NAME`, the refactor into `librextalk-*` crates.
- `dispatch`. (Timers and arguments on `send` are done, TMR-1 to TMR-5.)
- `byte` chunks, tabular chunks. (`^`, `/* */`, and dates and times are done.)
- Toolkit trait and any GUI. Scripted `part` definitions. The binary `.xtstack` form, binary data in stack files, and substacks (the text form `.xtstack.html` is done, 5.17). Extension ABI and FFI. Packager. Legacy import.
- Strict and lenient modes (paused), reserved words, protected names and reserved errors, syntax declarations, the bytecode cache, dialect profiles, and stack file import and export.
- Color inheritance, `the effective ...`, the light and dark themes, and drawing colors other than a graphic's (5.25, steps 2 to 6; the color properties themselves are done).
- Clip data (samples, movie bytes), which needs binary values; the containers `file` and `url`; a `no_std` core; the Wii and Wii U targets. (`the platform`, `the processor`, and `the environment` are done, 5.14.)

---

## 7. The dialect as implemented (quick reference)

The full spec lives in two Claude Docs documents that the other account cannot open. Export both to Markdown (Export menu, Markdown). The Part Prototype Table is in the repo as `Part Prototype Table/Part Prototype Table.md`; the Dialect Spec is not exported yet (suggested: `docs/DIALECT_SPEC.md`). They are titled **"Dialect Spec v0: Core xTalk Language"** and **"Part Prototype Table v0"**. Rules there have IDs (`LEX-3`, `CHK-4`, `HND-12`, `OBJ-6`) and a status (Decided, Provisional, Open). This section is the short version.

**Lexical**

- UTF-8, case-insensitive. Identifiers: letters, digits, underscore; start with a letter or underscore.
- **Currently no reserved words** (the direction has changed, see 5.8). A word means something only where the grammar expects it. The parser uses context and limited backtracking within one statement. Example: `word` and `line` are chunk types in `word 2 of x` and ordinary variables in `put word into line`.
- Strings are double-quoted, on one line, with no escapes. Use constants for special characters.
- Comments: `--` (the canonical form) and `#` to end of line, `//` as an equivalent of `--` (LEX-11), and `/* ... */` inside a line or across lines; an unclosed one is incomplete input (LEX-9, built 2026-11-29).
- A line ending in `\` continues, as in LiveCode and OpenXTalk, like `¬` (LEX-10, 2026-11-29).
- A **newline or a semicolon ends a statement** (outside strings and comments). `¬` at the end of a line continues it. So `repeat 3 times; put "hi"; end repeat` is valid.
- Numbers: decimal, optional fraction; no exponent notation.

**Values**

- **A value is text or an array (VAL-10, built 2026-11-28).** Most of the engine works on text: numbers are parsed when needed and formatted back with up to ten decimals, trailing zeros dropped; booleans are the strings `true` and `false`. An **array** (`value.rs`) maps text keys to values, nested freely (VAL-11). Keys ignore case and keep their first spelling, and come back in natural order: whole-number keys first by value (so a sequence of 11 walks 1, 2, ..., 10, 11), then the rest alphabetically without regard to case; a number not written the usual way (`01`, `1.0`) is a text key (both rules Provisional). **An array where text is expected is empty**, as in LiveCode (VAL-12): `put tArray & "x"` shows `x`, and built-in functions see empty text. Arrays are values, not shared objects: copies are independent (VAL-13), and cheap, because the entries sit behind an `Rc` that is copied only when changed. A numbered list is an array with keys 1, 2, 3, ... (VAL-14). Whole values (arrays included) pass through `put ... into` a variable, `get`/`it`, globals, handler parameters, `return`, and `the result`; `put ... before/after` makes text. Hosts can set and read variables with `Interpreter::set_variable` and `Interpreter::variable` (VAL-15); `:vars` shows an array as "(an array of N entries)". Rule IDs are provisional; check them against the spec document.
- **Array syntax (built 2026-11-28, step 2 of 5).** `a["k"]`, `a["k"]["j"]`, `a[i + 1]`: each key is any expression, and its text is the key, so `a[1]` and `a["1"]` are one element (ARR-1). Reading a missing element, or an element of text, gives empty. `put v into a["k"]` stores, turning the variable and every array on the way into arrays where they are not (ARR-2); `before`/`after` join text to the element; `add`, `subtract`, `multiply`, `divide`, and chunks (`put "x" into word 2 of a["k"]`, `delete word 1 of a["k"]`) work on elements. `delete variable a["k"]` (or `delete a["k"]`) removes an element, nested ones too; `delete variable a` unsets the variable (ARR-3). `the keys of a` gives the keys one per line, sorted without regard to case; empty for text (ARR-4). `the number of elements in a` (or `of a`) (ARR-5). `x is an array`, `x is not an array`, also `is a array` (ARR-6). `repeat for each key k in a` and `repeat for each element e in a` walk a snapshot taken when the loop starts, so changing the array inside the loop does not change the walk; `next repeat` and `exit repeat` work; text has no elements, so the loop runs zero times (ARR-7). Storing into an element changes the array in place (the variable is taken out, changed, and put back, so `Rc::make_mut` finds one owner and copies nothing). `[` and `]` are now tokens. Not yet: `keys(a)` as a function, `repeat for each line|word|item|char` of text, `delete local`/`delete global`.
- **Literals (built 2026-11-28, step 3 of 5), following LiveCode Script 10+.** `{"name": "Ada", "age": 36}` makes an array (ARR-8); `["red", "green", "blue"]` makes one with keys 1, 2, 3 (ARR-9). Keys and values are any expressions (`{tPrefix & "me": n * 2}`); a key's text is its key, so `{1: "a"}` gives `a[1]` and `a["1"]`; a key given twice keeps its last value; `{}` and `[]` are empty arrays; literals nest; `put` of a literal replaces the whole variable. A literal may span lines and end with a comma, and an unfinished one is incomplete input, so the prompt asks for more lines. A `{...}` literal can be a space-style argument; a `[...]` right after a word is a subscript, so pass a list literal with commas or in parentheses. Subscripts apply to variables only (`put f()[2]` is an error; put the result into a variable first), as in LiveCode. `{`, `}`, and `:` are now tokens. Not yet: literals in script-level constant declarations.
- **Remaining array steps:** (4) `split` and `combine` (**built 2026-11-28**): `split v by|using|with d` cuts text at each `d` into elements 1, 2, ... (a delimiter at the very end makes no empty last element; empty pieces in the middle stay); `split v by d1 and d2` cuts each piece at its first `d2` into a key and a value (a piece without one is a key with an empty value) (ARR-10); `combine` reverses both, joining in key order; a value that is not an array is left unchanged; empty delimiters are an error (ARR-11). They work on variables and elements, and are commands only when `by`/`using`/`with` follows the container, so handlers named `split` and `combine` still work. Details follow LiveCode as remembered; check against OXT's documentation. (5) arrays in properties and stack files (**built 2026-11-28**): a custom property can hold an array (`set the myData of button 1 to tArray`, read back whole); built-in properties (`rect`, `name`, `visible`, `label`, `script`, and the rest of a kind's prototype) stay text, and setting one to an array is an error (PRP-3); **a script is plain text only** (maintainer, 2026-11-28): setting `the script` to an array, or later to binary data, is an error, whether directly or through `set the properties of`, and the old script stays (PRP-4); `the properties of` and `set the properties of` carry array properties; `.xtstack.html` writes an array property as prettified JSON in `<xt-prop name="..." type="array">` inside the part's element, which reads back exactly (SFH-7). Still to do for OXT: typed values in OXT import and export and OXT typed values (codes 11 to 13 in the format PDF). **Literals (maintainer's notes, 2026-11-28): follow LiveCode Script (LiveCode 10+), not LCB.** `{"name": "Alice", "active": true}` makes an associative array; `["red", "green", "blue"]` makes a sequence, which is still an associative array, with keys 1, 2, 3; the two nest freely (`{"ports": [80, 443], "meta": {"version": 2}}`); numeric keys become text; putting a literal into a variable replaces the whole variable. LCB's separate List type is not adopted: one xTalk language, one kind of array. Pre-10 LiveCode and OpenXTalk have no literals, so a dialect profile (5.12) for them would leave them out. Open: whether literals may be used as script-level constants (LiveCode 10 allows it); what an array gives for comparison (`=`); OpenXTalk Beyond's own array features (ask the maintainer for its documentation).
- A variable never assigned **evaluates to its own name** (classic HyperTalk), so `put banana` shows `banana`.
- Constants (case-insensitive, **cannot be assigned**, take precedence over variables): `empty`, `true`, `false`, `pi`, `space`, `tab`, `comma`, `colon`, `slash`, `backslash`, `quote`, `return`, `cr`, `linefeed`, `lf` (all one newline, a line feed, not a carriage return, to match OpenXTalk and xBuilder), `crlf`, `formfeed` (12), `eof` (4), `null` (0). Planned: `up`, `down`, `zero` to `ten`.

**Operators (loosest to tightest)**: `or`; `and`; `=`, `<>`, `is`, `is not`, `is [not] among the items|words|lines|chars of` (OPR-3), and the checks `is [not] a number | integer | point | rect | boolean | color` and `is [not] an array` (TYP-1); `<`, `>`, `<=`, `>=`, `contains`, `begins with`, `ends with` (OPR-2), `is in`, `is not in`; `&`, `&&` (adds a space); `+`, `-`; `*`, `/`, `div`, `mod`; `^` (OPR-1); unary `-` and `not`. `and` and `or` evaluate both sides. Comparison is numeric when both sides are numbers, otherwise case-insensitive text. Word operators are recognized only in operator position.

**Chunk expressions**

- Types: `char`/`character`, `word`, `item`, `line`, plural forms accepted. Ordinals: `first` to `tenth`, `last`, `mid`/`middle` (piece n/2 + 1), `any`. Numbered, expression-indexed (`word i + 1 of x`), ranges (`word 2 to 4 of x`), nested (`word 3 of line 2 of x`). `of`, `in`, `from` are interchangeable. A chunk binds to the nearest operand: `first word of "a b" & "!"` is `(first word of "a b") & "!"`.
- Counts: `the number of words in x` (the `the` is optional).
- Write with `put ... into|before|after <chunk> of <variable or field>`. Beyond the end, items and lines pad with delimiters, words and characters raise an error. `delete <chunk> of ...` removes the chunk plus one delimiter (the following one, or the preceding one for the last chunk). **Reading a chunk that is out of range now raises a `Chunk expression out of range` error** (the maintainer's change, commit `4835f21`; it used to give empty text, which is the lenient behavior, see 5.7). Empty text has no chunks. Characters are Unicode code points.
- `the itemDelimiter` is global, settable, may be several characters, must not be empty.

**Handlers and calls**

- `on name params ... end name` (commands) and `function name params ... end name` (values). Parameters may be separated by spaces, commas, or both.
- Two call styles, a call may not mix them: **comma style** (`setup x + 1, "go"`, each argument a full expression) and **space style** (`setup x "go" (y + 1)`, each argument one token or a parenthesized expression). Function calls need no space before the parenthesis (`double(21)`).
- Missing arguments are empty, extra ones are ignored. `return` in a command handler sets `the result`.
- Nesting limit 1000. Handler names may be any word.
- `exit to top` stops everything (`exit to HyperCard` is accepted as an alias).
- `wait n [ticks|seconds]` (ticks by default; `tick`, `second`, `secs`, `sec` accepted), `wait until cond`, `wait while cond`, each optionally followed by LiveCode's `with messages`, which changes nothing here (CTL-10). The handler pauses, the host keeps running.

**Other rules worth knowing**

- `the NAME of X` resolves to a built-in function if one exists (`the length of x`), otherwise an object property. Parenthesized `name(args)` always calls.
- User handlers override built-in functions of the same name.
- `answer`/`ask` are host calls; the default host picks the first button and the default text. The dialog forms (`answer file`, `ask file`, `answer folder`, `answer color`, `answer effect`, `answer record`) go through `Host::choose` (5.16).
- `try ... catch e ... end try` catches runtime errors (not syntax errors). `throw "message"` raises one.
- `shell(cmd)` blocks the host and returns standard output (CRLF changed to LF, trailing newlines kept), setting `the result` to the exit status. Standard error is discarded; add `2>&1` to see it. Commands get no standard input. `do <cmd> as <shell>` with `shell`, `sh`, `bash`, `zsh`, `dash`, `ksh`, `fish`, `csh`, `tcsh`, `powershell`, `pwsh`, `cmd`, or `applescript` (through `osascript`, macOS only, 2026-11-29) pauses only the script, puts output in `it` and the exit status in `the result`. **Shell access is denied unless the host allows it.** The prompt allows it; `xt run file.xt` needs `--allow-shell`.

**Synonyms** are data tables mapping aliases to canonical terms (`bkgnd`/`bg` to `background`, `cd`, `btn`, `fld`, `msg`, `prev`, `hilite`, `colors`/`colours`, `secs`, and so on). Built for properties (PRP-8): the color synonyms (`textColor`, `foregroundColor`, `backgroundColor`, `highlightColor`, `colour` spellings) and `highlight` for `hilite`. Planned: a load-time check that aliases never collide.

---

## 8. The object model (summary of the Part Prototype Table)

> **Direction change, mostly built.** The kinds' properties below come from the standard library's `stdlib/parts.xt` (`part ... end part`, PRT-10, 5.10); the kind words themselves are still engine-level. The standard set will also gain a generic `part` kind (synonyms `widget` and `control`) and resource kinds (`file`, `url`, `audioClip`, `videoClip`), see 5.13.

- **Kinds**: stack, background, card, group, button, field, scrollbar, image, graphic, the generic `part`, and the resource kinds `audioClip` and `videoClip`. A stack holds backgrounds, cards, and clips; a card uses one background; cards, backgrounds, and groups hold groups and controls. Planned: `player` and `browser` (5.19).
- **Generic `part`** (`widget` and `control` are synonyms): a reference of kind `part` matches any control (group, button, field, scrollbar, image, graphic, or a plain part), so `part 2` is the second control of the card in creation order and `the number of controls` counts them all. The object found keeps its own kind: `put part 1` gives `button id 4`. `create part` makes a plain part with a rect. Provisional rule ID OBJ-13 (check against the spec document).
- **Clips**: `create audioClip "beep"` and `create videoClip` make a clip in the current stack (or `in stack ...`). Clips have no rect and are not drawn; their message path is the clip, then the stack. Properties so far: `loudness` (audio, 100), `frameRate` (0) and `scale` (1) (video); the clip data waits for stack files. Provisional rule ID OBJ-14.
- **Ids are numbered per stack (OBJ-15, built 2026-11-27).** A stack's own id is unique in the whole engine; every other object has an id unique within its stack, counting from 1 (a new stack's background is 1, its card 2), never reused, and kept when the stack is saved and opened again. A reference names the stack: `button id 3 of stack id 1` (OBJ-16); the short `button id 3` means the current stack, and `button id 3 of stack "Demo"` looks in that stack. Every object also has a **number** (position among same-kind siblings, in creation order, which is also front-to-back order); an optional **name** (not unique; first match wins, case-insensitive). A reference as a value is the text `button id 12 of stack id 1`. A **field** in a value position gives its text, and in an object position (after `of`, `to`, `me`) it gives the reference. A field is a **container** (can be put into, chunked, `add`ed to, `delete`d from). No other kind is.
- A new engine starts with one stack named Untitled, one background, one card. `create stack` and `create card` make the new one current.
- **Properties**: common `name`, `id`, `number`, `owner` (read-only), `script`. Parts with a rect have `rect`, `left`, `top`, `right`, `bottom`, `width`, `height`, `loc` (setting an edge moves the part; setting width/height resizes it keeping the top left). Per-kind defaults are in `objects.rs` and the Part Prototype Table. Boolean properties accept only `true`/`false`. Reading an unset property gives empty text; setting an unknown property creates a custom property.
- **LiveCode forms from real stacks (2026-11-29):** a bare word names an object, `stack revTools` (a variable's value, or the word itself) (OBJ-19); `there is a|no <object>` (OBJ-20); `answer warning|information|question|error ...` reads the icon word and sets it aside (DLG-5); `answer file ... with type "JSON Files|json|JSON"`, repeatable, taking the extensions from the middle field (DLG-4); `set ... to a, b, c` joins a comma list (SET-1); a bare `repeat` repeats forever (CTL-11); `len` is `length` (FN-1). Imported widgets keep `widgetKind` and `widgetState` (OXT-7).
- **More LiveCode forms from the collection survey (2026-11-29):** `set` without `the` (`set lockCursor to true`) (SET-2); `itemDel` for `itemDelimiter` (PRP-9); `the cursor` and `the lockCursor`, remembered only (SET-3); `exit to MetaCard|Revolution|LiveCode` (CTL-12); `then` on the line after `if` (CTL-13); empty arguments `f(,,x)` (HND-14); comma lists in `put` and `return`; `grp` and `img`; an object named by a `the` expression; `the selectedText|selectedChunk|selectedLine of field x` (SEL-4); `create widget "x" as "kind"` (OXT-9); `dispatch [function] msg [to obj] [with a, b]`, putting handled or unhandled in `it` (DSP-1). Across about 300 real stacks, scripts that don't compile went from 679 to 398. Then: `is [not] within <rect>` (OPR-4); `f (x)` with a space before the parenthesis, outside space-style arguments (HND-15); `on` as a preposition (`the number of buttons on this card`) (CHK-11); a known property or function without `the` (`loc of me`, `number of words of x`) (EXP-7); `cd fld` and `bg btn` (OBJ-21); `ask password [clear]` (DLG-6). Down to 287. Then: `the p["k"] of obj`, read and set, for array custom properties (PRP-10); `there is a file|folder x`, through `Host::path_exists` (`xt` checks the disk; a page knows none) (URL-4); `grc`; `(a, b)` as one value; dotted names such as `Lib.greet` (LEX-12); `go invisible|visible` (GO-2); `and` between `answer` buttons and `as sheet` (DLG-7). Down to 240. Then (survey of 345 files, 632 scripts failing to 557): `@pVar` reference parameters, copied in and back out when the handler returns (HND-16); `setHome -100,50`, a negative first argument (HND-17); `try` without `catch`, and `finally` (CTL-14, Provisional: `exit`, `return`, or an error in the catch skip `finally`); `repeat with ... step n` (CTL-15); negative chunk numbers, `line -1` the last (CHK-12); `create invisible` (OBJ-22); `delete global|local` (ARR-3); `select before|after <field>`; `focus [on] <field>|nothing` (SEL-5; no keyboard focus kept for other kinds); `the fontNames` in the standard library, from the host or a generic list (FNT-1). Then 557 to 501: `the (expression)` (EXP-8); `the enabled grp "x"`, a property with its object and no `of` (EXP-9); `do tJS in widget "x"` with no `as` (JS-2); `show|hide ... with [visual effect] ...`, the effect set aside for now (VFX-4); `as sheet` after `ask`, the dialog forms, and `open stack` (DLG-7); `split ... as set` (ARR-12); `put ... into|before|after the selection` (also `the selectedText`, `the selectedChunk`) (SEL-6); `create folder`, through the new `Host::create_folder` (`xt` makes it with the folders above it; the default can't), with a file's permission (URL-5). Then 501 to 412: a block `if` closed by a one-line `else <statement>` with no `end if` (CTL-16); `visual effect barn` for `barn door`, `lock screen for visual effect ...` set aside (VFX-5); `select line -1`; `start|stop editing <group>`, set aside (EDT-1); `ask question ...`, `titled <title>` after `answer` and `ask` (DLG-5, DLG-8); `set the "name" of ...` and `set p["k"] of ...` without `the` (SET-4); `delete tObj` deletes the object the variable refers to (OBJ-23; was a syntax error) and `delete [the selection]` (SEL-6); `a[i, j]` as the key `i,j` (ARR-13); `return x for error|value`, read as plain `return` (HND-18, Provisional); `trueWord` read as `word` (CHK-13, Provisional); `the long seconds` (DAT-7); `$HOME`, an environment variable through `Host::env_var` (`xt` reads the process's; elsewhere empty) (ENV-1); `exit "handler"`. **`move` (MOV-1):** `move <object> [from p] to <points> | relative dx,dy [in <time>] [without waiting]` is read by the parser and done by the standard library's `xtMove` (`stdlib/move.xt`, in xTalk), which sets the loc about thirty times a second, waiting between steps or, without waiting, sending each step later; with no time, 200 pixels a second (Provisional). While parsing the object of `move`, `from` doesn't name an owner. Fixed on the way: `stdlib::kinds()` read every library module, and a module that the parser checks for properties without `the` (EXP-7) made startup wait on itself; it now reads only `parts.xt`. Dictionary entries may list `helpers:`, the library helper handlers they cover.
- **Drag and drop (built 2026-11-29, DRG-1, DRG-2), names as remembered from LiveCode:** `the dragData` (an array by type: `text`, `files` one per line, `html`), read whole or as `the dragData["files"]`, and settable, also by key (`the NAME[key]` for a global array property); `the acceptDrop`, `the dragAction` (`copy`, `move`, `link`, `none`), `the dragSource`, `the dragDestination` (DRG-1). A backend calls `Interpreter::set_drag` (data, destination), sends `dragEnter`, reads `drag_state` (accepted, action), sends `dragMove`, `dragLeave`, and on a drop `dragDrop`, then `end_drag`; a field accepts dropped text unless a handler says otherwise; dropped files count as chosen by the person (URL-3) (DRG-2). The web page does this for files and text dropped from outside, reading dropped files into its file list; a browser shows only the kinds of data during the drag, so the contents arrive at the drop. WebAssembly `xt_drag`, `XtEngine.drag`. Not yet: drags that start inside the stack (`dragStart`, `dragEnd`), native backends.
- **Libraries and tools (2026-11-29):** `start using stack "Lib"` / `stop using stack` put a stack's handlers in the message path after the objects, most recent first, with `me` the library, sending `libraryStack` and `releaseStack`; `the stacksInUse` (LIB-7). `choose <name> tool` and `the tool`, only remembered for now (TL-1). Long operator chains compile without recursion (CMP-1).
- **References**: `card 3`, `button "OK"`, `card id 12`, `first card`, `last button`, `next card`, `previous card`, `any card`, `this card`/`this stack`/`this background`, `button 1 of card 2`, `me`, `the target`, a variable holding a reference. A name or number that is not a literal needs parentheses: `button (tName)`. `me` is effectively reserved.
- **Counts**: `the number of cards`, `the number of buttons of card 2`.
- **Moving a group moves its parts (OBJ-18, built 2026-11-29):** when a group's left or top changes (through `rect`, `loc`, `left`, `top`, ...), every part inside it, nested groups' parts too, moves by the same amount; resizing a group moves nothing. As remembered from HyperCard and LiveCode; check.
- **By name, controls are found in groups and the background (OBJ-17, built 2026-11-28):** `button "x"` (any control kind) looks first at the card's own parts, then inside its groups and on its background and in the background's groups, nearest first, as LiveCode does as remembered. Numbers (`button 2`) and counts still mean the card's own parts.
- **Commands**: `create button "OK" [in card 2]` (reference in `it`), `delete button 1` (cannot delete the last card, the last stack, or a background cards use), `go [to] card 2 | next | previous | first | last | stack "x"` (sends `closeCard` then `openCard`), `send <message> to <object>` (waits for the handler), `pass <message>`, `show`/`hide`, `set the <prop> of <object> to <value>`.
- **Scripts**: `set the script of <object> to "<handlers>"` compiles at once, handlers only, errors reported at the `set`. Script text can use `;` as newline. Quotes inside a script string need the `quote` constant, which is clumsy (a better syntax is planned).
- **Message path** (objects only): control, groups, card, the card's background, stack, then engine-level handlers. The target design inserts user libraries and the standard library (section 5.3). Unhandled system messages (`mouseUp`, `openCard`, ...) are ignored; other unhandled messages are errors. `me` is the object whose script is running; `the target` is the object the message was first sent to.
- **Presentation roles** for backends: stack = Window, card = Viewport, group = Container, button = PushButton/Checkbox/RadioButton/PopupMenu by style, field = TextField/TextArea, scrollbar = ScrollBar, image = Image, graphic = Shape; background has none. Backends register native widgets per role; missing roles fall back to drawn widgets. Planned: player = MediaPlayer, browser = WebView (5.19).

---

## 9. Open questions and decisions log

**Open (also tracked in the Dialect Spec)**

1. ~~Associativity of `^`; whether `not` binds as tightly as unary minus.~~ **Decided (2026-11-29), following HyperTalk's precedence table:** `^` binds tighter than `*` and looser than unary minus and `not` (so `-2^2` is 4), and runs left to right like every xTalk operator (`2^3^2` is 64); `not` binds as tightly as unary minus. **Compatibility (maintainer asked, 2026-11-29):** `^` is the power operator in HyperTalk, SuperTalk, LiveCode, and OpenXTalk, and this precedence is HyperTalk's published table; whether LiveCode chains `^` left to right is to check against OXT's documentation. LiveCode's related math functions `exp2`, `exp10`, `log2`, and `log10` (as remembered; there is no `pow()`) are built (NUM-2).
2. Number formatting for very large and very small values, and exponent notation (open). **`the numberFormat` is built (NUM-1, 2026-11-29):** a pattern of zeros and `#` signs, per handler (each starts at the default; `do` shares its handler's), shaping only computed numbers. **Decided:** our default is `0.##########` (up to ten decimals), not HyperCard's and LiveCode's `0.######`, because values are text here, as in HyperCard, and a six-decimal default makes chained arithmetic lose precision (`1/3 * 3` gives `0.999999`; LiveCode avoids this by keeping numbers as numbers). Revisit if values ever hold numbers directly.
3. ~~`//` as a comment form.~~ **Decided (maintainer, 2026-11-29):** `//` is a single-line comment equivalent to `--`, because historical LiveCode scripts use it (LEX-11); `--` stays the canonical form, as in HyperCard, in docs, tools, and examples. Block comments `/* */` are built (LEX-9).
4. Whether a user handler may shadow a built-in command.
5. Boolean strictness; case-sensitive comparison design.
6. Missing properties: empty (current) or error.
7. Whether argument styles may ever be mixed in one call.
8. Alias policy for dialect profiles.
9. ~~Dates and times: time zones and formats.~~ **Decided (2026-11-29):** LiveCode's English formats as remembered (DAT-1); the host gives the local UTC offset (`Host::utc_offset`), the current one for every date, so dates across a daylight-saving change may be an hour off (to improve); two-digit years up to 35 are 20xx (DAT-4). Still open: system (localized) date formats, `the centuryCutoff`, and Windows time zones in `xt`.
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

**Decided in the conversation (do not reopen without asking)**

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

**B4. Standard kinds** (with B2): define the generic `part` kind with synonyms `widget` and `control`, the resource kinds `file`, `url`, `audioClip`, and `videoClip`, and the existing visual kinds, all through `part ... end part` in the standard library. Resource kinds come with the permission layer. Then the `player` and `browser` parts (5.19), headless first (properties only), with their HTML5 backend elements (`<video>`/`<audio>`, a sandboxed `<iframe>`) next.

**C. Standard library content**: system information (`systemVersion`, `sysAppearance`/`systemAppearance`, `screenRect`, `processor`, ...), moving non-essential built-ins out of the engine, documented metadata per handler.

**D. Toolkit trait and first GUI**: `WidgetFactory` per presentation role, property binding table, synchronous `measure`, headless backend plus a drawn backend (`winit` with `tiny-skia`, or `egui`), pointer and key events turned into messages (`mouseUp`, ...), async `answer`/`ask` for GUI hosts.

**E. Authoring and messaging**: a block syntax for object scripts (for example `on mouseUp in button "Greet"` or a multi-line script literal), `getProp`/`setProp`, scripted `part ... end part` definitions, timers (`send ... in n seconds`), arguments on `send`, plain `do` and `value()`.

**F. Platform**: stack files (zip container plus unpacked text form), substacks, extension manifest and C ABI, `libloading` and `libffi` externals, `do ... as` for JavaScript/Lua/AppleScript, the fused-executable packager, WASM and iOS static registration, legacy import (Mac file and resource readers, HyperCard stack importer with WOBA, optional 68K XCMD emulation).

**G. Interoperability and stack formats**: (PDF received) design the capability matrix and loss report; write importers and exporters for the OpenXTalk and LiveCode formats first, then HyperCard (including the legacy import work in F) and the other dialects in the priority order of 5.12; package each dialect as a profile.

**H. Console targets (Wii, then Wii U)**: after B3. Confirm the toolchain recipe (nightly, `-Zbuild-std`, custom target, devkitPPC, `elf2dol`); get `Hello World` running as a `.dol` in an emulator; build the console backend (drawn widgets, controller input); add the Homebrew Channel metadata; add a CI job. Then decide whether the Wii U needs its own native build.

---

## 11. Planned designs (not built; keep for reference)

**Scripted parts**

```
part "Counter" extends "group"
  property count default 0
  property step  default 1

  getprop doubled
    return my count * 2
  end doubled

  setprop count to pValue
    if pValue < 0 then throw "count must be >= 0"
    store pValue in my count
    send countChanged to me
  end setprop

  contains
    button "inc" at 10,10 size 40,24
    field  "display" at 60,10 size 80,24
  end contains

  on mouseUp in "inc"
    add my step to my count
  end mouseUp
end part
```

Features to design: inheritance and mixins, visibility, declared events, property schemas with types and observers, composition from primitives, an optional `presentation native pushButton fallback drawn` line. Scripted and native-backed parts must share one object model.

**Extension package** (`extension.toml`): name, version, license, ABI version, kinds (`native`, `wasm`, `script`), per-platform binaries, declared permissions, and exports (commands, functions, parts, languages). Native extensions initialize through `xt_ext_init(host: *const HostApi)` and register commands, functions, part kinds, and script languages by value-passing across a small stable C ABI. WASM via `wasmi` (interpreting, for platforms without JIT). Static registration for iOS and WASM.

**Foreign calls**: `external function sqrt(double) returns double in "libm"`, with structs, out-parameters, buffers, callbacks, varargs, and calling conventions to design. A permission layer must gate all of it.

**Script languages** register through a `ScriptLanguage` trait (`eval(code, bindings) -> Result<Value>`); candidates: QuickJS (`rquickjs`, MIT), Lua (`mlua` with vendored Lua, MIT), Rhai, AppleScript/JXA via `osascript`, PowerShell. Blocking foreign calls run on a worker thread with an asynchronous form.

**Toolkit trait sketch**

```rust
pub trait WidgetFactory {
    fn roles(&self) -> &[Role];                       // PushButton, Checkbox, TextField, Window, ...
    fn create(&mut self, role: Role, ctx: &PartCtx) -> Box<dyn NativeWidget>;
}
pub trait NativeWidget {
    fn apply(&mut self, changes: &[PropChange]);       // engine -> widget
    fn measure(&self, q: &MeasureQuery) -> Size;       // synchronous text metrics
}
// widget -> engine: UiEvent { target: ObjId, kind: MouseUp | KeyDown | TextChanged | ... }
```

Mixing native and drawn content is hard on every toolkit; text fields should prefer drawn text for xTalk behavior (chunk selection, styled runs, formatted heights). macOS and iOS require UI on the main thread, which the suspendable VM already supports.

**Packager**: `xt build --target <triple>` copies a prebuilt per-platform runtime and appends a payload (bytecode, assets, manifest). CI publishes runtimes as release artifacts. Native packaging (.app, MSIX, AppImage) wraps the output. WASM and iOS cannot `dlopen` and need static extension registration.

**Stack file**: a zip archive with one entry per stack and binary assets as separate entries, lazy loading of substacks, plus an unpacked directory form with plain-text scripts for version control, and a converter between them. The same loader reads a packaged app's payload.

**Legacy import**: Mac file and resource readers (MacBinary, BinHex, AppleDouble, resource forks, compressed resources, MacRoman and Mac Japanese to UTF-8); a HyperCard stack importer with WOBA bitmap decoding (Pierre Lorenzi's HyperCardPreview, MIT, documents the format); optional 68K XCMD/XFCN execution in an emulator using an XCmd callback table mapped onto the extension host API. Keep each importer in its own crate so the core never depends on them.

---

## 12. Build, test, and conventions

```
cargo build --workspace
cargo test  --workspace            # shell tests run only on Unix
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p xt-cli                 # the prompt
cargo run -p xt-cli -- run examples/chunks.xt
cargo run -p xt-cli -- run --allow-shell examples/sysinfo.xt

# WebAssembly (needs rustup targets wasm32-unknown-unknown and wasm32-wasip1, and Node.js)
cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
node --test crates/xt-wasm/js/test.mjs
node --test web/test.mjs
cargo test -p xt-core -p xt-stackfile -p xt-wasm --target wasm32-wasip1
node tools/serve.mjs                # then open http://127.0.0.1:8000/web/
node tools/bundle.mjs               # one file that runs from disk: target/web/librextalk.html
node --test web/bundle.test.mjs
node --test web/backend.test.mjs
node --test web/browser.test.mjs   # real clicks in headless Chrome (skipped without Chrome)
cargo test -p xt-core --test dictionary   # the dictionary: headers, coverage, examples (DIC-1 to DIC-3)
node tools/dictionary.mjs           # the dictionary page: target/web/dictionary.html
node --test web/dictionary.test.mjs
```

- Tests are whole-script tests in `crates/xt-core/src/tests.rs`, using a `Capture` host that records messages, sleeps, prompts, and scripted answers. Wait tests do not really sleep. A `Silent` host checks the default-deny shell rule. Add a test for every rule.
- Style: plain Rust, owned `String`s and `Vec`s where it keeps the code simple, no `unsafe`, no `unwrap` in library code except where an invariant is documented. Comments explain why. Spec rule IDs (`CHK-4`, `HND-12`) appear in comments where a rule is implemented.
- Errors are `XtError` with a human message. Syntax errors carry line and column and the CLI prints the source line with a caret.
- Do not add dependencies to `xt-core` without discussion. The CLI depends on `rustyline` (MIT); `xt-compress` on `miniz_oxide` (MIT OR Zlib OR Apache-2.0) and its `adler2`. `deny.toml` lists every third-party crate by name and version (`[bans] allow`): add new ones there, with their licenses in a comment.
- When behavior changes, update the spec document, the tests, `README.md`, the examples, and **the dictionary** (`docs/dictionary/`) together. New syntax needs a dictionary entry, or `cargo test` fails (DIC-2).

**Known fragile spots to check first if compilation fails**: nested constant tables and lifetimes in `parser.rs` (`LEVELS`), the `Base<'_>` and borrowed `&ChunkSel` lists in `compile.rs` (`flatten_target`), borrow-checker interactions in `interp.rs` (`try_catch`, `call`, `find_object`, `pass_message`, the `DoShell` polling), the `try_parse_object` and `try_parse_chunk` backtracking in `parser.rs`, and the `rustyline` version in `crates/xt-cli/Cargo.toml` (written as `"18"`; run `cargo add rustyline` if the API moved).

---

## 13. Glossary

- **Chunk**: a character, word, item, or line of a string.
- **Container**: something a script can put text into: a variable, a field, or a chunk of one.
- **Message path**: the ordered list of places a message looks for a handler.
- **Engine-level handlers**: handlers defined in loose scripts with `on name` (today the last stop before the built-ins; in the target design they move to the user-library layer).
- **Host**: whatever embeds the engine (terminal, GUI app, test harness).
- **Part**: any object a script can create: stack, background, card, group, button, field, scrollbar, image, graphic.
- **Presentation role**: what a toolkit must draw for a part kind (PushButton, TextField, ...).
- **Standard Library (xTalk Standard Library)**: the special layer just before the engine, holding handlers (xTalk or native) that behave like core syntax.
- **Strict mode / lenient mode**: the two proposed interpreter modes (5.7). Strict raises errors; lenient follows HyperCard and avoids them.
- **Reserved error**: the error reported when a script defines a name that conflicts with the core language or a protected standard-library name.
- **Dynamically reserved word**: a name reserved because a loaded standard-library module declared it protected.
- **Syntax declaration**: an xTalk-source declaration that adds grammar, such as a command pattern, mapped to a handler (5.9).
- **Dialect profile**: a bundle of aliases, syntax declarations, and library modules that makes the engine understand another xTalk's syntax (5.12).
- **Bytecode cache**: stored compiled scripts that the engine may use instead of recompiling, and must regenerate when the source changes (5.11).
- **Resource object**: a part that holds or reaches data and has no presentation role, such as `file`, `url`, `audioClip`, or `videoClip` (5.13).
- **Generic `part`**: the most general object kind. `widget` and `control` are synonyms for it (5.13).
- **`the platform` / `the processor` / `the environment`**: core forms that report what the engine was built for and runs on (5.14).
- **`.dol`**: the executable format of Nintendo Wii homebrew (5.15).
- **`no_std`**: Rust without the standard library, using only `core` and `alloc`; required for the Wii target and good for reducibility.
