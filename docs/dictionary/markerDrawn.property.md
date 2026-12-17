---
name: markerDrawn
type: property
layer: object model
status: partial
synonyms:
rules: GRC-15
compat: MetaCard, LiveCode
platforms: all
---

# markerDrawn

Whether markers are drawn at a polygon's or curve's points; false by default. Applies to: graphics. Kept and saved; libreXTalk doesn't draw markers yet.

## Syntax

```syntax
the markerDrawn of <graphic>
set the markerDrawn of <graphic> to true | false
```

## Examples

```xtalk
create graphic "G"
put the markerDrawn of graphic "G"
```

```output
false
```

## Related

[`markerPoints`](markerPoints.property.md), [`markerDrawn`](markerDrawn.property.md), [`markerFilled`](markerFilled.property.md), [`markerLineSize`](markerLineSize.property.md), [`graphic`](graphic.object.md)
