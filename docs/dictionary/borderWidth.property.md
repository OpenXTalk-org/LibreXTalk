---
name: borderWidth
type: property
layer: object model
status: partial
synonyms:
rules: BTN-7, BKD-4, PRT-18
compat: LiveCode
platforms: all
---

# borderWidth

How wide an object's border is, in pixels. Applies to: every control; drawn on rectangle buttons and groups.

## Syntax

```syntax
the borderWidth of <object>
set the borderWidth of <object> to <pixels>
```

## Description

It is 2 unless set, for every control, as in OpenXTalk (PRT-18). A rectangle button's border is this wide (BTN-7), and so is its bevel when [`threeD`](threeD.property.md) is true. A group shows an edge only when its [`showBorder`](showBorder.property.md) is true, this wide (BKD-4). Another button or a field gets edges this wide once it is set to something other than 2 (PRT-20); 0 is none. Not yet: reading it from OpenXTalk stack files.

A line of a field may have its own border, from 0 to 255 pixels: `set the borderWidth of line 2 of field "F" to 1` (PAR-12), in its own [`borderColor`](borderColor.property.md) and with its own [`padding`](padding.property.md). It stands inside the line's indents, not around the space above and below it.

## Examples

```xtalk
create button "Edge"
set the style of button "Edge" to "rectangle"
set the borderWidth of button "Edge" to 6
put the borderWidth of button "Edge"
```

```output
6
```

## Related

[`threeD`](threeD.property.md), [`style`](style.property.md)
