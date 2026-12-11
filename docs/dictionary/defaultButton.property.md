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

Of the card's buttons, its backgrounds' included, whose [`default`](default.property.md) is true: the one whose default became true most recently, as in OXT-Beyond (setting it true again doesn't count), or else the first in layer order. HyperCard's `default` [`style`](style.property.md) doesn't count: it only draws the ring. Pressing Return when no field has the keyboard sends it `mouseUp` (BTN-8).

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
