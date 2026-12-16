---
name: escapeKey
type: message
layer: backend
status: built
synonyms:
rules: KEY-8
compat: LiveCode, OpenXTalk
platforms: all
---

# escapeKey

Sent when Escape is pressed, to the field being typed in or else the current card.

## Syntax

```syntax
on escapeKey
  <statements>
end escapeKey
```

## Description

Like the other key messages added with it, it is sent only when a handler on the message path would receive it (EVT-12), so a stack without one keeps the browser's own behavior for the key.

## Examples

```xtalk
set the script of this card to "on escapeKey; put 27; end escapeKey"
send "escapeKey" to this card
```

```output
27
```

## Related

[`rawKeyDown`](rawKeyDown.message.md), [`functionKey`](functionKey.message.md)
