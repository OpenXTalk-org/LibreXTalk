---
name: mouseUp
type: message
layer: object model, backend
status: built
synonyms:
rules: BKD-1, EVT-10, EVT-16
compat: HyperCard, LiveCode
platforms: all
---

# mouseUp

Sent to a control when the mouse button is released over it.

## Syntax

```syntax
on mouseUp [pButton]
  <statements>
end mouseUp
```

## Description

`pButton` is the mouse button's number: 1 the main one, 2 the middle, 3 the right, which Control-click is on a Mac (EVT-16).

Backends send it on a click (BKD-1), on a graphic too (EVT-10), so a graphic used as a button's picture can pass the click on.

## Examples

```xtalk
create button "B"
set the script of button "B" to "on mouseUp; put clicked; end mouseUp"
send mouseUp to button "B"
```

```output
clicked
```

## Related

[`mouseDown`](mouseDown.message.md)
