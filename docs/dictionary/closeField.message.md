---
name: closeField
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-1, EVT-3
compat: HyperCard, LiveCode
platforms: all
---

# closeField

Sent to a field when the person leaves it after changing its text.

## Syntax

```syntax
on closeField
  <statements>
end closeField
```

## Description

The web page sends it as the person uses the stack (CLAUDE.md 5.18). A script can send it too, with `send`.

## Examples

```xtalk
create field "F"
set the script of field "F" to "on closeField; put closeField; end closeField"
send closeField to field "F"
```

```output
closeField
```

## Related

[`exitField`](exitField.message.md), [`openField`](openField.message.md)
