---
name: unmark
type: command
layer: object model
status: built
synonyms:
rules: MRK-1, MRK-2
compat: HyperCard, LiveCode
platforms: all
---

# unmark

Takes the mark off a card, or off all of them.

## Syntax

```syntax
unmark <card>
unmark all cards
```

## Description

A card's mark is its `marked` property. `first marked card`, `next marked card`, `marked card 2`, and `the number of marked cards` count only those. HyperCard's `unmark cards where ...` isn't built yet.

## Examples

```xtalk
create card "Two"
mark all cards
unmark card "Two"
put the number of marked cards
```

```output
1
```

## Related

[`mark`](mark.command.md), [`marked`](marked.property.md)
