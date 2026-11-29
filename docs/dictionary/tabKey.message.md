---
name: tabKey
type: message
layer: object model, backend
status: built
synonyms:
rules: KEY-1
compat: HyperCard, LiveCode
platforms: all
---

# tabKey

Sent to a field when Tab is pressed in it. Unless a handler takes it (and doesn't pass it), the focus moves to the next field on the card, or with Shift-Tab the previous one, wrapping around.

## Syntax

```syntax
on tabKey
  <statements>
end tabKey
```

## Examples

```xtalk
create field "F"
set the script of field "F" to "on tabKey; put kept; end tabKey"
send tabKey to field "F"
```

```output
kept
```

## Related

[`keyDown`](keyDown.message.md), [`openField`](openField.message.md)
