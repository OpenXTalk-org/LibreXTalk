---
name: seconds
type: function
layer: engine
status: built
synonyms: secs, sec
rules: SYN-1, SYN-3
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

`the secs` and `the sec` are the same function, as in OpenXTalk (SYN-1). `second` is not: `the second word of x` is an ordinal.

`the long seconds` (`the long secs`, `the long sec`) has the fraction, six places at most, as OpenXTalk writes it (DAT-7, SYN-3); so do `the long ticks` and `the long milliseconds`.

## Examples

```xtalk
put the seconds > 0
```

```output
true
```

## Related

[`ticks`](ticks.function.md), [`milliseconds`](milliseconds.function.md)
