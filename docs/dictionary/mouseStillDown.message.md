---
name: mouseStillDown
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-1, EVT-3, EVT-12, EVT-16
compat: HyperCard, LiveCode
platforms: all
---

# mouseStillDown

Sent again and again, about ten times a second, while the mouse button is held down over the part it went down on. A new one waits until the last has finished.

## Syntax

```syntax
on mouseStillDown [pButton]
  <statements>
end mouseStillDown
```

## Description

`pButton` is the mouse button's number: 1 the main one, 2 the middle, 3 the right, which Control-click is on a Mac (EVT-16).

The web page sends it as the person uses the stack (CLAUDE.md 5.18). It is sent only when a handler on the message path takes it, so a stack that doesn't use it costs nothing (EVT-12). A script can send it too, with `send`.

## Examples

```xtalk
create field "F"
set the script of field "F" to "on mouseStillDown; put mouseStillDown; end mouseStillDown"
send mouseStillDown to field "F"
```

```output
mouseStillDown
```

## Related

[`mouseDown`](mouseDown.message.md)
