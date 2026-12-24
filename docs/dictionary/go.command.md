---
name: go
type: command
layer: object model
status: built
synonyms:
rules: WIN-2, GO-2, GO-4, GO-5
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
go invisible | inv | visible [to] <card or stack>
```

## Description

Sends `closeCard` to the card left, then `openCard` to the new one.

The card you leave gets `closeCard` (and `closeBackground`) while it is still `this card`; then the card changes and the new one gets its open messages (GO-5, as OXT-Beyond 9.7.1 does, checked 2026-12-24). With messages locked, the card still changes.

Each stack has its own window, so `go stack` leaves the stack you were in open. HyperCard's `in a new window` asks for that, and means the same here (GO-4).

`go invisible` (or `inv`, as MetaCard's IDE writes it) and `go visible` are accepted, and for now go as a plain `go` does: the window shows (GO-2).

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
