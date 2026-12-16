---
name: xtColorScript
type: property
layer: object model
status: built
synonyms:
rules: IDE-8
compat:
platforms: all
---

# xtColorScript

Whether a field's text is a script, to be drawn in the colors of the [`xtScriptColors`](xtScriptColors.property.md). False at first. Applies to: fields.

## Syntax

```syntax
set the xtColorScript of <field> to {true | false}
the xtColorScript of <field>
```

## Description

Only the drawing changes: the field's text and its styles stay as they are, and the colors follow as someone types. A list, a table, and a field with styled text are drawn as they are.

## Examples

```xtalk
create field "Sample"
set the xtColorScript of field "Sample" to true
put "on mouseUp" into field "Sample"
put the xtColorScript of field "Sample"
```

```output
true
```
