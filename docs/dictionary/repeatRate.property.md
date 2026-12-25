---
name: repeatRate
type: property
layer: engine
status: partial
synonyms: 
rules: SET-7
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# repeatRate

The milliseconds between repeats while the mouse is held down on a scrollbar's arrow or track.

## Syntax

```syntax
the repeatRate
set the repeatRate to <milliseconds>
```

## Description

50 to start, as OpenXTalk's Dictionary gives it (SET-7); 0 repeats as fast as it can, and a negative number not at all. Partial: it is kept for scripts that set and read it, but scrollbars don't repeat on their own yet. From MetaCard.

## Examples

```xtalk
set the repeatRate to -1
put the repeatRate
```

```output
-1
```
