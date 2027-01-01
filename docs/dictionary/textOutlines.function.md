---
name: textOutlines
type: function
layer: standard library
status: built
synonyms: 
helpers: xtTextOutlines
rules: OUT-1, OUT-2, OUT-3, OUT-4, OUT-5
compat: libreXTalk
platforms: all
---

# textOutlines

Text turned into outlines: its letters as one SVG path.

## Syntax

```syntax
textOutlines(<text>, <font file>, [<size>])
```

## Description

Set a graphic's [`SVGPath`](SVGPath.property.md) to the result, and the letters can have any fill, gradient, pattern, or effect a graphic can have, and stretch with it.

The font is a TrueType or OpenType file (`.ttf` or `.otf`): its path, its contents, as `url "binfile:..."` gives them, or the name of a font loaded with [`start using font file`](start-using-font-file.command.md). The size is in pixels, 12 unless given. The path starts at the top left corner of the first line, and each return starts a new line. Letters stand closer where the font says so (kerning). A letter the font doesn't have is its "missing" box.

A web page can't read the files of most installed fonts, so ask the person for one with `answer file`, or carry it in the stack. Not yet: joined letters and right-to-left text, as Arabic needs; web fonts (WOFF). Some fonts' licenses limit what their outlines may be used for.

Text outlines are an add-in: a program built without them, to be smaller, gives an error saying so.

## Examples

```xtalk
try
  put textOutlines("Hi", "no such font.ttf", 48)
catch tError
  put tError
end try
```

```output
textOutlines: can't read the font file "no such font.ttf"
```

## Related

[`SVGPath`](SVGPath.property.md), [`svgIcon`](svgIcon.object.md)
