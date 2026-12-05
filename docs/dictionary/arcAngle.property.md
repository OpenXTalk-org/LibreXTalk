---
name: arcAngle
type: property
layer: object model, backend
status: built
synonyms:
rules: GRC-10
compat: LiveCode
platforms: all
---

# arcAngle

How many degrees of an oval are drawn, counterclockwise from its [`startAngle`](startAngle.property.md).

## Syntax

```syntax
the arcAngle of <graphic>
set the arcAngle of <graphic> to <degrees>
```

## Description

360 at first: the whole oval. Less draws part of it. Without a backColor, that part is only the curve. With one, it is a wedge, filled, with its two edges drawn to the middle, as LiveCode draws a filled arc. A value past 360 is 360, and below 0 is 0. Applies to: ovals.

## Examples

```xtalk
create graphic "Quarter"
set the style of graphic "Quarter" to "oval"
set the arcAngle of graphic "Quarter" to 400
put the arcAngle of graphic "Quarter"
set the arcAngle of graphic "Quarter" to 90
put the arcAngle of graphic "Quarter"
```

```output
360
90
```

## Related

[`startAngle`](startAngle.property.md), [`angle`](angle.property.md)
