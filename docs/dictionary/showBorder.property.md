---
name: showBorder
type: property
layer: object model
status: built
synonyms:
rules: BKD-4, PRT-18
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# showBorder

Whether a control draws its border. Applies to: every control.

## Syntax

```syntax
the showBorder of <object>
set the showBorder of <object> to <value>
```

## Description

True unless set for buttons, fields, scrollbars, and players; false for images, graphics, and groups, as in OpenXTalk (PRT-18). It goes with a button's or field's [`style`](style.property.md): a standard button or rectangle field without its border becomes `opaque`, and the `opaque` and `transparent` styles turn it off. A group shows an edge, [`borderWidth`](borderWidth.property.md) pixels wide, only when it is true (BKD-4).

## Examples

```xtalk
create field "F"
set the showBorder of field "F" to false
put the style of field "F"
create group "G"
put the showBorder of group "G"
```

```output
opaque
false
```

## Related

[`opaque`](opaque.property.md), [`borderWidth`](borderWidth.property.md), [`style`](style.property.md)
