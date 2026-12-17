---
name: markerFilled
type: property
layer: object model
status: partial
synonyms:
rules: GRC-15
compat: MetaCard, LiveCode
platforms: all
---

# markerFilled

Whether markers are filled; false by default. Applies to: graphics. Kept and saved; libreXTalk doesn't draw markers yet.

## Syntax

```syntax
the markerFilled of <graphic>
set the markerFilled of <graphic> to true | false
```

## Examples

```xtalk
create graphic "G"
set the markerFilled of graphic "G" to true
put the markerFilled of graphic "G"
```

```output
true
```

## Related

[`markerPoints`](markerPoints.property.md), [`markerDrawn`](markerDrawn.property.md), [`markerFilled`](markerFilled.property.md), [`markerLineSize`](markerLineSize.property.md), [`graphic`](graphic.object.md)
