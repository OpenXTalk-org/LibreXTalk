---
name: drag
type: command
layer: object model
status: partial
synonyms:
rules: EVT-8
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
- With a paint tool (`choose select tool`, the brush, and the others), nothing happens but a warning: painting is not built yet. HyperCard stacks use `drag` with the select tool to pick a piece of the card picture.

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
