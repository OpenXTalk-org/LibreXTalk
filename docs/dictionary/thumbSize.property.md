---
name: thumbSize
type: property
layer: object model
status: built
synonyms: 
rules: SCB-3, SCB-4
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# thumbSize

How much of its range a scrollbar's thumb covers: a number between its `startValue` and `endValue`. Applies to: scrollbars.

## Syntax

```syntax
the thumbSize of <scrollbar>
set the thumbSize of <scrollbar> to <number>
```

## Description

For a scrollbar that scrolls something, set it to how much can be seen: with a third of the content in view, a third of the range. The thumb is drawn that long (at least 24 pixels), and the [`thumbPosition`](thumbPosition.property.md) then goes only as far as the `endValue` less the thumbSize. Only the style `scrollbar` has a thumb with a size.

Until a script sets it, it reads as an eighth of the range, and doesn't hold the thumb back. In OpenXTalk a new scrollbar's covers the whole range once its `endValue` is set to a small number, so its thumb can't move.

## Examples

```xtalk
create scrollbar "S"
set the thumbSize of scrollbar "S" to 25
set the thumbPosition of scrollbar "S" to 100
put the thumbPosition of scrollbar "S"
```

```output
75
```

## Related

[`lineIncrement`](lineIncrement.property.md), [`scrollbar`](scrollbar.object.md)
