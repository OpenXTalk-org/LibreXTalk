---
name: textFont
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# textFont

The font family. Applies to: buttons, fields.

## Syntax

```syntax
the textFont of <object>
set the textFont of <object> to <value>
```

## Examples

```xtalk
create field "F"
set the textFont of field "F" to "Georgia"
put the textFont of field "F"
```

```output
Georgia
```
