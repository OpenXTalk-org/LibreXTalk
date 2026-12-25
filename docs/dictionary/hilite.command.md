---
name: hilite
type: command
layer: core syntax, object model
status: built
synonyms: highlight, unhilite, unhighlight, dehilite, dehighlight
rules: BTN-17
compat: LiveCode, OpenXTalk
platforms: all
---

# hilite

Hilites a button, or stops it being hilited.

## Syntax

```syntax
hilite <button>
unhilite <button>
```

## Description

The same as setting its `hilite` property. They are commands only before an object, so handlers with these names still work.

## Examples

```xtalk
create button "Sound"
hilite button "Sound"
put the hilite of button "Sound"
unhilite button "Sound"
put the hilite of button "Sound"
```

```output
true
false
```

## Related

[`hilite`](hilite.property.md), [`enable`](enable.command.md)
