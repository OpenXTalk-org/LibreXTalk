---
name: mark
type: command
layer: object model
status: built
synonyms:
rules: MRK-1, MRK-2, MRK-3, MRK-4
compat: HyperCard, LiveCode
platforms: all
---

# mark

Marks a card, or all of them, so a script can go through the marked cards.

## Syntax

```syntax
mark <card>
mark all cards
mark cards where <condition>
mark cards by finding <text> [in <field>]
```

## Description

A card's mark is its `marked` property. `first marked card`, `next marked card`, `marked card 2`, and `the number of marked cards` count only those.

With `where`, the condition is worked out for each card, so `field "Name"` and `this card` mean that card's. Nothing is shown and no messages are sent. `by finding` marks the cards that have every word of the text, each at the start of a word; `find`'s forms (`whole`, `word`, `string`, `chars`) work too. Cards already marked stay marked.

## Examples

```xtalk
create card "Two"
mark card "Two"
put the number of marked cards && the short name of last marked card
```

```output
1 Two
```

```xtalk
create card "Two"
mark cards where the short name of this card is "Two"
put the number of marked cards
```

```output
1
```

## Related

[`unmark`](unmark.command.md), [`marked`](marked.property.md)
