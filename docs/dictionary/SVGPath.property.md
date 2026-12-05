---
name: SVGPath
type: property
layer: object model
status: built
synonyms:
rules: GRC-3, GRC-4, GRC-5, GRC-7
compat:
platforms: all
---

# SVGPath

A graphic's shape as SVG path data: what goes between the quotes of `d="..."` in an SVG file.

## Syntax

```syntax
the SVGPath of <graphic>
set the SVGPath of <graphic> to <path data>
```

## Description

The path keeps its own numbers. The box around it, curves included, is stretched to fill the graphic's rect (less half the line on each side, the room `points` leave), so moving or resizing the graphic never changes the text, and a path copied from an SVG file works as it is. It reads back as it was set.

All of SVG's path commands can be used: `M`, `L`, `H`, `V`, `C`, `S`, `Q`, `T`, `A`, and `Z`, in capitals for places in the path's own numbers or in lowercase for distances from the last point. A path can have several pieces, each starting with `M`.

Setting the SVGPath empties the graphic's `points`, and setting the `points` empties the SVGPath: the last one set wins. Setting either to empty empties only itself. While it has a path, the graphic is drawn from it whatever its `style`: its line in the foreColor and lineSize (the line keeps its width when the path is stretched), filled with its backColor if it sets one, following its `fillRule`.

`the effective SVGPath` is the SVGPath, or, when there is none, a path made from the points in the same numbers: each piece (after an empty line) starts with `M`, a line style joins the points with `L`, a polygon closes with `Z`, and a curve passes through them as it is drawn. Setting the SVGPath to it turns points into a path without moving the shape. There is no way back, as points can't hold curves.

Path data that can't be read is an error that says at which character. Applies to: graphics.

## Examples

```xtalk
create graphic "Wave"
set the SVGPath of graphic "Wave" to "M0 0 C0 40 100 40 100 0"
put the points of graphic "Wave" is empty
put the SVGPath of graphic "Wave"
```

```output
true
M0 0 C0 40 100 40 100 0
```

```xtalk
create graphic "Corner"
set the style of graphic "Corner" to "polygon"
set the points of graphic "Corner" to "10,10" & return & "50,10" & return & "10,50"
put the effective SVGPath of graphic "Corner"
```

```output
M10 10 L50 10 L10 50 Z
```

## Related

[`points`](points.property.md), [`fillRule`](fillRule.property.md), [`editMode`](editMode.property.md), [`svgXML`](svgXML.property.md)
