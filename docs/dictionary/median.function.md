---
name: median
type: function
layer: engine
status: built
synonyms: 
rules: NUM-14
compat: LiveCode, OpenXTalk
platforms: all
---

# median

The middle one of its numbers in order, or the mean of the two middle ones when there is an even count. Each argument may be one number or a list of numbers separated by commas; empty items are skipped, and no numbers at all give 0, as in OpenXTalk.

## Syntax

```syntax
median(<number list> [, <number list> ...])
```

## Examples

```xtalk
put median(1, 5, 2, 8)
put median(3, 1, 2)
```

```output
3.5
2
```

## Related

[`average`](average.function.md), [`median`](median.function.md), [`standardDeviation`](standardDeviation.function.md), [`variance`](variance.function.md)
