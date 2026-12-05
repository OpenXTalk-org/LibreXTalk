---
name: go
type: command
layer: object model
status: built
synonyms:
rules: WIN-2, GO-4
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
go [to] stack <name> in [a] new window
go [to] <card> with visual effect <effect>
```

## Description

Sends `closeCard` to the card left, then `openCard` to the new one.

Each stack has its own window, so `go stack` leaves the stack you were in open. HyperCard's `in a new window` asks for that, and means the same here (GO-4).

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
