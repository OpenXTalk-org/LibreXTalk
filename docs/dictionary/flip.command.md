---
name: flip
type: command
layer: core syntax, standard library
status: built
synonyms:
helpers: xtFlipImage
rules: IMG-10
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# flip

Turns an image over, side to side or top to bottom.

## Syntax

```syntax
flip [<image>] horizontal | vertical
```

## Description

`horizontal` swaps left and right; `vertical` swaps top and bottom. Flipping twice the same way gives the first picture back. With no image named, the selected one is flipped.

An image that only shows a file can't be flipped: [`import`](import.command.md) its picture first. Not built yet: flipping only what the Select paint tool has selected.

## Examples

```xtalk
create image "Dot"
set the rect of image "Dot" to 0,0,2,1
set the alphaData of image "Dot" to numToByte(0) & numToByte(255)
flip image "Dot" horizontal
put byteToNum(byte 1 of the alphaData of image "Dot")
```

```output
255
```

## Related

[`rotate`](rotate.command.md), [`crop`](crop.command.md)
