---
name: wholeMatches
type: property
layer: engine
status: built
synonyms:
rules: TXT-4
compat: LiveCode
platforms: all
---

# wholeMatches

Whether `wordOffset`, `itemOffset`, and `lineOffset` need the whole piece to match, rather than just contain the text. False by default.

## Syntax

```syntax
the wholeMatches
set the wholeMatches to true | false
```

## Description

Like `the numberFormat`, it starts as false in every handler and lasts until the handler ends; code run by `do` shares its handler's. As in LiveCode, as remembered.

## Examples

```xtalk
put wordOffset("ell", "say hello")
set the wholeMatches to true
put wordOffset("ell", "say hello")
```

```output
2
0
```

## Related

[`replace`](replace.command.md), [`wordOffset`](wordOffset.function.md), [`=`](equals.operator.md)
