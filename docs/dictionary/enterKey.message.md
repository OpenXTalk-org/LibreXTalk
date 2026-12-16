---
name: enterKey
type: message
layer: backend
status: built
synonyms:
rules: KEY-8
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# enterKey

Sent to the current card when the keypad's Enter key is pressed outside any field; Return sends `returnKey`.

## Syntax

```syntax
on enterKey
  <statements>
end enterKey
```

## Description

Like the other key messages added with it, it is sent only when a handler on the message path would receive it (EVT-12), so a stack without one keeps the browser's own behavior for the key. On a keyboard without a keypad there is no Enter key to press.

## Examples

```xtalk
set the script of this card to "on enterKey; put 3; end enterKey"
send "enterKey" to this card
```

```output
3
```

## Related

[`enterInField`](enterInField.message.md), [`returnKey`](returnKey.message.md)
