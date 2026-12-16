---
name: functionKey
type: message
layer: backend
status: built
synonyms:
rules: KEY-9
compat: HyperCard 2, LiveCode, OpenXTalk
platforms: all
---

# functionKey

Sent when a function key F1 to F15 is pressed, with its number, to the field being typed in or else the current card.

## Syntax

```syntax
on functionKey pNumber
  <statements>
end functionKey
```

## Description

Like the other key messages added with it, it is sent only when a handler on the message path would receive it (EVT-12), so a stack without one keeps the browser's own behavior for the key. Browsers and systems keep some function keys for themselves (F5 reloads a page, F11 is full screen), and those may never reach the stack.

## Examples

```xtalk
set the script of this card to "on functionKey n; put n; end functionKey"
send "functionKey 5" to this card
```

```output
5
```

## Related

[`escapeKey`](escapeKey.message.md), [`rawKeyDown`](rawKeyDown.message.md)
