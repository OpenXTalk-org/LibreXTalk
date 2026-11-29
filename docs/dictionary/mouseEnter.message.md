---
name: mouseEnter
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-1, EVT-3
compat: HyperCard, LiveCode
platforms: all
---

# mouseEnter

Sent to a part, or the card, when the pointer moves onto it.

## Syntax

```syntax
on mouseEnter
  <statements>
end mouseEnter
```

## Description

The web page sends it as the person uses the stack (CLAUDE.md 5.18). A script can send it too, with `send`.

## Examples

```xtalk
create field "F"
set the script of field "F" to "on mouseEnter; put mouseEnter; end mouseEnter"
send mouseEnter to field "F"
```

```output
mouseEnter
```

## Related

[`mouseLeave`](mouseLeave.message.md)
