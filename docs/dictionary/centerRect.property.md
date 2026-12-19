---
name: centerRect
type: property
layer: object model, backend
status: built
synonyms:
rules: IMG-18
compat: LiveCode, OpenXTalk
platforms: all
---

# centerRect

The part of an image's picture that stretches when the image is resized.

## Syntax

```syntax
set the centerRect of <image> to <left,top,right,bottom>
set the centerRect of <image> to empty
```

## Description

The rect is in the picture's own pixels, from its top left corner. When the image is larger than its picture, that part stretches both ways, the sides beside it stretch one way, and the corners keep their size. So one small picture can frame boxes of any size.

Empty, the default, stretches the whole picture. So does a rect that isn't inside the picture. It changes only how the image is drawn: `the imageData` and [`export`](export.command.md) stretch the whole picture. To keep what is drawn, use `export snapshot`.

## Examples

```xtalk
create image "Frame"
set the centerRect of image "Frame" to 8,8,24,24
put the centerRect of image "Frame"
```

```output
8,8,24,24
```

## Related

[`rect`](rect.property.md), [`resizeQuality`](resizeQuality.property.md), [`export`](export.command.md)
