---
name: screenLoc
type: function
layer: engine, host
status: built
synonyms:
rules: WIN-4
compat: LiveCode
platforms: all
---

# screenLoc

The center of the main screen, `x,y`. Use it to center a window: `set the loc of this stack to the screenLoc`. Empty in a terminal.

## Syntax

```syntax
the screenLoc
```

## Examples

```xtalk
put "[" & the screenLoc & "]"
```

```output
[]
```

## Related

[`screenRect`](screenRect.function.md)
