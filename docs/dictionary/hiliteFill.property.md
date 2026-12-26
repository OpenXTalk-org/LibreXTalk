---
name: hiliteFill
type: property
layer: object model
status: built
synonyms:
rules: BTN-18
compat: LiveCode, OpenXTalk
platforms: all
---

# hiliteFill

Whether a hilited button is filled with its hiliteColor: true at first. Applies to: buttons.

## Syntax

```syntax
the hiliteFill of <button>
set the hiliteFill of <button> to <value>
```

## Description

When it is false, a hilited button keeps its own background and its text takes the hiliteColor.

## Examples

```xtalk
create button "Mute"
set the hiliteFill of button "Mute" to false
set the hilite of button "Mute" to true
put the hiliteFill of button "Mute"
```

```output
false
```

## Related

[`hilite`](hilite.property.md), [`hiliteColor`](hiliteColor.property.md), [`hiliteBorder`](hiliteBorder.property.md)
