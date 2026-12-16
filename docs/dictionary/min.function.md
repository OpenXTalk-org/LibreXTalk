---
name: min
type: function
layer: engine
status: built
synonyms:
rules: NUM-13
compat: HyperCard, LiveCode
platforms: all
---

# min

The smallest of its arguments. Each argument may be one number or a list of numbers separated by commas, as in HyperCard (`min(tScores)`).

## Syntax

```syntax
min(<number list> [, <number list> ...])
```

## Examples

```xtalk
put min(3, 1, 2)
```

```output
1
```

## Related

[`average`](average.function.md), [`max`](max.function.md)
