---
name: mouseDown
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-1, EVT-3
compat: HyperCard, LiveCode
platforms: all
---

# mouseDown

Sent to a part, or the card, when the mouse button is pressed over it.

## Syntax

```syntax
on mouseDown
  <statements>
end mouseDown
```

## Description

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

## Related

[`mouseUp`](mouseUp.message.md), [`mouseStillDown`](mouseStillDown.message.md)
