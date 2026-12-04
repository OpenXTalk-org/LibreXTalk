---
name: selectionMode
type: property
layer: engine
status: built
synonyms:
rules: EDM-4
compat: LiveCode
platforms: all
---

# selectionMode

What a box dragged with the pointer tool selects.

## Syntax

```syntax
set the selectionMode to <intersect or surround>
```

## Description

`intersect`, at first: every control the box touches. `surround`: only those completely inside it.

## Examples

```xtalk
put the selectionMode
set the selectionMode to surround
put the selectionMode
```

```output
intersect
surround
```

## Related

[`selectGroupedControls`](selectGroupedControls.property.md), [`select`](select.command.md)
