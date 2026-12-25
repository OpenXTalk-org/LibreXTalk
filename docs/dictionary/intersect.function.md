---
name: intersect
type: function
layer: core syntax, standard library
status: partial
synonyms:
rules: GEO-7
compat: LiveCode, OpenXTalk
platforms: all
---

# intersect

Whether two objects overlap.

## Syntax

```syntax
intersect(<object>, <object> [, <threshold>])
```

## Description

Their rects decide, and two that only touch don't overlap. It doesn't matter whether they show. The threshold, how solid the pixels must be to count, is read but not used yet.

## Examples

```xtalk
create button "A"
create button "B"
set the rect of button "A" to 10,10,50,30
set the rect of button "B" to 40,20,90,40
put intersect(button "A", button "B")
```

```output
true
```

## Related

[`within`](within.function.md), [`rect`](rect.property.md), [`intersect`](intersect.command.md)
