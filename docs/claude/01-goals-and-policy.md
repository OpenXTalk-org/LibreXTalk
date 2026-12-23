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
10. **HyperCard 1.0 is the baseline xTalk** (maintainer, 2026-12-11): every later dialect took HyperTalk as its model, so what HyperCard 1.0 did, as its 1987 User's Guide documents it, is the base level that libreXTalk supports; where a later dialect differs, OpenXTalk comes first.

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
| R5 | Substacks (resource-fork-like containers for graphics, sounds, dialogs) and an extension package format. | Substacks built (SUB-1 to SUB-3); extension format planned |
| R6 | `do <script> as <language>` for foreign languages (JavaScript, Lua, AppleScript, shells). Shells are done; JavaScript in the page is done (JS-1). JavaScript runs in the hosting page in the browser, and `do ... as javascript in control <browser part>` runs it inside a browser part (5.19). | Partly done |
| R7 | A fused-executable packager for many targets. | Web standalones (STA-1, STA-2) and native web-view apps (STA-3) built; native UI kits later |
| R8 | Legacy import: HyperCard stacks, resources, WOBA bitmaps, and optionally 68K XCMD/XFCN through emulation. | Started 2026-12-05: HyperCard 2.x stacks open (MHC); pictures, resources, and XCMDs later |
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

Sections 3 (working with the maintainer) and 4 (clean-room and licensing policy) are in `CLAUDE.md`.
