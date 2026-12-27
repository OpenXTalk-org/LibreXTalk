---
name: optionKeyDown
type: message
layer: object model, backend
status: built
synonyms:
rules: KEY-14
compat: LiveCode, OpenXTalk
platforms: all
---

# optionKeyDown

Sent when a character is typed with Option (Alt) held, with the character, to the field being typed in or else the current card.

## Syntax

```syntax
on optionKeyDown pKey
  <statements>
end optionKeyDown
```

## Description

The key is the character the two make together, such as π. In a field it is typed only if no handler keeps the message. Keys that make an accent for the next letter send nothing. Return, Tab, the arrows, and the function keys send their own messages, not this one. It is sent only if a script handles it.

## Examples

```xtalk
set the script of this card to "on optionKeyDown pKey; put pKey; end optionKeyDown"
send "optionKeyDown j" to this card
```

```output
j
```

## Related

[`commandKeyDown`](commandKeyDown.message.md), [`controlKeyDown`](controlKeyDown.message.md), [`keyDown`](keyDown.message.md)
