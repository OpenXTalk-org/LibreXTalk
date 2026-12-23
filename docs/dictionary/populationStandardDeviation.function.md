---
name: populationStandardDeviation
type: function
layer: engine
status: built
synonyms: popStdDev
rules: NUM-14, SYN-6
compat: LiveCode, OpenXTalk
platforms: all
---

# populationStandardDeviation

The population standard deviation of its numbers: the square root of their `populationVariance`. Each argument may be one number or a list of numbers separated by commas; empty items are skipped, and no numbers at all give 0, as in OpenXTalk.

## Syntax

```syntax
populationStandardDeviation(<number list> [, <number list> ...])
```

## Examples

```xtalk
set the numberFormat to "0.######"
put popStdDev(8, 10, 12)
```

```output
1.632993
```

## Related

[`standardDeviation`](standardDeviation.function.md), [`populationVariance`](populationVariance.function.md)
