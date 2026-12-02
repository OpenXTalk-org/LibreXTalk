---
name: arrowSize
type: property
layer: object model
status: built
synonyms:
rules: GRC-1
compat: LiveCode
platforms: all
---

# arrowSize

The size of a graphic's arrowheads; 3 by default. Applies to: graphics.

## Syntax

```syntax
the arrowSize of <graphic>
set the arrowSize of <graphic> to <number>
```

## Examples

```xtalk
create graphic "A"
set the arrowSize of graphic "A" to 5
put the arrowSize of graphic "A"
```

```output
5
```

## Related

[`style`](style.property.md), [`points`](points.property.md), [`graphic`](graphic.object.md)
