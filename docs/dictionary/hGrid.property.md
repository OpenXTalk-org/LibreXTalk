---
name: hGrid
type: property
layer: object model, backend
status: built
synonyms: vGrid
rules: TBL-1
compat: LiveCode, OpenXTalk
platforms: all
---

# hGrid

Grid lines in a field: `hGrid` draws a line under each line of text, `vGrid` a line at each tab stop. They are drawn in the field's `borderColor`. Applies to: fields.

## Syntax

```syntax
set the hGrid of <field> to {true | false}
set the vGrid of <field> to {true | false}
```

## Description

Both are false at first; the `table` style sets them true. They show on a locked field (a table or a list).

## Examples

```xtalk
create field "Grid"
set the hGrid of field "Grid" to true
put the hGrid of field "Grid" && the vGrid of field "Grid"
```

```output
true false
```

## Related

[`tabStops`](tabStops.property.md)
