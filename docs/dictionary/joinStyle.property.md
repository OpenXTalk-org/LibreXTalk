---
name: joinStyle
type: property
layer: object model, backend
status: built
synonyms: miterLimit
rules: GRC-31
compat: LiveCode, OpenXTalk
platforms: all
---

# joinStyle

How a graphic's lines meet at a corner: round, bevel, or miter.

## Syntax

```syntax
the joinStyle of <graphic>
set the joinStyle of <graphic> to {round | bevel | miter}
the miterLimit of <graphic>
set the miterLimit of <graphic> to <number>
```

## Description

Round, as at first, rounds the corner off; bevel cuts it straight; miter goes on to a point. A very sharp corner's point would be very long, so one longer than `miterLimit` times the [`lineSize`](lineSize.property.md) is cut straight. Applies to: line, polygon, curve, and regular polygon graphics, and SVG paths. A rectangle's corners are always pointed.

## Examples

```xtalk
create graphic "Star"
set the joinStyle of graphic "Star" to "miter"
set the miterLimit of graphic "Star" to 4
put the joinStyle of graphic "Star" && the miterLimit of graphic "Star"
```

```output
miter 4
```

## Related

[`capStyle`](capStyle.property.md), [`lineSize`](lineSize.property.md), [`graphic`](graphic.object.md)
