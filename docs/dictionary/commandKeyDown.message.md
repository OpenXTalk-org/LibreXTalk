---
name: commandKeyDown
type: message
layer: object model, backend
status: built
synonyms:
rules: KEY-14
compat: LiveCode, OpenXTalk
platforms: all
---

# commandKeyDown

Sent when a character is typed with Command (Control on Windows and Linux) held, with the character, to the field being typed in or else the current card.

## Syntax

```syntax
on commandKeyDown pKey
  <statements>
end commandKeyDown
```

## Description

A menu item or button with the key as its shortcut takes it first. A field's own copy, cut, paste, select all, and undo keys still work, whether or not the message is passed. A browser keeps some keys for itself, such as those that close or open a tab, and the page never sees them. Return, Tab, the arrows, and the function keys send their own messages, not this one. It is sent only if a script handles it.

## Examples

```xtalk
set the script of this card to "on commandKeyDown pKey; put pKey; end commandKeyDown"
send "commandKeyDown j" to this card
```

```output
j
```

## Related

[`controlKeyDown`](controlKeyDown.message.md), [`optionKeyDown`](optionKeyDown.message.md), [`keyDown`](keyDown.message.md)
