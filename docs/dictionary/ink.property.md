---
name: ink
type: property
layer: object model, backend
status: built
synonyms:
rules: PRT-19
compat: LiveCode, OpenXTalk
platforms: all
---

# ink

How the colors of a control or a group are combined with what is under it.

## Syntax

```syntax
the ink of <control>
set the ink of <control> to <inkName>
```

## Description

`srcCopy` at first: it is simply drawn over what is there. All of OpenXTalk's names can be set, and are kept in its stack files.

Drawn: `blendPlus`, `blendMultiply`, `blendScreen`, `blendOverlay`, `blendDarken`, `blendLighten`, `blendDodge`, `blendBurn`, `blendHardLight`, `blendSoftLight`, `blendDifference`, and `blendExclusion`, which are the blend modes of drawing programs; `reverse`, which turns the colors under it to their opposites; `notSrcCopy`, its own colors turned to their opposites; and `noop` and `blendDst`, which show nothing of it. The others are kept, but drawn as `srcCopy` is. The [`blendLevel`](blendLevel.property.md) comes after the ink.

## Examples

```xtalk
create graphic "Marker"
put the ink of graphic "Marker"
set the ink of graphic "Marker" to "blendmultiply"
put the ink of graphic "Marker"
```

```output
srcCopy
blendMultiply
```

## Related

[`blendLevel`](blendLevel.property.md)
