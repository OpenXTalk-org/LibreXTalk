---
name: arrowSize
type: property
layer: object model
status: built
synonyms:
rules: GRC-1, GRC-17
compat: LiveCode
platforms: all
---

# arrowSize

The size of a graphic's arrowheads; 3 by default. Applies to: graphics.

## Syntax

```syntax
the arrowSize of <graphic>
set the arrowSize of <graphic> to <number>
```

## Description

A thicker line has a somewhat bigger arrowhead. Its tip reaches `arrowSize + 2 + lineSize * (1 + arrowSize / 8)` pixels past the end of the line, as in OpenXTalk; a line whose `lineSize` is 0 has none.

## Examples

```xtalk
create graphic "A"
set the arrowSize of graphic "A" to 5
put the arrowSize of graphic "A"
```

```output
5
```

## Related

[`style`](style.property.md), [`points`](points.property.md), [`graphic`](graphic.object.md)
