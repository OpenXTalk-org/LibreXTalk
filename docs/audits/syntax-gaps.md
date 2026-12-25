# Syntax gaps

What libreXTalk doesn't do yet, from its own records: the dictionary's `status:` lines, `docs/syntax-origins.md`, the spec's "not yet" and "Provisional" notes, and gaps found while building or by running real stacks.
First pass 2026-12-14; refreshed 2026-12-24, with each word below checked against the dictionary and, where it had no entry, against the engine.

Dictionary on 2026-12-25: 744 entries, 692 built, 51 partial, 1 planned (`print`).
On 2026-12-14 it had 522: 496 built, 25 partial, 1 planned.

## Done since the first pass

These were listed as missing on 2026-12-14 and are built now: `the behavior`; animated GIFs (`currentFrame`, `frameCount`, `repeatCount`); `rawKeyDown`, `rawKeyUp`, `escapeKey`, `functionKey`, `enterKey`, `enterInField`; `idle`, `idleRate`, `idleTicks`; the chunks `sentence`, `paragraph`, `segment`, `codepoint`; `rawClipboardData`, `fullClipboardData`; `kill`; Shift and the other modifiers in menu shortcuts (MNU-41); `mouseWithin`, `controlAtLoc`, `controlAtScreenLoc`; `radioBehavior`, `hilitedButton`, `autoTab`; link colors; `ink`, `blendLevel`, the graphic effects, `capStyle`, `joinStyle`, `miterLimit`, `hotSpot`, `altId`; `trueWord`; `destroyStack`.

## Partial in the dictionary

Each entry says what is missing.

- Objects and parts: `arrayEditor`, `browser`, `dataSheet`, `gradientRampEditor`, `interpreter`, `part` (the control), `player`, `svgIcon`, `webVideo`.
- Commands and functions: `within` and `intersect` (by the rects only), `choose`, `drag`, `export`, `flushEvents` (returns empty, drops no events), `import`, `load extension`, `measureText`, `prepare image`, `prepare videoClip`, `quit`, `resolve image`, `start using`.
- Properties: `backdrop`, `borderWidth`, `brush`, `clipboardData`, `colors`, `destroyWindow` (kept, no effect), `dragSpeed`, `editBackground`, `lookAndFeel`, `markerPoints`, `pattern` and the eight object patterns (`borderPattern`, `bottomPattern`, `focusPattern`, `shadowPattern`, `topPattern`), `repeatDelay`, `repeatRate`, `screenGamma`, `syncRate`, `tabStops`, `threeD`, `typingRate`, `userLevel`.
- Other words: `msg`, `recent`, `url`, `selectionChanged`.
- Planned: `print`.

## Missing, noted during work

- From OXT-Beyond's own lists (compared 2026-12-25), not built:
  commands `assert`, `breakpoint`, `clear`, `compact`, `define`, `drawer`, `encrypt`, `decrypt`, `record`, `relayer`, `rename`, `reply`, `request`, `require`, `revert`, `secure`, `seek`, `sheet`;
  functions `arrayEncode`, `arrayDecode`, `normalizeText`, `tempName`, `diskSpace`, `volumes`, `hostName`, `the machine`, `mouseColor`, `openProcessIDs`, `processID`, `selectedLoc`, `selectedLines`, `selectedButton`, `foundLoc`, `topWindow`, `urlStatus`, `cachedURLs`, and the `event...Key` functions.
- `filter keys of` and `filter elements of` an array, and `filter ... where`.
- `lock moves`, `lock recent`, `lock menus`, `lock error dialogs`, and `lock colorMap` are read and remembered, but change nothing yet (LCK-2).
- `go back` and `go forth`.
- Chunks: `codeunit` (the parser doesn't know it).
- Processes: `the openProcessIDs`; `open process` with a callback (STR-8) runs only in `xt`, not in the native app.
- Keys: `commandKeyDown`, `controlKeyDown`, `optionKeyDown` (with the menu shortcuts).
- Clipboard: in `xt` the clipboard is the engine's own; on a web page and in the Windows and Linux apps it is the browser's, which holds text, HTML, and PNG pictures only.
- Saving in OpenXTalk's format: behaviors and graphic effects aren't written (format 7.0 has no object sections), with a note.
- `show`/`hide scroll window`: compile and warn until there is a navigator palette, based on MetaCard's Card Navigator (maintainer, 2026-12-05 and 2026-12-14).
- Paint tools: the text tool.
- OXT's standard properties: names that would only be custom properties on an object are listed in `crates/xt-core/src/unbuilt-properties.txt` (508 today, from OXT-Beyond's `the propertyNames`, 2026-12-16), and setting one warns (WRN-2).
  Many of them are global properties libreXTalk has built, such as `lockScreen`; they are listed because, set on an object, they are custom properties there. So the list's length overstates what is missing.

## Planned in `docs/syntax-origins.md`

- Buttons: `labelWidth`, `titleWidth`, `menuMouseButton`, `showHilite`, `hiliteBorder`, `hiliteFill`, `tabGroupBehavior`.
- Fields: `firstIndent`, `cursorMovement`, `threeDHilite`.
- Groups: `clipsToRect`, `boundingRect`, `unboundedHScroll`, `unboundedVScroll`; `scrollbarWidth` and `dontSearch` for groups (built for fields).
- Scrollbars: `lineInc`, `pageInc`, `thumbSize`, `showValue`.
- Players: `play pause`, `play resume`, `play step forward`, `play step back`; `startTime`, `endTime`, `playSelection`, `showSelection`, `showBadge` (the player entry says which are kept).
- Stacks and windows: `fullscreen`, `fullscreenMode`, `systemWindow`, `windowShape`, `liveResizing`, `stackFiles`, `cantAbort`, `cascade stack`.
- Drag and drop: `rawDragData`, `fullDragData`.
- Not planned yet: `layerMode`, `alwaysBuffer`, `constantMask`, `metal`, `dynamicPaths`, `formatForPrinting`, `windowManagerPlace`.
- Planned with the FFI (`docs/design/foreign-code.md`): `externals`, `the externalCommands`, `the externalFunctions`.
- Not planned: `clickControl`, `clickObject`, `cardImage` (other words do their work).

## Left for later on purpose

Printing, sound recording, strict and lenient modes (paused until the maintainer has talked to the community), LiveCode Builder widgets (drawn as gray boxes), server sessions (`sessionId` and the rest), and EPS objects (never).

## Provisional behavior to check against OpenXTalk

20 notes in `docs/claude/` are marked Provisional; `grep -rn Provisional docs/claude` lists them.
Among them: dialog forms (DLG-1 to DLG-3), `try ... finally` with `exit` (`finally` skipped), the order of array keys (ARR-14), `play` note strings, and `for value` results.

## Found by running real stacks

Gaps no list had, found by running the maintainer's stacks headless (2026-12-24): behaviors in OXT files (OXT-25), `flushEvents` (EVT-24), MetaCard's timing settings (SET-7), and selecting a card (SEL-15).
This is the quickest way to find what remains: each stack that fails names the next gap.
