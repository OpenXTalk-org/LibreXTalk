---
name: markerLineSize
type: property
layer: object model
status: partial
synonyms:
rules: GRC-15
compat: MetaCard, LiveCode
platforms: all
---

# markerLineSize

The width of the lines that draw markers; 1 by default. Applies to: graphics. Kept and saved; libreXTalk doesn't draw markers yet.

## Syntax

```syntax
the markerLineSize of <graphic>
set the markerLineSize of <graphic> to <number>
```

## Examples

```xtalk
create graphic "G"
put the markerLineSize of graphic "G"
```

```output
1
```

## Related

[`markerPoints`](markerPoints.property.md), [`markerDrawn`](markerDrawn.property.md), [`markerFilled`](markerFilled.property.md), [`markerLineSize`](markerLineSize.property.md), [`graphic`](graphic.object.md)
