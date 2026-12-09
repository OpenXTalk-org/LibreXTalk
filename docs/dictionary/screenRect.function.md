---
name: screenRect
type: function
layer: engine, host
status: built
synonyms: screenRects
rules: WIN-4
compat: LiveCode
platforms: all
---

# screenRect

The main screen's rectangle, or with `screenRects`, every screen's, one per line, the main one first.

## Syntax

```syntax
the screenRect
the screenRects
the working screenRect
the working screenRects
```

## Description

`working` leaves out what the system keeps for itself, such as a menu bar, a dock, or a taskbar. Screens beside the main one can have negative numbers.

In a desktop app these are the computer's real screens. In a web page the screen is the browser window, or the page's screen area. In a terminal they are empty.

## Examples

```xtalk
put "[" & the screenRect & "]"
```

```output
[]
```

## Related

[`screenLoc`](screenLoc.function.md), [`screenPixelScale`](screenPixelScale.property.md)
