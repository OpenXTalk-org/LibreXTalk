---
name: resizeControl
type: message
layer: object model
status: built
synonyms:
rules: EDM-6
compat: LiveCode
platforms: all
---

# resizeControl

Sent to a control that the person resized with the pointer tool.

## Syntax

```syntax
on resizeControl
```

## Description

It is sent after the resizing, and not when a script changes the size. While the handle is dragged, the control is drawn at its new size, so you see its text wrap and its shape stretch, but its rect changes only on release, and then this message is sent.

## Examples

```xtalk
create button "OK"
set the script of button "OK" to "on resizeControl; put the width of me; end resizeControl"
set the width of button "OK" to 80
send resizeControl to button "OK"
```

```output
80
```

## Related

[`moveControl`](moveControl.message.md), [`choose`](choose.command.md)
