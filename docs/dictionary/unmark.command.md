---
name: unmark
type: command
layer: object model
status: built
synonyms:
rules: MRK-1, MRK-2, MRK-3, MRK-4
compat: HyperCard, LiveCode
platforms: all
---

# unmark

Takes the mark off a card, or off all of them.

## Syntax

```syntax
unmark <card>
unmark all cards
unmark cards where <condition>
unmark cards by finding <text> [in <field>]
```

## Description

A card's mark is its `marked` property. `first marked card`, `next marked card`, `marked card 2`, and `the number of marked cards` count only those. `where` and `by finding` choose cards as they do for `mark`.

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
