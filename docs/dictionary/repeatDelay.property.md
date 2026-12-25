---
name: repeatDelay
type: property
layer: engine
status: partial
synonyms: 
rules: SET-7
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# repeatDelay

The milliseconds a held click on a scrollbar waits before it starts to repeat.

## Syntax

```syntax
the repeatDelay
set the repeatDelay to <0 to 65535>
```

## Description

5 to start, as OpenXTalk's Dictionary gives it (SET-7). Partial: it is kept for scripts that set and read it, but scrollbars don't repeat on their own yet. From MetaCard.

## Examples

```xtalk
set the repeatDelay to 10
put the repeatDelay
```

```output
10
```
