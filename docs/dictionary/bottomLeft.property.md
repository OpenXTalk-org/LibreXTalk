---
name: bottomLeft
type: property
layer: object model
status: built
synonyms: botLeft
rules: OBJ-40, SYN-4
compat: LiveCode
platforms: all
---

# bottomLeft

The bottom left corner, `x,y`. Setting it moves the object, without resizing it. Applies to: stacks, controls, and cards (read-only).


`botLeft` is its short form, as in OpenXTalk (SYN-4).
## Syntax

```syntax
the bottomLeft of <object>
set the bottomLeft of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the rect of button "B" to "0,0,100,40"
set the bottomLeft of button "B" to 50,60
put the rect of button "B"
```

```output
50,20,150,60
```

## Related

[`rect`](rect.property.md), [`loc`](loc.property.md)
