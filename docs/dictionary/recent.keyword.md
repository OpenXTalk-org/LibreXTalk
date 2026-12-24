---
name: recent
type: keyword
layer: core syntax
status: partial
synonyms:
rules: PSH-4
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

Each time another card is shown, the one left becomes the recent card, in any stack (PSH-4). `go recent card` goes back to it, and `push recent card` keeps it for `pop card`. Before any card change there is none, and naming it is an error.

Partial: HyperCard keeps a longer history of cards for `go back`, `go forth`, and its Recent window, and `the lockRecent` stops it growing; libreXTalk keeps only the last card, and `lockRecent` doesn't stop it yet. From HyperCard 1.0.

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
