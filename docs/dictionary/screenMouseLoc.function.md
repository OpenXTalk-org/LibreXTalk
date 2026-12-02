---
name: screenMouseLoc
type: function
layer: engine, backend
status: built
rules: EVT-4
compat: LiveCode
platforms: all
---

# screenMouseLoc

Where the pointer is on the screen: `x,y` from the screen's top-left corner, in the same coordinates as `the screenRect` and a stack's `rect`.

## Syntax

```syntax
the screenMouseLoc
```

## Description

`the mouseLoc` is relative to the card; `the screenMouseLoc` to the screen. In a web page the screen is the area the stacks are drawn in. The backend reports it as the pointer moves over a stack; with no backend it is 0,0.

## Examples

```xtalk
put the screenMouseLoc
```

```output
0,0
```
