---
name: cursor
type: property
layer: engine, backend
status: built
synonyms: lockCursor, defaultCursor
rules: CUR-1, CUR-2, CUR-5, SET-3, PIC-1, PIC-2, CUR-6, CUR-7
compat: HyperCard, MetaCard, LiveCode, OpenXTalk
platforms: all
---

# cursor

The shape of the mouse pointer while a script runs.

## Syntax

```syntax
set the cursor to { <cursorName> | <imageID> }
set the lockCursor to { true | false }
set the defaultCursor to { <cursorName> | <imageID> }
```

## Description

The names are `none` (no pointer), `busy` (a ball that turns a little each time it is set), `watch`, `arrow`, `cross`, `hand`, `iBeam`, `plus`, and `help`. All but the ball are drawn as the system draws them. Another name changes nothing and gives a warning (CUR-7).

A number is the id of an image, pointing with its [`hotSpot`](hotSpot.property.md): an image of the card's stack first, then one of MetaCard's 18 cursors (1, 5, 8, 11, 12, and 16 to 28), then an image of another open stack. A browser shows none larger than 128 by 128 pixels. One that isn't found changes nothing. In a stack from HyperCard (its `HCAddressing` is true) 1 to 4 are HyperCard's own: the iBeam, cross, plus, and watch.

When the handler ends, the pointer goes back to what suits the place it is over, unless `the lockCursor` is true; [`lock cursor`](lock-messages.command.md) and `unlock cursor` set that too. A script that goes on for a while shows it even if it never waits (CUR-6); set `busy` in its loop, and the ball turns.

`the defaultCursor`, at first `arrow`, is the pointer over a card where nothing has its own.

MetaCard's pictures are in a pack beside the engine, and a standalone carries only those its stack uses (PIC-1, PIC-2). One that a script works out, as in `to tNumber`, makes it carry all of that kind.

## Examples

```xtalk
set the cursor to watch
put the cursor
```

```output
watch
```

```xtalk norun
-- A hand over this button.
on mouseEnter
  lock cursor
  set the cursor to hand
end mouseEnter

on mouseLeave
  unlock cursor
end mouseLeave
```

## Related

[`hotSpot`](hotSpot.property.md), [`lock messages`](lock-messages.command.md)
