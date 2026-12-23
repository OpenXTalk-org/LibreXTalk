---
name: textSize
type: property
layer: object model
status: built
synonyms:
rules: EFF-2
compat: HyperCard, LiveCode
platforms: all
---

# textSize

The font size in points. Applies to: buttons, fields. A chunk of a field's text can have its own (STY-3): `set the textSize of word 2 of field 1 to ...`; reading a chunk gives empty when it doesn't set one and `mixed` when it varies.

The size is in pixels. `set the textSize of the selection to 20` sizes the selected text (STY-9), as do `textFont`, `textStyle`, and the other text styles. Text with a size of its own keeps it when the field's changes.

## Syntax

```syntax
the textSize of <object>
set the textSize of <object> to <value>
the textSize of <chunk> of <field>
set the textSize of <chunk> of <field> to <value>
```

`the effective textSize` inherits it from the object's groups, card, background, and stack; a button or field starts at 12 ([`effective`](effective.keyword.md)).

## Examples

```xtalk
create field "F"
put the textSize of field "F"
```

```output
12
```
