---
name: mouseDown
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-1, EVT-3, EVT-16
compat: HyperCard, LiveCode
platforms: all
---

# mouseDown

Sent to a part, or the card, when the mouse button is pressed over it.

## Syntax

```syntax
on mouseDown [pButton]
  <statements>
end mouseDown
```

## Description

`pButton` is the mouse button's number: 1 the main one, 2 the middle, 3 the right, which Control-click is on a Mac (EVT-16).

The web page sends it as the person uses the stack (CLAUDE.md 5.18). A script can send it too, with `send`.

## Examples

```xtalk
create field "F"
set the script of field "F" to "on mouseDown; put mouseDown; end mouseDown"
send mouseDown to field "F"
```

```output
mouseDown
```

A menu on a right click:

```xtalk
create button "Choices"
create button "B"
set the script of button "B" to "on mouseDown pButton; if pButton is 3 then popup button Choices; end mouseDown"
```

## Related

[`mouseUp`](mouseUp.message.md), [`mouseStillDown`](mouseStillDown.message.md)
