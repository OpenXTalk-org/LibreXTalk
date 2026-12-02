---
name: endArrow
type: property
layer: object model
status: built
synonyms:
rules: GRC-1
compat: LiveCode
platforms: all
---

# endArrow

Whether a line or curve graphic has an arrowhead at its last point; false by default. Its size follows [`arrowSize`](arrowSize.property.md). Applies to: graphics.

## Syntax

```syntax
the endArrow of <graphic>
set the endArrow of <graphic> to true|false
```

## Examples

```xtalk
create graphic "A"
set the style of graphic "A" to "line"
set the endArrow of graphic "A" to true
put the endArrow of graphic "A"
```

```output
true
```

## Related

[`style`](style.property.md), [`points`](points.property.md), [`graphic`](graphic.object.md)
