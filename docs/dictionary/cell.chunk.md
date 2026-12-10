---
name: cell
type: chunk
layer: engine
status: built
synonyms:
rules: TBL-7, TBL-8, DLM-1
compat: OpenXTalk, MediaTalk
platforms: all
---

# cell

One cell of a table: a piece of one row, between tabs unless the columnDelimiter is set.

## Syntax

```syntax
cell <column>,<row> of <text>
cell <row>,<column> of <field>   -- when its mediaTalkAddressing is true
```

## Description

`cell a,b` is column a of row b: OpenXTalk names a table's cells by column, then row. In a field whose [`mediaTalkAddressing`](mediaTalkAddressing.property.md) is true (as MediaTalk's `dataSheet` and `pickList` are made), it is row a, column b, as in MediaTalk. The field decides when the script runs; text that isn't a field directly (a variable, or `line 3 of field 1`) always uses column, then row.

Cells are split by [`the columnDelimiter`](columnDelimiter.property.md) and rows by [`the rowDelimiter`](rowDelimiter.property.md), a tab and a return unless set (DLM-1). Putting into a cell past the end adds the rows and cells needed. Reading one that doesn't exist gives empty (CHK-15).

## Examples

```xtalk
put "a" & tab & "b" & return & "c" & tab & "d" into t
put cell 2,1 of t
put "X" into cell 3,2 of t
put line 2 of t
```

```output
b
c	d	X
```

## Related

[`column`](column.chunk.md), [`mediaTalkAddressing`](mediaTalkAddressing.property.md)
