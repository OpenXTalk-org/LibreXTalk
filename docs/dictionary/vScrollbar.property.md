---
name: vScrollbar
type: property
layer: object model
status: built
synonyms:
rules: SCL-1
compat: LiveCode
platforms: all
---

# vScrollbar

Whether a field has a scrollbar along its right edge. Applies to: fields.

## Syntax

```syntax
the vScrollbar of <field>
set the vScrollbar of <field> to <true or false>
```

## Description

It is false at first. A field whose `style` is `scrolling` has one. Until a script sets it, the page shows a scrollbar whenever the text needs one. Set to false, none shows, but the text can still be scrolled. Groups don't scroll yet.

## Examples

```xtalk
create field "F"
set the vScrollbar of field "F" to true
put the vScrollbar of field "F"
```

```output
true
```

## Related

[`hScrollbar`](hScrollbar.property.md), [`scroll`](scroll.property.md)
