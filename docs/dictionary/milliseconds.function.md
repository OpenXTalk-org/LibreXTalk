---
name: milliseconds
type: function
layer: engine
status: built
synonyms: millisecs, millisec, millisecond
rules: SYN-1
compat: LiveCode
platforms: all
---

# milliseconds

The time in milliseconds, from the host's clock.

## Syntax

```syntax
the milliseconds
milliseconds()
```

## Description

`the millisecs`, `the millisec`, and `the millisecond` are the same function, as in OpenXTalk (SYN-1).

## Examples

```xtalk
put the milliseconds > 0
```

```output
true
```

## Related

[`seconds`](seconds.function.md), [`microseconds`](microseconds.function.md)
