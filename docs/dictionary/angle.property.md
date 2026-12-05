---
name: angle
type: property
layer: object model, backend
status: partial
synonyms:
rules: GRC-9, WID-1
compat: LiveCode (graphics, and the SVG Icon widget)
platforms: all
---

# angle

How many degrees a graphic's SVG path is turned, clockwise.

## Syntax

```syntax
the angle of <graphic>
set the angle of <graphic> to <degrees>
```

## Description

0 at first. The path is turned about its own 0,0, after [`flipped`](flipped.property.md) has turned it upside down, and the turned shape is then fitted to the graphic's rect, as LiveCode's SVG Icon widget turns its icon. So a tall icon turned 90 degrees fills a wide rect. The angle reads back as it was set: 370 stays 370.

In LiveCode, the angle also turns a regular polygon, and on an oval it is where the arc starts; libreXTalk doesn't do those yet. Applies to: graphics with an [`SVGPath`](SVGPath.property.md), and so [`svgIcon`](svgIcon.object.md)s.

## Examples

```xtalk
create svgIcon "Arrow"
set the iconPath of widget "Arrow" to "M0 0 L10 5 L0 10 Z"
set the angle of widget "Arrow" to 90
put the angle of widget "Arrow"
```

```output
90
```

## Related

[`flipped`](flipped.property.md), [`SVGPath`](SVGPath.property.md), [`maintainAspectRatio`](maintainAspectRatio.property.md)
