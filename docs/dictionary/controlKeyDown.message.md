---
name: controlKeyDown
type: message
layer: object model, backend
status: built
synonyms:
rules: KEY-14
compat: LiveCode, OpenXTalk
platforms: all
---

# controlKeyDown

Sent when a character is typed with Control, on a Mac, held, with the character, to the field being typed in or else the current card.

## Syntax

```syntax
on controlKeyDown pKey
  <statements>
end controlKeyDown
```

## Description

On Windows and Linux the Control key sends [`commandKeyDown`](commandKeyDown.message.md) instead. Return, Tab, the arrows, and the function keys send their own messages, not this one. It is sent only if a script handles it.

## Examples

```xtalk
set the script of this card to "on controlKeyDown pKey; put pKey; end controlKeyDown"
send "controlKeyDown j" to this card
```

```output
j
```

## Related

[`commandKeyDown`](commandKeyDown.message.md), [`optionKeyDown`](optionKeyDown.message.md), [`keyDown`](keyDown.message.md)
