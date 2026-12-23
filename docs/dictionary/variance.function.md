---
name: variance
type: function
layer: engine
status: built
synonyms: sampleVariance, sampVariance
rules: NUM-14, SYN-6
compat: LiveCode, OpenXTalk
platforms: all
---

# variance

The sample variance of its numbers: the squares of their distances from the mean, added up and divided by one less than the count. Fewer than two numbers give 0. Each argument may be one number or a list of numbers separated by commas; empty items are skipped, and no numbers at all give 0, as in OpenXTalk.

## Syntax

```syntax
variance(<number list> [, <number list> ...])
```

## Examples

```xtalk
put variance(8, 10, 12)
```

```output
4
```

## Related

[`populationVariance`](populationVariance.function.md), [`standardDeviation`](standardDeviation.function.md)
