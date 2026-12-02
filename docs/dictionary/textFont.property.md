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

The font family. Applies to: buttons, fields. A chunk of a field's text can have its own (STY-3): `set the textFont of word 2 of field 1 to ...`; reading a chunk gives empty when it doesn't set one and `mixed` when it varies.

## Syntax

```syntax
the textFont of <object>
set the textFont of <object> to <value>
the textFont of <chunk> of <field>
set the textFont of <chunk> of <field> to <value>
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
