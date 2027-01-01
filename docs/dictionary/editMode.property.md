---
name: editMode
type: property
layer: object model
status: built
synonyms:
rules: EDM-12, GRC-6, GRC-11, GRC-12, GRC-13, GRC-14, GRC-33, GRD-7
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

A graphic with an [`SVGPath`](SVGPath.property.md) has handles on its path instead: a square on the end of each segment, and a round one on each of a curve's control points, joined by a thin handlebar to the point it belongs to. Dragging a point takes its handlebars along. The path is written again, each command keeping its letter, and the graphic's rect follows it at the same scale, so the rest of the shape stays where it is.

Option-double-click (Alt-double-click) a point to make it curved, with two control points along the line through the points on either side, or straight again. A graphic keeps its `points` until one of them is curved: points can't hold curves, so the graphic then gets a path drawn where the points were, and its points are empty. Option-double-click (Alt-double-click) the line to add a point there; a curve is split into two curves of the same shape. `undo` takes either back. A plain double-click leaves the point as it is. The point an Option-double-click switched stays selected, its handle filled, until a third click or a click elsewhere. While Option is held, the cursor shows what an Option-double-click will do: over a point, a corner-and-curve cursor; near the line, a pen with a plus.

With `fillGradient` or `strokeGradient`, a graphic that has that gradient shows handles at its `from` (square), `to` (round), and `via` (a diamond) points, with lines from `from` to the other two, as OpenXTalk does; dragging one moves that point of the gradient, and `undo` takes it back (GRD-7).

In the IDE, a right click on a control has Edit Points, Edit Fill Gradient, Edit Line Gradient, and No Editing Handles. The one in use has a check mark, and choosing it again turns it off. They are gray unless only graphics are selected, and one that has nothing to show, as a gradient the graphics don't have, is gray too.

Applies to: graphics.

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
