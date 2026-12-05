---
name: minWidth
type: property
layer: object model
status: built
synonyms: minHeight, maxWidth, maxHeight
rules: WIN-20
compat: LiveCode
platforms: all
---

# minWidth

How narrow, short, wide, or tall the person may make a stack's window by dragging its edges.

## Syntax

```syntax
the minWidth | minHeight | maxWidth | maxHeight of <stack>
set the minWidth | minHeight | maxWidth | maxHeight of <stack> to <pixels>
```

## Description

A window dragged smaller than the `minWidth` or `minHeight`, or larger than the `maxWidth` or `maxHeight`, stops at that size, and the side that was dragged gives way: dragging the left edge too far leaves the right edge where it was. A script isn't limited: `set the rect` gives a stack any size, even 0 by 0.

The defaults, 0 and 65535, set no limit of the stack's own; the web page still won't let a window be dragged smaller than 80 by 40 pixels, so it can be taken hold of again. When the minimum is larger than the maximum, the maximum wins. LiveCode has these four properties too; its defaults may differ. Applies to: stacks.

## Examples

```xtalk
set the minWidth of this stack to 200
set the maxHeight of this stack to 600
put the minWidth of this stack && the maxHeight of this stack && the maxWidth of this stack
```

```output
200 600 65535
```

## Related

[`resizable`](resizable.property.md), [`rect`](rect.property.md)
