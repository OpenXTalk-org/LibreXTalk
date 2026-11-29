---
name: dateItems
type: keyword
layer: engine
status: built
synonyms:
rules: DAT-3
compat: LiveCode
platforms: all
---

# dateItems

A date format for `convert`: year, month, day, hour, minute, second, and day of the week, separated by commas.

## Syntax

```syntax
convert <container> to dateItems
```

## Description

The last item is the day of the week, 1 for Sunday to 7 for Saturday. Reading dateItems back, any item may be out of range and rolls over: day 32 of a month is a day of the next.

## Examples

```xtalk
put "Sun, Nov 29, 2026" into d
convert d to dateItems
put d
```

```output
2026,11,29,0,0,0,1
```

## Related

[`convert`](convert.command.md)
