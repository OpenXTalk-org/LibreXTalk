---
name: import
type: command
layer: core syntax, standard library
status: partial
synonyms:
helpers: xtImportPaint, xtPictureInfo
rules: IMG-6
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# import

Makes a new image from a picture file.

## Syntax

```syntax
import paint from file <path>
```

## Description

The picture is kept in the stack, in a new image on the current card: as large as the picture, in the middle of the card, and named after the file. Its long id is in `it`. PNG, GIF, JPEG, WebP, BMP, PBM, PGM, and PPM files are read. A file that can't be opened, or isn't a picture, is an error.

To show a file without keeping it in the stack, set an image's [`filename`](filename.property.md) instead. Not built yet: `import audioClip`, `import videoClip`, mask files, and `import snapshot`.

## Examples

```xtalk norun
import paint from file "flowers.jpeg"
put the width of it
```

## Related

[`export`](export.command.md), [`filename`](filename.property.md)
