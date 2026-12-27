# The Environment Viewer (EVW-1 to EVW-9)

The maintainer, 2026-12-22: "very important", libreXTalk's answer to MetaCard's Application Overview and LiveCode's and OpenXTalk's Project Browser and Application Browser.
Written from what those tools are publicly described as doing (names only; no IDE stack or script of LiveCode or OpenXTalk was opened).

## What it is

A palette (`web/ide/environment.xtstack.html`, opened by `xtShowEnvironment`, Tools > Environment Viewer) with two tabs:

- **Objects**: every open main stack, its cards, its substacks, and on each card its controls, groups holding their own, in an arrayEditor (TRV-1).
- **Environment**: libraries, front and back scripts, the kinds of part loaded, and the message path of the object last chosen.

Below the tree, the chosen object's long id, kind, rect, visible, and script length; buttons to edit its script, show or hide it, go to its card, inspect it, delete it, and read everything again.

## Decisions

- The tree comes from the standard library (`xtEnvironmentTree`, `xtEnvironmentIds`, `xtEnvironmentInfo`, `xtMessagePathOf` in `ide.xt`), so it is tested as whole scripts and other tools can use it.
- Keys are what the arrayEditor shows: it sorts keys as text and joins paths with commas, so numbers have leading zeros and commas in names become `‚` (U+201A).
- A background's controls are shown on each card it is placed on, as they are reached from that card.
- No timer: it subscribes to `objects`, `stacks`, and `selection` (PUB-1); what it changes itself it makes again itself.
- A click chooses (goes to the card, selects the control); the arrow keys only move the hilite, since in edit mode the arrow keys nudge the selected object.
- It doesn't delete stacks: closing one is the File menu's job.
- A stack's audioClips and videoClips are listed, described, played, and deleted (EVW-7, 2026-12-24), and one's sound or movie replaced from a file with everything else about it kept (EVW-8, 2026-12-24).
- Any row can be inspected (EVW-9, 2026-12-27): a stack, a card, or a clip can't be selected as a control is, so the Inspector is given it with `xtInspectObject` (IDE-25), on a double-click, by Inspect, or on a click while the Inspector is open.

## Later

- Command-Shift-E, once menu shortcuts take Shift.
- Dragging rows to reorder layers or move a control to another card (needs `relayer`).
- Behaviors, and a filter box for large stacks.
