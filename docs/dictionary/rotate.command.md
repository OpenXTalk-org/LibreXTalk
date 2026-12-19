---
name: rotate
type: command
layer: core syntax, standard library
status: built
synonyms:
helpers: xtRotateImage
rules: IMG-11
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# rotate

Turns an image by an angle.

## Syntax

```syntax
rotate [<image>] by <degrees>
```

## Description

A positive number turns counterclockwise, a negative one clockwise. The image grows around its center to hold the turned picture; with its [`lockLocation`](lockLocation.property.md) true it keeps its rectangle, and what is outside is cut off. With no image named, the selected one is turned.

Multiples of 90 lose nothing. Other angles change the pixels a little each time, so turn the first picture again instead of turning it many times.

An image that only shows a file can't be turned: [`import`](import.command.md) its picture first. Not built yet: the `angle` of an image, which turns it only as it is shown.

## Examples

```xtalk
create image "Wide"
set the rect of image "Wide" to 50,50,54,52
set the alphaData of image "Wide" to numToByte(255)
rotate image "Wide" by 90
put the rect of image "Wide"
```

```output
51,49,53,53
```

## Related

[`flip`](flip.command.md), [`crop`](crop.command.md)
