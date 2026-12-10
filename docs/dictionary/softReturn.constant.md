---
name: softReturn
type: constant
layer: core syntax
status: built
synonyms: sr
rules: TBL-11, TBL-12
compat:
platforms: all
---

# softReturn

The soft return: the vertical tab character (11), `numToChar(11)`. In a table, it breaks a line inside a [`cell`](cell.chunk.md) without starting a row, since rows are separated by returns.

## Syntax

```syntax
softReturn
sr
```

## Description

A table field draws it as a line break inside its cell, and the row grows to fit. When a person edits a cell, Shift-Return or Option-Return types one; Return moves to the next row. A return a script puts into a cell with the cell editor's text is kept as a soft return too. FileMaker writes returns inside a field the same way when it exports tab-separated text, so such files come in as tables unchanged. OpenXTalk has no keyword for a soft break; its scripts use `numToChar(11)` or Unicode's line separator, `numToCodepoint(0x2028)`. A table field draws both as a break inside the cell; the cell editor types the vertical tab.

`sr` is its short form, as `cr` is for `return` (TBL-12). OpenXTalk has neither name, so a script from it may already use `sr` or `softReturn` as a variable, and must run unchanged: unlike other constants, these two give way to a variable. Where a script declares or sets a variable of that name, it is the variable; where no such variable has a value, it is the soft return.

## Examples

```xtalk
put "Ann" & softReturn & "Smith" & tab & "34" into t
put the number of rows of t
put charToNum(softReturn) && charToNum(sr)
```

```output
1
11 11
```

## Related

[`cell`](cell.chunk.md), [`return`](return.constant.md), [`tab`](tab.constant.md)
