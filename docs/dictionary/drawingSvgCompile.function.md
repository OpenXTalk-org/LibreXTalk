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

Set an image's `text` to the result. It is the SVG itself as binary data, not a compiled drawing as in LiveCode, so the program that shows the stack draws it. Text that isn't SVG is an error.

## Examples

```xtalk
create image "Dot"
put "<svg viewBox='0 0 10 10'><circle cx='5' cy='5' r='4'/></svg>" into tSVG
set the text of image "Dot" to drawingSvgCompile(tSVG)
put char 1 to 4 of the text of image "Dot"
```

```output
<svg
```

## Related

[`drawingSvgCompileFile`](drawingSvgCompileFile.function.md), [`text`](text.property.md)
