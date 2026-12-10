---
name: colNames
type: property
layer: object model, backend
status: built
synonyms:
rules: TBL-2, TBL-5
compat: MediaTalk
platforms: all
---

# colNames

A table field's column headers, one a line, shown in a row above its text: the text itself holds only the data. From MediaTalk. Empty (the default) shows no header row. Applies to: fields.

## Syntax

```syntax
set the colNames of <field> to <names, one a line>
```

## Examples

```xtalk
create field "People"
set the style of field "People" to "table"
set the colNames of field "People" to "Name" & return & "Age"
put line 2 of the colNames of field "People"
```

```output
Age
```

## Related

[`tabStops`](tabStops.property.md), [`dataSheet`](dataSheet.object.md)
