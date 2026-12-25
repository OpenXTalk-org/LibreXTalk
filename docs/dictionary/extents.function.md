---
name: extents
type: function
layer: engine
status: built
synonyms:
rules: ARR-20
compat: LiveCode, OpenXTalk
platforms: all
---

# extents

The lowest and highest number in the keys of an array.

## Syntax

```syntax
extents(<array>)
```

## Description

For keys of several numbers, as a matrix's, there is a line for each. Keys that aren't whole numbers give empty.

## Examples

```xtalk
put "a" into tM[1,1]
put "b" into tM[2,3]
put extents(tM)
```

```output
1,2
1,3
```

## Related

[`keys`](keys.function.md), [`transpose`](transpose.function.md)
