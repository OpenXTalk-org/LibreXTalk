---
name: right
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# right

The right edge. Setting it moves the object so that edge is there. Applies to: stacks, controls, and cards (read-only).

## Syntax

```syntax
the right of <object>
set the right of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the rect of button "B" to "10,20,110,50"
set the right of button "B" to 200
put the rect of button "B"
```

```output
100,20,200,50
```

## Related

[`rect`](rect.property.md)
