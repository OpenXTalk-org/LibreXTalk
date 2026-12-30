---
name: embed
type: command
layer: core syntax, standard library
status: built
synonyms:
helpers: xtEmbedFrom
rules: MED-7
compat: libreXTalk
platforms: all
---

# embed

Keeps the file an image, an audioClip, or a videoClip shows or plays in the stack, instead of a link to it.

## Syntax

```syntax
embed <object>
embed <object> from file <path>
```

## Description

`embed <object>` reads the file or web address in the object's [`filename`](filename.property.md), keeps it in the stack as the object's `text` (an SVG file as an image's `svgXML`), and empties the `filename`. An object that is embedded already is left as it is; one with nothing embedded and no `filename` is an error.

`embed <object> from file <path>` does the same with any file, a path or a web address, in place of what the object has, linked or embedded.

The file is checked and kept as [`import`](import.command.md) does it: AIFF and AU sounds become WAV, and pictures no browser draws become PNG. A file that can't be read, or is of another kind, is an error, and the object stays as it was. The image keeps its size. In a web page, only a web address whose site allows it can be read.

[`reference`](reference.command.md) is the opposite.

## Examples

```xtalk norun
embed image "Logo"
embed image "Logo" from file "logo.png"
-- every image of this card, so the stack needs no files beside it
repeat with i = 1 to the number of images
  if the filename of image i is not empty then embed image i
end repeat
```

## Related

[`reference`](reference.command.md), [`import`](import.command.md), [`filename`](filename.property.md)
