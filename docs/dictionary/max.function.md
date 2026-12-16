---
name: max
type: function
layer: engine
status: built
synonyms:
rules: NUM-13
compat: HyperCard, LiveCode
platforms: all
---

# max

The largest of its arguments. Each argument may be one number or a list of numbers separated by commas, as in HyperCard (`max(tScores)`).

## Syntax

```syntax
max(<number list> [, <number list> ...])
```

## Examples

```xtalk
put max(3, 1, 2)
```

```output
3
```

## Related

[`average`](average.function.md), [`min`](min.function.md)
