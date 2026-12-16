---
name: rawKeyUp
type: message
layer: backend
status: built
synonyms:
rules: KEY-7
compat: LiveCode, OpenXTalk
platforms: all
---

# rawKeyUp

Sent when a key is let go, with the key's code (as for `rawKeyDown`), to the field being typed in or else the current card.

## Syntax

```syntax
on rawKeyUp pKeyCode
  <statements>
end rawKeyUp
```

## Description

Like the other key messages added with it, it is sent only when a handler on the message path would receive it (EVT-12), so a stack without one keeps the browser's own behavior for the key.

## Examples

```xtalk
set the script of this card to "on rawKeyUp k; put k; end rawKeyUp"
send "rawKeyUp 97" to this card
```

```output
97
```

## Related

[`rawKeyDown`](rawKeyDown.message.md), [`keyUp`](keyUp.message.md)
