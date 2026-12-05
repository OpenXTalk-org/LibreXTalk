---
name: fillRule
type: property
layer: object model
status: built
synonyms:
rules: GRC-5
compat: LiveCode
platforms: all
---

# fillRule

What is inside a graphic's SVG path where its pieces overlap: `none`, `nonzero`, or `evenodd`.

## Syntax

```syntax
the fillRule of <graphic>
set the fillRule of <graphic> to {none | nonzero | evenodd}
```

## Description

`none` at first, which fills as `nonzero` does: a place is inside when the pieces around it don't cancel each other out. With `evenodd`, a place is inside when an odd number of pieces are around it, so a piece inside another is a hole. Applies to: graphics.

## Examples

```xtalk
create graphic "Ring"
set the fillRule of graphic "Ring" to "EvenOdd"
put the fillRule of graphic "Ring"
```

```output
evenodd
```

## Related

[`SVGPath`](SVGPath.property.md)
