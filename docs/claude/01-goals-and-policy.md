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

