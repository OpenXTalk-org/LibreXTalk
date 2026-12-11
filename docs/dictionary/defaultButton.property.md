---
name: defaultButton
type: property
layer: object model
status: built
synonyms:
rules: BTN-8
compat: LiveCode
platforms: all
---

# defaultButton

The long id of a card's default button, the one Return presses; empty when it has none. Read only. Applies to: cards.

## Syntax

```syntax
the defaultButton of <card>
```

## Description

Of the card's buttons, its backgrounds' included, whose [`default`](default.property.md) is true or whose [`style`](style.property.md) is `default`: the one whose default was set most recently, as in OpenXTalk, or else the first in layer order. Pressing Return when no field has the keyboard sends it `mouseUp` (BTN-8).

## Examples

```xtalk
create button "Cancel"
create button "OK"
set the default of button "OK" to true
put the short name of the defaultButton of this card
```

```output
OK
```

## Related

[`default`](default.property.md), [`style`](style.property.md)
