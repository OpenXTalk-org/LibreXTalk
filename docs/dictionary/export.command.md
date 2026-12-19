---
name: export
type: command
layer: core syntax, standard library
status: partial
synonyms:
helpers: xtCanExport, xtExportedImage, xtExportToFile, xtSelectedImage, xtPictureAs
rules: IMG-5
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# export

Puts an image's picture into a file or a container, in the format you name.

## Syntax

```syntax
export <image> to file <path> [as PNG | BMP | paint]
export <image> to <container> [as PNG | BMP | paint]
export PNG | BMP | paint to file <path> | <container>
```

## Description

The picture is made at the size the image is shown, so a resized image exports at its new size. With no format it is `paint`, as in OpenXTalk: a PBM when every pixel is black or white, a PGM when all are gray, or a PPM. Only PNG keeps transparent pixels. The last form exports the selected image.

Anything but an image exports nothing: the container is left alone, and `the result` is "export: selected object is not an image". A file that can't be written is an error.

Not built yet: making JPEG and GIF pictures (an image that already holds one, shown at its own size, exports as it is), reading the pixels of JPEG, GIF, WebP, and SVG pictures to export them as something else, mask files, metadata, and `export snapshot`.

## Examples

```xtalk
create image "Dot"
set the rect of image "Dot" to 0,0,4,2
export image "Dot" to tPicture as PNG
put char 2 to 4 of tPicture
create button "B"
export button "B" to tPicture as PNG
put the result
```

```output
PNG
export: selected object is not an image
```

## Related

[`import`](import.command.md), [`imageData`](imageData.property.md)
