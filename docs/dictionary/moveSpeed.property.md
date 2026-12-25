---
name: moveSpeed
type: property
layer: engine
status: built
synonyms: 
rules: SET-7, MOV-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# moveSpeed

How many pixels a second the `move` command goes when no time is given; 0 puts the object there at once.

## Syntax

```syntax
the moveSpeed
set the moveSpeed to <0 to 65535>
```

## Description

200 to start, as OpenXTalk's Dictionary gives it (SET-7). A [`move`](move.command.md) with `in` a time ignores it. At 0 the object goes to where it is going in one step, as setting its `loc` would put it (MOV-3). From MetaCard.

## Examples

```xtalk
set the moveSpeed to 400
put the moveSpeed
```

```output
400
```
