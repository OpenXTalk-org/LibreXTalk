---
name: vectorDotProduct
type: function
layer: engine
status: built
synonyms:
rules: ARR-20
compat: LiveCode, OpenXTalk
platforms: all
---

# vectorDotProduct

The products of the elements two arrays share, added up.

## Syntax

```syntax
vectorDotProduct(<array>, <array>)
```

## Examples

```xtalk
put 3 into tA[1]
put 4 into tA[2]
put vectorDotProduct(tA, tA)
```

```output
25
```

## Related

[`matrixMultiply`](matrixMultiply.function.md), [`sum`](sum.function.md)
