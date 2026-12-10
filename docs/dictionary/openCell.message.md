---
name: openCell
type: message
layer: backend
status: built
synonyms: closeCell
rules: TBL-9, TBL-10
compat: MediaTalk
platforms: web
---

# openCell

Sent to an unlocked table field when a person starts editing one of its cells; `closeCell` is sent when they leave the cell after changing it. From MediaTalk's dataSheet.

## Syntax

```syntax
on openCell <a>, <b>
on closeCell <a>, <b>
```

## Description

A field with the `table` [style](style.property.md) whose `lockText` is false has its cells edited in place: a click on a cell opens an editor over it, with its text selected. Return keeps the text and moves down a row; Tab and Shift-Tab move across (on to the next row, or back to the one before, at the ends); a click elsewhere keeps the text; Escape leaves the cell as it was. Shift-Return and Option-Return type a [`softReturn`](softReturn.constant.md), a line break inside the cell. A tab typed into a cell becomes a space. Editing past the last row adds rows.

The parameters are the cell's numbers in the order [`cell a,b`](cell.chunk.md) uses for this field: column and row, or row and column when its [`mediaTalkAddressing`](mediaTalkAddressing.property.md) is true (as in a `dataSheet`). So `cell a, b of me` in the handler is the cell. By the time `closeCell` arrives, the new text is in the field. Leaving a cell unchanged sends no `closeCell`.

The page draws and edits cells; the terminal has no fields to edit.

## Examples

```xtalk
create field "Scores"
set the style of field "Scores" to "table"
put the lockText of field "Scores"
```

```output
false
```

## Related

[`cell`](cell.chunk.md), [`softReturn`](softReturn.constant.md), [`dataSheet`](dataSheet.object.md)
