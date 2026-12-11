---
name: borderWidth
type: property
layer: object model
status: partial
synonyms:
rules: BTN-7, BKD-4
compat: LiveCode
platforms: all
---

# borderWidth

How wide an object's border is, in pixels. Applies to: rectangle buttons and groups.

## Syntax

```syntax
the borderWidth of <object>
set the borderWidth of <object> to <pixels>
```

## Description

A rectangle button's border is 2 pixels wide unless set (BTN-7), and its bevel, when [`threeD`](threeD.property.md) is true, is this wide. A group shows an edge only when its borderWidth is more than 0 (BKD-4). Not yet: other buttons and fields, and reading it from OpenXTalk stack files, where rectangle buttons open with a width of 2.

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
