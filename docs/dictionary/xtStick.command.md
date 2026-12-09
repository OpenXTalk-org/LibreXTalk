---
name: xtStick
type: command
layer: standard library
category: ide
status: built
synonyms:
rules: GEO-1, MSG-5, IDE-1
compat:
platforms: all
---

# xtStick

Makes a control follow its window's right or bottom edge as the window is resized, by the geometry library's settings.

## Syntax

```syntax
xtStick <long id>, <settings>
```

## Description

Each setting, separated by commas, is a piece and its distance in pixels: `scaleRight` and `moveH` from the card's right edge, `scaleTop`, `scaleBottom`, and `moveV` from its bottom edge. `"scaleRight -2,scaleBottom -2"` keeps a field 2 pixels in from the right and bottom as the window grows and shrinks; `"moveH -37"` keeps a button's center 37 pixels from the right. A move is measured to the control's center.

It writes the control's `cREVGeometry` property, which the geometry library reads when the stack is resized ([`xtUpdateGeometry`](xtUpdateGeometry.command.md)); the IDE's stacks use it for their own controls (the Message Box, the Dictionary), and an add-on can use it for a resizable window of its own.

## Examples

```xtalk
create field "Notes"
set the rect of field "Notes" to 0, 0, 200, 100
xtStick the long id of field "Notes", "scaleRight 0,scaleBottom 0"
put the keys of the cREVGeometry of field "Notes" is not empty
```

```output
true
```

## Related

[`xtUpdateGeometry`](xtUpdateGeometry.command.md), [`xtShowDictionary`](xtShowDictionary.command.md)
