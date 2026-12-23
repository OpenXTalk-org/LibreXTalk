---
name: sum
type: function
layer: engine
status: built
synonyms: 
rules: NUM-14
compat: LiveCode, OpenXTalk
platforms: all
---

# sum

The total of its numbers. Each argument may be one number or a list of numbers separated by commas; empty items are skipped, and no numbers at all give 0, as in OpenXTalk.

## Syntax

```syntax
sum(<number list> [, <number list> ...])
```

## Examples

```xtalk
put sum(1, 2, 3.5)
put sum("1,,2")
```

```output
6.5
3
```

## Related

[`average`](average.function.md), [`median`](median.function.md), [`standardDeviation`](standardDeviation.function.md), [`variance`](variance.function.md)
