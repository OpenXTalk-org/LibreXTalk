---
name: controlAtScreenLoc
type: function
layer: object model
status: built
synonyms:
rules: WIN-39
compat: LiveCode, OXT
platforms: all
---

# controlAtScreenLoc

The control at a point of the screen, in whichever window is there, front to back, as `controlAtLoc` gives it; when that window isn't the current stack, `of stack "<name>"` follows, so the reference still works. Empty where there is none.

## Syntax

```syntax
controlAtScreenLoc(<point>)
```

## Examples

```xtalk
create button "OK"
set the rect of button "OK" to 10,10,60,40
set the rect of this stack to 100,100,500,400
put controlAtScreenLoc("120,120")
```

```output
control 1
```

## Related

[`controlAtLoc`](controlAtLoc.function.md), [`controlAtScreenLoc`](controlAtScreenLoc.function.md), [`globalLoc`](globalLoc.function.md), [`localLoc`](localLoc.function.md)
