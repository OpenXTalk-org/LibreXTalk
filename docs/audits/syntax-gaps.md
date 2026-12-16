# Syntax gaps

What libreXTalk doesn't do yet, from its own records: the dictionary's `status:` lines, `docs/syntax-origins.md`, the spec's "not yet" and "Provisional" notes, and gaps found while building. A first pass, 2026-12-14; the audit against other dialects' references (OpenXTalk Community, HyperTalk 2.4.1 by way of OpenXION, MetaCard, MediaTalk, SenseTalk, Lingo, and ToolBook's OpenScript) comes next and adds to it. Gain Momentum's GEL is also of the family, but too little of its documentation survives to audit it (2026-12-15).

Dictionary today: 496 entries built, 25 partial, 1 planned.

## Known stubs and half-built words

- `trueWord`: read as `word` (CHK-13, provisional); LiveCode's leaves out punctuation.
- Partial in the dictionary (each entry says what is missing): `backdrop`, `borderWidth`, `browser` parts, `brush`, `choose`, `clipboardData`, `colors`, `dataSheet`, `drag`, `dragData`, `interpreter` parts, `lookAndFeel`, `measureText`, `msg`, `part`, `player`, `print`, `quit`, `screenGamma`, `selectionChanged`, `start using`, `svgIcon`, `tabStops`, `threeD`, `url`, `userLevel`.
- `show`/`hide scroll window`: compile and warn until there is a navigator palette. Not a separate HyperCard-style scroll palette: scrolling a card larger than its window is to go into a navigator based on MetaCard's Card Navigator, with moving between stack windows and screens (maintainer, 2026-12-05 and 2026-12-14).
- Paint tools: select, lasso, and bucket not built.
- Mouse buttons: the page passes only the main button to scripts.

## Missing, noted during work

- Properties: the 630 standard OpenXTalk properties libreXTalk hasn't built are listed in `crates/xt-core/src/unbuilt-properties.txt` (from OXT-Beyond's `the propertyNames`, 2026-12-16); setting one warns (WRN-2).

- `the behavior` (parent scripts), widely used in OXT stacks: `docs/design/behaviors.md`.

- Animated GIFs: `currentFrame`, `frameCount`, playing an image's frames (FN-4).
- Keyboard messages (FN-4): `rawKeyDown`, `rawKeyUp`, `escapeKey`, `functionKey`, `enterKey`, `enterInField`, `commandKeyDown`, `controlKeyDown`, `optionKeyDown`.
- The `idle` message is never sent; `the idleRate` and `the idleTicks` are missing (FN-3).

- LiveCode 7 chunks: `sentence`, `paragraph`, `segment`, `codepoint`, `codeunit`.
- Clipboard: reading the system's clipboard; objects on the system's clipboard (between windows and programs); `the rawClipboardData`, `the fullClipboardData`. In the macOS app, Edit > Cut, Copy, Paste and Clear are the system's items, so objects selected with the Pointer tool aren't copied.
- Native app: `open process` (and so STR-8 callbacks) runs only in `xt`.
- Menus: no way to write Shift in a shortcut (Redo, Shift-Command-Z).
- Processes: `kill`, `the openProcessIDs`, a list joining names and PIDs, and the callback standard (see `docs/claude/08-decisions-and-roadmap.md`, item 33).

## Planned in `docs/syntax-origins.md`

- `mouseWithin`, `controlAtScreenLoc`.
- Buttons: `labelWidth`, `titleWidth`, `menuName`, `menuMouseButton`, `showHilite`, `hiliteBorder`, `hiliteFill`; `radioBehavior`, `hilitedButton`, `tabGroupBehavior`.
- Fields: `firstIndent`, `cursorMovement`, `threeDHilite`, `autoTab` in a scrolling field.
- Groups: `clipsToRect`, `boundingRect`, `unboundedHScroll`, `unboundedVScroll`.
- Scrollbars: `lineInc`, `pageInc`, `thumbSize`, `showValue`.
- Players: `startTime`, `endTime`, `playSelection`, `showSelection`, `showBadge`.
- Stacks and windows: link colors, `fullscreen`, `fullscreenMode`, `systemWindow`, `windowShape`, `liveResizing`, `destroyStack`, `destroyWindow`, `stackFiles`, `cantAbort`.
- Graphics: the eight patterns, `ink`, `blendLevel`, the graphic effects (`dropShadow`, `innerShadow`, `outerGlow`, `innerGlow`, `colorOverlay`), `capStyle`, `joinStyle`, `miterLimit`, image animation, `hotSpot`, `centerRect`.
- Not planned yet: `altId`, `layerMode`, `alwaysBuffer`, `dontDither`, `constantMask`, `metal`, `dynamicPaths`, `formatForPrinting`, `windowManagerPlace`.
- Planned with the FFI (`docs/design/foreign-code.md`): `externals`, `the externalCommands`, `the externalFunctions`.
- Not planned: `clickControl`, `clickObject`, `cardImage` (other words do their work).

## Provisional behavior to check against OpenXTalk

Many rules are marked Provisional in `docs/claude/`; `grep -rn Provisional docs/claude` lists them. Among them: dialog forms (DLG-1 to DLG-3), `try ... finally` with `exit` (`finally` skipped), the order of array keys (ARR-14), `play` note strings, `move` speed, and `for value` results.
