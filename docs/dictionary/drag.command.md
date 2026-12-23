---
name: drag
type: command
layer: object model
status: partial
synonyms:
rules: EVT-8, PNT-8, PNT-14
compat: HyperCard, LiveCode
platforms: all
---

# drag

Drags from one point to another on the current card, as if the person had pressed, moved, and let go.

## Syntax

```syntax
drag from <point> to <point> [with <key> [, <key>]]
```

## Description

The points are card-relative, `x,y` (EVT-8).

- With the browse tool, the part at the start (or the card) gets `mouseDown`, then `mouseUp` if the end is still on it, or `mouseRelease` if it isn't.
- With the pointer tool, the control at the start moves by the distance dragged, as dragging it does on the screen.
- With a paint tool that paints (the pencil, brush, eraser, spray, bucket, curve, polygon, line, rectangle, rounded rectangle, oval, and regular polygon), the mouse paints from the first point to the second, through every pixel on the way (PNT-8); see [`choose`](choose.command.md). With the select tool, it chooses a box of pixels, or moves those chosen (PNT-21). The lasso needs the shape the mouse draws, so a drag from one point to another chooses nothing with it, though one from inside what it chose moves that (PNT-28). With the text tool, nothing happens but a warning, as it isn't built yet. HyperCard stacks use `drag` with the select tool to pick a piece of the card picture.

With the browse or pointer tool, the drag ends with the mouse up at its end point. With a paint tool, `the mouse` and `the mouseLoc` stay as the person has them (PNT-14), so a script can paint while the button is held, following `the mouseLoc`.

Keys after `with` are held down as for [`click`](click.command.md). `the dragSpeed` is not used: the drag is immediate.

## Examples

```xtalk
create button "B"
set the rect of button "B" to 10,10,60,40
choose pointer tool
drag from 20,20 to 30,50
put the rect of button "B"
```

```output
20,40,70,70
```

## Related

[`click`](click.command.md), [`choose`](choose.command.md)
