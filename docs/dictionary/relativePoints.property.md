---
name: relativePoints
type: property
layer: object model
status: built
synonyms:
rules: GRC-32
compat: LiveCode, OpenXTalk
platforms: all
---

# relativePoints

A graphic's points counted from their own top left, one a line. Applies to: graphics.

## Syntax

```syntax
the relativePoints of <graphic>
set the relativePoints of <graphic> to <points>
```

## Description

Moving the graphic doesn't change them, so they can be kept as a shape. Setting them gives the graphic a new shape with the points' top left where it was.

## Examples

```xtalk
create graphic "Line"
set the style of graphic "Line" to "polygon"
set the points of graphic "Line" to "10,10" & return & "50,30"
put the relativePoints of graphic "Line"
```

```output
0,0
40,20
```

## Related

[`points`](points.property.md)
