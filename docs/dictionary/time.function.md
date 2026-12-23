---
name: time
type: function
layer: engine, host
status: built
synonyms: short time, long time, abbreviated time, english time, system time
rules: DAT-1, DAT-6, DAT-9
compat: HyperCard, LiveCode
platforms: all
---

# time

The time now, in the local time zone.

## Syntax

```syntax
the [short | long | abbreviated] [english | system] time
```

## Description

| form | example | with `the twelveHourTime` false |
|---|---|---|
| `the time`, `the short time`, `the abbreviated time` | `3:05 PM` | `15:05` |
| `the long time` | `3:05:12 PM` | `15:05:12` |


`the long english time` is the same as `the long time`; `the system time` and `the long system time` are the person's system's own forms when the host knows them, else these (DAT-9).
## Examples

```xtalk
put the long time is a date
set the twelveHourTime to false
put the time contains "M"
```

```output
true
false
```

## Related

[`date`](date.function.md), [`twelveHourTime`](twelveHourTime.property.md), [`convert`](convert.command.md)
