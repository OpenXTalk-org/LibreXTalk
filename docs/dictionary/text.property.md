---
name: text
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# text

A field's text; a menu button's items, one per line, with item markup; an image's picture, as binary data (PNG, JPEG, GIF, or WebP), kept in the stack and saved with it. Applies to: fields, buttons, images.

## Syntax

```syntax
the text of <object>
set the text of <object> to <value>
```

## Examples

```xtalk
create field "F"
set the text of field "F" to "hi"
put field "F"
```

```output
hi
```

## Related

[`menu`](menu.object.md), [`svgXML`](svgXML.property.md)
