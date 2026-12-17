---
name: localLoc
type: function
layer: object model
status: built
synonyms:
rules: WIN-39
compat: LiveCode, OXT
platforms: all
---

# localLoc

A point of the screen as a point of the current stack's window.

## Syntax

```syntax
localLoc(<point>)
```

## Examples

```xtalk
set the rect of this stack to 100,100,500,400
put localLoc("105,105")
```

```output
5,5
```

## Related

[`controlAtLoc`](controlAtLoc.function.md), [`controlAtScreenLoc`](controlAtScreenLoc.function.md), [`globalLoc`](globalLoc.function.md), [`localLoc`](localLoc.function.md)
