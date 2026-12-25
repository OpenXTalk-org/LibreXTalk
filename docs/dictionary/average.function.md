---
name: average
type: function
layer: engine
status: built
synonyms: avg, arithmeticMean, mean
rules: NUM-10, NUM-13, SYN-6
compat: HyperCard, LiveCode, OpenXION
platforms: all
---

# average

The mean of its numbers: their sum divided by how many there are. Each argument may be one number or a list of numbers separated by commas.

## Syntax

```syntax
average(<number list> [, <number list> ...])
```

## Examples

```xtalk
put average(1, 2, 6)
put average("2,4")
```

```output
3
3
```

## Related

[`max`](max.function.md), [`min`](min.function.md)
