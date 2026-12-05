---
name: drawingSvgCompile
type: function
layer: engine
status: built
synonyms:
rules: DRW-1
compat: LiveCode
platforms: all
---

# drawingSvgCompile

SVG, ready to be the picture of an image.

## Syntax

```syntax
drawingSvgCompile(<svg>)
```

## Description

For scripts written for LiveCode: set an image's `text` to the result, and the SVG becomes the image's `svgXML`. New scripts can set the `svgXML` themselves. The result is the SVG as binary data, not a compiled drawing as in LiveCode. A compiled drawing made by LiveCode, as in an imported stack, is still shown when an image's `text` holds it (DRW-5). Text that isn't SVG is an error.

## Examples

```xtalk
create image "Dot"
put "<svg viewBox='0 0 10 10'><circle cx='5' cy='5' r='4'/></svg>" into tSVG
set the text of image "Dot" to drawingSvgCompile(tSVG)
put char 1 to 4 of the svgXML of image "Dot"
```

```output
<svg
```

## Related

[`drawingSvgCompileFile`](drawingSvgCompileFile.function.md), [`svgXML`](svgXML.property.md)
