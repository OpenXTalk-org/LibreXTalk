---
name: mouseMove
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-18, EVT-12
compat: LiveCode, OpenXTalk
platforms: all
---

# mouseMove

Sent as the pointer moves over a part, or the card.

## Syntax

```syntax
on mouseMove <pLeft>, <pTop>
  <statements>
end mouseMove
```

## Description

The parameters are the pointer's place on the card. While the mouse button is down, the part pressed goes on getting it, even outside its edges; a part the pointer enters with the button down gets none until it is let go.

It is sent only when a handler on the message path takes it, and never faster than the handler finishes: places passed meanwhile are skipped, the last one never.

## Examples

```xtalk
create button "B"
set the script of button "B" to "on mouseMove x, y; put x && y; end mouseMove"
dispatch "mouseMove" to button "B" with 12, 30
```

```output
12 30
```

## Related

[`mouseWithin`](mouseWithin.message.md), [`mouseLoc`](mouseLoc.function.md)
