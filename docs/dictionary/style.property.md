---
name: style
type: property
layer: object model
status: built
synonyms:
rules: BTN-4
compat: HyperCard, LiveCode
platforms: all
---

# style

How the control looks. Buttons: standard, transparent (no border, nothing behind it), opaque (filled, no border), rectangle, roundRect, shadow, oval, default (a standard button with a heavier ring, the one Return chooses), checkbox, radioButton, menu; a style that isn't known is drawn as standard (BTN-4). Fields: standard. Graphics: rectangle, roundRect, oval, line, polygon (closed, filled with its backColor), curve (smooth through its [`points`](points.property.md)), and regular (a regular polygon of [`polySides`](polySides.property.md) sides). Applies to: buttons, fields, graphics.

## Syntax

```syntax
the style of <object>
set the style of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the style of button "B" to "checkbox"
put the style of button "B"
```

```output
checkbox
```
