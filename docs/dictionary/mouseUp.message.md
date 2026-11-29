---
name: mouseUp
type: message
layer: object model, backend
status: built
synonyms:
rules: BKD-1
compat: HyperCard, LiveCode
platforms: all
---

# mouseUp

Sent to a control when the mouse button is released over it.

## Syntax

```syntax
on mouseUp
  <statements>
end mouseUp
```

## Description

Backends send it on a click (BKD-1).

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
