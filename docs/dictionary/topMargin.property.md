---
name: topMargin
type: property
layer: object model
status: built
synonyms:
rules: MRG-1
compat: LiveCode, OpenXTalk
platforms: all
---

# topMargin

The space kept inside a control's top edge; the other sides keep theirs. Applies to: every control.

## Syntax

```syntax
the topMargin of <object>
set the topMargin of <object> to <number>
```

## Examples

```xtalk
create field "Notes"
set the topMargin of field "Notes" to 20
put the margins of field "Notes"
```

```output
8,20,8,8
```

## Related

[`margins`](margins.property.md), [`leftMargin`](leftMargin.property.md), [`rightMargin`](rightMargin.property.md), [`bottomMargin`](bottomMargin.property.md)
