---
name: recent
type: keyword
layer: core syntax
status: built
synonyms:
rules: PSH-4, LCK-6
compat: HyperCard, LiveCode
platforms: all
---

# recent

`recent card` is the card shown before the one the stack shows now.

## Syntax

```syntax
recent card
```

## Description

Each time another card is shown, the one left becomes the recent card, in any stack (PSH-4). `go recent card` goes back to it, one step as `go back` is (HIS-3), and `push recent card` keeps it for `pop card`. Before any card change there is none, and naming it is an error.

Cards shown while [`the lockRecent`](lockRecent.property.md) is true are passed over (LCK-6). For the cards before it, see `go back` in [`go`](go.command.md), and [`the recentCards`](recentCards.property.md). From HyperCard 1.0.

## Examples

```xtalk
create card
go to card 1
go to card 2
go recent card
put the number of this card
```

```output
1
```

## See also

- [push](push.command.md)
- [go](go.command.md)
