---
name: dateFormat
type: function
layer: engine
status: built
synonyms: long dateFormat, abbreviated dateFormat, abbrev dateFormat, abbr dateFormat
rules: DAT-11
compat: LiveCode, OpenXTalk
platforms: all
---

# dateFormat

The pattern the date is written in, as OpenXTalk gives it (observed in OXT-Beyond 2026-12-23): `%#m/%#d/%y` for `the date`, `%A, %B %#d, %#Y` for the long one, and `%a, %b %#d, %#Y` for the abbreviated one. `%#` leaves off a leading zero. `the timeFormat` isn't a word, in OpenXTalk either.

## Syntax

```syntax
the [long | abbr] dateFormat
```

## Examples

```xtalk
put the dateFormat
put the long dateFormat
```

```output
%#m/%#d/%y
%A, %B %#d, %#Y
```

## Related

[`date`](date.function.md), [`monthNames`](monthNames.function.md), [`weekdayNames`](weekdayNames.function.md), [`dateFormat`](dateFormat.function.md)
