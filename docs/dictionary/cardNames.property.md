---
name: cardNames
type: property
layer: object model
status: built
synonyms:
rules: OBJ-46
compat: LiveCode, OpenXTalk
platforms: all
---

# cardNames

The short names of a stack's cards, in order, one a line; of a background, the cards it is on. Read-only.

## Syntax

```syntax
the cardNames of <stack>
the cardNames of <background>
```

## Description

A card with no name is listed by its short name, such as `card id 1004`, as in OpenXTalk. To go through the cards by name, use `repeat for each line`.

## Examples

```xtalk
create stack "Names"
go stack "Names"
set the name of card 1 to "First"
create card "Second"
put the cardNames of this stack
```

```output
First
Second
```

## Related

[`cardIDs`](cardIDs.property.md), [`currentCard`](currentCard.property.md)
