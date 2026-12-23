---
name: standardDeviation
type: function
layer: engine
status: built
synonyms: sampleStandardDeviation, sampStdDev, stdDev
rules: NUM-14, SYN-6
compat: LiveCode, OpenXTalk
platforms: all
---

# standardDeviation

The sample standard deviation of its numbers: the square root of their `variance`. Each argument may be one number or a list of numbers separated by commas; empty items are skipped, and no numbers at all give 0, as in OpenXTalk.

## Syntax

```syntax
standardDeviation(<number list> [, <number list> ...])
```

## Examples

```xtalk
put standardDeviation(8, 10, 12)
put stdDev("8,10,12")
```

```output
2
2
```

## Related

[`variance`](variance.function.md), [`populationStandardDeviation`](populationStandardDeviation.function.md)
