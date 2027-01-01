---
name: selectedButton
type: function
layer: standard library
status: built
synonyms:
helpers: xtSelectedButton
rules: SEL-18, SEL-24
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# selectedButton

The hilited button of a family.

## Syntax

```syntax
the selectedButton of [card | background] family <number> [of <card>]
```

## Description

`card button 3` or `bkgnd button 2`, numbered among the buttons of that layer of the card; empty when none is hilited. Without `card` or `background`, card buttons are meant. A group is of the card until it is a background.

With `of <card>`, as HyperCard stacks write it, the button is looked for on that card; on a card other than this one, the answer names the card too.

## Examples

```xtalk
create button "Tea"
create button "Coffee"
set the family of button "Tea" to 1
set the family of button "Coffee" to 1
set the hilite of button "Coffee" to true
put the selectedButton of family 1
put the short name of the selectedButton of family 1
```

```output
card button 2
Coffee
```

## Related

[`family`](family.property.md), [`hilitedButton`](hilitedButton.property.md), [`hilite`](hilite.property.md)
