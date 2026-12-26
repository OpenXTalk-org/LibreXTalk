---
name: bottomMargin
type: property
layer: object model
status: built
synonyms:
rules: MRG-1
compat: LiveCode, OpenXTalk
platforms: all
---

# bottomMargin

The space kept inside a control's bottom edge; the other sides keep theirs. Applies to: every control.

## Syntax

```syntax
the bottomMargin of <object>
set the bottomMargin of <object> to <number>
```

## Examples

```xtalk
create field "Notes"
set the bottomMargin of field "Notes" to 20
put the margins of field "Notes"
```

```output
8,8,8,20
```

## Related

[`margins`](margins.property.md), [`leftMargin`](leftMargin.property.md), [`topMargin`](topMargin.property.md), [`rightMargin`](rightMargin.property.md)
