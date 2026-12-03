# libreXTalk: project guide for Claude Code

libreXTalk (camelCase; lowercase in crate and file names) is a clean-room, permissively licensed xTalk interpreter and runtime in Rust: a headless engine with pluggable GUI backends, as extensible and as reducible as possible. The browser (WebAssembly) is a main target.

This file is loaded in every session, so **keep it short**. Details, design, and the history of what was built are in `docs/claude/`, which is **not** loaded: read only the section a job needs.

## Finding things

- Sections keep their numbers; code comments cite them ("CLAUDE.md 5.18"). Find one with `grep -n "^### 5.18" docs/claude/*.md`.
- Every rule has an ID (`CHK-15`, `OXT-12`): `grep -rn "CHK-15" crates web docs` finds its code, tests, and notes. Paragraphs in `docs/claude/` can be very long, so search them with `fold -s -w 400 docs/claude/*.md | grep -A1 "CHK-15"` rather than reading whole files.
- What the language does today: `docs/dictionary/` (one file per word) and the tests in `crates/xt-core/src/tests.rs`.

| File in `docs/claude/` | Sections |
|---|---|
| `00-overview.md` | the maintainer's decisions, in order, with dates |
| `01-goals-and-policy.md` | 1 goals, 2 requirements (R1 to R20) |
| `02-architecture-and-layers.md` | 5.1 layers, 5.3 standard library, 5.4 code layout, 5.5 VM, 5.6 Host trait, warnings, sockets, 5.7 strict and lenient (TOL), 5.8 reserved words, 5.9 syntax extension |
| `03-parts-and-formats.md` | 5.10 `part ... end part`, 5.11 bytecode cache, 5.12 OXT and LiveCode import, 5.13 resources, files, urls, 5.14 platform, 5.15 Wii, 5.16 dialogs, 5.17 `.xtstack.html` |
| `04a-browser-stacks.md` | 5.18 the web page, its backend, the Tour, standalones, native apps |
| `04b-player-browser-and-data.md` | 5.19 players, browser parts, JavaScript, 5.20 JSON, binary data, compression, styled text |
| `04c-levels-colors-windows.md` | 5.21 user levels, 5.22 colors, 5.23 windows |
| `04d-menus-and-themes.md` | 5.24 menus, 5.25 themes |
| `05-implementation-status.md` | 6 what is built and what is not |
| `06-dialect-reference.md` | 7 the dialect: values, arrays, operators, chunks, handlers |
| `07-object-model.md` | 8 objects, references, properties, message path, forms from real stacks |
| `08-decisions-and-roadmap.md` | 9 open questions and decisions, 10 roadmap |
| `09-planned-designs.md`, `11-glossary.md` | 11 planned designs, 13 glossary |

Designs for single features are in `docs/design/`.

## Code layout

`crates/xt-core` (engine: lexer, parser, compile, interp, objects, `stdlib/*.xt`; no third-party dependencies, no I/O), `xt-stackfile` (stack formats, OXT import), `xt-compress`, `xt-wasm` (engine for the web, `js/xt.mjs`), `xt-cli` (the `xt` program); `web/` (the page: `backend.mjs` draws, `screen.mjs` runs, `host.mjs` answers the engine, `tour.xtstack.html` is the Tour stack); `apps/xt-app` (native app around a web standalone); `tools/`.

## Decided (do not reopen without asking)

- License MIT OR Apache-2.0; hand-written parser; bytecode VM with its own frames, so a script can pause anywhere.
- Everything outside the engine goes through the `Host` trait. Backends only draw parts and report events.
- The standard library is xTalk source just before the engine in the message path: overridable, never edited by scripts. The standard kinds come from `stdlib/parts.xt`.
- Reading a chunk that doesn't exist gives empty, never an error; the host gets a warning.
- One language: no side-car language, no multi-line text literals. Constants can't be assigned. `;` ends a statement. `--` is the canonical comment.
- American spellings are canonical (`color`); `foreColor` and `backColor` are the stored names; others are synonyms.
- By default everything is allowed (user level 6); levels are an optional restriction. Shell access is off unless the host allows it.
- HyperCard, LiveCode, and OpenXTalk behavior is the model for compatibility. Imports never drop data silently: they leave a note.
- Paused or later: strict and lenient modes (paused until the maintainer has talked to the community); LiveCode Builder (its widgets are drawn as gray boxes); EPS objects (never).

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

## Keeping this guide short

When something is built or decided, add it to the matching section in `docs/claude/` (with its rule ID and date), and to the dictionary. Change this file only when a rule here changes or a file moves.

@docs/claude/10-build-and-conventions.md
