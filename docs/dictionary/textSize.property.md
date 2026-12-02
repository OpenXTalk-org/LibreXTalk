---
name: textSize
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# textSize

The font size in points. Applies to: buttons, fields. A chunk of a field's text can have its own (STY-3): `set the textSize of word 2 of field 1 to ...`; reading a chunk gives empty when it doesn't set one and `mixed` when it varies.

## Syntax

```syntax
the textSize of <object>
set the textSize of <object> to <value>
the textSize of <chunk> of <field>
set the textSize of <chunk> of <field> to <value>
```

## Examples

```xtalk
create field "F"
put the textSize of field "F"
```

```output
12
```
