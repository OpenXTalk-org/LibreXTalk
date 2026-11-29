---
name: returnInField
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-1, EVT-3
compat: HyperCard, LiveCode
platforms: all
---

# returnInField

Sent to a field when Return is pressed in it, before the new line is added. The line is added only if no handler takes the message, or the handler passes it.

## Syntax

```syntax
on returnInField
  <statements>
end returnInField
```

## Description

The web page sends it as the person uses the stack (CLAUDE.md 5.18). A script can send it too, with `send`.

## Examples

```xtalk
create field "F"
set the script of field "F" to "on returnInField; put returnInField; end returnInField"
send returnInField to field "F"
```

```output
returnInField
```

## Related

[`keyDown`](keyDown.message.md)
