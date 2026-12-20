---
name: threeD
type: property
layer: object model
status: partial
synonyms:
rules: BTN-7, PRT-18, PRT-20
compat: LiveCode
platforms: all
---

# threeD

Whether a control's edges are beveled, so it stands out of the card or looks pushed into it. Applies to: every control; drawn on buttons, fields, groups, and graphics.

## Syntax

```syntax
the threeD of <control>
set the threeD of <control> to true | false
```

## Description

A control whose `showBorder` and threeD are true has edges [`borderWidth`](borderWidth.property.md) pixels wide in two colors, as OpenXTalk draws them (observed in OXT-Beyond, 2026-12-20). A button or graphic stands out: its top and left edges are in its [`topColor`](topColor.property.md), its bottom and right edges in its [`bottomColor`](bottomColor.property.md). A field or group is pushed in: the two are the other way round, as they are on a button while it is pressed. A [`topPattern`](topPattern.property.md) or [`bottomPattern`](bottomPattern.property.md) takes its color's place. With threeD false, the edges are all in the [`borderColor`](borderColor.property.md).

It is true unless set (PRT-18), and here libreXTalk differs from OpenXTalk (PRT-20): a button, field, or group nobody changed keeps the page's own look. It is beveled once it has its own topColor or bottomColor, or a pattern for them; a button or field also with a borderWidth other than 2. A button whose [`style`](style.property.md) is `rectangle`, and a graphic whose showBorder is true, are always beveled. A HyperCard stack opens with threeD false.

Round, menu, checkbox, and radio buttons have no edges of this kind. Not yet: images, players, and scrollbars.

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
