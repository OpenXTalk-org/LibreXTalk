---
name: wideMargins
type: property
layer: object model
status: built
synonyms:
rules: MRG-3
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# wideMargins

Whether a field has wide margins around its text.

## Syntax

```syntax
the wideMargins of <field>
set the wideMargins of <field> to {true | false}
```

## Description

Setting it to true makes all the [`margins`](margins.property.md) 14 pixels; false makes them a new field's 8. It is true when the left margin is 14 or more. (OpenXTalk's dictionary says 20, but 14 is what it does.)

## Examples

```xtalk
create field "Info"
set the wideMargins of field "Info" to true
put the margins of field "Info"
```

```output
14
```

## Related

[`margins`](margins.property.md)
