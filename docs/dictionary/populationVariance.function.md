---
name: populationVariance
type: function
layer: engine
status: built
synonyms: popVariance
rules: NUM-14, SYN-6
compat: LiveCode, OpenXTalk
platforms: all
---

# populationVariance

The population variance of its numbers: the squares of their distances from the mean, averaged. Each argument may be one number or a list of numbers separated by commas; empty items are skipped, and no numbers at all give 0, as in OpenXTalk.

## Syntax

```syntax
populationVariance(<number list> [, <number list> ...])
```

## Examples

```xtalk
set the numberFormat to "0.######"
put populationVariance(8, 10, 12)
```

```output
2.666667
```

## Related

[`variance`](variance.function.md), [`populationStandardDeviation`](populationStandardDeviation.function.md)
