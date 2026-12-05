---
name: startAngle
type: property
layer: object model, backend
status: built
synonyms:
rules: GRC-10
compat: LiveCode
platforms: all
---

# startAngle

Where an oval's arc starts, in degrees counterclockwise from 3 o'clock.

## Syntax

```syntax
the startAngle of <graphic>
set the startAngle of <graphic> to <degrees>
```

## Description

0 at first, and from 0 to 359. For an oval it is the same as its [`angle`](angle.property.md): changing one changes the other, as in LiveCode. The arc runs counterclockwise from it for the oval's [`arcAngle`](arcAngle.property.md). For other graphics it is kept, and draws nothing. Applies to: graphics.

## Examples

```xtalk
create graphic "Slice"
set the style of graphic "Slice" to "oval"
set the startAngle of graphic "Slice" to 90
put the angle of graphic "Slice"
```

```output
90
```

## Related

[`arcAngle`](arcAngle.property.md), [`angle`](angle.property.md)
