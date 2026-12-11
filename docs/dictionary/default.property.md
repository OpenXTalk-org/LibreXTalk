---
name: default
type: property
layer: object model
status: built
synonyms:
rules: BTN-6, BTN-8
compat: LiveCode
platforms: all
---

# default

Whether a button is the default one, the choice a dialog suggests. Applies to: buttons.

## Syntax

```syntax
the default of <button>
set the default of <button> to true | false
```

## Description

A button whose default is true is drawn filled with the accent color (blue unless the theme says otherwise), with light text, as GNOME and macOS mark the default button; one that sets its own backColor keeps it. In a HyperCard stack, whose [`HCAddressing`](HCAddressing.property.md) is true (the HyperCard importer sets it), it is drawn instead with a heavy rounded ring around it, a small gap away, as HyperCard and classic Mac OS drew it, and so is any button whose [`style`](style.property.md) is HyperCard's `default` (BTN-6). The ring is in the button's text color, so it shows in a dark theme too, and it takes no room: the button keeps its rect.

Pressing Return when no field has the keyboard sends `mouseUp` to the card's default button, as in OpenXTalk (BTN-8): the standard library's `returnKey` handler does it, so a card or stack that handles `returnKey` without passing it takes Return for itself. Only the default property makes a button the one Return presses; HyperCard's `default` style just draws the ring. If several buttons are default, the one whose default became true most recently wins, as in OXT-Beyond (setting it true again doesn't count); in a stack just opened, the first in layer order. Setting it doesn't change the button's rect, as in OXT-Beyond, though OpenXTalk's dictionary says it grows. [`the defaultButton`](defaultButton.property.md) tells which.

To keep Return from pressing the default button, handle `returnKey` in a stack, card, or button script and don't pass it (`on returnKey` and `end returnKey` with nothing between); to use Return for something else only sometimes, `pass returnKey` the rest of the time.

## Examples

```xtalk
create button "OK"
set the default of button "OK" to true
put the default of button "OK"
```

```output
true
```

## Related

[`style`](style.property.md), [`defaultButton`](defaultButton.property.md)
