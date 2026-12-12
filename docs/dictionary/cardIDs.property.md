---
name: cardIDs
type: property
layer: object model
status: built
synonyms:
rules: OBJ-46
compat: LiveCode, OpenXTalk
platforms: all
---

# cardIDs

The ids of a stack's cards, in order, one a line; of a background, of the cards it is on. Read-only.

## Syntax

```syntax
the cardIDs of <stack>
the cardIDs of <background>
```

## Description

Each line is a number, so `card id (line 2 of the cardIDs of this stack)` is the stack's second card, whatever its name.

## Examples

```xtalk
create stack "Ids"
go stack "Ids"
create card
put the number of lines of the cardIDs of this stack
```

```output
2
```

## Related

[`cardNames`](cardNames.property.md), [`currentCard`](currentCard.property.md)
