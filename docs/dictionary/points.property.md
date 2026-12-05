---
name: points
type: property
layer: object model
status: built
synonyms:
rules: GRC-11, GRC-2
compat: LiveCode
platforms: all
---

# points

The points of a line, polygon, or curve graphic: one `x,y` a line, in card coordinates, joined in order; an empty line starts a new piece. Setting them fits the graphic's rect around them, with room for half the line on each side; moving or resizing the graphic moves and stretches them. A graphic keeps its points as they are dragged or added in [`editMode`](editMode.property.md) `polygon`; when one is made a curve, which points can't hold, they become the graphic's [`SVGPath`](SVGPath.property.md) and are empty. Applies to: graphics.

## Syntax

```syntax
the points of <graphic>
set the points of <graphic> to <points>
```

## Examples

```xtalk
create graphic "Path"
set the style of graphic "Path" to "line"
set the points of graphic "Path" to "10,10" & return & "50,40"
put the rect of graphic "Path"
```

```output
9,9,51,41
```

## Related

[`style`](style.property.md), [`SVGPath`](SVGPath.property.md), [`editMode`](editMode.property.md), [`graphic`](graphic.object.md)
