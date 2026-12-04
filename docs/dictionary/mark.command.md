---
name: mark
type: command
layer: object model
status: built
synonyms:
rules: MRK-1, MRK-2
compat: HyperCard, LiveCode
platforms: all
---

# mark

Marks a card, or all of them, so a script can go through the marked cards.

## Syntax

```syntax
mark <card>
mark all cards
```

## Description

A card's mark is its `marked` property. `first marked card`, `next marked card`, `marked card 2`, and `the number of marked cards` count only those. HyperCard's `mark cards where ...` isn't built yet.

## Examples

```xtalk
create card "Two"
mark card "Two"
put the number of marked cards && the short name of last marked card
```

```output
1 Two
```

## Related

[`unmark`](unmark.command.md), [`marked`](marked.property.md)
