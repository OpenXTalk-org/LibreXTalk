---
name: hotSpot
type: property
layer: object model
status: built
synonyms: xHot, yHot
rules: CUR-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# hotSpot

The point of an image that points, when it is used as a cursor. Applies to: images.

## Syntax

```syntax
the hotSpot of <image>
set the hotSpot of <image> to <x>,<y>
set the xHot of <image> to <x>
set the yHot of <image> to <y>
```

## Description

Counted in pixels from `1,1` at the image's top left, where it is at first. `the xHot` and `the yHot` are its two numbers. It is kept in stack files.

## Examples

```xtalk
create image "Aim"
set the hotSpot of image "Aim" to 9,9
put the xHot of image "Aim"
```

```output
9
```

## Related

[`cursor`](cursor.property.md)
