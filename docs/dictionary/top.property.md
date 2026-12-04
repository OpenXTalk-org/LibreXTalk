---
name: top
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# top

The top edge. Setting it moves the object so that edge is there. Applies to: stacks, controls, and cards (read-only).

## Syntax

```syntax
the top of <object>
set the top of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the rect of button "B" to "10,20,110,50"
set the top of button "B" to 5
put the rect of button "B"
```

```output
10,5,110,35
```

## Related

[`rect`](rect.property.md)
