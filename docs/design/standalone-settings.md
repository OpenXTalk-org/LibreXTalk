# Standalone App Settings (design)

Status: **planned, 2026-12-22** (maintainer). Not built.

When a person saves a standalone, a web `.xtstack.html` or a desktop app, they choose which add-in modules it carries, so a stack that doesn't need one isn't made larger by it.
The IDE gets a stack for this, "Standalone App Settings" (STA-27), kept with the stack it builds.

## What is decided

- **Add-in modules are Cargo features** (OUT-5, 2026-12-22): the first is `outlines` (text outlines, with the font reader `skrifa`, about 150 KB gzipped in the web engine).
- Live MIDI (`midi`, MID-10, 2027-01-01) is the next, for desktop apps: a page uses the browser's own ports.
  A build without one still runs; a script that calls it gets an error naming what is missing, never a silent empty.
- **One stack for both kinds of standalone** (maintainer, 2026-12-22): the same choices for a web page and a desktop app.

## Open question

People who save standalones don't have Rust, so the IDE can't compile an engine for each choice.
Recommendation: the release carries a few prebuilt engines (everything, and none of the add-ins), and the settings stack picks the smallest one that has every module chosen.
Trade-off: a handful of engines in the release instead of an exact fit, which is fine while there are only a few modules; with many, modules loaded as separate WebAssembly files would scale better, at the cost of a more complicated build.
To decide before the stack is built.
