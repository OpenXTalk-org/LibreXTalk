---
name: recentNames
type: property
layer: engine
status: built
synonyms: backlist
rules: HIS-1, HIS-4, HIS-5
compat: LiveCode
platforms: all
---

# recentNames

The cards visited, newest first, each by its short name.

## Syntax

```syntax
the recentNames [of <stack>]
```

## Description

As [`the recentCards`](recentCards.property.md), with names rather than long ids (HIS-4). A card without a name is there as `card id 2`.

## Examples

```xtalk
create card "Two"
create card "Three"
go card 1
go card "Two"
put line 1 to 2 of the recentNames
```

```output
Two
card id 2
```

## Related

[`recentCards`](recentCards.property.md), [`go`](go.command.md)
