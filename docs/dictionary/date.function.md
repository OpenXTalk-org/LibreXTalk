---
name: date
type: function
layer: engine, host
status: built
synonyms: short date, long date, abbreviated date, abbrev date, abbr date
rules: DAT-1, DAT-6
compat: HyperCard, LiveCode
platforms: all
---

# date

Today's date, in the local time zone.

## Syntax

```syntax
the [short | long | abbreviated] date
```

## Description

| form | example |
|---|---|
| `the date`, `the short date` | `11/29/26` |
| `the abbreviated date` | `Sun, Nov 29, 2026` |
| `the long date` | `Sunday, November 29, 2026` |

The time comes from the host, and so does the time zone: `xt` asks the system, and a web page uses the browser's. These are LiveCode's English formats, as remembered.

## Examples

```xtalk
put the date is a date
put the long date contains ","
```

```output
true
true
```

## Related

[`time`](time.function.md), [`convert`](convert.command.md), [`seconds`](seconds.function.md)
