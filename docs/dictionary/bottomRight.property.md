---
name: bottomRight
type: property
layer: object model
status: built
synonyms: botRight
rules: OBJ-40, SYN-4
compat: LiveCode
platforms: all
---

# bottomRight

The bottom right corner, `x,y`. Setting it moves the object, without resizing it. Applies to: stacks, controls, and cards (read-only).


`botRight` is its short form, as in OpenXTalk (SYN-4).
## Syntax

```syntax
the bottomRight of <object>
set the bottomRight of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the rect of button "B" to "0,0,100,40"
set the bottomRight of button "B" to 50,60
put the rect of button "B"
```

```output
-50,20,50,60
```

## Related

[`rect`](rect.property.md), [`loc`](loc.property.md)
