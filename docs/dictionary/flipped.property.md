---
name: flipped
type: property
layer: object model, backend
status: built
synonyms:
rules: GRC-9, WID-1
compat: LiveCode (the SVG Icon widget)
platforms: all
---

# flipped

Whether a graphic's SVG path is drawn upside down.

## Syntax

```syntax
the flipped of <graphic>
set the flipped of <graphic> to {true | false}
```

## Description

False at first. When true, the path is turned top to bottom before its [`angle`](angle.property.md) turns it, and the shape is then fitted to the graphic's rect, as LiveCode's SVG Icon widget does with its icon. The path's text doesn't change. Applies to: graphics with an [`SVGPath`](SVGPath.property.md), and so [`svgIcon`](svgIcon.object.md)s.

## Examples

```xtalk
create svgIcon "Down"
set the iconPath of widget "Down" to "M0 0 L10 0 L5 10 Z"
set the flipped of widget "Down" to true
put the flipped of widget "Down"
```

```output
true
```

## Related

[`angle`](angle.property.md), [`SVGPath`](SVGPath.property.md)
