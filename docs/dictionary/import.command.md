---
name: import
type: command
layer: core syntax, standard library
status: partial
synonyms:
helpers: xtImportPaint, xtPictureInfo, xtPictureNotes, xtImportSnapshot
rules: IMG-6, IMG-22, SNP-2
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# import

Makes a new image from a picture file, or from a snapshot of an object.

## Syntax

```syntax
import paint from file <path>
import snapshot from [rect <rect> of] <object> [with effects] [at size <width,height>]
```

## Description

The picture is kept in the stack, in a new image on the current card: as large as the picture, in the middle of the card, and named after the file. Its long id is in `it`. PNG, GIF, JPEG, WebP, BMP, PBM, PGM, PPM, and PICT (QuickDraw, version 1 or 2, with or without its 512-byte header, or in a MacBinary, AppleSingle, or BinHex file) files are read; PICT and the portable formats are kept as PNG, as no browser draws them. What a PICT holds that isn't drawn, such as its text, is told as a warning. A file that can't be opened, or isn't a picture, is an error.

`import snapshot` puts a picture of any object in a new image, in the middle of the current card; its long id is in `it`. The object is drawn as [`export snapshot`](export.command.md) draws it.

To show a file without keeping it in the stack, set an image's [`filename`](filename.property.md) instead. Not built yet: `import audioClip`, `import videoClip`, mask files, and snapshots of the screen.

## Examples

```xtalk norun
import paint from file "flowers.jpeg"
put the width of it
import snapshot from button "OK" at size 200,80
```

## Related

[`export`](export.command.md), [`filename`](filename.property.md)
