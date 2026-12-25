---
name: recentCards
type: property
layer: engine
status: built
synonyms:
rules: HIS-1, HIS-4, HIS-5
compat: LiveCode
platforms: all
---

# recentCards

The cards visited, newest first, each by its long id.

## Syntax

```syntax
the recentCards [of <stack>]
```

## Description

The first line is the card shown now, the second the one before it, and so on; a card visited twice is there twice (HIS-4). `the recentCards of stack "x"` gives only that stack's cards. After `go back`, the list begins at the card gone back to, and the cards that are now ahead come at the end.

It keeps 32 cards, of all stacks together, as OXT-Beyond 9.7.1 does (HIS-5). Deleted cards aren't in it, nor are cards shown while [`the lockRecent`](lockRecent.property.md) is true. It can't be set.

## Examples

```xtalk
create card "Two"
create card "Three"
go card 1
go card "Two"
put line 1 of the recentCards is the long id of this card
go (line 2 of the recentCards)
put the number of this card
```

```output
true
1
```

## Related

[`recentNames`](recentNames.property.md), [`go`](go.command.md), [`recent`](recent.keyword.md)
