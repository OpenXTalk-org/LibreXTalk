---
name: harmonicMean
type: function
layer: engine
status: built
synonyms: 
rules: NUM-14
compat: LiveCode, OpenXTalk
platforms: all
---

# harmonicMean

The count divided by the sum of the numbers' reciprocals. Each argument may be one number or a list of numbers separated by commas; empty items are skipped, and no numbers at all give 0, as in OpenXTalk.

## Syntax

```syntax
harmonicMean(<number list> [, <number list> ...])
```

## Examples

```xtalk
put harmonicMean(1, 4, 4)
```

```output
2
```

## Related

[`geometricMean`](geometricMean.function.md), [`average`](average.function.md)
