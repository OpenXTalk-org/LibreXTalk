---
name: polySides
type: property
layer: object model
status: built
synonyms:
rules: GRC-1
compat: LiveCode
platforms: all
---

# polySides

The number of sides of a regular polygon graphic (style `regular`), 3 or more; 4 by default. The polygon fills the graphic's rect, its first corner at 3 o'clock, turned clockwise by its [`angle`](angle.property.md). Applies to: graphics.

## Syntax

```syntax
the polySides of <graphic>
set the polySides of <graphic> to <number>
```

## Examples

```xtalk
create graphic "Hex"
set the style of graphic "Hex" to "regular"
set the polySides of graphic "Hex" to 6
put the polySides of graphic "Hex"
```

```output
6
```

## Related

[`style`](style.property.md), [`points`](points.property.md), [`graphic`](graphic.object.md)
