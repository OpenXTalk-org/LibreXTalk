---
name: within
type: function
layer: core syntax, standard library
status: partial
synonyms:
rules: GEO-7
compat: LiveCode, OpenXTalk
platforms: all
---

# within

Whether a point is on an object.

## Syntax

```syntax
within(<object>, <point>)
```

## Description

The object's rect decides: its right and bottom edges are outside. So the empty parts of a graphic or a picture count as on it, where OpenXTalk looks at what is drawn.

## Examples

```xtalk
create button "OK"
set the rect of button "OK" to 10,10,90,30
put within(button "OK", "20,20")
put within(button "OK", "90,30")
```

```output
true
false
```

## Related

[`intersect`](intersect.function.md), [`rect`](rect.property.md), [`is within`](is-within.operator.md)
