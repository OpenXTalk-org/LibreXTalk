---
name: topLeft
type: property
layer: object model
status: built
synonyms:
rules: OBJ-40
compat: LiveCode
platforms: all
---

# topLeft

The top left corner, `x,y`. Setting it moves the object, without resizing it. Applies to: stacks, controls, and cards (read-only).

## Syntax

```syntax
the topLeft of <object>
set the topLeft of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the rect of button "B" to "0,0,100,40"
set the topLeft of button "B" to 50,60
put the rect of button "B"
```

```output
50,60,150,100
```

## Related

[`rect`](rect.property.md), [`loc`](loc.property.md)
