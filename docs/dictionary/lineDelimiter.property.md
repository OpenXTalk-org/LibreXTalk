---
name: lineDelimiter
type: property
layer: engine
status: built
synonyms: lineDel
rules: DLM-1
compat: LiveCode, OpenXTalk, SenseTalk
platforms: all
---

# lineDelimiter

The text that separates lines. Return by default.

## Syntax

```syntax
the lineDelimiter
set the lineDelimiter to <text>
```

## Description

The text that separates [lines](line.chunk.md) (DLM-1). A return by default; it may be several characters but not empty. `lineDel` is OpenXTalk's short form. It counts for `line` chunks, `repeat for each line`, `sort lines`, `filter lines`, `lineOffset` and `is among the lines of`, but not for a field's own lines, as `the clickLine` names them.

Like the [`itemDelimiter`](itemDelimiter.property.md), it stays set until a script sets it again; in OpenXTalk it goes back to its default when the handler that set it ends, which libreXTalk doesn't do yet.

## Examples

```xtalk
set the lineDel to "|"
put line 2 of "a|b|c" && the number of lines of "a|b|"
```

```output
b 2
```

## Related

[`line`](line.chunk.md), [`rowDelimiter`](rowDelimiter.property.md)
