---
name: shadow
type: property
layer: object model
status: built
synonyms:
rules: PRT-18, PRT-21
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# shadow

Whether a button or field has a flat shadow, as MetaCard and OpenXTalk draw one. Applies to: every control.

## Syntax

```syntax
the shadow of <object>
set the shadow of <object> to <value>
```

## Description

False unless set. With it, a solid copy of the control's rect is drawn behind it, [`shadowOffset`](shadowOffset.property.md) pixels down and right (up and left when negative), in its [`shadowColor`](shadowColor.property.md), black unless set (PRT-18). The shadow is inside the control's rect, as in OpenXTalk, so the control itself is drawn that much smaller (PRT-21). An offset too large for the rect is drawn as far as it fits. It is the `shadow` [`style`](style.property.md): setting the style to shadow turns it on, and turning it on gives a standard, opaque, or transparent button (a rectangle, opaque, or transparent field) the shadow style; a rectangle or roundRect button keeps its style and gets the shadow too. HyperCard's shadow buttons and fields open with it on.

## Examples

```xtalk
create button "B"
set the shadow of button "B" to true
put the style of button "B"
```

```output
shadow
```

## Related

[`shadowOffset`](shadowOffset.property.md), [`shadowColor`](shadowColor.property.md), [`style`](style.property.md)
