---
name: softReturn
type: constant
layer: core syntax
status: built
synonyms:
rules: TBL-11
compat:
platforms: all
---

# softReturn

The soft return: the vertical tab character (11), `numToChar(11)`. In a table, it breaks a line inside a [`cell`](cell.chunk.md) without starting a row, since rows are separated by returns.

## Syntax

```syntax
softReturn
```

## Description

A table field draws it as a line break inside its cell, and the row grows to fit. When a person edits a cell, Shift-Return or Option-Return types one; Return moves to the next row. A return a script puts into a cell with the cell editor's text is kept as a soft return too. FileMaker writes returns inside a field the same way when it exports tab-separated text, so such files come in as tables unchanged. OpenXTalk has no keyword for a soft break; its scripts use `numToChar(11)` or Unicode's line separator, `numToCodepoint(0x2028)`. A table field draws both as a break inside the cell; the cell editor types the vertical tab.

Constants can't be assigned, and win over variables of the same name.

## Examples

```xtalk
put "Ann" & softReturn & "Smith" & tab & "34" into t
put the number of rows of t
put charToNum(softReturn)
```

```output
1
11
```

## Related

[`cell`](cell.chunk.md), [`return`](return.constant.md), [`tab`](tab.constant.md)
