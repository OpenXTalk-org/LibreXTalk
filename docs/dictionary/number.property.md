---
name: number
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# number

The object's position among objects of its kind in its container, from 1, in creation order. Applies to: every object. Read-only.

## Syntax

```syntax
the number of <object>
```

## Examples

```xtalk
create button "A"
create button "B"
put the number of button "B"
```

```output
2
```
