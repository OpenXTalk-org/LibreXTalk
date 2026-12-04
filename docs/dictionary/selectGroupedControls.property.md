---
name: selectGroupedControls
type: property
layer: engine
status: built
synonyms:
rules: EDM-4
compat: LiveCode
platforms: all
---

# selectGroupedControls

Whether clicking a control in a group with the pointer tool selects the control or its whole group.

## Syntax

```syntax
set the selectGroupedControls to <true or false>
```

## Description

False at first: the group is selected.

## Examples

```xtalk
put the selectGroupedControls
```

```output
false
```

## Related

[`selectionMode`](selectionMode.property.md), [`select`](select.command.md)
