---
name: lineIncrement
type: property
layer: object model
status: built
synonyms: lineInc, pageIncrement, pageInc
rules: SCB-3, SYN-4
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# lineIncrement

How far a scrollbar's thumb moves by an arrow key (`lineIncrement`), and by Page Up, Page Down, or a click beside the thumb (`pageIncrement`). Applies to: scrollbars.

## Syntax

```syntax
the lineIncrement of <scrollbar>
the pageIncrement of <scrollbar>
set the lineIncrement of <scrollbar> to <number>
set the pageIncrement of <scrollbar> to <number>
```

## Description

`lineInc` and `pageInc` are their short forms. A click beside the thumb goes on a page at a time while the mouse is held, until the thumb is under the pointer; on a `scale`, a click goes straight there.

Each step sends its own message with the new position: `scrollbarLineInc`, `scrollbarLineDec`, `scrollbarPageInc`, `scrollbarPageDec`, or `scrollbarBeginning` and `scrollbarEnd` for the Home and End keys. When nothing on the message path handles that one, [`scrollbarDrag`](scrollbarDrag.message.md) is sent instead, so one handler can do for all.

Until a script sets them they are a 128th and an eighth of the range. A negative number loses its sign.

## Examples

```xtalk
create scrollbar "S"
put the lineInc of scrollbar "S" && the pageInc of scrollbar "S"
set the pageInc of scrollbar "S" to 20
put the pageIncrement of scrollbar "S"
```

```output
0.78125 12.5
20
```

## Related

[`thumbSize`](thumbSize.property.md), [`scrollbar`](scrollbar.object.md)
