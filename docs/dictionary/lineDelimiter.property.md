---
name: lineDelimiter
type: property
layer: engine
status: built
synonyms: lineDel
rules: DLM-1, DLM-3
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

It belongs to the handler that sets it, as in OpenXTalk (DLM-3): each handler starts with the default, a handler it calls starts with the default too, and when the handler ends, the setting is gone. Code run by `do` shares the setting of the handler that runs it.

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
