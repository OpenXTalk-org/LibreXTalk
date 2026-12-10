---
name: split
type: command
layer: engine
status: built
synonyms:
rules: ARR-10, ARR-12, DLM-2
compat: LiveCode, OpenXTalk
platforms: all
---

# split

Cuts text into an array: by one delimiter into a numbered list, or by two into keys and values.

## Syntax

```syntax
split <container> by | using | with <delimiter>
split <container> by <delimiter> and <delimiter>
split <container> by <delimiter> as set
split <container> by | using | with row | column
```

## Description

A delimiter at the very end makes no empty last element. With two delimiters, each piece is cut at its first second delimiter into a key and a value.

`by row` and `by column` treat the text as a table, as in OpenXTalk (DLM-2): by row, each element is a row, split by [`the rowDelimiter`](rowDelimiter.property.md); by column, element k is the k-th cell of every row (cells split by [`the columnDelimiter`](columnDelimiter.property.md)), joined by the rowDelimiter. The keys are 1, 2, 3, and so on.

## Examples

```xtalk
put "red,green" into t
split t by comma
put t[2]
put "name:Ada" & return & "lang:Rust" into d
split d by return and colon
put d["lang"]
```

```output
green
Rust
```

## Related

[`combine`](combine.command.md), [`array`](array.keyword.md)

`as set` makes each piece a key whose value is `true`, so repeated pieces become one key (ARR-12).

```xtalk
put "red,green,red" into t
split t by comma as set
put the keys of t
```

```output
green
red
```
