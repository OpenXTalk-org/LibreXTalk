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
offset(<find>, <text>)
```

## Examples

```xtalk
put offset("c", "abcd")
put offset("z", "abcd")
```

```output
3
0
```
