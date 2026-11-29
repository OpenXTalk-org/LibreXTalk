---
name: foundText
type: function
layer: engine
status: built
synonyms: foundChunk, foundLine, foundField
rules: FND-2
compat: HyperCard, LiveCode
platforms: all
---

# foundText

What the last `find` found: the text, where it is, its line, and its field. Empty when it found nothing.

## Syntax

```syntax
the foundText
the foundChunk
the foundLine
the foundField
```

## Examples

```xtalk
create field "Notes"
put "first line" & return & "the second line" into field "Notes"
find "second"
put the foundText && the foundLine
```

```output
second line 2 of field 1
```

## Related

[`find`](find.command.md), [`selectedText`](selectedText.function.md)
