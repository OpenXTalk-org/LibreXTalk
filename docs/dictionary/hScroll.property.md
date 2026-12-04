---
name: hScroll
type: property
layer: object model
status: built
synonyms:
rules: SCL-2
compat: LiveCode
platforms: all
---

# hScroll

How many pixels a field's text is scrolled to the right. Applies to: fields.

## Syntax

```syntax
the hScroll of <field>
set the hScroll of <field> to <pixels>
```

## Description

Setting it sends `scrollbarDrag` to the field, as the person's scrolling does. It isn't saved with the stack.

## Examples

```xtalk
create field "F"
set the hScroll of field "F" to 40
put the hScroll of field "F"
```

```output
40
```

## Related

[`scroll`](scroll.property.md), [`vScrollbar`](vScrollbar.property.md)
