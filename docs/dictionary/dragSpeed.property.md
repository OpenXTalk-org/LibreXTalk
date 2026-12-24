---
name: dragSpeed
type: property
layer: engine
status: partial
synonyms: 
rules: SET-6
compat: HyperCard, LiveCode
platforms: all
---

# dragSpeed

How many pixels a second the `drag` command moves; 0 for as fast as it can.

## Syntax

```syntax
the dragSpeed
set the dragSpeed to <0 to 65535>
```

## Description

0 to start, as OpenXTalk's Dictionary gives it (SET-6). Partial: `drag` doesn't use it yet, and it isn't set back to 0 when the handlers end, as OpenXTalk's is. From HyperCard 1.0.

## Examples

```xtalk
set the dragSpeed to 125
put the dragSpeed
```

```output
125
```
