---
name: offset
type: function
layer: engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# offset

Where one text first appears in another, counting characters from 1; 0 if it doesn't.

## Syntax

```syntax
offset(<find>, <text> [, <skip>])
```

## Description

With `skip`, the first `skip` characters are passed over, and the position counts from there.

## Examples

```xtalk
put offset("c", "abcd")
put offset("z", "abcd")
put offset("a", "banana", 2)
```

```output
3
0
2
```
