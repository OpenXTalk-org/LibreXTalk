---
name: textChanged
type: message
layer: object model, backend
status: built
synonyms:
rules: KEY-11
compat: LiveCode, OpenXTalk
platforms: all
---

# textChanged

Sent to a field after the person has changed its text, by typing, pasting, deleting, or undoing.

## Syntax

```syntax
on textChanged
```

## Description

A script that sets the text sends no message. While the handler runs, any number of further changes become one more message. It is sent only when a script handles it.

When the handler changes other controls on the card, the field the person types in isn't drawn again, so what they typed can still be undone.

## Examples

```xtalk
create field "Name"
create button "Save"
set the script of field "Name" to "on textChanged; set the enabled of button 1 to (me is not empty); end textChanged"
send "textChanged" to field "Name"
put the enabled of button "Save"
```

```output
false
```

## Related

[`selectionChanged`](selectionChanged.message.md), [`closeField`](closeField.message.md)
