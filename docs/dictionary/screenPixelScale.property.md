---
name: screenPixelScale
type: property
layer: engine, host
status: built
synonyms: screenPixelScales
rules: WIN-31
compat: LiveCode, OpenXTalk
platforms: all
---

# screenPixelScale

How many device pixels the main screen has for each pixel a script measures: 2 on most Retina and HiDPI screens, 1 on others. With `screenPixelScales`, every screen's, one per line, in the order of `the screenRects`.

## Syntax

```syntax
the screenPixelScale
the screenPixelScales
```

## Description

Both are read-only.

In a desktop app each screen reports its own scale. In a web page there is one screen, the page, and its scale is the browser's `devicePixelRatio`, which changes as the page is zoomed. In a terminal there is no screen, so both are empty.

A script can fall back from a screen with no line to the main screen's:

```xtalk
put 2 into tIndex -- the second screen
put line tIndex of the screenPixelScales into tScale
if tScale is not a number then put the screenPixelScale into tScale
```

## Examples

```xtalk
put "[" & the screenPixelScales & "]"
```

```output
[]
```

## Related

[`screenRect`](screenRect.function.md)
