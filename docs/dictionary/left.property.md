---
name: left
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# left

The left edge. Setting it moves the object so that edge is there. Applies to: stacks, controls, and cards (read-only).

## Syntax

```syntax
the left of <object>
set the left of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the rect of button "B" to "10,20,110,50"
set the left of button "B" to 30
put the rect of button "B"
```

```output
30,20,130,50
```

## Related

[`rect`](rect.property.md)
