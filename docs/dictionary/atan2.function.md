---
name: atan2
type: function
layer: engine
status: built
synonyms:
rules: NUM-15
compat: LiveCode, OpenXTalk
platforms: all
---

# atan2

The angle, in radians, from the center to a point.

## Syntax

```syntax
atan2(<y>, <x>)
```

## Description

The vertical distance comes first. Unlike `atan`, it knows which side of the center the point is on.

## Examples

```xtalk
put atan2(1, 1) * 4 = pi
put atan2(1, -1) * 180 / pi
```

```output
true
135
```

## Related

[`atan`](atan.function.md), [`asin`](asin.function.md)
