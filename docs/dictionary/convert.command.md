---
name: convert
type: command
layer: core syntax, engine, host
status: built
synonyms:
rules: DAT-2 to DAT-5, DAT-9
compat: LiveCode, HyperCard
platforms: all
---

# convert

Reads a date or time in a container and writes it in other formats.

## Syntax

```syntax
convert <container> [from <format> [and <format>]] to <format> [and <format>]
```

## Description

A format is `seconds`, `dateItems`, `internet date`, or `[short | long | abbreviated] date | time`. The engine recognizes every format it writes, and ISO `2026-11-29`, so `from` is never needed. A time with no date is today's; a date with no time is midnight. Two-digit years up to 35 are 20xx, others 19xx. dateItems may be out of range and roll over, which makes date arithmetic easy. If the text is not a date, the container is left as it was and `the result` is `invalid date`.


A format may say `english` or `system` after its adjective: `convert tDate to long english date`, `convert tDate to system date and system time` (DAT-9).
## Examples

```xtalk
put "11/29/26" into d
convert d to long date
put d
convert d to dateItems
add 40 to item 3 of d
convert d to abbreviated date
put d
put "tomorrow" into x
convert x to seconds
put the result
```

```output
Sunday, November 29, 2026
Fri, Jan 8, 2027
invalid date
```

## Related

[`date`](date.function.md), [`dateItems`](dateItems.keyword.md), [`is a`](is-a.operator.md)
