---
name: editMode
type: property
layer: object model
status: built
synonyms:
rules: EDM-12
compat: LiveCode
platforms: all
---

# editMode

What handles a graphic shows: `none`, `polygon`, `strokeGradient`, or `fillGradient`.

## Syntax

```syntax
the editMode of <graphic>
set the editMode of <graphic> to {none | polygon | strokeGradient | fillGradient}
```

## Description

`none` at first. With `polygon`, a handle is shown at each of the graphic's `points`, whatever the tool, and dragging one moves that point; the graphic's rect then fits the points again. `undo` takes the move back.

The gradient modes are kept, but show nothing yet: graphics have no gradients. Applies to: graphics.

## Examples

```xtalk
create graphic "Star"
set the editMode of graphic "Star" to "Polygon"
put the editMode of graphic "Star"
```

```output
polygon
```

## Related

[`points`](points.property.md), [`undo`](undo.command.md)
