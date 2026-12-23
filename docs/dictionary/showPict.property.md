---
name: showPict
type: property
layer: object model
status: built
synonyms:
rules: MHC-14, MHC-15
compat: HyperCard
platforms: all
---

# showPict

Whether a card's or background's picture shows. Applies to: cards, backgrounds.

A stack imported from HyperCard keeps each card's and background's picture as an image (MHC-14): a background's at the bottom of the background, a card's above the background and under the card's buttons and fields.
Such a picture isn't one of the parts: it isn't counted or numbered, `the layer` of the others doesn't count it, and a click on it goes to the card, as in HyperCard (MHC-15).
Setting `showPict` shows or hides it; `show card picture` and `hide background picture` set it too.

It is true unless set, and a card or background without a picture keeps the setting for when it has one.

## Syntax

```syntax
the showPict of <card or background>
set the showPict of <card or background> to <true or false>
```

## Examples

```xtalk
create stack "Pictures"
go stack "Pictures"
hide card picture
put the showPict of this card
set the showPict of this card to true
put the showPict of this card
```

```output
false
true
```

## Related

[`show`](show.command.md), [`hide`](hide.command.md), [`visible`](visible.property.md)
