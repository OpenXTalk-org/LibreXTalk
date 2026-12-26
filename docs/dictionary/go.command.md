---
name: go
type: command
layer: object model
status: built
synonyms:
rules: WIN-2, GO-2, GO-4, GO-5, HIS-2, HIS-3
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
go back | backward | forth | forward [<number> [cards]]
go start | finish | recent [card]
go invisible | inv | visible [to] <card or stack>
```

## Description

Sends `closeCard` to the card left, then `openCard` to the new one.

The card you leave gets `closeCard` (and `closeBackground`) while it is still `this card`; then the card changes and the new one gets its open messages (GO-5, as OXT-Beyond 9.7.1 does, checked 2026-12-24). With messages locked, the card still changes.

Each stack has its own window, so `go stack` leaves the stack you were in open. HyperCard's `in a new window` asks for that, and means the same here (GO-4).

`go back` and `go forth` (or `forward`) move among the cards visited, in any stack, by one card or by the number given (HIS-2). They don't change the list. It is a ring: past the oldest card they go on at the newest, and past the newest at the oldest. Going somewhere else after `go back` puts that card in just after the one you were at, and the cards that were ahead are still ahead. `go recent` is one step back, the same as `go back`. `go start` goes to the oldest card visited that is kept, and `go finish` to the newest (HIS-3). [`the recentCards`](recentCards.property.md) lists them, and [`lock recent`](lockRecent.property.md) keeps cards out.

For a visual effect, put [`visual effect`](visual-effect.command.md) on the line before `go`, as in HyperCard and OpenXTalk. `go <card> with visual effect <effect>` is libreXTalk's own shorter form: OpenXTalk doesn't compile it, so leave it out of scripts meant for both.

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

```xtalk
create card "Two"
create card "Three"
go first card
go card "Two"
go card "Three"
go back 2
put the number of this card
go forth
put the short name of this card
```

```output
1
Two
```

## Related

[`openCard`](openCard.message.md), [`closeCard`](closeCard.message.md), [`recentCards`](recentCards.property.md), [`push`](push.command.md)
