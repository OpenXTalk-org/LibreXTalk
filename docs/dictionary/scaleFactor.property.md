---
name: scaleFactor
type: property
layer: object model, backend
status: built
synonyms:
rules: WIN-32, WIN-33
compat: LiveCode, OpenXTalk
platforms: all
---

# scaleFactor

How much larger or smaller a stack's window, or a card's surface, is drawn: 2 draws it twice as large, 0.5 half as large. It is 1 by default.

## Syntax

```syntax
set the scaleFactor of <stack> to <number>
the scaleFactor of <stack>
set the scaleFactor of <card> to <number>
the scaleFactor of <card>
```

## Description

The stack's `rect`, and everything on its cards, stay in the stack's own units: a script sees the same sizes and places whatever the scale. The window grows or shrinks from its card's top left corner. A click gives `the clickLoc` and `the mouseLoc` in the stack's units, and resizing the window by its edges changes the `rect` by the dragged distance divided by the scale.

A card's `scaleFactor` zooms its surface inside the window instead (WIN-33, new in libreXTalk, under the stack's name for the same idea): the window keeps its size, the card and its parts are drawn larger or smaller, and the window scrolls when the card is drawn larger than it. It multiplies with the stack's, and each card keeps its own, so going to another card can change the zoom.

Either must be a number above 0; empty means 1. Use it to fit a large stack on a small screen, or to see how one looks on a high-density screen.

In a terminal there are no windows, so the scaleFactor is kept but changes nothing.

## Examples

```xtalk
create stack "Large"
set the rect of this stack to "100,100,500,400"
set the scaleFactor of this stack to 0.5
put the scaleFactor of this stack && the rect of this stack
```

```output
0.5 100,100,500,400
```

## Related

[`screenRect`](screenRect.function.md)
