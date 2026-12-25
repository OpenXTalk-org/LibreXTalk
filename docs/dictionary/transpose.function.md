---
name: transpose
type: function
layer: engine
status: built
synonyms:
rules: ARR-20
compat: LiveCode, OpenXTalk
platforms: all
---

# transpose

A matrix with its rows and columns exchanged.

## Syntax

```syntax
transpose(<array>)
```

## Description

A matrix is an array whose keys are a row and a column, as in `tM[2,1]`.

## Examples

```xtalk
put "a" into tM[1,2]
put transpose(tM) into tT
put tT[2,1]
```

```output
a
```

## Related

[`matrixMultiply`](matrixMultiply.function.md), [`extents`](extents.function.md)
