---
name: rawKeyDown
type: message
layer: backend
status: built
synonyms:
rules: KEY-6
compat: LiveCode, OpenXTalk
platforms: all
---

# rawKeyDown

Sent first when any key is pressed, with the key's code, to the field being typed in or else the current card.

## Syntax

```syntax
on rawKeyDown pKeyCode
  <statements>
end rawKeyDown
```

## Description

The code is the character's number for a character key (lowercase, `a` is 97) and an X11 key number for the others, as LiveCode and OpenXTalk report: Return 65293, Escape 65307, Backspace 65288, Tab 65289, Delete 65535, the arrows 65361 to 65364 (left, up, right, down), F1 to F15 65470 to 65484, the keypad's Enter 65421. The same codes are in `the keysDown`.

If a handler takes it and doesn't pass it, the key does nothing more: no `keyDown`, `arrowKey` or other message, and nothing is typed. In a field, keys the browser itself edits with (the arrows, Backspace, Delete) can't be held back, so for them `rawKeyDown` is only a notice. It is sent only when a handler would receive it (EVT-12).

## Examples

```xtalk
set the script of this card to "on rawKeyDown k; put k; end rawKeyDown"
send "rawKeyDown 65307" to this card
```

```output
65307
```

## Related

[`rawKeyUp`](rawKeyUp.message.md), [`keyDown`](keyDown.message.md), [`keysDown`](keysDown.function.md)
