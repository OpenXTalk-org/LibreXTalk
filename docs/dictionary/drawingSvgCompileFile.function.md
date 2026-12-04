---
name: drawingSvgCompileFile
type: function
layer: standard library
status: built
synonyms:
rules: DRW-2
compat: LiveCode
platforms: all
---

# drawingSvgCompileFile

An SVG file, ready to be the picture of an image.

## Syntax

```syntax
drawingSvgCompileFile(<path>)
```

## Description

The same as `drawingSvgCompile` with the file's contents. A file that can't be read is an error.

## Examples

```xtalk
try
  put drawingSvgCompileFile("no such file.svg")
catch tError
  put "That file can't be read."
end try
```

```output
That file can't be read.
```

## Related

[`drawingSvgCompile`](drawingSvgCompile.function.md), [`url`](url.keyword.md)
