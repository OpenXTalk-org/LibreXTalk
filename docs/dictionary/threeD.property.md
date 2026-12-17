---
name: threeD
type: property
layer: object model
status: partial
synonyms:
rules: BTN-7, PRT-18
compat: LiveCode
platforms: all
---

# threeD

Whether a rectangle button stands out of the card with a beveled edge. Applies to: every control; drawn on rectangle buttons.

## Syntax

```syntax
the threeD of <button>
set the threeD of <button> to true | false
```

## Description

A button whose [`style`](style.property.md) is `rectangle` and whose threeD is true is drawn as OpenXTalk draws one (observed in OXT-Beyond 9.7.1, 2026-12-11): its top and left edges in its [`topColor`](topColor.property.md), its bottom and right edges in its [`bottomColor`](bottomColor.property.md), each [`borderWidth`](borderWidth.property.md) pixels wide, with angled corners. While it is pressed the two colors swap, so it looks pushed in. A button whose showBorder is false, or whose borderWidth is 0, has no bevel.

It is true unless set, as in OpenXTalk (PRT-18), so a new rectangle button is beveled; set it to false for a flat one, as HyperCard drew them (a HyperCard stack opens with threeD false). Not yet: the bevel on other styles and on fields.

## Examples

```xtalk
create button "Raised"
set the style of button "Raised" to "rectangle"
set the threeD of button "Raised" to true
set the borderWidth of button "Raised" to 4
put the threeD of button "Raised"
```

```output
true
```

## Related

[`style`](style.property.md), [`topColor`](topColor.property.md), [`bottomColor`](bottomColor.property.md), [`borderWidth`](borderWidth.property.md)
