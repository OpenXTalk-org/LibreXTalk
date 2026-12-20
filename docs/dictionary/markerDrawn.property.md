---
name: markerDrawn
type: property
layer: object model
status: built
synonyms:
rules: GRC-15
compat: MetaCard, LiveCode
platforms: all
---

# markerDrawn

Whether markers are drawn at a polygon's or curve's points; false by default. Applies to: graphics. Hidden while the graphic's `editMode` is `polygon`.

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
