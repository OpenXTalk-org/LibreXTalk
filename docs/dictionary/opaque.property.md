---
name: opaque
type: property
layer: object model
status: built
synonyms:
rules: BTN-5, PRT-18
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# opaque

Whether a control is filled with its backColor, or shows what is behind it. Applies to: every control.

## Syntax

```syntax
the opaque of <object>
set the opaque of <object> to <value>
```

## Description

True unless set for buttons, fields, scrollbars, images, and players; false for graphics and groups, as in OpenXTalk (PRT-18). A button's or field's opaque, [`showBorder`](showBorder.property.md), and [`shadow`](shadow.property.md) go with its [`style`](style.property.md): setting the style `transparent` makes it false, `opaque`, `standard`, `rectangle`, or `shadow` true; and a standard or rectangle button or field made not opaque becomes `transparent`. A button whose opaque is false draws nothing behind it, whatever its backColor (BTN-5). A graphic's opaque is its fill; not yet: a graphic drawn from it (a graphic is filled when it has a backColor).

## Examples

```xtalk
create button "B"
put the opaque of button "B" && the style of button "B"
set the opaque of button "B" to false
put the style of button "B"
```

```output
true standard
transparent
```

## Related

[`showBorder`](showBorder.property.md), [`style`](style.property.md), [`shadow`](shadow.property.md)
