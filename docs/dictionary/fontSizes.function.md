---
name: fontSizes
type: function
layer: engine
status: built
synonyms: fontStyles
rules: FNT-7
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# fontSizes

`the fontSizes` of a font are the sizes it can be drawn at, and its `fontStyles` the styles, one per line.

## Syntax

```syntax
the fontSizes of <font>
fontStyles(<font>, <size>)
```

## Description

Every font libreXTalk draws can be any size, which is written `0`, and every one can be plain, bold, italic, or both. So the answers are the same for every font; they are here for scripts that build a Text menu from them. In OXT-Beyond on macOS fontSizes gives empty and fontStyles only `plain`.

With `"faces"` as a third parameter, OXT-Beyond gives the names of the family's faces; here that gives empty.

## Examples

```xtalk
put the fontSizes of "Arial"
put line 2 of fontStyles("Arial", 0)
```

```output
0
bold
```

## Related

[`fontNames`](fontNames.function.md)
