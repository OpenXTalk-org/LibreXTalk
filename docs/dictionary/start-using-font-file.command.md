---
name: start using font file
type: command
layer: engine, host
status: built
synonyms: stop using font file
helpers: xtFontFamilies, xtFontData
rules: FNT-8, FNT-9
compat: LiveCode
platforms: all
---

# start using font file

Loads the fonts of a font file, for this program only, without installing them. `stop using font file` lets go of them.

## Syntax

```syntax
start using font file <path> [globally]
stop using font file <path>
```

## Description

The file is a TrueType or OpenType font (`.ttf`, `.otf`) or a collection (`.ttc`). Its fonts are then in [`the fontNames`](fontNames.function.md), and any `textFont` can name them: for a language whose letters are in no installed font, for example. Text in the font is drawn, measured, printed, and shown in snapshots with it.

Several files can share a family, as a regular and a bold one do; each `textStyle` gets the one that fits. A variable font gives every weight it has.

`the result` is empty, or `can't load font file` when the file isn't there or isn't a font. Loading a file again reads it anew. [`the fontFilesInUse`](fontFilesInUse.property.md) lists the files.

`globally` gives the font to every program in LiveCode, outside Linux. Here it is loaded for this program only, and a warning says so.

Reading the file needs the same permission as `url "file:..."`. Not yet: web fonts (WOFF). To keep a font in a stack, see [`embed font file`](embed-font-file.command.md).

## Examples

```xtalk
start using font file "nowhere.ttf"
put the result
```

```output
can't load font file
```

## See also

[`the fontFilesInUse`](fontFilesInUse.property.md), [`the fontNames`](fontNames.function.md), [`textFont`](textFont.property.md), [`textOutlines`](textOutlines.function.md)
