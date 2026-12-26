---
name: leftMargin
type: property
layer: object model
status: built
synonyms:
rules: MRG-1
compat: LiveCode, OpenXTalk
platforms: all
---

# leftMargin

The space kept inside a control's left edge; the other sides keep theirs. Applies to: every control.

## Syntax

```syntax
the leftMargin of <object>
set the leftMargin of <object> to <number>
```

## Examples

```xtalk
create field "Notes"
set the leftMargin of field "Notes" to 20
put the margins of field "Notes"
```

```output
20,8,8,8
```

## Related

[`margins`](margins.property.md), [`topMargin`](topMargin.property.md), [`rightMargin`](rightMargin.property.md), [`bottomMargin`](bottomMargin.property.md)
