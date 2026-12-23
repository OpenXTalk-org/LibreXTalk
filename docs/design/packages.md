# Extension packages and the package manager (design, first draft)

Status: **proposed, 2026-12-22, from the maintainer's description; nothing built.** Names marked *(proposed)* are not decided.
Roadmap F ("extension manifest and C ABI"), and it carries G3's sound modules, the text-outline module (OUT-1), and the maintainer's own libraries.

## Clean room

LiveCode's IDE (its extension manager and loading libraries) is GPL: **none of it is read or used.** This design comes from the maintainer's description (2026-12-22) and from LiveCode's public user documentation only; a documentation page read gets a row in `CLEANROOM.md`. We keep LiveCode's *message names* that scripts already use (`extensionInitialize`, `extensionFinalize`, `libraryStack`, `releaseStack`) because user scripts call them; the package format and manager are ours.

## What it is

A **package** is a module the engine and IDE can load and unload while running, carrying its own scripts, docs, metadata, compiled code, and resources, zip-compressed for distribution. Like LiveCode's extension packages (`.lce`), by the maintainer's description, but our own format. A package is **not** a part kind or a widget by itself; it may provide any of these.

- **PKG-1, one package, one identifier:** a reverse-domain id such as `org.openxtalk.library.generalmusic`, a version, and a kind.
- **PKG-2, kinds *(proposed)*:** `library` (a script-only library), `parts` (part kinds, `part ... end part` definitions, and widget stand-ins), `module` (compiled code: WebAssembly everywhere, a dynamic library on desktop, behind the extension C ABI), `resources` (sounds, pictures, banks, fonts, icon families), `stack` (a stack or IDE palette), and `bundle` (several of these, with dependencies).
- **PKG-3, the file** *(name proposed: `.xtpkg`)*: a zip with `manifest.json` at the top, plus folders. Same container rules as the binary `.xtstack` (one container design; `xt-compress`). Folders: `scripts/`, `parts/`, `native/<platform>/`, `wasm/`, `resources/`, `docs/` (dictionary entries in the repo's own front-matter format, so they merge into the dictionary and help), `icons/`, `examples/`.
- **PKG-4, the manifest:** `id`, `name`, `version` (semantic), `kind`, `author`, `license` (an SPDX id; the manager shows it), `description`, `requires` (engine version, platforms, other packages with version ranges), `provides` (the words, part kinds, resources it adds, so the manager and the IDE can show them without loading it), `entry` (scripts to load, in order), `lifecycle` (see PKG-6), `permissions` (see PKG-9), and a checksum list.
- **PKG-5, script-only libraries:** a file starting `script "org.id"` with handlers and `/** … */` doc comments (the `generalmusic` form) is read as a `library` package whose entry is that script. The doc comments become dictionary entries. A LiveCode `.livecodescript` of this kind loads as one, as far as the language allows; what it cannot be is reported when it loads.
- **PKG-6, lifecycle:** loading a package, in order: unpack (to memory or a cache), check `requires` and `permissions`, load its resources and part kinds, put its scripts in the message path (`insert script … into back`, LIB-8, as the library's own `extensionInitialize` does today), send **`extensionInitialize`** to the script, send `libraryStack` (LIB-7) if it is a stack. Unloading, in reverse: **`extensionFinalize`**, remove its scripts from the message path, `releaseStack`, unregister part kinds nothing uses, release modules and caches. A package with neither handler loads without complaint; one whose handler errors is unloaded and the error is reported.
- **PKG-7, on the fly:** load and unload while running, by script, by the manager, by a stack's manifest, or at startup (PKG-8).
- **PKG-8, where packages live and what loads at startup:** a user folder and a system folder per platform (the engine's folder, `~/Library/Application Support/…`, `%APPDATA%`, `~/.local/share/…`), and a stack's own `requires` list (a stack can ask for a package by id and version and carries it, or says where to fetch it). A list of **enabled** packages loads when the engine or IDE starts. On the web: the page's own packages, plus IndexedDB or the origin-private file system for added ones.
- **PKG-9, safety:** a package declares what it needs: files and folders, network, processes, native code, the microphone and camera. The user is asked on install and the answer is kept (the permission layer shared with file and url containers, roadmap F). WebAssembly modules are sandboxed and may only call what they declared; **native code is off unless the user allows it for that package**, shown plainly. Checksums are verified; signing is later.
- **PKG-10, dependencies and conflicts:** a package can require others; the manager loads them first, refuses a cycle, refuses two versions of one id, and says why. Unloading a package others need asks first.
- **PKG-11, the package manager, in the engine** (scripts can use it, so the IDE is only a front end): `the packages` (installed, with state), `the loadedPackages` (and the LiveCode-compatible `the loadedExtensions`, `the environment`), commands to install from a file or URL, uninstall, enable, disable, load, and unload *(syntax to be proposed in the first PR, as the sound-bank commands are)*, messages `packageLoaded` and `packageUnloaded`. Installing does not load unless asked.
- **PKG-12, the manager in the IDE:** a Package Manager palette: installed and available, search, install from file, folder, or URL, enable and disable, details (provides, requires, permissions, license, docs), a log of load errors.
- **PKG-13, docs and help:** a package's `docs/` merge into the dictionary while it is loaded, tagged with the package, and leave when it is unloaded.
- **PKG-14, building:** `xt package build <folder>` makes the file, checks the manifest, the entries, the doc front matter, and the checksums; `xt package install`, `list`, `remove`, `info`. A project's folder is the same layout as the zip, so the unpacked form is also loadable (development, as the text `.xtstack.html` is).
- **PKG-15, the engine's own modules are packages:** RustySynth (sound banks), the text-outline module (OUT-1), and later the image-codec switches can ship as `module` packages, loaded when needed, so the engine and the page stay small.

## The OpenXTalk vocabulary, as synonyms (PKG-16, maintainer, 2026-12-22)

OpenXTalk and LiveCode engines have the words below; libreXTalk answers to them, **as synonyms for its own package manager's** (our own words come first, PKG-11), so scripts and IDE tools written for them keep working. Read from OXT-Beyond's own Dictionary, 2026-12-22 (a documentation read; the Dictionary entries are recorded in `CLEANROOM.md`, nothing else of the engine or IDE).

| OXT word | What it does there | Here |
|---|---|---|
| `load extension {from file <path> \| from data <data>} [with resource path <path>]` | loads a compiled Builder extension; a library's public handlers go at the bottom of the message path; a widget becomes a control to create; with several modules in the data the first is the main one and the rest are support modules, kept only while used | loads a **package**: `from file` takes a `.xtpkg`, a package folder, or a script-only library file; `from data` takes the package's bytes; `with resource path` sets where its resources are read from (default: its own `resources/`). The result is empty, or says why not |
| `unload extension <identifier>` | removes it from memory and the message path or the tools | unloads a package by id (`extensionFinalize` first, PKG-6) |
| `the loadedExtensions` / `loadedExtensions()` | the identifiers of the loaded extensions, a line each | the loaded packages' ids, a line each; a synonym of our `the loadedPackages` |
| `create widget "name" as "id"` | makes a widget control of an extension's kind | makes a part of a **part kind** a package provides (the widget stand-ins already work this way: `kind "com.livecode.widget.xxx"`) |
| results `module already loaded`, `module not loaded`, `module in use` | what the commands put in `the result` | the same strings, so scripts that test them still work |
| `extensionInitialize`, `extensionFinalize` | a script library's set-up and clean-up, called by the loader | PKG-6 |

What a compiled `.lcm` Builder extension is (LiveCode Builder bytecode) **cannot be run**: `load extension from file "x.lcm"` answers in `the result` that the module format is not supported, and says so plainly in the manager. Whether we ever **read** such a file for its metadata, docs, or resources, and from what public description, is question 2 below. A widget extension that the engine already has a **stand-in** for (the ones in `parts.xt`: svgIcon, browser, gradientRampEditor, arrayEditor, and the rest) loads as that stand-in, by its id, with no code run.

The **Extension Manager of our own** is the Package Manager palette (PKG-12): a stand-in for OXT's IDE Extension Manager, with the same job (list the loaded and available extensions, load, unload, add from a file, show details), written new, as a stack and scripts, no IDE code used.

## First packages

1. `org.openxtalk.library.generalmusic`: the maintainer's music library (`docs/design/play-notation.md`), as the model `library` package; `HyperSounds.sf2` is not included (maintainer, 2026-12-22): a user may load it later as a bank.
2. The RustySynth module: a `module` package with a `wasm/` build and a `native/` build.
3. IDE palettes (Align & Distribute, Text, Window Manager) could become `stack` packages later.

## Decisions (maintainer, 2026-12-22) and what is still open

1. **Decided:** the file is `.xtpkg`. A script may call one a **package** or an **extension**, and the compatibility synonyms (PKG-16) are accepted.
2. **Open, with the maintainer:** reading a LiveCode or OpenXTalk `.lce` (metadata, docs, resources; never compiled code). The maintainer will supply the format's documentation, or their own work compiled to that format. Until then nothing reads `.lce`; a row goes in `CLEANROOM.md` when the documentation is read.
3. **Manifest form, decided (yes, 2026-12-22):** not JSON (hard for people to read): `package.md` at the top of the zip, written like the dictionary entries already are: a block of `key: value` lines between `---` marks for the machine-read fields (`id`, `name`, `version`, `kind`, `author`, `license`, `requires`, `provides`, `entry`, `permissions`), then ordinary Markdown for the package's description and notes, which is also what the manager shows. One format for people and the engine, the same reader as the dictionary tool. (LiveCode's own metadata is, as the maintainer remembers, XML or its lcdoc Markdown; ours follows the second.)
4. **Decided (confirmed 2026-12-22):** two folders (per user, and the engine's own), and a saved list of which installed packages are switched on at startup (PKG-8).
5. **Decided, permissions and trust (PKG-9, refined):** a **trust system** for packages a user loads. Packages the project ships are **pre-approved** on a shipped allowlist, by id **and** content hash (a changed copy of a shipped id gets no trust). Every other package asks, once, for each thing it needs (files and folders, network, processes, devices, native code), shows who made it and what its license is, remembers the answer per package and version, and the answer can be changed or withdrawn in the Package Manager. **Native code** is a separate, plainer question, off until allowed for that package. A package that asks for more in an update asks again. The allowlist and the remembered answers are data the host reads, not something a package can change.
