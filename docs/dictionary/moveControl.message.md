---
name: moveControl
type: message
layer: object model
status: built
synonyms:
rules: EDM-5
compat: LiveCode
platforms: all
---

# moveControl

Sent to a control that the person moved with the pointer tool.

## Syntax

```syntax
on moveControl
```

## Description

Only the control that was dragged gets it, not the others that were selected. It isn't sent for arrow keys or scripts.

## Examples

```xtalk
create button "OK"
set the script of button "OK" to "on moveControl; put the loc of me; end moveControl"
set the loc of button "OK" to 50,50
send moveControl to button "OK"
```

```output
50,50
```

## Related

[`resizeControl`](resizeControl.message.md), [`choose`](choose.command.md)
