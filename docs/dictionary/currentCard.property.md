---
name: currentCard
type: property
layer: object model
status: built
synonyms:
rules: OBJ-41
compat: LiveCode
platforms: all
---

# currentCard

The short name of the card a stack shows.

## Syntax

```syntax
the currentCard of <stack>
set the currentCard of <stack> to <card name or number>
```

## Description

A card with no name reads as `card id` and its id, as its short name does. Setting it goes to that card as [`go`](go.command.md) does, sending `closeCard` and `openCard`. It can be set to a card's name, its number, or what it reads (`card id 1002`). A card the stack doesn't have changes nothing, and gives no error, as in LiveCode. `the currentCard` needs `of` and a stack. Applies to: stacks.

In LiveCode, the currentCard of a stack file that isn't open can be set, which writes the file; libreXTalk doesn't do that.

## Examples

```xtalk
create card "Two"
put the currentCard of this stack
set the currentCard of this stack to 1
put the number of this card
```

```output
Two
1
```

## Related

[`go`](go.command.md), [`defaultStack`](defaultStack.property.md)
