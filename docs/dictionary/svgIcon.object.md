---
name: svgIcon
type: object
layer: standard library, backend
status: partial
synonyms: svgIcons, iconPath, iconPresetName
rules: WID-1, WID-2, WID-3, SVI-4, SVI-5
compat: LiveCode, OpenXTalk (the SVG Icon widget, com.livecode.widget.svgpath)
platforms: all
---

# svgIcon

An icon drawn from an SVG path: libreXTalk's stand-in for the SVG Icon widget of LiveCode and OpenXTalk. A standard kind defined in the standard library with `part svgIcon extends graphic`.

## Syntax

```syntax
create svgIcon [<name>]
the iconPath of <svgIcon>
set the iconPath of <svgIcon> to <path data>
```

## Description

An svgIcon is a graphic whose [`SVGPath`](SVGPath.property.md) is its icon. It has no line, so the path is filled with its foreColor (GRC-8), and it keeps its shape in its rect ([`maintainAspectRatio`](maintainAspectRatio.property.md)). Scripts reach it as `widget "Name"`, as they do the widget, and `the target` is the icon itself.

It has the widget's properties:

- `iconPath`: the path, which is the graphic's SVGPath. Setting either empties `iconPresetName`. A new icon is a star (SVI-5).
- `iconPresetName`: an icon of a loaded [family](iconFamilies.function.md), as `"Airbrush"` or `"OXTide/Airbrush"`; `Star` in a new icon. The family OXTide is there from the start. A name that isn't found empties the path. LiveCode's own set isn't included, but a stack from LiveCode keeps its icons all the same, because the widget saves its path.
- `hilite` (or `highlight`, `hilited`): while true, the icon is filled with its hiliteColor.
- `fillRule`: `non-zero` and `even-odd`, as the widget writes them, or `nonzero` and `evenodd`.
- [`flipped`](flipped.property.md) and [`angle`](angle.property.md): upside down, then turned clockwise, as a graphic's path is (GRC-9).

A LiveCode or OpenXTalk stack opens with its SVG Icon widgets as svgIcons (WID-3); `the result` says so.

## Examples

```xtalk
create svgIcon "Play"
set the iconPath of widget "Play" to "M0 0 L10 5 L0 10 Z"
put the SVGPath of widget "Play"
put the lineSize of widget "Play"
```

```output
M0 0 L10 5 L0 10 Z
0
```

## Related

[`SVGPath`](SVGPath.property.md), [`OnCreate`](OnCreate.message.md), [`OnLoad`](OnLoad.message.md)
