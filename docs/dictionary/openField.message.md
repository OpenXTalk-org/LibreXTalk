---
name: openField
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-1, EVT-3
compat: HyperCard, LiveCode
platforms: all
---

# openField

Sent to a field when the person clicks or tabs into it.

## Syntax

```syntax
on openField
  <statements>
end openField
```

## Description

The web page sends it as the person uses the stack (CLAUDE.md 5.18). A script can send it too, with `send`.

## Examples

```xtalk
create field "F"
set the script of field "F" to "on openField; put openField; end openField"
send openField to field "F"
```

```output
openField
```

## Related

[`closeField`](closeField.message.md), [`exitField`](exitField.message.md)
