---
name: mouseDoubleDown
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-9, EVT-16
compat: LiveCode
platforms: all
---

# mouseDoubleDown

Sent to a control when the mouse button is pressed the second time in a double-click.

## Syntax

```syntax
on mouseDoubleDown [pButton]
  <statements>
end mouseDoubleDown
```

## Description

`pButton` is the mouse button's number: 1 the main one, 2 the middle, 3 the right, which Control-click is on a Mac (EVT-16).

A double-click sends `mouseDown` and `mouseUp` for its first click, then `mouseDoubleDown` and `mouseDoubleUp` for its second, in place of `mouseDown` and `mouseUp` (EVT-9). The second press counts when it comes within half a second of the first click, on the same control; a third click starts over. If no handler on the message path takes it, it arrives as a plain `mouseDown`, so a stack that doesn't handle double-clicks loses no click. Only the browse tool sends it: the other tools use the mouse to edit or draw.

## Examples

```xtalk
create button "B"
set the script of button "B" to "on mouseDoubleDown; put twice; end mouseDoubleDown"
send mouseDoubleDown to button "B"
```

```output
twice
```

## Related

[`mouseDown`](mouseDown.message.md)
[`mouseDoubleUp`](mouseDoubleUp.message.md)
