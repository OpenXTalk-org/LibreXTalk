---
name: lockLocation
type: property
layer: object model
status: built
synonyms: lockLoc
rules: EDM-8
compat: LiveCode
platforms: all
---

# lockLocation

Whether a control is kept from being moved or resized with the mouse.

## Syntax

```syntax
set the lockLocation of <control> to <true or false>
```

## Description

False at first. The arrow keys and scripts can still move it. Applies to: controls.

## Examples

```xtalk
create button "OK"
put the lockLocation of button "OK"
```

```output
false
```

## Related

[`cantSelect`](cantSelect.property.md), [`grid`](grid.property.md)
