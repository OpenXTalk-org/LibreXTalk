---
name: screen
type: property
layer: engine, host
status: built
synonyms:
rules: SCN-3
compat: LiveCode, OpenXTalk
platforms: all
---

# screen

Which screen a stack is on: the line of `the screenRects` its window's center is on, or the nearest screen if it is on none. Read only. Applies to: stacks.

## Syntax

```syntax
the screen of <stack>
```

## Description

Use it to place things on the same screen as a stack, or to read that screen's pixel scale. With no screens, as in a terminal with no display, it is empty.

## Examples

```xtalk
-- Empty where there is no screen, as when the dictionary's examples run.
if the screen of this stack is not empty then
  put line (the screen of this stack) of the working screenRects into tArea
end if
```

## Related

[`screenRect`](screenRect.function.md), [`screenPixelScale`](screenPixelScale.property.md)
