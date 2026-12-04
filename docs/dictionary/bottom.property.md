---
name: bottom
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# bottom

The bottom edge. Setting it moves the object so that edge is there. Applies to: stacks, controls, and cards (read-only).

## Syntax

```syntax
the bottom of <object>
set the bottom of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the rect of button "B" to "10,20,110,50"
set the bottom of button "B" to 100
put the rect of button "B"
```

```output
10,70,110,100
```

## Related

[`rect`](rect.property.md)
