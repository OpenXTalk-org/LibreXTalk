---
name: keyDown
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-1, EVT-3
compat: HyperCard, LiveCode
platforms: all
---

# keyDown

Sent to a field with the key typed, before it is typed. The key is typed only if no handler takes the message, or the handler passes it: so a handler can refuse keys. A key typed outside any field is sent to the current card.

## Syntax

```syntax
on keyDown pKey
  <statements>
end keyDown
```

## Description

The web page sends it as the person uses the stack (CLAUDE.md 5.18). A script can send it too, with `send`.

## Examples

```xtalk
create field "F"
set the script of field "F" to "on keyDown pKey; put keyDown; end keyDown"
send keyDown to field "F"
```

```output
keyDown
```

## Related

[`returnInField`](returnInField.message.md)
