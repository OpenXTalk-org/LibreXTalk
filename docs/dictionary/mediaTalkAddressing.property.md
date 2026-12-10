---
name: mediaTalkAddressing
type: property
layer: object model
status: built
synonyms:
rules: TBL-3, TBL-8
compat: MediaTalk
platforms: all
---

# mediaTalkAddressing

Which number comes first when a table field's cell is named `cell 2,3`: false (the default), column then row, as OpenXTalk names a table's cells; true, row then column, as MediaTalk does. MediaTalk's `dataSheet` and `pickList` are made with it true. Applies to: fields.

## Syntax

```syntax
set the mediaTalkAddressing of <field> to {true | false}
```

## Description

It is read when the script runs, for `cell a,b of <field>` (TBL-8). A part without it, such as a button, uses column then row. See [`cell`](cell.chunk.md).

## Examples

```xtalk
create field "Sheet"
put the mediaTalkAddressing of field "Sheet"
```

```output
false
```

## Related

[`dataSheet`](dataSheet.object.md)
