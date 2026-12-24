---
name: orientation
type: property
layer: object model
status: built
synonyms:
rules: SCB-2
compat: LiveCode
platforms: all
---

# orientation

Whether a scrollbar is vertical or horizontal, read from its shape. Applies to: scrollbars.

## Syntax

```syntax
the orientation of <scrollbar>
```

## Description

A scrollbar at least as tall as it is wide is `vertical`; a wider one is `horizontal`, as in OpenXTalk. The orientation can't be set: change the scrollbar's [`width`](width.property.md) and [`height`](height.property.md) instead. An orientation a stack file stored is left to the scrollbar's shape.

## Examples

```xtalk
create scrollbar "S"
put the orientation of scrollbar "S"
set the rect of scrollbar "S" to 0, 0, 200, 20
put the orientation of scrollbar "S"
```

```output
vertical
horizontal
```

## Related

[`style`](style.property.md), [`thumbPosition`](thumbPosition.property.md)
