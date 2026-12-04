---
name: card
type: object
layer: object model
status: built
synonyms: cd, cards, cds
rules:
compat: HyperCard, LiveCode
platforms: all
---

# card

A card: one screen of a stack.

## Syntax

```syntax
card <number or name>
card id <id> [of stack <stack>]
<ordinal> card
card <n> of <object>
```

## Description

`create card` makes the new card current. `next card`, `previous card`, `first card`, `last card`, `any card`, and `this card` name cards. `the current card` is the same as `this card` (OBJ-35).

## Examples

```xtalk
create card "Two"
put the short name of this card
put the number of cards
```

```output
Two
2
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
