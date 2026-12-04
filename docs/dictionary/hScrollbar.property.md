---
name: hScrollbar
type: property
layer: object model
status: built
synonyms:
rules: SCL-1
compat: LiveCode
platforms: all
---

# hScrollbar

Whether a field has a scrollbar along its bottom edge. Applies to: fields.

## Syntax

```syntax
the hScrollbar of <field>
set the hScrollbar of <field> to <true or false>
```

## Description

It is false at first. Until a script sets it, the page shows a scrollbar whenever the text needs one. Set to false, none shows, but the text can still be scrolled. Groups don't scroll yet.

## Examples

```xtalk
create field "F"
set the hScrollbar of field "F" to true
put the hScrollbar of field "F"
```

```output
true
```

## Related

[`vScrollbar`](vScrollbar.property.md), [`scroll`](scroll.property.md)
