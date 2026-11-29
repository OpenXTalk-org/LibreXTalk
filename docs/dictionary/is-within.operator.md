---
name: is within
type: operator
layer: core syntax, engine
status: built
synonyms: is not within
rules: OPR-4
compat: HyperCard, LiveCode
platforms: all
---

# is within

True when a point (`x,y`) lies inside a rect (`left,top,right,bottom`): the left and top edges are inside, the right and bottom ones outside.

## Syntax

```syntax
<point> is [not] within <rect>
```

## Examples

```xtalk
put "5,5" is within "0,0,10,10"
put "10,5" is within "0,0,10,10"
```

```output
true
false
```
