---
name: weekdayNames
type: function
layer: engine
status: built
synonyms: long weekdayNames, abbreviated weekdayNames, abbrev weekdayNames, abbr weekdayNames, short weekdayNames
rules: DAT-10
compat: LiveCode, OpenXTalk
platforms: all
---

# weekdayNames

The names of the days, Sunday to Saturday, one a line. `long` is the same; `abbr` gives their first three letters (`Sun`); `short` gives their numbers, 1 to 7, as OpenXTalk does (observed in OXT-Beyond 2026-12-23).

## Syntax

```syntax
the [long | short | abbr] weekdayNames
```

## Examples

```xtalk
put line 1 of the weekdayNames
put line 2 of the abbr weekdayNames
put line 7 of the short weekdayNames
```

```output
Sunday
Mon
7
```

## Related

[`date`](date.function.md), [`monthNames`](monthNames.function.md), [`weekdayNames`](weekdayNames.function.md), [`dateFormat`](dateFormat.function.md)
