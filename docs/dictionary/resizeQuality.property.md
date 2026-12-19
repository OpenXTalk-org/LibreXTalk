---
name: resizeQuality
type: property
layer: object model, backend
status: built
synonyms: dontDither, paintCompression
rules: IMG-16, IMG-17
compat: LiveCode, OpenXTalk
platforms: all
---

# resizeQuality

How an image's picture is drawn at another size.

## Syntax

```syntax
set the resizeQuality of <image> to {normal | good | best}
put the paintCompression of <image>
```

## Description

`normal` repeats or drops whole pixels, so hard edges stay hard: for pixel art. `good` blends each pixel into the next, and `best` follows a smoother curve: for photos. Any other word changes nothing. `the imageData` and [`export`](export.command.md) give the picture as it is drawn so.

It reads as `normal` until you set it, as in OpenXTalk, but the page draws such an image smoothly; set it to `normal` yourself to see the pixels. On the page, `good` and `best` look the same.

`paintCompression` is the format of the image's picture: `png`, `gif`, `jpeg`, `webp`, or `svg`, or `rle` when it has none. It can't be set.

`dontDither` is for screens of 256 colors, so it is kept and does nothing.

## Examples

```xtalk
create image "Photo"
set the resizeQuality of image "Photo" to "best"
put the resizeQuality of image "Photo" && the paintCompression of image "Photo"
```

```output
best rle
```

## Related

[`imageData`](imageData.property.md), [`export`](export.command.md)
