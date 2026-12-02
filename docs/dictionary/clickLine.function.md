---
name: clickLine
type: function
layer: engine, backend
status: built
synonyms: clickText, clickChunk, clickCharChunk, clickField
rules: EVT-5
compat: HyperCard, LiveCode
platforms: all
---

# clickLine

Where the last click landed in a field's text.

## Syntax

```syntax
the clickLine
the clickText
the clickChunk
the clickCharChunk
the clickField
```

## Description

When the person clicks in a field, usually a locked one used as a list, these tell a `mouseUp` handler what was clicked:

- `the clickLine`: the line, as `line 2 of field 1`, so `value(the clickLine)` is its text;
- `the clickText`: the word clicked, or empty between words;
- `the clickChunk`: the word as `char 7 to 10 of field 1`;
- `the clickCharChunk`: the character, as `char 7 to 7 of field 1`;
- `the clickField`: the field, as `field 1`.

A field that is not the card's own is named by its id. A click anywhere else empties them all. With no backend they are empty.

## Examples

```xtalk
put "[" & the clickLine & "]"
```

```output
[]
```
