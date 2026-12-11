---
name: keys
type: function
layer: engine
status: built
synonyms:
rules: ARR-4, ARR-14
compat: LiveCode
platforms: all
---

# keys

The keys of an array, one per line, in the order they were added.

## Syntax

```syntax
the keys of <array>
```

## Description

Keys come back in the order they were added to the array (ARR-14), as SenseTalk and Lingo keep them, so a list made with `[...]` or `split` comes back 1, 2, 3, ... and a dictionary in the order it was written. OpenXTalk promises no order; to sort the keys, use `sort lines of tKeys`.

## Examples

```xtalk
put {"b": 1, "a": 2, "10": 3, "2": 4} into t
put the keys of t
```

```output
b
a
10
2
```

## Related

[`array`](array.keyword.md)
