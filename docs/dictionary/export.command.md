---
name: export
type: command
layer: core syntax, standard library
status: partial
synonyms:
helpers: xtCanExport, xtExportedImage, xtExportToFile, xtSelectedImage, xtPictureAs, xtSnapshotAs, xtSnapshotToFile
rules: IMG-5, IMG-12, SNP-1, DRW-8
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# export

Puts an image's picture, or a snapshot of any object, into a file or a container, in the format you name.

## Syntax

```syntax
export <image> to file <path> | <container> [as PNG | JPEG | GIF | BMP | paint]
export <image> to file <path> | <container> as PNG | GIF with standard palette
export <image> to file <path> | <container> as PNG | GIF with optimized palette
export <image> to file <path> | <container> as PNG | GIF with <number> color [optimized] palette
export <image> to file <path> | <container> as PNG | GIF with palette <colors>
export PNG | JPEG | GIF | BMP | paint to file <path> | <container>
export snapshot from [rect <rect> of] <object> [with effects] [at size <width,height>] to file <path> | <container> [as <format>]
```

## Description

The picture is made at the size the image is shown, so a resized image exports at its new size. With no format it is `paint`, as in OpenXTalk: a PBM when every pixel is black or white, a PGM when all are gray, or a PPM. The last form exports the selected image.

PNG keeps every pixel, partly clear ones too. GIF keeps up to 256 colors, and a pixel is either clear or solid. JPEG is for photos: [`the JPEGQuality`](JPEGQuality.property.md) says how much it keeps, and clear pixels go on white.

A palette limits the picture's colors (IMG-12); each pixel takes the nearest one. `standard` is a fixed set of 256, `optimized` the best 256 for the picture, or the number you give, and `<colors>` is your own list, up to 256, one a line. Clear pixels use one of the 256.

Anything but an image exports nothing: the container is left alone, and `the result` is "export: selected object is not an image". A file that can't be written is an error.

`export snapshot` draws any object: a button, a field, a group, a card, or a stack (the card it shows). It is drawn as if nothing else were there, so clear where it is clear, even if it is hidden or on another card. `rect` keeps only that part, in the card's coordinates; `at size` draws it larger or smaller; `with effects` keeps its drop shadow and other graphic effects. Only a program that draws stacks can take one: the page and the apps, not `xt`. Players and browsers come out empty.

An image that holds SVG or a drawing is drawn at the size it is shown, so it too needs a program that draws stacks.

Not built yet: dithering, mask files, metadata, and snapshots of the screen.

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

```xtalk norun
-- Few colors make a small file.
export image "Logo" to file "logo.gif" as GIF with 16 color palette
export image "Logo" to file "duo.png" as PNG with palette "navy" & return & "white"
-- A small picture of a card.
export snapshot from this card at size 128,96 to file "card.png" as PNG
```

## Related

[`import`](import.command.md), [`imageData`](imageData.property.md)
