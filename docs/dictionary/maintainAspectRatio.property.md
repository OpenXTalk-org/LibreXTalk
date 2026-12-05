---
name: maintainAspectRatio
type: property
layer: object model, backend
status: built
synonyms:
rules: GRC-8, WID-1
compat: LiveCode (the SVG Icon widget's)
platforms: all
---

# maintainAspectRatio

Whether a graphic's SVG path keeps its shape when the graphic's rect has another shape.

## Syntax

```syntax
the maintainAspectRatio of <graphic>
set the maintainAspectRatio of <graphic> to {true | false}
```

## Description

False at first, and the path is stretched to fill the rect. When true, the path is drawn as large as fits in the rect, in the middle, as LiveCode's SVG Icon widget draws its icon. An `svgIcon` starts with it true. Applies to: graphics with an [`SVGPath`](SVGPath.property.md).

## Examples

```xtalk
create graphic "Logo"
set the SVGPath of graphic "Logo" to "M0 0 H10 V20 Z"
set the maintainAspectRatio of graphic "Logo" to true
put the maintainAspectRatio of graphic "Logo"
```

```output
true
```

## Related

[`SVGPath`](SVGPath.property.md), [`svgIcon`](svgIcon.object.md)
