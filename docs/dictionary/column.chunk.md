---
name: column
type: chunk
layer: engine
status: built
synonyms: columns, col, cols
rules: TBL-6, DLM-1
compat: MediaTalk
platforms: all
---

# column

A table's column: the same cell of every line, where the cells of a line are separated by tabs. The result has one cell a line. `row` is a line of a table: `row 2 of x` is `line 2 of x`. `col` and `row` are MediaTalk's words.

## Syntax

```syntax
column <n> of <text>
column <n> to <m> of <text>
<ordinal> column of <text>
the number of columns in <text>
row <n> of <text>
the number of rows in <text>
```

## Description

The number of columns is the number of cells in the widest line, and `last column` (or `column -1`) is the table's last column, not each line's last cell. A line without that cell gives an empty line; a column no line has reads as empty lines, with a warning (CHK-15). A return at the very end of the text ends the last line rather than starting another.

Putting into a column goes line by line: line 1 of the value goes into row 1's cell, line 2 into row 2's, and so on. Rows are added when the value has more lines, short rows get tabs, and rows past the value's lines get an empty cell (with `before` or `after`, they are left alone). Deleting a column takes its cell, and one tab, from every line. `repeat for each column` walks the columns, and `is among the columns of` compares whole columns.

A cell itself is [`cell`](cell.chunk.md). Cells are split by [`the columnDelimiter`](columnDelimiter.property.md), a tab unless set, and rows by [`the rowDelimiter`](rowDelimiter.property.md), a return unless set (DLM-1).

## Examples

```xtalk
put "Ann" & tab & "34" & return & "Bob" & tab & "27" into people
put column 2 of people
put row 2 of people
put the number of columns of people
```

```output
34
27
Bob	27
2
```

## Related

[`cell`](cell.chunk.md), [`line`](line.chunk.md), [`tabStops`](tabStops.property.md)
