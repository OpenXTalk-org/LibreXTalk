# Clean-room record

libreXTalk is a clean-room implementation: it is written from published documentation, books, and the observed behaviour of running software, never from the source code of other xTalk engines. This file records the rules and every source the project has used, so anyone can check where an idea came from.

## Rules

1. Work from published documentation, books, and observed behaviour of running software. Record the test, product, version, and date for any observed behaviour relied on.
2. **Never read LiveCode's engine source (GPL), or any other GPL engine source** (for example ViperCard), for this project. Reading public *documentation* is fine; copying its text is not.
3. Apple's HyperCard runtime resources (icons, sounds, cursors, patterns) are not ours. Make original or permissively licensed defaults.
4. Do not bundle ffmpeg (LGPL/GPL). Running a user-installed tool as a separate process is acceptable.
5. Every dependency must have a permissive license; `cargo deny` checks this in CI (`deny.toml`).
6. Do not use trademarked names (HyperCard, LiveCode) as product names. The product is libreXTalk.
7. Add a row below for every source reviewed, with its license, what was read, the date, and the use category: *port* (code copied, with its notices), *read for design*, or *docs only*.

## Sources

| Source | License / status | Use |
|---|---|---|
| LiveCode dictionary entries `binaryEncode.lcdoc` and `binaryDecode.lcdoc` (`docs/dictionary/function/` in the livecode/livecode repository, `develop` branch, read 2026-11-29) | Documentation files (the repository is GPL) | Docs only: the format letters and their documented behavior, for `crates/xt-core/src/binfmt.rs`. Not copied; no engine source read. The entry contradicts itself on how many variables a numeric entry with an amount fills; our choice is recorded as Provisional (BIN-11). |
| X11 color names (`rgb.txt`, X.Org) | X11/MIT license | Docs only: the names and 8-bit values in `crates/xt-core/src/color.rs`, written from memory of the list (facts, not copied text); MetaCard's color names come from it. To check value by value against the file. 2026-11-29. |
| `HyperTalk.g4` in antlr/grammars-v4 | MIT, copyright 2017 Matt DeFano (file header) | Read for design: precedence order, chunk forms, command list. Not copied. Note: it treats most keywords as reserved, is ASCII-only for identifiers, and is case-sensitive, so it is a checklist, not a lexer spec. |
| HyperTalk BNF on jaedworks.com (Appendix D of *HyperTalk 2.2: The Book*) | No license stated. Book content. | Docs only. Cross-check syntax across HyperTalk 1.2.5 and 2.2. Has OCR typos. Do not copy lists into the repo. |
| Oracle Media Objects MediaTalk Reference (hypercard.org) | Copyright 1995 Oracle; posted for educational and historical purposes | Docs only. Ideas: tabular chunks, `member` chunks, explicit custom properties (`add property`), lifecycle and introspection, z-order commands, `exit to top`. |
| OpenXTalk and OpenXION syntax dictionaries (github.com/OpenXTalk-org) | Not yet read (pages are rendered by JavaScript, GitHub blocks automated fetch). License unchecked. OpenXTalk is based on LiveCode. | Docs only, after checking each repo's license. |
| OpenXION (kreativekorp, Java) | License unconfirmed | Docs only until verified. Good model for OO syntax. |
| HyperZebra (pgostation, Java) | MIT per its notice file and GitHub detection. Notice lists: WOBA decoder ported from Pierre Lorenzi's HyperCardPreview (MIT); other format work written from published descriptions; Apple's HyperCard 2.4.1 runtime is bundled in its download and is NOT MIT; ffmpeg and Tesseract run as separate processes. AI-assisted code. | Behavior reference; panels; resource and import ideas; possible later port of importers with notices. |
| HyperLab (JGalego, Rust, Tauri) | MIT | Reference: parser/runtime split, text-based stack directories. |
| WildCard (crgeee, Rust/WASM) | MIT | Reference interpreter to compare. |
| Stacksmith (uliwitness, C++) | zlib-style; submodules may differ | Reference: bytecode VM (Forge, Leonie). A port needs the zlib "modified version" marker. |
| Frost (keithadler, Python) | MIT | Ideas: capability/permission design, argument-list shell handling, differential testing of chunk expressions. |
| WyldCard (defano, Java) | MIT | HyperTalk semantic reference, HyperCard stack import. |
| ViperCard, LiveCode engine | GPL | **Do not use.** |
| `wry` 0.57.2 and `tao` 0.37.2 (Tauri project), with their 260 crates (`apps/xt-app/deny.toml`) | Permissive (MIT, Apache-2.0, Unicode-3.0, Zlib, BSD-3-Clause and similar), except `cssparser`, `cssparser-macros`, `selectors`, `dtoa-short`, and `option-ext`: **MPL-2.0** | **Dependency** of the native wrapper `xt-app` only (STA-3), not of the engine, `xt`, or the web builds. The MPL-2.0 crates are required by `wry` on every system and used unmodified; MPL-2.0 is file-level copyleft whose sources crates.io publishes. Allowed as a named, **temporary** exception by the maintainer, 2026-11-29, to revisit later (the way out: our own thin wrappers on permissive crates in place of `wry`); nothing else may be MPL. |
| `rfd` 0.17.2 (file dialogs) and `muda` 0.21.2 (menus), with the 9 crates they add (`apps/xt-app/deny.toml`) | Permissive (MIT, Apache-2.0, Zlib, 0BSD) | **Dependency** of the native wrapper `xt-app` only (STA-5, STA-6), and there only of `src/toolkit/` (TLK-1). |
| Executor (ctm) | MIT per HyperZebra's notice | Behavior reference only. |
| Observed: `tools/oxt-handlers.livecodescript` and `tools/oxt-handlers-2.livecodescript` run with `-ui` in OpenXTalk Beyond (build 2026.1119.2314, engine 9.7.1-BeyondEngine), macOS, 2026-12-03 | Their printed output | **Observation** (rule 1). Commands, functions, `getProp`, and `setProp` handlers have separate names; of two of the same kind, the first is used (HND-20, HND-21). |
| Observed: a script run in OpenXTalk Beyond (engine 9.7.1-BeyondEngine) that opens, closes, and switches between two stacks whose handlers write down each message, macOS, 2026-12-03 | Its printed output | **Observation** (rule 1). Which messages opening and closing stacks and cards sends, in what order, and to what (WIN-12); the same for backgrounds (WIN-13). Also a small stack it saved, with one group on three cards (`crates/xt-stackfile/tests/oxt/XtShared.oxtstack`). |
| Observed: `tools/oxt-private.livecodescript` and `tools/oxt-private-2.livecodescript` run with `-ui` in OpenXTalk Beyond (build 2026.1119.2314, engine 9.7.1-BeyondEngine), macOS, 2026-12-03 | Their printed output | **Observation** (rule 1). What can call a private handler (HND-19); each object using a behavior has its own script locals (VAR-5). |
| Observed: 28 more sample stacks made with `tools/oxt-samples-2.livecodescript` in OpenXTalk Beyond 0.2.8-dp.2, macOS, 2026-11-29 | Their bytes | **Observation** (rule 1). Button styles, menu modes, graphic styles and their data, field scrollbar bits; recorded in `docs/design/oxt-import.md` 3g. Six are test fixtures. |
| Observed: 41 sample stacks made with `tools/oxt-samples.livecodescript` in OpenXTalk Beyond 0.2.8-dp.2 (build 2026.1119.2314), macOS, 2026-11-29 | Their bytes, compared pairwise | **Observation** (rule 1). The per-kind flag bits and record details the format PDF names without numbering; recorded in `docs/design/oxt-import.md` 3a. Also observed while making them: OpenXTalk's `do` refuses `;` between statements, an unquoted `menu` begins a menu reference, and `put ... into` a variable holding a reference replaces the variable. |
| Observed: the first bytes of real stacks on the maintainer's Mac (two `.rev` files from the internet, the maintainer's own `.oxtstack`), 2026-11-29 | Their headers only, read by libreXTalk's reader | **Observation** (rule 1). Confirmed the header layout: the `.rev` files are format 5500. No content of the stacks used. |
| `The OXT stack file formats.pdf` (repo root) | Written by Seth Morrow (2026-11-19) from OpenXTalk Beyond's GPL engine source (commit d3434c1b). Maintainer-supplied. **Published with its author's agreement:** Seth Morrow sent it to the maintainer himself, and it is publicly posted on the OpenXTalk forums (openxtalk.org/forums/). Committed to this repository in `7900431` (2026-11-24). | **Docs only.** Defines the import and export targets (CLAUDE.md 5.12). Implement from the PDF; never read the source it cites; do not reuse its C++ function names. |
| X11 color list (`rgb.txt`), the source of the MetaCard color names | Believed X11/MIT (permissive); verify | Docs and data: the name-to-RGB table for the built-in color names (5.22). |
| ogc-rs and ogc-sys (rust-wii, Rust bindings to devkitPro's libogc) | MIT (ogc-rs). `no_std`, needs nightly Rust. | Candidate for the Wii backend (5.15). Check libogc's and devkitPro's own licenses before depending on them. |
| luma (rust-wii, "a Rust rewrite of libogc") | Not checked | Possible alternative to libogc bindings. |
| rust-wiiu book and `wut`/`wups` crates | Not checked | Candidate base for the Wii U target. Verify each crate's license and output format (5.15). |
| X11 color list (`rgb.txt`), the source of the MetaCard color names | Believed X11/MIT (permissive); verify before use | Data: the name-to-RGB table for the built-in color names (CLAUDE.md 5.22). Not used yet. |
| LiveCode and OpenXTalk documented behaviour, as remembered by the AI assistant (not read from any source code) | Documentation knowledge only | Docs only. Used for: the dialog forms of `answer`/`ask`, `split`/`combine`, `JSONToArray`/`ArrayToJSON` and their arguments, `the environment` values, array semantics (case-insensitive keys, empty text for arrays). Each is marked "check against OXT's documentation" in CLAUDE.md until verified. |
| Maintainer's notes on LiveCode 10 array and list literals (pasted 2026-11-28) | Maintainer-supplied summary of public documentation | Docs only: the rules for `{...}` and `[...]` literals (CLAUDE.md section 7). |
| HyperCard's `the userLevel` (Browsing, Typing, Painting, Authoring, Scripting) | Historical documentation; Apple's HyperCard is not ours | Docs only: the names and meanings of user levels 1 to 5 (CLAUDE.md 5.21). |
| `crates/xt-core/src/sounds/boing.wav` | The maintainer's own recording, contributed to the project (2026-12-02) under its license | Port: the `boing` voice of `play`, pitch-shifted per note. Not Apple's HyperCard sound. |
| Microsoft's Rich Text Format specification | Published documentation, as remembered; its text is not ours | Docs only: the control words of `the RTFText` (STY-6). Checked against RTF written by macOS's `textutil`. |
| GitHub Flavored Markdown specification | Published documentation (CC BY-SA 4.0), as remembered; its text is not ours | Docs only: the syntax of `the markdownText` (STY-7). |
| Apache License 2.0 text (`LICENSE-APACHE`) | The license text itself, copied verbatim from the copy shipped with the Rust toolchain (`share/doc/rust/licenses/Apache-2.0.txt`) | The project's second license file (R1). |

## Code written with an AI assistant

Most of the code was written by an AI assistant (Claude) working with the maintainer. The assistant worked from the sources above and general knowledge of xTalk languages, and did not read the source code of any other xTalk engine. Where it relied on remembered behaviour of LiveCode or OpenXTalk, CLAUDE.md marks the rule as provisional until it is checked against their documentation.
