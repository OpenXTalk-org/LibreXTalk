---
name: rightMargin
type: property
layer: object model
status: built
synonyms:
rules: MRG-1
compat: LiveCode, OpenXTalk
platforms: all
---

# rightMargin

The space kept inside a control's right edge; the other sides keep theirs. Applies to: every control.

## Syntax

```syntax
the rightMargin of <object>
set the rightMargin of <object> to <number>
```

## Examples

```xtalk
create field "Notes"
set the rightMargin of field "Notes" to 20
put the margins of field "Notes"
```

```output
8,8,20,8
```

## Related

[`margins`](margins.property.md), [`leftMargin`](leftMargin.property.md), [`topMargin`](topMargin.property.md), [`bottomMargin`](bottomMargin.property.md)
