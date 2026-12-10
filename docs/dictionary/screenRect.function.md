---
name: screenRect
type: function
layer: engine, host
status: built
synonyms: screenRects
rules: WIN-4, SCN-3, SCN-4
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
the effective [working] screenRect[s]
```

## Description

`working` leaves out what the system keeps for itself, such as a menu bar, a dock, or a taskbar. Screens beside the main one can have negative numbers.

In a desktop app these are the computer's real screens, and so they are when a script runs from the command line with `xt`: it draws no windows, but a script may draw in a way of its own, or place other programs' windows. Only with no display at all, as over SSH, are they empty. In a web page the screen is the browser window, or the page's screen area. `effective` counts a phone's on-screen keyboard; elsewhere it changes nothing.

[`the screen of`](screen.property.md) a stack tells which line is its screen.

## Examples

```xtalk
put the number of lines of the screenRects
put item 3 of line 1 of the screenRects - item 1 of line 1 of the screenRects
```

## Related

[`screenLoc`](screenLoc.function.md), [`screenPixelScale`](screenPixelScale.property.md)
