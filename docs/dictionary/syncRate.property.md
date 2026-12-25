---
name: syncRate
type: property
layer: engine
status: partial
synonyms: 
rules: SET-7
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# syncRate

How often the screen is drawn during visual effects, drags, and moves.

## Syntax

```syntax
the syncRate
set the syncRate to <1 to 65535>
```

## Description

20 to start, as OpenXTalk's Dictionary gives it (SET-7). Partial: it is kept for scripts that set and read it; libreXTalk's screen is drawn when the browser or window draws. From MetaCard.

## Examples

```xtalk
set the syncRate to 12
put the syncRate
```

```output
12
```
