---
name: monthNames
type: function
layer: engine
status: built
synonyms: long monthNames, abbreviated monthNames, abbrev monthNames, abbr monthNames, short monthNames
rules: DAT-10
compat: LiveCode, OpenXTalk
platforms: all
---

# monthNames

The names of the months, January to December, one a line. `long` is the same; `abbr` gives their first three letters (`Jan`); `short` gives their numbers, 1 to 12 (as OpenXTalk gives `the short weekdayNames`; to check against it). Observed in OXT-Beyond 2026-12-23.

## Syntax

```syntax
the [long | short | abbr] monthNames
```

## Examples

```xtalk
put line 1 of the monthNames
put line 12 of the abbr monthNames
put the number of lines of the monthNames
```

```output
January
Dec
12
```

## Related

[`date`](date.function.md), [`monthNames`](monthNames.function.md), [`weekdayNames`](weekdayNames.function.md), [`dateFormat`](dateFormat.function.md)
