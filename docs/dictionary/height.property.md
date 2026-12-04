---
name: height
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# height

The height. Setting it resizes the object, keeping its top left corner. Applies to: stacks, controls, and cards (read-only).

## Syntax

```syntax
the height of <object>
set the height of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the rect of button "B" to "10,20,110,50"
set the height of button "B" to 10
put the rect of button "B"
```

```output
10,20,110,30
```

## Related

[`width`](width.property.md)
