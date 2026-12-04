---
name: grid
type: property
layer: engine
status: built
synonyms:
rules: EDM-7
compat: LiveCode
platforms: all
---

# grid

Whether controls dragged with the pointer tool snap to a grid.

## Syntax

```syntax
set the grid to <true or false>
```

## Description

True at first. A moved control's left and top, and a resized one's width and height, become multiples of `the gridSize`. Arrow keys and scripts don't use the grid.

## Examples

```xtalk
put the grid && the gridSize
```

```output
true 2
```

## Related

[`gridSize`](gridSize.property.md), [`lockLocation`](lockLocation.property.md)
