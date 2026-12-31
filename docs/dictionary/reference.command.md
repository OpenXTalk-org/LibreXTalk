---
name: reference
type: command
layer: core syntax, standard library
status: built
synonyms:
helpers: xtReference
rules: MED-8, MED-9, MED-10
compat: libreXTalk
platforms: all
---

# reference

Links an image, an audioClip, or a videoClip to a file, instead of keeping its picture, sound, or movie in the stack.

## Syntax

```syntax
reference <object> from file <path>
```

## Description

The path, or a web address, becomes the object's [`filename`](filename.property.md), and what was embedded is removed, so the stack is smaller but needs the file. The file must be there already: it is read and checked first, and never written or changed. A file that can't be read, or that the object can't show or play, is an error, and nothing is removed. PBM, PGM, and PPM pictures, which no browser draws, can only be embedded.

A relative path is looked for from the defaultFolder, then from the folder the object's stack is saved in.

What is embedded isn't saved anywhere, so to keep a copy, write it to a file first: [`export`](export.command.md) an image, or put a clip's `text` into a `binfile` url.

A web page can read only a web address whose site allows it. To link to another one, which an image can still show, set the `filename`, which checks nothing.

[`embed`](embed.command.md) is the opposite.

## Examples

```xtalk norun
reference image "Logo" from file "logo.png"
-- save an embedded sound, then link to the file
put the text of audioClip "Chime" into url "binfile:chime.wav"
reference audioClip "Chime" from file "chime.wav"
```

## Related

[`embed`](embed.command.md), [`import`](import.command.md), [`export`](export.command.md), [`filename`](filename.property.md)
