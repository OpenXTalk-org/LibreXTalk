---
name: rowDelimiter
type: property
layer: engine
status: built
synonyms: rowDel
rules: DLM-1, DLM-3
compat: LiveCode, OpenXTalk, OpenXION
platforms: all
---

# rowDelimiter

The text that separates rows. Return by default.

## Syntax

```syntax
the rowDelimiter
set the rowDelimiter to <text>
```

## Description

The text that separates a table's rows (DLM-1): what [`row`](line.chunk.md) splits text by, and the rows of [`cell`](cell.chunk.md) and [`column`](column.chunk.md), and what `split ... by row` and `combine ... by row` use (DLM-2). A return by default, so a row is a line unless it is set; it may be several characters but not empty. `rowDel` is OpenXTalk's short form (observed in OXT-Beyond, 2026-12-10; its dictionary doesn't list it). OpenXTalk uses it only for `split` and `combine`; OpenXION's rowDelimiter also splits its row chunks, as libreXTalk's does. A table field on the page is still drawn with returns between rows.

It belongs to the handler that sets it, as in OpenXTalk (DLM-3): each handler starts with the default, a handler it calls starts with the default too, and when the handler ends, the setting is gone. Code run by `do` shares the setting of the handler that runs it.

## Examples

```xtalk
set the rowDel to "#"
put row 2 of "a;b#c;d" && the number of rows of "a#b#"
```

```output
c;d 2
```

## Related

[`columnDelimiter`](columnDelimiter.property.md), [`lineDelimiter`](lineDelimiter.property.md), [`split`](split.command.md)
