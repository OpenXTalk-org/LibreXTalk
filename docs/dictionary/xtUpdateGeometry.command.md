---
name: xtUpdateGeometry
type: command
layer: standard library
status: built
synonyms: revUpdateGeometry
helpers: xtGeometryCard, xtGeometryControls, xtGeometryTo, xtGeometryFrom, xtGeometryNamed, xtGeometrySize, xtGeometryPlace, xtGeometryLimit, xtGeometryFit, xtGeometryText, xtGeometryStay, xtGeometryKeep, xtEdited
rules: GEO-1, GEO-2, GEO-3, GEO-4, GEO-5, GEO-6, LCN-1
compat: LiveCode
platforms: all
---

# xtUpdateGeometry

Moves and resizes the card's controls to fit the window, by their geometry settings.

## Syntax

```syntax
xtUpdateGeometry
revUpdateGeometry
```

## Description

`revUpdateGeometry`, as scripts written for LiveCode call it, does the same: the engine sends it here.

This happens by itself when the window is resized and when a card opens, so it is needed only where a script locks messages, or handles `resizeStack` without passing it.

The settings are those of OpenXTalk's and LiveCode's Geometry pane, in each control's `cREVGeometry`. A control keeps its center (`moveH`, `moveV`) or its edges (`scaleLeft`, `scaleTop`, `scaleRight`, `scaleBottom`) at a distance from a side of the card or of another control: in pixels, or as a share of the window's size.

Other settings limit this:

- `minWidth`, `maxWidth`, `minHeight`, and `maxHeight` limit a control that stretches.
- `minLeft`, `maxRight`, `minTop`, and `maxBottom` are places its edges don't pass.
- `dontClipText` makes a button or field grow rather than cut off its text. With `showHScroll` or `showVScroll`, a field scrolls in that direction instead.

## Examples

```xtalk
create button "Close"
put true into g["Master"]
put true into g["Master,moveH"]
put true into g["Master,moveHAbsolute"]
put "card" into g["Master,moveHObjectRef"]
put "Right" into g["Master,moveHObjectSide"]
put -60 into g["Master,moveHDistance"]
set the cREVGeometry of button "Close" to g
set the left of button "Close" to 0
xtUpdateGeometry
put (the width of this stack) - item 1 of the loc of button "Close"
```

```output
60
```

## Related

[`xtCacheGeometry`](xtCacheGeometry.command.md)
