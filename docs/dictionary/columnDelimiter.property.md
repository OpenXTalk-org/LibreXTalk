---
name: columnDelimiter
type: property
layer: engine
status: built
synonyms: columnDel
rules: DLM-1, DLM-3
compat: LiveCode, OpenXTalk, OpenXION
platforms: all
---

# columnDelimiter

The text that separates columns. Tab by default.

## Syntax

```syntax
the columnDelimiter
set the columnDelimiter to <text>
```

## Description

The text that separates the cells of a table's rows (DLM-1): what [`cell`](cell.chunk.md) and [`column`](column.chunk.md) split a row by, and what `split ... by column` and `combine ... by column` use (DLM-2). A tab by default; it may be several characters but not empty. `columnDel` is OpenXTalk's short form (observed in OXT-Beyond, 2026-12-10; its dictionary doesn't list it). OpenXTalk uses it only for `split` and `combine`; OpenXION's columnDelimiter also splits its column chunks, as libreXTalk's does. A table field on the page is still drawn with tabs, whatever it is set to.

It belongs to the handler that sets it, as in OpenXTalk (DLM-3): each handler starts with the default, a handler it calls starts with the default too, and when the handler ends, the setting is gone. Code run by `do` shares the setting of the handler that runs it.

## Examples

```xtalk
set the columnDel to ";"
put "a;b" & return & "c;d" into t
put cell 2,1 of t && column 1 of t
```

```output
b a
c
```

## Related

[`rowDelimiter`](rowDelimiter.property.md), [`cell`](cell.chunk.md), [`column`](column.chunk.md), [`split`](split.command.md)
