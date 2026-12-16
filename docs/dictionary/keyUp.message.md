---
name: keyUp
type: message
layer: backend
status: built
synonyms:
rules: KEY-7
compat: LiveCode, OpenXTalk
platforms: all
---

# keyUp

Sent when a character key is let go, with the character, after `rawKeyUp`.

## Syntax

```syntax
on keyUp pKey
  <statements>
end keyUp
```

## Description

Like the other key messages added with it, it is sent only when a handler on the message path would receive it (EVT-12), so a stack without one keeps the browser's own behavior for the key.

## Examples

```xtalk
set the script of this card to "on keyUp k; put k; end keyUp"
send "keyUp q" to this card
```

```output
q
```

## Related

[`keyDown`](keyDown.message.md), [`rawKeyUp`](rawKeyUp.message.md)
