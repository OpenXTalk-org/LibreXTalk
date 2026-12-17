---
name: margins
type: property
layer: object model
status: built
synonyms:
rules: PRT-17, MSR-2
compat: LiveCode, OpenXTalk
platforms: all
---

# margins

The space kept inside a control's edges: 8 for a field, 4 for other controls, as in OpenXTalk. Applies to: every control.

## Syntax

```syntax
the margins of <object>
set the margins of <object> to <number>
```

## Description

A group's `formattedRect` has its margins around what it holds.

## Examples

```xtalk
create field "Notes"
create button "Go"
put the margins of field "Notes" && the margins of button "Go"
```

```output
8 4
```

## Related

[`formattedRect`](formattedRect.property.md)
