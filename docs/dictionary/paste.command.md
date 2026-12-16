---
name: paste
type: command
layer: object model
status: built
synonyms:
rules: CPY-3, CPY-7, CPY-9, CPY-11
compat: LiveCode
platforms: all
---

# paste

Puts copies of the objects on the clipboard on the current card, or its text in a field.

## Syntax

```syntax
paste
```

## Description

Controls go where they were on their own card, and are selected. A card goes after the current card, and is shown. Text replaces what is selected in a field, or goes where the insertion point is (CPY-7).

In the Mac app, objects copied in OpenXTalk or LiveCode can be pasted too (CPY-9), with their scripts and custom properties. What libreXTalk can't keep gives a warning, as when a stack is imported. Objects copied here can be pasted there, and in another copy of libreXTalk ([`copy`](copy.command.md), CPY-11).

## Examples

```xtalk
create button "A"
copy button "A"
paste
put the number of buttons
```

```output
2
```

## Related

[`copy`](copy.command.md), [`cut`](cut.command.md)
