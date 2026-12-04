---
name: loc
type: property
layer: object model
status: built
synonyms: location
rules:
compat: HyperCard, LiveCode
platforms: all
---

# loc

The center, `x,y`. Setting it moves the object. Applies to: stacks, controls, and cards (read-only).

## Syntax

```syntax
the loc of <object>
set the loc of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the rect of button "B" to "0,0,100,20"
put the loc of button "B"
```

```output
50,10
```

## Related

[`rect`](rect.property.md)
