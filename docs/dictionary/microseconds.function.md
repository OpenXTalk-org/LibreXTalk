---
name: microseconds
type: function
layer: engine
status: built
synonyms: microsecond, microsec, microsecs
rules: DAT-8
compat: OpenXTalk
platforms: all
---

# microseconds

The time in microseconds (millionths of a second) since midnight GMT, January 1, 1970, from the host's clock: use it to time things shorter than a millisecond.
`the long microseconds` keeps the fraction of a microsecond, where the clock counts that finely.
How fine it really is depends on the clock: a web browser counts in whole milliseconds or coarser.

It is written only with `the`: a variable or handler named `microseconds` works as any other name.

## Syntax

```syntax
the [long] microseconds
```

## Examples

```xtalk
put the microseconds into tStart
put the microseconds - tStart < 1000000
```

```output
true
```

## Related

[`milliseconds`](milliseconds.function.md), [`seconds`](seconds.function.md)
