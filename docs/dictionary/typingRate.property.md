---
name: typingRate
type: property
layer: engine
status: partial
synonyms: 
rules: SET-7
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# typingRate

The milliseconds between the characters the `type` command puts in.

## Syntax

```syntax
the typingRate
set the typingRate to <0 to 65535>
```

## Description

100 to start, as OpenXTalk's Dictionary gives it (SET-7). Partial: it is kept for scripts that set and read it, but [`type`](type.command.md) puts its text in at once. From MetaCard.

## Examples

```xtalk
set the typingRate to 30
put the typingRate
```

```output
30
```
