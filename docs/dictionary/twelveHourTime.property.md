---
name: twelveHourTime
type: property
layer: engine
status: built
synonyms:
rules: DAT-1
compat: LiveCode
platforms: all
---

# twelveHourTime

Whether times show as 3:05 PM (true, the default) or 15:05 (false).

## Syntax

```syntax
the twelveHourTime
set the twelveHourTime to true | false
```

## Examples

```xtalk
put "15:05:12" into t
set the twelveHourTime to false
convert t to long time
put t
```

```output
15:05:12
```

## Related

[`time`](time.function.md)
