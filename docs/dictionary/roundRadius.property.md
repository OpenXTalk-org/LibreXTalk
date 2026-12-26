---
name: roundRadius
type: property
layer: object model
status: built
synonyms: roundWidth, roundHeight
rules: GRC-1
compat: LiveCode
platforms: all
---

# roundRadius

The radius of a roundRect graphic's corners, in pixels; 15 by default. Applies to: graphics.

## Syntax

```syntax
the roundRadius of <graphic>
set the roundRadius of <graphic> to <number>
```

## Examples

```xtalk
create graphic "Pill"
set the style of graphic "Pill" to "roundRect"
set the roundRadius of graphic "Pill" to 20
put the roundRadius of graphic "Pill"
```

```output
20
```

## Related

[`style`](style.property.md), [`points`](points.property.md), [`graphic`](graphic.object.md)
