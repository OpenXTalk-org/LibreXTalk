---
name: combine
type: command
layer: engine
status: built
synonyms:
rules: ARR-11, DLM-2
compat: LiveCode, OpenXTalk
platforms: all
---

# combine

Joins an array back into text, the reverse of split.

## Syntax

```syntax
combine <container> by | using | with <delimiter>
combine <container> by <delimiter> and <delimiter>
combine <container> by | using | with row | column
```

## Description

Elements are joined in key order.

`by row` and `by column` make a table, as in OpenXTalk (DLM-2), from an array whose keys are numbers, taken in number order: by row, the elements are the rows, joined by [`the rowDelimiter`](rowDelimiter.property.md); by column, each element is a column with one cell a row, and row k of the table is cell k of every column, joined by [`the columnDelimiter`](columnDelimiter.property.md). A key that isn't a number is an error.

## Examples

```xtalk
put ["a", "b", "c"] into t
combine t by "-"
put t
```

```output
a-b-c
```

## Related

[`split`](split.command.md)
