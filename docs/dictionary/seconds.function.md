---
name: seconds
type: function
layer: engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# seconds

The seconds since the start of 1970, from the host's clock.

## Syntax

```syntax
the seconds
seconds()
```

## Description

`secs` is accepted.

## Examples

```xtalk
put the seconds > 0
```

```output
true
```

## Related

[`ticks`](ticks.function.md), [`milliseconds`](milliseconds.function.md)
