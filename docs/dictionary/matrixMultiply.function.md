---
name: matrixMultiply
type: function
layer: engine
status: built
synonyms:
rules: ARR-20
compat: LiveCode, OpenXTalk
platforms: all
---

# matrixMultiply

The matrix product of two arrays.

## Syntax

```syntax
matrixMultiply(<array>, <array>)
```

## Description

A matrix is an array whose keys are a row and a column, as in `tM[2,1]`. The first must have as many columns as the second has rows; otherwise the result is empty, as in OpenXTalk. A missing element counts as 0.

## Examples

```xtalk
put 1 into tM[1,1]
put 2 into tM[1,2]
put 3 into tM[2,1]
put 4 into tM[2,2]
put matrixMultiply(tM, tM) into tP
put tP[1,1] && tP[1,2]
put tP[2,1] && tP[2,2]
```

```output
7 10
15 22
```

## Related

[`transpose`](transpose.function.md), [`extents`](extents.function.md), [`vectorDotProduct`](vectorDotProduct.function.md)
