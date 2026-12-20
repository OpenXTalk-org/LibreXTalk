---
name: markerPoints
type: property
layer: object model
status: partial
synonyms:
rules: GRC-15
compat: MetaCard, LiveCode
platforms: all
---

# markerPoints

The shape drawn at each point of a polygon or curve graphic when its `markerDrawn` is true: one point per line, measured from the graphic's point, so 0,0 is on it, and numbers below 0 are left of it or above it; a blank line breaks the shape. Empty by default. Applies to: graphics. Kept and saved; libreXTalk doesn't draw markers yet.

## Syntax

```syntax
the markerPoints of <graphic>
set the markerPoints of <graphic> to <points>
```

## Examples

```xtalk
create graphic "G"
set the markerPoints of graphic "G" to "0,0" & return & "0,3" & return & "3,3"
put line 2 of the markerPoints of graphic "G"
```

```output
0,3
```

## Related

[`markerPoints`](markerPoints.property.md), [`markerDrawn`](markerDrawn.property.md), [`markerFilled`](markerFilled.property.md), [`markerLineSize`](markerLineSize.property.md), [`graphic`](graphic.object.md)
