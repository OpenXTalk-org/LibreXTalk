---
name: exitField
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-1, EVT-3
compat: HyperCard, LiveCode
platforms: all
---

# exitField

Sent to a field when the person leaves it without changing its text.

## Syntax

```syntax
on exitField
  <statements>
end exitField
```

## Description

The web page sends it as the person uses the stack (CLAUDE.md 5.18). A script can send it too, with `send`.

## Examples

```xtalk
create field "F"
set the script of field "F" to "on exitField; put exitField; end exitField"
send exitField to field "F"
```

```output
exitField
```

## Related

[`closeField`](closeField.message.md), [`openField`](openField.message.md)
