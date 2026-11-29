---
name: style
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# style

How the control looks. Buttons: standard, checkbox, radioButton, menu. Fields: standard. Graphics: rectangle, roundRect, oval. Applies to: buttons, fields, graphics.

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
