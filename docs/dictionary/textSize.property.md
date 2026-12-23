---
name: textSize
type: property
layer: object model
status: built
synonyms:
rules: EFF-2, EFF-7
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

A new object has none of its own (EFF-7, as in OpenXTalk): `the textSize` is empty, and `the effective textSize` inherits it from the object's groups, card, background, and stack, or is 12 when nothing sets one ([`effective`](effective.keyword.md)). The page draws the object at that size. A size that was set, by a script or in an imported stack, is kept.

## Examples

```xtalk
create field "F"
put "[" & the textSize of field "F" & "]" && the effective textSize of field "F"
set the textSize of this stack to 18
put the effective textSize of field "F"
```

```output
[] 12
18
```
