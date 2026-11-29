---
name: selectedText
type: function
layer: engine, backend
status: built
synonyms: selectedChunk, selectedLine, selectedField
rules: SEL-2, SEL-3
compat: HyperCard, LiveCode
platforms: all
---

# selectedText

What is selected in a field: the text, where it is, its line, and its field.

## Syntax

```syntax
the selectedText
the selectedChunk
the selectedLine
the selectedField
```

## Description

| function | example |
|---|---|
| `the selectedText` | `two` |
| `the selectedChunk` | `char 5 to 7 of field 1` |
| `the selectedLine` | `line 1 of field 1` |
| `the selectedField` | `field 1` |

A selection comes from `select`, `find`, or the person (a web page tells the engine as they select). A field that is not the card's own is named by its id (`field id 7`), so the text always works as a reference. Empty when nothing is selected.

## Examples

```xtalk
create field "F"
put "one two three" into field "F"
select word 3 of field 1
put the selectedText && the selectedChunk
```

```output
three char 9 to 13 of field 1
```

## Related

[`select`](select.command.md), [`foundText`](foundText.function.md)
