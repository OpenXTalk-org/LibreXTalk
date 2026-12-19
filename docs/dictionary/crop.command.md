---
name: crop
type: command
layer: core syntax, standard library
status: built
synonyms:
helpers: xtCropImage
rules: IMG-9, EDM-14
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# crop

Cuts an image's edges off, or adds clear pixels around it, without scaling its picture.

## Syntax

```syntax
crop <image> to <left>,<top>,<right>,<bottom>
```

## Description

The image gets the new rectangle, in the card's coordinates. Pixels outside it are removed for good; where it is larger than the image was, there are transparent pixels, which the paint tools can paint on. To scale the picture instead, set the image's [`rect`](rect.property.md).

With the pointer tool, hold down Option (Alt) and drag a handle of a selected image to do the same with the mouse (EDM-14). `undo` takes that back.

An image that only shows a file can't be cropped, as in OpenXTalk: [`import`](import.command.md) its picture first. A rectangle with no width or height, or more than 64 million pixels, is an error.

## Examples

```xtalk
create image "Sketch"
set the rect of image "Sketch" to 100,100,140,130
-- 20 pixels more to paint on at every side
crop image "Sketch" to 80,80,160,150
put the rect of image "Sketch"
```

```output
80,80,160,150
```

## Related

[`import`](import.command.md), [`export`](export.command.md), [`choose`](choose.command.md)
