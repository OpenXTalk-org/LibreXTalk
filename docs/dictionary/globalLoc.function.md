---
name: globalLoc
type: function
layer: object model
status: built
synonyms:
rules: WIN-39
compat: LiveCode, OXT
platforms: all
---

# globalLoc

A point of the current stack's window as a point of the screen.

## Syntax

```syntax
globalLoc(<point>)
```

## Examples

```xtalk
set the rect of this stack to 100,100,500,400
put globalLoc("5,5")
```

```output
105,105
```

## Related

[`controlAtLoc`](controlAtLoc.function.md), [`controlAtScreenLoc`](controlAtScreenLoc.function.md), [`globalLoc`](globalLoc.function.md), [`localLoc`](localLoc.function.md)
