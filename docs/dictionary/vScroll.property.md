---
name: vScroll
type: property
layer: object model
status: built
synonyms:
rules: SCL-2, SCL-3
compat: LiveCode
platforms: all
---

# vScroll

How many pixels a field's text is scrolled down. Applies to: fields.

## Syntax

```syntax
the vScroll of <field>
set the vScroll of <field> to <pixels>
```

## Description

Setting it sends `scrollbarDrag` to the field, as the person's scrolling does. It isn't saved with the stack.

A group or background with a scrollbar ([`vScrollbar`](vScrollbar.property.md) or `hScrollbar` true) scrolls what is in it the same way, with its own `vScroll` and `hScroll` (SCL-3); give it `lockLocation` true so its rect stays put while its controls reach past it.

## Examples

```xtalk
create field "F"
set the vScroll of field "F" to 40
put the vScroll of field "F"
```

```output
40
```

## Related

[`scroll`](scroll.property.md), [`vScrollbar`](vScrollbar.property.md)
