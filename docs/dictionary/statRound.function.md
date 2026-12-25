---
name: statRound
type: function
layer: engine
status: built
synonyms:
rules: NUM-15
compat: LiveCode, OpenXTalk
platforms: all
---

# statRound

A number rounded as statistics do, so that halves don't all go up.

## Syntax

```syntax
statRound(<number> [, <places>])
```

## Description

To a whole number, or to tens and up (negative places), a half goes to the even one. To decimal places a half goes away from zero, as OpenXTalk does it.

## Examples

```xtalk
put statRound(2.5) && statRound(3.5)
put statRound(25, -1)
put statRound(1.25, 1)
```

```output
2 4
20
1.3
```

## Related

[`round`](round.function.md), [`trunc`](trunc.function.md)
