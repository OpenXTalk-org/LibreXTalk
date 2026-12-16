---
name: mouseRelease
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-17, EVT-16
compat: LiveCode, OpenXTalk
platforms: all
---

# mouseRelease

Sent, in place of `mouseUp`, to the part pressed when the mouse button is let go somewhere else.

## Syntax

```syntax
on mouseRelease [pButton]
  <statements>
end mouseRelease
```

## Description

`pButton` is the mouse button's number: 1 the main one, 2 the middle, 3 the right, which Control-click is on a Mac (EVT-16).

A list field also gets it when the button is let go below its lines. A field being typed in gets none for the main button.

## Examples

```xtalk
create button "B"
set the script of button "B" to "on mouseRelease n; put released && n; end mouseRelease"
set the rect of button "B" to 10,10,90,40
drag from 20,20 to 200,200
```

```output
released 1
```

## Related

[`mouseUp`](mouseUp.message.md), [`mouseDown`](mouseDown.message.md)
