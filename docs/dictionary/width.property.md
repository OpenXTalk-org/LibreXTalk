---
name: width
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# width

The width. Setting it resizes the object, keeping its top left corner. Applies to: stacks, controls, and cards (read-only).

## Syntax

```syntax
the width of <object>
set the width of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the rect of button "B" to "10,20,110,50"
set the width of button "B" to 40
put the rect of button "B"
```

```output
10,20,50,50
```

## Related

[`height`](height.property.md)
