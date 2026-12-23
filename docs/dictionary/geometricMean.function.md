---
name: geometricMean
type: function
layer: engine
status: built
synonyms: 
rules: NUM-14
compat: LiveCode, OpenXTalk
platforms: all
---

# geometricMean

The count-th root of the product of its numbers. Each argument may be one number or a list of numbers separated by commas; empty items are skipped, and no numbers at all give 0, as in OpenXTalk.

## Syntax

```syntax
geometricMean(<number list> [, <number list> ...])
```

## Examples

```xtalk
put geometricMean(2, 8)
```

```output
4
```

## Related

[`harmonicMean`](harmonicMean.function.md), [`average`](average.function.md)
