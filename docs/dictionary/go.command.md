---
name: go
type: command
layer: object model
status: built
synonyms:
rules: WIN-2
compat: HyperCard, LiveCode
platforms: all
---

# go

Goes to another card or stack.

## Syntax

```syntax
go [to] <card>
go [to] next | previous | first | last [card]
go [to] stack <name> [as <mode>]
go [to] <card> with visual effect <effect>
```

## Description

Sends `closeCard` to the card left, then `openCard` to the new one.

## Examples

```xtalk
create card "Two"
go first card
put the number of this card
go next
put the short name of this card
```

```output
1
Two
```

## Related

[`openCard`](openCard.message.md), [`closeCard`](closeCard.message.md)
