---
name: gridSize
type: property
layer: engine
status: built
synonyms:
rules: EDM-7
compat: LiveCode
platforms: all
---

# gridSize

The size of the squares of the grid that dragged controls snap to, in pixels.

## Syntax

```syntax
set the gridSize to <pixels>
```

## Description

2 at first. It counts only while `the grid` is true.

## Examples

```xtalk
set the gridSize to 10
put the gridSize
```

```output
10
```

## Related

[`grid`](grid.property.md)
