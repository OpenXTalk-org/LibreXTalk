---
name: showFocusBorder
type: property
layer: object model, backend
status: built
synonyms: 
rules: FOC-2
compat: LiveCode, OpenXTalk
platforms: all
---

# showFocusBorder

Whether a control shows a ring while it has the keyboard focus. Applies to: buttons, fields, and the other controls (true at first).

## Syntax

```syntax
set the showFocusBorder of <object> to <value>
get the showFocusBorder of <object>
```

## Description

With it false, no ring is drawn around the control while it has the focus; it still takes keys.

## Examples

```xtalk
create stack "Try showFocusBorder"
go stack "Try showFocusBorder"
create field "One"
set the showFocusBorder of field "One" to false
put the showFocusBorder of field "One"
```

```output
false
```

## Related

[`traversalOn`](traversalOn.property.md)
