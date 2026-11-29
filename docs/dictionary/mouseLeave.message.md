---
name: mouseLeave
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-1, EVT-3
compat: HyperCard, LiveCode
platforms: all
---

# mouseLeave

Sent to a part, or the card, when the pointer moves off it.

## Syntax

```syntax
on mouseLeave
  <statements>
end mouseLeave
```

## Description

The web page sends it as the person uses the stack (CLAUDE.md 5.18). A script can send it too, with `send`.

## Examples

```xtalk
create field "F"
set the script of field "F" to "on mouseLeave; put mouseLeave; end mouseLeave"
send mouseLeave to field "F"
```

```output
mouseLeave
```

## Related

[`mouseEnter`](mouseEnter.message.md)
