---
name: averageDeviation
type: function
layer: engine
status: built
synonyms: avgDev
rules: NUM-14, SYN-6
compat: LiveCode, OpenXTalk
platforms: all
---

# averageDeviation

The average distance of its numbers from their mean. Each argument may be one number or a list of numbers separated by commas; empty items are skipped, and no numbers at all give 0, as in OpenXTalk.

## Syntax

```syntax
averageDeviation(<number list> [, <number list> ...])
```

## Examples

```xtalk
set the numberFormat to "0.######"
put averageDeviation(8, 10, 12)
```

```output
1.333333
```

## Related

[`average`](average.function.md), [`median`](median.function.md), [`standardDeviation`](standardDeviation.function.md), [`variance`](variance.function.md)
