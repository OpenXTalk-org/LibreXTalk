---
name: useSystemDate
type: property
layer: engine, host
status: built
synonyms:
rules: DAT-14, DAT-9
compat: LiveCode, OpenXTalk
platforms: all
---

# useSystemDate

Whether `the date` and `the time` are written as the person's system writes them.

## Syntax

```syntax
the useSystemDate
set the useSystemDate to {true | false}
```

## Description

False at first: dates and times have the English form. When true, `the date`, `the long time`, and the others are what [`the system date`](date.function.md) and `the system time` are, in the person's own language and order. `the english date` stays English.

It is a setting of the handler: false again in each new one. `xt`, which has no window, writes the English form for both.

## Examples

```xtalk
put the useSystemDate
set the useSystemDate to true
put the date is the system date
```

```output
false
true
```

## Related

[`date`](date.function.md), [`time`](time.function.md), [`convert`](convert.command.md)
